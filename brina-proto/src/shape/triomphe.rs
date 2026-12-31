//! Atomically reference-counted pointers without weak counts (`triomphe::Arc`), behind feature
//! `triomphe_0_1`.
//!
//! `triomphe::Arc` takes memory from [`Global`](crate::alloc::Global) alone, and every decoding
//! and completion path uses its fallible constructors (`try_new`, `try_from_header_and_str`,
//! `try_from_header_and_vec`, `try_from_header_and_slice`), returning `OutOfMemory` rather than
//! aborting when allocation is refused.
//!
//! For `triomphe::Arc<[T]>`, streamed elements grow in a `Vec<T>` and allocate the shared block
//! once when the field closes (charging the block beside the `Vec`). Under
//! [`ProtobufMerge`](crate::context::DuplicateFieldPolicy::ProtobufMerge), a nested message that
//! arrives in many bodies opens and closes its shared slice once per body (cloning on resume), and
//! merging through [`Decode::merge`](crate::codec::Decode::merge) (such as at a type parameter, in
//! an `Option`, or behind a pointer) copies on each record and charges the whole new room.

use triomphe_0_1::Arc;

use crate::{codec::EachRef, shape::pointer::points_to};

points_to!([] Arc<T>);
crate::__owned_leaf!(Arc<str>);

impl<T> EachRef<T> for Arc<[T]> {
  #[inline]
  fn each<X>(&self, f: impl FnMut(&T) -> Result<(), X>) -> Result<(), X> {
    self.iter().try_for_each(f)
  }
}

#[cfg(any(feature = "std", feature = "alloc"))]
mod owned {
  use std::{boxed::Box, vec::Vec};

  use triomphe_0_1::Arc;

  use crate::{
    alloc::{Allocator, Global},
    brina::{Brina, Reader},
    codec::{Decode, Each, Grow, PartialDecode, Put},
    context::DecodeCx,
    error::{CompleteError, DecodeError, DecodeErrorKind, KeepError},
    flavor::Flavor,
    limits::Budget,
    marker::{BytesMarker, ListMarker, StringMarker, Wire},
    shape::{
      Complete, IntoOwnedList, IntoOwnedShape, Keep, OwnedShape, Shape,
      leaf::leaf_partial_decode,
      list::{list_shape, one_form, push, vec_lists},
      pointer::borrows_behind_a_box,
    },
  };

  /// What `triomphe::Arc<T>` allocates: one strong count and the value.
  type SingleCounted<T> = (usize, T);

  /// How many bytes `triomphe::Arc<[T]>` (or `Arc<str>` with `T = u8`) allocates for `count`
  /// elements: one strong count and the slice behind it, padded to alignment.
  #[inline]
  fn slice_bytes<T>(count: usize) -> Option<usize> {
    crate::limits::header_and_items::<usize, T>(count, 0).ok()
  }

  /// Total bytes allocated when assembling a new `triomphe::Arc<[T]>` through an exact-capacity
  /// temporary `Vec<T>`: both the temporary buffer and the final reference-counted slice.
  #[inline]
  fn slice_build_bytes<T>(count: usize, at: usize) -> Result<usize, DecodeError> {
    let final_bytes =
      slice_bytes::<T>(count).ok_or(DecodeError::new(DecodeErrorKind::MemoryLimit, at))?;
    count
      .checked_mul(size_of::<T>())
      .and_then(|vec_bytes| vec_bytes.checked_add(final_bytes))
      .ok_or(DecodeError::new(DecodeErrorKind::MemoryLimit, at))
  }

  #[inline]
  fn unwrap_or_clone<T: Clone>(arc: Arc<T>) -> T {
    Arc::try_unwrap(arc).unwrap_or_else(|shared| (*shared).clone())
  }

  #[inline]
  fn try_arc<T>(value: T, at: usize) -> Result<Arc<T>, DecodeError> {
    Arc::try_new(value).map_err(|_| DecodeError::new(DecodeErrorKind::OutOfMemory, at))
  }

  #[inline]
  fn try_arc_slice<T>(items: Vec<T>, at: usize) -> Result<Arc<[T]>, DecodeError> {
    Arc::try_from_header_and_vec((), items)
      .map(Into::into)
      .map_err(|_| DecodeError::new(DecodeErrorKind::OutOfMemory, at))
  }

