//! One field of a message: what stands in front of its value, and what a record under its tag is.
//!
//! The derive calls it, and the two are released in one step. So it can change in any release.

#[doc(hidden)]
pub mod cursor;

use core::fmt;

use vitrina::Presence;

use super::{
  Key, NULL, NULL_ELEMENT, Out, Reader, Record, Sheer, SingleOf, ValueOf, WireType, identifier,
  read_entry, stream::StreamIds,
};
use crate::{
  alloc::Global,
  codec::{Decode, Grow, GrowInPlace, ItemWriter, PartialDecode, PartialEncode, Select, Whole},
  context::{DecodeCx, DuplicateFieldPolicy, SizeCx, WriteCx},
  error::{DecodeError, DecodeErrorKind, EncodeError},
  marker::{Marker, Wire},
  selector::{Place, Want},
  shape::{Encodable, Never, Selectable, Shape},
};

/// What stands in front of a value, as bytes: the identifier, and for an
/// [`Extended`](WireType::Extended) record its code and the length 0.
///
/// Make it in a constant, so that nothing is left to do when a field is written.
#[derive(Debug, Clone, Copy)]
pub struct Head {
  // An identifier has five bytes at most, and the code and the length of a null element one each.
  bytes: [u8; 8],
  len: u8,
}

impl Head {
  /// Of a field with one value, and of a container that is written as one value. `M` is the marker of
  /// that value behind an identifier.
  ///
  /// # Panics
  ///
  /// For a tag that is out of range, and for an encoding that lives only inside a packed list. In a
  /// constant both are compile errors.
  pub const fn field<M: Wire<Sheer>>(tag: u32) -> Self {
    match M::WIRE_TYPE {
      Some(wire_type) => Self::record(tag, wire_type),
      None => panic!("an encoding that lives only inside a packed list has no wire type"),
    }
  }

  pub(super) const fn record(tag: u32, wire_type: WireType) -> Self {
    let empty = Self {
      bytes: [0; 8],
      len: 0,
    };
    empty.varint(identifier(tag, wire_type))
  }

  /// The whole record that clears a field (`Extended` with code [`NULL`] and length 0).
  ///
  /// # Panics
  ///
  /// For a tag that is out of range. In a constant that is a compile error.
  pub const fn null(tag: u32) -> Self {
    Self::record(tag, WireType::Extended).varint(NULL).varint(0)
  }

  /// The whole record of a null element.
  pub(super) const fn null_element(tag: u32) -> Self {
    Self::record(tag, WireType::Extended)
      .varint(NULL_ELEMENT)
      .varint(0)
  }

  const fn varint(mut self, mut n: u32) -> Self {
    while n > 0x7f {
      self = self.byte(n as u8 | 0x80);
      n >>= 7;
    }
    self.byte(n as u8)
  }

  const fn byte(mut self, byte: u8) -> Self {
    self.bytes[self.len as usize] = byte;
    self.len += 1;
    self
  }

  /// All of it.
  #[inline]
  pub const fn as_bytes(&self) -> &[u8] {
    self.bytes.split_at(self.len as usize).0
  }

  /// The number that a reader compares: `tag × 8 + wire type`.
  #[inline]
  pub const fn identifier(&self) -> u32 {
    let mut n = 0;
    let mut i = 0;
    while i < 5 {
      let byte = self.bytes[i];
      n |= ((byte & 0x7f) as u32) << (7 * i);
      if byte & 0x80 == 0 {
        break;
      }
      i += 1;
    }
    n
  }
}

/// How many bytes [`put`] writes.
pub fn len<M, T, W>(head: &Head, value: Option<&T>, how: &W, cx: &mut SizeCx<'_, Sheer>) -> usize
where
  M: Wire<Sheer>,
  T: ?Sized,
  W: ItemWriter<Sheer, M, T>,
{
  match value.filter(|value| how.present(value)) {
    Some(value) => head.as_bytes().len().saturating_add(how.len(value, cx)),
    None => 0,
  }
}

/// Writes a field with one value: its record, or nothing when there is no value, or a null.
///
/// A container that is written as one value is such a field too, with the marker of the container.
///
/// # Errors
///
/// Those of the writer and of `how`.
pub fn put<M, T, W>(
  head: &Head,
  value: Option<&T>,
  how: &W,
  out: &mut Out<'_>,
  cx: &mut WriteCx<'_, Sheer>,
) -> Result<(), EncodeError>
where
  M: Wire<Sheer>,
  T: ?Sized,
  W: ItemWriter<Sheer, M, T>,
{
  match value.filter(|value| how.present(value)) {
    Some(value) => {
      out.put(head.as_bytes())?;
      how.write(value, out, cx)
    }
    None => Ok(()),
  }
}

/// How many bytes [`put_through`] writes.
pub(super) fn len_through<M, T>(
  head: &Head,
  value: Option<&T>,
  want: Want<'_, M::Selector>,
  cx: &mut SizeCx<'_, Sheer>,
) -> usize
where
  M: Wire<Sheer>,
  T: PartialEncode<Sheer, M> + ?Sized,
{
  match want {
    Want::None => 0,
    Want::All => len::<M, T, _>(head, value, &Whole, cx),
    Want::Part(part) => len::<M, T, _>(head, value, &Select(part), cx),
  }
}

/// Writes what is wanted of a field with one value. What is wanted whole goes through the whole
/// encoder, and what is not wanted writes nothing. A part that is nothing writes the field with nothing
/// inside: a program knows the field then, and nothing of what was wanted inside.
///
/// # Errors
///
/// Those of the writer and of the codec of `T`.
pub(super) fn put_through<M, T>(
  head: &Head,
  value: Option<&T>,
  want: Want<'_, M::Selector>,
  out: &mut Out<'_>,
  cx: &mut WriteCx<'_, Sheer>,
) -> Result<(), EncodeError>
where
  M: Wire<Sheer>,
  T: PartialEncode<Sheer, M> + ?Sized,
{
  match want {
    Want::None => Ok(()),
    Want::All => put::<M, T, _>(head, value, &Whole, out, cx),
    Want::Part(part) => put::<M, T, _>(head, value, &Select(part), out, cx),
  }
}

/// How many bytes [`put_presence`] writes.
pub fn len_presence<M, T, W>(
  head: &Head,
  null: &Head,
  value: Presence<&T>,
  how: &W,
  cx: &mut SizeCx<'_, Sheer>,
) -> usize
where
  M: Wire<Sheer>,
  T: ?Sized,
  W: ItemWriter<Sheer, M, T>,
{
  const {
    assert!(
      !M::NULLABLE,
      "a presence field's inner marker may not be null"
    )
  }
  match value {
    Presence::Absent => 0,
    Presence::Null => null.as_bytes().len(),
    Presence::Value(value) => len::<M, T, W>(head, Some(value), how, cx),
  }
}

/// Writes a field with three states: nothing for [`Absent`](Presence::Absent), `null` for
/// [`Null`](Presence::Null), and the value's record for [`Value`](Presence::Value).
///
/// # Errors
///
/// Those of the writer and of `how`.
pub fn put_presence<M, T, W>(
  head: &Head,
  null: &Head,
  value: Presence<&T>,
  how: &W,
  out: &mut Out<'_>,
  cx: &mut WriteCx<'_, Sheer>,
) -> Result<(), EncodeError>
where
  M: Wire<Sheer>,
  T: ?Sized,
  W: ItemWriter<Sheer, M, T>,
{
  const {
    assert!(
      !M::NULLABLE,
      "a presence field's inner marker may not be null"
    )
  }
  match value {
    Presence::Absent => Ok(()),
    Presence::Null => out.put(null.as_bytes()),
    Presence::Value(value) => put::<M, T, W>(head, Some(value), how, out, cx),
  }
}

/// How many bytes [`put_presence_through`] writes.
pub(super) fn len_presence_through<M, T>(
  head: &Head,
  null: &Head,
  value: Presence<&T>,
  want: Want<'_, M::Selector>,
  cx: &mut SizeCx<'_, Sheer>,
) -> usize
where
  M: Wire<Sheer>,
  T: PartialEncode<Sheer, M> + ?Sized,
{
  match want {
    Want::None => 0,
    Want::All => len_presence::<M, T, _>(head, null, value, &Whole, cx),
    Want::Part(part) => len_presence::<M, T, _>(head, null, value, &Select(part), cx),
  }
}

/// Writes what is wanted of a three-state field. Where `want` is nothing, nothing is written,
/// even for [`Presence::Null`].
///
/// # Errors
///
/// Those of the writer and of the codec of `T`.
pub(super) fn put_presence_through<M, T>(
  head: &Head,
  null: &Head,
  value: Presence<&T>,
  want: Want<'_, M::Selector>,
  out: &mut Out<'_>,
  cx: &mut WriteCx<'_, Sheer>,
) -> Result<(), EncodeError>
where
  M: Wire<Sheer>,
  T: PartialEncode<Sheer, M> + ?Sized,
{
  match want {
    Want::None => Ok(()),
    Want::All => put_presence::<M, T, _>(head, null, value, &Whole, out, cx),
    Want::Part(part) => put_presence::<M, T, _>(head, null, value, &Select(part), out, cx),
  }
}

/// Where a container field stands while its message is read.
///
/// A packed record stays [`Whole`](Self::Whole) without conversion, while elements or a merged
/// second packed record move the slot into [`Growing`](Self::Growing) until the body ends.
#[doc(hidden)]
#[derive(Debug, Default)]
pub enum Filling<C, G> {
  /// No record of the field has arrived yet.
  #[default]
  Empty,
  /// A whole container arrived in a packed record or from an earlier body.
  Whole(C),
  /// The container is being built from elements or merged records.
  Growing(G),
}

impl<C, G> Filling<C, G> {
  /// Whether no record of the field has arrived yet.
  #[inline]
  pub const fn is_empty(&self) -> bool {
    matches!(self, Self::Empty)
  }

  /// Starts from an optional whole container (such as a field of a partial message being merged
  /// into, or an `Option<C>` field from an earlier body).
  #[inline]
  pub fn from_option(value: Option<C>) -> Self {
    match value {
      Some(whole) => Self::Whole(whole),
      None => Self::Empty,
    }
  }

  /// Starts from a three-state field (such as a `Presence<C>` field from an earlier body).
  #[inline]
  pub fn from_presence(value: Presence<C>) -> Presence<Self> {
    match value {
      Presence::Absent => Presence::Absent,
      Presence::Null => Presence::Null,
      Presence::Value(whole) => Presence::Value(Self::Whole(whole)),
    }
  }
}

/// A [`Filling`] slot for container `C` with elements `E` under allocator `A`.
#[doc(hidden)]
pub type ContainerSlot<'de, C, E, A = Global> = Filling<C, <C as Grow<'de, Sheer, E, A>>::Growing>;

/// A [`Filling`] slot for the borrowed shape of list or set `C` with element `E`.
#[doc(hidden)]
pub type ListRefSlot<'de, C, E, A = Global> =
  ContainerSlot<'de, <C as Shape<Sheer, A>>::Ref<'de>, <E as Shape<Sheer, A>>::Ref<'de>, A>;

/// A [`Filling`] slot for the partial borrowed shape of list or set `C` with element `E`.
#[doc(hidden)]
pub type ListPartialRefSlot<'de, C, E, A = Global> = ContainerSlot<
  'de,
  <C as Shape<Sheer, A>>::PartialRefValue<'de>,
  <E as Shape<Sheer, A>>::PartialRef<'de>,
  A,
>;

/// A [`Filling`] slot for the borrowed shape of map `C` with key `K` and value `V`.
#[doc(hidden)]
pub type MapRefSlot<'de, C, K, V, A = Global> = ContainerSlot<
  'de,
  <C as Shape<Sheer, A>>::Ref<'de>,
  (
    <K as Shape<Sheer, A>>::Ref<'de>,
    <V as Shape<Sheer, A>>::Ref<'de>,
  ),
  A,
>;

/// A [`Filling`] slot for the partial borrowed shape of map `C` with key `K` and value `V`.
#[doc(hidden)]
pub type MapPartialRefSlot<'de, C, K, V, A = Global> = ContainerSlot<
  'de,
  <C as Shape<Sheer, A>>::PartialRefValue<'de>,
  (
    <K as Shape<Sheer, A>>::Ref<'de>,
    <V as Shape<Sheer, A>>::PartialRef<'de>,
  ),
  A,
>;

/// How a record writes its field.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Form {
  /// The one value of a field. For a container it is the whole of it, in one packed record.
  Value,
  /// A whole container, in a field that can also come by single elements.
  Packed,
  /// One element of a container, or one entry of a map.
  Element,
  /// One element of a container, which is null.
  NullElement,
  /// Clears a field that may be cleared, or marks an explicit null where a field has a default.
  Null,
}

