//! Shared machinery for generated field encoders.

use super::{
  Brina, Context,
  field::{self, Head},
  stream::{self, StreamIds},
};
use core::cell::Cell;

use crate::{
  alloc::Allocator,
  codec::{EachRef, PartialEncode, Whole},
  context::{SizeCx, WriteCx},
  error::EncodeError,
  marker::Wire,
  selector::Want,
  source::Source,
};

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
  fn sizes<'x>(&'x self, context: &'x Context) -> SizeCx<'x, Brina>;
}

/// The caller names no allocator. It is the default one where there is a heap. Without one no length
/// is kept, and there is none to borrow.
#[doc(hidden)]
#[derive(Debug, Clone, Copy)]
pub struct Unnamed;

impl sealed::LengthMemory for Unnamed {}
impl LengthMemory for Unnamed {
  #[inline]
  fn sizes<'x>(&'x self, context: &'x Context) -> SizeCx<'x, Brina> {
    SizeCx::new(context)
  }
}

impl<A: Allocator> sealed::LengthMemory for &A {}
impl<A: Allocator> LengthMemory for &A {
  #[inline]
  fn sizes<'x>(&'x self, context: &'x Context) -> SizeCx<'x, Brina> {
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
    M: Wire<Brina>,
    V: Source<Brina, M> + ?Sized,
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
    M: Wire<Brina>,
    E: Source<Brina, M> + ?Sized,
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

  /// Writes one field through its selected child. An unwanted field does not inspect `value`.
  pub fn selected_field<M, V>(
    &mut self,
    head: &Head,
    value: &V,
    want: Want<'_, M::Selector>,
  ) -> Result<(), EncodeError>
  where
    M: Wire<Brina>,
    V: PartialEncode<Brina, M> + ?Sized,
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
    M: Wire<Brina>,
    E: PartialEncode<Brina, M> + ?Sized,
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

  /// Finishes the message and returns the place's output.
  pub fn finish(self) -> Result<S::Output, EncodeError> {
    self.space.done()
  }
}

impl<S: Space, L: LengthMemory> crate::brina::fetch::Writer for FieldWriter<'_, S, L> {
  fn field<M: Wire<Brina>, V: Source<Brina, M> + ?Sized>(
    &mut self,
    head: &Head,
    value: &V,
  ) -> Result<(), EncodeError> {
    FieldWriter::field::<M, V>(self, head, value)
  }
  fn list<M: Wire<Brina>, E: Source<Brina, M> + ?Sized, V: EachRef<E> + ?Sized>(
    &mut self,
    ids: &StreamIds,
    value: &V,
  ) -> Result<(), EncodeError> {
    FieldWriter::list::<M, E, V>(self, ids, value)
  }
  fn selected_field<M: Wire<Brina>, V: PartialEncode<Brina, M> + ?Sized>(
    &mut self,
    head: &Head,
    value: &V,
    want: Want<'_, M::Selector>,
  ) -> Result<(), EncodeError> {
    FieldWriter::selected_field::<M, V>(self, head, value, want)
  }
  fn selected_list<M: Wire<Brina>, E: PartialEncode<Brina, M> + ?Sized, V: EachRef<E> + ?Sized>(
    &mut self,
    ids: &StreamIds,
    value: &V,
    want: Want<'_, M::Selector>,
  ) -> Result<(), EncodeError> {
    FieldWriter::selected_list::<M, E, V>(self, ids, value, want)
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

#[cfg(test)]
mod tests {
  use super::*;
  use crate::{brina::Out, marker::StringMarker};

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
}
