//! A selected field-by-field writer for `Sheet`.
use super::{Sheet, SheetSelector};
use crate::{NonNull, Scope};
use brina_proto::{
  alloc::{Allocator, Global},
  codec::{EachRef, PartialEncode},
  error::EncodeError,
  selector::Want,
  shape::EncodeParam,
  sheer::{
    Context, Sheer, SingleOf,
    fetch::{self, Join, More, Nil, Runs, SelectedField, SelectedStream, Writes},
    field_encoder::{FieldWriter, LengthMemory, Place, Space, Unnamed},
  },
};
use core::{future::Future, marker::PhantomData};

type PendingSelected<'s, P, Fut, V, M> = More<P, Fut, V, SelectedField<'s, M>>;
type PendingFeed<'s, P, Fut, V, T, E> = More<P, Fut, V, SelectedStream<'s, SingleOf<T>, E>>;
type ItemsMarker<T> = SingleOf<Vec<T>>;
type FirstMarker<T> = SingleOf<NonNull<T>>;

/// Writes any subset of a sheet through a borrowed selection.
///
/// An unselected value is dropped without inspecting it; an unselected future is dropped without
/// a poll. A selected child is projected even when its request is everything. A stream keeps one
/// record per supplied item. Immediate fields write when called, and queued fields write in their
/// registration order at `join`. Cancellation discards the unfinished message and restores a lent
/// buffer's original length. An owned buffer goes with its encoder, after an error too: lend the
/// one that you want to keep. A buffer grows as each field needs it, so give it the room that you
/// expect. Fixed memory can be reused with unspecified contents.
#[must_use]
pub struct PartialSheetEncoder<
  's,
  'c,
  T: EncodeParam<Scope, Sheer>,
  S: Space,
  L: LengthMemory = Unnamed,
  B: Allocator + Clone = Global,
  const I: bool = false,
  const M: bool = false,
  const F: bool = false,
  const D: bool = false,
  P = Nil,
> {
  writer: FieldWriter<'c, S, L>,
  selector: &'s SheetSelector<T::Selector, B>,
  pending: P,
  marker: PhantomData<fn() -> T>,
}
impl<T: EncodeParam<Scope, Sheer>> Sheet<T> {
  /// Opens a place for selected fields, using the default length-cache allocator.
  pub fn partial_encoder<'s, 'c, P: Place, B: Allocator + Clone>(
    place: P,
    selector: &'s SheetSelector<T::Selector, B>,
    context: &'c Context,
  ) -> PartialSheetEncoder<'s, 'c, T, P::Space, Unnamed, B> {
    PartialSheetEncoder {
      writer: FieldWriter::new(place, context, Unnamed),
      selector,
      pending: Nil,
      marker: PhantomData,
    }
  }
}
impl<T: EncodeParam<Scope, Sheer>, C: Allocator> Sheet<T, C> {
  /// Opens a place for selected fields, using the caller's length-cache allocator.
  pub fn partial_encoder_in<'s, 'c, P: Place, A: Allocator, B: Allocator + Clone>(
    place: P,
    selector: &'s SheetSelector<T::Selector, B>,
    context: &'c Context,
    alloc: &'c A,
  ) -> PartialSheetEncoder<'s, 'c, T, P::Space, &'c A, B> {
    PartialSheetEncoder {
      writer: FieldWriter::new(place, context, alloc),
      selector,
      pending: Nil,
      marker: PhantomData,
    }
  }
}
impl<
  's,
  'c,
  T: EncodeParam<Scope, Sheer>,
  S: Space,
  L: LengthMemory,
  B: Allocator + Clone,
  P,
  const M: bool,
  const F: bool,
  const D: bool,
