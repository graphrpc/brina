//! Named, runtime-independent futures for groups of fields.
use crate::{
  brina::{Brina, field::Head, stream::StreamIds},
  codec::{EachEntry, EachRef, PartialEncode},
  error::EncodeError,
  marker::{KeyMarker, Wire},
  selector::Want,
  source::Source,
};
use core::{
  future::Future,
  marker::PhantomData,
  pin::Pin,
  task::{Context, Poll},
};
use vitrina::Presence;

/// The field-writing operations used after a group is ready.
#[doc(hidden)]
pub trait Writer {
  /// Writes one field.
  fn field<M: Wire<Brina>, V: Source<Brina, M> + ?Sized>(
    &mut self,
    head: &Head,
    value: &V,
  ) -> Result<(), EncodeError>;
  /// Writes one streamed list.
  fn list<M: Wire<Brina>, E: Source<Brina, M> + ?Sized, V: EachRef<E> + ?Sized>(
    &mut self,
    ids: &StreamIds,
    value: &V,
  ) -> Result<(), EncodeError>;
  /// Writes one streamed map.
  fn map<
    KM: Wire<Brina> + KeyMarker,
    VM: Wire<Brina>,
    K: Source<Brina, KM>,
    V: Source<Brina, VM>,
    C: EachEntry<K, V> + ?Sized,
  >(
    &mut self,
    ids: &StreamIds,
    value: &C,
  ) -> Result<(), EncodeError>;
  /// Writes one three-state field.
  fn presence_field<M: Wire<Brina>, V: Source<Brina, M> + ?Sized>(
    &mut self,
    head: &Head,
    null: &Head,
    value: Presence<&V>,
  ) -> Result<(), EncodeError>;
  /// Writes one three-state streamed list.
  fn presence_list<M: Wire<Brina>, E: Source<Brina, M> + ?Sized, V: EachRef<E> + ?Sized>(
    &mut self,
    ids: &StreamIds,
    null: &Head,
    value: Presence<&V>,
  ) -> Result<(), EncodeError>;
  /// Writes one three-state streamed map.
  fn presence_map<
    KM: Wire<Brina> + KeyMarker,
    VM: Wire<Brina>,
    K: Source<Brina, KM>,
    V: Source<Brina, VM>,
    C: EachEntry<K, V> + ?Sized,
  >(
    &mut self,
    ids: &StreamIds,
    null: &Head,
    value: Presence<&C>,
  ) -> Result<(), EncodeError>;
  /// Writes a selected field.
  fn selected_field<M: Wire<Brina>, V: PartialEncode<Brina, M> + ?Sized>(
    &mut self,
    head: &Head,
    value: &V,
    want: Want<'_, M::Selector>,
  ) -> Result<(), EncodeError>;
  /// Writes a selected streamed list.
  fn selected_list<M: Wire<Brina>, E: PartialEncode<Brina, M> + ?Sized, V: EachRef<E> + ?Sized>(
    &mut self,
    ids: &StreamIds,
    value: &V,
    want: Want<'_, M::Selector>,
  ) -> Result<(), EncodeError>;
  /// Writes a selected streamed map.
  fn selected_map<
    KM: Wire<Brina> + KeyMarker,
    VM: Wire<Brina>,
    K: Source<Brina, KM>,
    V: PartialEncode<Brina, VM>,
    C: EachEntry<K, V> + ?Sized,
  >(
    &mut self,
    ids: &StreamIds,
    value: &C,
    want: Want<'_, VM::Selector>,
  ) -> Result<(), EncodeError>;
  /// Writes a selected three-state field.
  fn selected_presence_field<M: Wire<Brina>, V: PartialEncode<Brina, M> + ?Sized>(
    &mut self,
    head: &Head,
    null: &Head,
    value: Presence<&V>,
    want: Want<'_, M::Selector>,
  ) -> Result<(), EncodeError>;
  /// Writes a selected three-state streamed list.
  fn selected_presence_list<
    M: Wire<Brina>,
    E: PartialEncode<Brina, M> + ?Sized,
    V: EachRef<E> + ?Sized,
  >(
    &mut self,
    ids: &StreamIds,
    null: &Head,
    value: Presence<&V>,
    want: Want<'_, M::Selector>,
  ) -> Result<(), EncodeError>;
  /// Writes a selected three-state streamed map.
  fn selected_presence_map<
    KM: Wire<Brina> + KeyMarker,
    VM: Wire<Brina>,
    K: Source<Brina, KM>,
    V: PartialEncode<Brina, VM>,
    C: EachEntry<K, V> + ?Sized,
  >(
    &mut self,
    ids: &StreamIds,
    null: &Head,
    value: Presence<&C>,
    want: Want<'_, VM::Selector>,
  ) -> Result<(), EncodeError>;
}
/// No pending fields.
#[doc(hidden)]
pub struct Nil;

