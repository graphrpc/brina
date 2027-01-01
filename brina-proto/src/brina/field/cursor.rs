//! A pending classified field and the history of accepted records.
//!
//! This is the runtime half of a generated field decoder. A generated enum
//! chooses each handle's marker; a handle does not accept one from its caller.
//! No handle reads a three-state `Presence` field: `Value` refuses a null
//! record with `UnexpectedNull`, so a generator must not emit a field decoder
//! for a message with a `Presence` field until a handle supports it.

use core::marker::PhantomData;

use super::super::{Brina, Context, Key, Reader, stream::StreamIds};
use super::{Form, Incoming, Taken, one_value, policy};
use crate::{
  alloc::Global,
  context::{DecodeCx, DuplicateFieldPolicy},
  error::{DecodeError, DecodeErrorKind, Rejected},
  marker::{NullMarker, ObjectMarker, Wire},
  selector::{Place, Want},
  shape::Message,
};

pub use super::super::field_decoder::{List, Map, PartialList, PartialMap, PartialValue, Value};

/// A message that can open a field handle into a child field decoder.
///
/// Each message with generated field decoders implements this trait for both
/// whole [`Value`] and selected [`PartialValue`] handles. Callers invoke the
/// inherent `decoder()` method on those handles directly without importing
/// this trait.
#[doc(hidden)]
#[diagnostic::on_unimplemented(
  message = "`{Self}` does not expose a child field decoder",
  note = "derive it with `field_codecs`"
)]
pub trait Opens<H> {
  /// The whole or selected child field decoder.
  type Decoder;

  /// Opens `handle` as a child field decoder using its parent's context and budget.
  fn open(handle: H) -> Result<Self::Decoder, DecodeError>;
}

mod sealed {
  pub trait Sealed {}
}

/// Bridges a handle's marker to [`Opens`] so `Value::decoder` and
/// `PartialValue::decoder` require no caller imports and report the same
/// diagnostic on scalars and messages without `field_codecs`.
#[doc(hidden)]
#[diagnostic::on_unimplemented(
  message = "a field with marker `{Self}` cannot be opened as a child decoder",
  note = "derive it with `field_codecs`"
)]
pub trait OpenHandle<H>: sealed::Sealed {
  /// The child field decoder produced when opening `H`.
  type Decoder;

  /// Opens `handle` as a child field decoder.
  fn open(handle: H) -> Result<Self::Decoder, DecodeError>;
}

impl<T> sealed::Sealed for ObjectMarker<T> {}
impl<H, T: Opens<H>> OpenHandle<H> for ObjectMarker<T> {
  type Decoder = T::Decoder;

  #[inline]
  fn open(handle: H) -> Result<Self::Decoder, DecodeError> {
    T::open(handle)
  }
}

impl<T> sealed::Sealed for NullMarker<ObjectMarker<T>> {}
impl<'f, 'de, 'c, I: Place, const WORDS: usize, A, T>
  OpenHandle<Value<'f, 'de, 'c, I, WORDS, A, NullMarker<ObjectMarker<T>>>>
  for NullMarker<ObjectMarker<T>>
where
  T: Opens<Value<'f, 'de, 'c, I, WORDS, A, ObjectMarker<T>>>,
{
  type Decoder = T::Decoder;

  #[inline]
  fn open(
    handle: Value<'f, 'de, 'c, I, WORDS, A, NullMarker<ObjectMarker<T>>>,
  ) -> Result<Self::Decoder, DecodeError> {
    T::open(Value::new(handle.into_cursor()))
  }
}

pub(in crate::brina) struct Pending {
  key: Key,
  place: u32,
  form: Form,
}

#[derive(Clone, Copy)]
enum CursorState {
  Ok,
  // A caller's codec panicked mid-read and the panic was caught; the reader position is unknown.
  Poisoned,
  Failed(DecodeError),
}

const _: () =
  assert!(core::mem::size_of::<CursorState>() == core::mem::size_of::<Option<DecodeError>>());