/// The wire type of one element of a stream. A container is written as `LengthDelimited` there, so
/// that `Packed` under a container's tag is always the whole field.
#[inline]
pub(super) const fn stream_wire(element: Option<WireType>) -> Option<WireType> {
  match element {
    Some(WireType::Packed) => Some(WireType::LengthDelimited),
    other => other,
  }
}

/// What the record behind `key` is under a tag whose value is written as `value`, and one element of
/// it, if it has any, as `element`.
///
/// A null element is one under every tag. Whoever reads the field takes it or refuses it.
#[inline]
fn form(
  key: Key,
  (value, form): (Option<WireType>, Form),
  element: Option<WireType>,
) -> Option<Form> {
  let wire_type = key.wire_type();
  if wire_type == WireType::Extended {
    return (key.code() == NULL_ELEMENT).then_some(Form::NullElement);
  }
  if Some(wire_type) == value {
    return Some(form);
  }
  (Some(wire_type) == element).then_some(Form::Element)
}

/// What a record is to a list or a set, whose element has the marker `M` behind an identifier of its
/// own. `None`: unknown.
#[inline]
pub fn list_form<M: Wire<Sheer>>(key: Key) -> Option<Form> {
  let packed = (Some(WireType::Packed), Form::Packed);
  form(key, packed, stream_wire(M::WIRE_TYPE))
}

/// What a record is to a map. `None`: unknown.
#[inline]
pub fn map_form(key: Key) -> Option<Form> {
  let packed = (Some(WireType::Packed), Form::Packed);
  form(key, packed, Some(WireType::LengthDelimited))
}

/// What a record is to a field with one value, by the type of the field, which can be a type
/// parameter. `None`: unknown.
///
/// Where a container fills the parameter, an element of it is no unknown record: a field with one
/// value refuses it. If it were skipped, the container would be gone without an error.
#[inline]
pub fn value_form<T: Encodable<Sheer> + ?Sized>(key: Key) -> Option<Form> {
  let value = <<T as Encodable<Sheer>>::Value as Wire<Sheer>>::WIRE_TYPE;
  form(
    key,
    (value, Form::Value),
    stream_wire(<T as Encodable<Sheer>>::STREAM_ELEMENT),
  )
}

/// What a record is to a field with one value, by the marker that a label names. `None`: unknown.
#[inline]
pub fn leaf_form<M: Wire<Sheer>>(key: Key) -> Option<Form> {
  form(key, (M::WIRE_TYPE, Form::Value), None)
}

/// Adds [`Form::Null`] to a field's forms when `key` is an [`Extended`](WireType::Extended)
/// record with code [`NULL`].
#[inline]
pub fn with_null(key: Key, form: Option<Form>) -> Option<Form> {
  if key.wire_type() == WireType::Extended && key.code() == NULL {
    return Some(Form::Null);
  }
  form
}

/// Whether a record of this form may stand under a field with one value: [`Form::Value`] alone may.
/// `at` is where the record begins.
///
/// # Errors
///
/// [`UnexpectedNull`](DecodeErrorKind::UnexpectedNull) for a `Null` record,
/// [`UnexpectedNullElement`](DecodeErrorKind::UnexpectedNullElement) for a null element, and
/// [`UnexpectedElement`](DecodeErrorKind::UnexpectedElement) for each other form.
#[inline]
const fn one_value(form: Form, at: usize) -> Result<(), DecodeError> {
  let kind = match form {
    Form::Value => return Ok(()),
    Form::Null => DecodeErrorKind::UnexpectedNull,
    Form::NullElement => DecodeErrorKind::UnexpectedNullElement,
    Form::Packed | Form::Element => DecodeErrorKind::UnexpectedElement,
  };
  Err(DecodeError::new(kind, at))
}

/// What a null element is to a message without a type parameter. `tags` are the ascending tags of
/// all its places, the reserved ones too, and `at` gives the field at a place. `None` for every
/// other record, and where no field has the tag.
///
/// A null element is one under every tag, and then the function that reads the field takes it or refuses
/// it.
#[inline]
pub fn null_element<I>(
  key: Key,
  tags: &[u32],
  at: impl FnOnce(u32) -> Option<I>,
) -> Option<(I, Form)> {
  if key.wire_type() != WireType::Extended || key.code() != NULL_ELEMENT {
    return None;
  }
  let place = tags.binary_search(&key.tag()).ok()?;
  Some((at(u32::try_from(place).ok()?)?, Form::NullElement))
}

/// Reads all records of a message.
///
/// `field_of` says which field a record belongs to, and in which form. A record it does not know is
/// skipped unless the strict unknown-field policy is on. `read` gets each known record and hands it to
/// one of the functions of [`Incoming`], each of which reads it to its end.
///
/// `WORDS` is the number of places in the message, divided by 64 and rounded up. With fewer it does not
/// compile.
///
/// # Errors
///
/// Those of the reader, and of `read`.
#[inline]
pub fn read_fields<'de, const WORDS: usize, I: Place, A>(
  r: &mut Reader<'de>,
  cx: &mut DecodeCx<'_, Sheer, A>,
  field_of: impl Fn(Key) -> Option<(I, Form)>,
  read: impl FnMut(I, Incoming<'_, 'de, '_, A>) -> Result<Taken, DecodeError>,
) -> Result<(), DecodeError> {
  read_selected_fields_with_policy::<WORDS, I, A>(r, cx, false, field_of, |_| true, read)
}

/// Reads fields, optionally refusing unknown records regardless of the context flag.
#[doc(hidden)]
#[inline]
pub fn read_fields_with_policy<'de, const WORDS: usize, I: Place, A>(
  r: &mut Reader<'de>,
  cx: &mut DecodeCx<'_, Sheer, A>,
  deny_unknown: bool,
  field_of: impl Fn(Key) -> Option<(I, Form)>,
  read: impl FnMut(I, Incoming<'_, 'de, '_, A>) -> Result<Taken, DecodeError>,
) -> Result<(), DecodeError> {
  read_selected_fields_with_policy::<WORDS, I, A>(r, cx, deny_unknown, field_of, |_| true, read)
}

/// As [`read_fields`], where `read` gets the records of the fields that `selected` wants, and those of
/// every other known field are passed over.
///
/// # Errors
///
/// As for [`read_fields`].
#[doc(hidden)]
#[inline]
pub fn read_selected_fields<'de, const WORDS: usize, I: Place, A>(
  r: &mut Reader<'de>,
  cx: &mut DecodeCx<'_, Sheer, A>,
  field_of: impl Fn(Key) -> Option<(I, Form)>,
  selected: impl Fn(I) -> bool,
  read: impl FnMut(I, Incoming<'_, 'de, '_, A>) -> Result<Taken, DecodeError>,
) -> Result<(), DecodeError> {
  read_selected_fields_with_policy::<WORDS, I, A>(r, cx, false, field_of, selected, read)
}

/// Reads selected fields with an optional message-local unknown-field policy.
#[doc(hidden)]
#[inline]
pub fn read_selected_fields_with_policy<'de, const WORDS: usize, I: Place, A>(
  r: &mut Reader<'de>,
  cx: &mut DecodeCx<'_, Sheer, A>,
  deny_unknown: bool,
  field_of: impl Fn(Key) -> Option<(I, Form)>,
  selected: impl Fn(I) -> bool,
  mut read: impl FnMut(I, Incoming<'_, 'de, '_, A>) -> Result<Taken, DecodeError>,
) -> Result<(), DecodeError> {
  const {
    assert!(
      I::PLACES.div_ceil(64) as usize <= WORDS,
      "a place of the message has no bit in so many words"
    )
  }
  let start = r.clone();
  let mut elements = [0; WORDS];
  loop {
    let before = r.clone();
    let Some(key) = r.key()? else {
      return Ok(());
    };
    let Some((field, form)) = field_of(key) else {
      if deny_unknown || cx.context().flags().contains(super::Flags::ERR_ON_UNKNOWN) {
        return Err(DecodeError::new(
          DecodeErrorKind::UnknownField,
          before.offset(),
        ));
      }
      r.skip(key)?;
      continue;
    };
    if !selected(field) {
      r.skip(key)?;
      continue;
    }
    let record = Incoming {
      key,
      form,
      place: field.into(),
      elements: &mut elements,
      start: &start,
      before: &before,
      r: &mut *r,
      cx: &mut *cx,
    };
    let Taken(()) = read(field, record)?;
  }
}

