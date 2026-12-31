//! Heap-allocated slices behind `Box`, `Rc` and `Arc`.
//!
//! `Selectable`, `Encodable`, `Encode` and `PartialEncode` come from the `?Sized` pointer impls
//! over `[T]` (and `[u8]` under `BytesMarker`). `Box<[T], A>` is read under its own allocator `A`
//! without reallocating when built from an exact-capacity `Vec`; `Rc<[T]>` and `Arc<[T]>` are
//! read under [`Global`] alone and require `T: Clone`.
//!
//! Streamed elements grow in a `Vec` and turn into the slice once when the field closes. For
//! `Rc<[T]>` and `Arc<[T]>`, closing charges the reference-counted block beside the growing `Vec`.
//! Under [`ProtobufMerge`](crate::context::DuplicateFieldPolicy::ProtobufMerge), a nested message
//! that arrives in many bodies opens and closes its shared slice once per body (cloning on
//! resume), and a slice merged through [`Decode::merge`] (such as at
//! a type parameter, in an `Option`, or behind a pointer) copies on each record and charges the
//! whole new room.

#[cfg(target_has_atomic = "ptr")]
use std::sync::Arc;
use std::{boxed::Box, rc::Rc, vec::Vec};

use crate::{
  alloc::{Allocator, Global},
  codec::{Decode, Each, EachRef, Grow, PartialDecode, Put},
  context::DecodeCx,
  error::{CompleteError, DecodeError, DecodeErrorKind, KeepError},
  flavor::Flavor,
  limits::Budget,
  marker::{ListMarker, Wire},
  shape::{
    Complete, IntoOwnedList, IntoOwnedShape, Keep, OwnedShape,
    list::{list_shape, push},
  },
};

/// How many bytes an `Rc<[T]>` or `Arc<[T]>` allocates for `count` elements: its two reference
/// counts and the slice behind them, padded to alignment.
#[inline]
pub(crate) fn slice_counted_bytes<T>(count: usize) -> Option<usize> {
  crate::limits::header_and_items::<[usize; 2], T>(count, 0).ok()
}

/// Total bytes allocated when assembling a new `Rc<[T]>` or `Arc<[T]>` through an exact-capacity
/// temporary `Vec<T>`: both the temporary buffer and the final reference-counted slice.
#[inline]
fn slice_build_bytes<T>(count: usize, at: usize) -> Result<usize, DecodeError> {
  let final_bytes =
    slice_counted_bytes::<T>(count).ok_or(DecodeError::new(DecodeErrorKind::MemoryLimit, at))?;
  count
    .checked_mul(size_of::<T>())
    .and_then(|vec_bytes| vec_bytes.checked_add(final_bytes))
    .ok_or(DecodeError::new(DecodeErrorKind::MemoryLimit, at))
}

/// Converts `vec` into a `Box<[T], A>` without aborting on OOM. When `len == capacity` this
/// performs no allocation and charges nothing; otherwise it charges and allocates a fresh
/// exact-capacity `Vec` first.
pub(crate) fn into_boxed_slice<T, A: Allocator + Clone, B>(
  vec: Vec<T, A>,
  at: usize,
  budget: &mut Budget<B>,
) -> Result<Box<[T], A>, DecodeError> {
  if vec.len() == vec.capacity() {
    return Ok(vec.into_boxed_slice());
  }
  budget.charge_elements(vec.len(), size_of::<T>(), at)?;
  let mut exact = Vec::new_in(vec.allocator().clone());
  exact
    .try_reserve_exact(vec.len())
    .map_err(|_| DecodeError::new(DecodeErrorKind::OutOfMemory, at))?;
  exact.extend(vec);
  Ok(exact.into_boxed_slice())
}