struct Shared<'c, A> {
  cx: DecodeCx<'c, Brina, A>,
  failed: CursorState,
}

/// State shared by the handles of one generated decoder.
#[doc(hidden)]
pub struct Cursor<'de, 'c, I: Place, const WORDS: usize, A = Global> {
  level: Level<'de, I, WORDS>,
  shared: Shared<'c, A>,
}

struct Level<'de, I: Place, const WORDS: usize> {
  reader: Reader<'de>,
  start: Reader<'de>,
  // Where the pending record begins. It stays here, so that a handle copies no reader.
  before: Reader<'de>,
  pending: Option<Pending>,
  seen: [u64; WORDS],
  elements: [u64; WORDS],
  breaks: [u64; WORDS],
  // A forgotten child has no destructor. Restore only its depth when this level resumes;
  // the shared memory budget and first error retain everything the child observed.
  child_depth: Option<u32>,
  marker: PhantomData<fn() -> I>,
}

pub(in crate::brina) struct View<'f, 'de, 'c, I: Place, const WORDS: usize, A> {
  level: &'f mut Level<'de, I, WORDS>,
  shared: &'f mut Shared<'c, A>,
}

/// A nested message walk that shares the caller's context and first error.
#[doc(hidden)]
pub struct ChildCursor<'f, 'de, 'c, I: Place, const WORDS: usize, A = Global> {
  level: Level<'de, I, WORDS>,
  shared: &'f mut Shared<'c, A>,
}

/// A selected child cursor paired with its selection.
#[doc(hidden)]
pub type PartialChild<'f, 'de, 'c, 's, T, const CHILD_WORDS: usize, A> = (
  ChildCursor<'f, 'de, 'c, <T as Message>::Index, CHILD_WORDS, A>,
  Want<'s, <T as crate::shape::Selectable>::Selector>,
);

#[inline]
fn bits(place: u32) -> (usize, u64) {
  (place as usize / 64, 1_u64 << (place % 64))
}
#[inline]
fn is_element(form: Form) -> bool {
  matches!(form, Form::Element | Form::NullElement)
}

// A prefilled destination is not a record previously consumed by this cursor.
// Keep it intact until the first accepted record has been read successfully.
#[inline]
pub(in crate::brina) fn into_slot<T>(
  first: bool,
  slot: &mut Option<T>,
  read: impl FnOnce(&mut Option<T>) -> Result<Taken, DecodeError>,
) -> Result<Taken, DecodeError> {
  if !first {
    return read(slot);
  }
  let mut fresh = None;
  let taken = read(&mut fresh)?;
  *slot = fresh;
  Ok(taken)
}

impl<'de, I: Place, const WORDS: usize> Level<'de, I, WORDS> {
  fn new(reader: Reader<'de>) -> Self {
    const {
      assert!(
        I::PLACES.div_ceil(64) as usize <= WORDS,
        "a place has no bit in so many words"
      );
    }
    Self {
      start: reader.clone(),
      before: reader.clone(),
      reader,
      pending: None,
      seen: [0; WORDS],
      elements: [0; WORDS],
      breaks: [0; WORDS],
      child_depth: None,
      marker: PhantomData,
    }
  }
}

impl<'de, 'c, I: Place, const WORDS: usize, A> Cursor<'de, 'c, I, WORDS, A> {
  /// Begins one message. Its budget belongs to the complete walk.
  #[inline]
  pub fn new_in(input: &'de [u8], context: &'c Context, alloc: A) -> Self {
    Self {
      level: Level::new(Reader::new(input)),
      shared: Shared {
        cx: DecodeCx::new_in(context, alloc),
        failed: CursorState::Ok,
      },
    }
  }

  #[inline]
  fn view(&mut self) -> View<'_, 'de, 'c, I, WORDS, A> {
    View {
      level: &mut self.level,
      shared: &mut self.shared,
    }
  }
}