/// That a record was read to its end, or passed over. Only the functions of [`Incoming`] give one.
///
/// So nobody answers for a record that he left where it stands, whose value would then be read as the
/// records behind it.
#[derive(Debug)]
pub struct Taken(());

/// One record of a field that is wanted. Its identifier is read already.
///
/// Each function puts what it reads into the field's `slot`, which is empty until a record came. So the
/// slot says whether this is a second one, and nothing is noted beside it. What an earlier body of the
/// same message gave stands in the slot too, and is asked about in the same way.
///
/// Each asks in this order: may such a record stand here, and may the field come again (both named
/// where the record begins). So a record that the [policy](DuplicateFieldPolicy) refuses is not
/// read. After that, frame and memory error precedence belongs to the value's codec (for instance,
/// a boxed decoder charges its pointee before reading the value's bytes).
///
/// What becomes of a second record is a matter of the policy. For one value:
///
/// | `Refuse` | `LastWins` | `ProtobufMerge` |
/// |---|---|---|
/// | [`DuplicateField`](DecodeErrorKind::DuplicateField) | it takes the place | where the marker [merges](Marker::MERGES), it is read into the first one by [`Decode::merge`]; otherwise it takes the place by [`Decode::decode`]. A borrowed shape refuses it, as `Refuse` does, unless it takes the place anyway |
///
/// A message has a container either as one packed record or as any number of elements:
///
/// | There is | A packed record comes | An element comes |
/// |---|---|---|
/// | nothing | it is taken | it is taken |
/// | a packed record | `Refuse`: `DuplicateField`. `LastWins`: it takes the place. `ProtobufMerge`: it is added | `Refuse`: `MixedDelivery`. `LastWins`: the container starts again with it. `ProtobufMerge`: it is added |
/// | elements | `Refuse`: `MixedDelivery`. `LastWins`: it takes the place. `ProtobufMerge`: it is added | it is added |
pub struct Incoming<'r, 'de, 'c, A = Global> {
  key: Key,
  form: Form,
  place: u32,
  /// One bit for each place: whether the last record of that field was one element of a container.
  elements: &'r mut [u64],
  /// The reader where the message begins, and where this record does.
  start: &'r Reader<'de>,
  before: &'r Reader<'de>,
  r: &'r mut Reader<'de>,
  cx: &'r mut DecodeCx<'c, Sheer, A>,
}

/// Which record it is, and of which field.
impl<A> fmt::Debug for Incoming<'_, '_, '_, A> {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.debug_struct("Incoming")
      .field("key", &self.key)
      .field("form", &self.form)
      .field("place", &self.place)
      .finish_non_exhaustive()
  }
}

impl<'de, A> Incoming<'_, 'de, '_, A> {
  /// One value, written as `M`.
  ///
  /// # Errors
  ///
  /// [`UnexpectedElement`](DecodeErrorKind::UnexpectedElement) and
  /// [`UnexpectedNullElement`](DecodeErrorKind::UnexpectedNullElement) for another form,
  /// [`DuplicateField`](DecodeErrorKind::DuplicateField), and those of the codec.
  #[inline]
  pub fn value<M, T>(mut self, slot: &mut Option<T>) -> Result<Taken, DecodeError>
  where
    M: Wire<Sheer>,
    T: Decode<'de, Sheer, M, A>,
  {
    self.one(slot, M::MERGES, T::decode, T::merge)
  }

  /// What `want` wants of one value. Where that is nothing, the record is passed over.
  ///
  /// # Errors
  ///
  /// As for [`value`](Self::value), and those of [`skip`](Self::skip).
  #[inline]
  pub fn value_through<M, T>(
    mut self,
    slot: &mut Option<T>,
    want: Want<'_, M::Selector>,
  ) -> Result<Taken, DecodeError>
  where
    M: Wire<Sheer>,
    T: PartialDecode<'de, Sheer, M, A>,
  {
    let read = want.through(|part| {
      self.one(
        slot,
        M::MERGES,
        |r, cx| T::partial_decode(r, part, cx),
        |old, r, cx| old.partial_merge(r, part, cx),
      )
    });
    read.unwrap_or_else(|| self.skip())
  }

