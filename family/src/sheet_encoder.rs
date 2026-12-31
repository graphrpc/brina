//! A field-by-field writer for `Sheet`.
use super::Sheet;
use crate::{NonNull, Scope};
use brina_proto::{
  alloc::Allocator,
  brina::{
    Brina, Context, SingleOf,
    fetch::{self, Field, Join, More, Nil, Runs, Stream, Writes},
    field_encoder::{FieldWriter, LengthMemory, Place, Space, Unnamed},
  },
  codec::EachRef,
  error::EncodeError,
  shape::{EncodeParam, Maybe, Selectable},
  source::Source,
};
use core::{future::Future, marker::PhantomData};

type PendingField<P, Fut, V, M> = More<P, Fut, V, Field<M>>;
type PendingFeed<P, Fut, V, T, E> = More<P, Fut, V, Stream<SingleOf<T>, E>>;
type ItemsMarker<T> = SingleOf<Vec<T>>;
type FirstMarker<T> = SingleOf<NonNull<T>>;

/// Writes the fields of a sheet. A stream is written in the order supplied by its source.
///
/// Each encode operation is synchronous, so cancellation cannot interrupt a record. Dropping an
/// encoder between fields discards the unfinished message; it cannot be resumed. Fixed memory can
/// be reused with unspecified contents, and a lent buffer is restored to its original length.
/// An owned buffer goes with its encoder, after an error too: lend the one that you want to keep. A
/// buffer grows as each field needs it, so give it the room that you expect.
/// Keep fetched values separately to restart after cancellation. A join waits for all of its loads
/// before writing them in order; an error drops the other loads before it is returned.
#[must_use]
pub struct SheetEncoder<
  'c,
  T: EncodeParam<Scope, Brina>,
  S: Space,
  L: LengthMemory = Unnamed,
  const I: bool = false,
  const M: bool = false,
  const F: bool = false,
  const D: bool = false,
  P = Nil,
> {
  writer: FieldWriter<'c, S, L>,
  pending: P,
  marker: PhantomData<fn() -> T>,
}
impl<T: EncodeParam<Scope, Brina>> Sheet<T> {
  /// Opens a place with the default length-cache allocator. Finishing returns the written slice,
  /// owned buffer, or appended suffix of a lent buffer.
  pub fn encoder<'c, P: Place>(place: P, context: &'c Context) -> SheetEncoder<'c, T, P::Space> {
    SheetEncoder {
      writer: FieldWriter::new(place, context, Unnamed),
      pending: Nil,
      marker: PhantomData,
    }
  }
  /// Opens a place with the caller's length-cache allocator.
  pub fn encoder_in<'c, P: Place, A: Allocator>(
    place: P,
    context: &'c Context,
    alloc: &'c A,
  ) -> SheetEncoder<'c, T, P::Space, &'c A> {
    SheetEncoder {
      writer: FieldWriter::new(place, context, alloc),
      pending: Nil,
      marker: PhantomData,
    }
  }
}
impl<
  'c,
  S: Space,
  T: EncodeParam<Scope, Brina>,
  L: LengthMemory,
  P,
  const M: bool,
  const F: bool,
  const D: bool,
> SheetEncoder<'c, T, S, L, false, M, F, D, P>
{
  /// Writes the packed items.
  pub fn encode_items<V: Source<Brina, SingleOf<Vec<T>>>>(
    mut self,
    value: V,
  ) -> Result<SheetEncoder<'c, T, S, L, true, M, F, D, P>, EncodeError> {
    self
      .writer
      .field::<SingleOf<Vec<T>>, _>(Sheet::<T>::__ITEMS.packed(), &value)?;
    Ok(SheetEncoder {
      writer: self.writer,
      pending: self.pending,
      marker: PhantomData,
    })
  }
  /// Queues the packed items.
  pub fn fetch_items<V: Source<Brina, ItemsMarker<T>>, E, Fut: Future<Output = Result<V, E>>>(
    self,
    future: Fut,
  ) -> SheetEncoder<'c, T, S, L, true, M, F, D, PendingField<P, Fut, V, ItemsMarker<T>>> {
    SheetEncoder {
      writer: self.writer,
      pending: fetch::more(
        self.pending,
        future,
        fetch::field(*Sheet::<T>::__ITEMS.packed()),
      ),
      marker: PhantomData,
    }
  }
}
impl<
  'c,
  S: Space,
  T: EncodeParam<Scope, Brina>,
  L: LengthMemory,
  P,
  const I: bool,
  const F: bool,
  const D: bool,