impl<'f, 'de, 'c, I: Place, const WORDS: usize, A> View<'f, 'de, 'c, I, WORDS, A> {
  #[cold]
  #[inline(never)]
  fn fail(&mut self, error: DecodeError) -> DecodeError {
    self.shared.failed = CursorState::Failed(error);
    error
  }

  #[cold]
  #[inline(never)]
  fn poisoned_error(&self) -> DecodeError {
    DecodeError::new(
      DecodeErrorKind::Rejected(Rejected::new("a previous field decode panicked")),
      self.level.before.offset(),
    )
  }

  #[inline]
  fn check_state(&self) -> Result<(), DecodeError> {
    match self.shared.failed {
      CursorState::Ok => Ok(()),
      CursorState::Failed(error) => Err(error),
      CursorState::Poisoned => Err(self.poisoned_error()),
    }
  }

  #[cold]
  #[inline(never)]
  fn skipped(&mut self, pending: Pending) -> Result<(), DecodeError> {
    let (word, bit) = bits(pending.place);
    if is_element(pending.form)
      && self.level.seen[word] & bit != 0
      && self.level.elements[word] & bit != 0
    {
      self.level.breaks[word] |= bit;
    }
    self.level.reader.skip(pending.key)
  }

  #[cold]
  #[inline(never)]
  fn unknown(&mut self, key: Key, deny_unknown: bool) -> Result<(), DecodeError> {
    if deny_unknown
      || self
        .shared
        .cx
        .context()
        .flags()
        .contains(super::super::Flags::ERR_ON_UNKNOWN)
    {
      return Err(DecodeError::new(
        DecodeErrorKind::UnknownField,
        self.level.before.offset(),
      ));
    }
    self.level.reader.skip(key)
  }

  #[inline]
  fn find(
    &mut self,
    field_of: impl Fn(Key) -> Option<(I, Form)>,
    selected: impl Fn(I) -> bool,
    deny_unknown: bool,
  ) -> Result<Option<I>, DecodeError> {
    if let Some(pending) = self.level.pending.take() {
      self.skipped(pending)?;
    }
    loop {
      self.level.before = self.level.reader.clone();
      let Some(key) = self.level.reader.key()? else {
        return Ok(None);
      };
      match field_of(key) {
        Some((field, form)) => {
          let pending = Pending {
            key,
            place: field.into(),
            form,
          };
          if selected(field) {
            self.level.pending = Some(pending);
            return Ok(Some(field));
          }
          self.skipped(pending)?;
        }
        None => {
          self.unknown(key, deny_unknown)?;
        }
      }
    }
  }

  /// Skips an unused handle, then classifies until a wanted field or the end.
  ///
  /// No required field is checked, and only `Ok(None)` says that the rest of the message was sound.
  #[inline]
  pub fn next_with_policy(
    &mut self,
    field_of: impl Fn(Key) -> Option<(I, Form)>,
    selected: impl Fn(I) -> bool,
    deny_unknown: bool,
  ) -> Result<Option<I>, DecodeError> {
    if let Some(depth) = self.level.child_depth.take() {
      self.shared.cx.budget().restore_depth(depth);
    }
    self.check_state()?;
    match self.find(field_of, selected, deny_unknown) {
      Ok(found) => Ok(found),
      Err(error) => Err(self.fail(error)),
    }
  }

  #[cold]
  #[inline(never)]
  fn repeat_one<M: Wire<Brina>>(
    &self,
    at: usize,
    has_slot: bool,
    single_body: bool,
  ) -> Result<(), DecodeError> {
    let refuse = match policy(&self.shared.cx) {
      DuplicateFieldPolicy::Refuse => true,
      DuplicateFieldPolicy::LastWins => false,
      DuplicateFieldPolicy::ProtobufMerge => M::MERGES && (!has_slot || single_body),
    };
    if refuse {
      return Err(DecodeError::new(DecodeErrorKind::DuplicateField, at));
    }
    Ok(())
  }