  /// One value of a borrowed shape. None of these can read a second value into the first. So where the
  /// policy asks for that, the record is refused, unless a second value takes the place of the first
  /// anyway.
  ///
  /// # Errors
  ///
  /// As for [`value`](Self::value).
  pub fn value_ref<T>(mut self, slot: &mut Option<T::Ref<'de>>) -> Result<Taken, DecodeError>
  where
    T: Shape<Sheer, A> + 'de,
  {
    self.one_lent(slot, <SingleOf<T>>::MERGES, T::decode_ref)
  }

  /// What `want` wants of one value of a borrowed shape. Where that is nothing, the record is passed
  /// over.
  ///
  /// # Errors
  ///
  /// As for [`value`](Self::value), and those of [`skip`](Self::skip).
  pub fn value_ref_through<T>(
    mut self,
    slot: &mut Option<T::PartialRefValue<'de>>,
    want: Want<'_, T::Selector>,
  ) -> Result<Taken, DecodeError>
  where
    T: Shape<Sheer, A> + 'de,
  {
    let read = want.through(|part| {
      self.one_lent(slot, <ValueOf<T>>::MERGES, |r, cx| {
        T::decode_partial_ref(r, part, cx)
      })
    });
    read.unwrap_or_else(|| self.skip())
  }

  /// What `want` wants of one value of a borrowed shape, under the marker `M`. For a field whose
  /// selector lies in another allocator than the value.
  ///
  /// # Errors
  ///
  /// As for [`value`](Self::value), and those of [`skip`](Self::skip).
  pub fn value_ref_as<M, T>(
    mut self,
    slot: &mut Option<T>,
    want: Want<'_, M::Selector>,
  ) -> Result<Taken, DecodeError>
  where
    M: Wire<Sheer>,
    T: PartialDecode<'de, Sheer, M, A>,
  {
    let read =
      want.through(|part| self.one_lent(slot, M::MERGES, |r, cx| T::partial_decode(r, part, cx)));
    read.unwrap_or_else(|| self.skip())
  }

  /// A list or a set. A packed record of it is written as `MC`, and an element behind an identifier of
  /// its own as `M`.
  ///
  /// # Errors
  ///
  /// [`UnexpectedNullElement`](DecodeErrorKind::UnexpectedNullElement) where the elements have no null,
  /// [`DuplicateField`](DecodeErrorKind::DuplicateField) and
  /// [`MixedDelivery`](DecodeErrorKind::MixedDelivery), and those of the codecs and of [`Grow`].
  pub fn list<MC, M, C, E>(
    mut self,
    ids: &StreamIds,
    slot: &mut ContainerSlot<'de, C, E, A>,
  ) -> Result<Taken, DecodeError>
  where
    MC: Wire<Sheer>,
    M: Wire<Sheer>,
    C: Decode<'de, Sheer, MC, A> + Grow<'de, Sheer, E, A>,
    E: Decode<'de, Sheer, M, A>,
  {
    self.container(ids, slot, C::decode, E::decode, E::null)
  }

  /// What `want` wants of each element of a list. Where that is nothing, the record is passed over.
  ///
  /// # Errors
  ///
  /// As for [`list`](Self::list), and those of [`skip`](Self::skip).
  pub fn list_through<MC, M, C, E>(
    mut self,
    ids: &StreamIds,
    slot: &mut ContainerSlot<'de, C, E, A>,
    want: Want<'_, M::Selector>,
  ) -> Result<Taken, DecodeError>
  where
    MC: Wire<Sheer, Selector = M::Selector>,
    M: Wire<Sheer>,
    C: PartialDecode<'de, Sheer, MC, A> + Grow<'de, Sheer, E, A>,
    E: PartialDecode<'de, Sheer, M, A>,
  {
    let read = want.through(|part| {
      self.container(
        ids,
        slot,
        |r, cx| C::partial_decode(r, part, cx),
        |r, cx| E::partial_decode(r, part, cx),
        E::null,
      )
    });
    read.unwrap_or_else(|| self.skip())
  }

  /// A list or a set of a borrowed shape. `C` is the container that owns, and `E` its element.
  ///
  /// # Errors
  ///
  /// As for [`list`](Self::list).
  pub fn list_ref<C, E>(
    mut self,
    ids: &StreamIds,
    slot: &mut ListRefSlot<'de, C, E, A>,
  ) -> Result<Taken, DecodeError>
  where
    C: Shape<Sheer, A> + 'de,
    E: Shape<Sheer, A> + 'de,
    C::Ref<'de>: Grow<'de, Sheer, E::Ref<'de>, A>,
  {
    self.container(ids, slot, C::decode_ref, E::decode_ref, E::null_ref)
  }

  /// What `want` wants of each element of a list of a borrowed shape. Where that is nothing, the record is
  /// passed over.
  ///
  /// # Errors
  ///
  /// As for [`list`](Self::list), and those of [`skip`](Self::skip).
  pub fn list_ref_through<C, E>(
    mut self,
    ids: &StreamIds,
    slot: &mut ListPartialRefSlot<'de, C, E, A>,
    want: Want<'_, E::Selector>,
  ) -> Result<Taken, DecodeError>
  where
    C: Shape<Sheer, A> + Selectable<Selector = <E as Selectable>::Selector> + 'de,
    E: Shape<Sheer, A> + 'de,
    C::PartialRefValue<'de>: Grow<'de, Sheer, E::PartialRef<'de>, A>,
  {
    let read = want.through(|part| {
      self.container(
        ids,
        slot,
        |r, cx| C::decode_partial_ref(r, part, cx),
        |r, cx| E::decode_partial_ref_single(r, part, cx),
        E::null_partial_ref,
      )
    });
    read.unwrap_or_else(|| self.skip())
  }

  /// A map. A packed record of it is written as `MC`, and in an entry of its own the key as `KM` and the
  /// value as `VM`.
  ///
  /// # Errors
  ///
  /// As for [`list`](Self::list), and those of [`read_entry`].
  pub fn map<MC, KM, VM, C, K, V>(
    mut self,
    ids: &StreamIds,
    slot: &mut ContainerSlot<'de, C, (K, V), A>,
  ) -> Result<Taken, DecodeError>
  where
    MC: Wire<Sheer>,
    KM: Wire<Sheer>,
    VM: Wire<Sheer>,
    C: Decode<'de, Sheer, MC, A> + Grow<'de, Sheer, (K, V), A>,
    K: Decode<'de, Sheer, KM, A>,
    V: Decode<'de, Sheer, VM, A>,
  {
    let entry = |r: &mut Reader<'de>, cx: &mut DecodeCx<'_, Sheer, A>| {
      read_entry::<KM, VM, K, V, _>(r, cx, K::decode, V::decode, V::null)
    };
    self.container(ids, slot, C::decode, entry, no_entry_is_null)
  }

  /// What `want` wants of each value of a map. Where that is nothing, the record is passed over. A key is
  /// read whole.
  ///
  /// # Errors
  ///
  /// As for [`map`](Self::map), and those of [`skip`](Self::skip).
  pub fn map_through<MC, KM, VM, C, K, V>(
    mut self,
    ids: &StreamIds,
    slot: &mut ContainerSlot<'de, C, (K, V), A>,
    want: Want<'_, VM::Selector>,
  ) -> Result<Taken, DecodeError>
  where
    MC: Wire<Sheer, Selector = VM::Selector>,
    KM: Wire<Sheer>,
    VM: Wire<Sheer>,
    C: PartialDecode<'de, Sheer, MC, A> + Grow<'de, Sheer, (K, V), A>,
    K: Decode<'de, Sheer, KM, A>,
    V: PartialDecode<'de, Sheer, VM, A>,
  {
    let read = want.through(|part| {
      let entry = |r: &mut Reader<'de>, cx: &mut DecodeCx<'_, Sheer, A>| {
        let value =
          |r: &mut Reader<'de>, cx: &mut DecodeCx<'_, Sheer, A>| V::partial_decode(r, part, cx);
        read_entry::<KM, VM, K, V, _>(r, cx, K::decode, value, V::null)
      };
      let whole =
        |r: &mut Reader<'de>, cx: &mut DecodeCx<'_, Sheer, A>| C::partial_decode(r, part, cx);
      self.container(ids, slot, whole, entry, no_entry_is_null)
    });
    read.unwrap_or_else(|| self.skip())
  }

  /// A map of a borrowed shape. `C` is the map that owns, and `K` and `V` are its key and its value.
  ///
  /// # Errors
  ///
  /// As for [`map`](Self::map).
  pub fn map_ref<C, K, V>(
    mut self,
    ids: &StreamIds,
    slot: &mut MapRefSlot<'de, C, K, V, A>,
  ) -> Result<Taken, DecodeError>
  where
    C: Shape<Sheer, A> + 'de,
    K: Shape<Sheer, A> + 'de,
    V: Shape<Sheer, A> + 'de,
    C::Ref<'de>: Grow<'de, Sheer, (K::Ref<'de>, V::Ref<'de>), A>,
  {
    let entry = |r: &mut Reader<'de>, cx: &mut DecodeCx<'_, Sheer, A>| {
      read_entry::<SingleOf<K>, SingleOf<V>, _, _, _>(
        r,
        cx,
        K::decode_ref,
        V::decode_ref,
        V::null_ref,
      )
    };
    self.container(ids, slot, C::decode_ref, entry, no_entry_is_null)
  }

  /// What `want` wants of each value of a map of a borrowed shape. Where that is nothing, the record is
  /// passed over. A key is read whole.
  ///
  /// # Errors
  ///
  /// As for [`map`](Self::map), and those of [`skip`](Self::skip).
  pub fn map_ref_through<C, K, V>(
    mut self,
    ids: &StreamIds,
    slot: &mut MapPartialRefSlot<'de, C, K, V, A>,
    want: Want<'_, V::Selector>,
  ) -> Result<Taken, DecodeError>
  where
    C: Shape<Sheer, A> + Selectable<Selector = <V as Selectable>::Selector> + 'de,
    K: Shape<Sheer, A> + 'de,
    V: Shape<Sheer, A> + 'de,
    C::PartialRefValue<'de>: Grow<'de, Sheer, (K::Ref<'de>, V::PartialRef<'de>), A>,
  {
    let read = want.through(|part| {
      let entry = |r: &mut Reader<'de>, cx: &mut DecodeCx<'_, Sheer, A>| {
        read_entry::<SingleOf<K>, SingleOf<V>, _, _, _>(
          r,
          cx,
          K::decode_ref,
          |r, cx| V::decode_partial_ref_single(r, part, cx),
          V::null_partial_ref,
        )
      };
      let whole =
        |r: &mut Reader<'de>, cx: &mut DecodeCx<'_, Sheer, A>| C::decode_partial_ref(r, part, cx);
      self.container(ids, slot, whole, entry, no_entry_is_null)
    });
    read.unwrap_or_else(|| self.skip())
  }

  /// One value of a three-state field, written as `M`. A [`Form::Null`] record clears the slot to
  /// [`Presence::Null`].
  ///
  /// # Errors
  ///
  /// [`InvalidExtension`](DecodeErrorKind::InvalidExtension) for a `Null` record with a non-zero
  /// length, [`DuplicateField`](DecodeErrorKind::DuplicateField), and as for [`value`](Self::value).
  pub fn presence_value<M, T>(mut self, slot: &mut Presence<T>) -> Result<Taken, DecodeError>
  where
    M: Wire<Sheer>,
    T: Decode<'de, Sheer, M, A>,
  {
    const {
      assert!(
        !M::NULLABLE,
        "a presence field's inner marker may not be null"
      )
    }
    self.presence_one(slot, M::MERGES, T::decode, T::merge)
  }

  /// What `want` wants of one value of a three-state field. Where that is nothing, the record is
  /// passed over.
  ///
  /// # Errors
  ///
  /// As for [`presence_value`](Self::presence_value).
  pub fn presence_value_through<M, T>(
    mut self,
    slot: &mut Presence<T>,
    want: Want<'_, M::Selector>,
  ) -> Result<Taken, DecodeError>
  where
    M: Wire<Sheer>,
    T: PartialDecode<'de, Sheer, M, A>,
  {
    const {
      assert!(
        !M::NULLABLE,
        "a presence field's inner marker may not be null"
      )
    }
    let read = want.through(|part| {
      self.presence_one(
        slot,
        M::MERGES,
        |r, cx| T::partial_decode(r, part, cx),
        |old, r, cx| old.partial_merge(r, part, cx),
      )
    });
    read.unwrap_or_else(|| self.skip())
  }

  /// One value of a three-state field of a borrowed shape.
  ///
  /// # Errors
  ///
  /// As for [`presence_value`](Self::presence_value).
  pub fn presence_value_ref<T>(
    mut self,
    slot: &mut Presence<T::Ref<'de>>,
  ) -> Result<Taken, DecodeError>
  where
    T: Shape<Sheer, A> + Selectable<Null = Never> + 'de,
  {
    self.presence_one_lent(slot, <SingleOf<T>>::MERGES, T::decode_ref)
  }

  /// What `want` wants of one value of a three-state field of a borrowed shape. Where that is
  /// nothing, the record is passed over.
  ///
  /// # Errors
  ///
  /// As for [`presence_value`](Self::presence_value).
  pub fn presence_value_ref_through<T>(
    mut self,
    slot: &mut Presence<T::PartialRefValue<'de>>,
    want: Want<'_, T::Selector>,
  ) -> Result<Taken, DecodeError>
  where
    T: Shape<Sheer, A> + Selectable<Null = Never> + 'de,
  {
    let read = want.through(|part| {
      self.presence_one_lent(slot, <ValueOf<T>>::MERGES, |r, cx| {
        T::decode_partial_ref(r, part, cx)
      })
    });
    read.unwrap_or_else(|| self.skip())
  }

  /// What `want` wants of one value of a three-state field of a borrowed shape, under the marker
  /// `M`.
  ///
  /// # Errors
  ///
  /// As for [`presence_value`](Self::presence_value).
  pub fn presence_value_ref_as<M, T>(
    mut self,
    slot: &mut Presence<T>,
    want: Want<'_, M::Selector>,
  ) -> Result<Taken, DecodeError>
  where
    M: Wire<Sheer>,
    T: PartialDecode<'de, Sheer, M, A>,
  {
    const {
      assert!(
        !M::NULLABLE,
        "a presence field's inner marker may not be null"
      )
    }
    let read = want.through(|part| {
      self.presence_one_lent(slot, M::MERGES, |r, cx| T::partial_decode(r, part, cx))
    });
    read.unwrap_or_else(|| self.skip())
  }

  /// A three-state list or set. A [`Form::Null`] record clears the field, while a
  /// [`Form::NullElement`] record appends a null element when `ids` allows one.
  ///
  /// # Errors
  ///
  /// As for [`list`](Self::list) and [`presence_value`](Self::presence_value).
  pub fn presence_list<MC, M, C, E>(
    mut self,
    ids: &StreamIds,
    slot: &mut Presence<ContainerSlot<'de, C, E, A>>,
  ) -> Result<Taken, DecodeError>
  where
    MC: Wire<Sheer>,
    M: Wire<Sheer>,
    C: Decode<'de, Sheer, MC, A> + Grow<'de, Sheer, E, A>,
    E: Decode<'de, Sheer, M, A>,
  {
    const {
      assert!(
        !MC::NULLABLE,
        "a presence field's inner marker may not be null"
      )
    }
    self.presence_container(ids, slot, C::decode, E::decode, E::null)
  }

  /// What `want` wants of each element of a three-state list. Where that is nothing, the record is
  /// passed over.
  ///
  /// # Errors
  ///
  /// As for [`presence_list`](Self::presence_list).
  pub fn presence_list_through<MC, M, C, E>(
    mut self,
    ids: &StreamIds,
    slot: &mut Presence<ContainerSlot<'de, C, E, A>>,
    want: Want<'_, M::Selector>,
  ) -> Result<Taken, DecodeError>
  where
    MC: Wire<Sheer, Selector = M::Selector>,
    M: Wire<Sheer>,
    C: PartialDecode<'de, Sheer, MC, A> + Grow<'de, Sheer, E, A>,
    E: PartialDecode<'de, Sheer, M, A>,
  {
    const {
      assert!(
        !MC::NULLABLE,
        "a presence field's inner marker may not be null"
      )
    }
    let read = want.through(|part| {
      self.presence_container(
        ids,
        slot,
        |r, cx| C::partial_decode(r, part, cx),
        |r, cx| E::partial_decode(r, part, cx),
        E::null,
      )
    });
    read.unwrap_or_else(|| self.skip())
  }

  /// A three-state list or set of a borrowed shape.
  ///
  /// # Errors
  ///
  /// As for [`presence_list`](Self::presence_list).
  pub fn presence_list_ref<C, E>(
    mut self,
    ids: &StreamIds,
    slot: &mut Presence<ListRefSlot<'de, C, E, A>>,
  ) -> Result<Taken, DecodeError>
  where
    C: Shape<Sheer, A> + Selectable<Null = Never> + 'de,
    E: Shape<Sheer, A> + 'de,
    C::Ref<'de>: Grow<'de, Sheer, E::Ref<'de>, A>,
  {
    self.presence_container(ids, slot, C::decode_ref, E::decode_ref, E::null_ref)
  }

  /// What `want` wants of each element of a three-state list of a borrowed shape.
  ///
  /// # Errors
  ///
  /// As for [`presence_list`](Self::presence_list).
  pub fn presence_list_ref_through<C, E>(
    mut self,
    ids: &StreamIds,
    slot: &mut Presence<ListPartialRefSlot<'de, C, E, A>>,
    want: Want<'_, E::Selector>,
  ) -> Result<Taken, DecodeError>
  where
    C: Shape<Sheer, A>
      + Selectable<Null = Never>
      + Selectable<Selector = <E as Selectable>::Selector>
      + 'de,
    E: Shape<Sheer, A> + 'de,
    C::PartialRefValue<'de>: Grow<'de, Sheer, E::PartialRef<'de>, A>,
  {
    let read = want.through(|part| {
      self.presence_container(
        ids,
        slot,
        |r, cx| C::decode_partial_ref(r, part, cx),
        |r, cx| E::decode_partial_ref_single(r, part, cx),
        E::null_partial_ref,
      )
    });
    read.unwrap_or_else(|| self.skip())
  }

  /// A three-state map.
  ///
  /// # Errors
  ///
  /// As for [`map`](Self::map) and [`presence_value`](Self::presence_value).
  pub fn presence_map<MC, KM, VM, C, K, V>(
    mut self,
    ids: &StreamIds,
    slot: &mut Presence<ContainerSlot<'de, C, (K, V), A>>,
  ) -> Result<Taken, DecodeError>
  where
    MC: Wire<Sheer>,
    KM: Wire<Sheer>,
    VM: Wire<Sheer>,
    C: Decode<'de, Sheer, MC, A> + Grow<'de, Sheer, (K, V), A>,
    K: Decode<'de, Sheer, KM, A>,
    V: Decode<'de, Sheer, VM, A>,
  {
    const {
      assert!(
        !MC::NULLABLE,
        "a presence field's inner marker may not be null"
      )
    }
    let entry = |r: &mut Reader<'de>, cx: &mut DecodeCx<'_, Sheer, A>| {
      read_entry::<KM, VM, K, V, _>(r, cx, K::decode, V::decode, V::null)
    };
    self.presence_container(ids, slot, C::decode, entry, no_entry_is_null)
  }

  /// What `want` wants of each value of a three-state map.
  ///
  /// # Errors
  ///
  /// As for [`presence_map`](Self::presence_map).
  pub fn presence_map_through<MC, KM, VM, C, K, V>(
    mut self,
    ids: &StreamIds,
    slot: &mut Presence<ContainerSlot<'de, C, (K, V), A>>,
    want: Want<'_, VM::Selector>,
  ) -> Result<Taken, DecodeError>
  where
    MC: Wire<Sheer, Selector = VM::Selector>,
    KM: Wire<Sheer>,
    VM: Wire<Sheer>,
    C: PartialDecode<'de, Sheer, MC, A> + Grow<'de, Sheer, (K, V), A>,
    K: Decode<'de, Sheer, KM, A>,
    V: PartialDecode<'de, Sheer, VM, A>,
  {
    const {
      assert!(
        !MC::NULLABLE,
        "a presence field's inner marker may not be null"
      )
    }
    let read = want.through(|part| {
      let entry = |r: &mut Reader<'de>, cx: &mut DecodeCx<'_, Sheer, A>| {
        let value =
          |r: &mut Reader<'de>, cx: &mut DecodeCx<'_, Sheer, A>| V::partial_decode(r, part, cx);
        read_entry::<KM, VM, K, V, _>(r, cx, K::decode, value, V::null)
      };
      let whole =
        |r: &mut Reader<'de>, cx: &mut DecodeCx<'_, Sheer, A>| C::partial_decode(r, part, cx);
      self.presence_container(ids, slot, whole, entry, no_entry_is_null)
    });
    read.unwrap_or_else(|| self.skip())
  }

  /// A three-state map of a borrowed shape.
  ///
  /// # Errors
  ///
  /// As for [`presence_map`](Self::presence_map).
  pub fn presence_map_ref<C, K, V>(
    mut self,
    ids: &StreamIds,
    slot: &mut Presence<MapRefSlot<'de, C, K, V, A>>,
  ) -> Result<Taken, DecodeError>
  where
    C: Shape<Sheer, A> + Selectable<Null = Never> + 'de,
    K: Shape<Sheer, A> + 'de,
    V: Shape<Sheer, A> + 'de,
    C::Ref<'de>: Grow<'de, Sheer, (K::Ref<'de>, V::Ref<'de>), A>,
  {
    let entry = |r: &mut Reader<'de>, cx: &mut DecodeCx<'_, Sheer, A>| {
      read_entry::<SingleOf<K>, SingleOf<V>, _, _, _>(
        r,
        cx,
        K::decode_ref,
        V::decode_ref,
        V::null_ref,
      )
    };
    self.presence_container(ids, slot, C::decode_ref, entry, no_entry_is_null)
  }

  /// What `want` wants of each value of a three-state map of a borrowed shape.
  ///
  /// # Errors
  ///
  /// As for [`presence_map`](Self::presence_map).
  pub fn presence_map_ref_through<C, K, V>(
    mut self,
    ids: &StreamIds,
    slot: &mut Presence<MapPartialRefSlot<'de, C, K, V, A>>,
    want: Want<'_, V::Selector>,
  ) -> Result<Taken, DecodeError>
  where
    C: Shape<Sheer, A>
      + Selectable<Null = Never>
      + Selectable<Selector = <V as Selectable>::Selector>
      + 'de,
    K: Shape<Sheer, A> + 'de,
    V: Shape<Sheer, A> + 'de,
    C::PartialRefValue<'de>: Grow<'de, Sheer, (K::Ref<'de>, V::PartialRef<'de>), A>,
  {
    let read = want.through(|part| {
      let entry = |r: &mut Reader<'de>, cx: &mut DecodeCx<'_, Sheer, A>| {
        read_entry::<SingleOf<K>, SingleOf<V>, _, _, _>(
          r,
          cx,
          K::decode_ref,
          |r, cx| V::decode_partial_ref_single(r, part, cx),
          V::null_partial_ref,
        )
      };
      let whole =
        |r: &mut Reader<'de>, cx: &mut DecodeCx<'_, Sheer, A>| C::decode_partial_ref(r, part, cx);
      self.presence_container(ids, slot, whole, entry, no_entry_is_null)
    });
    read.unwrap_or_else(|| self.skip())
  }

  /// A list or a set whose container grows directly in the caller's `Option<C>` slot.
  ///
  /// # Errors
  ///
  /// As for [`list`](Self::list).
  pub(super) fn list_in_place<MC, M, C, E>(
    mut self,
    ids: &StreamIds,
    slot: &mut Option<C>,
  ) -> Result<Taken, DecodeError>
  where
    MC: Wire<Sheer>,
    M: Wire<Sheer>,
    C: Decode<'de, Sheer, MC, A> + GrowInPlace<'de, Sheer, E, A>,
    E: Decode<'de, Sheer, M, A>,
  {
    self.container_in_place(ids, slot, C::decode, E::decode, E::null)
  }

  /// What `want` wants of each element of a list growing directly in the caller's `Option<C>` slot.
  ///
  /// # Errors
  ///
  /// As for [`list_through`](Self::list_through).
  pub(super) fn list_in_place_through<MC, M, C, E>(
    mut self,
    ids: &StreamIds,
    slot: &mut Option<C>,
    want: Want<'_, M::Selector>,
  ) -> Result<Taken, DecodeError>
  where
    MC: Wire<Sheer, Selector = M::Selector>,
    M: Wire<Sheer>,
    C: PartialDecode<'de, Sheer, MC, A> + GrowInPlace<'de, Sheer, E, A>,
    E: PartialDecode<'de, Sheer, M, A>,
  {
    let read = want.through(|part| {
      self.container_in_place(
        ids,
        slot,
        |r, cx| C::partial_decode(r, part, cx),
        |r, cx| E::partial_decode(r, part, cx),
        E::null,
      )
    });
    read.unwrap_or_else(|| self.skip())
  }

  /// A map whose container grows directly in the caller's `Option<C>` slot.
  ///
  /// # Errors
  ///
  /// As for [`map`](Self::map).
  pub(super) fn map_in_place<MC, KM, VM, C, K, V>(
    mut self,
    ids: &StreamIds,
    slot: &mut Option<C>,
  ) -> Result<Taken, DecodeError>
  where
    MC: Wire<Sheer>,
    KM: Wire<Sheer>,
    VM: Wire<Sheer>,
    C: Decode<'de, Sheer, MC, A> + GrowInPlace<'de, Sheer, (K, V), A>,
    K: Decode<'de, Sheer, KM, A>,
    V: Decode<'de, Sheer, VM, A>,
  {
    let entry = |r: &mut Reader<'de>, cx: &mut DecodeCx<'_, Sheer, A>| {
      read_entry::<KM, VM, K, V, _>(r, cx, K::decode, V::decode, V::null)
    };
    self.container_in_place(ids, slot, C::decode, entry, no_entry_is_null)
  }

  /// What `want` wants of each value of a map growing directly in the caller's `Option<C>` slot.
  ///
  /// # Errors
  ///
  /// As for [`map_through`](Self::map_through).
  pub(super) fn map_in_place_through<MC, KM, VM, C, K, V>(
    mut self,
    ids: &StreamIds,
    slot: &mut Option<C>,
    want: Want<'_, VM::Selector>,
  ) -> Result<Taken, DecodeError>
  where
    MC: Wire<Sheer, Selector = VM::Selector>,
    KM: Wire<Sheer>,
    VM: Wire<Sheer>,
    C: PartialDecode<'de, Sheer, MC, A> + GrowInPlace<'de, Sheer, (K, V), A>,
    K: Decode<'de, Sheer, KM, A>,
    V: PartialDecode<'de, Sheer, VM, A>,
  {
    let read = want.through(|part| {
      let entry = |r: &mut Reader<'de>, cx: &mut DecodeCx<'_, Sheer, A>| {
        let value =
          |r: &mut Reader<'de>, cx: &mut DecodeCx<'_, Sheer, A>| V::partial_decode(r, part, cx);
        read_entry::<KM, VM, K, V, _>(r, cx, K::decode, value, V::null)
      };
      let whole =
        |r: &mut Reader<'de>, cx: &mut DecodeCx<'_, Sheer, A>| C::partial_decode(r, part, cx);
      self.container_in_place(ids, slot, whole, entry, no_entry_is_null)
    });
    read.unwrap_or_else(|| self.skip())
  }

  /// Passes over the record: nobody wants it after all.
  ///
  /// # Errors
  ///
  /// As for [`Reader::skip`].
  #[inline]
  pub fn skip(self) -> Result<Taken, DecodeError> {
    self.r.skip(self.key)?;
    Ok(Taken(()))
  }

  /// One value. `merge` reads a second one into the first, where the policy asks for that and the value
  /// `merges`.
  #[inline]
  fn one<T>(
    &mut self,
    slot: &mut Option<T>,
    merges: bool,
    decode: impl FnOnce(&mut Reader<'de>, &mut DecodeCx<'_, Sheer, A>) -> Result<T, DecodeError>,
    merge: impl FnOnce(T, &mut Reader<'de>, &mut DecodeCx<'_, Sheer, A>) -> Result<T, DecodeError>,
  ) -> Result<Taken, DecodeError> {
    let at = self.before.offset();
    one_value(self.form, at)?;
    let old = match (slot.take(), policy(self.cx)) {
      (Some(_), DuplicateFieldPolicy::Refuse) => {
        return Err(DecodeError::new(DecodeErrorKind::DuplicateField, at));
      }
      (Some(old), DuplicateFieldPolicy::ProtobufMerge) if merges => Some(old),
      _ => None,
    };
    *slot = Some(match old {
      Some(old) => merge(old, self.r, self.cx)?,
      None => decode(self.r, self.cx)?,
    });
    Ok(Taken(()))
  }

  /// One value of a borrowed shape. `merges` says that it would have to add a second one to the first.
  fn one_lent<T>(
    &mut self,
    slot: &mut Option<T>,
    merges: bool,
    decode: impl FnOnce(&mut Reader<'de>, &mut DecodeCx<'_, Sheer, A>) -> Result<T, DecodeError>,
  ) -> Result<Taken, DecodeError> {
    let at = self.before.offset();
    one_value(self.form, at)?;
    let refused = match policy(self.cx) {
      DuplicateFieldPolicy::Refuse => true,
      DuplicateFieldPolicy::LastWins => false,
      DuplicateFieldPolicy::ProtobufMerge => merges,
    };
    if slot.is_some() && refused {
      return Err(DecodeError::new(DecodeErrorKind::DuplicateField, at));
    }
    *slot = Some(decode(self.r, self.cx)?);
    Ok(Taken(()))
  }

  /// One value of a three-state field.
  fn presence_one<T>(
    &mut self,
    slot: &mut Presence<T>,
    merges: bool,
    decode: impl FnOnce(&mut Reader<'de>, &mut DecodeCx<'_, Sheer, A>) -> Result<T, DecodeError>,
    merge: impl FnOnce(T, &mut Reader<'de>, &mut DecodeCx<'_, Sheer, A>) -> Result<T, DecodeError>,
  ) -> Result<Taken, DecodeError> {
    let at = self.before.offset();
    if self.form == Form::Null {
      if !slot.is_absent() && policy(self.cx) == DuplicateFieldPolicy::Refuse {
        return Err(DecodeError::new(DecodeErrorKind::DuplicateField, at));
      }
      self.r.skip(self.key)?;
      *slot = Presence::Null;
      return Ok(Taken(()));
    }
    one_value(self.form, at)?;
    let old = match (core::mem::take(slot), policy(self.cx)) {
      (Presence::Null | Presence::Value(_), DuplicateFieldPolicy::Refuse) => {
        return Err(DecodeError::new(DecodeErrorKind::DuplicateField, at));
      }
      (Presence::Value(old), DuplicateFieldPolicy::ProtobufMerge) if merges => Some(old),
      _ => None,
    };
    *slot = Presence::Value(match old {
      Some(old) => merge(old, self.r, self.cx)?,
      None => decode(self.r, self.cx)?,
    });
    Ok(Taken(()))
  }

  /// One value of a three-state field of a borrowed shape.
  fn presence_one_lent<T>(
    &mut self,
    slot: &mut Presence<T>,
    merges: bool,
    decode: impl FnOnce(&mut Reader<'de>, &mut DecodeCx<'_, Sheer, A>) -> Result<T, DecodeError>,
  ) -> Result<Taken, DecodeError> {
    let at = self.before.offset();
    if self.form == Form::Null {
      if !slot.is_absent() && policy(self.cx) == DuplicateFieldPolicy::Refuse {
        return Err(DecodeError::new(DecodeErrorKind::DuplicateField, at));
      }
      self.r.skip(self.key)?;
      *slot = Presence::Null;
      return Ok(Taken(()));
    }
    one_value(self.form, at)?;
    let refused = match (&*slot, policy(self.cx)) {
      (Presence::Absent, _) => false,
      (Presence::Null, DuplicateFieldPolicy::Refuse) => true,
      (Presence::Null, DuplicateFieldPolicy::LastWins | DuplicateFieldPolicy::ProtobufMerge) => {
        false
      }
      (Presence::Value(_), DuplicateFieldPolicy::Refuse) => true,
      (Presence::Value(_), DuplicateFieldPolicy::LastWins) => false,
      (Presence::Value(_), DuplicateFieldPolicy::ProtobufMerge) => merges,
    };
    if refused {
      return Err(DecodeError::new(DecodeErrorKind::DuplicateField, at));
    }
    *slot = Presence::Value(decode(self.r, self.cx)?);
    Ok(Taken(()))
  }

  /// One record of a three-state container.
  ///
  /// Invariant: `slot` never holds `Presence::Value(Filling::Empty)`. Only non-empty [`Filling`]
  /// values are stored back under [`Presence::Value`].
  fn presence_container<C, E>(
    &mut self,
    ids: &StreamIds,
    slot: &mut Presence<Filling<C, C::Growing>>,
    whole: impl FnOnce(&mut Reader<'de>, &mut DecodeCx<'_, Sheer, A>) -> Result<C, DecodeError>,
    one: impl FnOnce(&mut Reader<'de>, &mut DecodeCx<'_, Sheer, A>) -> Result<E, DecodeError>,
    null: impl FnOnce(usize, &mut DecodeCx<'_, Sheer, A>) -> Result<Option<E>, DecodeError>,
  ) -> Result<Taken, DecodeError>
  where
    C: Grow<'de, Sheer, E, A>,
  {
    let at = self.before.offset();
    if self.form == Form::Null {
      if !slot.is_absent() && policy(self.cx) == DuplicateFieldPolicy::Refuse {
        return Err(DecodeError::new(DecodeErrorKind::DuplicateField, at));
      }
      self.r.skip(self.key)?;
      let last = &mut self.elements[self.place as usize / 64];
      let bit = 1_u64 << (self.place % 64);
      *last &= !bit;
      *slot = Presence::Null;
      return Ok(Taken(()));
    }
    if self.form == Form::NullElement && !ids.nullable() {
      return Err(DecodeError::new(DecodeErrorKind::UnexpectedNullElement, at));
    }
    if slot.is_null() && policy(self.cx) == DuplicateFieldPolicy::Refuse {
      return Err(DecodeError::new(DecodeErrorKind::DuplicateField, at));
    }
    let mut inner = match core::mem::take(slot) {
      Presence::Value(value) => value,
      Presence::Absent | Presence::Null => Filling::Empty,
    };
    let taken = self.container(ids, &mut inner, whole, one, null)?;
    if !inner.is_empty() {
      *slot = Presence::Value(inner);
    }
    Ok(taken)
  }

  /// One record of a container. `whole` reads a packed one, `one` an element, and `null` makes a null
  /// one, as [`Decode::null`] does.
  pub(super) fn container<C, E>(
    &mut self,
    ids: &StreamIds,
    slot: &mut Filling<C, C::Growing>,
    whole: impl FnOnce(&mut Reader<'de>, &mut DecodeCx<'_, Sheer, A>) -> Result<C, DecodeError>,
    one: impl FnOnce(&mut Reader<'de>, &mut DecodeCx<'_, Sheer, A>) -> Result<E, DecodeError>,
    null: impl FnOnce(usize, &mut DecodeCx<'_, Sheer, A>) -> Result<Option<E>, DecodeError>,
  ) -> Result<Taken, DecodeError>
  where
    C: Grow<'de, Sheer, E, A>,
  {
    let at = self.before.offset();
    let refused = |kind| DecodeError::new(kind, at);
    if self.form == Form::Null {
      return Err(refused(DecodeErrorKind::UnexpectedNull));
    }
    let null_element = self.form == Form::NullElement;
    if null_element && !ids.nullable() {
      return Err(refused(DecodeErrorKind::UnexpectedNullElement));
    }

    let element = null_element || self.form == Form::Element;
    let last = &mut self.elements[self.place as usize / 64];
    let bit = 1_u64 << (self.place % 64);
    let was_element = *last & bit != 0;

    // Read the record's payload first so frame errors precede any memory charge in `resume`,
    // `begin`, `grow`, or `join`.
    if !element {
      if !slot.is_empty() {
        on_repeat(slot, policy(self.cx), false, was_element, at)?;
      }
      if was_element {
        *last &= !bit;
      }
      let more = whole(self.r, self.cx)?;
      match slot {
        Filling::Empty => *slot = Filling::Whole(more),
        _ => {
          let record = self.record(ids);
          join_whole(slot, more, at, record, self.cx)?;
        }
      }
      return Ok(Taken(()));
    }

    // Two elements of one container are no repeat.
    if !was_element {
      if !slot.is_empty() {
        on_repeat(slot, policy(self.cx), true, false, at)?;
      }
      *last |= bit;
    }
    let item = if null_element {
      // Its frame first, and then what it takes in memory.
      self.r.skip(self.key)?;
      null(at, self.cx)?.ok_or(refused(DecodeErrorKind::UnexpectedNullElement))?
    } else {
      one(self.r, self.cx)?
    };
    match slot {
      Filling::Growing(growing) => {
        let record = self.record(ids);
        C::grow(growing, item, at, record, self.cx)?;
      }
      Filling::Empty => {
        let record = self.record(ids);
        *slot = Filling::Growing(C::begin(item, at, record, self.cx)?);
      }
      Filling::Whole(_) => {
        let record = self.record(ids);
        resume_and_grow(slot, item, at, record, self.cx)?;
      }
    }
    Ok(Taken(()))
  }

  /// One record of an in-place container in a caller-owned `Option<C>` slot.
  fn container_in_place<C, E>(
    &mut self,
    ids: &StreamIds,
    slot: &mut Option<C>,
    whole: impl FnOnce(&mut Reader<'de>, &mut DecodeCx<'_, Sheer, A>) -> Result<C, DecodeError>,
    one: impl FnOnce(&mut Reader<'de>, &mut DecodeCx<'_, Sheer, A>) -> Result<E, DecodeError>,
    null: impl FnOnce(usize, &mut DecodeCx<'_, Sheer, A>) -> Result<Option<E>, DecodeError>,
  ) -> Result<Taken, DecodeError>
  where
    C: GrowInPlace<'de, Sheer, E, A>,
  {
    let at = self.before.offset();
    let refused = |kind| DecodeError::new(kind, at);
    if self.form == Form::Null {
      return Err(refused(DecodeErrorKind::UnexpectedNull));
    }
    let null_element = self.form == Form::NullElement;
    if null_element && !ids.nullable() {
      return Err(refused(DecodeErrorKind::UnexpectedNullElement));
    }

    let element = null_element || self.form == Form::Element;
    let last = &mut self.elements[self.place as usize / 64];
    let bit = 1_u64 << (self.place % 64);
    let was_element = *last & bit != 0;

    if !element {
      if slot.is_some() {
        on_repeat_in_place(slot, policy(self.cx), false, was_element, at)?;
      }
      if was_element {
        *last &= !bit;
      }
      let more = whole(self.r, self.cx)?;
      match slot {
        None => *slot = Some(more),
        Some(growing) => {
          let record = self.record(ids);
          C::join(growing, more, at, record, self.cx)?;
        }
      }
      return Ok(Taken(()));
    }

    if !was_element {
      if slot.is_some() {
        on_repeat_in_place(slot, policy(self.cx), true, false, at)?;
      }
      *last |= bit;
    }
    let item = if null_element {
      self.r.skip(self.key)?;
      null(at, self.cx)?.ok_or(refused(DecodeErrorKind::UnexpectedNullElement))?
    } else {
      one(self.r, self.cx)?
    };
    match slot {
      Some(growing) => {
        let record = self.record(ids);
        C::grow(growing, item, at, record, self.cx)?;
      }
      None => {
        let record = self.record(ids);
        *slot = Some(C::begin(item, at, record, self.cx)?);
      }
    }
    Ok(Taken(()))
  }

  /// This record, and the message in front of it.
  #[inline]
  fn record(&self, ids: &StreamIds) -> Record<'de> {
    let begins = self.before.offset() - self.start.offset();
    let element = ids.element().identifier();
    Record::new(self.r.since(self.start), begins, element, ids.zigzag())
  }
}

/// Joins a second packed container onto a non-empty slot.
#[cold]
#[inline(never)]
fn join_whole<'de, C, E, A>(
  slot: &mut Filling<C, C::Growing>,
  more: C,
  at: usize,
  record: Record<'de>,
  cx: &mut DecodeCx<'_, Sheer, A>,
) -> Result<(), DecodeError>
where
  C: Grow<'de, Sheer, E, A>,
{
  match slot {
    Filling::Growing(growing) => C::join(growing, more, at, record, cx),
    Filling::Whole(_) => {
      let Filling::Whole(first) = core::mem::take(slot) else {
        unreachable!()
      };
      let mut growing = first.resume(at, cx)?;
      C::join(&mut growing, more, at, record, cx)?;
      *slot = Filling::Growing(growing);
      Ok(())
    }
    Filling::Empty => unreachable!(),
  }
}

/// Resumes a packed container and appends a streamed element.
#[cold]
#[inline(never)]
fn resume_and_grow<'de, C, E, A>(
  slot: &mut Filling<C, C::Growing>,
  item: E,
  at: usize,
  record: Record<'de>,
  cx: &mut DecodeCx<'_, Sheer, A>,
) -> Result<(), DecodeError>
where
  C: Grow<'de, Sheer, E, A>,
{
  let Filling::Whole(first) = core::mem::take(slot) else {
    unreachable!()
  };
  let mut growing = first.resume(at, cx)?;
  C::grow(&mut growing, item, at, record, cx)?;
  *slot = Filling::Growing(growing);
  Ok(())
}

/// Applies the duplicate-field policy to a repeated or mixed-delivery container record.
#[cold]
#[inline(never)]
fn on_repeat<C, G>(
  slot: &mut Filling<C, G>,
  dup: DuplicateFieldPolicy,
  element: bool,
  was_element: bool,
  at: usize,
) -> Result<(), DecodeError> {
  match dup {
    DuplicateFieldPolicy::Refuse if element == was_element => {
      Err(DecodeError::new(DecodeErrorKind::DuplicateField, at))
    }
    DuplicateFieldPolicy::Refuse => Err(DecodeError::new(DecodeErrorKind::MixedDelivery, at)),
    DuplicateFieldPolicy::LastWins => {
      *slot = Filling::Empty;
      Ok(())
    }
    DuplicateFieldPolicy::ProtobufMerge => Ok(()),
  }
}

/// Applies the duplicate-field policy to a repeated or mixed-delivery in-place container record.
#[cold]
#[inline(never)]
fn on_repeat_in_place<C>(
  slot: &mut Option<C>,
  dup: DuplicateFieldPolicy,
  element: bool,
  was_element: bool,
  at: usize,
) -> Result<(), DecodeError> {
  match dup {
    DuplicateFieldPolicy::Refuse if element == was_element => {
      Err(DecodeError::new(DecodeErrorKind::DuplicateField, at))
    }
    DuplicateFieldPolicy::Refuse => Err(DecodeError::new(DecodeErrorKind::MixedDelivery, at)),
    DuplicateFieldPolicy::LastWins => {
      *slot = None;
      Ok(())
    }
    DuplicateFieldPolicy::ProtobufMerge => Ok(()),
  }
}

/// The ids of a map know no null, so nobody asks for one.
fn no_entry_is_null<E, A>(
  _: usize,
  _: &mut DecodeCx<'_, Sheer, A>,
) -> Result<Option<E>, DecodeError> {
  Ok(None)
}

/// Checks whether a required field came, before closing any growing containers in the message.
///
/// # Errors
///
/// [`MissingField`](DecodeErrorKind::MissingField) with `name` at `at` when `came` is empty and
/// `M` is not nullable.
#[inline]
pub fn require_field<M: Wire<Sheer>, T>(
  came: &Option<T>,
  name: &'static str,
  at: usize,
) -> Result<(), DecodeError> {
  if came.is_none() && !M::NULLABLE {
    return Err(missing(name, at));
  }
  Ok(())
}

/// Checks whether a required container field came, before closing any growing containers in the
/// message.
///
/// # Errors
///
/// [`MissingField`](DecodeErrorKind::MissingField) with `name` at `at` when `came` is
/// [`Filling::Empty`] and `M` is not nullable.
#[inline]
pub fn require_container<M: Wire<Sheer>, C, G>(
  came: &Filling<C, G>,
  name: &'static str,
  at: usize,
) -> Result<(), DecodeError> {
  if came.is_empty() && !M::NULLABLE {
    return Err(missing(name, at));
  }
  Ok(())
}

/// Checks whether a required field of a borrowed message came, before closing any growing
/// containers in the message.
///
/// # Errors
///
/// [`MissingField`](DecodeErrorKind::MissingField) with `name` at `at` when `came` is empty and
/// `T`'s marker is not nullable.
#[inline]
pub fn require_field_ref<T: Encodable<Sheer>, R>(
  came: &Option<R>,
  name: &'static str,
  at: usize,
) -> Result<(), DecodeError> {
  if came.is_none() && !<SingleOf<T>>::NULLABLE {
    return Err(missing(name, at));
  }
  Ok(())
}

/// Checks whether a required container field of a borrowed message came, before closing any
/// growing containers in the message.
///
/// # Errors
///
/// [`MissingField`](DecodeErrorKind::MissingField) with `name` at `at` when `came` is
/// [`Filling::Empty`] and `C`'s marker is not nullable.
#[inline]
pub fn require_container_ref<C: Encodable<Sheer>, R, G>(
  came: &Filling<R, G>,
  name: &'static str,
  at: usize,
) -> Result<(), DecodeError> {
  if came.is_empty() && !<SingleOf<C>>::NULLABLE {
    return Err(missing(name, at));
  }
  Ok(())
}

/// A field of a whole message: what `came`, and otherwise what a missing one stands for, as
/// [`Decode::null`] says it. `at` is where the message begins.
///
/// # Errors
///
/// [`MissingField`](DecodeErrorKind::MissingField) with `name` at `at`, and those of [`Decode::null`].
#[allow(single_use_lifetimes, reason = "a bound cannot say `Decode<'_, ..>`")]
#[inline]
pub fn finish_field<'de, M, T, A>(
  came: Option<T>,
  name: &'static str,
  at: usize,
  cx: &mut DecodeCx<'_, Sheer, A>,
) -> Result<T, DecodeError>
where
  M: Wire<Sheer>,
  T: Decode<'de, Sheer, M, A>,
{
  let value = match came {
    Some(value) => Some(value),
    None => T::null(at, cx)?,
  };
  value.ok_or(missing(name, at))
}

