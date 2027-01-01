//! A field-by-field writer for `Trade`.

use super::{FILLS, ID, MARKS, NEXT, RAW, TAGS, Trade};
use crate::fill::Fill;
use brina_proto::{
  alloc::{Allocator, Global},
  error::EncodeError,
  marker::{ListMarker, ObjectMarker},
  shape::Never,
  sheer::{
    Context, Sheer, SingleOf, ValueOf,
    fetch::{self, Field, Join, More, Nil, Runs, Writes},
    field_encoder::{FieldWriter, LengthMemory, Place, Space, Unnamed},
  },
  source::Source,
};
use core::future::Future;
use packvec::{Bytes, Utf8Bytes};

type PendingField<P, Fut, V, M> = More<P, Fut, V, Field<M>>;
type FillsMarker<B> = ListMarker<ObjectMarker<Fill<B>>>;
type NextMarker = SingleOf<Option<Box<Trade>>>;

/// Writes each `Trade` field at most once. Synchronous fields appear at their call and fetched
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
/// Use a bounded caller-owned stream for many loads inside one field. Dropping a join drops its
/// loads and encoder; an error drops the other loads before it is returned. Values fetched by a
/// group are written only when the whole group is ready.
#[must_use]
pub struct TradeEncoder<
  'c,
  S: Space,
  L: LengthMemory = Unnamed,
  const I: bool = false,
  const F: bool = false,
  const M: bool = false,
  const T: bool = false,
  const R: bool = false,
  const N: bool = false,
  P = Nil,
> {
  writer: FieldWriter<'c, S, L>,
  pending: P,
}

impl Trade<Global> {
  /// Opens a place with the default length-cache allocator. Finishing returns the written slice,
  /// owned buffer, or appended suffix of a lent buffer.
  pub fn encoder<'c, P: Place>(place: P, context: &'c Context) -> TradeEncoder<'c, P::Space> {
    TradeEncoder {
      writer: FieldWriter::new(place, context, Unnamed),
      pending: Nil,
    }
  }
  /// Opens a place with the caller's length-cache allocator.
  pub fn encoder_in<'c, P: Place, A: Allocator>(
    place: P,
    context: &'c Context,
    alloc: &'c A,
  ) -> TradeEncoder<'c, P::Space, &'c A> {
    TradeEncoder {
      writer: FieldWriter::new(place, context, alloc),
      pending: Nil,
    }
  }
}

macro_rules! field {
  ([$($parameter:ident),*]; $encode:ident, $fetch:ident, $marker:ty, $head:expr;
   [$($before:tt),*] => [$($after:tt),*]) => {
    impl<'c, S: Space, L: LengthMemory, P, $(const $parameter: bool),*> TradeEncoder<'c, S, L, $($before),*, P> {
      #[doc = "Writes this field now."]
      pub fn $encode<V: Source<Sheer, $marker>>(mut self, value: V) -> Result<TradeEncoder<'c, S, L, $($after),*, P>, EncodeError> {
        self.writer.field::<$marker, _>($head, &value)?;
        Ok(TradeEncoder { writer: self.writer, pending: self.pending })
      }
      #[doc = "Queues a future for this field; it is polled by `join`."]
      pub fn $fetch<V: Source<Sheer, $marker>, E, Fut: Future<Output = Result<V, E>>>(self, future: Fut) -> TradeEncoder<'c, S, L, $($after),*, More<P, Fut, V, Field<$marker>>> {
        TradeEncoder { writer: self.writer, pending: fetch::more(self.pending, future, fetch::field(*($head))) }
      }
    }
  };
}
field!([F, M, T, R, N]; encode_id, fetch_id, SingleOf<u32>, &ID; [false, F, M, T, R, N] => [true, F, M, T, R, N]);
field!([I, F, T, R, N]; encode_marks, fetch_marks, SingleOf<Vec<u32>>, MARKS.packed(); [I, F, false, T, R, N] => [I, F, true, T, R, N]);
field!([I, F, M, R, N]; encode_tags, fetch_tags, SingleOf<Vec<Option<Utf8Bytes>>>, TAGS.packed(); [I, F, M, false, R, N] => [I, F, M, true, R, N]);
field!([I, F, M, T, N]; encode_raw, fetch_raw, SingleOf<Bytes>, &RAW; [I, F, M, T, false, N] => [I, F, M, T, true, N]);

