//! Shared machinery for generated field encoders.

use super::{
  Context, Sheer,
  field::{self, Head},
  stream::{self, StreamIds},
};
use core::cell::Cell;

use crate::{
  alloc::Allocator,
  codec::{EachEntry, EachRef, PartialEncode, Whole},
  context::{SizeCx, WriteCx},
  error::EncodeError,
  marker::{KeyMarker, Wire},
  selector::Want,
  source::Source,
};
use vitrina::Presence;

mod place;
pub use place::{Place, Space};

mod sealed {
  pub trait LengthMemory {}
}

/// Where the lengths of a field behind the sixteenth take their memory. It is sealed, and there are
/// two: [`Unnamed`], and a loan of an allocator.
#[doc(hidden)]
pub trait LengthMemory: sealed::LengthMemory {
  /// The first pass over one field.
  fn sizes<'x>(&'x self, context: &'x Context) -> SizeCx<'x, Sheer>;
}

/// The caller names no allocator. It is the default one where there is a heap. Without one no length
/// is kept, and there is none to borrow.
#[doc(hidden)]
#[derive(Debug, Clone, Copy)]
pub struct Unnamed;

impl sealed::LengthMemory for Unnamed {}
impl LengthMemory for Unnamed {
  #[inline]
  fn sizes<'x>(&'x self, context: &'x Context) -> SizeCx<'x, Sheer> {
    SizeCx::new(context)
  }
}

impl<A: Allocator> sealed::LengthMemory for &A {}
impl<A: Allocator> LengthMemory for &A {
  #[inline]
  fn sizes<'x>(&'x self, context: &'x Context) -> SizeCx<'x, Sheer> {
    SizeCx::new_in(context, *self)
  }
}

/// The writer shared by a field encoder's states.
#[doc(hidden)]
pub struct FieldWriter<'c, S: Space, L: LengthMemory = Unnamed> {
  space: S,
  context: &'c Context,
  lengths: L,
}

impl<'c, S: Space, L: LengthMemory> FieldWriter<'c, S, L> {
  /// Opens the caller's place. `lengths` says where temporary lengths take their memory.
  pub fn new<P: Place<Space = S>>(place: P, context: &'c Context, lengths: L) -> Self {
    Self {
      space: place.open(),
      context,
      lengths,
    }
  }

  /// Writes one field.
  pub fn field<M, V>(&mut self, head: &Head, value: &V) -> Result<(), EncodeError>
  where
    M: Wire<Sheer>,
    V: Source<Sheer, M> + ?Sized,
  {
    let mut sizes = self.lengths.sizes(self.context);
    let expected = field::len::<M, _, _>(head, Some(value), &Whole, &mut sizes);
    if expected == 0 && !M::NULLABLE {
      return Err(EncodeError::SizeMismatch);
    }
    let mut write = WriteCx::after(sizes)?;
    self.space.record(expected, |out| {
      field::put::<M, _, _>(head, Some(value), &Whole, out, &mut write)?;
      write.finish()
    })
  }

  /// Writes a list delivered as a stream.
  pub fn list<M, E, V>(&mut self, ids: &StreamIds, list: &V) -> Result<(), EncodeError>
  where
    M: Wire<Sheer>,
    E: Source<Sheer, M> + ?Sized,
    V: EachRef<E> + ?Sized,
  {
    let mut sizes = self.lengths.sizes(self.context);
    let seen = Cell::new(0_u64);
    let counted = Counted {
      value: list,
      seen: &seen,
    };
    let expected = stream::list_len::<M, E, _, _>(ids, &counted, &Whole, &mut sizes);
    let measured = seen.replace(0);
    let mut write = WriteCx::after(sizes)?;
    self.space.record(expected, |out| {
      stream::write_list::<M, E, _, _>(ids, &counted, &Whole, out, &mut write)?;
      if seen.get() != measured {
        return Err(EncodeError::SizeMismatch);
      }
      write.finish()
    })
  }

