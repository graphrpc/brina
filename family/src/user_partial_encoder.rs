//! A selected field-by-field writer for `User`.
use super::{ADMIN, ID, NAME, NICK, User, UserSelector};
use brina_proto::{
  alloc::Allocator,
  brina::{
    Brina, Context, SingleOf,
    fetch::{self, Join, More, Nil, Runs, SelectedField, Writes},
    field_encoder::{FieldWriter, LengthMemory, Place, Space, Unnamed},
  },
  codec::PartialEncode,
  error::EncodeError,
  selector::Want,
};
use core::future::Future;
use packvec::Utf8Bytes;

type NickMarker = SingleOf<Option<Utf8Bytes>>;
type PendingSelected<'s, P, F, V, M> = More<P, F, V, SelectedField<'s, M>>;

/// Writes any subset of `User` through a borrowed selection.
///
/// An unselected value is dropped without inspecting it; an unselected future is dropped without
/// a poll. Selected futures run together at `join`, and their values are written in registration
/// order. Immediate fields write when called. Dropping the writer loses the unfinished message;
/// a lent buffer returns to its original length and fixed memory can be reused with unspecified
/// contents. An owned buffer goes with its encoder, after an error too: lend the one that you want
/// to keep. A buffer grows as each field needs it, so give it the room that you expect. Operations
/// are synchronous and cannot be interrupted in the middle of a record.
#[must_use]
pub struct PartialUserEncoder<
  's,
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
  selector: &'s UserSelector,
  pending: P,
}
impl User {
  /// Opens a place for selected fields, using the default length-cache allocator.
  pub fn partial_encoder<'s, 'c, P: Place>(
    place: P,
    selector: &'s UserSelector,
    context: &'c Context,
  ) -> PartialUserEncoder<'s, 'c, P::Space> {
    PartialUserEncoder {
      writer: FieldWriter::new(place, context, Unnamed),
      selector,
      pending: Nil,
    }
  }
  /// Opens a place for selected fields, using the caller's length-cache allocator.
  pub fn partial_encoder_in<'s, 'c, P: Place, A: Allocator>(
    place: P,
    selector: &'s UserSelector,
    context: &'c Context,
    alloc: &'c A,
  ) -> PartialUserEncoder<'s, 'c, P::Space, &'c A> {
    PartialUserEncoder {
      writer: FieldWriter::new(place, context, alloc),
      selector,
      pending: Nil,
    }
  }
}
macro_rules! field {
  ([$($parameter:ident),*]; $encode:ident, $fetch:ident, $want:ident, $marker:ty, $head:ident;
   [$($before:tt),*] => [$($after:tt),*]) => {
    impl<'s, 'c, S: Space, L: LengthMemory, P, $(const $parameter: bool),*> PartialUserEncoder<'s, 'c, S, L, $($before),*, P> {
      #[doc = "Writes this field when selected."]
      pub fn $encode<V: PartialEncode<Brina, $marker>>(mut self, value: V) -> Result<PartialUserEncoder<'s, 'c, S, L, $($after),*, P>, EncodeError> {
        self.writer.selected_field::<$marker, _>(&$head, &value, self.selector.$want())?;
        Ok(PartialUserEncoder { writer: self.writer, selector: self.selector, pending: self.pending })
      }
      #[doc = "Queues this field when selected, otherwise dropping the future without a poll."]
      pub fn $fetch<V: PartialEncode<Brina, $marker>, E, F: Future<Output = Result<V, E>>>(self, future: F) -> PartialUserEncoder<'s, 'c, S, L, $($after),*, More<P, F, V, SelectedField<'s, $marker>>> {
        let want = self.selector.$want();
        let enabled = !matches!(want, Want::None);
        PartialUserEncoder { writer: self.writer, selector: self.selector, pending: fetch::more_if(self.pending, future, fetch::selected_field($head, want), enabled) }
      }
    }
  };
}
field!([N, K, D]; encode_id, fetch_id, want_id, SingleOf<u32>, ID; [false, N, K, D] => [true, N, K, D]);
field!([I, K, D]; encode_name, fetch_name, want_name, SingleOf<Utf8Bytes>, NAME; [I, false, K, D] => [I, true, K, D]);
field!([I, N, K]; encode_admin, fetch_admin, want_admin, SingleOf<bool>, ADMIN; [I, N, K, false] => [I, N, K, true]);

impl<'s, 'c, S: Space, L: LengthMemory, P, const I: bool, const N: bool, const D: bool>
  PartialUserEncoder<'s, 'c, S, L, I, N, false, D, P>
{
  /// Writes a selected nickname, or no record for `None`.
  pub fn encode_nick<V: PartialEncode<Brina, SingleOf<Utf8Bytes>>>(
    mut self,
    value: Option<V>,
  ) -> Result<PartialUserEncoder<'s, 'c, S, L, I, N, true, D, P>, EncodeError> {
    self
      .writer
      .selected_field::<SingleOf<Option<Utf8Bytes>>, _>(&NICK, &value, self.selector.want_nick())?;
    Ok(PartialUserEncoder {
      writer: self.writer,
      selector: self.selector,
      pending: self.pending,
    })
  }
  /// Queues a selected nickname, dropping an unselected future without a poll.
  pub fn fetch_nick<
    V: PartialEncode<Brina, SingleOf<Utf8Bytes>>,
    E,
    F: Future<Output = Result<Option<V>, E>>,
  >(
    self,
    future: F,
  ) -> PartialUserEncoder<
    's,
    'c,
    S,
    L,
    I,
    N,
    true,
    D,
    PendingSelected<'s, P, F, Option<V>, NickMarker>,
  > {
    let want = self.selector.want_nick();
    let enabled = !matches!(want, Want::None);
    PartialUserEncoder {
      writer: self.writer,
      selector: self.selector,
      pending: fetch::more_if(
        self.pending,
        future,
        fetch::selected_field(NICK, want),
        enabled,
      ),
    }
  }
}
impl<
  's,
  'c,
  S: Space,
  L: LengthMemory,
  P,
  const I: bool,
  const N: bool,
  const K: bool,
  const D: bool,
> PartialUserEncoder<'s, 'c, S, L, I, N, K, D, P>
{
  /// Waits for the selected queued fields together, then writes them in order.
  pub fn join<E>(self) -> Join<PartialUserEncoder<'s, 'c, S, L, I, N, K, D>, P, E>
  where
    E: From<EncodeError>,
    P: Runs<E> + Writes<FieldWriter<'c, S, L>>,
  {
    let Self {
      writer,
      selector,
      pending,
    } = self;
    let end = PartialUserEncoder {
      writer,
      selector,
      pending: Nil,
    };
    fetch::join(end, pending, |end, pending| {
      Writes::write(pending, &mut end.writer)
    })
  }
}
impl<S: Space, L: LengthMemory, const I: bool, const N: bool, const K: bool, const D: bool>
  PartialUserEncoder<'_, '_, S, L, I, N, K, D>
{
  /// Finishes the selected body, even when no fields were supplied.
  pub fn finish(self) -> Result<S::Output, EncodeError> {
    self.writer.finish()
  }
}