impl<
  'c,
  S: Space,
  L: LengthMemory,
  P,
  const I: bool,
  const M: bool,
  const T: bool,
  const R: bool,
  const N: bool,
> TradeEncoder<'c, S, L, I, false, M, T, R, N, P>
{
  /// Writes fills from any source with its selected member marker.
  pub fn encode_fills<B: Allocator, V: Source<Sheer, ListMarker<ObjectMarker<Fill<B>>>>>(
    mut self,
    value: V,
  ) -> Result<TradeEncoder<'c, S, L, I, true, M, T, R, N, P>, EncodeError> {
    self
      .writer
      .field::<ListMarker<ObjectMarker<Fill<B>>>, _>(FILLS.packed(), &value)?;
    Ok(TradeEncoder {
      writer: self.writer,
      pending: self.pending,
    })
  }
  /// Queues a future for fills from any source with its selected member marker.
  pub fn fetch_fills<
    B: Allocator,
    V: Source<Sheer, ListMarker<ObjectMarker<Fill<B>>>>,
    E,
    Fut: Future<Output = Result<V, E>>,
  >(
    self,
    future: Fut,
  ) -> TradeEncoder<'c, S, L, I, true, M, T, R, N, PendingField<P, Fut, V, FillsMarker<B>>> {
    TradeEncoder {
      writer: self.writer,
      pending: fetch::more(self.pending, future, fetch::field(*FILLS.packed())),
    }
  }
}
impl<
  'c,
  S: Space,
  L: LengthMemory,
  P,
  const I: bool,
  const F: bool,
  const M: bool,
  const T: bool,
  const R: bool,
> TradeEncoder<'c, S, L, I, F, M, T, R, false, P>
{
  /// Writes the next trade, or omits it when `value` is `None`.
  pub fn encode_next<V: Source<Sheer, ValueOf<Option<Box<Trade>>>, Null = Never>>(
    mut self,
    value: Option<V>,
  ) -> Result<TradeEncoder<'c, S, L, I, F, M, T, R, true, P>, EncodeError> {
    self
      .writer
      .field::<SingleOf<Option<Box<Trade>>>, _>(&NEXT, &value)?;
    Ok(TradeEncoder {
      writer: self.writer,
      pending: self.pending,
    })
  }
  /// Queues a future for the next trade, including an optional absence.
  pub fn fetch_next<
    V: Source<Sheer, ValueOf<Option<Box<Trade>>>, Null = Never>,
    E,
    Fut: Future<Output = Result<Option<V>, E>>,
  >(
    self,
    future: Fut,
  ) -> TradeEncoder<'c, S, L, I, F, M, T, R, true, PendingField<P, Fut, Option<V>, NextMarker>> {
    TradeEncoder {
      writer: self.writer,
      pending: fetch::more(self.pending, future, fetch::field(NEXT)),
    }
  }
}
impl<
  'c,
  S: Space,
  L: LengthMemory,
  P,
  const I: bool,
  const F: bool,
  const M: bool,
  const T: bool,
  const R: bool,
  const N: bool,
> TradeEncoder<'c, S, L, I, F, M, T, R, N, P>
{
  /// Waits for the queued fields together, then writes them in queue order.
  pub fn join<E>(self) -> Join<TradeEncoder<'c, S, L, I, F, M, T, R, N>, P, E>
  where
    E: From<EncodeError>,
    P: Runs<E> + Writes<FieldWriter<'c, S, L>>,
  {
    let Self { writer, pending } = self;
    let end = TradeEncoder {
      writer,
      pending: Nil,
    };
    fetch::join(end, pending, |end, pending| {
      Writes::write(pending, &mut end.writer)
    })
  }
}
impl<S: Space, L: LengthMemory, const N: bool>
  TradeEncoder<'_, S, L, true, true, true, true, true, N>
{
  /// Finishes the message. The next trade may be omitted.
  pub fn finish(self) -> Result<S::Output, EncodeError> {
    self.writer.finish()
  }
}