pin_project_lite::pin_project! {
  /// A pending field after the preceding group.
  #[doc(hidden)]
  pub struct More<P, F, V, T> {
    #[pin] rest: P,
    #[pin] future: Option<F>,
    value: Option<V>,
    tag: T,
    enabled: bool,
  }
}
/// Appends a future to a pending group.
#[doc(hidden)]
pub fn more<P, F, V, T>(rest: P, future: F, tag: T) -> More<P, F, V, T> {
  more_if(rest, future, tag, true)
}
/// Appends a future, dropping it immediately when the field is not selected.
#[doc(hidden)]
pub fn more_if<P, F, V, T>(rest: P, future: F, tag: T, enabled: bool) -> More<P, F, V, T> {
  let future = if enabled {
    Some(future)
  } else {
    drop(future);
    None
  };
  More {
    rest,
    future,
    value: None,
    tag,
    enabled,
  }
}
/// Polls a group until every value is ready.
#[doc(hidden)]
pub trait Runs<E> {
  /// Polls every unready future once.
  fn run(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Result<(), E>>;
}
impl<E> Runs<E> for Nil {
  fn run(self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<Result<(), E>> {
    Poll::Ready(Ok(()))
  }
}
impl<E, P: Runs<E>, F: Future<Output = Result<V, E>>, V, T> Runs<E> for More<P, F, V, T> {
  fn run(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Result<(), E>> {
    let mut this = self.project();
    let rest_ready = match this.rest.as_mut().run(cx) {
      Poll::Ready(Ok(())) => true,
      Poll::Ready(Err(error)) => return Poll::Ready(Err(error)),
      Poll::Pending => false,
    };
    let mut this_ready = true;
    if let Some(future) = this.future.as_mut().as_pin_mut() {
      match future.poll(cx) {
        Poll::Ready(Ok(value)) => {
          *this.value = Some(value);
          this.future.set(None);
        }
        Poll::Ready(Err(error)) => return Poll::Ready(Err(error)),
        Poll::Pending => this_ready = false,
      }
    }
    if rest_ready && this_ready {
      Poll::Ready(Ok(()))
    } else {
      Poll::Pending
    }
  }
}
/// A tag that writes one fetched value.
#[doc(hidden)]
pub trait Tag<W: Writer, V> {
  /// Writes a ready value.
  fn write(&self, writer: &mut W, value: &V) -> Result<(), EncodeError>;
}
/// A singular field's identifier and marker.
#[doc(hidden)]
pub struct Field<M> {
  head: Head,
  marker: PhantomData<fn() -> M>,
}
/// Makes a singular field tag.
#[doc(hidden)]
pub const fn field<M>(head: Head) -> Field<M> {
  Field {
    head,
    marker: PhantomData,
  }
}
impl<W: Writer, M: Wire<Brina>, V: Source<Brina, M>> Tag<W, V> for Field<M> {
  fn write(&self, writer: &mut W, value: &V) -> Result<(), EncodeError> {
    writer.field::<M, V>(&self.head, value)
  }
}
/// A streamed list's identifiers and element marker.
#[doc(hidden)]
pub struct Stream<M, E: ?Sized> {
  ids: StreamIds,
  marker: PhantomData<fn(&E) -> M>,
}
/// Makes a streamed list tag.
#[doc(hidden)]
pub const fn stream<M, E: ?Sized>(ids: StreamIds) -> Stream<M, E> {
  Stream {
    ids,
    marker: PhantomData,
  }
}
impl<W: Writer, M: Wire<Brina>, E: Source<Brina, M> + ?Sized, V: EachRef<E>> Tag<W, V>
  for Stream<M, E>
{
  fn write(&self, writer: &mut W, value: &V) -> Result<(), EncodeError> {
    writer.list::<M, E, V>(&self.ids, value)
  }
}
type MapMarkers<KM, VM, K, V> = PhantomData<fn(&K, &V) -> (KM, VM)>;

/// A streamed map's identifiers and key/value markers.
#[doc(hidden)]
pub struct MapStream<KM, VM, K, V> {
  ids: StreamIds,
  marker: MapMarkers<KM, VM, K, V>,
}
/// Makes a streamed map tag.
#[doc(hidden)]
pub const fn map_stream<KM: KeyMarker, VM, K, V>(ids: StreamIds) -> MapStream<KM, VM, K, V> {
  MapStream {
    ids,
    marker: PhantomData,
  }
}
impl<
  W: Writer,
  KM: Wire<Brina> + KeyMarker,
  VM: Wire<Brina>,
  K: Source<Brina, KM>,
  V: Source<Brina, VM>,
  C: EachEntry<K, V>,
> Tag<W, C> for MapStream<KM, VM, K, V>
{
  fn write(&self, writer: &mut W, value: &C) -> Result<(), EncodeError> {
    writer.map::<KM, VM, K, V, C>(&self.ids, value)
  }
}
/// A three-state singular field's headers and marker.
#[doc(hidden)]
pub struct PresenceField<M> {
  head: Head,
  null: Head,
  marker: PhantomData<fn() -> M>,
}
/// Makes a three-state singular field tag.
#[doc(hidden)]
pub const fn presence_field<M>(head: Head, null: Head) -> PresenceField<M> {
  PresenceField {
    head,
    null,
    marker: PhantomData,
  }
}
impl<W: Writer, M: Wire<Brina>, V: Source<Brina, M>> Tag<W, Presence<V>> for PresenceField<M> {
  fn write(&self, writer: &mut W, value: &Presence<V>) -> Result<(), EncodeError> {
    writer.presence_field::<M, V>(&self.head, &self.null, value.as_ref())
  }
}
/// A three-state streamed list's identifiers, null header, and element marker.
#[doc(hidden)]
pub struct PresenceStream<M, E: ?Sized> {
  ids: StreamIds,
  null: Head,
  marker: PhantomData<fn(&E) -> M>,
}
/// Makes a three-state streamed list tag.
#[doc(hidden)]
pub const fn presence_stream<M, E: ?Sized>(ids: StreamIds, null: Head) -> PresenceStream<M, E> {
  PresenceStream {
    ids,
    null,
    marker: PhantomData,
  }
}
impl<W: Writer, M: Wire<Brina>, E: Source<Brina, M> + ?Sized, V: EachRef<E>> Tag<W, Presence<V>>
  for PresenceStream<M, E>
{
  fn write(&self, writer: &mut W, value: &Presence<V>) -> Result<(), EncodeError> {
    writer.presence_list::<M, E, V>(&self.ids, &self.null, value.as_ref())
  }
}
/// A three-state streamed map's identifiers, null header, and key/value markers.
#[doc(hidden)]
pub struct PresenceMapStream<KM, VM, K, V> {
  ids: StreamIds,
  null: Head,
  marker: MapMarkers<KM, VM, K, V>,
}
/// Makes a three-state streamed map tag.
#[doc(hidden)]
pub const fn presence_map_stream<KM: KeyMarker, VM, K, V>(
  ids: StreamIds,
  null: Head,
) -> PresenceMapStream<KM, VM, K, V> {
  PresenceMapStream {
    ids,
    null,
    marker: PhantomData,
  }
}
impl<
  W: Writer,
  KM: Wire<Brina> + KeyMarker,
  VM: Wire<Brina>,
  K: Source<Brina, KM>,
  V: Source<Brina, VM>,
  C: EachEntry<K, V>,
> Tag<W, Presence<C>> for PresenceMapStream<KM, VM, K, V>
{
  fn write(&self, writer: &mut W, value: &Presence<C>) -> Result<(), EncodeError> {
    writer.presence_map::<KM, VM, K, V, C>(&self.ids, &self.null, value.as_ref())
  }
}
/// A singular field and its selected child.
#[doc(hidden)]
pub struct SelectedField<'s, M: Wire<Brina>> {
  head: Head,
  want: Want<'s, M::Selector>,
  marker: PhantomData<fn() -> M>,
}
/// Makes a selected singular-field tag.
#[doc(hidden)]
pub fn selected_field<M: Wire<Brina>>(
  head: Head,
  want: Want<'_, M::Selector>,
) -> SelectedField<'_, M> {
  SelectedField {
    head,
    want,
    marker: PhantomData,
  }
}
impl<W: Writer, M: Wire<Brina>, V: PartialEncode<Brina, M>> Tag<W, V> for SelectedField<'_, M> {
  fn write(&self, writer: &mut W, value: &V) -> Result<(), EncodeError> {
    writer.selected_field::<M, V>(&self.head, value, self.want)
  }
}
/// A streamed list and its selected child.
#[doc(hidden)]
pub struct SelectedStream<'s, M: Wire<Brina>, E: ?Sized> {
  ids: StreamIds,
  want: Want<'s, M::Selector>,
  marker: PhantomData<fn(&E) -> M>,
}
/// Makes a selected stream tag.
#[doc(hidden)]
pub fn selected_stream<M: Wire<Brina>, E: ?Sized>(
  ids: StreamIds,
  want: Want<'_, M::Selector>,
) -> SelectedStream<'_, M, E> {
  SelectedStream {
    ids,
    want,
    marker: PhantomData,
  }
}
impl<W: Writer, M: Wire<Brina>, E: PartialEncode<Brina, M> + ?Sized, V: EachRef<E>> Tag<W, V>
  for SelectedStream<'_, M, E>
{
  fn write(&self, writer: &mut W, value: &V) -> Result<(), EncodeError> {
    writer.selected_list::<M, E, V>(&self.ids, value, self.want)
  }
}
/// A streamed map and its selected value child.
#[doc(hidden)]
pub struct SelectedMapStream<'s, KM, VM: Wire<Brina>, K, V> {
  ids: StreamIds,
  want: Want<'s, VM::Selector>,
  marker: PhantomData<fn(&K, &V) -> KM>,
}
/// Makes a selected streamed map tag.
#[doc(hidden)]
pub fn selected_map_stream<KM: KeyMarker, VM: Wire<Brina>, K, V>(
  ids: StreamIds,
  want: Want<'_, VM::Selector>,
) -> SelectedMapStream<'_, KM, VM, K, V> {
  SelectedMapStream {
    ids,
    want,
    marker: PhantomData,
  }
}
impl<
  W: Writer,
  KM: Wire<Brina> + KeyMarker,
  VM: Wire<Brina>,
  K: Source<Brina, KM>,
  V: PartialEncode<Brina, VM>,
  C: EachEntry<K, V>,
