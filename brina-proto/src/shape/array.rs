//! Fixed-length arrays `[T; N]`.
//!
//! Without a label an array is a list of its elements, and is read under every allocator because
//! the array itself takes no heap memory. An input with more than `N` elements is refused with
//! [`DecodeErrorKind::CapacityExceeded`], and one with fewer than `N` elements with
//! [`DecodeErrorKind::Rejected`].
//!
//! Both packed and streamed forms are accepted. A packed record must contain all `N` elements
//! (a short packed record is refused immediately and cannot be completed by later records).
//! Streamed elements accumulate in `ArraySlots<T, N>` and check at [`Grow::close`] that
//! exactly `N` arrived. Joining a second packed record onto a non-empty array is refused with
//! [`DecodeErrorKind::CapacityExceeded`]; `[T; 0]` accepts another empty packed record. The
//! borrowed shape is a list of any length; `to_owned_shape` asks for `N`.

use core::mem::{ManuallyDrop, MaybeUninit};

use crate::{
  codec::{Decode, Each, Grow, PartialDecode, Put},
  context::DecodeCx,
  error::{CompleteError, DecodeError, DecodeErrorKind, KeepError, Rejected},
  flavor::Flavor,
  limits::Budget,
  marker::{ListMarker, Wire},
  shape::{Complete, IntoOwnedList, IntoOwnedShape, Keep, OwnedShape, list::list},
};

const FEWER_ELEMENTS: &str = "fewer elements than the array holds";

list!([, const N: usize] [T; N]);

/// Intermediate growing buffer for a streamed fixed-length array `[T; N]`.
///
/// Stores elements in `[MaybeUninit<T>; N]` so the slot has the same footprint as `[T; N]` rather
/// than doubling the stack frame with `[Option<T>; N]`.
#[doc(hidden)]
pub struct ArraySlots<T, const N: usize> {
  // INVARIANT: `filled <= N`, and `slots[..filled]` are initialised while `slots[filled..]` are
  // uninitialised. Only `new`, `from_array`, `push`, `into_array`, and `Drop::drop` touch `slots`
  // or `filled`.
  slots: [MaybeUninit<T>; N],
  filled: usize,
  started: usize,
}

impl<T, const N: usize> Drop for ArraySlots<T, N> {
  #[allow(
    unsafe_code,
    reason = "drops only the initialised prefix of uninitialised array slots"
  )]
  fn drop(&mut self) {
    let filled = self.filled;
    // Clear `filled` first so a panicking element destructor cannot leave a dropped prefix marked
    // as initialised.
    self.filled = 0;
    // SAFETY: by the type invariant, `filled <= N` and every slot in `slots[..filled]` is
    // initialised. `self.filled` is now 0 and `Drop::drop` has exclusive access to `self`, so
    // none of those elements can be read or dropped again.
    unsafe {
      core::ptr::drop_in_place(core::ptr::slice_from_raw_parts_mut(
        self.slots.as_mut_ptr().cast::<T>(),
        filled,
      ));
    }
  }
}

impl<T, const N: usize> ArraySlots<T, N> {
  const fn new(started: usize) -> Self {
    Self {
      slots: [const { MaybeUninit::uninit() }; N],
      filled: 0,
      started,
    }
  }

  #[inline]
  fn from_array(array: [T; N], started: usize) -> Self {
    Self {
      slots: array.map(MaybeUninit::new),
      filled: N,
      started,
    }
  }

  fn push(&mut self, item: T, at: usize) -> Result<(), DecodeError> {
    let Some(slot) = self.slots.get_mut(self.filled) else {
      return Err(DecodeError::new(DecodeErrorKind::CapacityExceeded, at));
    };
    slot.write(item);
    self.filled += 1;
    Ok(())
  }

