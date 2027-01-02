//! Independent reference model for the sheer wire format, implemented solely from the format
//! specification (wire types, varints, scalars, packed and streamed containers, maps, messages,
//! unions, interfaces, presence/defaults, limits, and bit-row selectors).

use std::collections::{BTreeMap, BTreeSet};

/// Wire types carried in the low three bits of a record identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum WireType {
  Varint = 0,
  Fixed64 = 1,
  LengthDelimited = 2,
  Packed = 3,
  Fixed128 = 4,
  Fixed32 = 5,
  Fixed256 = 6,
  Extended = 7,
}

impl WireType {
  pub fn from_bits(bits: u8) -> Self {
    match bits & 7 {
      0 => Self::Varint,
      1 => Self::Fixed64,
      2 => Self::LengthDelimited,
      3 => Self::Packed,
      4 => Self::Fixed128,
      5 => Self::Fixed32,
      6 => Self::Fixed256,
      _ => Self::Extended,
    }
  }
}

/// Extended record codes assigned by the format.
pub const EXT_NULL: u32 = 1;
pub const EXT_NULL_ELEMENT: u32 = 2;

/// Default maximum nesting depth for messages, unions, interfaces, and selectors.
pub const DEFAULT_MAX_DEPTH: usize = 100;

/// Maximum valid field tag (`(1 << 29) - 1`).
pub const MAX_TAG: u32 = 536_870_911;

/// Refusal classes defined by the format specification.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModelErrorKind {
  UnexpectedEnd,
  OverlongVarint,
  IntegerOverflow,
  InvalidTag,
  InvalidExtension,
  LengthMismatch,
  NullsInEmptyContainer,
  NoNullInBitmap,
  NonZeroBitmapPadding,
  NonZeroNullSlot,
  UnexpectedNullElement,
  UnexpectedElement,
  UnexpectedNull,
  InvalidBool,
  InvalidChar,
  InvalidUtf8,
  UnknownEnumValue,
  UnknownMember,
  InvalidEntry,
  DuplicateField,
  MixedDelivery,
  DuplicateKey,
  DuplicateElement,
  InvalidSelector,
  MissingField,
  DepthLimit,
  UnknownField,
}

/// A decoding error paired with the byte offset in the top-level input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ModelError {
  pub kind: ModelErrorKind,
  pub offset: usize,
}

impl ModelError {
  pub const fn new(kind: ModelErrorKind, offset: usize) -> Self {
    Self { kind, offset }
  }
}

/// Policy when a field arrives more than once.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModelPolicy {
  Refuse,
  LastWins,
  ProtobufMerge,
}

/// Options governing reference decoding.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DecodeOpts {
  pub policy: ModelPolicy,
  pub err_on_unknown: bool,
  pub max_depth: usize,
  /// Models borrowed shapes: refuses message merge under `ProtobufMerge`, keeps duplicate set
  /// elements and map keys without failing, and leaves default fields as wire-level presence.
  pub borrowed: bool,
  /// For `Event`-like borrowed structs that do support message merge under `ProtobufMerge`.
  pub allows_message_merge: bool,
}

impl Default for DecodeOpts {
  fn default() -> Self {
    Self {
      policy: ModelPolicy::Refuse,
      err_on_unknown: false,
      max_depth: DEFAULT_MAX_DEPTH,
      borrowed: false,
      allows_message_merge: true,
    }
  }
}

/// Identifier of a message schema in a [`SchemaRegistry`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SchemaId(pub usize);

/// Identifier of a union schema in a [`SchemaRegistry`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct UnionId(pub usize);

/// Identifier of an interface schema in a [`SchemaRegistry`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct InterfaceId(pub usize);

/// Scalar kinds supported by the sheer wire format.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScalarKind {
  Bool,
  U8,
  U16,
  U32,
  U64,
  I8,
  I16,
  I32,
  I64,
  U128,
  F32,
  F64,
  Char,
  String,
  Bytes,
  Fixed128,
  Fixed256,
  FixedU64,
  ClosedEnumU32(&'static [u32]),
  OpenEnumI8,
}

impl ScalarKind {
  pub fn singular_wire_type(self) -> WireType {
    match self {
      Self::Bool
      | Self::U8
      | Self::U16
      | Self::U32
      | Self::U64
      | Self::I8
      | Self::I16
      | Self::I32
      | Self::I64
      | Self::Char
      | Self::ClosedEnumU32(_)
      | Self::OpenEnumI8 => WireType::Varint,
      Self::F32 => WireType::Fixed32,
      Self::F64 | Self::FixedU64 => WireType::Fixed64,
      Self::U128 | Self::Fixed128 => WireType::Fixed128,
      Self::Fixed256 => WireType::Fixed256,
      Self::String | Self::Bytes => WireType::LengthDelimited,
    }
  }

  /// Fixed width in bytes when packed, or `None` if variable-width.
  pub fn packed_fixed_width(self, packed_varint: bool) -> Option<usize> {
    if packed_varint {
      return match self {
        Self::U8
        | Self::U16
        | Self::U32
        | Self::U64
        | Self::I8
        | Self::I16
        | Self::I32
        | Self::I64 => None,
        _ => self.packed_fixed_width(false),
      };
    }
    match self {
      Self::Bool | Self::U8 | Self::I8 => Some(1),
      Self::U16 | Self::I16 => Some(2),
      Self::U32 | Self::I32 | Self::F32 => Some(4),
      Self::U64 | Self::I64 | Self::F64 | Self::FixedU64 => Some(8),
      Self::U128 | Self::Fixed128 => Some(16),
      Self::Fixed256 => Some(32),
      Self::Char | Self::String | Self::Bytes | Self::ClosedEnumU32(_) | Self::OpenEnumI8 => None,
    }
  }
}

/// Type of a field, element, or map value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TypeSpec {
  Scalar(ScalarKind),
  List {
    elem: Box<TypeSpec>,
    elem_nullable: bool,
    packed_varint: bool,
  },
  Set {
    elem: ScalarKind,
    packed_varint: bool,
  },
  Map {
    key: ScalarKind,
    val: Box<TypeSpec>,
    val_nullable: bool,
  },
  Message(SchemaId),
  Union(UnionId),
  Interface(InterfaceId),
}

impl TypeSpec {
  pub fn is_container(&self) -> bool {
    matches!(
      self,
      Self::List { .. } | Self::Set { .. } | Self::Map { .. }
    )
  }

  pub fn has_sub_selector(&self) -> bool {
    match self {
      Self::Scalar(_) | Self::Set { .. } => false,
      Self::List { elem, .. } => elem.has_sub_selector(),
      Self::Map { val, .. } => val.has_sub_selector(),
      Self::Message(_) | Self::Union(_) | Self::Interface(_) => true,
    }
  }

  pub fn is_interface(&self) -> bool {
    match self {
      Self::Interface(_) => true,
      Self::List { elem, .. } => elem.is_interface(),
      Self::Map { val, .. } => val.is_interface(),
      _ => false,
    }
  }

  /// Singular wire type for a non-container value, or `Packed` for a top-level container value.
  pub fn singular_wire_type(&self) -> WireType {
    match self {
      Self::Scalar(k) => k.singular_wire_type(),
      Self::List { .. } | Self::Set { .. } | Self::Map { .. } => WireType::Packed,
      Self::Message(_) | Self::Union(_) | Self::Interface(_) => WireType::LengthDelimited,
    }
  }

  /// Wire type of one element record in a streamed list/set/map.
  pub fn stream_element_wire_type(&self) -> Option<WireType> {
    match self {
      Self::List { elem, .. } => Some(match elem.as_ref() {
        Self::Scalar(k) => k.singular_wire_type(),
        // Nested containers as stream elements use LengthDelimited (wire type 2), not Packed.
        Self::List { .. }
        | Self::Set { .. }
        | Self::Map { .. }
        | Self::Message(_)
        | Self::Union(_)
        | Self::Interface(_) => WireType::LengthDelimited,
      }),
      Self::Set { elem, .. } => Some(elem.singular_wire_type()),
      Self::Map { .. } => Some(WireType::LengthDelimited),
      _ => None,
    }
  }

  /// Fixed packed width if this type is fixed-width inside a packed container.
  pub fn packed_fixed_width(&self, packed_varint: bool) -> Option<usize> {
    match self {
      Self::Scalar(k) => k.packed_fixed_width(packed_varint),
      _ => None,
    }
  }

  pub fn accepts_null_element(&self) -> bool {
    matches!(
      self,
      Self::List {
        elem_nullable: true,
        ..
      }
    )
  }
}

/// Nullability, presence, and default semantics of a field.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FieldMode {
  /// Non-null, no default. Always written; missing on whole decode is `MissingField`; `Null`
  /// record is unknown.
  Required,
  /// Plain nullable (`Option<T>`). Absent is `None`; `Null` record is unknown.
  Nullable,
  /// Three-state (`Presence<T>`). Absent, `Null`, or value.
  Presence,
  /// Non-null with default. Always written; absent uses default; `Null` record is `UnexpectedNull`.
  DefaultRequired(ModelVal),
  /// Nullable with default. `None` written as `Null` record; absent uses default.
  DefaultNullable(Option<ModelVal>),
}

impl FieldMode {
  pub fn accepts_null_record(&self) -> bool {
    matches!(self, Self::Presence | Self::DefaultNullable(_))
  }

  pub fn refuses_null_record(&self) -> bool {
    matches!(self, Self::DefaultRequired(_))
  }
}

/// Container delivery mode for a field.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Delivery {
  /// Default canonical encoding is packed; decoder accepts both packed and stream.
  Packed,
  /// Default canonical encoding is stream (except empty -> packed); decoder accepts both.
  Stream,
  /// Type-parameter container field: canonical encoding is packed; decoder refuses stream
  /// elements (`UnexpectedElement`) and `NullElement` (`UnexpectedNullElement`).
  PackedOnly,
}

/// Schema description of one field in a message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FieldSpec {
  pub tag: u32,
  pub place: usize,
  pub ty: TypeSpec,
  pub mode: FieldMode,
  pub delivery: Delivery,
}

/// Schema description of a message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MessageSchema {
  pub name: &'static str,
  pub fields: Vec<FieldSpec>,
  pub reserved_places: Vec<usize>,
}

impl MessageSchema {
  pub fn field_by_tag(&self, tag: u32) -> Option<&FieldSpec> {
    self.fields.iter().find(|f| f.tag == tag)
  }

  pub fn field_by_place(&self, place: usize) -> Option<&FieldSpec> {
    self.fields.iter().find(|f| f.place == place)
  }
}

/// Schema description of a union.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnionSchema {
  pub name: &'static str,
  pub closed: bool,
  /// Members ordered by ascending rank/number: `(member_number, place, schema_id)`.
  pub members: Vec<(u32, usize, SchemaId)>,
}

impl UnionSchema {
  pub fn member_by_number(&self, num: u32) -> Option<(usize, SchemaId)> {
    self
      .members
      .iter()
      .find(|(n, _, _)| *n == num)
      .map(|(_, p, s)| (*p, *s))
  }

  pub fn member_by_place(&self, place: usize) -> Option<(u32, SchemaId)> {
    self
      .members
      .iter()
      .find(|(_, p, _)| *p == place)
      .map(|(n, _, s)| (*n, *s))
  }
}

/// Schema description of an interface.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InterfaceSchema {
  pub name: &'static str,
  pub common: SchemaId,
  /// Concrete types implementing this interface: `(type_id, schema_id)`.
  pub types: Vec<(u32, SchemaId)>,
}

impl InterfaceSchema {
  pub fn type_by_id(&self, id: u32) -> Option<SchemaId> {
    self.types.iter().find(|(t, _)| *t == id).map(|(_, s)| *s)
  }
}

/// Registry holding all message, union, and interface schemas (supporting recursion).
#[derive(Debug, Clone, Default)]
pub struct SchemaRegistry {
  pub messages: Vec<MessageSchema>,
  pub unions: Vec<UnionSchema>,
  pub interfaces: Vec<InterfaceSchema>,
}

impl SchemaRegistry {
  pub fn add_message(&mut self, schema: MessageSchema) -> SchemaId {
    let id = SchemaId(self.messages.len());
    self.messages.push(schema);
    id
  }

  pub fn add_union(&mut self, schema: UnionSchema) -> UnionId {
    let id = UnionId(self.unions.len());
    self.unions.push(schema);
    id
  }

  pub fn add_interface(&mut self, schema: InterfaceSchema) -> InterfaceId {
    let id = InterfaceId(self.interfaces.len());
    self.interfaces.push(schema);
    id
  }

  pub fn message(&self, id: SchemaId) -> &MessageSchema {
    &self.messages[id.0]
  }

  pub fn union(&self, id: UnionId) -> &UnionSchema {
    &self.unions[id.0]
  }

  pub fn interface(&self, id: InterfaceId) -> &InterfaceSchema {
    &self.interfaces[id.0]
  }
}

/// Plain scalar value tree node. Floats store raw IEEE-754 bits so `Eq` and `Ord` compare
/// exact wire bit patterns (including `-0.0` and NaN payloads).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum ScalarVal {
  Bool(bool),
  U8(u8),
  U16(u16),
  U32(u32),
  U64(u64),
  I8(i8),
  I16(i16),
  I32(i32),
  I64(i64),
  U128(u128),
  F32(u32),
  F64(u64),
  Char(char),
  String(String),
  Bytes(Vec<u8>),
  Fixed128([u8; 16]),
  Fixed256([u8; 32]),
  FixedU64(u64),
  EnumU32(u32),
  EnumI8(i8),
}