> Tag<W, C> for SelectedMapStream<'_, KM, VM, K, V>
{
  fn write(&self, writer: &mut W, value: &C) -> Result<(), EncodeError> {
    writer.selected_map::<KM, VM, K, V, C>(&self.ids, value, self.want)
  }
}
/// A selected three-state singular field tag.
#[doc(hidden)]
pub struct SelectedPresenceField<'s, M: Wire<Brina>> {
  head: Head,
  null: Head,
  want: Want<'s, M::Selector>,
  marker: PhantomData<fn() -> M>,
}
/// Makes a selected three-state singular field tag.
#[doc(hidden)]
pub fn selected_presence_field<M: Wire<Brina>>(
  head: Head,
  null: Head,
  want: Want<'_, M::Selector>,
) -> SelectedPresenceField<'_, M> {
  SelectedPresenceField {
    head,
    null,
    want,
    marker: PhantomData,
  }
}
impl<W: Writer, M: Wire<Brina>, V: PartialEncode<Brina, M>> Tag<W, Presence<V>>
  for SelectedPresenceField<'_, M>
{
  fn write(&self, writer: &mut W, value: &Presence<V>) -> Result<(), EncodeError> {
    writer.selected_presence_field::<M, V>(&self.head, &self.null, value.as_ref(), self.want)
  }
}
/// A selected three-state streamed list tag.
#[doc(hidden)]
pub struct SelectedPresenceStream<'s, M: Wire<Brina>, E: ?Sized> {
  ids: StreamIds,
  null: Head,
  want: Want<'s, M::Selector>,
  marker: PhantomData<fn(&E) -> M>,
}
/// Makes a selected three-state streamed list tag.
#[doc(hidden)]
pub fn selected_presence_stream<M: Wire<Brina>, E: ?Sized>(
  ids: StreamIds,
  null: Head,
  want: Want<'_, M::Selector>,
) -> SelectedPresenceStream<'_, M, E> {
  SelectedPresenceStream {
    ids,
    null,
    want,
    marker: PhantomData,
  }
}
impl<W: Writer, M: Wire<Brina>, E: PartialEncode<Brina, M> + ?Sized, V: EachRef<E>>
  Tag<W, Presence<V>> for SelectedPresenceStream<'_, M, E>
{
  fn write(&self, writer: &mut W, value: &Presence<V>) -> Result<(), EncodeError> {
    writer.selected_presence_list::<M, E, V>(&self.ids, &self.null, value.as_ref(), self.want)
  }
}
/// A selected three-state streamed map tag.
#[doc(hidden)]
pub struct SelectedPresenceMapStream<'s, KM, VM: Wire<Brina>, K, V> {
  ids: StreamIds,
  null: Head,
  want: Want<'s, VM::Selector>,
  marker: PhantomData<fn(&K, &V) -> KM>,
}
/// Makes a selected three-state streamed map tag.
#[doc(hidden)]
pub fn selected_presence_map_stream<KM: KeyMarker, VM: Wire<Brina>, K, V>(
  ids: StreamIds,
  null: Head,
  want: Want<'_, VM::Selector>,
) -> SelectedPresenceMapStream<'_, KM, VM, K, V> {
  SelectedPresenceMapStream {
    ids,
    null,
    want,
    marker: PhantomData,
  }
}
impl<
  W: Writer,
  KM: Wire<Brina> + KeyMarker,
  VM: Wire<Brina>,
  K: Source<Brina, KM>,
  V: PartialEncode<Brina, VM>,
  C: EachEntry<K, V>,