  impl<S, R: Keep<S> + Clone> Keep<S> for Arc<R> {
    fn keep(&mut self, sel: &S, budget: &mut Budget) -> Result<(), KeepError> {
      if let Some(inner) = Arc::get_mut(self) {
        return inner.keep(sel, budget);
      }
      budget.charge_keep(size_of::<SingleCounted<R>>())?;
      let mut cloned = (**self).clone();
      cloned.keep(sel, budget)?;
      *self = Arc::try_new(cloned).map_err(|_| KeepError::OutOfMemory)?;
      Ok(())
    }
  }

  impl<T> OwnedShape for Arc<T>
  where
    T: OwnedShape + Clone,
    T::Partial: Clone,
    T::PartialValue: Clone,
  {
    type Partial = Arc<T::Partial>;
    type PartialValue = Arc<T::PartialValue>;
  }

  impl<T> Complete for Arc<T>
  where
    T: Complete + Clone,
    T::Partial: Clone,
    T::PartialValue: Clone,
  {
    fn absent(budget: &mut Budget) -> Result<Option<Self>, CompleteError> {
      let Some(value) = T::absent(budget)? else {
        return Ok(None);
      };
      budget.charge_growth::<(), SingleCounted<T>>(1)?;
      Arc::try_new(value)
        .map(Some)
        .map_err(|_| CompleteError::OutOfMemory)
    }

    fn into_partial(self, budget: &mut Budget) -> Result<Self::Partial, CompleteError> {
      budget.charge_growth::<SingleCounted<T>, SingleCounted<T::Partial>>(1)?;
      let partial = T::into_partial(unwrap_or_clone(self), budget)?;
      Arc::try_new(partial).map_err(|_| CompleteError::OutOfMemory)
    }

    fn into_partial_value(
      self,
      budget: &mut Budget,
    ) -> Result<Option<Self::PartialValue>, CompleteError> {
      let Some(value) = T::into_partial_value(unwrap_or_clone(self), budget)? else {
        return Ok(None);
      };
      budget.charge_growth::<SingleCounted<T>, SingleCounted<T::PartialValue>>(1)?;
      Arc::try_new(value)
        .map(Some)
        .map_err(|_| CompleteError::OutOfMemory)
    }

    fn complete(partial: Self::Partial, budget: &mut Budget) -> Result<Self, CompleteError> {
      budget.charge_growth::<SingleCounted<T::Partial>, SingleCounted<T>>(1)?;
      let whole = T::complete(unwrap_or_clone(partial), budget)?;
      Arc::try_new(whole).map_err(|_| CompleteError::OutOfMemory)
    }

    fn complete_value(
      partial: Self::PartialValue,
      budget: &mut Budget,
    ) -> Result<Self, CompleteError> {
      budget.charge_growth::<SingleCounted<T::PartialValue>, SingleCounted<T>>(1)?;
      let whole = T::complete_value(unwrap_or_clone(partial), budget)?;
      Arc::try_new(whole).map_err(|_| CompleteError::OutOfMemory)
    }
  }

  impl<'de, F: Flavor, M: Wire<F>, T: Decode<'de, F, M> + Clone> Decode<'de, F, M> for Arc<T> {
    fn null(at: usize, cx: &mut DecodeCx<'_, F>) -> Result<Option<Self>, DecodeError> {
      let Some(null) = T::null(at, cx)? else {
        return Ok(None);
      };
      cx.charge_pointee::<SingleCounted<T>>(at)?;
      try_arc(null, at).map(Some)
    }

    fn decode(r: &mut F::Reader<'de>, cx: &mut DecodeCx<'_, F>) -> Result<Self, DecodeError> {
      let at = F::offset(r);
      cx.charge_pointee::<SingleCounted<T>>(at)?;
      let value = T::decode(r, cx)?;
      try_arc(value, at)
    }