/// State of a field inside a [`ModelMsg`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FieldVal {
  Absent,
  Null,
  Value(ModelVal),
}

/// Plain message value: map from field tag to its state.
pub type ModelMsg = BTreeMap<u32, FieldVal>;

/// Body of a union value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UnionBody {
  Known(ModelMsg),
  Unknown(Vec<u8>),
}

/// Body of an interface value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InterfaceBody {
  Known(ModelMsg),
  Unknown { common: ModelMsg, raw_body: Vec<u8> },
}

/// Plain tree of values for the reference model.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModelVal {
  Scalar(ScalarVal),
  List(Vec<Option<ModelVal>>),
  Set(Vec<ScalarVal>),
  Map(Vec<(ScalarVal, Option<ModelVal>)>),
  Message(ModelMsg),
  Union { member: u32, body: UnionBody },
  Interface { type_id: u32, body: InterfaceBody },
}

/// Encoding options allowing canonical or non-canonical (alternate delivery, shuffled) emission.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct EncodeOpts {
  /// Force container delivery: `None` = schema default, `Some(true)` = stream, `Some(false)` = packed.
  pub force_stream: Option<bool>,
  /// Emit message fields in reverse tag order.
  pub reverse_fields: bool,
  /// When streaming multiple container fields, interleave their element records round-robin.
  pub interleave_streams: bool,
}

// ---------------------------------------------------------------------------
// Varints & ZigZag
// ---------------------------------------------------------------------------

pub fn encode_varint32(mut v: u32, out: &mut Vec<u8>) {
  loop {
    let mut b = (v & 0x7f) as u8;
    v >>= 7;
    if v != 0 {
      b |= 0x80;
    }
    out.push(b);
    if v == 0 {
      break;
    }
  }
}

pub fn encode_varint64(mut v: u64, out: &mut Vec<u8>) {
  loop {
    let mut b = (v & 0x7f) as u8;
    v >>= 7;
    if v != 0 {
      b |= 0x80;
    }
    out.push(b);
    if v == 0 {
      break;
    }
  }
}

pub fn zigzag32_encode(v: i32) -> u32 {
  ((v << 1) ^ (v >> 31)) as u32
}

pub fn zigzag32_decode(u: u32) -> i32 {
  ((u >> 1) as i32) ^ -((u & 1) as i32)
}

pub fn zigzag64_encode(v: i64) -> u64 {
  ((v << 1) ^ (v >> 63)) as u64
}

pub fn zigzag64_decode(u: u64) -> i64 {
  ((u >> 1) as i64) ^ -((u & 1) as i64)
}

/// Cursor over a slice with an absolute base offset into the root input.
#[derive(Debug, Clone, Copy)]
struct Cursor<'a> {
  bytes: &'a [u8],
  pos: usize,
  base: usize,
}

impl<'a> Cursor<'a> {
  fn new(bytes: &'a [u8], base: usize) -> Self {
    Self {
      bytes,
      pos: 0,
      base,
    }
  }

  fn abs(&self) -> usize {
    self.base + self.pos
  }

  fn remaining(&self) -> usize {
    self.bytes.len() - self.pos
  }

  fn is_empty(&self) -> bool {
    self.pos >= self.bytes.len()
  }

  fn read_byte(&mut self) -> Result<u8, ModelError> {
    if self.pos >= self.bytes.len() {
      return Err(ModelError::new(ModelErrorKind::UnexpectedEnd, self.abs()));
    }
    let b = self.bytes[self.pos];
    self.pos += 1;
    Ok(b)
  }

  fn read_slice(&mut self, len: usize) -> Result<(&'a [u8], usize), ModelError> {
    let start = self.abs();
    if self.remaining() < len {
      return Err(ModelError::new(
        ModelErrorKind::UnexpectedEnd,
        self.base + self.bytes.len(),
      ));
    }
    let slice = &self.bytes[self.pos..self.pos + len];
    self.pos += len;
    Ok((slice, start))
  }

  fn read_varint32(&mut self) -> Result<u32, ModelError> {
    let start = self.abs();
    let mut val: u32 = 0;
    for i in 0..5u32 {
      let b = self.read_byte()?;
      if i == 4 && b > 0x0f {
        return Err(ModelError::new(ModelErrorKind::IntegerOverflow, start));
      }
      val |= u32::from(b & 0x7f) << (7 * i);
      if b & 0x80 == 0 {
        if i > 0 && b == 0 {
          return Err(ModelError::new(ModelErrorKind::OverlongVarint, start));
        }
        return Ok(val);
      }
    }
    Err(ModelError::new(ModelErrorKind::IntegerOverflow, start))
  }

  fn read_varint64(&mut self) -> Result<u64, ModelError> {
    let start = self.abs();
    let mut val: u64 = 0;
    for i in 0..10u32 {
      let b = self.read_byte()?;
      if i == 9 && b > 0x01 {
        return Err(ModelError::new(ModelErrorKind::IntegerOverflow, start));
      }
      val |= u64::from(b & 0x7f) << (7 * i);
      if b & 0x80 == 0 {
        if i > 0 && b == 0 {
          return Err(ModelError::new(ModelErrorKind::OverlongVarint, start));
        }
        return Ok(val);
      }
    }
    Err(ModelError::new(ModelErrorKind::IntegerOverflow, start))
  }

  fn read_len_slice(&mut self) -> Result<(&'a [u8], usize), ModelError> {
    let len = self.read_varint32()?;
    let len = usize::try_from(len)
      .map_err(|_| ModelError::new(ModelErrorKind::UnexpectedEnd, self.abs()))?;
    self.read_slice(len)
  }

  fn read_id(&mut self) -> Result<(u32, WireType, usize), ModelError> {
    let at = self.abs();
    let id = self.read_varint32()?;
    let tag = id >> 3;
    let wt = WireType::from_bits((id & 7) as u8);
    if tag == 0 {
      return Err(ModelError::new(ModelErrorKind::InvalidTag, at));
    }
    Ok((tag, wt, at))
  }

  fn read_extended(&mut self) -> Result<(u32, &'a [u8], usize), ModelError> {
    let code_at = self.abs();
    let code = self.read_varint32()?;
    if code == 0 {
      return Err(ModelError::new(ModelErrorKind::InvalidExtension, code_at));
    }
    let len_at = self.abs();
    let len = self.read_varint32()?;
    if (code == EXT_NULL || code == EXT_NULL_ELEMENT) && len != 0 {
      return Err(ModelError::new(ModelErrorKind::InvalidExtension, len_at));
    }
    let len = usize::try_from(len)
      .map_err(|_| ModelError::new(ModelErrorKind::UnexpectedEnd, self.abs()))?;
    let (body, body_at) = self.read_slice(len)?;
    Ok((code, body, body_at))
  }

  fn skip_value(&mut self, wt: WireType) -> Result<(), ModelError> {
    match wt {
      WireType::Varint => {
        self.read_varint64()?;
        Ok(())
      }
      WireType::Fixed64 => {
        self.read_slice(8)?;
        Ok(())
      }
      WireType::LengthDelimited | WireType::Packed => {
        self.read_len_slice()?;
        Ok(())
      }
      WireType::Fixed128 => {
        self.read_slice(16)?;
        Ok(())
      }
      WireType::Fixed32 => {
        self.read_slice(4)?;
        Ok(())
      }
      WireType::Fixed256 => {
        self.read_slice(32)?;
        Ok(())
      }
      WireType::Extended => {
        self.read_extended()?;
        Ok(())
      }
    }
  }
}

// ---------------------------------------------------------------------------
// Scalar Encode / Decode
// ---------------------------------------------------------------------------

fn encode_scalar_singular(kind: ScalarKind, val: &ScalarVal, out: &mut Vec<u8>) {
  match (kind, val) {
    (ScalarKind::Bool, ScalarVal::Bool(b)) => out.push(u8::from(*b)),
    (ScalarKind::U8, ScalarVal::U8(v)) => encode_varint32(u32::from(*v), out),
    (ScalarKind::U16, ScalarVal::U16(v)) => encode_varint32(u32::from(*v), out),
    (ScalarKind::U32, ScalarVal::U32(v)) => encode_varint32(*v, out),
    (ScalarKind::U64, ScalarVal::U64(v)) => encode_varint64(*v, out),
    (ScalarKind::I8, ScalarVal::I8(v)) => encode_varint32(zigzag32_encode(i32::from(*v)), out),
    (ScalarKind::I16, ScalarVal::I16(v)) => encode_varint32(zigzag32_encode(i32::from(*v)), out),
    (ScalarKind::I32, ScalarVal::I32(v)) => encode_varint32(zigzag32_encode(*v), out),
    (ScalarKind::I64, ScalarVal::I64(v)) => encode_varint64(zigzag64_encode(*v), out),
    (ScalarKind::U128, ScalarVal::U128(v)) => out.extend_from_slice(&v.to_le_bytes()),
    (ScalarKind::F32, ScalarVal::F32(bits)) => out.extend_from_slice(&bits.to_le_bytes()),
    (ScalarKind::F64, ScalarVal::F64(bits)) => out.extend_from_slice(&bits.to_le_bytes()),
    (ScalarKind::Char, ScalarVal::Char(c)) => encode_varint32(u32::from(*c), out),
    (ScalarKind::String, ScalarVal::String(s)) => {
      encode_varint32(u32::try_from(s.len()).expect("len fits u32"), out);
      out.extend_from_slice(s.as_bytes());
    }
    (ScalarKind::Bytes, ScalarVal::Bytes(b)) => {
      encode_varint32(u32::try_from(b.len()).expect("len fits u32"), out);
      out.extend_from_slice(b);
    }
    (ScalarKind::Fixed128, ScalarVal::Fixed128(b)) => out.extend_from_slice(b),
    (ScalarKind::Fixed256, ScalarVal::Fixed256(b)) => out.extend_from_slice(b),
    (ScalarKind::FixedU64, ScalarVal::FixedU64(v)) => out.extend_from_slice(&v.to_le_bytes()),
    (ScalarKind::ClosedEnumU32(_), ScalarVal::EnumU32(n)) => encode_varint32(*n, out),
    (ScalarKind::OpenEnumI8, ScalarVal::EnumI8(n)) => {
      encode_varint32(zigzag32_encode(i32::from(*n)), out)
    }
    _ => panic!("scalar kind/value mismatch: {kind:?} vs {val:?}"),
  }
}

fn encode_scalar_packed(kind: ScalarKind, val: &ScalarVal, packed_varint: bool, out: &mut Vec<u8>) {
  if packed_varint {
    return encode_scalar_singular(kind, val, out);
  }
  match (kind, val) {
    (ScalarKind::Bool, ScalarVal::Bool(b)) => out.push(u8::from(*b)),
    (ScalarKind::U8, ScalarVal::U8(v)) => out.push(*v),
    (ScalarKind::U16, ScalarVal::U16(v)) => out.extend_from_slice(&v.to_le_bytes()),
    (ScalarKind::U32, ScalarVal::U32(v)) => out.extend_from_slice(&v.to_le_bytes()),
    (ScalarKind::U64, ScalarVal::U64(v)) => out.extend_from_slice(&v.to_le_bytes()),
    (ScalarKind::I8, ScalarVal::I8(v)) => out.extend_from_slice(&v.to_le_bytes()),
    (ScalarKind::I16, ScalarVal::I16(v)) => out.extend_from_slice(&v.to_le_bytes()),
    (ScalarKind::I32, ScalarVal::I32(v)) => out.extend_from_slice(&v.to_le_bytes()),
    (ScalarKind::I64, ScalarVal::I64(v)) => out.extend_from_slice(&v.to_le_bytes()),
    _ => encode_scalar_singular(kind, val, out),
  }
}