  #[inline]
  #[allow(
    unsafe_code,
    reason = "moves an initialised `[MaybeUninit<T>; N]` out as `[T; N]` without extra stack space"
  )]
  fn into_array(self, short: DecodeErrorKind, at: usize) -> Result<[T; N], DecodeError> {
    if self.filled != N {
      return Err(DecodeError::new(short, at));
    }
    let this = ManuallyDrop::new(self);
    // SAFETY: `this.filled == N` was checked above, so by the type invariant all `N` elements of
    // `this.slots` are initialised. `MaybeUninit<T>` is `#[repr(transparent)]`, so
    // `[MaybeUninit<T>; N]` has the exact layout of `[T; N]`. `ManuallyDrop` stops
    // `ArraySlots::drop` from running on the moved elements.
    Ok(unsafe { this.slots.as_ptr().cast::<[T; N]>().read() })
  }

  #[inline]
  fn close(self) -> Result<[T; N], DecodeError> {
    let started = self.started;
    self.into_array(
      DecodeErrorKind::Rejected(Rejected::new(FEWER_ELEMENTS)),
      started,
    )
  }
}

impl<'a, F: Flavor, T, A, const N: usize> Grow<'a, F, T, A> for [T; N] {
  type Growing = ArraySlots<T, N>;

  #[inline]
  fn begin(
    item: T,
    at: usize,
    _: F::Record<'a>,
    _: &mut DecodeCx<'_, F, A>,
  ) -> Result<ArraySlots<T, N>, DecodeError> {
    let mut slots = ArraySlots::new(at);
    slots.push(item, at)?;
    Ok(slots)
  }

  #[inline]
  fn resume(self, at: usize, _: &mut DecodeCx<'_, F, A>) -> Result<ArraySlots<T, N>, DecodeError> {
    Ok(ArraySlots::from_array(self, at))
  }

  #[inline]
  fn grow(
    growing: &mut ArraySlots<T, N>,
    item: T,
    at: usize,
    _: F::Record<'a>,
    _: &mut DecodeCx<'_, F, A>,
  ) -> Result<(), DecodeError> {
    growing.push(item, at)
  }

  #[inline]
  fn join(
    _: &mut ArraySlots<T, N>,
    _: Self,
    at: usize,
    _: F::Record<'a>,
    _: &mut DecodeCx<'_, F, A>,
  ) -> Result<(), DecodeError> {
    if N == 0 {
      return Ok(());
    }
    // A packed record for a non-empty `[T; N]` is already full, so joining a second one exceeds
    // its capacity.
    Err(DecodeError::new(DecodeErrorKind::CapacityExceeded, at))
  }

  #[inline]
  fn close(
    growing: ArraySlots<T, N>,
    _: usize,
    _: &mut DecodeCx<'_, F, A>,
  ) -> Result<Self, DecodeError> {
    growing.close()
  }
}

/// Maps each element of `array` through `f`, stopping at the first error.
fn map_array<T, U, const N: usize>(
  array: [T; N],
  mut f: impl FnMut(T) -> Result<U, CompleteError>,
) -> Result<[U; N], CompleteError> {
  let mut out: [Option<U>; N] = [const { None }; N];
  for (slot, item) in out.iter_mut().zip(array) {
    *slot = Some(f(item)?);
  }
  Ok(out.map(|slot| slot.expect("every slot of the array was filled")))
}

impl<T: OwnedShape, const N: usize> OwnedShape for [T; N] {
  type Partial = [T::Partial; N];
  type PartialValue = [T::Partial; N];
}

impl<T: Complete<A>, A, const N: usize> Complete<A> for [T; N] {
  fn into_partial(self, budget: &mut Budget<A>) -> Result<Self::Partial, CompleteError> {
    map_array(self, |item| item.into_partial(budget))
  }

  fn into_partial_value(
    self,
    budget: &mut Budget<A>,
  ) -> Result<Option<Self::PartialValue>, CompleteError> {
    map_array(self, |item| item.into_partial(budget)).map(Some)
  }

  fn complete(partial: Self::Partial, budget: &mut Budget<A>) -> Result<Self, CompleteError> {
    map_array(partial, |item| T::complete(item, budget))
  }

  fn complete_value(
    partial: Self::PartialValue,
    budget: &mut Budget<A>,
  ) -> Result<Self, CompleteError> {
    map_array(partial, |item| T::complete(item, budget))
  }
}

impl<S, R: Keep<S>, const N: usize> Keep<S> for [R; N] {
  fn keep(&mut self, sel: &S, budget: &mut Budget) -> Result<(), KeepError> {
    self.iter_mut().try_for_each(|item| item.keep(sel, budget))
  }
}