/// The same for a field of a borrowed message. `T` is the type that owns.
///
/// # Errors
///
/// As for [`finish_field`].
#[inline]
pub fn finish_field_ref<'a, T: Shape<Sheer, A> + 'a, A>(
  came: Option<T::Ref<'a>>,
  name: &'static str,
  at: usize,
  cx: &mut DecodeCx<'_, Sheer, A>,
) -> Result<T::Ref<'a>, DecodeError> {
  let value = match came {
    Some(value) => Some(value),
    None => T::null_ref(at, cx)?,
  };
  value.ok_or(missing(name, at))
}

/// Finishes a container field of a whole message, closing any growing slot at `at` (the start of
/// the message).
///
/// # Errors
///
/// [`MissingField`](DecodeErrorKind::MissingField) with `name` at `at`, those of [`Decode::null`],
/// and those of [`Grow::close`].
#[inline]
pub fn finish_container<'de, M, C, E, A>(
  came: ContainerSlot<'de, C, E, A>,
  name: &'static str,
  at: usize,
  cx: &mut DecodeCx<'_, Sheer, A>,
) -> Result<C, DecodeError>
where
  M: Wire<Sheer>,
  C: Decode<'de, Sheer, M, A> + Grow<'de, Sheer, E, A>,
{
  match came {
    Filling::Whole(whole) => Ok(whole),
    Filling::Growing(growing) => C::close(growing, at, cx),
    Filling::Empty => C::null(at, cx)?.ok_or(missing(name, at)),
  }
}