  #[inline]
  fn one_permitted<M: Wire<Brina>>(
    &self,
    pending: &Pending,
    has_slot: bool,
    single_body: bool,
  ) -> Result<(), DecodeError> {
    let at = self.level.before.offset();
    one_value(pending.form, at)?;
    let (word, bit) = bits(pending.place);
    if self.level.seen[word] & bit == 0 {
      return Ok(());
    }
    self.repeat_one::<M>(at, has_slot, single_body)
  }

  #[inline]
  pub(in crate::brina) fn list_permitted(
    &self,
    pending: &Pending,
    ids: &StreamIds,
    has_slot: bool,
  ) -> Result<(), DecodeError> {
    let at = self.level.before.offset();
    if pending.form == Form::Null {
      return Err(DecodeError::new(DecodeErrorKind::UnexpectedNull, at));
    }
    if pending.form == Form::NullElement && !ids.nullable() {
      return Err(DecodeError::new(DecodeErrorKind::UnexpectedNullElement, at));
    }
    let (word, bit) = bits(pending.place);
    if self.level.seen[word] & bit == 0 {
      return Ok(());
    }
    let element = is_element(pending.form);
    let previous_element = self.level.elements[word] & bit != 0;
    let same_stream = element && previous_element;
    let kind = if element == previous_element {
      DecodeErrorKind::DuplicateField
    } else {
      DecodeErrorKind::MixedDelivery
    };
    let refused = if same_stream {
      !has_slot
    } else {
      match policy(&self.shared.cx) {
        DuplicateFieldPolicy::Refuse => true,
        DuplicateFieldPolicy::LastWins => false,
        DuplicateFieldPolicy::ProtobufMerge => !has_slot,
      }
    };
    if refused {
      return Err(DecodeError::new(kind, at));
    }
    Ok(())
  }

  #[cold]
  #[inline(never)]
  fn consume_repeat_value<M: Wire<Brina>, T>(
    &mut self,
    pending: Pending,
    slot: &mut Option<T>,
    single_body: bool,
    decode: impl FnOnce(&mut Reader<'de>, &mut DecodeCx<'_, Brina, A>) -> Result<T, DecodeError>,
    merge: impl FnOnce(T, &mut Reader<'de>, &mut DecodeCx<'_, Brina, A>) -> Result<T, DecodeError>,
  ) -> Result<(), DecodeError> {
    let at = self.level.before.offset();
    let result = self
      .repeat_one::<M>(at, slot.is_some(), single_body)
      .and_then(|()| {
        self.shared.failed = CursorState::Poisoned;
        let old = match (slot.take(), policy(&self.shared.cx)) {
          (Some(_), DuplicateFieldPolicy::Refuse) => {
            return Err(DecodeError::new(DecodeErrorKind::DuplicateField, at));
          }
          (Some(old), DuplicateFieldPolicy::ProtobufMerge) if M::MERGES => Some(old),
          _ => None,
        };
        let value = match old {
          Some(old) => merge(old, &mut self.level.reader, &mut self.shared.cx)?,
          None => decode(&mut self.level.reader, &mut self.shared.cx)?,
        };
        *slot = Some(value);
        Ok(())
      });
    match result {
      Ok(()) => {
        let (word, bit) = bits(pending.place);
        self.level.seen[word] |= bit;
        self.level.breaks[word] &= !bit;
        self.shared.failed = CursorState::Ok;
        Ok(())
      }
      Err(error) => Err(self.fail(error)),
    }
  }