/// Fills an array of `N` elements from a list sink.
struct ArraySink<T, const N: usize> {
  slots: ArraySlots<T, N>,
}

impl<T, const N: usize> ArraySink<T, N> {
  const fn new() -> Self {
    Self {
      slots: ArraySlots::new(0),
    }
  }

  #[inline]
  fn finish(self, at: usize) -> Result<[T; N], DecodeError> {
    self.slots.into_array(DecodeErrorKind::LengthMismatch, at)
  }
}

impl<T, const N: usize> Put<T> for &mut ArraySink<T, N> {
  #[inline]
  fn reserve<A>(&mut self, n: usize, at: usize, _: &mut Budget<A>) -> Result<(), DecodeError> {
    if n > N {
      return Err(DecodeError::new(DecodeErrorKind::CapacityExceeded, at));
    }
    if n < N {
      return Err(DecodeError::new(
        DecodeErrorKind::Rejected(Rejected::new("fewer elements than the array holds")),
        at,
      ));
    }
    Ok(())
  }

  #[inline]
  fn room_for<A>(&mut self, _: &T, at: usize, _: &mut Budget<A>) -> Result<(), DecodeError> {
    if self.slots.filled >= N {
      return Err(DecodeError::new(DecodeErrorKind::CapacityExceeded, at));
    }
    Ok(())
  }

  #[inline]
  fn put(&mut self, item: T, at: usize) -> Result<(), DecodeError> {
    self.slots.push(item, at)
  }
}

/// A sink that accepts only an empty list, for merging into an already full `[T; N]`.
struct EmptyOnly;

impl<T> Put<T> for EmptyOnly {
  #[inline]
  fn reserve<A>(&mut self, n: usize, at: usize, _: &mut Budget<A>) -> Result<(), DecodeError> {
    if n > 0 {
      return Err(DecodeError::new(DecodeErrorKind::CapacityExceeded, at));
    }
    Ok(())
  }

  #[inline]
  fn room_for<A>(&mut self, _: &T, at: usize, _: &mut Budget<A>) -> Result<(), DecodeError> {
    Err(DecodeError::new(DecodeErrorKind::CapacityExceeded, at))
  }

  #[inline]
  fn put(&mut self, _: T, at: usize) -> Result<(), DecodeError> {
    Err(DecodeError::new(DecodeErrorKind::CapacityExceeded, at))
  }
}

impl<'de, F, M, T, A, const N: usize> Decode<'de, F, ListMarker<M>, A> for [T; N]
where
  F: Flavor,
  M: Wire<F>,
  T: Decode<'de, F, M, A>,
{
  fn decode(r: &mut F::Reader<'de>, cx: &mut DecodeCx<'_, F, A>) -> Result<Self, DecodeError> {
    let at = F::offset(r);
    let mut sink = ArraySink::<T, N>::new();
    F::read_list::<M, _, _>(r, &mut Each::new(T::null, T::decode, &mut sink), cx)?;
    sink.finish(at)
  }

  fn merge(self, r: &mut F::Reader<'de>, cx: &mut DecodeCx<'_, F, A>) -> Result<Self, DecodeError> {
    F::read_list::<M, _, _>(r, &mut Each::new(T::null, T::decode, EmptyOnly), cx)?;
    Ok(self)
  }
}

impl<'de, F, M, T, A, const N: usize> PartialDecode<'de, F, ListMarker<M>, A> for [T; N]
where
  F: Flavor,
  M: Wire<F>,
  T: PartialDecode<'de, F, M, A>,
{
  fn partial_decode(
    r: &mut F::Reader<'de>,
    sel: &M::Selector,
    cx: &mut DecodeCx<'_, F, A>,
  ) -> Result<Self, DecodeError> {
    let at = F::offset(r);
    let mut sink = ArraySink::<T, N>::new();
    let one = |r: &mut F::Reader<'de>, cx: &mut DecodeCx<'_, F, A>| T::partial_decode(r, sel, cx);
    F::read_list::<M, _, _>(r, &mut Each::new(T::null, one, &mut sink), cx)?;
    sink.finish(at)
  }

  fn partial_merge(
    self,
    r: &mut F::Reader<'de>,
    sel: &M::Selector,
    cx: &mut DecodeCx<'_, F, A>,
  ) -> Result<Self, DecodeError> {
    let one = |r: &mut F::Reader<'de>, cx: &mut DecodeCx<'_, F, A>| T::partial_decode(r, sel, cx);
    F::read_list::<M, _, _>(r, &mut Each::new(T::null, one, EmptyOnly), cx)?;
    Ok(self)
  }
}