> Tag<W, Presence<C>> for SelectedPresenceMapStream<'_, KM, VM, K, V>
{
  fn write(&self, writer: &mut W, value: &Presence<C>) -> Result<(), EncodeError> {
    writer.selected_presence_map::<KM, VM, K, V, C>(
      &self.ids,
      &self.null,
      value.as_ref(),
      self.want,
    )
  }
}
/// Writes a completed group in its original order.
#[doc(hidden)]
pub trait Writes<W: Writer> {
  /// Writes each ready value.
  fn write(self: Pin<&mut Self>, writer: &mut W) -> Result<(), EncodeError>;
}
impl<W: Writer> Writes<W> for Nil {
  fn write(self: Pin<&mut Self>, _: &mut W) -> Result<(), EncodeError> {
    Ok(())
  }
}
impl<W: Writer, P: Writes<W>, F, V, T: Tag<W, V>> Writes<W> for More<P, F, V, T> {
  fn write(self: Pin<&mut Self>, writer: &mut W) -> Result<(), EncodeError> {
    let this = self.project();
    this.rest.write(writer)?;
    if !*this.enabled {
      return Ok(());
    }
    let value = this.value.take().ok_or(EncodeError::SizeMismatch)?;
    this.tag.write(writer, &value)
  }
}
pin_project_lite::pin_project! {
  /// A named future which waits for a group and then writes it in order.
  #[doc(hidden)]
  #[must_use = "a join polls nothing and writes nothing unless it is awaited"]
  pub struct Join<W, P, E> {
    end: Option<W>,
    #[pin] pending: Option<P>,
    write: fn(&mut W, Pin<&mut P>) -> Result<(), EncodeError>,
    error: PhantomData<fn() -> E>,
  }
}
/// Makes a future for a pending group.
#[doc(hidden)]
pub fn join<W, P, E>(
  end: W,
  pending: P,
  write: fn(&mut W, Pin<&mut P>) -> Result<(), EncodeError>,
) -> Join<W, P, E> {
  Join {
    end: Some(end),
    pending: Some(pending),
    write,
    error: PhantomData,
  }
}
impl<W, P: Runs<E>, E: From<EncodeError>> Future for Join<W, P, E> {
  type Output = Result<W, E>;
  fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
    let mut this = self.project();
    let status = match this.pending.as_mut().as_pin_mut() {
      Some(pending) => pending.run(cx),
      None => panic!("a completed join was polled again"),
    };
    match status {
      Poll::Pending => Poll::Pending,
      Poll::Ready(Err(error)) => {
        this.pending.set(None);
        drop(this.end.take());
        Poll::Ready(Err(error))
      }
      Poll::Ready(Ok(())) => {
        let mut end = this.end.take().expect("a live join has an encoder");
        let pending = this
          .pending
          .as_mut()
          .as_pin_mut()
          .expect("a live join has its group");
        let written = (this.write)(&mut end, pending);
        this.pending.set(None);
        match written {
          Ok(()) => Poll::Ready(Ok(end)),
          Err(error) => {
            drop(end);
            Poll::Ready(Err(E::from(error)))
          }
        }
      }
    }
  }
}