  #[inline(always)]
  pub(in crate::brina) fn consume_value<M: Wire<Brina>, T>(
    &mut self,
    slot: &mut Option<T>,
    single_body: bool,
    decode: impl FnOnce(&mut Reader<'de>, &mut DecodeCx<'_, Brina, A>) -> Result<T, DecodeError>,
    merge: impl FnOnce(T, &mut Reader<'de>, &mut DecodeCx<'_, Brina, A>) -> Result<T, DecodeError>,
  ) -> Result<(), DecodeError> {
    self.check_state()?;
    let pending = self
      .level
      .pending
      .take()
      .expect("a handle has one pending record");
    if let Err(error) = one_value(pending.form, self.level.before.offset()) {
      return Err(self.fail(error));
    }
    let (word, bit) = bits(pending.place);
    if self.level.seen[word] & bit != 0 {
      return self.consume_repeat_value::<M, T>(pending, slot, single_body, decode, merge);
    }
    self.shared.failed = CursorState::Poisoned;
    match decode(&mut self.level.reader, &mut self.shared.cx) {
      Ok(value) => {
        *slot = Some(value);
        self.level.seen[word] |= bit;
        self.level.breaks[word] &= !bit;
        self.shared.failed = CursorState::Ok;
        Ok(())
      }
      Err(error) => Err(self.fail(error)),
    }
  }

  #[inline]
  pub(in crate::brina) fn consume(
    &mut self,
    check: impl FnOnce(&Self, &Pending) -> Result<(), DecodeError>,
    read: impl FnOnce(Incoming<'_, 'de, 'c, A>, bool) -> Result<Taken, DecodeError>,
  ) -> Result<(), DecodeError> {
    self.check_state()?;
    let pending = self
      .level
      .pending
      .take()
      .expect("a handle has one pending record");
    let (word, bit) = bits(pending.place);
    let first = self.level.seen[word] & bit == 0;
    let result = check(self, &pending).and_then(|()| {
      // A broken stream cannot extend a previously retained span through the
      // skipped item. Other ranks retain the original message history.
      let start = if self.level.breaks[word] & bit != 0 {
        &self.level.before
      } else {
        &self.level.start
      };
      self.shared.failed = CursorState::Poisoned;
      let incoming = Incoming {
        key: pending.key,
        form: pending.form,
        place: pending.place,
        elements: &mut self.level.elements,
        start,
        before: &self.level.before,
        r: &mut self.level.reader,
        cx: &mut self.shared.cx,
      };
      read(incoming, first).map(|Taken(())| ())
    });
    match result {
      Ok(()) => {
        self.shared.failed = CursorState::Ok;
        self.level.seen[word] |= bit;
        self.level.breaks[word] &= !bit;
        Ok(())
      }
      Err(error) => Err(self.fail(error)),
    }
  }

  #[inline]
  pub(in crate::brina) fn open_child<CI: Place, const CHILD_WORDS: usize, D, M: Wire<Brina>>(
    mut self,
  ) -> Result<ChildCursor<'f, 'de, 'c, CI, CHILD_WORDS, A>, DecodeError> {
    self.check_state()?;
    let pending = self
      .level
      .pending
      .take()
      .expect("a handle has one pending record");
    let (word, bit) = bits(pending.place);
    let result = self
      .one_permitted::<M>(&pending, false, true)
      .and_then(|()| {
        let at = self.level.reader.offset();
        let inner = self.level.reader.delimited()?;
        let depth = self.shared.cx.budget().depth_snapshot();
        self.shared.cx.budget().enter::<D>(at)?;
        self.level.child_depth = Some(depth);
        Ok(inner)
      });
    let inner = match result {
      Ok(inner) => inner,
      Err(error) => {
        return Err(self.fail(error));
      }
    };
    self.level.seen[word] |= bit;
    self.level.breaks[word] &= !bit;
    Ok(ChildCursor {
      level: Level::new(inner),
      shared: self.shared,
    })
  }

