//! Field handles yielded by a generated field-by-field decoder.
//!
//! Each handle borrows the active decoder cursor for one classified wire record. Dropping a handle
//! without consuming it skips that record on the next call to `next`. Without a heap, skipping an
//! element of a streamed number list breaks its span so any later element of that field returns
//! `MixedDelivery`.
//!
//! - [`Value`] and [`PartialValue`] read a single whole or selected field, or open a nested
//!   message field as a child field decoder via `decoder`.
//! - [`List`] and [`PartialList`] accumulate a packed or streamed list or set in place.
//! - [`Map`] and [`PartialMap`] accumulate a packed or streamed map in place.
//!
//! A field decoder checks no required fields, and only `Ok(None)` from `next` says that the rest
//! of the message was sound. Leaving a child decoder before `Ok(None)` skips the unread tail of
//! the child's body without inspecting it. In `decode_into`, an error on the first record leaves a
//! prefilled slot unchanged, while an error on a later record of the same field can leave the slot
//! empty.

use core::marker::PhantomData;

use super::{
  Sheer,
  field::cursor::{ChildCursor, OpenHandle, PartialChild, View, into_slot},
  stream::StreamIds,
};
use crate::{
  codec::{Decode, GrowInPlace, PartialDecode},
  error::DecodeError,
  marker::{ObjectMarker, Wire},
  selector::{Place, Want},
  shape::{Message, OwnedShape},
};

/// A single whole field. Its marker is fixed by the generated enum.
pub struct Value<'f, 'de, 'c, I: Place, const WORDS: usize, A, M> {
  cursor: View<'f, 'de, 'c, I, WORDS, A>,
  marker: PhantomData<fn() -> M>,
}

impl<'f, 'de, 'c, I: Place, const WORDS: usize, A, M> Value<'f, 'de, 'c, I, WORDS, A, M> {
  #[inline]
  pub(super) fn new(cursor: View<'f, 'de, 'c, I, WORDS, A>) -> Self {
    Self {
      cursor,
      marker: PhantomData,
    }
  }

  #[inline]
  pub(super) fn into_cursor(self) -> View<'f, 'de, 'c, I, WORDS, A> {
    self.cursor
  }
}

impl<'de, I: Place, const WORDS: usize, A, M: Wire<Sheer>> Value<'_, 'de, '_, I, WORDS, A, M> {
  /// Reads one field into an independent target.
  ///
  /// This never merges a repeated field across records; under `ProtobufMerge`, a second record of
  /// a mergeable field returns `DuplicateField` unless you retain it with `decode_into`.
  #[inline]
  pub fn decode<T: Decode<'de, Sheer, M, A>>(self) -> Result<T, DecodeError> {
    let mut slot = None;
    self.decode_into(&mut slot)?;
    Ok(slot.expect("a consumed field has a value"))
  }

  /// Reads one field into a retained target, combining where the policy permits.
  ///
  /// Under `ProtobufMerge` with a heap, a repeated single-value list merges into a lent list
  /// target such as `Numbers` rather than failing as a duplicate; without a heap it returns
  /// `MixedDelivery`.
  ///
  /// An error on the first record leaves a prefilled `slot` unchanged. An error on a later record
  /// of the same field can leave `slot` empty, because the earlier value is taken out before
  /// reading or merging.
  #[inline]
  pub fn decode_into<T: Decode<'de, Sheer, M, A>>(
    mut self,
    slot: &mut Option<T>,
  ) -> Result<(), DecodeError> {
    self.cursor.consume_value::<M, T>(
      slot,
      <T as Decode<'de, Sheer, M, A>>::SINGLE_BODY,
      T::decode,
      T::merge,
    )
  }
}

impl<I: Place, const WORDS: usize, A, M: Wire<Sheer>> Value<'_, '_, '_, I, WORDS, A, M> {
  /// Opens this message field as a child field decoder borrowing its parent
  /// cursor, context, and budget.
  ///
  /// Leaving the returned child decoder before `Ok(None)` skips the unread tail of the child's
  /// body without checking it. `decoder` never merges across repeated records; under
  /// `ProtobufMerge`, a second record for the same message field returns `DuplicateField` — use
  /// `decode_into` to merge it.
  pub fn decoder(self) -> Result<<M as OpenHandle<Self>>::Decoder, DecodeError>
  where
    M: OpenHandle<Self>,
  {
    M::open(self)
  }
}