impl<F, T, L, A, const N: usize> IntoOwnedShape<F, [T; N], A> for L
where
  F: Flavor,
  L: IntoOwnedList<F, T, A>,
{
  fn to_owned_shape(&self, cx: &mut DecodeCx<'_, F, A>) -> Result<[T; N], DecodeError> {
    let count = <L as IntoOwnedList<F, T, A>>::len(self);
    if count > N {
      return Err(DecodeError::new(DecodeErrorKind::CapacityExceeded, 0));
    }
    if count < N {
      return Err(DecodeError::new(
        DecodeErrorKind::Rejected(Rejected::new("fewer elements than the array holds")),
        0,
      ));
    }
    let mut sink = ArraySink::<T, N>::new();
    <L as IntoOwnedList<F, T, A>>::each_owned(self, cx, |item| (&mut sink).put(item, 0))?;
    sink.finish(0)
  }
}

#[cfg(any(feature = "std", feature = "alloc"))]
mod owned {
  use crate::{alloc::Allocator, shape::list::list_shape};

  list_shape!([, const N: usize, A: Allocator + Clone] [T; N], A, []);
}

#[cfg(test)]
mod tests {
  use crate::{
    brina::{Brina, Context, Out, Reader, encoding::Fixed32},
    codec::{Decode, Encode},
    context::{DecodeCx, SizeCx, WriteCx},
    error::{DecodeErrorKind, Rejected},
    marker::{BytesMarker, ListMarker, ScalarMarker},
  };

  #[test]
  fn core_only_array_round_trip_and_refusals() {
    let context = Context::default();
    let value = [1_u32, 2];
    let mut buf = [0_u8; 16];
    type M = ListMarker<ScalarMarker<u32, Fixed32>>;
    let mut sizes = SizeCx::new(&context);
    let len = <[u32; 2] as Encode<Brina, M>>::encoded_len(&value, &mut sizes);
    assert_eq!(len, 10);
    let mut wcx = WriteCx::after(sizes).unwrap();
    let mut out = Out::new(&mut buf[..len]);
    <[u32; 2] as Encode<Brina, M>>::encode(&value, &mut out, &mut wcx).unwrap();
    wcx.finish().unwrap();
    assert_eq!(&buf[..len], &[0x09, 0x02, 1, 0, 0, 0, 2, 0, 0, 0]);
    let back = <[u32; 2] as Decode<'_, Brina, M>>::decode(
      &mut Reader::new(&buf[..len]),
      &mut DecodeCx::new(&context),
    )
    .unwrap();
    assert_eq!(back, value);