  #[inline]
  fn value<M: Wire<Brina>>(self) -> Value<'f, 'de, 'c, I, WORDS, A, M> {
    Value::new(self)
  }

  #[inline]
  fn partial_value<'s, M: Wire<Brina>>(
    self,
    want: Want<'s, M::Selector>,
  ) -> PartialValue<'f, 'de, 'c, 's, I, WORDS, A, M> {
    PartialValue::new(self, want)
  }

  #[inline]
  fn list<MC: Wire<Brina>, M: Wire<Brina>>(
    self,
    ids: StreamIds,
  ) -> List<'f, 'de, 'c, I, WORDS, A, MC, M> {
    List::new(self, ids)
  }

  #[inline]
  fn partial_list<'s, MC: Wire<Brina, Selector = M::Selector>, M: Wire<Brina>>(
    self,
    ids: StreamIds,
    want: Want<'s, M::Selector>,
  ) -> PartialList<'f, 'de, 'c, 's, I, WORDS, A, MC, M> {
    PartialList::new(self, ids, want)
  }

  #[inline]
  fn map<MC: Wire<Brina>, KM: Wire<Brina>, VM: Wire<Brina>>(
    self,
    ids: StreamIds,
  ) -> Map<'f, 'de, 'c, I, WORDS, A, MC, KM, VM> {
    Map::new(self, ids)
  }

  #[inline]
  fn partial_map<'s, MC: Wire<Brina, Selector = VM::Selector>, KM: Wire<Brina>, VM: Wire<Brina>>(
    self,
    ids: StreamIds,
    want: Want<'s, VM::Selector>,
  ) -> PartialMap<'f, 'de, 'c, 's, I, WORDS, A, MC, KM, VM> {
    PartialMap::new(self, ids, want)
  }
}

impl<'de, 'c, I: Place, const WORDS: usize, A> Cursor<'de, 'c, I, WORDS, A> {
  /// Skips an unused handle, then classifies until a wanted field or the end.
  ///
  /// No required field is checked, and only `Ok(None)` says that the rest of the message was sound.
  #[inline]
  pub fn next(
    &mut self,
    field_of: impl Fn(Key) -> Option<(I, Form)>,
    selected: impl Fn(I) -> bool,
  ) -> Result<Option<I>, DecodeError> {
    self.view().next_with_policy(field_of, selected, false)
  }

  /// Advances with an optional message-local unknown-field policy.
  #[doc(hidden)]
  pub fn next_with_policy(
    &mut self,
    field_of: impl Fn(Key) -> Option<(I, Form)>,
    selected: impl Fn(I) -> bool,
    deny_unknown: bool,
  ) -> Result<Option<I>, DecodeError> {
    self
      .view()
      .next_with_policy(field_of, selected, deny_unknown)
  }

  /// Makes a whole-value handle for the classified field.
  #[inline]
  pub fn value<M: Wire<Brina>>(&mut self) -> Value<'_, 'de, 'c, I, WORDS, A, M> {
    self.view().value()
  }

  /// Makes a selected-value handle with the field's own selection.
  #[inline]
  pub fn partial_value<'s, M: Wire<Brina>>(
    &mut self,
    want: Want<'s, M::Selector>,
  ) -> PartialValue<'_, 'de, 'c, 's, I, WORDS, A, M> {
    self.view().partial_value(want)
  }

  /// Makes a handle for the packed or streamed representation of a list.
  #[inline]
  pub fn list<MC: Wire<Brina>, M: Wire<Brina>>(
    &mut self,
    ids: StreamIds,
  ) -> List<'_, 'de, 'c, I, WORDS, A, MC, M> {
    self.view().list(ids)
  }

  /// Makes a selected list handle with the element's own selection.
  #[inline]
  pub fn partial_list<'s, MC: Wire<Brina, Selector = M::Selector>, M: Wire<Brina>>(
    &mut self,
    ids: StreamIds,
    want: Want<'s, M::Selector>,
  ) -> PartialList<'_, 'de, 'c, 's, I, WORDS, A, MC, M> {
    self.view().partial_list(ids, want)
  }

  /// Makes a whole map handle for a classified map field.
  #[inline]
  pub fn map<MC: Wire<Brina>, KM: Wire<Brina>, VM: Wire<Brina>>(
    &mut self,
    ids: StreamIds,
  ) -> Map<'_, 'de, 'c, I, WORDS, A, MC, KM, VM> {
    self.view().map(ids)
  }

  /// Makes a selected map handle; keys remain whole.
  #[inline]
  pub fn partial_map<
    's,
    MC: Wire<Brina, Selector = VM::Selector>,
    KM: Wire<Brina>,
    VM: Wire<Brina>,
  >(
    &mut self,
    ids: StreamIds,
    want: Want<'s, VM::Selector>,
  ) -> PartialMap<'_, 'de, 'c, 's, I, WORDS, A, MC, KM, VM> {
    self.view().partial_map(ids, want)
  }
}