  /// Writes a map delivered as a stream.
  pub fn map<KM, VM, K, V, C>(&mut self, ids: &StreamIds, map: &C) -> Result<(), EncodeError>
  where
    KM: Wire<Sheer> + KeyMarker,
    VM: Wire<Sheer>,
    K: Source<Sheer, KM>,
    V: Source<Sheer, VM>,
    C: EachEntry<K, V> + ?Sized,
  {
    let mut sizes = self.lengths.sizes(self.context);
    let seen = Cell::new(0_u64);
    let counted = CountedEntries {
      value: map,
      seen: &seen,
    };
    let expected = stream::map_len::<KM, VM, K, V, _, _>(ids, &counted, &Whole, &mut sizes);
    let measured = seen.replace(0);
    let mut write = WriteCx::after(sizes)?;
    self.space.record(expected, |out| {
      stream::write_map::<KM, VM, K, V, _, _>(ids, &counted, &Whole, out, &mut write)?;
      if seen.get() != measured {
        return Err(EncodeError::SizeMismatch);
      }
      write.finish()
    })
  }

  /// Writes a three-state field: nothing for [`Presence::Absent`], `null` for
  /// [`Presence::Null`], and the value's record for [`Presence::Value`].
  pub fn presence_field<M, V>(
    &mut self,
    head: &Head,
    null: &Head,
    value: Presence<&V>,
  ) -> Result<(), EncodeError>
  where
    M: Wire<Sheer>,
    V: Source<Sheer, M> + ?Sized,
  {
    const {
      assert!(
        !M::NULLABLE,
        "a presence field's inner marker may not be null"
      )
    }
    match value {
      Presence::Absent => Ok(()),
      Presence::Null => self
        .space
        .record(null.as_bytes().len(), |out| out.put(null.as_bytes())),
      Presence::Value(value) => self.field::<M, V>(head, value),
    }
  }

  /// Writes a three-state list delivered as a stream.
  pub fn presence_list<M, E, V>(
    &mut self,
    ids: &StreamIds,
    null: &Head,
    list: Presence<&V>,
  ) -> Result<(), EncodeError>
  where
    M: Wire<Sheer>,
    E: Source<Sheer, M> + ?Sized,
    V: EachRef<E> + ?Sized,
  {
    match list {
      Presence::Absent => Ok(()),
      Presence::Null => self
        .space
        .record(null.as_bytes().len(), |out| out.put(null.as_bytes())),
      Presence::Value(list) => self.list::<M, E, V>(ids, list),
    }
  }

  /// Writes a three-state map delivered as a stream.
  pub fn presence_map<KM, VM, K, V, C>(
    &mut self,
    ids: &StreamIds,
    null: &Head,
    map: Presence<&C>,
  ) -> Result<(), EncodeError>
  where
    KM: Wire<Sheer> + KeyMarker,
    VM: Wire<Sheer>,
    K: Source<Sheer, KM>,
    V: Source<Sheer, VM>,
    C: EachEntry<K, V> + ?Sized,
  {
    match map {
      Presence::Absent => Ok(()),
      Presence::Null => self
        .space
        .record(null.as_bytes().len(), |out| out.put(null.as_bytes())),
      Presence::Value(map) => self.map::<KM, VM, K, V, C>(ids, map),
    }
  }

  /// Writes one field through its selected child. An unwanted field does not inspect `value`.
  pub fn selected_field<M, V>(
    &mut self,
    head: &Head,
    value: &V,
    want: Want<'_, M::Selector>,
  ) -> Result<(), EncodeError>
  where
    M: Wire<Sheer>,
    V: PartialEncode<Sheer, M> + ?Sized,
  {
    if matches!(want, Want::None) {
      return Ok(());
    }
    let mut sizes = self.lengths.sizes(self.context);
    let expected =
      sizes.project(|sizes| field::len_through::<M, _>(head, Some(value), want, sizes));
    if expected == 0 && !M::NULLABLE {
      return Err(EncodeError::SizeMismatch);
    }
    let mut write = WriteCx::after(sizes)?;
    self.space.record(expected, |out| {
      write.project(|write| field::put_through::<M, _>(head, Some(value), want, out, write))?;
      write.finish()
    })
  }

  /// Writes one selected list as a stream, projecting every item.
  pub fn selected_list<M, E, V>(
    &mut self,
    ids: &StreamIds,
    list: &V,
    want: Want<'_, M::Selector>,
  ) -> Result<(), EncodeError>
  where
    M: Wire<Sheer>,
    E: PartialEncode<Sheer, M> + ?Sized,
    V: EachRef<E> + ?Sized,
  {
    if matches!(want, Want::None) {
      return Ok(());
    }
    let seen = Cell::new(0_u64);
    let counted = Counted {
      value: list,
      seen: &seen,
    };
    let mut sizes = self.lengths.sizes(self.context);
    let expected =
      sizes.project(|sizes| stream::list_len_through::<M, E, _>(ids, Some(&counted), want, sizes));
    let measured = seen.replace(0);
    let mut write = WriteCx::after(sizes)?;
    self.space.record(expected, |out| {
      write.project(|write| {
        stream::write_list_through::<M, E, _>(ids, Some(&counted), want, out, write)
      })?;
      if seen.get() != measured {
        return Err(EncodeError::SizeMismatch);
      }
      write.finish()
    })
  }