fn decode_scalar_singular(kind: ScalarKind, c: &mut Cursor<'_>) -> Result<ScalarVal, ModelError> {
  let at = c.abs();
  match kind {
    ScalarKind::Bool => match c.read_varint32()? {
      0 => Ok(ScalarVal::Bool(false)),
      1 => Ok(ScalarVal::Bool(true)),
      _ => Err(ModelError::new(ModelErrorKind::InvalidBool, at)),
    },
    ScalarKind::U8 => {
      let v = c.read_varint32()?;
      u8::try_from(v)
        .map(ScalarVal::U8)
        .map_err(|_| ModelError::new(ModelErrorKind::IntegerOverflow, at))
    }
    ScalarKind::U16 => {
      let v = c.read_varint32()?;
      u16::try_from(v)
        .map(ScalarVal::U16)
        .map_err(|_| ModelError::new(ModelErrorKind::IntegerOverflow, at))
    }
    ScalarKind::U32 => Ok(ScalarVal::U32(c.read_varint32()?)),
    ScalarKind::U64 => Ok(ScalarVal::U64(c.read_varint64()?)),
    ScalarKind::I8 => {
      let v = zigzag32_decode(c.read_varint32()?);
      i8::try_from(v)
        .map(ScalarVal::I8)
        .map_err(|_| ModelError::new(ModelErrorKind::IntegerOverflow, at))
    }
    ScalarKind::I16 => {
      let v = zigzag32_decode(c.read_varint32()?);
      i16::try_from(v)
        .map(ScalarVal::I16)
        .map_err(|_| ModelError::new(ModelErrorKind::IntegerOverflow, at))
    }
    ScalarKind::I32 => Ok(ScalarVal::I32(zigzag32_decode(c.read_varint32()?))),
    ScalarKind::I64 => Ok(ScalarVal::I64(zigzag64_decode(c.read_varint64()?))),
    ScalarKind::U128 => {
      let (b, _) = c.read_slice(16)?;
      Ok(ScalarVal::U128(u128::from_le_bytes(b.try_into().unwrap())))
    }
    ScalarKind::F32 => {
      let (b, _) = c.read_slice(4)?;
      Ok(ScalarVal::F32(u32::from_le_bytes(b.try_into().unwrap())))
    }
    ScalarKind::F64 => {
      let (b, _) = c.read_slice(8)?;
      Ok(ScalarVal::F64(u64::from_le_bytes(b.try_into().unwrap())))
    }
    ScalarKind::Char => {
      let v = c.read_varint32()?;
      char::from_u32(v)
        .map(ScalarVal::Char)
        .ok_or_else(|| ModelError::new(ModelErrorKind::InvalidChar, at))
    }
    ScalarKind::String => {
      let (b, start) = c.read_len_slice()?;
      let s =
        std::str::from_utf8(b).map_err(|_| ModelError::new(ModelErrorKind::InvalidUtf8, start))?;
      Ok(ScalarVal::String(s.to_owned()))
    }
    ScalarKind::Bytes => {
      let (b, _) = c.read_len_slice()?;
      Ok(ScalarVal::Bytes(b.to_vec()))
    }
    ScalarKind::Fixed128 => {
      let (b, _) = c.read_slice(16)?;
      Ok(ScalarVal::Fixed128(b.try_into().unwrap()))
    }
    ScalarKind::Fixed256 => {
      let (b, _) = c.read_slice(32)?;
      Ok(ScalarVal::Fixed256(b.try_into().unwrap()))
    }
    ScalarKind::FixedU64 => {
      let (b, _) = c.read_slice(8)?;
      Ok(ScalarVal::FixedU64(u64::from_le_bytes(
        b.try_into().unwrap(),
      )))
    }
    ScalarKind::ClosedEnumU32(allowed) => {
      let v = c.read_varint32()?;
      if allowed.contains(&v) {
        Ok(ScalarVal::EnumU32(v))
      } else {
        Err(ModelError::new(ModelErrorKind::UnknownEnumValue, at))
      }
    }
    ScalarKind::OpenEnumI8 => {
      let v = zigzag32_decode(c.read_varint32()?);
      i8::try_from(v)
        .map(ScalarVal::EnumI8)
        .map_err(|_| ModelError::new(ModelErrorKind::IntegerOverflow, at))
    }
  }
}

fn decode_scalar_packed(
  kind: ScalarKind,
  packed_varint: bool,
  c: &mut Cursor<'_>,
) -> Result<ScalarVal, ModelError> {
  if packed_varint {
    return decode_scalar_singular(kind, c);
  }
  let at = c.abs();
  match kind {
    ScalarKind::Bool => match c.read_byte()? {
      0 => Ok(ScalarVal::Bool(false)),
      1 => Ok(ScalarVal::Bool(true)),
      _ => Err(ModelError::new(ModelErrorKind::InvalidBool, at)),
    },
    ScalarKind::U8 => Ok(ScalarVal::U8(c.read_byte()?)),
    ScalarKind::U16 => {
      let (b, _) = c.read_slice(2)?;
      Ok(ScalarVal::U16(u16::from_le_bytes(b.try_into().unwrap())))
    }
    ScalarKind::U32 => {
      let (b, _) = c.read_slice(4)?;
      Ok(ScalarVal::U32(u32::from_le_bytes(b.try_into().unwrap())))
    }
    ScalarKind::U64 => {
      let (b, _) = c.read_slice(8)?;
      Ok(ScalarVal::U64(u64::from_le_bytes(b.try_into().unwrap())))
    }
    ScalarKind::I8 => Ok(ScalarVal::I8(c.read_byte()? as i8)),
    ScalarKind::I16 => {
      let (b, _) = c.read_slice(2)?;
      Ok(ScalarVal::I16(i16::from_le_bytes(b.try_into().unwrap())))
    }
    ScalarKind::I32 => {
      let (b, _) = c.read_slice(4)?;
      Ok(ScalarVal::I32(i32::from_le_bytes(b.try_into().unwrap())))
    }
    ScalarKind::I64 => {
      let (b, _) = c.read_slice(8)?;
      Ok(ScalarVal::I64(i64::from_le_bytes(b.try_into().unwrap())))
    }
    _ => decode_scalar_singular(kind, c),
  }
}

// ---------------------------------------------------------------------------
// Value / Container / Message / Union / Interface Encoding
// ---------------------------------------------------------------------------

fn write_id(tag: u32, wt: WireType, out: &mut Vec<u8>) {
  encode_varint32((tag << 3) | (wt as u32), out);
}

fn write_len_prefixed(body: &[u8], out: &mut Vec<u8>) {
  encode_varint32(u32::try_from(body.len()).expect("len fits u32"), out);
  out.extend_from_slice(body);
}

fn encode_null_slot(ty: &TypeSpec, packed_varint: bool, out: &mut Vec<u8>) {
  match ty.packed_fixed_width(packed_varint) {
    Some(w) => out.extend(std::iter::repeat_n(0u8, w)),
    None => out.push(0x00),
  }
}

fn encode_bitmap(present: &[bool], out: &mut Vec<u8>) {
  let bytes = present.len().div_ceil(8);
  let start = out.len();
  out.resize(start + bytes, 0);
  for (i, &p) in present.iter().enumerate() {
    if p {
      out[start + (i / 8)] |= 1 << (i % 8);
    }
  }
}

/// Encodes a value in packed element form (for inside a packed list, set, or map column).
fn encode_packed_element(
  reg: &SchemaRegistry,
  ty: &TypeSpec,
  val: &ModelVal,
  packed_varint: bool,
  opts: EncodeOpts,
  out: &mut Vec<u8>,
) {
  match (ty, val) {
    (TypeSpec::Scalar(k), ModelVal::Scalar(v)) => {
      encode_scalar_packed(*k, v, packed_varint, out);
    }
    (TypeSpec::Message(sid), ModelVal::Message(m)) => {
      let body = encode_msg_with_opts(reg, *sid, m, opts);
      write_len_prefixed(&body, out);
    }
    (TypeSpec::Union(uid), ModelVal::Union { member, body }) => {
      let buf = encode_union_body(reg, *uid, *member, body, opts);
      write_len_prefixed(&buf, out);
    }
    (TypeSpec::Interface(iid), ModelVal::Interface { type_id, body }) => {
      let buf = encode_interface_body(reg, *iid, *type_id, body, opts);
      write_len_prefixed(&buf, out);
    }
    (TypeSpec::List { .. } | TypeSpec::Set { .. } | TypeSpec::Map { .. }, _) => {
      let buf = encode_packed_container_body(reg, ty, val, opts);
      write_len_prefixed(&buf, out);
    }
    _ => panic!("packed element type/value mismatch: {ty:?} vs {val:?}"),
  }
}

/// Encodes the body inside `total_length` of a packed list, set, or map.
fn encode_packed_container_body(
  reg: &SchemaRegistry,
  ty: &TypeSpec,
  val: &ModelVal,
  opts: EncodeOpts,
) -> Vec<u8> {
  let mut body = Vec::new();
  match (ty, val) {
    (
      TypeSpec::List {
        elem,
        elem_nullable,
        packed_varint,
      },
      ModelVal::List(items),
    ) => {
      let count = u32::try_from(items.len()).expect("count fits u32");
      if !*elem_nullable {
        encode_varint32(count, &mut body);
        for item in items {
          let v = item.as_ref().expect("non-nullable list element");
          encode_packed_element(reg, elem, v, *packed_varint, opts, &mut body);
        }
      } else {
        let has_nulls = items.iter().any(Option::is_none);
        let header = (u64::from(count) << 1) | u64::from(has_nulls);
        encode_varint64(header, &mut body);
        if has_nulls {
          let bits: Vec<bool> = items.iter().map(Option::is_some).collect();
          encode_bitmap(&bits, &mut body);
        }
        for item in items {
          match item {
            Some(v) => encode_packed_element(reg, elem, v, *packed_varint, opts, &mut body),
            None => encode_null_slot(elem, *packed_varint, &mut body),
          }
        }
      }
    }
    (
      TypeSpec::Set {
        elem,
        packed_varint,
      },
      ModelVal::Set(items),
    ) => {
      let count = u32::try_from(items.len()).expect("count fits u32");
      encode_varint32(count, &mut body);
      for item in items {
        encode_scalar_packed(*elem, item, *packed_varint, &mut body);
      }
    }
    (
      TypeSpec::Map {
        key,
        val: val_ty,
        val_nullable,
      },
      ModelVal::Map(entries),
    ) => {
      let count = u32::try_from(entries.len()).expect("count fits u32");
      if !*val_nullable {
        encode_varint32(count, &mut body);
        for (k, _) in entries {
          encode_scalar_packed(*key, k, false, &mut body);
        }
        for (_, v) in entries {
          let v = v.as_ref().expect("non-nullable map value");
          encode_packed_element(reg, val_ty, v, false, opts, &mut body);
        }
      } else {
        let has_nulls = entries.iter().any(|(_, v)| v.is_none());
        let header = (u64::from(count) << 1) | u64::from(has_nulls);
        encode_varint64(header, &mut body);
        for (k, _) in entries {
          encode_scalar_packed(*key, k, false, &mut body);
        }
        if has_nulls {
          let bits: Vec<bool> = entries.iter().map(|(_, v)| v.is_some()).collect();
          encode_bitmap(&bits, &mut body);
        }
        for (_, v) in entries {
          match v {
            Some(v) => encode_packed_element(reg, val_ty, v, false, opts, &mut body),
            None => encode_null_slot(val_ty, false, &mut body),
          }
        }
      }
    }
    _ => panic!("container type/value mismatch: {ty:?} vs {val:?}"),
  }
  body
}

/// Encodes a singular value payload (after its record identifier).
fn encode_singular_payload(
  reg: &SchemaRegistry,
  ty: &TypeSpec,
  val: &ModelVal,
  opts: EncodeOpts,
  out: &mut Vec<u8>,
) {
  match (ty, val) {
    (TypeSpec::Scalar(k), ModelVal::Scalar(v)) => encode_scalar_singular(*k, v, out),
    (TypeSpec::Message(sid), ModelVal::Message(m)) => {
      let body = encode_msg_with_opts(reg, *sid, m, opts);
      write_len_prefixed(&body, out);
    }
    (TypeSpec::Union(uid), ModelVal::Union { member, body }) => {
      let buf = encode_union_body(reg, *uid, *member, body, opts);
      write_len_prefixed(&buf, out);
    }
    (TypeSpec::Interface(iid), ModelVal::Interface { type_id, body }) => {
      let buf = encode_interface_body(reg, *iid, *type_id, body, opts);
      write_len_prefixed(&buf, out);
    }
    (TypeSpec::List { .. } | TypeSpec::Set { .. } | TypeSpec::Map { .. }, _) => {
      let buf = encode_packed_container_body(reg, ty, val, opts);
      write_len_prefixed(&buf, out);
    }
    _ => panic!("singular payload type/value mismatch: {ty:?} vs {val:?}"),
  }
}

/// Produces individual wire records for a single field.
fn encode_field_records(
  reg: &SchemaRegistry,
  field: &FieldSpec,
  val: &FieldVal,
  opts: EncodeOpts,
) -> Vec<Vec<u8>> {
  match val {
    FieldVal::Absent => Vec::new(),
    FieldVal::Null => {
      let mut rec = Vec::new();
      write_id(field.tag, WireType::Extended, &mut rec);
      encode_varint32(EXT_NULL, &mut rec);
      rec.push(0x00);
      vec![rec]
    }
    FieldVal::Value(v) => {
      let use_stream = match field.delivery {
        Delivery::PackedOnly => false,
        Delivery::Packed => opts.force_stream.unwrap_or(false),
        Delivery::Stream => opts.force_stream.unwrap_or(true),
      };
      if !field.ty.is_container() || !use_stream {
        let mut rec = Vec::new();
        write_id(field.tag, field.ty.singular_wire_type(), &mut rec);
        encode_singular_payload(reg, &field.ty, v, opts, &mut rec);
        return vec![rec];
      }
      // Stream encoding; empty container is always packed (`01 00`).
      match (&field.ty, v) {
        (TypeSpec::List { elem, .. }, ModelVal::List(items)) => {
          if items.is_empty() {
            let mut rec = Vec::new();
            write_id(field.tag, WireType::Packed, &mut rec);
            rec.extend_from_slice(&[0x01, 0x00]);
            return vec![rec];
          }
          let elem_wt = field.ty.stream_element_wire_type().unwrap();
          items
            .iter()
            .map(|item| {
              let mut rec = Vec::new();
              match item {
                Some(ev) => {
                  write_id(field.tag, elem_wt, &mut rec);
                  encode_singular_payload(reg, elem, ev, opts, &mut rec);
                }
                None => {
                  write_id(field.tag, WireType::Extended, &mut rec);
                  encode_varint32(EXT_NULL_ELEMENT, &mut rec);
                  rec.push(0x00);
                }
              }
              rec
            })
            .collect()
        }
        (TypeSpec::Set { elem, .. }, ModelVal::Set(items)) => {
          if items.is_empty() {
            let mut rec = Vec::new();
            write_id(field.tag, WireType::Packed, &mut rec);
            rec.extend_from_slice(&[0x01, 0x00]);
            return vec![rec];
          }
          let elem_wt = elem.singular_wire_type();
          items
            .iter()
            .map(|item| {
              let mut rec = Vec::new();
              write_id(field.tag, elem_wt, &mut rec);
              encode_scalar_singular(*elem, item, &mut rec);
              rec
            })
            .collect()
        }
        (TypeSpec::Map { key, val: vty, .. }, ModelVal::Map(entries)) => {
          if entries.is_empty() {
            let mut rec = Vec::new();
            write_id(field.tag, WireType::Packed, &mut rec);
            rec.extend_from_slice(&[0x01, 0x00]);
            return vec![rec];
          }
          entries
            .iter()
            .map(|(k, mv)| {
              let mut entry = Vec::new();
              write_id(1, key.singular_wire_type(), &mut entry);
              encode_scalar_singular(*key, k, &mut entry);
              if let Some(ev) = mv {
                // In map stream entries, a container value uses wire type Packed (3).
                write_id(2, vty.singular_wire_type(), &mut entry);
                encode_singular_payload(reg, vty, ev, opts, &mut entry);
              }
              let mut rec = Vec::new();
              write_id(field.tag, WireType::LengthDelimited, &mut rec);
              write_len_prefixed(&entry, &mut rec);
              rec
            })
            .collect()
        }
        _ => panic!("stream type/value mismatch: {:?} vs {v:?}", field.ty),
      }
    }
  }
}