/// Finishes an optional container field (of a partial message, or an `Option<C>` field of a whole
/// message), closing any growing slot at `at`.
///
/// # Errors
///
/// Those of [`Grow::close`].
#[inline]
pub fn close_container<'de, C, E, A>(
  came: ContainerSlot<'de, C, E, A>,
  at: usize,
  cx: &mut DecodeCx<'_, Sheer, A>,
) -> Result<Option<C>, DecodeError>
where
  C: Grow<'de, Sheer, E, A>,
{
  match came {
    Filling::Empty => Ok(None),
    Filling::Whole(whole) => Ok(Some(whole)),
    Filling::Growing(growing) => C::close(growing, at, cx).map(Some),
  }
}

/// Finishes a three-state container field, closing any growing slot at `at`.
///
/// # Errors
///
/// Those of [`Grow::close`].
#[inline]
pub fn close_presence_container<'de, C, E, A>(
  came: Presence<ContainerSlot<'de, C, E, A>>,
  at: usize,
  cx: &mut DecodeCx<'_, Sheer, A>,
) -> Result<Presence<C>, DecodeError>
where
  C: Grow<'de, Sheer, E, A>,
{
  match came {
    Presence::Absent => Ok(Presence::Absent),
    Presence::Null => Ok(Presence::Null),
    Presence::Value(Filling::Empty) => Ok(Presence::Absent),
    Presence::Value(Filling::Whole(whole)) => Ok(Presence::Value(whole)),
    Presence::Value(Filling::Growing(growing)) => C::close(growing, at, cx).map(Presence::Value),
  }
}