  /// Writes one selected map as a stream, writing whole keys and projecting every value.
  pub fn selected_map<KM, VM, K, V, C>(
    &mut self,
    ids: &StreamIds,
    map: &C,
    want: Want<'_, VM::Selector>,
  ) -> Result<(), EncodeError>
  where
    KM: Wire<Sheer> + KeyMarker,
    VM: Wire<Sheer>,
    K: Source<Sheer, KM>,
    V: PartialEncode<Sheer, VM>,
    C: EachEntry<K, V> + ?Sized,
  {
    if matches!(want, Want::None) {
      return Ok(());
    }
    let seen = Cell::new(0_u64);
    let counted = CountedEntries {
      value: map,
      seen: &seen,
    };
    let mut sizes = self.lengths.sizes(self.context);
    let expected = sizes.project(|sizes| {
      stream::map_len_through::<KM, VM, K, V, _>(ids, Some(&counted), want, sizes)
    });
    let measured = seen.replace(0);
    let mut write = WriteCx::after(sizes)?;
    self.space.record(expected, |out| {
      write.project(|write| {
        stream::write_map_through::<KM, VM, K, V, _>(ids, Some(&counted), want, out, write)
      })?;
      if seen.get() != measured {
        return Err(EncodeError::SizeMismatch);
      }
      write.finish()
    })
  }

  /// Writes one selected three-state field. Where `want` is nothing, nothing is written,
  /// even for [`Presence::Null`].
  pub fn selected_presence_field<M, V>(
    &mut self,
    head: &Head,
    null: &Head,
    value: Presence<&V>,
    want: Want<'_, M::Selector>,
  ) -> Result<(), EncodeError>
  where
    M: Wire<Sheer>,
    V: PartialEncode<Sheer, M> + ?Sized,
  {
    const {
      assert!(
        !M::NULLABLE,
        "a presence field's inner marker may not be null"
      )
    }
    if matches!(want, Want::None) {
      return Ok(());
    }
    match value {
      Presence::Absent => Ok(()),
      Presence::Null => self
        .space
        .record(null.as_bytes().len(), |out| out.put(null.as_bytes())),
      Presence::Value(value) => self.selected_field::<M, V>(head, value, want),
    }
  }

  /// Writes one selected three-state list as a stream.
  pub fn selected_presence_list<M, E, V>(
    &mut self,
    ids: &StreamIds,
    null: &Head,
    list: Presence<&V>,
    want: Want<'_, M::Selector>,
  ) -> Result<(), EncodeError>
  where
    M: Wire<Sheer>,
    E: PartialEncode<Sheer, M> + ?Sized,
    V: EachRef<E> + ?Sized,
  {
    if matches!(want, Want::None) {
      return Ok(());
    }
    match list {
      Presence::Absent => Ok(()),
      Presence::Null => self
        .space
        .record(null.as_bytes().len(), |out| out.put(null.as_bytes())),
      Presence::Value(list) => self.selected_list::<M, E, V>(ids, list, want),
    }
  }

  /// Writes one selected three-state map as a stream.
  pub fn selected_presence_map<KM, VM, K, V, C>(
    &mut self,
    ids: &StreamIds,
    null: &Head,
    map: Presence<&C>,
    want: Want<'_, VM::Selector>,
  ) -> Result<(), EncodeError>
  where
    KM: Wire<Sheer> + KeyMarker,
    VM: Wire<Sheer>,
    K: Source<Sheer, KM>,
    V: PartialEncode<Sheer, VM>,
    C: EachEntry<K, V> + ?Sized,
  {
    if matches!(want, Want::None) {
      return Ok(());
    }
    match map {
      Presence::Absent => Ok(()),
      Presence::Null => self
        .space
        .record(null.as_bytes().len(), |out| out.put(null.as_bytes())),
      Presence::Value(map) => self.selected_map::<KM, VM, K, V, C>(ids, map, want),
    }
  }