pub fn encode_msg(reg: &SchemaRegistry, schema_id: SchemaId, msg: &ModelMsg) -> Vec<u8> {
  encode_msg_with_opts(reg, schema_id, msg, EncodeOpts::default())
}

pub fn encode_msg_with_opts(
  reg: &SchemaRegistry,
  schema_id: SchemaId,
  msg: &ModelMsg,
  opts: EncodeOpts,
) -> Vec<u8> {
  let schema = reg.message(schema_id);
  let mut fields: Vec<&FieldSpec> = schema.fields.iter().collect();
  if opts.reverse_fields {
    fields.reverse();
  }
  let mut streams: Vec<Vec<Vec<u8>>> = fields
    .into_iter()
    .map(|f| {
      let fv = msg.get(&f.tag).unwrap_or(&FieldVal::Absent);
      encode_field_records(reg, f, fv, opts)
    })
    .filter(|recs| !recs.is_empty())
    .collect();

  let mut out = Vec::new();
  if opts.interleave_streams {
    let mut round = 0usize;
    loop {
      let mut any = false;
      for recs in &streams {
        if let Some(r) = recs.get(round) {
          out.extend_from_slice(r);
          any = true;
        }
      }
      if !any {
        break;
      }
      round += 1;
    }
  } else {
    for recs in streams.drain(..) {
      for r in recs {
        out.extend_from_slice(&r);
      }
    }
  }
  out
}

pub fn encode_union_body(
  reg: &SchemaRegistry,
  uid: UnionId,
  member: u32,
  body: &UnionBody,
  opts: EncodeOpts,
) -> Vec<u8> {
  let mut out = Vec::new();
  encode_varint32(member, &mut out);
  match body {
    UnionBody::Known(m) => {
      let (_, sid) = reg
        .union(uid)
        .member_by_number(member)
        .expect("known union member");
      out.extend_from_slice(&encode_msg_with_opts(reg, sid, m, opts));
    }
    UnionBody::Unknown(raw) => out.extend_from_slice(raw),
  }
  out
}

pub fn encode_interface_body(
  reg: &SchemaRegistry,
  iid: InterfaceId,
  type_id: u32,
  body: &InterfaceBody,
  opts: EncodeOpts,
) -> Vec<u8> {
  let mut out = Vec::new();
  encode_varint32(type_id, &mut out);
  match body {
    InterfaceBody::Known(m) => {
      let sid = reg
        .interface(iid)
        .type_by_id(type_id)
        .expect("known interface type");
      out.extend_from_slice(&encode_msg_with_opts(reg, sid, m, opts));
    }
    InterfaceBody::Unknown { raw_body, .. } => out.extend_from_slice(raw_body),
  }
  out
}

// ---------------------------------------------------------------------------
// Selectors: arbitrary-width BitRow, ModelSel, encode, decode, and unknown report
// ---------------------------------------------------------------------------

/// Arbitrary-length bit set stored in little-endian bytes, trimmed of trailing zero bytes.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct BitRow {
  bytes: Vec<u8>,
}

impl BitRow {
  pub fn zero() -> Self {
    Self { bytes: Vec::new() }
  }

  pub fn from_u64(mut v: u64) -> Self {
    let mut bytes = Vec::new();
    while v != 0 {
      bytes.push((v & 0xff) as u8);
      v >>= 8;
    }
    Self { bytes }
  }

  pub fn is_zero(&self) -> bool {
    self.bytes.is_empty()
  }

  pub fn is_one(&self) -> bool {
    self.bytes.as_slice() == [1]
  }

  fn trim(&mut self) {
    while self.bytes.last() == Some(&0) {
      self.bytes.pop();
    }
  }

  pub fn bit(&self, idx: usize) -> bool {
    let byte = idx / 8;
    let bit = idx % 8;
    self.bytes.get(byte).is_some_and(|&b| ((b >> bit) & 1) != 0)
  }

  pub fn set_bit(&mut self, idx: usize) {
    let byte = idx / 8;
    let bit = idx % 8;
    if byte >= self.bytes.len() {
      self.bytes.resize(byte + 1, 0);
    }
    self.bytes[byte] |= 1 << bit;
  }

  pub fn highest_bit(&self) -> Option<usize> {
    let last = *self.bytes.last()?;
    let idx = (self.bytes.len() - 1) * 8 + (7 - last.leading_zeros() as usize);
    Some(idx)
  }

  pub fn iter_set_bits(&self) -> Vec<usize> {
    let mut out = Vec::new();
    for (byte_idx, &b) in self.bytes.iter().enumerate() {
      if b == 0 {
        continue;
      }
      for bit in 0..8 {
        if (b & (1 << bit)) != 0 {
          out.push(byte_idx * 8 + bit);
        }
      }
    }
    out
  }

  pub fn shl(&self, shift: usize) -> Self {
    if self.is_zero() {
      return Self::zero();
    }
    let mut res = Self::zero();
    for b in self.iter_set_bits() {
      res.set_bit(b + shift);
    }
    res
  }

  pub fn shr(&self, shift: usize) -> Self {
    let mut res = Self::zero();
    for b in self.iter_set_bits() {
      if b >= shift {
        res.set_bit(b - shift);
      }
    }
    res
  }

  pub fn to_u32(&self) -> Option<u32> {
    if self.bytes.len() > 4 {
      return None;
    }
    let mut arr = [0u8; 4];
    arr[..self.bytes.len()].copy_from_slice(&self.bytes);
    Some(u32::from_le_bytes(arr))
  }

  pub fn encode(&self, out: &mut Vec<u8>) {
    let Some(hi) = self.highest_bit() else {
      out.push(0x00);
      return;
    };
    let groups = (hi / 7) + 1;
    for g in 0..groups {
      let mut byte = 0u8;
      for bit in 0..7 {
        if self.bit(g * 7 + bit) {
          byte |= 1 << bit;
        }
      }
      if g + 1 < groups {
        byte |= 0x80;
      }
      out.push(byte);
    }
  }

  fn decode(c: &mut Cursor<'_>) -> Result<Self, ModelError> {
    let start = c.abs();
    let mut row = Self::zero();
    let mut group = 0usize;
    loop {
      let b = c.read_byte()?;
      let payload = b & 0x7f;
      for bit in 0..7 {
        if (payload & (1 << bit)) != 0 {
          row.set_bit(group * 7 + bit);
        }
      }
      if (b & 0x80) == 0 {
        if group > 0 && b == 0 {
          return Err(ModelError::new(ModelErrorKind::OverlongVarint, start));
        }
        row.trim();
        return Ok(row);
      }
      group += 1;
    }
  }
}

/// Wire selector tree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModelSel {
  None,
  All,
  /// Map from place index to sub-selector (`All` means whole; any other value must be neither
  /// `None` nor `All`).
  Places(BTreeMap<usize, ModelSel>),
  /// Interface by-type selector.
  ByType {
    default: Box<ModelSel>,
    overrides: BTreeMap<u32, ModelSel>,
  },
}

impl ModelSel {
  pub fn is_none(&self) -> bool {
    matches!(self, Self::None)
  }

  pub fn is_all(&self) -> bool {
    matches!(self, Self::All)
  }

  /// Encodes a selector directly in bit-row wire form without eliding overrides.
  pub fn encode_raw(&self, out: &mut Vec<u8>) {
    match self {
      Self::None => out.push(0x00),
      Self::All => out.push(0x01),
      Self::Places(map) => {
        if map.is_empty() {
          out.push(0x00);
          return;
        }
        let mut p = BitRow::zero();
        let mut sub_mask = BitRow::zero();
        let mut subs: Vec<&ModelSel> = Vec::new();
        for (idx, (&place, sub)) in map.iter().enumerate() {
          p.set_bit(place);
          if !sub.is_all() {
            sub_mask.set_bit(idx);
            subs.push(sub);
          }
        }
        if subs.is_empty() {
          // 2p
          let x = p.shl(1);
          x.encode(out);
        } else {
          // 4p + 1
          let mut x = p.shl(2);
          x.set_bit(0);
          x.encode(out);
          sub_mask.encode(out);
          for s in subs {
            s.encode_raw(out);
          }
        }
      }
      Self::ByType { default, overrides } => {
        if overrides.is_empty() {
          default.encode_raw(out);
          return;
        }
        // 4n + 3
        let n = u64::try_from(overrides.len()).expect("n fits u64");
        let mut x = BitRow::from_u64(n).shl(2);
        x.set_bit(0);
        x.set_bit(1);
        x.encode(out);
        let mut prev: u32 = 0;
        for &tid in overrides.keys() {
          let delta = tid - prev;
          encode_varint32(delta, out);
          prev = tid;
        }
        default.encode_raw(out);
        for s in overrides.values() {
          s.encode_raw(out);
        }
      }
    }
  }

  /// Canonical wire encoding (elides `ByType` overrides that equal `default` for known types).
  pub fn encode(&self) -> Vec<u8> {
    let mut out = Vec::new();
    self.encode_raw(&mut out);
    out
  }
}

/// Target schema against which a selector is decoded and split into `(known, report)`.
#[derive(Debug, Clone, Copy)]
pub enum SelTarget {
  Message(SchemaId),
  Union(UnionId),
  Interface(InterfaceId),
  Leaf,
  Unknown,
}

impl SelTarget {
  pub fn from_type(ty: &TypeSpec) -> Self {
    match ty {
      TypeSpec::Scalar(_) | TypeSpec::Set { .. } => Self::Leaf,
      TypeSpec::List { elem, .. } => Self::from_type(elem),
      TypeSpec::Map { val, .. } => Self::from_type(val),
      TypeSpec::Message(id) => Self::Message(*id),
      TypeSpec::Union(id) => Self::Union(*id),
      TypeSpec::Interface(id) => Self::Interface(*id),
    }
  }
}

/// Decodes a wire selector, returning `(known_selector, unknown_report_selector)`.
pub fn decode_sel(
  reg: &SchemaRegistry,
  target: SelTarget,
  input: &[u8],
  max_depth: usize,
) -> Result<(ModelSel, ModelSel), ModelError> {
  let mut c = Cursor::new(input, 0);
  let res = decode_sel_inner(reg, target, &mut c, 0, max_depth, false)?;
  if !c.is_empty() {
    return Err(ModelError::new(ModelErrorKind::InvalidSelector, c.abs()));
  }
  Ok(res)
}