impl<'f, 'de, 'c, I: Place, const WORDS: usize, A, T: Message>
  Value<'f, 'de, 'c, I, WORDS, A, ObjectMarker<T>>
where
  T::Index: Place,
{
  /// Opens the pending message using this walk's context and budget.
  #[doc(hidden)]
  pub fn child<const CHILD_WORDS: usize>(
    self,
  ) -> Result<ChildCursor<'f, 'de, 'c, T::Index, CHILD_WORDS, A>, DecodeError> {
    self
      .cursor
      .open_child::<T::Index, CHILD_WORDS, T, ObjectMarker<T>>()
  }
}

/// A single field read through its stored selector.
pub struct PartialValue<'f, 'de, 'c, 's, I: Place, const WORDS: usize, A, M: Wire<Sheer>> {
  cursor: View<'f, 'de, 'c, I, WORDS, A>,
  want: Want<'s, M::Selector>,
  marker: PhantomData<fn() -> M>,
}

impl<'f, 'de, 'c, 's, I: Place, const WORDS: usize, A, M: Wire<Sheer>>
  PartialValue<'f, 'de, 'c, 's, I, WORDS, A, M>
{
  #[inline]
  pub(super) fn new(cursor: View<'f, 'de, 'c, I, WORDS, A>, want: Want<'s, M::Selector>) -> Self {
    assert!(
      !matches!(want, Want::None),
      "a handle requires a selected field"
    );
    Self {
      cursor,
      want,
      marker: PhantomData,
    }
  }
}

impl<'de, I: Place, const WORDS: usize, A, M: Wire<Sheer>>
  PartialValue<'_, 'de, '_, '_, I, WORDS, A, M>
{
  /// Reads one selected field into an independent target.
  ///
  /// This never merges a repeated field across records; under `ProtobufMerge`, a second record of
  /// a mergeable field returns `DuplicateField` unless you retain it with `decode_into`.
  #[inline]
  pub fn decode<T: PartialDecode<'de, Sheer, M, A>>(self) -> Result<T, DecodeError> {
    let mut slot = None;
    self.decode_into(&mut slot)?;
    Ok(slot.expect("a selected field has a value"))
  }

  /// Reads one selected field into a retained target.
  ///
  /// An error on the first record leaves a prefilled `slot` unchanged. An error on a later record
  /// of the same field can leave `slot` empty, because the earlier value is taken out before
  /// reading or merging.
  #[inline]
  pub fn decode_into<T: PartialDecode<'de, Sheer, M, A>>(
    mut self,
    slot: &mut Option<T>,
  ) -> Result<(), DecodeError> {
    self
      .want
      .through(|part| {
        self.cursor.consume_value::<M, T>(
          slot,
          <T as PartialDecode<'de, Sheer, M, A>>::SINGLE_BODY,
          |r, cx| T::partial_decode(r, part, cx),
          |old, r, cx| T::partial_merge(old, r, part, cx),
        )
      })
      .expect("a handle requires a selected field")
  }
}

impl<I: Place, const WORDS: usize, A, M: Wire<Sheer>> PartialValue<'_, '_, '_, '_, I, WORDS, A, M> {
  /// Opens this selected message field as a child field decoder borrowing its
  /// parent cursor, context, budget, and child selection.
  ///
  /// Leaving the returned child decoder before `Ok(None)` skips the unread tail of the child's
  /// body without checking it. `decoder` never merges across repeated records; under
  /// `ProtobufMerge`, a second record for the same message field returns `DuplicateField` — use
  /// `decode_into` to merge it.
  pub fn decoder(self) -> Result<<M as OpenHandle<Self>>::Decoder, DecodeError>
  where
    M: OpenHandle<Self>,
  {
    M::open(self)
  }
}

impl<'f, 'de, 'c, 's, I: Place, const WORDS: usize, A, T: Message + OwnedShape>
  PartialValue<'f, 'de, 'c, 's, I, WORDS, A, ObjectMarker<T>>