    fn merge(self, r: &mut F::Reader<'de>, cx: &mut DecodeCx<'_, F>) -> Result<Self, DecodeError> {
      let at = F::offset(r);
      let value = T::merge(unwrap_or_clone(self), r, cx)?;
      try_arc(value, at)
    }
  }

  impl<'de, F, M, T> PartialDecode<'de, F, M> for Arc<T>
  where
    F: Flavor,
    M: Wire<F>,
    T: PartialDecode<'de, F, M> + Clone,
  {
    fn null(at: usize, cx: &mut DecodeCx<'_, F>) -> Result<Option<Self>, DecodeError> {
      let Some(null) = T::null(at, cx)? else {
        return Ok(None);
      };
      cx.charge_pointee::<SingleCounted<T>>(at)?;
      try_arc(null, at).map(Some)
    }

    fn partial_decode(
      r: &mut F::Reader<'de>,
      sel: &M::Selector,
      cx: &mut DecodeCx<'_, F>,
    ) -> Result<Self, DecodeError> {
      let at = F::offset(r);
      cx.charge_pointee::<SingleCounted<T>>(at)?;
      let value = T::partial_decode(r, sel, cx)?;
      try_arc(value, at)
    }

    fn partial_merge(
      self,
      r: &mut F::Reader<'de>,
      sel: &M::Selector,
      cx: &mut DecodeCx<'_, F>,
    ) -> Result<Self, DecodeError> {
      let at = F::offset(r);
      let value = T::partial_merge(unwrap_or_clone(self), r, sel, cx)?;
      try_arc(value, at)
    }
  }

  impl<F, T, R, A> IntoOwnedShape<F, Arc<T>> for Box<R, A>
  where
    F: Flavor,
    R: IntoOwnedShape<F, T>,
    A: Allocator,
  {
    fn to_owned_shape(&self, cx: &mut DecodeCx<'_, F>) -> Result<Arc<T>, DecodeError> {
      cx.charge_copy(1, size_of::<SingleCounted<T>>())?;
      let value = (**self).to_owned_shape(cx)?;
      try_arc(value, 0)
    }
  }

  borrows_behind_a_box!([] Arc<T>, Global, [
    T: Clone,
    <T as OwnedShape>::Partial: Clone,
    <T as OwnedShape>::PartialValue: Clone,
  ]);

  // `triomphe::Arc<str>`
  impl<'de> Decode<'de, Brina, StringMarker> for Arc<str> {
    fn decode(r: &mut Reader<'de>, cx: &mut DecodeCx<'_, Brina>) -> Result<Self, DecodeError> {
      let at = r.offset();
      let text = <&'de str as Decode<'de, Brina, StringMarker>>::decode(r, cx)?;
      let cost =
        slice_bytes::<u8>(text.len()).ok_or(DecodeError::new(DecodeErrorKind::MemoryLimit, at))?;
      cx.budget().charge_elements(1, cost, at)?;
      Arc::try_from_header_and_str((), text)
        .map(Into::into)
        .map_err(|_| DecodeError::new(DecodeErrorKind::OutOfMemory, at))
    }
  }

  leaf_partial_decode!([] Brina, StringMarker, Arc<str>, Global);

  impl IntoOwnedShape<Brina, Arc<str>> for &str {
    fn to_owned_shape(&self, cx: &mut DecodeCx<'_, Brina>) -> Result<Arc<str>, DecodeError> {
      let cost =
        slice_bytes::<u8>(self.len()).ok_or(DecodeError::new(DecodeErrorKind::MemoryLimit, 0))?;
      cx.charge_copy(1, cost)?;
      Arc::try_from_header_and_str((), self)
        .map(Into::into)
        .map_err(|_| DecodeError::new(DecodeErrorKind::OutOfMemory, 0))
    }
  }

  impl Shape<Brina> for Arc<str> {
    type Ref<'a>
      = &'a str
    where
      Self: 'a;
    type PartialRef<'a>
      = &'a str
    where
      Self: 'a;
    type PartialRefValue<'a>
      = &'a str
    where
      Self: 'a;
    vec_lists!(Global);
    one_form!(Brina, Global);

    #[inline]
    fn decode_ref<'a>(
      r: &mut Reader<'a>,
      cx: &mut DecodeCx<'_, Brina>,
    ) -> Result<&'a str, DecodeError>
    where
      Self: 'a,
    {
      <&'a str as Decode<'a, Brina, StringMarker>>::decode(r, cx)
    }

    #[inline]
    fn decode_partial_ref<'a>(
      r: &mut Reader<'a>,
      _: &(),
      cx: &mut DecodeCx<'_, Brina>,
    ) -> Result<&'a str, DecodeError>
    where
      Self: 'a,
    {
      <&'a str as Decode<'a, Brina, StringMarker>>::decode(r, cx)
    }
  }

  // `triomphe::Arc<[T]>`
  struct SliceSink<'v, T> {
    items: &'v mut Vec<T>,
    charged_final: bool,
  }

  impl<T> Put<T> for &mut SliceSink<'_, T> {
    #[inline]
    fn reserve<B>(
      &mut self,
      n: usize,
      at: usize,
      budget: &mut Budget<B>,
    ) -> Result<(), DecodeError> {
      let total = slice_build_bytes::<T>(n, at)?;
      budget.charge_elements(1, total, at)?;
      self
        .items
        .try_reserve_exact(n)
        .map_err(|_| DecodeError::new(DecodeErrorKind::OutOfMemory, at))?;
      self.charged_final = true;
      Ok(())
    }

    #[inline]
    fn room_for<B>(&mut self, _: &T, at: usize, budget: &mut Budget<B>) -> Result<(), DecodeError> {
      budget.make_room(self.items, 1, at)
    }

    #[inline]
    fn put(&mut self, item: T, at: usize) -> Result<(), DecodeError> {
      push(self.items, item, at)
    }
  }

  impl<S, R: Keep<S> + Clone> Keep<S> for Arc<[R]> {
    fn keep(&mut self, sel: &S, budget: &mut Budget) -> Result<(), KeepError> {
      if let Some(slice) = Arc::get_mut(self) {
        return slice.iter_mut().try_for_each(|item| item.keep(sel, budget));
      }
      if self.is_empty() {
        return Ok(());
      }
      let count = self.len();
      let cost = slice_build_bytes::<R>(count, 0).map_err(|_| KeepError::MemoryLimit)?;
      budget.charge_keep(cost)?;
      let mut cloned = Vec::new();
      cloned
        .try_reserve_exact(count)
        .map_err(|_| KeepError::OutOfMemory)?;
      cloned.extend(self.iter().cloned());
      cloned
        .iter_mut()
        .try_for_each(|item| item.keep(sel, budget))?;
      *self = Arc::try_from_header_and_vec((), cloned)
        .map(Into::into)
        .map_err(|_| KeepError::OutOfMemory)?;
      Ok(())
    }
  }

  impl<T> OwnedShape for Arc<[T]>
  where
    T: OwnedShape + Clone,
    T::Partial: Clone,
  {
    type Partial = Arc<[T::Partial]>;
    type PartialValue = Arc<[T::Partial]>;
  }

  impl<T> Complete for Arc<[T]>
  where
    T: Complete + Clone,
    T::Partial: Clone,
  {
    fn into_partial(self, budget: &mut Budget) -> Result<Self::Partial, CompleteError> {
      let count = self.len();
      let old = slice_bytes::<T>(count).unwrap_or(usize::MAX);
      let new = slice_bytes::<T::Partial>(count).ok_or(CompleteError::MemoryLimit)?;
      budget.charge_growth_of(old, new)?;
      let mut mapped = Vec::new();
      mapped
        .try_reserve_exact(count)
        .map_err(|_| CompleteError::OutOfMemory)?;
      for item in self.iter().cloned() {
        mapped.push(item.into_partial(budget)?);
      }
      Arc::try_from_header_and_vec((), mapped)
        .map(Into::into)
        .map_err(|_| CompleteError::OutOfMemory)
    }

    fn into_partial_value(
      self,
      budget: &mut Budget,
    ) -> Result<Option<Self::PartialValue>, CompleteError> {
      Complete::into_partial(self, budget).map(Some)
    }

    fn complete(partial: Self::Partial, budget: &mut Budget) -> Result<Self, CompleteError> {
      let count = partial.len();
      let old = slice_bytes::<T::Partial>(count).unwrap_or(usize::MAX);
      let new = slice_bytes::<T>(count).ok_or(CompleteError::MemoryLimit)?;
      budget.charge_growth_of(old, new)?;
      let mut mapped = Vec::new();
      mapped
        .try_reserve_exact(count)
        .map_err(|_| CompleteError::OutOfMemory)?;
      for item in partial.iter().cloned() {
        mapped.push(T::complete(item, budget)?);
      }
      Arc::try_from_header_and_vec((), mapped)
        .map(Into::into)
        .map_err(|_| CompleteError::OutOfMemory)
    }

    fn complete_value(
      partial: Self::PartialValue,
      budget: &mut Budget,
    ) -> Result<Self, CompleteError> {
      Self::complete(partial, budget)
    }
  }

  impl<'de, F, M, T> Decode<'de, F, ListMarker<M>> for Arc<[T]>
  where
    F: Flavor,
    M: Wire<F>,
    T: Decode<'de, F, M> + Clone,
  {
    fn decode(r: &mut F::Reader<'de>, cx: &mut DecodeCx<'_, F>) -> Result<Self, DecodeError> {
      let at = F::offset(r);
      let mut items = Vec::new();
      let charged_final = {
        let mut sink = SliceSink {
          items: &mut items,
          charged_final: false,
        };
        F::read_list::<M, _, _>(r, &mut Each::new(T::null, T::decode, &mut sink), cx)?;
        sink.charged_final
      };
      if !charged_final {
        let bytes = slice_bytes::<T>(items.len())
          .ok_or(DecodeError::new(DecodeErrorKind::MemoryLimit, at))?;
        cx.budget().charge_elements(1, bytes, at)?;
      }
      try_arc_slice(items, at)
    }

    fn merge(self, r: &mut F::Reader<'de>, cx: &mut DecodeCx<'_, F>) -> Result<Self, DecodeError> {
      let at = F::offset(r);
      let more = <Vec<T> as Decode<'de, F, ListMarker<M>>>::decode(r, cx)?;
      if more.is_empty() {
        return Ok(self);
      }
      if self.is_empty() {
        let bytes =
          slice_bytes::<T>(more.len()).ok_or(DecodeError::new(DecodeErrorKind::MemoryLimit, at))?;
        cx.budget().charge_elements(1, bytes, at)?;
        return try_arc_slice(more, at);
      }
      let total = self
        .len()
        .checked_add(more.len())
        .ok_or(DecodeError::new(DecodeErrorKind::MemoryLimit, at))?;
      let cost = slice_build_bytes::<T>(total, at)?;
      cx.budget().charge_elements(1, cost, at)?;
      let mut joined = Vec::new();
      joined
        .try_reserve_exact(total)
        .map_err(|_| DecodeError::new(DecodeErrorKind::OutOfMemory, at))?;
      joined.extend(self.iter().cloned());
      joined.extend(more);
      try_arc_slice(joined, at)
    }
  }

  impl<'de, F, M, T> PartialDecode<'de, F, ListMarker<M>> for Arc<[T]>
  where
    F: Flavor,
    M: Wire<F>,
    T: PartialDecode<'de, F, M> + Clone,
  {
    fn partial_decode(
      r: &mut F::Reader<'de>,
      sel: &M::Selector,
      cx: &mut DecodeCx<'_, F>,
    ) -> Result<Self, DecodeError> {
      let at = F::offset(r);
      let mut items = Vec::new();
      let charged_final = {
        let mut sink = SliceSink {
          items: &mut items,
          charged_final: false,
        };
        let one = |r: &mut F::Reader<'de>, cx: &mut DecodeCx<'_, F>| T::partial_decode(r, sel, cx);
        F::read_list::<M, _, _>(r, &mut Each::new(T::null, one, &mut sink), cx)?;
        sink.charged_final
      };
      if !charged_final {
        let bytes = slice_bytes::<T>(items.len())
          .ok_or(DecodeError::new(DecodeErrorKind::MemoryLimit, at))?;
        cx.budget().charge_elements(1, bytes, at)?;
      }
      try_arc_slice(items, at)
    }

    fn partial_merge(
      self,
      r: &mut F::Reader<'de>,
      sel: &M::Selector,
      cx: &mut DecodeCx<'_, F>,
    ) -> Result<Self, DecodeError> {
      let at = F::offset(r);
      let more = <Vec<T> as PartialDecode<'de, F, ListMarker<M>>>::partial_decode(r, sel, cx)?;
      if more.is_empty() {
        return Ok(self);
      }
      if self.is_empty() {
        let bytes =
          slice_bytes::<T>(more.len()).ok_or(DecodeError::new(DecodeErrorKind::MemoryLimit, at))?;
        cx.budget().charge_elements(1, bytes, at)?;
        return try_arc_slice(more, at);
      }
      let total = self
        .len()
        .checked_add(more.len())
        .ok_or(DecodeError::new(DecodeErrorKind::MemoryLimit, at))?;
      let cost = slice_build_bytes::<T>(total, at)?;
      cx.budget().charge_elements(1, cost, at)?;
      let mut joined = Vec::new();
      joined
        .try_reserve_exact(total)
        .map_err(|_| DecodeError::new(DecodeErrorKind::OutOfMemory, at))?;
      joined.extend(self.iter().cloned());
      joined.extend(more);
      try_arc_slice(joined, at)
    }
  }

  impl<'a, F: Flavor, T: Clone> Grow<'a, F, T> for Arc<[T]> {
    type Growing = (Vec<T>, usize);

    #[inline]
    fn begin(
      item: T,
      at: usize,
      _: F::Record<'a>,
      cx: &mut DecodeCx<'_, F>,
    ) -> Result<(Vec<T>, usize), DecodeError> {
      let mut items = Vec::new();
      cx.budget().make_room(&mut items, 1, at)?;
      push(&mut items, item, at)?;
      Ok((items, at))
    }

    fn resume(self, at: usize, cx: &mut DecodeCx<'_, F>) -> Result<(Vec<T>, usize), DecodeError> {
      let mut items = Vec::new();
      if !self.is_empty() {
        cx.budget().make_exact_room(&mut items, self.len(), at)?;
        items.extend(self.iter().cloned());
      }
      Ok((items, at))
    }

    #[inline]
    fn grow(
      growing: &mut (Vec<T>, usize),
      item: T,
      at: usize,
      _: F::Record<'a>,
      cx: &mut DecodeCx<'_, F>,
    ) -> Result<(), DecodeError> {
      cx.budget().make_room(&mut growing.0, 1, at)?;
      push(&mut growing.0, item, at)
    }

    fn join(
      growing: &mut (Vec<T>, usize),
      more: Self,
      at: usize,
      _: F::Record<'a>,
      cx: &mut DecodeCx<'_, F>,
    ) -> Result<(), DecodeError> {
      if more.is_empty() {
        return Ok(());
      }
      cx.budget().make_room(&mut growing.0, more.len(), at)?;
      growing.0.extend(more.iter().cloned());
      Ok(())
    }

    fn close(
      growing: (Vec<T>, usize),
      _: usize,
      cx: &mut DecodeCx<'_, F>,
    ) -> Result<Self, DecodeError> {
      let (items, started) = growing;
      let bytes = slice_bytes::<T>(items.len())
        .ok_or(DecodeError::new(DecodeErrorKind::MemoryLimit, started))?;
      cx.budget().charge_elements(1, bytes, started)?;
      try_arc_slice(items, started)
    }
  }

  impl<F: Flavor, T, L: IntoOwnedList<F, T>> IntoOwnedShape<F, Arc<[T]>> for L {
    fn to_owned_shape(&self, cx: &mut DecodeCx<'_, F>) -> Result<Arc<[T]>, DecodeError> {
      let count = <L as IntoOwnedList<F, T>>::len(self);
      let final_bytes =
        slice_bytes::<T>(count).ok_or(DecodeError::new(DecodeErrorKind::MemoryLimit, 0))?;
      let total = count
        .checked_mul(size_of::<T>())
        .and_then(|vec_bytes| vec_bytes.checked_add(final_bytes))
        .ok_or(DecodeError::new(DecodeErrorKind::MemoryLimit, 0))?;
      cx.charge_copy(1, total)?;
      let mut items = Vec::new();
      items
        .try_reserve_exact(count)
        .map_err(|_| DecodeError::new(DecodeErrorKind::OutOfMemory, 0))?;
      <L as IntoOwnedList<F, T>>::each_owned(self, cx, |item| push(&mut items, item, 0))?;
      try_arc_slice(items, 0)
    }
  }

  list_shape!([] Arc<[T]>, Global, [
    T: Clone,
    <T as OwnedShape>::Partial: Clone,
  ]);

  // `triomphe::Arc<[u8]>` under `BytesMarker` (`Encode`/`PartialEncode` come from `points_to!`).
  impl<'de> Decode<'de, Brina, BytesMarker> for Arc<[u8]> {
    fn decode(r: &mut Reader<'de>, cx: &mut DecodeCx<'_, Brina>) -> Result<Self, DecodeError> {
      let at = r.offset();
      let bytes = <&'de [u8] as Decode<'de, Brina, BytesMarker>>::decode(r, cx)?;
      let cost =
        slice_bytes::<u8>(bytes.len()).ok_or(DecodeError::new(DecodeErrorKind::MemoryLimit, at))?;
      cx.budget().charge_elements(1, cost, at)?;
      Arc::try_from_header_and_slice((), bytes)
        .map(Into::into)
        .map_err(|_| DecodeError::new(DecodeErrorKind::OutOfMemory, at))
    }
  }

  leaf_partial_decode!([] Brina, BytesMarker, Arc<[u8]>, Global);
}