fn decode_sel_inner(
  reg: &SchemaRegistry,
  target: SelTarget,
  c: &mut Cursor<'_>,
  depth: usize,
  max_depth: usize,
  in_by_type: bool,
) -> Result<(ModelSel, ModelSel), ModelError> {
  let head_at = c.abs();
  let x = BitRow::decode(c)?;

  if x.is_zero() {
    return Ok((ModelSel::None, ModelSel::None));
  }
  if x.is_one() {
    if matches!(target, SelTarget::Unknown) {
      return Ok((ModelSel::None, ModelSel::All));
    }
    return Ok((ModelSel::All, ModelSel::None));
  }

  let low2 = (u8::from(x.bit(1)) << 1) | u8::from(x.bit(0));
  match low2 {
    0 | 2 => {
      // 2p: places whole
      let places = x.shr(1).iter_set_bits();
      let mut known = BTreeMap::new();
      let mut report = BTreeMap::new();
      for place in places {
        match child_target(reg, target, place) {
          Some(_) => {
            known.insert(place, ModelSel::All);
          }
          None => {
            report.insert(place, ModelSel::All);
          }
        }
      }
      Ok((places_or_none(known), places_or_none(report)))
    }
    1 => {
      // 4p + 1: places with sub-selectors
      let places = x.shr(2).iter_set_bits();
      let mask_at = c.abs();
      let sub_mask = BitRow::decode(c)?;
      if sub_mask.is_zero() {
        return Err(ModelError::new(ModelErrorKind::InvalidSelector, mask_at));
      }
      if let Some(hi) = sub_mask.highest_bit()
        && hi >= places.len()
      {
        return Err(ModelError::new(ModelErrorKind::InvalidSelector, mask_at));
      }
      let mut known = BTreeMap::new();
      let mut report = BTreeMap::new();
      for (idx, place) in places.into_iter().enumerate() {
        let child = child_target(reg, target, place);
        if !sub_mask.bit(idx) {
          match child {
            Some(_) => {
              known.insert(place, ModelSel::All);
            }
            None => {
              report.insert(place, ModelSel::All);
            }
          }
          continue;
        }
        let sub_at = c.abs();
        if matches!(child, Some(SelTarget::Leaf)) {
          return Err(ModelError::new(ModelErrorKind::InvalidSelector, sub_at));
        }
        if depth + 1 > max_depth {
          return Err(ModelError::new(ModelErrorKind::DepthLimit, sub_at));
        }
        let sub_target = child.unwrap_or(SelTarget::Unknown);
        let (ck, cr) = decode_sel_inner(reg, sub_target, c, depth + 1, max_depth, false)?;
        // A field's own selector cannot be Nothing or Everything.
        let orig_is_none_or_all = match child {
          Some(_) => (ck.is_none() && cr.is_none()) || (ck.is_all() && cr.is_none()),
          None => cr.is_none() || cr.is_all(),
        };
        if orig_is_none_or_all {
          return Err(ModelError::new(ModelErrorKind::InvalidSelector, sub_at));
        }
        if child.is_some() {
          if !ck.is_none() {
            known.insert(place, ck);
          }
          if !cr.is_none() {
            report.insert(place, cr);
          }
        } else {
          report.insert(place, cr);
        }
      }
      Ok((places_or_none(known), places_or_none(report)))
    }
    3 => {
      // 4n + 3: interface by-type
      if in_by_type {
        return Err(ModelError::new(ModelErrorKind::InvalidSelector, head_at));
      }
      let iface = match target {
        SelTarget::Interface(iid) => Some(reg.interface(iid)),
        SelTarget::Unknown => None,
        SelTarget::Message(_) | SelTarget::Union(_) | SelTarget::Leaf => {
          return Err(ModelError::new(ModelErrorKind::InvalidSelector, head_at));
        }
      };
      let n_row = x.shr(2);
      if n_row.is_zero() {
        return Err(ModelError::new(ModelErrorKind::InvalidSelector, head_at));
      }
      let n = n_row
        .to_u32()
        .ok_or_else(|| ModelError::new(ModelErrorKind::IntegerOverflow, head_at))?;
      let n_usize = usize::try_from(n)
        .map_err(|_| ModelError::new(ModelErrorKind::IntegerOverflow, head_at))?;
      // Each type requires at least 1 byte for its delta and 1 byte for its selector, plus 1 byte
      // for default, so refuse impossible counts before allocating.
      if n_usize.saturating_mul(2).saturating_add(1) > c.remaining() {
        // Still walk deltas to produce the exact first error (e.g. delta 0 or overflow or EOF).
      }
      let mut ids = Vec::with_capacity(n_usize.min(c.remaining()));
      let mut cur_id: u32 = 0;
      for _ in 0..n_usize {
        let d_at = c.abs();
        let delta = c.read_varint32()?;
        if delta == 0 {
          return Err(ModelError::new(ModelErrorKind::InvalidSelector, d_at));
        }
        cur_id = cur_id
          .checked_add(delta)
          .ok_or_else(|| ModelError::new(ModelErrorKind::IntegerOverflow, d_at))?;
        ids.push(cur_id);
      }
      let def_target = match iface {
        Some(i) => SelTarget::Message(i.common),
        None => SelTarget::Unknown,
      };
      let def_at = c.abs();
      let (def_k, def_r) = decode_sel_inner(reg, def_target, c, depth, max_depth, true)?;
      let def_was_none = def_k.is_none() && def_r.is_none();
      let def_was_all = match iface {
        Some(_) => def_k.is_all() && def_r.is_none(),
        None => def_r.is_all(),
      };

      let mut known_ov = BTreeMap::new();
      let mut report_ov = BTreeMap::new();
      let mut any_unknown_ov = false;

      for tid in ids {
        let ov_at = c.abs();
        let concrete = iface.and_then(|i| i.type_by_id(tid));
        let ov_target = match concrete {
          Some(sid) => SelTarget::Message(sid),
          None => SelTarget::Unknown,
        };
        let (ok_sel, or_sel) = decode_sel_inner(reg, ov_target, c, depth, max_depth, true)?;
        let ov_was_none = ok_sel.is_none() && or_sel.is_none();
        let ov_was_all = match concrete {
          Some(_) => ok_sel.is_all() && or_sel.is_none(),
          None => or_sel.is_all(),
        };
        if (def_was_none && ov_was_none) || (def_was_all && ov_was_all) {
          return Err(ModelError::new(ModelErrorKind::InvalidSelector, ov_at));
        }
        let _ = def_at;
        if iface.is_some() {
          match concrete {
            Some(_) => {
              known_ov.insert(tid, ok_sel);
              if !or_sel.is_none() {
                any_unknown_ov = true;
              }
              report_ov.insert(tid, or_sel);
            }
            None => {
              // Unknown concrete type: `All` (`01`) is retained as-is with no unknown report,
              // whereas `None` or any place-based selector keeps `None` and reports non-empty
              // places.
              if or_sel.is_all() {
                known_ov.insert(tid, ModelSel::All);
                report_ov.insert(tid, ModelSel::None);
              } else {
                known_ov.insert(tid, ModelSel::None);
                if !or_sel.is_none() {
                  any_unknown_ov = true;
                }
                report_ov.insert(tid, or_sel);
              }
            }
          }
        } else {
          report_ov.insert(tid, or_sel);
        }
      }

      if iface.is_none() {
        return Ok((
          ModelSel::None,
          ModelSel::ByType {
            default: Box::new(def_r),
            overrides: report_ov,
          },
        ));
      }

      // Normalize known by-type selector: elide overrides that equal `def_k` for known types
      // (and for unknown types if `def_k` is `None`, since `tid -> None` equals default).
      let iface = iface.unwrap();
      known_ov.retain(|&tid, ov| {
        if let Some(sid) = iface.type_by_id(tid) {
          !equivalent_common_and_concrete(reg, iface.common, sid, &def_k, ov)
        } else {
          // Unknown type retains `None` iff `def_k` is not `None`, and `All` iff `def_k` is not `All`.
          !(ov.is_none() && def_k.is_none()) && !(ov.is_all() && def_k.is_all())
        }
      });
      let known_sel = if known_ov.is_empty() {
        def_k
      } else {
        ModelSel::ByType {
          default: Box::new(def_k),
          overrides: known_ov,
        }
      };

      // Omit a type from the report only when both `def_r` and its `or_sel` are `None`.
      let report_sel = if def_r.is_none() && !any_unknown_ov {
        ModelSel::None
      } else if def_r.is_none() {
        report_ov.retain(|_, v| !v.is_none());
        ModelSel::ByType {
          default: Box::new(ModelSel::None),
          overrides: report_ov,
        }
      } else {
        ModelSel::ByType {
          default: Box::new(def_r),
          overrides: report_ov,
        }
      };

      Ok((known_sel, report_sel))
    }
    _ => unreachable!(),
  }
}

fn places_or_none(map: BTreeMap<usize, ModelSel>) -> ModelSel {
  if map.is_empty() {
    ModelSel::None
  } else {
    ModelSel::Places(map)
  }
}

fn child_target(reg: &SchemaRegistry, target: SelTarget, place: usize) -> Option<SelTarget> {
  match target {
    SelTarget::Message(sid) => reg
      .message(sid)
      .field_by_place(place)
      .map(|f| SelTarget::from_type(&f.ty)),
    SelTarget::Union(uid) => reg
      .union(uid)
      .member_by_place(place)
      .map(|(_, sid)| SelTarget::Message(sid)),
    SelTarget::Interface(iid) => {
      let common = reg.interface(iid).common;
      reg
        .message(common)
        .field_by_place(place)
        .map(|f| SelTarget::from_type(&f.ty))
    }
    SelTarget::Leaf | SelTarget::Unknown => None,
  }
}

/// Checks whether a concrete type's selector selects the exact same set of fields (by tag) as the
/// interface's default selector over common fields.
fn equivalent_common_and_concrete(
  reg: &SchemaRegistry,
  common_id: SchemaId,
  concrete_id: SchemaId,
  def_sel: &ModelSel,
  type_sel: &ModelSel,
) -> bool {
  match (def_sel, type_sel) {
    (ModelSel::None, ModelSel::None) | (ModelSel::All, ModelSel::All) => true,
    (ModelSel::Places(dm), ModelSel::Places(tm)) => {
      let common = reg.message(common_id);
      let concrete = reg.message(concrete_id);
      // Map each place to its field tag and sub-selector and compare.
      let mut d_tags: BTreeMap<u32, &ModelSel> = BTreeMap::new();
      for (&p, s) in dm {
        if let Some(f) = common.field_by_place(p) {
          d_tags.insert(f.tag, s);
        } else {
          return false;
        }
      }
      let mut t_tags: BTreeMap<u32, &ModelSel> = BTreeMap::new();
      for (&p, s) in tm {
        if let Some(f) = concrete.field_by_place(p) {
          t_tags.insert(f.tag, s);
        } else {
          return false;
        }
      }
      d_tags == t_tags
    }
    _ => false,
  }
}

/// Looks up what `sel` wants for `place`.
fn sel_for_place(sel: &ModelSel, place: usize) -> Option<&ModelSel> {
  match sel {
    ModelSel::None => None,
    ModelSel::All => Some(&ModelSel::All),
    ModelSel::Places(map) => map.get(&place),
    ModelSel::ByType { .. } => unreachable!("ByType applies only to interfaces"),
  }
}

// ---------------------------------------------------------------------------
// Value / Container / Message / Union / Interface Decoding
// ---------------------------------------------------------------------------

fn check_null_slot(
  ty: &TypeSpec,
  packed_varint: bool,
  c: &mut Cursor<'_>,
) -> Result<(), ModelError> {
  let width = ty.packed_fixed_width(packed_varint).unwrap_or(1);
  let (slot, start) = c.read_slice(width)?;
  for (i, &b) in slot.iter().enumerate() {
    if b != 0 {
      return Err(ModelError::new(ModelErrorKind::NonZeroNullSlot, start + i));
    }
  }
  Ok(())
}

fn decode_bitmap(count: usize, c: &mut Cursor<'_>) -> Result<Vec<bool>, ModelError> {
  let bm_len = count.div_ceil(8);
  let (bm, bm_start) = c.read_slice(bm_len)?;
  let rem = count % 8;
  if rem != 0 {
    let pad_mask = !((1u8 << rem) - 1);
    if (bm[bm_len - 1] & pad_mask) != 0 {
      return Err(ModelError::new(
        ModelErrorKind::NonZeroBitmapPadding,
        bm_start + bm_len - 1,
      ));
    }
  }
  let mut present = Vec::with_capacity(count);
  let mut any_null = false;
  for i in 0..count {
    let bit = ((bm[i / 8] >> (i % 8)) & 1) != 0;
    if !bit {
      any_null = true;
    }
    present.push(bit);
  }
  if !any_null {
    return Err(ModelError::new(ModelErrorKind::NoNullInBitmap, bm_start));
  }
  Ok(present)
}

fn decode_packed_header(
  nullable: bool,
  c: &mut Cursor<'_>,
) -> Result<(usize, bool, usize), ModelError> {
  let at = c.abs();
  if !nullable {
    let count = c.read_varint32()?;
    let count =
      usize::try_from(count).map_err(|_| ModelError::new(ModelErrorKind::LengthMismatch, at))?;
    Ok((count, false, at))
  } else {
    let header = c.read_varint64()?;
    if header >= (1u64 << 33) {
      return Err(ModelError::new(ModelErrorKind::IntegerOverflow, at));
    }
    let has_nulls = (header & 1) != 0;
    let count = (header >> 1) as u32;
    if has_nulls && count == 0 {
      return Err(ModelError::new(ModelErrorKind::NullsInEmptyContainer, at));
    }
    let count =
      usize::try_from(count).map_err(|_| ModelError::new(ModelErrorKind::LengthMismatch, at))?;
    Ok((count, has_nulls, at))
  }
}