where
  T::Index: Place,
{
  /// Opens the selected message and returns its existing request.
  #[doc(hidden)]
  pub fn child<const CHILD_WORDS: usize>(
    self,
  ) -> Result<PartialChild<'f, 'de, 'c, 's, T, CHILD_WORDS, A>, DecodeError> {
    let child = self
      .cursor
      .open_child::<T::Index, CHILD_WORDS, T::PartialValue, ObjectMarker<T>>()?;
    Ok((child, self.want))
  }
}

/// One packed list or stream element.
pub struct List<'f, 'de, 'c, I: Place, const WORDS: usize, A, MC, M> {
  cursor: View<'f, 'de, 'c, I, WORDS, A>,
  ids: StreamIds,
  marker: PhantomData<fn() -> (MC, M)>,
}

impl<'f, 'de, 'c, I: Place, const WORDS: usize, A, MC, M> List<'f, 'de, 'c, I, WORDS, A, MC, M> {
  #[inline]
  pub(super) fn new(cursor: View<'f, 'de, 'c, I, WORDS, A>, ids: StreamIds) -> Self {
    Self {
      cursor,
      ids,
      marker: PhantomData,
    }
  }
}

impl<'de, I: Place, const WORDS: usize, A, MC: Wire<Sheer>, M: Wire<Sheer>>
  List<'_, 'de, '_, I, WORDS, A, MC, M>
{
  /// Accumulates into a caller-retained list representation.
  ///
  /// An error on the first record leaves a prefilled `slot` unchanged. An error on a later record
  /// of the same field can leave `slot` empty or partially updated.
  #[inline]
  pub fn decode_into<C, E>(mut self, slot: &mut Option<C>) -> Result<(), DecodeError>
  where
    C: Decode<'de, Sheer, MC, A> + GrowInPlace<'de, Sheer, E, A>,
    E: Decode<'de, Sheer, M, A>,
  {
    let has_slot = slot.is_some();
    self.cursor.consume(
      |cursor, p| cursor.list_permitted(p, &self.ids, has_slot),
      |incoming, first| {
        into_slot(first, slot, |slot| {
          incoming.list_in_place::<MC, M, C, E>(&self.ids, slot)
        })
      },
    )
  }
}

/// One selected packed list or stream element.
pub struct PartialList<'f, 'de, 'c, 's, I: Place, const WORDS: usize, A, MC, M: Wire<Sheer>> {
  cursor: View<'f, 'de, 'c, I, WORDS, A>,
  ids: StreamIds,
  want: Want<'s, M::Selector>,
  marker: PhantomData<fn() -> MC>,
}

impl<'f, 'de, 'c, 's, I: Place, const WORDS: usize, A, MC, M: Wire<Sheer>>
  PartialList<'f, 'de, 'c, 's, I, WORDS, A, MC, M>
{
  #[inline]
  pub(super) fn new(
    cursor: View<'f, 'de, 'c, I, WORDS, A>,
    ids: StreamIds,
    want: Want<'s, M::Selector>,
  ) -> Self {
    assert!(
      !matches!(want, Want::None),
      "a handle requires a selected field"
    );
    Self {
      cursor,
      ids,
      want,
      marker: PhantomData,
    }
  }
}

impl<'de, I: Place, const WORDS: usize, A, MC: Wire<Sheer, Selector = M::Selector>, M: Wire<Sheer>>
  PartialList<'_, 'de, '_, '_, I, WORDS, A, MC, M>
{
  /// Accumulates selected elements into a caller-retained representation.
  ///
  /// An error on the first record leaves a prefilled `slot` unchanged. An error on a later record
  /// of the same field can leave `slot` empty or partially updated.
  #[inline]
  pub fn decode_into<C, E>(mut self, slot: &mut Option<C>) -> Result<(), DecodeError>
  where
    C: PartialDecode<'de, Sheer, MC, A> + GrowInPlace<'de, Sheer, E, A>,
    E: PartialDecode<'de, Sheer, M, A>,
  {
    let has_slot = slot.is_some();
    self.cursor.consume(
      |cursor, p| cursor.list_permitted(p, &self.ids, has_slot),
      |incoming, first| {
        into_slot(first, slot, |slot| {
          incoming.list_in_place_through::<MC, M, C, E>(&self.ids, slot, self.want)
        })
      },
    )
  }
}

type MapMarkers<MC, KM, VM> = PhantomData<fn() -> (MC, KM, VM)>;