> PartialSheetEncoder<'s, 'c, T, S, L, B, false, M, F, D, P>
{
  /// Writes the selected packed items.
  pub fn encode_items<V: PartialEncode<Sheer, SingleOf<Vec<T>>>>(
    mut self,
    value: V,
  ) -> Result<PartialSheetEncoder<'s, 'c, T, S, L, B, true, M, F, D, P>, EncodeError> {
    self.writer.selected_field::<SingleOf<Vec<T>>, _>(
      Sheet::<T>::__ITEMS.packed(),
      &value,
      self.selector.want_items(),
    )?;
    Ok(PartialSheetEncoder {
      writer: self.writer,
      selector: self.selector,
      pending: self.pending,
      marker: PhantomData,
    })
  }
  /// Queues the selected packed items, or drops an unselected future.
  #[allow(clippy::type_complexity)]
  pub fn fetch_items<
    V: PartialEncode<Sheer, ItemsMarker<T>>,
    E,
    Fut: Future<Output = Result<V, E>>,
  >(
    self,
    future: Fut,
  ) -> PartialSheetEncoder<
    's,
    'c,
    T,
    S,
    L,
    B,
    true,
    M,
    F,
    D,
    PendingSelected<'s, P, Fut, V, ItemsMarker<T>>,
  > {
    let want = self.selector.want_items();
    let enabled = !matches!(want, Want::None);
    PartialSheetEncoder {
      writer: self.writer,
      selector: self.selector,
      pending: fetch::more_if(
        self.pending,
        future,
        fetch::selected_field(*Sheet::<T>::__ITEMS.packed(), want),
        enabled,
      ),
      marker: PhantomData,
    }
  }
}
impl<
  's,
  'c,
  T: EncodeParam<Scope, Sheer>,
  S: Space,
  L: LengthMemory,
  B: Allocator + Clone,
  P,
  const I: bool,
  const F: bool,
  const D: bool,
> PartialSheetEncoder<'s, 'c, T, S, L, B, I, false, F, D, P>
{
  /// Writes the selected `maybe`, including its nullable form when present.
  pub fn encode_maybe<V: PartialEncode<Sheer, SingleOf<T>>>(
    mut self,
    value: V,
  ) -> Result<PartialSheetEncoder<'s, 'c, T, S, L, B, I, true, F, D, P>, EncodeError> {
    self.writer.selected_field::<SingleOf<T>, _>(
      &Sheet::<T>::__MAYBE,
      &value,
      self.selector.want_maybe(),
    )?;
    Ok(PartialSheetEncoder {
      writer: self.writer,
      selector: self.selector,
      pending: self.pending,
      marker: PhantomData,
    })
  }
  /// Queues the selected `maybe`, or drops an unselected future.
  #[allow(clippy::type_complexity)]
  pub fn fetch_maybe<
    V: PartialEncode<Sheer, SingleOf<T>>,
    E,
    Fut: Future<Output = Result<V, E>>,
  >(
    self,
    future: Fut,
  ) -> PartialSheetEncoder<
    's,
    'c,
    T,
    S,
    L,
    B,
    I,
    true,
    F,
    D,
    PendingSelected<'s, P, Fut, V, SingleOf<T>>,
  > {
    let want = self.selector.want_maybe();
    let enabled = !matches!(want, Want::None);
    PartialSheetEncoder {
      writer: self.writer,
      selector: self.selector,
      pending: fetch::more_if(
        self.pending,
        future,
        fetch::selected_field(Sheet::<T>::__MAYBE, want),
        enabled,
      ),
      marker: PhantomData,
    }
  }
}
impl<
  's,
  'c,
  T: EncodeParam<Scope, Sheer>,
  S: Space,
  L: LengthMemory,
  B: Allocator + Clone,
  P,
  const I: bool,
  const M: bool,
  const D: bool,