impl<'de, 'c, I: Place, const WORDS: usize, A> ChildCursor<'_, 'de, 'c, I, WORDS, A> {
  #[inline]
  fn view(&mut self) -> View<'_, 'de, 'c, I, WORDS, A> {
    View {
      level: &mut self.level,
      shared: &mut *self.shared,
    }
  }

  /// Returns the next selected field of this message.
  ///
  /// No required field is checked, and only `Ok(None)` says that the rest of the child body was
  /// sound. Leaving a child decoder early leaves its unread tail unchecked.
  #[inline]
  pub fn next(
    &mut self,
    field_of: impl Fn(Key) -> Option<(I, Form)>,
    selected: impl Fn(I) -> bool,
  ) -> Result<Option<I>, DecodeError> {
    self.view().next_with_policy(field_of, selected, false)
  }

  /// Returns the next selected field with an optional message-local unknown-field policy.
  #[doc(hidden)]
  #[inline]
  pub fn next_with_policy(
    &mut self,
    field_of: impl Fn(Key) -> Option<(I, Form)>,
    selected: impl Fn(I) -> bool,
    deny_unknown: bool,
  ) -> Result<Option<I>, DecodeError> {
    self
      .view()
      .next_with_policy(field_of, selected, deny_unknown)
  }

  /// Makes a whole-value handle for the classified field.
  #[inline]
  pub fn value<M: Wire<Brina>>(&mut self) -> Value<'_, 'de, 'c, I, WORDS, A, M> {
    self.view().value()
  }

  /// Makes a selected-value handle with the field's own selection.
  #[inline]
  pub fn partial_value<'s, M: Wire<Brina>>(
    &mut self,
    want: Want<'s, M::Selector>,
  ) -> PartialValue<'_, 'de, 'c, 's, I, WORDS, A, M> {
    self.view().partial_value(want)
  }

  /// Makes a handle for the packed or streamed representation of a list.
  #[inline]
  pub fn list<MC: Wire<Brina>, M: Wire<Brina>>(
    &mut self,
    ids: StreamIds,
  ) -> List<'_, 'de, 'c, I, WORDS, A, MC, M> {
    self.view().list(ids)
  }

  /// Makes a selected list handle with the element's own selection.
  #[inline]
  pub fn partial_list<'s, MC: Wire<Brina, Selector = M::Selector>, M: Wire<Brina>>(
    &mut self,
    ids: StreamIds,
    want: Want<'s, M::Selector>,
  ) -> PartialList<'_, 'de, 'c, 's, I, WORDS, A, MC, M> {
    self.view().partial_list(ids, want)
  }

  /// Makes a whole map handle for a classified map field.
  #[inline]
  pub fn map<MC: Wire<Brina>, KM: Wire<Brina>, VM: Wire<Brina>>(
    &mut self,
    ids: StreamIds,
  ) -> Map<'_, 'de, 'c, I, WORDS, A, MC, KM, VM> {
    self.view().map(ids)
  }

  /// Makes a selected map handle; keys remain whole.
  #[inline]
  pub fn partial_map<
    's,
    MC: Wire<Brina, Selector = VM::Selector>,
    KM: Wire<Brina>,
    VM: Wire<Brina>,
  >(
    &mut self,
    ids: StreamIds,
    want: Want<'s, VM::Selector>,
  ) -> PartialMap<'_, 'de, 'c, 's, I, WORDS, A, MC, KM, VM> {
    self.view().partial_map(ids, want)
  }
}