/// One packed map or stream entry.
pub struct Map<'f, 'de, 'c, I: Place, const WORDS: usize, A, MC, KM, VM> {
  cursor: View<'f, 'de, 'c, I, WORDS, A>,
  ids: StreamIds,
  marker: MapMarkers<MC, KM, VM>,
}

impl<'f, 'de, 'c, I: Place, const WORDS: usize, A, MC, KM, VM>
  Map<'f, 'de, 'c, I, WORDS, A, MC, KM, VM>
{
  #[inline]
  pub(super) fn new(cursor: View<'f, 'de, 'c, I, WORDS, A>, ids: StreamIds) -> Self {
    Self {
      cursor,
      ids,
      marker: PhantomData,
    }
  }
}

impl<'de, I: Place, const WORDS: usize, A, MC: Wire<Sheer>, KM: Wire<Sheer>, VM: Wire<Sheer>>
  Map<'_, 'de, '_, I, WORDS, A, MC, KM, VM>
{
  /// Accumulates entries without projecting keys.
  ///
  /// An error on the first record leaves a prefilled `slot` unchanged. An error on a later record
  /// of the same field can leave `slot` empty or partially updated.
  #[inline]
  pub fn decode_into<C, K, V>(mut self, slot: &mut Option<C>) -> Result<(), DecodeError>
  where
    C: Decode<'de, Sheer, MC, A> + GrowInPlace<'de, Sheer, (K, V), A>,
    K: Decode<'de, Sheer, KM, A>,
    V: Decode<'de, Sheer, VM, A>,
  {
    let has_slot = slot.is_some();
    self.cursor.consume(
      |cursor, p| cursor.list_permitted(p, &self.ids, has_slot),
      |incoming, first| {
        into_slot(first, slot, |slot| {
          incoming.map_in_place::<MC, KM, VM, C, K, V>(&self.ids, slot)
        })
      },
    )
  }
}

/// One selected packed map or stream entry.
pub struct PartialMap<'f, 'de, 'c, 's, I: Place, const WORDS: usize, A, MC, KM, VM: Wire<Sheer>> {
  cursor: View<'f, 'de, 'c, I, WORDS, A>,
  ids: StreamIds,
  want: Want<'s, VM::Selector>,
  marker: PhantomData<fn() -> (MC, KM)>,
}

impl<'f, 'de, 'c, 's, I: Place, const WORDS: usize, A, MC, KM, VM: Wire<Sheer>>
  PartialMap<'f, 'de, 'c, 's, I, WORDS, A, MC, KM, VM>
{
  #[inline]
  pub(super) fn new(
    cursor: View<'f, 'de, 'c, I, WORDS, A>,
    ids: StreamIds,
    want: Want<'s, VM::Selector>,
  ) -> Self {
    assert!(
      !matches!(want, Want::None),
      "a handle requires a selected field"
    );
    Self {
      cursor,
      ids,
      want,
      marker: PhantomData,
    }
  }
}

impl<
  'de,
  I: Place,
  const WORDS: usize,
  A,
  MC: Wire<Sheer, Selector = VM::Selector>,
  KM: Wire<Sheer>,
  VM: Wire<Sheer>,
> PartialMap<'_, 'de, '_, '_, I, WORDS, A, MC, KM, VM>
{
  /// Accumulates entries with whole keys and selected values.
  ///
  /// An error on the first record leaves a prefilled `slot` unchanged. An error on a later record
  /// of the same field can leave `slot` empty or partially updated.
  #[inline]
  pub fn decode_into<C, K, V>(mut self, slot: &mut Option<C>) -> Result<(), DecodeError>
  where
    C: PartialDecode<'de, Sheer, MC, A> + GrowInPlace<'de, Sheer, (K, V), A>,
    K: Decode<'de, Sheer, KM, A>,
    V: PartialDecode<'de, Sheer, VM, A>,
  {
    let has_slot = slot.is_some();
    self.cursor.consume(
      |cursor, p| cursor.list_permitted(p, &self.ids, has_slot),
      |incoming, first| {
        into_slot(first, slot, |slot| {
          incoming.map_in_place_through::<MC, KM, VM, C, K, V>(&self.ids, slot, self.want)
        })
      },
    )
  }
}