> SheetEncoder<'c, T, S, L, I, false, F, D, P>
{
  /// Writes `maybe`, including a null when its marker allows one.
  pub fn encode_maybe<V: Source<Brina, SingleOf<T>>>(
    mut self,
    value: V,
  ) -> Result<SheetEncoder<'c, T, S, L, I, true, F, D, P>, EncodeError> {
    self
      .writer
      .field::<SingleOf<T>, _>(&Sheet::<T>::__MAYBE, &value)?;
    Ok(SheetEncoder {
      writer: self.writer,
      pending: self.pending,
      marker: PhantomData,
    })
  }
  /// Queues `maybe`, including a null when its marker allows one.
  pub fn fetch_maybe<V: Source<Brina, SingleOf<T>>, E, Fut: Future<Output = Result<V, E>>>(
    self,
    future: Fut,
  ) -> SheetEncoder<'c, T, S, L, I, true, F, D, PendingField<P, Fut, V, SingleOf<T>>> {
    SheetEncoder {
      writer: self.writer,
      pending: fetch::more(self.pending, future, fetch::field(Sheet::<T>::__MAYBE)),
      marker: PhantomData,
    }
  }
}
impl<
  'c,
  S: Space,
  T: EncodeParam<Scope, Brina>,
  L: LengthMemory,
  P,
  const I: bool,
  const M: bool,
  const D: bool,
> SheetEncoder<'c, T, S, L, I, M, false, D, P>
{
  /// Writes the non-null first value.
  pub fn encode_first<V: Source<Brina, SingleOf<NonNull<T>>>>(
    mut self,
    value: V,
  ) -> Result<SheetEncoder<'c, T, S, L, I, M, true, D, P>, EncodeError> {
    self
      .writer
      .field::<SingleOf<NonNull<T>>, _>(&Sheet::<T>::__FIRST, &value)?;
    Ok(SheetEncoder {
      writer: self.writer,
      pending: self.pending,
      marker: PhantomData,
    })
  }
  /// Queues the non-null first value.
  pub fn fetch_first<V: Source<Brina, FirstMarker<T>>, E, Fut: Future<Output = Result<V, E>>>(
    self,
    future: Fut,
  ) -> SheetEncoder<'c, T, S, L, I, M, true, D, PendingField<P, Fut, V, FirstMarker<T>>> {
    SheetEncoder {
      writer: self.writer,
      pending: fetch::more(self.pending, future, fetch::field(Sheet::<T>::__FIRST)),
      marker: PhantomData,
    }
  }
}
impl<
  'c,
  S: Space,
  T: EncodeParam<Scope, Brina>,
  L: LengthMemory,
  P,
  const I: bool,
  const M: bool,
  const F: bool,
> SheetEncoder<'c, T, S, L, I, M, F, false, P>
{
  /// Writes the feed as a stream.
  pub fn encode_feed<E: Source<Brina, SingleOf<T>> + ?Sized, V: EachRef<E>>(
    mut self,
    value: V,
  ) -> Result<SheetEncoder<'c, T, S, L, I, M, F, true, P>, EncodeError> {
    self
      .writer
      .list::<SingleOf<T>, E, V>(&Sheet::<T>::__FEED, &value)?;
    Ok(SheetEncoder {
      writer: self.writer,
      pending: self.pending,
      marker: PhantomData,
    })
  }
  /// Queues the feed as a stream.
  pub fn fetch_feed<
    E: Source<Brina, SingleOf<T>> + ?Sized,
    V: EachRef<E>,
    Error,
    Fut: Future<Output = Result<V, Error>>,
  >(
    self,
    future: Fut,
  ) -> SheetEncoder<'c, T, S, L, I, M, F, true, PendingFeed<P, Fut, V, T, E>> {
    SheetEncoder {
      writer: self.writer,
      pending: fetch::more(self.pending, future, fetch::stream(Sheet::<T>::__FEED)),
      marker: PhantomData,
    }
  }
}
impl<
  'c,
  S: Space,
  T: EncodeParam<Scope, Brina>,
  L: LengthMemory,
  P,
  const I: bool,
  const M: bool,
  const F: bool,
  const D: bool,
> SheetEncoder<'c, T, S, L, I, M, F, D, P>
{
  /// Waits for the queued fields together, then writes them in queue order.
  pub fn join<E>(self) -> Join<SheetEncoder<'c, T, S, L, I, M, F, D>, P, E>
  where
    E: From<EncodeError>,
    P: Runs<E> + Writes<FieldWriter<'c, S, L>>,
  {
    let Self {
      writer, pending, ..
    } = self;
    let end = SheetEncoder {
      writer,
      pending: Nil,
      marker: PhantomData,
    };
    fetch::join(end, pending, |end, pending| {
      Writes::write(pending, &mut end.writer)
    })
  }
}
impl<S: Space, T: EncodeParam<Scope, Brina>, L: LengthMemory>
  SheetEncoder<'_, T, S, L, true, true, true, true>
{
  /// Finishes a sheet with every field supplied.
  pub fn finish(self) -> Result<S::Output, EncodeError> {
    self.writer.finish()
  }
}
impl<S: Space, T: EncodeParam<Scope, Brina> + Selectable<Null = Maybe>, L: LengthMemory>
  SheetEncoder<'_, T, S, L, true, false, true, true>
{
  /// Finishes a sheet whose nullable `maybe` field was omitted.
  pub fn finish(self) -> Result<S::Output, EncodeError> {
    self.writer.finish()
  }
}
