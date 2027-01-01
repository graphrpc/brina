//! A field-by-field writer for `User`.

use super::{ADMIN, ID, NAME, NICK, User};
use brina_proto::{
  alloc::Allocator,
  error::EncodeError,
  shape::Never,
  sheer::{
    Context, Sheer, SingleOf,
    fetch::{self, Field, Join, More, Nil, Runs, Writes},
    field_encoder::{FieldWriter, LengthMemory, Place, Space, Unnamed},
  },
  source::Source,
};
use core::future::Future;
use packvec::Utf8Bytes;

type PendingField<P, Fut, V, M> = More<P, Fut, V, Field<M>>;
type NickMarker = SingleOf<Option<Utf8Bytes>>;

/// Writes each `User` field at most once. Synchronous fields appear at their call and fetched
/// fields appear, in their chain order, when their group is joined.
///
/// Each encode operation is synchronous, so cancellation cannot interrupt a record. Dropping an
/// encoder between fields discards the unfinished message; it cannot be resumed. Fixed memory can
/// be reused with unspecified contents, and a lent buffer is restored to its original length.
/// An owned buffer goes with its encoder, after an error too: lend the one that you want to keep. A
/// buffer grows as each field needs it, so give it the room that you expect.
/// Keep fetched values separately to restart after cancellation.
///
/// A join polls all unfinished loads at each wake-up and keeps their values until all are ready.
/// Use a bounded caller-owned stream for many loads inside one field, rather than one field per
/// element. Dropping a join drops its loads and encoder; an error drops the other loads before it is
/// returned. Values fetched by a group are written only when the whole group is ready.
#[must_use]
pub struct UserEncoder<
  'c,
  S: Space,
  L: LengthMemory = Unnamed,
  const I: bool = false,
  const N: bool = false,
  const K: bool = false,
  const D: bool = false,
  P = Nil,
> {
  writer: FieldWriter<'c, S, L>,
  pending: P,
}

impl User {
  /// Opens a place with the default length-cache allocator. Finishing returns the written slice,
  /// owned buffer, or appended suffix of a lent buffer.
  pub fn encoder<'c, P: Place>(place: P, context: &'c Context) -> UserEncoder<'c, P::Space> {
    UserEncoder {
      writer: FieldWriter::new(place, context, Unnamed),
      pending: Nil,
    }
  }
  /// Opens a place with the caller's length-cache allocator.
  pub fn encoder_in<'c, P: Place, A: Allocator>(
    place: P,
    context: &'c Context,
    alloc: &'c A,
  ) -> UserEncoder<'c, P::Space, &'c A> {
    UserEncoder {
      writer: FieldWriter::new(place, context, alloc),
      pending: Nil,
    }
  }
}

macro_rules! field {
  ([$($parameter:ident),*]; $encode:ident, $fetch:ident, $marker:ty, $head:ident;
   [$($before:tt),*] => [$($after:tt),*]) => {
    impl<'c, S: Space, L: LengthMemory, P, $(const $parameter: bool),*> UserEncoder<'c, S, L, $($before),*, P> {
      #[doc = "Writes this field now."]
      pub fn $encode<V: Source<Sheer, $marker>>(mut self, value: V) -> Result<UserEncoder<'c, S, L, $($after),*, P>, EncodeError> {
        self.writer.field::<$marker, _>(&$head, &value)?;
        Ok(UserEncoder { writer: self.writer, pending: self.pending })
      }
      #[doc = "Queues a future for this field; it is polled by `join`."]
      pub fn $fetch<V: Source<Sheer, $marker>, E, F: Future<Output = Result<V, E>>>(self, future: F) -> UserEncoder<'c, S, L, $($after),*, More<P, F, V, Field<$marker>>> {
        UserEncoder { writer: self.writer, pending: fetch::more(self.pending, future, fetch::field($head)) }
      }
    }
  };
}
field!([N, K, D]; encode_id, fetch_id, SingleOf<u32>, ID; [false, N, K, D] => [true, N, K, D]);
field!([I, K, D]; encode_name, fetch_name, SingleOf<Utf8Bytes>, NAME; [I, false, K, D] => [I, true, K, D]);
field!([I, N, K]; encode_admin, fetch_admin, SingleOf<bool>, ADMIN; [I, N, K, false] => [I, N, K, true]);

impl<'c, S: Space, L: LengthMemory, P, const I: bool, const N: bool, const D: bool>
  UserEncoder<'c, S, L, I, N, false, D, P>
{
  /// Writes a nickname, or omits it when `value` is `None`.
  pub fn encode_nick<V: Source<Sheer, SingleOf<Utf8Bytes>, Null = Never>>(
    mut self,
    value: Option<V>,
  ) -> Result<UserEncoder<'c, S, L, I, N, true, D, P>, EncodeError> {
    self
      .writer
      .field::<SingleOf<Option<Utf8Bytes>>, _>(&NICK, &value)?;
    Ok(UserEncoder {
      writer: self.writer,
      pending: self.pending,
    })
  }
  /// Queues a future for the nickname, including an optional absence.
  pub fn fetch_nick<
    V: Source<Sheer, SingleOf<Utf8Bytes>, Null = Never>,
    E,
    F: Future<Output = Result<Option<V>, E>>,
  >(
    self,
    future: F,
  ) -> UserEncoder<'c, S, L, I, N, true, D, PendingField<P, F, Option<V>, NickMarker>> {
    UserEncoder {
      writer: self.writer,
      pending: fetch::more(self.pending, future, fetch::field(NICK)),
    }
  }
}

impl<'c, S: Space, L: LengthMemory, P, const I: bool, const N: bool, const K: bool, const D: bool>
  UserEncoder<'c, S, L, I, N, K, D, P>
{
  /// Waits for the queued fields together, then writes them in queue order.
  pub fn join<E>(self) -> Join<UserEncoder<'c, S, L, I, N, K, D>, P, E>
  where
    E: From<EncodeError>,
    P: Runs<E> + Writes<FieldWriter<'c, S, L>>,
  {
    let Self { writer, pending } = self;
    let end = UserEncoder {
      writer,
      pending: Nil,
    };
    fetch::join(end, pending, |end, pending| {
      Writes::write(pending, &mut end.writer)
    })
  }
}

impl<S: Space, L: LengthMemory, const K: bool> UserEncoder<'_, S, L, true, true, K, true> {
  /// Finishes the message. The nickname may be omitted.
  pub fn finish(self) -> Result<S::Output, EncodeError> {
    self.writer.finish()
  }
}