/// Same as [`into_boxed_slice`], reporting [`CompleteError::OutOfMemory`].
fn into_boxed_slice_complete<T, A: Allocator + Clone>(
  vec: Vec<T, A>,
) -> Result<Box<[T], A>, CompleteError> {
  if vec.len() == vec.capacity() {
    return Ok(vec.into_boxed_slice());
  }
  let mut exact = Vec::new_in(vec.allocator().clone());
  exact
    .try_reserve_exact(vec.len())
    .map_err(|_| CompleteError::OutOfMemory)?;
  exact.extend(vec);
  Ok(exact.into_boxed_slice())
}

/// Concatenates `this` and `more` into one boxed slice, charging the whole new room before
/// reallocating and copying.
fn join_boxed<T, A: Allocator + Clone, B>(
  this: Box<[T], A>,
  mut more: Vec<T, A>,
  at: usize,
  budget: &mut Budget<B>,
) -> Result<Box<[T], A>, DecodeError> {
  if more.is_empty() {
    return Ok(this);
  }
  if this.is_empty() {
    return into_boxed_slice(more, at, budget);
  }
  let total = this
    .len()
    .checked_add(more.len())
    .ok_or(DecodeError::new(DecodeErrorKind::MemoryLimit, at))?;
  budget.charge_elements(total, size_of::<T>(), at)?;
  let mut list = Vec::from(this);
  list
    .try_reserve_exact(more.len())
    .map_err(|_| DecodeError::new(DecodeErrorKind::OutOfMemory, at))?;
  list.append(&mut more);
  into_boxed_slice(list, at, budget)
}

impl<T, A: Allocator> EachRef<T> for Box<[T], A> {
  #[inline]
  fn each<X>(&self, f: impl FnMut(&T) -> Result<(), X>) -> Result<(), X> {
    self.iter().try_for_each(f)
  }
}

impl<T: OwnedShape, A: Allocator> OwnedShape for Box<[T], A> {
  type Partial = Box<[T::Partial], A>;
  type PartialValue = Box<[T::Partial], A>;
}

impl<T: Complete<A>, A: Allocator + Clone> Complete<A> for Box<[T], A> {
  fn into_partial(self, budget: &mut Budget<A>) -> Result<Self::Partial, CompleteError> {
    let list = Vec::from(self);
    let mapped = T::list_into_partial(list, budget)?;
    into_boxed_slice_complete(mapped)
  }

  fn into_partial_value(
    self,
    budget: &mut Budget<A>,
  ) -> Result<Option<Self::PartialValue>, CompleteError> {
    Complete::into_partial(self, budget).map(Some)
  }

  fn complete(partial: Self::Partial, budget: &mut Budget<A>) -> Result<Self, CompleteError> {
    let list = Vec::from(partial);
    let mapped = T::complete_list(list, budget)?;
    into_boxed_slice_complete(mapped)
  }

  fn complete_value(
    partial: Self::PartialValue,
    budget: &mut Budget<A>,
  ) -> Result<Self, CompleteError> {
    Self::complete(partial, budget)
  }
}

impl<S, R: Keep<S>, A: Allocator> Keep<S> for Box<[R], A> {
  fn keep(&mut self, sel: &S, budget: &mut Budget) -> Result<(), KeepError> {
    self.iter_mut().try_for_each(|item| item.keep(sel, budget))
  }
}

impl<'de, F, M, T, A> Decode<'de, F, ListMarker<M>, A> for Box<[T], A>
where
  F: Flavor,
  M: Wire<F>,
  T: Decode<'de, F, M, A>,
  A: Allocator + Clone,
{
  fn decode(r: &mut F::Reader<'de>, cx: &mut DecodeCx<'_, F, A>) -> Result<Self, DecodeError> {
    let at = F::offset(r);
    let items = <Vec<T, A> as Decode<'de, F, ListMarker<M>, A>>::decode(r, cx)?;
    into_boxed_slice(items, at, cx.budget())
  }

  fn merge(self, r: &mut F::Reader<'de>, cx: &mut DecodeCx<'_, F, A>) -> Result<Self, DecodeError> {
    let at = F::offset(r);
    let more = <Vec<T, A> as Decode<'de, F, ListMarker<M>, A>>::decode(r, cx)?;
    join_boxed(self, more, at, cx.budget())
  }
}