#[cfg(all(test, not(any(feature = "std", feature = "alloc"))))]
mod no_heap_tests {
  #[test]
  fn skipped_number_element_cannot_extend_the_old_span() {
    use crate::{
      alloc::global,
      brina::{
        Brina, Context, SingleOf,
        field::{At, list_form},
        stream::StreamIds,
      },
      error::{DecodeError, DecodeErrorKind},
      marker::ListMarker,
      numbers::Numbers,
      shape::Encodable,
    };
    type Packed = ListMarker<<u32 as Encodable<Brina>>::Element>;
    let bytes = [0x18, 1, 0x18, 2, 0x18, 3];
    let cx = Context::default();
    let classify = |key: crate::brina::Key| {
      if key.tag() == 3 {
        list_form::<SingleOf<u32>>(key).map(|form| (At::<0>, form))
      } else {
        None
      }
    };
    let mut cursor = super::Cursor::<At<0>, 1>::new_in(&bytes, &cx, global());
    let ids = StreamIds::list::<SingleOf<u32>>(3);
    let mut values: Option<Numbers<'_, u32>> = None;
    assert!(cursor.next(classify, |_| true).unwrap().is_some());
    cursor
      .list::<Packed, SingleOf<u32>>(ids)
      .decode_into::<Numbers<'_, u32>, u32>(&mut values)
      .unwrap();
    assert!(cursor.next(classify, |_| true).unwrap().is_some());
    // No handle consumes record 2: the next call must skip it.
    assert!(cursor.next(classify, |_| true).unwrap().is_some());
    let error = cursor
      .list::<Packed, SingleOf<u32>>(ids)
      .decode_into::<Numbers<'_, u32>, u32>(&mut values)
      .err()
      .unwrap();
    assert_eq!(error, DecodeError::new(DecodeErrorKind::MixedDelivery, 4));
  }

  #[test]
  fn skipped_other_field_keeps_number_span() {
    use crate::{
      alloc::global,
      brina::{
        Brina, Context, SingleOf,
        field::{leaf_form, list_form},
        stream::StreamIds,
      },
      marker::ListMarker,
      numbers::Numbers,
      selector::Place,
      shape::Encodable,
    };
    #[derive(Clone, Copy)]
    enum Pair {
      Feed = 0,
      Other = 1,
    }
    impl From<Pair> for u32 {
      fn from(field: Pair) -> Self {
        field as u32
      }
    }
    impl Place for Pair {
      const PLACES: u32 = 2;
    }
    type Packed = ListMarker<<u32 as Encodable<Brina>>::Element>;
    let bytes = [0x18, 1, 0x20, 9, 0x18, 3];
    let cx = Context::default();
    let classify = |key: crate::brina::Key| match key.tag() {
      3 => list_form::<SingleOf<u32>>(key).map(|form| (Pair::Feed, form)),
      4 => leaf_form::<SingleOf<u32>>(key).map(|form| (Pair::Other, form)),
      _ => None,
    };
    let mut cursor = super::Cursor::<Pair, 1>::new_in(&bytes, &cx, global());
    let ids = StreamIds::list::<SingleOf<u32>>(3);
    let mut values: Option<Numbers<'_, u32>> = None;
    while let Some(field) = cursor.next(classify, |_| true).unwrap() {
      if matches!(field, Pair::Feed) {
        cursor
          .list::<Packed, SingleOf<u32>>(ids)
          .decode_into::<Numbers<'_, u32>, u32>(&mut values)
          .unwrap();
      }
    }
    let values = values.unwrap();
    let mut iter = values.iter();
    assert_eq!(iter.next(), Some(1));
    assert_eq!(iter.next(), Some(3));
    assert_eq!(iter.next(), None);
  }
}