    // Too many elements -> CapacityExceeded; too few -> Rejected.
    let too_many = [0x0d, 0x03, 1, 0, 0, 0, 2, 0, 0, 0, 3, 0, 0, 0];
    assert_eq!(
      <[u32; 2] as Decode<'_, Brina, M>>::decode(
        &mut Reader::new(&too_many),
        &mut DecodeCx::new(&context),
      )
      .map_err(|e| (e.kind(), e.offset())),
      Err((DecodeErrorKind::CapacityExceeded, 1))
    );
    let too_few = [0x05, 0x01, 1, 0, 0, 0];
    assert_eq!(
      <[u32; 2] as Decode<'_, Brina, M>>::decode(
        &mut Reader::new(&too_few),
        &mut DecodeCx::new(&context),
      )
      .map_err(|e| (e.kind(), e.offset())),
      Err((
        DecodeErrorKind::Rejected(Rejected::new("fewer elements than the array holds")),
        1
      ))
    );

    // BytesMarker core-only.
    let octets = [0x03, 0xde, 0xad, 0xbe];
    let back = <[u8; 3] as Decode<'_, Brina, BytesMarker>>::decode(
      &mut Reader::new(&octets),
      &mut DecodeCx::new(&context),
    )
    .unwrap();
    assert_eq!(back, [0xde, 0xad, 0xbe]);
    assert_eq!(
      <[u8; 2] as Decode<'_, Brina, BytesMarker>>::decode(
        &mut Reader::new(&octets),
        &mut DecodeCx::new(&context),
      )
      .map_err(|e| (e.kind(), e.offset())),
      Err((DecodeErrorKind::CapacityExceeded, 0))
    );
    assert_eq!(
      <[u8; 4] as Decode<'_, Brina, BytesMarker>>::decode(
        &mut Reader::new(&octets),
        &mut DecodeCx::new(&context),
      )
      .map_err(|e| (e.kind(), e.offset())),
      Err((
        DecodeErrorKind::Rejected(Rejected::new("fewer elements than the array holds")),
        0
      ))
    );
  }

  #[test]
  fn array_slots_drop_and_close_invariants() {
    use core::cell::Cell;

    use super::ArraySlots;

    #[derive(Debug)]
    struct Tracked<'a> {
      id: u32,
      drops: &'a Cell<usize>,
    }

    impl Drop for Tracked<'_> {
      fn drop(&mut self) {
        self.drops.set(self.drops.get() + 1);
      }
    }

    // Partial fill drops only the initialised prefix and never touches uninitialised slots.
    let drops = Cell::new(0);
    {
      let mut slots = ArraySlots::<Tracked<'_>, 4>::new(7);
      slots
        .push(
          Tracked {
            id: 1,
            drops: &drops,
          },
          0,
        )
        .unwrap();
      slots
        .push(
          Tracked {
            id: 2,
            drops: &drops,
          },
          1,
        )
        .unwrap();
      assert_eq!(drops.get(), 0);
      let err = slots.close().unwrap_err();
      assert_eq!(
        (err.kind(), err.offset()),
        (
          DecodeErrorKind::Rejected(Rejected::new("fewer elements than the array holds")),
          7
        )
      );
    }
    assert_eq!(drops.get(), 2);

    // Full fill moves elements out without double-drop, and overfill rejects cleanly.
    let drops = Cell::new(0);
    {
      let mut slots = ArraySlots::<Tracked<'_>, 2>::new(0);
      slots
        .push(
          Tracked {
            id: 10,
            drops: &drops,
          },
          0,
        )
        .unwrap();
      slots
        .push(
          Tracked {
            id: 20,
            drops: &drops,
          },
          1,
        )
        .unwrap();
      let err = slots
        .push(
          Tracked {
            id: 30,
            drops: &drops,
          },
          2,
        )
        .unwrap_err();
      assert_eq!(
        (err.kind(), err.offset()),
        (DecodeErrorKind::CapacityExceeded, 2)
      );
      assert_eq!(drops.get(), 1);
      let array = slots.close().unwrap();
      assert_eq!(drops.get(), 1);
      assert_eq!([array[0].id, array[1].id], [10, 20]);
    }
    assert_eq!(drops.get(), 3);

    // `from_array` followed by drop drops every element once.
    let drops = Cell::new(0);
    {
      let slots = ArraySlots::from_array(
        [
          Tracked {
            id: 1,
            drops: &drops,
          },
          Tracked {
            id: 2,
            drops: &drops,
          },
        ],
        0,
      );
      assert_eq!(drops.get(), 0);
      drop(slots);
    }
    assert_eq!(drops.get(), 2);

    // Zero-length array slots close cleanly and reject pushes.
    let drops = Cell::new(0);
    let mut empty = ArraySlots::<Tracked<'_>, 0>::new(0);
    let err = empty
      .push(
        Tracked {
          id: 9,
          drops: &drops,
        },
        4,
      )
      .unwrap_err();
    assert_eq!(
      (err.kind(), err.offset()),
      (DecodeErrorKind::CapacityExceeded, 4)
    );
    assert_eq!(drops.get(), 1);
    assert!(empty.close().unwrap().is_empty());
    assert_eq!(drops.get(), 1);
  }
}