impl<'de, F, M, T, A> PartialDecode<'de, F, ListMarker<M>, A> for Box<[T], A>
where
  F: Flavor,
  M: Wire<F>,
  T: PartialDecode<'de, F, M, A>,
  A: Allocator + Clone,
{
  fn partial_decode(
    r: &mut F::Reader<'de>,
    sel: &M::Selector,
    cx: &mut DecodeCx<'_, F, A>,
  ) -> Result<Self, DecodeError> {
    let at = F::offset(r);
    let items = <Vec<T, A> as PartialDecode<'de, F, ListMarker<M>, A>>::partial_decode(r, sel, cx)?;
    into_boxed_slice(items, at, cx.budget())
  }

  fn partial_merge(
    self,
    r: &mut F::Reader<'de>,
    sel: &M::Selector,
    cx: &mut DecodeCx<'_, F, A>,
  ) -> Result<Self, DecodeError> {
    let at = F::offset(r);
    let more = <Vec<T, A> as PartialDecode<'de, F, ListMarker<M>, A>>::partial_decode(r, sel, cx)?;
    join_boxed(self, more, at, cx.budget())
  }
}

impl<'a, F: Flavor, T, A: Allocator + Clone> Grow<'a, F, T, A> for Box<[T], A> {
  type Growing = (Vec<T, A>, usize);

  #[inline]
  fn begin(
    item: T,
    at: usize,
    _: F::Record<'a>,
    cx: &mut DecodeCx<'_, F, A>,
  ) -> Result<(Vec<T, A>, usize), DecodeError> {
    let mut list = cx.budget().list();
    cx.budget().make_room(&mut list, 1, at)?;
    push(&mut list, item, at)?;
    Ok((list, at))
  }

  #[inline]
  fn resume(
    self,
    at: usize,
    _: &mut DecodeCx<'_, F, A>,
  ) -> Result<(Vec<T, A>, usize), DecodeError> {
    Ok((Vec::from(self), at))
  }

  #[inline]
  fn grow(
    growing: &mut (Vec<T, A>, usize),
    item: T,
    at: usize,
    _: F::Record<'a>,
    cx: &mut DecodeCx<'_, F, A>,
  ) -> Result<(), DecodeError> {
    cx.budget().make_room(&mut growing.0, 1, at)?;
    push(&mut growing.0, item, at)
  }

  #[inline]
  fn join(
    growing: &mut (Vec<T, A>, usize),
    more: Self,
    at: usize,
    _: F::Record<'a>,
    cx: &mut DecodeCx<'_, F, A>,
  ) -> Result<(), DecodeError> {
    let more = Vec::from(more);
    if more.is_empty() {
      return Ok(());
    }
    if growing.0.is_empty() {
      growing.0 = more;
      return Ok(());
    }
    let combined = crate::shape::list::add(
      core::mem::replace(&mut growing.0, cx.budget().list()),
      more,
      at,
      cx.budget(),
    )?;
    growing.0 = combined;
    Ok(())
  }

  #[inline]
  fn close(
    growing: (Vec<T, A>, usize),
    _: usize,
    cx: &mut DecodeCx<'_, F, A>,
  ) -> Result<Self, DecodeError> {
    into_boxed_slice(growing.0, growing.1, cx.budget())
  }
}

impl<F, T, L, A> IntoOwnedShape<F, Box<[T], A>, A> for L
where
  F: Flavor,
  L: IntoOwnedList<F, T, A>,
  A: Allocator + Clone,
{
  fn to_owned_shape(&self, cx: &mut DecodeCx<'_, F, A>) -> Result<Box<[T], A>, DecodeError> {
    let list = <L as IntoOwnedShape<F, Vec<T, A>, A>>::to_owned_shape(self, cx)?;
    into_boxed_slice(list, 0, cx.budget())
  }
}