> PartialSheetEncoder<'s, 'c, T, S, L, B, I, M, false, D, P>
{
  /// Writes the selected non-null first value.
  pub fn encode_first<V: PartialEncode<Sheer, SingleOf<NonNull<T>>>>(
    mut self,
    value: V,
  ) -> Result<PartialSheetEncoder<'s, 'c, T, S, L, B, I, M, true, D, P>, EncodeError> {
    self.writer.selected_field::<SingleOf<NonNull<T>>, _>(
      &Sheet::<T>::__FIRST,
      &value,
      self.selector.want_first(),
    )?;
    Ok(PartialSheetEncoder {
      writer: self.writer,
      selector: self.selector,
      pending: self.pending,
      marker: PhantomData,
    })
  }
  /// Queues the selected first value, or drops an unselected future.
  #[allow(clippy::type_complexity)]
  pub fn fetch_first<
    V: PartialEncode<Sheer, FirstMarker<T>>,
    E,
    Fut: Future<Output = Result<V, E>>,
  >(
    self,
    future: Fut,
  ) -> PartialSheetEncoder<
    's,
    'c,
    T,
    S,
    L,
    B,
    I,
    M,
    true,
    D,
    PendingSelected<'s, P, Fut, V, FirstMarker<T>>,
  > {
    let want = self.selector.want_first();
    let enabled = !matches!(want, Want::None);
    PartialSheetEncoder {
      writer: self.writer,
      selector: self.selector,
      pending: fetch::more_if(
        self.pending,
        future,
        fetch::selected_field(Sheet::<T>::__FIRST, want),
        enabled,
      ),
      marker: PhantomData,
    }
  }
}
impl<
  's,
  'c,
  T: EncodeParam<Scope, Sheer>,
  S: Space,
  L: LengthMemory,
  B: Allocator + Clone,
  P,
  const I: bool,
  const M: bool,
  const F: bool,
> PartialSheetEncoder<'s, 'c, T, S, L, B, I, M, F, false, P>
{
  /// Writes the selected feed as a stream.
  pub fn encode_feed<E: PartialEncode<Sheer, SingleOf<T>> + ?Sized, V: EachRef<E>>(
    mut self,
    value: V,
  ) -> Result<PartialSheetEncoder<'s, 'c, T, S, L, B, I, M, F, true, P>, EncodeError> {
    self.writer.selected_list::<SingleOf<T>, E, V>(
      &Sheet::<T>::__FEED,
      &value,
      self.selector.want_feed(),
    )?;
    Ok(PartialSheetEncoder {
      writer: self.writer,
      selector: self.selector,
      pending: self.pending,
      marker: PhantomData,
    })
  }
  /// Queues the selected feed, or drops an unselected future.
  #[allow(clippy::type_complexity)]
  pub fn fetch_feed<
    E: PartialEncode<Sheer, SingleOf<T>> + ?Sized,
    V: EachRef<E>,
    Error,
    Fut: Future<Output = Result<V, Error>>,
  >(
    self,
    future: Fut,
  ) -> PartialSheetEncoder<'s, 'c, T, S, L, B, I, M, F, true, PendingFeed<'s, P, Fut, V, T, E>> {
    let want = self.selector.want_feed();
    let enabled = !matches!(want, Want::None);
    PartialSheetEncoder {
      writer: self.writer,
      selector: self.selector,
      pending: fetch::more_if(
        self.pending,
        future,
        fetch::selected_stream(Sheet::<T>::__FEED, want),
        enabled,
      ),
      marker: PhantomData,
    }
  }
}
impl<
  's,
  'c,
  T: EncodeParam<Scope, Sheer>,
  S: Space,
  L: LengthMemory,
  B: Allocator + Clone,
  P,
  const I: bool,
  const M: bool,
  const F: bool,
  const D: bool,
> PartialSheetEncoder<'s, 'c, T, S, L, B, I, M, F, D, P>
{
  /// Waits for the selected queued fields together, then writes them in order.
  pub fn join<E>(self) -> Join<PartialSheetEncoder<'s, 'c, T, S, L, B, I, M, F, D>, P, E>
  where
    E: From<EncodeError>,
    P: Runs<E> + Writes<FieldWriter<'c, S, L>>,
  {
    let Self {
      writer,
      selector,
      pending,
      ..
    } = self;
    let end = PartialSheetEncoder {
      writer,
      selector,
      pending: Nil,
      marker: PhantomData,
    };
    fetch::join(end, pending, |end, pending| {
      Writes::write(pending, &mut end.writer)
    })
  }
}
impl<
  T: EncodeParam<Scope, Sheer>,
  S: Space,
  L: LengthMemory,
  B: Allocator + Clone,
  const I: bool,
  const M: bool,
  const F: bool,
  const D: bool,
> PartialSheetEncoder<'_, '_, T, S, L, B, I, M, F, D>
{
  /// Finishes the selected body, even when no fields were supplied.
  pub fn finish(self) -> Result<S::Output, EncodeError> {
    self.writer.finish()
  }
}