  /// Finishes the message and returns the place's output.
  pub fn finish(self) -> Result<S::Output, EncodeError> {
    self.space.done()
  }
}

impl<S: Space, L: LengthMemory> crate::sheer::fetch::Writer for FieldWriter<'_, S, L> {
  fn field<M: Wire<Sheer>, V: Source<Sheer, M> + ?Sized>(
    &mut self,
    head: &Head,
    value: &V,
  ) -> Result<(), EncodeError> {
    FieldWriter::field::<M, V>(self, head, value)
  }
  fn list<M: Wire<Sheer>, E: Source<Sheer, M> + ?Sized, V: EachRef<E> + ?Sized>(
    &mut self,
    ids: &StreamIds,
    value: &V,
  ) -> Result<(), EncodeError> {
    FieldWriter::list::<M, E, V>(self, ids, value)
  }
  fn map<
    KM: Wire<Sheer> + KeyMarker,
    VM: Wire<Sheer>,
    K: Source<Sheer, KM>,
    V: Source<Sheer, VM>,
    C: EachEntry<K, V> + ?Sized,
  >(
    &mut self,
    ids: &StreamIds,
    value: &C,
  ) -> Result<(), EncodeError> {
    FieldWriter::map::<KM, VM, K, V, C>(self, ids, value)
  }
  fn presence_field<M: Wire<Sheer>, V: Source<Sheer, M> + ?Sized>(
    &mut self,
    head: &Head,
    null: &Head,
    value: Presence<&V>,
  ) -> Result<(), EncodeError> {
    FieldWriter::presence_field::<M, V>(self, head, null, value)
  }
  fn presence_list<M: Wire<Sheer>, E: Source<Sheer, M> + ?Sized, V: EachRef<E> + ?Sized>(
    &mut self,
    ids: &StreamIds,
    null: &Head,
    value: Presence<&V>,
  ) -> Result<(), EncodeError> {
    FieldWriter::presence_list::<M, E, V>(self, ids, null, value)
  }
  fn presence_map<
    KM: Wire<Sheer> + KeyMarker,
    VM: Wire<Sheer>,
    K: Source<Sheer, KM>,
    V: Source<Sheer, VM>,
    C: EachEntry<K, V> + ?Sized,
  >(
    &mut self,
    ids: &StreamIds,
    null: &Head,
    value: Presence<&C>,
  ) -> Result<(), EncodeError> {
    FieldWriter::presence_map::<KM, VM, K, V, C>(self, ids, null, value)
  }
  fn selected_field<M: Wire<Sheer>, V: PartialEncode<Sheer, M> + ?Sized>(
    &mut self,
    head: &Head,
    value: &V,
    want: Want<'_, M::Selector>,
  ) -> Result<(), EncodeError> {
    FieldWriter::selected_field::<M, V>(self, head, value, want)
  }
  fn selected_list<M: Wire<Sheer>, E: PartialEncode<Sheer, M> + ?Sized, V: EachRef<E> + ?Sized>(
    &mut self,
    ids: &StreamIds,
    value: &V,
    want: Want<'_, M::Selector>,
  ) -> Result<(), EncodeError> {
    FieldWriter::selected_list::<M, E, V>(self, ids, value, want)
  }
  fn selected_map<
    KM: Wire<Sheer> + KeyMarker,
    VM: Wire<Sheer>,
    K: Source<Sheer, KM>,
    V: PartialEncode<Sheer, VM>,
    C: EachEntry<K, V> + ?Sized,
  >(
    &mut self,
    ids: &StreamIds,
    value: &C,
    want: Want<'_, VM::Selector>,
  ) -> Result<(), EncodeError> {
    FieldWriter::selected_map::<KM, VM, K, V, C>(self, ids, value, want)
  }
  fn selected_presence_field<M: Wire<Sheer>, V: PartialEncode<Sheer, M> + ?Sized>(
    &mut self,
    head: &Head,
    null: &Head,
    value: Presence<&V>,
    want: Want<'_, M::Selector>,
  ) -> Result<(), EncodeError> {
    FieldWriter::selected_presence_field::<M, V>(self, head, null, value, want)
  }
  fn selected_presence_list<
    M: Wire<Sheer>,
    E: PartialEncode<Sheer, M> + ?Sized,
    V: EachRef<E> + ?Sized,
  >(
    &mut self,
    ids: &StreamIds,
    null: &Head,
    value: Presence<&V>,
    want: Want<'_, M::Selector>,
  ) -> Result<(), EncodeError> {
    FieldWriter::selected_presence_list::<M, E, V>(self, ids, null, value, want)
  }
  fn selected_presence_map<
    KM: Wire<Sheer> + KeyMarker,
    VM: Wire<Sheer>,
    K: Source<Sheer, KM>,
    V: PartialEncode<Sheer, VM>,
    C: EachEntry<K, V> + ?Sized,
  >(
    &mut self,
    ids: &StreamIds,
    null: &Head,
    value: Presence<&C>,
    want: Want<'_, VM::Selector>,
  ) -> Result<(), EncodeError> {
    FieldWriter::selected_presence_map::<KM, VM, K, V, C>(self, ids, null, value, want)
  }
}

