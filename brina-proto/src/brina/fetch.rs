//! Named, runtime-independent futures for groups of fields.
use crate::{
  brina::{Brina, field::Head, stream::StreamIds},
  codec::EachRef,
  error::EncodeError,
  marker::Wire,
  source::Source,
};
use core::{
  future::Future,
  marker::PhantomData,
  pin::Pin,
  task::{Context, Poll},
};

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
  }
}
/// Appends a future to a pending group.
#[doc(hidden)]
pub fn more<P, F, V, T>(rest: P, future: F, tag: T) -> More<P, F, V, T> {
  More {
    rest,
    future: Some(future),
    value: None,
    tag,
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