/// Finishes a list or set field of a borrowed message, closing any growing slot at `at`.
///
/// `C` is the container that owns, and `E` its element.
///
/// # Errors
///
/// As for [`finish_field_ref`] and [`Grow::close`].
#[inline]
pub fn finish_list_ref<'a, C, E, A>(
  came: ListRefSlot<'a, C, E, A>,
  name: &'static str,
  at: usize,
  cx: &mut DecodeCx<'_, Sheer, A>,
) -> Result<C::Ref<'a>, DecodeError>
where
  C: Shape<Sheer, A> + 'a,
  E: Shape<Sheer, A> + 'a,
  C::Ref<'a>: Grow<'a, Sheer, E::Ref<'a>, A>,
{
  match came {
    Filling::Whole(whole) => Ok(whole),
    Filling::Growing(growing) => C::Ref::close(growing, at, cx),
    Filling::Empty => C::null_ref(at, cx)?.ok_or(missing(name, at)),
  }
}

/// Finishes an optional list or set field of a borrowed message, closing any growing slot at `at`.
///
/// # Errors
///
/// Those of [`Grow::close`].
#[inline]
pub fn close_list_ref<'a, C, E, A>(
  came: ListRefSlot<'a, C, E, A>,
  at: usize,
  cx: &mut DecodeCx<'_, Sheer, A>,
) -> Result<Option<C::Ref<'a>>, DecodeError>
where
  C: Shape<Sheer, A> + 'a,
  E: Shape<Sheer, A> + 'a,
  C::Ref<'a>: Grow<'a, Sheer, E::Ref<'a>, A>,
{
  close_container::<C::Ref<'a>, E::Ref<'a>, A>(came, at, cx)
}

