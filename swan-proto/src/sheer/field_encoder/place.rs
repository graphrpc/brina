//! Sealed output places for an encoder.
//!
//! A fixed slice gives back its written front. An owned buffer gives itself back, with the
//! message appended. A lent buffer gives back the appended slice and is truncated to its
//! original length if its encoder is dropped before finishing.

use crate::{
  alloc::Allocator,
  error::{EncodeError, NoRoom},
  sheer::Out,
  window::{Origin, Tail},
};
use core::mem::MaybeUninit;
use packvec::{InlineSize, VecMut, buf::UninitSlice};

mod sealed {
  pub trait Place {}
  pub trait Space {}
  pub trait Buffer {}
}

/// A place into which an encoder writes its records.
#[doc(hidden)]
pub trait Place: sealed::Place {
  /// The state that owns or borrows this place while the encoder is alive.
  type Space: Space;
  /// Opens the place.
  fn open(self) -> Self::Space;
}

/// The state behind a place while records are written.
#[doc(hidden)]
pub trait Space: sealed::Space {
  /// What a finished encoder gives back.
  type Output;
  /// Writes one measured record.
  fn record(
    &mut self,
    expected: usize,
    write: impl FnOnce(&mut Out<'_>) -> Result<(), EncodeError>,
  ) -> Result<(), EncodeError>;
  /// Finishes the message.
  fn done(self) -> Result<Self::Output, EncodeError>;
}

fn record(
  out: &mut Out<'_>,
  expected: usize,
  write: impl FnOnce(&mut Out<'_>) -> Result<(), EncodeError>,
) -> Result<(), EncodeError> {
  let room = out.room();
  if expected > room {
    return Err(NoRoom::new(expected, room).into());
  }
  let start = out.mark();
  match write(out) {
    Err(EncodeError::NoRoom(refused))
      if out
        .mark()
        .checked_sub(start)
        .and_then(|written| written.checked_add(refused.requested()))
        .is_none_or(|end| end > expected) =>
    {
      return Err(EncodeError::SizeMismatch);
    }
    result => result?,
  }
  let actual = out
    .mark()
    .checked_sub(start)
    .ok_or(EncodeError::SizeMismatch)?;
  if actual == expected {
    Ok(())
  } else {
    Err(EncodeError::SizeMismatch)
  }
}

/// A fixed memory region and the identity of the memory originally supplied.
#[doc(hidden)]
pub struct SliceSpace<'a> {
  out: Out<'a>,
  origin: Origin,
}
impl sealed::Space for SliceSpace<'_> {}
impl<'a> Space for SliceSpace<'a> {
  type Output = &'a mut [u8];
  fn record(
    &mut self,
    expected: usize,
    write: impl FnOnce(&mut Out<'_>) -> Result<(), EncodeError>,
  ) -> Result<(), EncodeError> {
    record(&mut self.out, expected, write)
  }
  fn done(self) -> Result<Self::Output, EncodeError> {
    self.out.finish_checked(self.origin)
  }
}
impl sealed::Place for &mut [u8] {}
impl<'a> Place for &'a mut [u8] {
  type Space = SliceSpace<'a>;
  fn open(self) -> Self::Space {
    let (out, origin) = Out::start(self);
    SliceSpace { out, origin }
  }
}
impl sealed::Place for &mut [MaybeUninit<u8>] {}
impl<'a> Place for &'a mut [MaybeUninit<u8>] {
  type Space = SliceSpace<'a>;
  fn open(self) -> Self::Space {
    let (out, origin) = Out::start(self);
    SliceSpace { out, origin }
  }
}
impl<const N: usize> sealed::Place for &mut [u8; N] {}
impl<'a, const N: usize> Place for &'a mut [u8; N] {
  type Space = SliceSpace<'a>;
  fn open(self) -> Self::Space {
    Place::open(&mut self[..])
  }
}
impl<const N: usize> sealed::Place for &mut [MaybeUninit<u8>; N] {}
impl<'a, const N: usize> Place for &'a mut [MaybeUninit<u8>; N] {
  type Space = SliceSpace<'a>;
  fn open(self) -> Self::Space {
    Place::open(&mut self[..])
  }
}
impl sealed::Place for &mut UninitSlice {}
impl<'a> Place for &'a mut UninitSlice {
  type Space = SliceSpace<'a>;
  fn open(self) -> Self::Space {
    let (out, origin) = Out::start(self);
    SliceSpace { out, origin }
  }
}

/// A supported buffer, with a way to restore its original length.
#[doc(hidden)]
pub trait Buffer: Tail + sealed::Buffer {
  /// Shortens the buffer to its original length.
  fn truncate_to(&mut self, len: usize);
  /// The initialized bytes.
  fn bytes_mut(&mut self) -> &mut [u8];
}

#[cfg(any(feature = "std", feature = "alloc"))]
impl<A: Allocator> sealed::Buffer for std::vec::Vec<u8, A> {}
#[cfg(any(feature = "std", feature = "alloc"))]
impl<A: Allocator> Buffer for std::vec::Vec<u8, A> {
  fn truncate_to(&mut self, len: usize) {
    self.truncate(len);
  }
  fn bytes_mut(&mut self) -> &mut [u8] {
    self.as_mut_slice()
  }
}
impl<S: InlineSize, A: Allocator> sealed::Buffer for VecMut<u8, S, A> {}
impl<S: InlineSize, A: Allocator> Buffer for VecMut<u8, S, A> {
  fn truncate_to(&mut self, len: usize) {
    self.truncate(len);
  }
  fn bytes_mut(&mut self) -> &mut [u8] {
    self.as_mut()
  }
}

/// A buffer owned by its encoder.
#[doc(hidden)]
pub struct OwnedSpace<B: Buffer>(B);
impl<B: Buffer> sealed::Space for OwnedSpace<B> {}
impl<B: Buffer> Space for OwnedSpace<B> {
  type Output = B;
  fn record(
    &mut self,
    expected: usize,
    write: impl FnOnce(&mut Out<'_>) -> Result<(), EncodeError>,
  ) -> Result<(), EncodeError> {
    Out::append(&mut self.0, expected, |out| record(out, expected, write))
  }
  fn done(self) -> Result<B, EncodeError> {
    Ok(self.0)
  }
}

/// A lent buffer whose appended message is rolled back on drop.
#[doc(hidden)]
pub struct LentSpace<'a, B: Buffer> {
  buffer: Option<&'a mut B>,
  start: usize,
}
impl<B: Buffer> Drop for LentSpace<'_, B> {
  fn drop(&mut self) {
    if let Some(buffer) = self.buffer.as_deref_mut() {
      buffer.truncate_to(self.start);
    }
  }
}
impl<B: Buffer> sealed::Space for LentSpace<'_, B> {}
impl<'a, B: Buffer> Space for LentSpace<'a, B> {
  type Output = &'a mut [u8];
  fn record(
    &mut self,
    expected: usize,
    write: impl FnOnce(&mut Out<'_>) -> Result<(), EncodeError>,
  ) -> Result<(), EncodeError> {
    Out::append(
      self.buffer.as_deref_mut().expect("live encoder"),
      expected,
      |out| record(out, expected, write),
    )
  }
  fn done(mut self) -> Result<Self::Output, EncodeError> {
    let buffer = self.buffer.take().expect("live encoder");
    Ok(&mut buffer.bytes_mut()[self.start..])
  }
}

#[cfg(any(feature = "std", feature = "alloc"))]
impl<A: Allocator> sealed::Place for std::vec::Vec<u8, A> {}
#[cfg(any(feature = "std", feature = "alloc"))]
impl<A: Allocator> Place for std::vec::Vec<u8, A> {
  type Space = OwnedSpace<Self>;
  fn open(self) -> Self::Space {
    OwnedSpace(self)
  }
}
#[cfg(any(feature = "std", feature = "alloc"))]
impl<A: Allocator> sealed::Place for &mut std::vec::Vec<u8, A> {}
#[cfg(any(feature = "std", feature = "alloc"))]
impl<'a, A: Allocator> Place for &'a mut std::vec::Vec<u8, A> {
  type Space = LentSpace<'a, std::vec::Vec<u8, A>>;
  fn open(self) -> Self::Space {
    let start = self.len();
    LentSpace {
      buffer: Some(self),
      start,
    }
  }
}
impl<S: InlineSize, A: Allocator> sealed::Place for VecMut<u8, S, A> {}
impl<S: InlineSize, A: Allocator> Place for VecMut<u8, S, A> {
  type Space = OwnedSpace<Self>;
  fn open(self) -> Self::Space {
    OwnedSpace(self)
  }
}
impl<S: InlineSize, A: Allocator> sealed::Place for &mut VecMut<u8, S, A> {}
impl<'a, S: InlineSize, A: Allocator> Place for &'a mut VecMut<u8, S, A> {
  type Space = LentSpace<'a, VecMut<u8, S, A>>;
  fn open(self) -> Self::Space {
    let start = self.len();
    LentSpace {
      buffer: Some(self),
      start,
    }
  }
}