fn decode_packed_element(
  reg: &SchemaRegistry,
  ty: &TypeSpec,
  packed_varint: bool,
  sel: Option<&ModelSel>,
  c: &mut Cursor<'_>,
  depth: usize,
  opts: DecodeOpts,
) -> Result<ModelVal, ModelError> {
  match ty {
    TypeSpec::Scalar(k) => Ok(ModelVal::Scalar(decode_scalar_packed(
      *k,
      packed_varint,
      c,
    )?)),
    TypeSpec::Message(sid) => {
      let at = c.abs();
      if depth + 1 > opts.max_depth {
        return Err(ModelError::new(ModelErrorKind::DepthLimit, at));
      }
      let (body, start) = c.read_len_slice()?;
      let mut sub = Cursor::new(body, start);
      let msg = match sel {
        Some(s) => decode_partial_msg_inner(reg, *sid, s, &mut sub, depth + 1, opts)?,
        None => decode_msg_inner(reg, *sid, None, &mut sub, depth + 1, opts)?,
      };
      Ok(ModelVal::Message(msg))
    }
    TypeSpec::Union(uid) => {
      let at = c.abs();
      if depth + 1 > opts.max_depth {
        return Err(ModelError::new(ModelErrorKind::DepthLimit, at));
      }
      let (body, start) = c.read_len_slice()?;
      let mut sub = Cursor::new(body, start);
      let (member, ub) = match sel {
        Some(s) => decode_partial_union_inner(reg, *uid, s, &mut sub, depth + 1, opts)?,
        None => decode_union_inner(reg, *uid, &mut sub, depth + 1, opts)?,
      };
      Ok(ModelVal::Union { member, body: ub })
    }
    TypeSpec::Interface(iid) => {
      let at = c.abs();
      if depth + 1 > opts.max_depth {
        return Err(ModelError::new(ModelErrorKind::DepthLimit, at));
      }
      let (body, start) = c.read_len_slice()?;
      let mut sub = Cursor::new(body, start);
      let (type_id, ib) = match sel {
        Some(s) => decode_partial_interface_inner(reg, *iid, s, &mut sub, depth + 1, opts)?,
        None => decode_interface_inner(reg, *iid, &mut sub, depth + 1, opts)?,
      };
      Ok(ModelVal::Interface { type_id, body: ib })
    }
    TypeSpec::List { .. } | TypeSpec::Set { .. } | TypeSpec::Map { .. } => {
      let (body, start) = c.read_len_slice()?;
      let mut sub = Cursor::new(body, start);
      decode_packed_container(reg, ty, sel, &mut sub, depth, opts)
    }
  }
}

fn decode_packed_container(
  reg: &SchemaRegistry,
  ty: &TypeSpec,
  sel: Option<&ModelSel>,
  c: &mut Cursor<'_>,
  depth: usize,
  opts: DecodeOpts,
) -> Result<ModelVal, ModelError> {
  match ty {
    TypeSpec::List {
      elem,
      elem_nullable,
      packed_varint,
    } => {
      let (count, has_nulls, count_at) = decode_packed_header(*elem_nullable, c)?;
      let min_elem_bytes = elem.packed_fixed_width(*packed_varint).unwrap_or(1);
      let bm_bytes = if has_nulls { count.div_ceil(8) } else { 0 };
      if count
        .checked_mul(min_elem_bytes)
        .and_then(|n| n.checked_add(bm_bytes))
        .is_none_or(|need| need > c.remaining())
      {
        return Err(ModelError::new(ModelErrorKind::LengthMismatch, count_at));
      }
      let present = if has_nulls {
        Some(decode_bitmap(count, c)?)
      } else {
        None
      };
      if let Some(w) = elem.packed_fixed_width(*packed_varint)
        && count.checked_mul(w) != Some(c.remaining())
      {
        return Err(ModelError::new(ModelErrorKind::LengthMismatch, count_at));
      }
      let mut out = Vec::with_capacity(count);
      for i in 0..count {
        let is_present = present.as_ref().is_none_or(|p| p[i]);
        if is_present {
          let v = decode_packed_element(reg, elem, *packed_varint, sel, c, depth, opts)?;
          out.push(Some(v));
        } else {
          check_null_slot(elem, *packed_varint, c)?;
          out.push(None);
        }
      }
      if !c.is_empty() {
        return Err(ModelError::new(ModelErrorKind::LengthMismatch, c.abs()));
      }
      Ok(ModelVal::List(out))
    }
    TypeSpec::Set {
      elem,
      packed_varint,
    } => {
      let (count, _, count_at) = decode_packed_header(false, c)?;
      let min_w = elem.packed_fixed_width(*packed_varint).unwrap_or(1);
      if count
        .checked_mul(min_w)
        .is_none_or(|need| need > c.remaining())
      {
        return Err(ModelError::new(ModelErrorKind::LengthMismatch, count_at));
      }
      if let Some(w) = elem.packed_fixed_width(*packed_varint)
        && count.checked_mul(w) != Some(c.remaining())
      {
        return Err(ModelError::new(ModelErrorKind::LengthMismatch, count_at));
      }
      let mut out = Vec::with_capacity(count);
      let mut seen = BTreeSet::new();
      for _ in 0..count {
        let at = c.abs();
        let v = decode_scalar_packed(*elem, *packed_varint, c)?;
        if !opts.borrowed && !seen.insert(v.clone()) {
          return Err(ModelError::new(ModelErrorKind::DuplicateElement, at));
        }
        out.push(v);
      }
      if !c.is_empty() {
        return Err(ModelError::new(ModelErrorKind::LengthMismatch, c.abs()));
      }
      if !opts.borrowed {
        out.sort();
      }
      Ok(ModelVal::Set(out))
    }
    TypeSpec::Map {
      key,
      val,
      val_nullable,
    } => {
      let (count, has_nulls, count_at) = decode_packed_header(*val_nullable, c)?;
      let min_k = key.packed_fixed_width(false).unwrap_or(1);
      let min_v = val.packed_fixed_width(false).unwrap_or(1);
      let bm_bytes = if has_nulls { count.div_ceil(8) } else { 0 };
      if count
        .checked_mul(min_k + min_v)
        .and_then(|n| n.checked_add(bm_bytes))
        .is_none_or(|need| need > c.remaining())
      {
        return Err(ModelError::new(ModelErrorKind::LengthMismatch, count_at));
      }
      let mut keys = Vec::with_capacity(count);
      let mut key_offsets = Vec::with_capacity(count);
      for _ in 0..count {
        let k_at = c.abs();
        let k = decode_scalar_packed(*key, false, c)?;
        keys.push(k);
        key_offsets.push(k_at);
      }
      let present = if has_nulls {
        Some(decode_bitmap(count, c)?)
      } else {
        None
      };
      if let Some(w) = val.packed_fixed_width(false)
        && count.checked_mul(w) != Some(c.remaining())
      {
        return Err(ModelError::new(ModelErrorKind::LengthMismatch, count_at));
      }
      let mut entries = Vec::with_capacity(count);
      let mut seen = BTreeSet::new();
      for i in 0..count {
        let is_present = present.as_ref().is_none_or(|p| p[i]);
        let mv = if is_present {
          Some(decode_packed_element(reg, val, false, sel, c, depth, opts)?)
        } else {
          check_null_slot(val, false, c)?;
          None
        };
        if !opts.borrowed && !seen.insert(keys[i].clone()) {
          return Err(ModelError::new(
            ModelErrorKind::DuplicateKey,
            key_offsets[i],
          ));
        }
        entries.push((keys[i].clone(), mv));
      }
      if !c.is_empty() {
        return Err(ModelError::new(ModelErrorKind::LengthMismatch, c.abs()));
      }
      if !opts.borrowed {
        entries.sort_by(|(a, _), (b, _)| a.cmp(b));
      }
      Ok(ModelVal::Map(entries))
    }
    _ => unreachable!("non-container in decode_packed_container"),
  }
}

fn decode_singular_payload(
  reg: &SchemaRegistry,
  ty: &TypeSpec,
  sel: Option<&ModelSel>,
  c: &mut Cursor<'_>,
  depth: usize,
  opts: DecodeOpts,
) -> Result<ModelVal, ModelError> {
  match ty {
    TypeSpec::Scalar(k) => Ok(ModelVal::Scalar(decode_scalar_singular(*k, c)?)),
    TypeSpec::Message(sid) => {
      let at = c.abs();
      if depth + 1 > opts.max_depth {
        return Err(ModelError::new(ModelErrorKind::DepthLimit, at));
      }
      let (body, start) = c.read_len_slice()?;
      let mut sub = Cursor::new(body, start);
      let msg = match sel {
        Some(s) => decode_partial_msg_inner(reg, *sid, s, &mut sub, depth + 1, opts)?,
        None => decode_msg_inner(reg, *sid, None, &mut sub, depth + 1, opts)?,
      };
      Ok(ModelVal::Message(msg))
    }
    TypeSpec::Union(uid) => {
      let at = c.abs();
      if depth + 1 > opts.max_depth {
        return Err(ModelError::new(ModelErrorKind::DepthLimit, at));
      }
      let (body, start) = c.read_len_slice()?;
      let mut sub = Cursor::new(body, start);
      let (member, ub) = match sel {
        Some(s) => decode_partial_union_inner(reg, *uid, s, &mut sub, depth + 1, opts)?,
        None => decode_union_inner(reg, *uid, &mut sub, depth + 1, opts)?,
      };
      Ok(ModelVal::Union { member, body: ub })
    }
    TypeSpec::Interface(iid) => {
      let at = c.abs();
      if depth + 1 > opts.max_depth {
        return Err(ModelError::new(ModelErrorKind::DepthLimit, at));
      }
      let (body, start) = c.read_len_slice()?;
      let mut sub = Cursor::new(body, start);
      let (type_id, ib) = match sel {
        Some(s) => decode_partial_interface_inner(reg, *iid, s, &mut sub, depth + 1, opts)?,
        None => decode_interface_inner(reg, *iid, &mut sub, depth + 1, opts)?,
      };
      Ok(ModelVal::Interface { type_id, body: ib })
    }
    TypeSpec::List { .. } | TypeSpec::Set { .. } | TypeSpec::Map { .. } => {
      let (body, start) = c.read_len_slice()?;
      let mut sub = Cursor::new(body, start);
      decode_packed_container(reg, ty, sel, &mut sub, depth, opts)
    }
  }
}