/// A field whose selector can be removed after a condition denies it.
#[doc(hidden)]
pub trait RetainField<S> {
  /// Removes the field without widening the rest of the selection.
  fn remove(&self, selector: &mut S);
}

/// Applies the results of a completed group of conditions.
#[doc(hidden)]
pub trait Retains<S> {
  /// Removes the fields whose enabled conditions returned false.
  fn retain(self: Pin<&mut Self>, selector: &mut S);
}
impl<S> Retains<S> for Nil {
  fn retain(self: Pin<&mut Self>, _: &mut S) {}
}
impl<S, P: Retains<S>, F, T: RetainField<S>> Retains<S> for More<P, F, bool, T> {
  fn retain(self: Pin<&mut Self>, selector: &mut S) {
    let this = self.project();
    this.rest.retain(selector);
    if *this.enabled
      && !this
        .value
        .take()
        .expect("a completed condition has a result")
    {
      this.tag.remove(selector);
    }
  }
}
pin_project_lite::pin_project! {
  /// A named future which runs conditions and narrows the original selection.
  #[doc(hidden)]
  #[must_use = "a retain join polls nothing and narrows nothing unless it is awaited"]
  pub struct RetainJoin<S, P, E> {
    selector: Option<S>,
    #[pin] pending: Option<P>,
    error: PhantomData<fn() -> E>,
  }
}
/// Makes a future for a pending group of conditions.
#[doc(hidden)]
pub fn retain_join<S, P, E>(selector: S, pending: P) -> RetainJoin<S, P, E> {
  RetainJoin {
    selector: Some(selector),
    pending: Some(pending),
    error: PhantomData,
  }
}
impl<S, P: Runs<E> + Retains<S>, E> Future for RetainJoin<S, P, E> {
  type Output = Result<S, E>;
  fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
    let mut this = self.project();
    let status = match this.pending.as_mut().as_pin_mut() {
      Some(pending) => pending.run(cx),
      None => panic!("a completed join was polled again"),
    };
    match status {
      Poll::Pending => Poll::Pending,
      Poll::Ready(Err(error)) => {
        this.pending.set(None);
        drop(this.selector.take());
        Poll::Ready(Err(error))
      }
      Poll::Ready(Ok(())) => {
        let mut selector = this.selector.take().expect("a live join has a selector");
        this
          .pending
          .as_mut()
          .as_pin_mut()
          .expect("a live join has its group")
          .retain(&mut selector);
        this.pending.set(None);
        Poll::Ready(Ok(selector))
      }
    }
  }
}