/// Finishes an optional list or set field of a partial borrowed message, closing any growing slot
/// at `at`.
///
/// # Errors
///
/// Those of [`Grow::close`].
#[inline]
pub fn close_list_partial_ref<'a, C, E, A>(
  came: ListPartialRefSlot<'a, C, E, A>,
  at: usize,
  cx: &mut DecodeCx<'_, Sheer, A>,
) -> Result<Option<C::PartialRefValue<'a>>, DecodeError>
where
  C: Shape<Sheer, A> + 'a,
  E: Shape<Sheer, A> + 'a,
  C::PartialRefValue<'a>: Grow<'a, Sheer, E::PartialRef<'a>, A>,
{
  close_container::<C::PartialRefValue<'a>, E::PartialRef<'a>, A>(came, at, cx)
}

/// Finishes a three-state list or set field of a borrowed message, closing any growing slot at `at`.
///
/// # Errors
///
/// Those of [`Grow::close`].
#[inline]
pub fn close_presence_list_ref<'a, C, E, A>(
  came: Presence<ListRefSlot<'a, C, E, A>>,
  at: usize,
  cx: &mut DecodeCx<'_, Sheer, A>,
) -> Result<Presence<C::Ref<'a>>, DecodeError>
where
  C: Shape<Sheer, A> + 'a,
  E: Shape<Sheer, A> + 'a,
  C::Ref<'a>: Grow<'a, Sheer, E::Ref<'a>, A>,
{
  close_presence_container::<C::Ref<'a>, E::Ref<'a>, A>(came, at, cx)
}

/// Finishes a three-state list or set field of a partial borrowed message, closing any growing slot
/// at `at`.
///
/// # Errors
///
/// Those of [`Grow::close`].
#[inline]
pub fn close_presence_list_partial_ref<'a, C, E, A>(
  came: Presence<ListPartialRefSlot<'a, C, E, A>>,
  at: usize,
  cx: &mut DecodeCx<'_, Sheer, A>,
) -> Result<Presence<C::PartialRefValue<'a>>, DecodeError>
where
  C: Shape<Sheer, A> + 'a,
  E: Shape<Sheer, A> + 'a,
  C::PartialRefValue<'a>: Grow<'a, Sheer, E::PartialRef<'a>, A>,
{
  close_presence_container::<C::PartialRefValue<'a>, E::PartialRef<'a>, A>(came, at, cx)
}

/// Finishes a map field of a borrowed message, closing any growing slot at `at`.
///
/// `C` is the map that owns, and `K` and `V` are its key and its value.
///
/// # Errors
///
/// As for [`finish_field_ref`] and [`Grow::close`].
#[inline]
pub fn finish_map_ref<'a, C, K, V, A>(
  came: MapRefSlot<'a, C, K, V, A>,
  name: &'static str,
  at: usize,
  cx: &mut DecodeCx<'_, Sheer, A>,
) -> Result<C::Ref<'a>, DecodeError>
where
  C: Shape<Sheer, A> + 'a,
  K: Shape<Sheer, A> + 'a,
  V: Shape<Sheer, A> + 'a,
  C::Ref<'a>: Grow<'a, Sheer, (K::Ref<'a>, V::Ref<'a>), A>,
{
  match came {
    Filling::Whole(whole) => Ok(whole),
    Filling::Growing(growing) => C::Ref::close(growing, at, cx),
    Filling::Empty => C::null_ref(at, cx)?.ok_or(missing(name, at)),
  }
}

/// Finishes an optional map field of a borrowed message, closing any growing slot at `at`.
///
/// # Errors
///
/// Those of [`Grow::close`].
#[inline]
pub fn close_map_ref<'a, C, K, V, A>(
  came: MapRefSlot<'a, C, K, V, A>,
  at: usize,
  cx: &mut DecodeCx<'_, Sheer, A>,
) -> Result<Option<C::Ref<'a>>, DecodeError>
where
  C: Shape<Sheer, A> + 'a,
  K: Shape<Sheer, A> + 'a,
  V: Shape<Sheer, A> + 'a,
  C::Ref<'a>: Grow<'a, Sheer, (K::Ref<'a>, V::Ref<'a>), A>,
{
  close_container::<C::Ref<'a>, (K::Ref<'a>, V::Ref<'a>), A>(came, at, cx)
}

/// Finishes an optional map field of a partial borrowed message, closing any growing slot at `at`.
///
/// # Errors
///
/// Those of [`Grow::close`].
#[inline]
pub fn close_map_partial_ref<'a, C, K, V, A>(
  came: MapPartialRefSlot<'a, C, K, V, A>,
  at: usize,
  cx: &mut DecodeCx<'_, Sheer, A>,
) -> Result<Option<C::PartialRefValue<'a>>, DecodeError>
where
  C: Shape<Sheer, A> + 'a,
  K: Shape<Sheer, A> + 'a,
  V: Shape<Sheer, A> + 'a,
  C::PartialRefValue<'a>: Grow<'a, Sheer, (K::Ref<'a>, V::PartialRef<'a>), A>,
{
  close_container::<C::PartialRefValue<'a>, (K::Ref<'a>, V::PartialRef<'a>), A>(came, at, cx)
}

/// Finishes a three-state map field of a borrowed message, closing any growing slot at `at`.
///
/// # Errors
///
/// Those of [`Grow::close`].
#[inline]
pub fn close_presence_map_ref<'a, C, K, V, A>(
  came: Presence<MapRefSlot<'a, C, K, V, A>>,
  at: usize,
  cx: &mut DecodeCx<'_, Sheer, A>,
) -> Result<Presence<C::Ref<'a>>, DecodeError>
where
  C: Shape<Sheer, A> + 'a,
  K: Shape<Sheer, A> + 'a,
  V: Shape<Sheer, A> + 'a,
  C::Ref<'a>: Grow<'a, Sheer, (K::Ref<'a>, V::Ref<'a>), A>,
{
  close_presence_container::<C::Ref<'a>, (K::Ref<'a>, V::Ref<'a>), A>(came, at, cx)
}

/// Finishes a three-state map field of a partial borrowed message, closing any growing slot at `at`.
///
/// # Errors
///
/// Those of [`Grow::close`].
#[inline]
pub fn close_presence_map_partial_ref<'a, C, K, V, A>(
  came: Presence<MapPartialRefSlot<'a, C, K, V, A>>,
  at: usize,
  cx: &mut DecodeCx<'_, Sheer, A>,
) -> Result<Presence<C::PartialRefValue<'a>>, DecodeError>
where
  C: Shape<Sheer, A> + 'a,
  K: Shape<Sheer, A> + 'a,
  V: Shape<Sheer, A> + 'a,
  C::PartialRefValue<'a>: Grow<'a, Sheer, (K::Ref<'a>, V::PartialRef<'a>), A>,
{
  close_presence_container::<C::PartialRefValue<'a>, (K::Ref<'a>, V::PartialRef<'a>), A>(
    came, at, cx,
  )
}

const fn missing(name: &'static str, at: usize) -> DecodeError {
  DecodeError::new(DecodeErrorKind::MissingField(name), at)
}

#[inline]
fn policy<A>(cx: &DecodeCx<'_, Sheer, A>) -> DuplicateFieldPolicy {
  cx.context().common().duplicates()
}

/// For a test that needs no message: a field at the place `N`.
#[cfg(test)]
#[derive(Clone, Copy)]
pub(crate) struct At<const N: u32>;

#[cfg(test)]
impl<const N: u32> From<At<N>> for u32 {
  fn from(_: At<N>) -> Self {
    N
  }
}

#[cfg(test)]
impl<const N: u32> Place for At<N> {
  const PLACES: u32 = N + 1;
}

#[cfg(test)]
mod tests;