fn decode_map_stream_entry(
  reg: &SchemaRegistry,
  map_ty: &TypeSpec,
  sel: Option<&ModelSel>,
  c: &mut Cursor<'_>,
  depth: usize,
  opts: DecodeOpts,
) -> Result<(ScalarVal, Option<ModelVal>), ModelError> {
  let TypeSpec::Map {
    key: key_kind,
    val: val_ty,
    val_nullable,
  } = map_ty
  else {
    unreachable!("decode_map_stream_entry expects TypeSpec::Map");
  };
  let (entry_bytes, entry_start) = c.read_len_slice()?;
  let mut ec = Cursor::new(entry_bytes, entry_start);
  if ec.is_empty() {
    return Err(ModelError::new(ModelErrorKind::InvalidEntry, entry_start));
  }
  let (k_tag, k_wt, k_at) = ec.read_id()?;
  if k_tag != 1 || k_wt != key_kind.singular_wire_type() {
    return Err(ModelError::new(ModelErrorKind::InvalidEntry, k_at));
  }
  let key = decode_scalar_singular(*key_kind, &mut ec)?;
  if ec.is_empty() {
    if *val_nullable {
      return Ok((key, None));
    }
    return Err(ModelError::new(ModelErrorKind::InvalidEntry, ec.abs()));
  }
  let (v_tag, v_wt, v_at) = ec.read_id()?;
  if v_tag != 2 || v_wt != val_ty.singular_wire_type() {
    return Err(ModelError::new(ModelErrorKind::InvalidEntry, v_at));
  }
  let val = decode_singular_payload(reg, val_ty, sel, &mut ec, depth, opts)?;
  if !ec.is_empty() {
    return Err(ModelError::new(ModelErrorKind::InvalidEntry, ec.abs()));
  }
  Ok((key, Some(val)))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SlotState {
  Empty,
  Null,
  Packed,
  Stream,
  Value,
}

#[derive(Debug, Clone)]
struct FieldAccum {
  state: SlotState,
  val: Option<ModelVal>,
}

impl FieldAccum {
  fn new() -> Self {
    Self {
      state: SlotState::Empty,
      val: None,
    }
  }
}

pub fn decode_msg(
  reg: &SchemaRegistry,
  schema_id: SchemaId,
  input: &[u8],
  opts: DecodeOpts,
) -> Result<ModelMsg, ModelError> {
  let mut c = Cursor::new(input, 0);
  decode_msg_inner(reg, schema_id, None, &mut c, 0, opts)
}

pub fn decode_partial_msg(
  reg: &SchemaRegistry,
  schema_id: SchemaId,
  sel: &ModelSel,
  input: &[u8],
  opts: DecodeOpts,
) -> Result<ModelMsg, ModelError> {
  let mut c = Cursor::new(input, 0);
  decode_partial_msg_inner(reg, schema_id, sel, &mut c, 0, opts)
}

fn decode_msg_inner(
  reg: &SchemaRegistry,
  schema_id: SchemaId,
  initial: Option<ModelMsg>,
  c: &mut Cursor<'_>,
  depth: usize,
  opts: DecodeOpts,
) -> Result<ModelMsg, ModelError> {
  let msg_start = c.abs();
  let schema = reg.message(schema_id);
  let mut accs: Vec<FieldAccum> = schema
    .fields
    .iter()
    .map(|f| {
      if let Some(prev) = initial.as_ref().and_then(|m| m.get(&f.tag)) {
        match prev {
          FieldVal::Absent => FieldAccum::new(),
          FieldVal::Null => FieldAccum {
            state: SlotState::Null,
            val: None,
          },
          FieldVal::Value(v) => FieldAccum {
            state: if f.ty.is_container() {
              SlotState::Packed
            } else {
              SlotState::Value
            },
            val: Some(v.clone()),
          },
        }
      } else {
        FieldAccum::new()
      }
    })
    .collect();

  decode_records_into(reg, schema, None, &mut accs, c, depth, opts)?;

  let mut out = ModelMsg::new();
  for (f, acc) in schema.fields.iter().zip(accs) {
    match acc.state {
      SlotState::Empty => match &f.mode {
        FieldMode::Required => {
          return Err(ModelError::new(ModelErrorKind::MissingField, msg_start));
        }
        FieldMode::Nullable | FieldMode::Presence => {
          out.insert(f.tag, FieldVal::Absent);
        }
        FieldMode::DefaultRequired(def) => {
          if opts.borrowed {
            out.insert(f.tag, FieldVal::Absent);
          } else {
            out.insert(f.tag, FieldVal::Value(def.clone()));
          }
        }
        FieldMode::DefaultNullable(def) => {
          if opts.borrowed {
            out.insert(f.tag, FieldVal::Absent);
          } else {
            match def {
              Some(v) => {
                out.insert(f.tag, FieldVal::Value(v.clone()));
              }
              None => {
                out.insert(f.tag, FieldVal::Null);
              }
            }
          }
        }
      },
      SlotState::Null => {
        out.insert(f.tag, FieldVal::Null);
      }
      SlotState::Packed | SlotState::Stream | SlotState::Value => {
        let mut v = acc.val.unwrap();
        canonicalize_container(&mut v, opts.borrowed);
        out.insert(f.tag, FieldVal::Value(v));
      }
    }
  }
  Ok(out)
}

fn decode_partial_msg_inner(
  reg: &SchemaRegistry,
  schema_id: SchemaId,
  sel: &ModelSel,
  c: &mut Cursor<'_>,
  depth: usize,
  opts: DecodeOpts,
) -> Result<ModelMsg, ModelError> {
  let schema = reg.message(schema_id);
  let mut accs: Vec<FieldAccum> = (0..schema.fields.len())
    .map(|_| FieldAccum::new())
    .collect();
  decode_records_into(reg, schema, Some(sel), &mut accs, c, depth, opts)?;

  let mut out = ModelMsg::new();
  for (f, acc) in schema.fields.iter().zip(accs) {
    match acc.state {
      SlotState::Empty => {
        out.insert(f.tag, FieldVal::Absent);
      }
      SlotState::Null => {
        out.insert(f.tag, FieldVal::Null);
      }
      SlotState::Packed | SlotState::Stream | SlotState::Value => {
        let mut v = acc.val.unwrap();
        canonicalize_container(&mut v, opts.borrowed);
        out.insert(f.tag, FieldVal::Value(v));
      }
    }
  }
  Ok(out)
}

fn canonicalize_container(v: &mut ModelVal, borrowed: bool) {
  if borrowed {
    return;
  }
  match v {
    ModelVal::Set(items) => items.sort(),
    ModelVal::Map(entries) => entries.sort_by(|(a, _), (b, _)| a.cmp(b)),
    _ => {}
  }
}

#[derive(Debug, Clone, Copy)]
enum RecordKind {
  Value,
  Packed,
  Element,
  Null,
  NullElement,
  UnexpectedElement,
  UnexpectedNull,
  UnexpectedNullElement,
  Unknown,
}

fn classify_record(field: &FieldSpec, wt: WireType, ext_code: Option<u32>) -> RecordKind {
  if wt == WireType::Extended {
    return match ext_code {
      Some(EXT_NULL) => {
        if field.mode.accepts_null_record() {
          RecordKind::Null
        } else if field.mode.refuses_null_record() {
          RecordKind::UnexpectedNull
        } else {
          RecordKind::Unknown
        }
      }
      Some(EXT_NULL_ELEMENT) => {
        if field.delivery != Delivery::PackedOnly && field.ty.accepts_null_element() {
          RecordKind::NullElement
        } else {
          RecordKind::UnexpectedNullElement
        }
      }
      _ => RecordKind::Unknown,
    };
  }

  if field.ty.is_container() {
    if wt == WireType::Packed {
      return RecordKind::Packed;
    }
    if field.ty.stream_element_wire_type() == Some(wt) {
      if field.delivery == Delivery::PackedOnly {
        return RecordKind::UnexpectedElement;
      }
      return RecordKind::Element;
    }
    return RecordKind::Unknown;
  }

  if wt == field.ty.singular_wire_type() {
    RecordKind::Value
  } else {
    RecordKind::Unknown
  }
}

fn decode_records_into(
  reg: &SchemaRegistry,
  schema: &MessageSchema,
  sel: Option<&ModelSel>,
  accs: &mut [FieldAccum],
  c: &mut Cursor<'_>,
  depth: usize,
  opts: DecodeOpts,
) -> Result<(), ModelError> {
  while !c.is_empty() {
    let (tag, wt, rec_at) = c.read_id()?;
    let field_idx = schema.fields.iter().position(|f| f.tag == tag);
    let Some(idx) = field_idx else {
      // Unknown tag: always validate framing, refuse if ERR_ON_UNKNOWN.
      if opts.err_on_unknown {
        return Err(ModelError::new(ModelErrorKind::UnknownField, rec_at));
      }
      c.skip_value(wt)?;
      continue;
    };
    let field = &schema.fields[idx];

    // Peek extended code if wire type is Extended, validating code/length right away.
    let ext_code = if wt == WireType::Extended {
      let (code, _, _) = c.read_extended()?;
      Some(code)
    } else {
      None
    };

    let kind = classify_record(field, wt, ext_code);
    if matches!(kind, RecordKind::Unknown) {
      if opts.err_on_unknown {
        return Err(ModelError::new(ModelErrorKind::UnknownField, rec_at));
      }
      if wt != WireType::Extended {
        c.skip_value(wt)?;
      }
      continue;
    }

    // Check selection if reading partially.
    let child_sel = match sel {
      Some(s) => match sel_for_place(s, field.place) {
        Some(sub) => Some(sub),
        None => {
          // Known unselected field: skip as framing (even under ERR_ON_UNKNOWN!).
          if wt != WireType::Extended {
            c.skip_value(wt)?;
          }
          continue;
        }
      },
      None => None,
    };

    let acc = &mut accs[idx];
    match kind {
      RecordKind::UnexpectedElement => {
        return Err(ModelError::new(ModelErrorKind::UnexpectedElement, rec_at));
      }
      RecordKind::UnexpectedNull => {
        return Err(ModelError::new(ModelErrorKind::UnexpectedNull, rec_at));
      }
      RecordKind::UnexpectedNullElement => {
        return Err(ModelError::new(
          ModelErrorKind::UnexpectedNullElement,
          rec_at,
        ));
      }
      RecordKind::Null => {
        if acc.state != SlotState::Empty && opts.policy == ModelPolicy::Refuse {
          return Err(ModelError::new(ModelErrorKind::DuplicateField, rec_at));
        }
        acc.state = SlotState::Null;
        acc.val = None;
      }
      RecordKind::Value => {
        if acc.state != SlotState::Empty {
          match opts.policy {
            ModelPolicy::Refuse => {
              return Err(ModelError::new(ModelErrorKind::DuplicateField, rec_at));
            }
            ModelPolicy::LastWins => {
              let v = decode_singular_payload(reg, &field.ty, child_sel, c, depth, opts)?;
              acc.state = SlotState::Value;
              acc.val = Some(v);
              continue;
            }
            ModelPolicy::ProtobufMerge => {
              if let TypeSpec::Message(sid) = field.ty {
                if opts.borrowed && !opts.allows_message_merge {
                  return Err(ModelError::new(ModelErrorKind::DuplicateField, rec_at));
                }
                let at = c.abs();
                if depth + 1 > opts.max_depth {
                  return Err(ModelError::new(ModelErrorKind::DepthLimit, at));
                }
                let (body, start) = c.read_len_slice()?;
                let mut sub = Cursor::new(body, start);
                let prev = match acc.val.take() {
                  Some(ModelVal::Message(m)) => Some(m),
                  _ => None,
                };
                let merged = match child_sel {
                  Some(s) => {
                    decode_partial_msg_merge(reg, sid, s, prev, &mut sub, depth + 1, opts)?
                  }
                  None => decode_msg_inner(reg, sid, prev, &mut sub, depth + 1, opts)?,
                };
                acc.state = SlotState::Value;
                acc.val = Some(ModelVal::Message(merged));
                continue;
              }
              let v = decode_singular_payload(reg, &field.ty, child_sel, c, depth, opts)?;
              acc.state = SlotState::Value;
              acc.val = Some(v);
              continue;
            }
          }
        }
        let v = decode_singular_payload(reg, &field.ty, child_sel, c, depth, opts)?;
        acc.state = SlotState::Value;
        acc.val = Some(v);
      }
      RecordKind::Packed => {
        match (acc.state, opts.policy) {
          (SlotState::Packed | SlotState::Null, ModelPolicy::Refuse) => {
            return Err(ModelError::new(ModelErrorKind::DuplicateField, rec_at));
          }
          (SlotState::Stream, ModelPolicy::Refuse) => {
            return Err(ModelError::new(ModelErrorKind::MixedDelivery, rec_at));
          }
          (SlotState::Packed, ModelPolicy::ProtobufMerge)
            if opts.borrowed && field.delivery == Delivery::PackedOnly =>
          {
            return Err(ModelError::new(ModelErrorKind::DuplicateField, rec_at));
          }
          _ => {}
        }
        let (body, start) = c.read_len_slice()?;
        let mut sub = Cursor::new(body, start);
        let packed = decode_packed_container(reg, &field.ty, child_sel, &mut sub, depth, opts)?;
        match (acc.state, opts.policy) {
          (SlotState::Packed | SlotState::Stream, ModelPolicy::ProtobufMerge) => {
            merge_container(acc.val.as_mut().unwrap(), packed, opts.borrowed, rec_at)?;
          }
          _ => {
            acc.state = SlotState::Packed;
            acc.val = Some(packed);
          }
        }
      }
      RecordKind::Element | RecordKind::NullElement => {
        match (acc.state, opts.policy) {
          (SlotState::Packed, ModelPolicy::Refuse) => {
            return Err(ModelError::new(ModelErrorKind::MixedDelivery, rec_at));
          }
          (SlotState::Null, ModelPolicy::Refuse) => {
            return Err(ModelError::new(ModelErrorKind::DuplicateField, rec_at));
          }
          (SlotState::Packed, ModelPolicy::LastWins) => {
            // Under LastWins, an element after a packed record starts the field again.
            acc.state = SlotState::Empty;
            acc.val = None;
          }
          (SlotState::Null, ModelPolicy::LastWins | ModelPolicy::ProtobufMerge) => {
            acc.state = SlotState::Empty;
            acc.val = None;
          }
          _ => {}
        }
        match &field.ty {
          TypeSpec::List { elem, .. } => {
            let item = if matches!(kind, RecordKind::NullElement) {
              None
            } else {
              Some(decode_singular_payload(
                reg, elem, child_sel, c, depth, opts,
              )?)
            };
            match acc.val.as_mut() {
              Some(ModelVal::List(v)) => v.push(item),
              _ => acc.val = Some(ModelVal::List(vec![item])),
            }
            if acc.state == SlotState::Empty {
              acc.state = SlotState::Stream;
            }
          }
          TypeSpec::Set { elem, .. } => {
            let item_at = c.abs();
            let item = decode_scalar_singular(*elem, c)?;
            match acc.val.as_mut() {
              Some(ModelVal::Set(v)) => {
                if !opts.borrowed && v.contains(&item) {
                  return Err(ModelError::new(ModelErrorKind::DuplicateElement, item_at));
                }
                v.push(item);
              }
              _ => acc.val = Some(ModelVal::Set(vec![item])),
            }
            if acc.state == SlotState::Empty {
              acc.state = SlotState::Stream;
            }
          }
          TypeSpec::Map { .. } => {
            let (k, mv) = decode_map_stream_entry(reg, &field.ty, child_sel, c, depth, opts)?;
            match acc.val.as_mut() {
              Some(ModelVal::Map(entries)) => {
                if !opts.borrowed && entries.iter().any(|(ek, _)| ek == &k) {
                  return Err(ModelError::new(ModelErrorKind::DuplicateKey, rec_at));
                }
                entries.push((k, mv));
              }
              _ => acc.val = Some(ModelVal::Map(vec![(k, mv)])),
            }
            if acc.state == SlotState::Empty {
              acc.state = SlotState::Stream;
            }
          }
          _ => unreachable!(),
        }
      }
      RecordKind::Unknown => unreachable!(),
    }
  }
  Ok(())
}

fn decode_partial_msg_merge(
  reg: &SchemaRegistry,
  schema_id: SchemaId,
  sel: &ModelSel,
  initial: Option<ModelMsg>,
  c: &mut Cursor<'_>,
  depth: usize,
  opts: DecodeOpts,
) -> Result<ModelMsg, ModelError> {
  let schema = reg.message(schema_id);
  let mut accs: Vec<FieldAccum> = schema
    .fields
    .iter()
    .map(|f| {
      if let Some(prev) = initial.as_ref().and_then(|m| m.get(&f.tag)) {
        match prev {
          FieldVal::Absent => FieldAccum::new(),
          FieldVal::Null => FieldAccum {
            state: SlotState::Null,
            val: None,
          },
          FieldVal::Value(v) => FieldAccum {
            state: if f.ty.is_container() {
              SlotState::Packed
            } else {
              SlotState::Value
            },
            val: Some(v.clone()),
          },
        }
      } else {
        FieldAccum::new()
      }
    })
    .collect();
  decode_records_into(reg, schema, Some(sel), &mut accs, c, depth, opts)?;
  let mut out = ModelMsg::new();
  for (f, acc) in schema.fields.iter().zip(accs) {
    match acc.state {
      SlotState::Empty => {
        out.insert(f.tag, FieldVal::Absent);
      }
      SlotState::Null => {
        out.insert(f.tag, FieldVal::Null);
      }
      SlotState::Packed | SlotState::Stream | SlotState::Value => {
        let mut v = acc.val.unwrap();
        canonicalize_container(&mut v, opts.borrowed);
        out.insert(f.tag, FieldVal::Value(v));
      }
    }
  }
  Ok(out)
}

fn merge_container(
  dst: &mut ModelVal,
  src: ModelVal,
  borrowed: bool,
  at: usize,
) -> Result<(), ModelError> {
  match (dst, src) {
    (ModelVal::List(a), ModelVal::List(b)) => a.extend(b),
    (ModelVal::Set(a), ModelVal::Set(b)) => {
      for x in b {
        if !borrowed && a.contains(&x) {
          return Err(ModelError::new(ModelErrorKind::DuplicateElement, at));
        }
        a.push(x);
      }
    }
    (ModelVal::Map(a), ModelVal::Map(b)) => {
      for (k, v) in b {
        if !borrowed && a.iter().any(|(ek, _)| ek == &k) {
          return Err(ModelError::new(ModelErrorKind::DuplicateKey, at));
        }
        a.push((k, v));
      }
    }
    _ => panic!("mismatched container merge"),
  }
  Ok(())
}

pub fn decode_union(
  reg: &SchemaRegistry,
  uid: UnionId,
  input: &[u8],
  opts: DecodeOpts,
) -> Result<(u32, UnionBody), ModelError> {
  let mut c = Cursor::new(input, 0);
  decode_union_inner(reg, uid, &mut c, 0, opts)
}

pub fn decode_partial_union(
  reg: &SchemaRegistry,
  uid: UnionId,
  sel: &ModelSel,
  input: &[u8],
  opts: DecodeOpts,
) -> Result<(u32, UnionBody), ModelError> {
  let mut c = Cursor::new(input, 0);
  decode_partial_union_inner(reg, uid, sel, &mut c, 0, opts)
}

fn decode_union_inner(
  reg: &SchemaRegistry,
  uid: UnionId,
  c: &mut Cursor<'_>,
  depth: usize,
  opts: DecodeOpts,
) -> Result<(u32, UnionBody), ModelError> {
  let at = c.abs();
  let member = c.read_varint32()?;
  if member == 0 {
    return Err(ModelError::new(ModelErrorKind::InvalidTag, at));
  }
  let union = reg.union(uid);
  match union.member_by_number(member) {
    Some((_, sid)) => {
      let msg = decode_msg_inner(reg, sid, None, c, depth, opts)?;
      Ok((member, UnionBody::Known(msg)))
    }
    None => {
      if union.closed {
        return Err(ModelError::new(ModelErrorKind::UnknownMember, at));
      }
      let (rest, _) = c.read_slice(c.remaining())?;
      // Unknown open union member bytes are kept verbatim.
      Ok((member, UnionBody::Unknown(rest.to_vec())))
    }
  }
}

fn decode_partial_union_inner(
  reg: &SchemaRegistry,
  uid: UnionId,
  sel: &ModelSel,
  c: &mut Cursor<'_>,
  depth: usize,
  opts: DecodeOpts,
) -> Result<(u32, UnionBody), ModelError> {
  let at = c.abs();
  let member = c.read_varint32()?;
  if member == 0 {
    return Err(ModelError::new(ModelErrorKind::InvalidTag, at));
  }
  let union = reg.union(uid);
  match union.member_by_number(member) {
    Some((place, sid)) => {
      let sub_sel = sel_for_place(sel, place).unwrap_or(&ModelSel::None);
      let msg = decode_partial_msg_inner(reg, sid, sub_sel, c, depth, opts)?;
      Ok((member, UnionBody::Known(msg)))
    }
    None => {
      if union.closed {
        return Err(ModelError::new(ModelErrorKind::UnknownMember, at));
      }
      let (_rest, _) = c.read_slice(c.remaining())?;
      // What a selector cannot name is not selected, not even by `All`; a partial shape encodes
      // only the member number with an empty body.
      Ok((member, UnionBody::Unknown(Vec::new())))
    }
  }
}

pub fn decode_interface(
  reg: &SchemaRegistry,
  iid: InterfaceId,
  input: &[u8],
  opts: DecodeOpts,
) -> Result<(u32, InterfaceBody), ModelError> {
  let mut c = Cursor::new(input, 0);
  decode_interface_inner(reg, iid, &mut c, 0, opts)
}

pub fn decode_partial_interface(
  reg: &SchemaRegistry,
  iid: InterfaceId,
  sel: &ModelSel,
  input: &[u8],
  opts: DecodeOpts,
) -> Result<(u32, InterfaceBody), ModelError> {
  let mut c = Cursor::new(input, 0);
  decode_partial_interface_inner(reg, iid, sel, &mut c, 0, opts)
}

fn decode_interface_inner(
  reg: &SchemaRegistry,
  iid: InterfaceId,
  c: &mut Cursor<'_>,
  depth: usize,
  opts: DecodeOpts,
) -> Result<(u32, InterfaceBody), ModelError> {
  let at = c.abs();
  let type_id = c.read_varint32()?;
  if type_id == 0 {
    return Err(ModelError::new(ModelErrorKind::InvalidTag, at));
  }
  let iface = reg.interface(iid);
  match iface.type_by_id(type_id) {
    Some(sid) => {
      let msg = decode_msg_inner(reg, sid, None, c, depth, opts)?;
      Ok((type_id, InterfaceBody::Known(msg)))
    }
    None => {
      let (rest, start) = c.read_slice(c.remaining())?;
      let mut sub = Cursor::new(rest, start);
      let common = decode_msg_inner(reg, iface.common, None, &mut sub, depth, opts)?;
      Ok((
        type_id,
        InterfaceBody::Unknown {
          common,
          raw_body: rest.to_vec(),
        },
      ))
    }
  }
}

fn decode_partial_interface_inner(
  reg: &SchemaRegistry,
  iid: InterfaceId,
  sel: &ModelSel,
  c: &mut Cursor<'_>,
  depth: usize,
  opts: DecodeOpts,
) -> Result<(u32, InterfaceBody), ModelError> {
  let at = c.abs();
  let type_id = c.read_varint32()?;
  if type_id == 0 {
    return Err(ModelError::new(ModelErrorKind::InvalidTag, at));
  }
  let iface = reg.interface(iid);
  match iface.type_by_id(type_id) {
    Some(sid) => {
      let sub_sel = interface_sel_for_known(reg, iface, sid, type_id, sel);
      let msg = decode_partial_msg_inner(reg, sid, &sub_sel, c, depth, opts)?;
      Ok((type_id, InterfaceBody::Known(msg)))
    }
    None => {
      let (rest, start) = c.read_slice(c.remaining())?;
      let common_sel = match sel {
        ModelSel::ByType { default, overrides } => overrides.get(&type_id).unwrap_or(default),
        other => other,
      };
      let mut sub = Cursor::new(rest, start);
      let common = decode_partial_msg_inner(reg, iface.common, common_sel, &mut sub, depth, opts)?;
      // Partial/projected unknown interface type writes only selected common fields.
      let raw_body = encode_msg(reg, iface.common, &common);
      Ok((type_id, InterfaceBody::Unknown { common, raw_body }))
    }
  }
}

/// Maps an interface selector to a concrete type's selector.
fn interface_sel_for_known(
  reg: &SchemaRegistry,
  iface: &InterfaceSchema,
  concrete_id: SchemaId,
  type_id: u32,
  sel: &ModelSel,
) -> ModelSel {
  match sel {
    ModelSel::None => ModelSel::None,
    ModelSel::All => ModelSel::All,
    ModelSel::Places(common_places) => {
      map_common_places_to_concrete(reg, iface.common, concrete_id, common_places)
    }
    ModelSel::ByType { default, overrides } => {
      if let Some(ov) = overrides.get(&type_id) {
        ov.clone()
      } else {
        interface_sel_for_known(reg, iface, concrete_id, type_id, default)
      }
    }
  }
}

fn map_common_places_to_concrete(
  reg: &SchemaRegistry,
  common_id: SchemaId,
  concrete_id: SchemaId,
  common_places: &BTreeMap<usize, ModelSel>,
) -> ModelSel {
  let common = reg.message(common_id);
  let concrete = reg.message(concrete_id);
  let mut out = BTreeMap::new();
  for (&cp, sub) in common_places {
    if let Some(cf) = common.field_by_place(cp)
      && let Some(tf) = concrete.field_by_tag(cf.tag)
    {
      out.insert(tf.place, sub.clone());
    }
  }
  places_or_none(out)
}

// ---------------------------------------------------------------------------
// Projection: apply a selector directly to a ModelVal / ModelMsg
// ---------------------------------------------------------------------------

pub fn project_msg(
  reg: &SchemaRegistry,
  schema_id: SchemaId,
  msg: &ModelMsg,
  sel: &ModelSel,
) -> ModelMsg {
  let schema = reg.message(schema_id);
  let mut out = ModelMsg::new();
  for f in &schema.fields {
    let Some(sub) = sel_for_place(sel, f.place) else {
      out.insert(f.tag, FieldVal::Absent);
      continue;
    };
    match msg.get(&f.tag).unwrap_or(&FieldVal::Absent) {
      FieldVal::Absent => {
        out.insert(f.tag, FieldVal::Absent);
      }
      FieldVal::Null => {
        out.insert(f.tag, FieldVal::Null);
      }
      FieldVal::Value(v) => {
        let pv = project_val(reg, &f.ty, v, sub);
        out.insert(f.tag, FieldVal::Value(pv));
      }
    }
  }
  out
}

pub fn project_val(
  reg: &SchemaRegistry,
  ty: &TypeSpec,
  val: &ModelVal,
  sel: &ModelSel,
) -> ModelVal {
  match (ty, val) {
    (TypeSpec::Scalar(_), v) | (TypeSpec::Set { .. }, v) => v.clone(),
    (TypeSpec::List { elem, .. }, ModelVal::List(items)) => ModelVal::List(
      items
        .iter()
        .map(|it| it.as_ref().map(|v| project_val(reg, elem, v, sel)))
        .collect(),
    ),
    (TypeSpec::Map { val: vty, .. }, ModelVal::Map(entries)) => ModelVal::Map(
      entries
        .iter()
        .map(|(k, mv)| {
          (
            k.clone(),
            mv.as_ref().map(|v| project_val(reg, vty, v, sel)),
          )
        })
        .collect(),
    ),
    (TypeSpec::Message(sid), ModelVal::Message(m)) => {
      ModelVal::Message(project_msg(reg, *sid, m, sel))
    }
    (TypeSpec::Union(uid), ModelVal::Union { member, body }) => {
      let (m, pb) = project_union(reg, *uid, *member, body, sel);
      ModelVal::Union {
        member: m,
        body: pb,
      }
    }
    (TypeSpec::Interface(iid), ModelVal::Interface { type_id, body }) => {
      let (t, pb) = project_interface(reg, *iid, *type_id, body, sel);
      ModelVal::Interface {
        type_id: t,
        body: pb,
      }
    }
    _ => panic!("project type/value mismatch: {ty:?} vs {val:?}"),
  }
}

pub fn project_union(
  reg: &SchemaRegistry,
  uid: UnionId,
  member: u32,
  body: &UnionBody,
  sel: &ModelSel,
) -> (u32, UnionBody) {
  let union = reg.union(uid);
  match (union.member_by_number(member), body) {
    (Some((place, sid)), UnionBody::Known(m)) => {
      let sub = sel_for_place(sel, place).unwrap_or(&ModelSel::None);
      (member, UnionBody::Known(project_msg(reg, sid, m, sub)))
    }
    (None, UnionBody::Unknown(_)) => {
      // An unknown union member's body is never selected, even by `All`.
      (member, UnionBody::Unknown(Vec::new()))
    }
    _ => panic!("union member/body mismatch"),
  }
}

pub fn project_interface(
  reg: &SchemaRegistry,
  iid: InterfaceId,
  type_id: u32,
  body: &InterfaceBody,
  sel: &ModelSel,
) -> (u32, InterfaceBody) {
  let iface = reg.interface(iid);
  match (iface.type_by_id(type_id), body) {
    (Some(sid), InterfaceBody::Known(m)) => {
      let sub = interface_sel_for_known(reg, iface, sid, type_id, sel);
      (
        type_id,
        InterfaceBody::Known(project_msg(reg, sid, m, &sub)),
      )
    }
    (None, InterfaceBody::Unknown { common, .. }) => {
      let common_sel = match sel {
        ModelSel::ByType { default, overrides } => overrides.get(&type_id).unwrap_or(default),
        other => other,
      };
      let proj_common = project_msg(reg, iface.common, common, common_sel);
      let out_raw = encode_msg(reg, iface.common, &proj_common);
      (
        type_id,
        InterfaceBody::Unknown {
          common: proj_common,
          raw_body: out_raw,
        },
      )
    }
    _ => panic!("interface type/body mismatch"),
  }
}