list_shape!([, A: Allocator + Clone] Box<[T], A>, A, []);

/// A list sink that charges both the temporary `Vec<T>` and the final reference-counted slice
/// before allocating when the count is known ahead of time.
struct CountedSliceSink<'v, T> {
  items: &'v mut Vec<T>,
  charged_final: bool,
}

impl<T> Put<T> for &mut CountedSliceSink<'_, T> {
  #[inline]
  fn reserve<B>(&mut self, n: usize, at: usize, budget: &mut Budget<B>) -> Result<(), DecodeError> {
    let total = slice_build_bytes::<T>(n, at)?;
    // Charge both allocations together so a refusal happens before either is made.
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

/// Shared reference-counted slices `Rc<[T]>` and `Arc<[T]>`. They take memory from [`Global`]
/// alone; std has no fallible constructor for them.
macro_rules! shared_slice {
  ($ptr:ident) => {
    impl<T> EachRef<T> for $ptr<[T]> {
      #[inline]
      fn each<X>(&self, f: impl FnMut(&T) -> Result<(), X>) -> Result<(), X> {
        self.iter().try_for_each(f)
      }
    }

    impl<S, R: Keep<S> + Clone> Keep<S> for $ptr<[R]> {
      fn keep(&mut self, sel: &S, budget: &mut Budget) -> Result<(), KeepError> {
        if let Some(slice) = $ptr::get_mut(self) {
          return slice
            .iter_mut()
            .try_for_each(|item| item.keep(sel, budget));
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
        *self = $ptr::from(cloned);
        Ok(())
      }
    }

    impl<T> OwnedShape for $ptr<[T]>
    where
      T: OwnedShape + Clone,
      T::Partial: Clone,
    {
      type Partial = $ptr<[T::Partial]>;
      type PartialValue = $ptr<[T::Partial]>;
    }

    impl<T> Complete for $ptr<[T]>
    where
      T: Complete + Clone,
      T::Partial: Clone,
    {
      fn into_partial(self, budget: &mut Budget) -> Result<Self::Partial, CompleteError> {
        let count = self.len();
        let old = slice_counted_bytes::<T>(count).unwrap_or(usize::MAX);
        let new = slice_counted_bytes::<T::Partial>(count).ok_or(CompleteError::MemoryLimit)?;
        budget.charge_growth_of(old, new)?;
        let mut mapped = Vec::new();
        mapped
          .try_reserve_exact(count)
          .map_err(|_| CompleteError::OutOfMemory)?;
        for item in self.iter().cloned() {
          mapped.push(item.into_partial(budget)?);
        }
        Ok($ptr::from(mapped))
      }

      fn into_partial_value(
        self,
        budget: &mut Budget,
      ) -> Result<Option<Self::PartialValue>, CompleteError> {
        Complete::into_partial(self, budget).map(Some)
      }

      fn complete(partial: Self::Partial, budget: &mut Budget) -> Result<Self, CompleteError> {
        let count = partial.len();
        let old = slice_counted_bytes::<T::Partial>(count).unwrap_or(usize::MAX);
        let new = slice_counted_bytes::<T>(count).ok_or(CompleteError::MemoryLimit)?;
        budget.charge_growth_of(old, new)?;
        let mut mapped = Vec::new();
        mapped
          .try_reserve_exact(count)
          .map_err(|_| CompleteError::OutOfMemory)?;
        for item in partial.iter().cloned() {
          mapped.push(T::complete(item, budget)?);
        }
        Ok($ptr::from(mapped))
      }

      fn complete_value(
        partial: Self::PartialValue,
        budget: &mut Budget,
      ) -> Result<Self, CompleteError> {
        Self::complete(partial, budget)
      }
    }

    impl<'de, F, M, T> Decode<'de, F, ListMarker<M>> for $ptr<[T]>
    where
      F: Flavor,
      M: Wire<F>,
      T: Decode<'de, F, M> + Clone,
    {
      fn decode(r: &mut F::Reader<'de>, cx: &mut DecodeCx<'_, F>) -> Result<Self, DecodeError> {
        let at = F::offset(r);
        let mut items = Vec::new();
        let charged_final = {
          let mut sink = CountedSliceSink {
            items: &mut items,
            charged_final: false,
          };
          F::read_list::<M, _, _>(r, &mut Each::new(T::null, T::decode, &mut sink), cx)?;
          sink.charged_final
        };
        if !charged_final {
          let bytes = slice_counted_bytes::<T>(items.len())
            .ok_or(DecodeError::new(DecodeErrorKind::MemoryLimit, at))?;
          cx.budget().charge_elements(1, bytes, at)?;
        }
        Ok($ptr::from(items))
      }

      fn merge(self, r: &mut F::Reader<'de>, cx: &mut DecodeCx<'_, F>) -> Result<Self, DecodeError> {
        let at = F::offset(r);
        let more = <Vec<T> as Decode<'de, F, ListMarker<M>>>::decode(r, cx)?;
        if more.is_empty() {
          return Ok(self);
        }
        if self.is_empty() {
          let bytes = slice_counted_bytes::<T>(more.len())
            .ok_or(DecodeError::new(DecodeErrorKind::MemoryLimit, at))?;
          cx.budget().charge_elements(1, bytes, at)?;
          return Ok($ptr::from(more));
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
        Ok($ptr::from(joined))
      }
    }

    impl<'de, F, M, T> PartialDecode<'de, F, ListMarker<M>> for $ptr<[T]>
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
          let mut sink = CountedSliceSink {
            items: &mut items,
            charged_final: false,
          };
          let one = |r: &mut F::Reader<'de>, cx: &mut DecodeCx<'_, F>| T::partial_decode(r, sel, cx);
          F::read_list::<M, _, _>(r, &mut Each::new(T::null, one, &mut sink), cx)?;
          sink.charged_final
        };
        if !charged_final {
          let bytes = slice_counted_bytes::<T>(items.len())
            .ok_or(DecodeError::new(DecodeErrorKind::MemoryLimit, at))?;
          cx.budget().charge_elements(1, bytes, at)?;
        }
        Ok($ptr::from(items))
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
          let bytes = slice_counted_bytes::<T>(more.len())
            .ok_or(DecodeError::new(DecodeErrorKind::MemoryLimit, at))?;
          cx.budget().charge_elements(1, bytes, at)?;
          return Ok($ptr::from(more));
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
        Ok($ptr::from(joined))
      }
    }

    impl<'a, F: Flavor, T: Clone> Grow<'a, F, T> for $ptr<[T]> {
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

      fn resume(
        self,
        at: usize,
        cx: &mut DecodeCx<'_, F>,
      ) -> Result<(Vec<T>, usize), DecodeError> {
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
        let bytes = slice_counted_bytes::<T>(items.len())
          .ok_or(DecodeError::new(DecodeErrorKind::MemoryLimit, started))?;
        cx.budget().charge_elements(1, bytes, started)?;
        Ok($ptr::from(items))
      }
    }

    impl<F: Flavor, T, L: IntoOwnedList<F, T>> IntoOwnedShape<F, $ptr<[T]>> for L {
      fn to_owned_shape(&self, cx: &mut DecodeCx<'_, F>) -> Result<$ptr<[T]>, DecodeError> {
        let count = <L as IntoOwnedList<F, T>>::len(self);
        let final_bytes = slice_counted_bytes::<T>(count)
          .ok_or(DecodeError::new(DecodeErrorKind::MemoryLimit, 0))?;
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
        Ok($ptr::from(items))
      }
    }

    list_shape!([] $ptr<[T]>, Global, [
      T: Clone,
      <T as OwnedShape>::Partial: Clone,
    ]);
  };
}

shared_slice!(Rc);
#[cfg(target_has_atomic = "ptr")]
shared_slice!(Arc);