struct Counted<'a, V: ?Sized> {
  value: &'a V,
  seen: &'a Cell<u64>,
}
impl<E: ?Sized, V: EachRef<E> + ?Sized> EachRef<E> for Counted<'_, V> {
  fn each<X>(&self, mut f: impl FnMut(&E) -> Result<(), X>) -> Result<(), X> {
    self.value.each(|item| {
      self.seen.set(self.seen.get().saturating_add(1));
      f(item)
    })
  }
}

struct CountedEntries<'a, V: ?Sized> {
  value: &'a V,
  seen: &'a Cell<u64>,
}
impl<K, V, C: EachEntry<K, V> + ?Sized> EachEntry<K, V> for CountedEntries<'_, C> {
  fn each<X>(&self, mut f: impl FnMut(&K, &V) -> Result<(), X>) -> Result<(), X> {
    self.value.each(|key, value| {
      self.seen.set(self.seen.get().saturating_add(1));
      f(key, value)
    })
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use crate::{
    codec::Encode,
    marker::{NullMarker, StringMarker},
    sheer::{Out, SingleOf},
  };

  type U32Marker = SingleOf<u32>;

  /// Nobody names an allocator, and a build without a heap has none to lend.
  #[test]
  fn an_unnamed_length_memory_stands_in_every_build() {
    const HEAD: Head = Head::field::<StringMarker>(1);
    let context = Context::default();
    let mut memory = [0_u8; 8];
    let mut writer = FieldWriter::new(&mut memory, &context, Unnamed);
    writer.field::<StringMarker, _>(&HEAD, "Ada").unwrap();
    assert_eq!(writer.finish().unwrap(), b"\x0a\x03Ada");
  }

  #[test]
  fn empty_origin_with_same_address() {
    let mut memory = [0_u8; 2];
    let (empty, rest) = memory.split_at_mut(0);
    assert_eq!(empty.as_ptr().addr(), rest.as_ptr().addr());
    let (out, origin) = Out::start(empty);
    assert_eq!(origin.verify(&rest[..1]), Err(EncodeError::WriterReplaced));
    let _ = out;
  }

  struct SliceEntries<'a, K, V>(&'a [(K, V)]);
  impl<K, V> EachEntry<K, V> for SliceEntries<'_, K, V> {
    fn each<X>(&self, mut f: impl FnMut(&K, &V) -> Result<(), X>) -> Result<(), X> {
      for (k, v) in self.0 {
        f(k, v)?;
      }
      Ok(())
    }
  }

  struct ChangingMap<'a>(&'a Cell<usize>);
  impl EachEntry<u32, u32> for ChangingMap<'_> {
    fn each<X>(&self, mut f: impl FnMut(&u32, &u32) -> Result<(), X>) -> Result<(), X> {
      let n = self.0.get();
      self.0.set(n + 1);
      if n == 0 {
        f(&1, &16_384)?;
      } else {
        f(&1, &1)?;
        f(&2, &2)?;
      }
      Ok(())
    }
  }

  struct AbsentVal;
  impl crate::shape::Selectable for AbsentVal {
    type Selector = ();
    type Null = crate::shape::Never;
  }
  impl Encode<Sheer, U32Marker> for AbsentVal {
    fn present(&self) -> bool {
      false
    }
    fn encoded_len(&self, _: &mut SizeCx<'_, Sheer>) -> usize {
      panic!("absent was measured")
    }
    fn encode(&self, _: &mut Out<'_>, _: &mut WriteCx<'_, Sheer>) -> Result<(), EncodeError> {
      panic!("absent was written")
    }
  }

  #[test]
  fn map_stream_and_presence_field_round_trip_and_refuse() {
    const MAP_IDS: StreamIds = StreamIds::map(5);
    const MAP_NULL: Head = Head::null(5);
    const VAL_HEAD: Head = Head::field::<StringMarker>(2);
    const VAL_NULL: Head = Head::null(2);
    const LIST_IDS: StreamIds = StreamIds::list::<U32Marker>(4);
    const LIST_NULL: Head = Head::null(4);
    const NUM_HEAD: Head = Head::field::<U32Marker>(3);
    const NUM_NULL: Head = Head::null(3);
    let context = Context::default();

    // Empty map writes a single packed empty record.
    let mut buf = [0_u8; 16];
    let mut w = FieldWriter::new(&mut buf, &context, Unnamed);
    w.map::<U32Marker, StringMarker, u32, &str, _>(&MAP_IDS, &SliceEntries(&[]))
      .unwrap();
    assert_eq!(w.finish().unwrap(), [0x2b, 1, 0]);

    // Non-empty streamed map writes one length-delimited record per entry, including nullable values.
    let entries = [(7_u32, Some("a")), (9_u32, None)];
    let mut buf = [0_u8; 32];
    let mut w = FieldWriter::new(&mut buf, &context, Unnamed);
    w.map::<U32Marker, NullMarker<StringMarker>, u32, Option<&str>, _>(
      &MAP_IDS,
      &SliceEntries(&entries),
    )
    .unwrap();
    assert_eq!(
      w.finish().unwrap(),
      [0x2a, 5, 0x08, 7, 0x12, 1, b'a', 0x2a, 2, 0x08, 9]
    );

    // Changing entry count between sizing and writing fails with SizeMismatch.
    let calls = Cell::new(0);
    let mut buf = [0_u8; 32];
    let mut w = FieldWriter::new(&mut buf, &context, Unnamed);
    assert_eq!(
      w.map::<U32Marker, U32Marker, u32, u32, _>(&MAP_IDS, &ChangingMap(&calls)),
      Err(EncodeError::SizeMismatch)
    );

    // Short fixed buffer refuses cleanly with NoRoom.
    let mut short = [0_u8; 2];
    let mut w = FieldWriter::new(&mut short, &context, Unnamed);
    assert!(matches!(
      w.presence_field::<StringMarker, str>(&VAL_HEAD, &VAL_NULL, Presence::Null),
      Err(EncodeError::NoRoom(_))
    ));

    // Three-state field: Absent -> empty, Null -> extended null record, Value -> record.
    let mut buf = [0_u8; 16];
    let mut w = FieldWriter::new(&mut buf, &context, Unnamed);
    w.presence_field::<StringMarker, str>(&VAL_HEAD, &VAL_NULL, Presence::Absent)
      .unwrap();
    assert_eq!(w.finish().unwrap(), b"");

    let mut buf = [0_u8; 16];
    let mut w = FieldWriter::new(&mut buf, &context, Unnamed);
    w.presence_field::<StringMarker, str>(&VAL_HEAD, &VAL_NULL, Presence::Null)
      .unwrap();
    assert_eq!(w.finish().unwrap(), VAL_NULL.as_bytes());

    let mut buf = [0_u8; 16];
    let mut w = FieldWriter::new(&mut buf, &context, Unnamed);
    w.presence_field::<StringMarker, _>(&VAL_HEAD, &VAL_NULL, Presence::Value("hi"))
      .unwrap();
    assert_eq!(w.finish().unwrap(), b"\x12\x02hi");

    // Non-present value inside Presence::Value refuses with SizeMismatch.
    let mut buf = [0_u8; 16];
    let mut w = FieldWriter::new(&mut buf, &context, Unnamed);
    assert_eq!(
      w.presence_field::<U32Marker, _>(&NUM_HEAD, &NUM_NULL, Presence::Value(&AbsentVal)),
      Err(EncodeError::SizeMismatch)
    );

    // Selected three-state field with Want::None writes nothing even for Presence::Null.
    let mut buf = [0_u8; 16];
    let mut w = FieldWriter::new(&mut buf, &context, Unnamed);
    w.selected_presence_field::<StringMarker, str>(
      &VAL_HEAD,
      &VAL_NULL,
      Presence::Null,
      Want::None,
    )
    .unwrap();
    w.selected_presence_list::<U32Marker, u32, [u32]>(
      &LIST_IDS,
      &LIST_NULL,
      Presence::Null,
      Want::None,
    )
    .unwrap();
    w.selected_presence_map::<U32Marker, StringMarker, u32, &str, SliceEntries<'_, u32, &str>>(
      &MAP_IDS,
      &MAP_NULL,
      Presence::Null,
      Want::None,
    )
    .unwrap();
    assert_eq!(w.finish().unwrap(), b"");

    // Selected three-state list/map with Want::All writes Null record or stream.
    let mut buf = [0_u8; 16];
    let mut w = FieldWriter::new(&mut buf, &context, Unnamed);
    w.selected_presence_list::<U32Marker, u32, [u32]>(
      &LIST_IDS,
      &LIST_NULL,
      Presence::Null,
      Want::All,
    )
    .unwrap();
    assert_eq!(w.finish().unwrap(), LIST_NULL.as_bytes());

    let mut buf = [0_u8; 32];
    let mut w = FieldWriter::new(&mut buf, &context, Unnamed);
    w.selected_presence_map::<U32Marker, StringMarker, u32, &str, _>(
      &MAP_IDS,
      &MAP_NULL,
      Presence::Value(&SliceEntries(&[(1_u32, "x")])),
      Want::All,
    )
    .unwrap();
    assert_eq!(w.finish().unwrap(), [0x2a, 5, 0x08, 1, 0x12, 1, b'x']);
  }

  #[cfg(any(feature = "std", feature = "alloc"))]
  #[test]
  fn lent_buffer_is_restored_when_map_or_presence_fails() {
    const MAP_IDS: StreamIds = StreamIds::map(5);
    const VAL_HEAD: Head = Head::field::<StringMarker>(2);
    const VAL_NULL: Head = Head::null(2);
    let context = Context::default();
    let mut buffer = b"prefix".to_vec();
    let calls = Cell::new(0);
    {
      let mut w = FieldWriter::new(&mut buffer, &context, Unnamed);
      w.presence_field::<StringMarker, str>(&VAL_HEAD, &VAL_NULL, Presence::Null)
        .unwrap();
      assert_eq!(
        w.map::<U32Marker, U32Marker, u32, u32, _>(&MAP_IDS, &ChangingMap(&calls)),
        Err(EncodeError::SizeMismatch)
      );
    }
    assert_eq!(buffer, b"prefix");
  }

  #[test]
  fn selected_map_projects_during_sizing_and_writing() {
    struct RecordingKey<'a> {
      value: u32,
      sized: &'a Cell<Option<bool>>,
      written: &'a Cell<Option<bool>>,
    }

    impl crate::shape::Selectable for RecordingKey<'_> {
      type Selector = ();
      type Null = crate::shape::Never;
    }

    impl crate::codec::Encode<Sheer, U32Marker> for RecordingKey<'_> {
      fn encoded_len(&self, cx: &mut crate::context::SizeCx<'_, Sheer>) -> usize {
        self.sized.set(Some(cx.projects()));
        <u32 as crate::codec::Encode<Sheer, U32Marker>>::encoded_len(&self.value, cx)
      }

      fn encode(
        &self,
        out: &mut crate::sheer::Out<'_>,
        cx: &mut crate::context::WriteCx<'_, Sheer>,
      ) -> Result<(), EncodeError> {
        self.written.set(Some(cx.projects()));
        <u32 as crate::codec::Encode<Sheer, U32Marker>>::encode(&self.value, out, cx)
      }
    }

    const MAP_IDS: StreamIds = StreamIds::map(5);
    let context = Context::default();
    let sized = Cell::new(None);
    let written = Cell::new(None);
    let entries = [(
      RecordingKey {
        value: 1,
        sized: &sized,
        written: &written,
      },
      "x",
    )];
    let mut buf = [0_u8; 32];
    let mut w = FieldWriter::new(&mut buf, &context, Unnamed);
    w.selected_map::<U32Marker, StringMarker, RecordingKey<'_>, &str, _>(
      &MAP_IDS,
      &SliceEntries(&entries),
      Want::All,
    )
    .unwrap();
    assert_eq!(w.finish().unwrap(), [0x2a, 5, 0x08, 1, 0x12, 1, b'x']);
    assert_eq!(sized.get(), Some(true));
    assert_eq!(written.get(), Some(true));
  }
}
