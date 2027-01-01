//! Checked message plans shared by both input makers.

use std::{
  collections::{BTreeMap, BTreeSet},
  error::Error,
  fmt,
  rc::Rc,
};

use crate::{
  error::{FieldSitePart, PlanError, Rule, Site},
  names::GeneratedForm,
  syntax::{
    NumberFault, NumberTable, bare_ident, check_rust_ident, inline_capacity, is_reserved_name,
    resolve_self_path, same_name, type_mentions_parameter,
  },
  types::{TypeFacts, TypeShapeTree, inspect_type, union_member_parameter},
};
use proc_macro2::Span;
use quote::format_ident;
use syn::{Ident, Path, Type, Visibility};

/// Eager shapes selected for a message.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Shapes {
  owned: bool,
  borrowed: bool,
  partial: bool,
  partial_borrowed: bool,
}

impl Shapes {
  /// The owned shape, optionally with a borrowed shape, and no partial shapes.
  pub const fn whole(borrowed: bool) -> Self {
    Self {
      owned: true,
      borrowed,
      partial: false,
      partial_borrowed: false,
    }
  }

  /// Selects shapes while checking their structural dependencies.
  ///
  /// # Errors
  ///
  /// At least one shape is needed, and a partial borrowed shape needs both its
  /// borrowed and partial counterparts.
  pub fn try_new(
    owned: bool,
    borrowed: bool,
    partial: bool,
    partial_borrowed: bool,
  ) -> Result<Self, ShapeError> {
    if !(owned || borrowed || partial || partial_borrowed) {
      return Err(ShapeError("at least one shape must be selected"));
    }
    if partial_borrowed && !(borrowed && partial) {
      return Err(ShapeError(
        "a partial borrowed shape needs both borrowed and partial shapes",
      ));
    }
    Ok(Self {
      owned,
      borrowed,
      partial,
      partial_borrowed,
    })
  }

  /// Whether the owned shape is selected.
  pub const fn owned(self) -> bool {
    self.owned
  }
  /// Whether the borrowed shape is selected.
  pub const fn borrowed(self) -> bool {
    self.borrowed
  }
  /// Whether the partial owned shape is selected.
  pub const fn partial(self) -> bool {
    self.partial
  }
  /// Whether the partial borrowed shape is selected.
  pub const fn partial_borrowed(self) -> bool {
    self.partial_borrowed
  }
  /// Whether the value is selected atomically, without partial shapes.
  pub const fn whole_only(self) -> bool {
    !self.partial && !self.partial_borrowed
  }
}

/// A structurally invalid shape selection.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShapeError(&'static str);

impl fmt::Display for ShapeError {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.write_str(self.0)
  }
}
impl Error for ShapeError {}

/// Where a message's owned values take their memory.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AllocatorMode {
  /// The default allocator.
  Global,
  /// The value can be read under any allocator.
  Any,
  /// An allocator parameter declared by the message.
  Parameter(Ident),
  /// A named allocator type.
  Fixed(Path),
}

/// The declaration's relationship to its message shapes.
#[derive(Clone, Debug)]
pub enum MessageForm {
  /// An owned declaration.
  Owned,
  /// A declaration that already borrows from its input.
  Borrowed,
  /// An alternative representation of another message.
  Equivalent {
    /// The target message path.
    target: Path,
    /// Whether the alternative borrows from the input.
    borrowed: bool,
  },
}

/// Message-specific checked facts.
#[derive(Clone, Debug)]
pub struct MessagePlan {
  form: MessageForm,
  generics: syn::Generics,
  allocator: AllocatorMode,
  lent: Vec<syn::Lifetime>,
  unreadable: bool,
  id: Option<u32>,
  needs: Vec<Path>,
  keep_source: bool,
  lazy: bool,
  unknown_inline: Option<u32>,
}

impl MessagePlan {
  /// The message form.
  pub fn form(&self) -> &MessageForm {
    &self.form
  }
  /// The declared parameters and predicates.
  pub fn generics(&self) -> &syn::Generics {
    &self.generics
  }
  /// The allocator mode.
  pub fn allocator(&self) -> &AllocatorMode {
    &self.allocator
  }
  /// Lifetimes that must be lent by the input.
  pub fn lent_lifetimes(&self) -> &[syn::Lifetime] {
    &self.lent
  }
  /// Whether the declaration contains a reference that an input cannot lend.
  pub const fn unreadable(&self) -> bool {
    self.unreadable
  }
  /// The message's declared numeric id, if present.
  pub const fn id(&self) -> Option<u32> {
    self.id
  }
  /// The types whose allocator bounds are required.
  pub fn needs(&self) -> &[Path] {
    &self.needs
  }
  /// Whether original sources are retained.
  pub const fn keep_source(&self) -> bool {
    self.keep_source
  }
  /// Whether lazy shapes were requested.
  pub const fn lazy(&self) -> bool {
    self.lazy
  }
  /// The inline capacity requested for unknown data, if any.
  pub const fn unknown_inline(&self) -> Option<u32> {
    self.unknown_inline
  }
}

/// The integer representation of an enum.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EnumRepr {
  /// An unsigned 8-bit integer.
  U8,
  /// An unsigned 16-bit integer.
  U16,
  /// An unsigned 32-bit integer.
  U32,
  /// A signed 8-bit integer.
  I8,
  /// A signed 16-bit integer.
  I16,
  /// A signed 32-bit integer.
  I32,
}

impl EnumRepr {
  /// The Rust integer type used for this representation.
  pub fn rust_type(self) -> Type {
    match self {
      Self::U8 => syn::parse_quote!(::core::primitive::u8),
      Self::U16 => syn::parse_quote!(::core::primitive::u16),
      Self::U32 => syn::parse_quote!(::core::primitive::u32),
      Self::I8 => syn::parse_quote!(::core::primitive::i8),
      Self::I16 => syn::parse_quote!(::core::primitive::i16),
      Self::I32 => syn::parse_quote!(::core::primitive::i32),
    }
  }

  fn accepts(self, value: i64) -> bool {
    match self {
      Self::U8 => u8::try_from(value).is_ok(),
      Self::U16 => u16::try_from(value).is_ok(),
      Self::U32 => u32::try_from(value).is_ok(),
      Self::I8 => i8::try_from(value).is_ok(),
      Self::I16 => i16::try_from(value).is_ok(),
      Self::I32 => i32::try_from(value).is_ok(),
    }
  }
}

/// A numbered enum value or union member.
#[derive(Clone, Debug)]
pub struct VariantPlan {
  ident: Ident,
  number: Option<i64>,
  payloads: Vec<Type>,
  unknown: bool,
}

impl VariantPlan {
  /// The Rust variant name.
  pub fn ident(&self) -> &Ident {
    &self.ident
  }
  /// Its declared number, absent for an unknown variant.
  pub const fn number(&self) -> Option<i64> {
    self.number
  }
  /// Its payload type, when it has exactly one.
  pub fn payload(&self) -> Option<&Type> {
    if self.payloads.len() == 1 {
      self.payloads.first()
    } else {
      None
    }
  }
  /// Its payload types, in declaration order.
  pub fn payloads(&self) -> &[Type] {
    &self.payloads
  }
  /// Whether this is the unknown variant.
  pub const fn unknown(&self) -> bool {
    self.unknown
  }
}

/// Enum-specific checked facts.
#[derive(Clone, Debug)]
pub struct EnumPlan {
  generics: syn::Generics,
  repr: EnumRepr,
  variants: Vec<VariantPlan>,
  open: bool,
}
impl EnumPlan {
  /// The declared parameters and predicates.
  pub fn generics(&self) -> &syn::Generics {
    &self.generics
  }
  /// The number representation.
  pub const fn repr(&self) -> EnumRepr {
    self.repr
  }
  /// The declared variants, including any unknown variant.
  pub fn variants(&self) -> &[VariantPlan] {
    &self.variants
  }
  /// The unknown variant, when one is present.
  pub fn unknown(&self) -> Option<&VariantPlan> {
    self.variants.iter().find(|variant| variant.unknown)
  }
  /// Whether the enum is open to unknown numbers.
  pub const fn is_open(&self) -> bool {
    self.open
  }
}

/// Union-specific checked facts.
#[derive(Clone, Debug)]
pub struct UnionPlan {
  generics: syn::Generics,
  allocator: AllocatorMode,
  variants: Vec<VariantPlan>,
  lent: Vec<syn::Lifetime>,
  unreadable: bool,
}
impl UnionPlan {
  /// The declared parameters and predicates.
  pub fn generics(&self) -> &syn::Generics {
    &self.generics
  }
  /// The union's allocator mode.
  pub fn allocator(&self) -> &AllocatorMode {
    &self.allocator
  }
  /// The declared members, including any unknown member.
  pub fn variants(&self) -> &[VariantPlan] {
    &self.variants
  }
  /// Lifetimes that must be lent by the input.
  pub fn lent_lifetimes(&self) -> &[syn::Lifetime] {
    &self.lent
  }
  /// Whether the declaration contains an unlendable reference.
  pub const fn unreadable(&self) -> bool {
    self.unreadable
  }
}

/// Interface-specific checked facts.
#[derive(Clone, Debug)]
pub struct InterfacePlan {
  generics: syn::Generics,
  implementors: Vec<Path>,
}
impl InterfacePlan {
  /// The declared parameters and predicates.
  pub fn generics(&self) -> &syn::Generics {
    &self.generics
  }
  /// The named implementing types.
  pub fn implementors(&self) -> &[Path] {
    &self.implementors
  }
}

/// The kind of declaration represented by a checked plan.
#[derive(Clone, Debug)]
pub enum PlanItem {
  /// A message or an alternative message representation.
  Message(MessagePlan),
  /// A numbered enum.
  Enum(EnumPlan),
  /// A numbered union.
  Union(UnionPlan),
  /// An interface's common fields.
  Interface(InterfacePlan),
}

/// Supported field forms.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FieldKind {
  /// An unsigned 32-bit integer.
  U32,
  /// A signed 64-bit integer.
  I64,
  /// A boolean.
  Bool,
  /// An owned text value.
  Text,
  /// A builder-verified message value.
  Message,
  /// A nominal value whose marker comes from its Rust type.
  Natural,
  /// Text borrowed from the input.
  BorrowedText,
  /// Bytes borrowed from the input.
  BorrowedBytes,
  /// An optional owned text value.
  OptionalText,
  /// An optional unsigned 32-bit integer.
  OptionalU32,
  /// Optional borrowed text.
  OptionalBorrowedText,
  /// Optional borrowed bytes.
  OptionalBorrowedBytes,
  /// A representation described by its full type and field layer.
  Structured,
}

impl FieldKind {
  /// Infers the supported field kind from a Rust type, or `None` for a structured representation.
  pub fn of(ty: &Type) -> Option<Self> {
    inspect_type(ty, &FieldOptions::default(), &syn::Generics::default()).kind()
  }

  /// Whether the field can be absent.
  pub const fn nullable(self) -> bool {
    matches!(
      self,
      Self::OptionalText
        | Self::OptionalU32
        | Self::OptionalBorrowedText
        | Self::OptionalBorrowedBytes
    )
  }
}

/// Whether a field is nullable without resolving a type parameter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FieldNullness {
  /// The field has a non-null value.
  NonNull,
  /// The field may be null.
  Nullable,
  /// Nullness depends on a type parameter.
  Parameter,
}

/// A flavor-independent marker decision.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FieldMarker {
  /// An unsigned 32-bit integer.
  U32,
  /// A signed 64-bit integer.
  I64,
  /// A boolean.
  Bool,
  /// A text.
  Text,
  /// A nominal marker selected from the Rust type.
  Natural,
  /// Bytes.
  Bytes,
  /// A nullable text.
  NullableText,
  /// A nullable unsigned 32-bit integer.
  NullableU32,
  /// Nullable bytes.
  NullableBytes,
  /// A marker selected from the complete type and field layer.
  Structured,
}

impl From<FieldKind> for FieldMarker {
  fn from(kind: FieldKind) -> Self {
    match kind {
      FieldKind::U32 => Self::U32,
      FieldKind::I64 => Self::I64,
      FieldKind::Bool => Self::Bool,
      FieldKind::Text => Self::Text,
      FieldKind::Message | FieldKind::Natural => Self::Natural,
      FieldKind::BorrowedText => Self::Text,
      FieldKind::BorrowedBytes => Self::Bytes,
      FieldKind::OptionalText => Self::NullableText,
      FieldKind::OptionalU32 => Self::NullableU32,
      FieldKind::OptionalBorrowedText => Self::NullableText,
      FieldKind::OptionalBorrowedBytes => Self::NullableBytes,
      FieldKind::Structured => Self::Structured,
    }
  }
}

impl FieldMarker {
  /// The marker of the present value beneath a nullable marker.
  pub const fn value(self) -> Self {
    match self {
      Self::NullableText => Self::Text,
      Self::NullableU32 => Self::U32,
      Self::NullableBytes => Self::Bytes,
      other => other,
    }
  }
}

/// A leaf specified for a field layer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LeafKind {
  /// Text.
  String,
  /// Bytes.
  Bytes,
  /// A fixed 128-bit value.
  Fixed128,
  /// A fixed 256-bit value.
  Fixed256,
}

/// An explicit integer encoding.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WireEncoding {
  /// Variable-width integers.
  Varint,
  /// Fixed 32-bit integers.
  Fixed32,
  /// Fixed 64-bit integers.
  Fixed64,
}

/// The contents of a field layer.
#[derive(Clone, Debug)]
pub enum LayerKind {
  /// The Rust type selects the representation.
  Open,
  /// An explicitly labelled leaf.
  Leaf(LeafKind),
  /// A nullable value.
  Nullable(Box<LayerPlan>),
  /// A list.
  List(Box<LayerPlan>),
  /// A set.
  Set(Box<LayerPlan>),
  /// A map's key and value layers.
  Map(Box<LayerPlan>, Box<LayerPlan>),
}

/// A checked field layer and its representation options.
#[derive(Clone, Debug)]
pub struct LayerPlan {
  kind: LayerKind,
  wire: Option<WireEncoding>,
  packed: bool,
  proxy: Option<Path>,
  duplicate: Option<&'static str>,
}

impl LayerPlan {
  /// A layer whose representation comes from the Rust type.
  pub fn open() -> Self {
    Self {
      kind: LayerKind::Open,
      wire: None,
      packed: false,
      proxy: None,
      duplicate: None,
    }
  }
  /// A layer with the given contents.
  pub fn new(kind: LayerKind) -> Self {
    Self {
      kind,
      wire: None,
      packed: false,
      proxy: None,
      duplicate: None,
    }
  }
  /// Applies an integer encoding.
  pub fn with_wire(mut self, wire: WireEncoding) -> Self {
    if self.wire.is_some() {
      self.duplicate = Some("wire encoding was requested twice");
    } else {
      self.wire = Some(wire);
    }
    self
  }
  /// Requests a packed integer representation.
  pub fn packed(mut self) -> Self {
    if self.packed {
      self.duplicate = Some("packed encoding was requested twice");
    } else {
      self.packed = true;
    }
    self
  }
  /// Uses a proxy representation.
  pub fn with_proxy(mut self, proxy: Path) -> Self {
    if self.proxy.is_some() {
      self.duplicate = Some("proxy was requested twice");
    } else {
      self.proxy = Some(proxy);
    }
    self
  }
  /// The contents of this layer.
  pub fn kind(&self) -> &LayerKind {
    &self.kind
  }
  /// The explicit integer encoding, if present.
  pub const fn wire(&self) -> Option<WireEncoding> {
    self.wire
  }
  /// Whether packed integer encoding was requested.
  pub const fn is_packed(&self) -> bool {
    self.packed
  }
  /// The proxy representation, if present.
  pub fn proxy(&self) -> Option<&Path> {
    self.proxy.as_ref()
  }
}

/// Typed field options shared by both plan makers.
#[derive(Clone, Debug)]
pub struct FieldOptions {
  layer: LayerPlan,
  layer_set: bool,
  stream: bool,
  presence: bool,
  borrow: bool,
  keep_source: bool,
  default: Option<(Path, Span)>,
  duplicate: Option<&'static str>,
}

impl Default for FieldOptions {
  fn default() -> Self {
    Self {
      layer: LayerPlan::open(),
      layer_set: false,
      stream: false,
      presence: false,
      borrow: false,
      keep_source: false,
      default: None,
      duplicate: None,
    }
  }
}

impl FieldOptions {
  /// Sets the representation layer.
  pub fn layer(mut self, layer: LayerPlan) -> Self {
    if self.layer_set {
      self.duplicate = Some("field layer was specified twice");
    } else {
      self.layer = layer;
      self.layer_set = true;
    }
    self
  }
  /// Delivers the collection as a stream.
  pub fn stream(mut self) -> Self {
    if self.stream {
      self.duplicate = Some("stream was requested twice");
    } else {
      self.stream = true;
    }
    self
  }
  /// Preserves absent, null and present states.
  pub fn presence(mut self) -> Self {
    if self.presence {
      self.duplicate = Some("presence was requested twice");
    } else {
      self.presence = true;
    }
    self
  }
  /// Borrows a field where its representation permits it.
  pub fn borrow(mut self) -> Self {
    if self.borrow {
      self.duplicate = Some("borrow was requested twice");
    } else {
      self.borrow = true;
    }
    self
  }
  /// Keeps the field's original source.
  pub fn keep_source(mut self) -> Self {
    if self.keep_source {
      self.duplicate = Some("source retention was requested twice");
    } else {
      self.keep_source = true;
    }
    self
  }
  /// Supplies a default function.
  pub fn default_with(self, path: Path) -> Self {
    self.default_with_span(path, Span::call_site())
  }
  /// Supplies a default function with the source span for emitted marker guards.
  pub fn default_with_span(mut self, path: Path, span: Span) -> Self {
    if self.default.is_some() {
      self.duplicate = Some("default was specified twice");
    } else {
      self.default = Some((path, span));
    }
    self
  }
  pub(crate) fn layer_ref(&self) -> &LayerPlan {
    &self.layer
  }
  pub(crate) const fn is_presence(&self) -> bool {
    self.presence
  }
  pub(crate) const fn is_borrow(&self) -> bool {
    self.borrow
  }
}

/// A default's effective marker and source location.
#[derive(Clone, Debug)]
pub struct DefaultGuard {
  type_name: String,
  field: Ident,
  rust_type: Type,
  layer: LayerPlan,
  nullable: bool,
  span: Span,
  generic_dependent: bool,
}

impl DefaultGuard {
  /// The containing message name.
  pub fn type_name(&self) -> &str {
    &self.type_name
  }
  /// The field carrying the default.
  pub fn field_name(&self) -> &Ident {
    &self.field
  }
  /// The location of the default request.
  pub const fn span(&self) -> Span {
    self.span
  }
  /// The declared Rust type.
  pub fn rust_type(&self) -> &Type {
    &self.rust_type
  }
  /// The selected representation layer.
  pub fn layer(&self) -> &LayerPlan {
    &self.layer
  }
  /// Whether the field is known to be nullable.
  pub const fn nullable(&self) -> bool {
    self.nullable
  }
  /// Whether the marker depends on declaration parameters.
  pub const fn generic_dependent(&self) -> bool {
    self.generic_dependent
  }
}

/// A field's checked facts and shared selector names.
#[derive(Clone, Debug)]
pub struct FieldPlan {
  ident: Ident,
  visibility: Visibility,
  rust_type: Type,
  docs: Vec<String>,
  kind: FieldKind,
  nullness: FieldNullness,
  generic_dependent: bool,
  options: FieldOptions,
  tag: u32,
  tag_span: Span,
  rank: u32,
  declaration_order: usize,
  selector_storage: Option<Ident>,
  index_variant: Option<Ident>,
  want: Option<Ident>,
  set: Option<Ident>,
  retain: Option<Ident>,
}

impl FieldPlan {
  /// The Rust identifier.
  pub fn ident(&self) -> &Ident {
    &self.ident
  }
  /// The declared visibility.
  pub fn visibility(&self) -> &Visibility {
    &self.visibility
  }
  /// The complete Rust type.
  pub fn rust_type(&self) -> &Type {
    &self.rust_type
  }
  /// The field's documentation lines from the source declaration.
  pub fn docs(&self) -> &[String] {
    &self.docs
  }
  /// The child selector type under the emitter's configured runtime path.
  pub fn selector_type(&self, options: &crate::EmitOptions) -> Option<Type> {
    let ty = erase_lifetimes(&self.rust_type);
    let runtime = options.runtime();
    self
      .want
      .as_ref()
      .map(|_| syn::parse_quote!(<#ty as #runtime::shape::Selectable>::Selector))
  }
  /// The supported form.
  pub const fn kind(&self) -> FieldKind {
    self.kind
  }
  /// The flavor-independent marker decision.
  pub fn marker(&self) -> FieldMarker {
    self.kind.into()
  }
  /// The marker of a present value, without an outer null marker.
  pub fn value_marker(&self) -> FieldMarker {
    self.marker().value()
  }
  /// The field's known or parameter-dependent nullness.
  pub const fn nullness(&self) -> FieldNullness {
    self.nullness
  }
  /// Whether the field is known to be nullable.
  pub const fn nullable(&self) -> bool {
    matches!(self.nullness, FieldNullness::Nullable)
  }
  /// The default function, if one was specified.
  pub fn default(&self) -> Option<&Path> {
    self.options.default.as_ref().map(|(path, _)| path)
  }
  /// The source span of the default, when one was specified.
  pub fn default_span(&self) -> Option<Span> {
    self.options.default.as_ref().map(|(_, span)| *span)
  }
  /// The field's checked representation layer.
  pub fn layer(&self) -> &LayerPlan {
    &self.options.layer
  }
  /// Whether collection records use stream delivery.
  pub const fn stream(&self) -> bool {
    self.options.stream
  }
  /// Whether the field preserves three-state presence.
  pub const fn presence(&self) -> bool {
    self.options.presence
  }
  /// Whether a field representation is explicitly borrowed.
  pub const fn borrow(&self) -> bool {
    self.options.borrow
  }
  /// Whether the original field source is retained.
  pub const fn keep_source(&self) -> bool {
    self.options.keep_source
  }
  /// The wire tag.
  pub const fn tag(&self) -> u32 {
    self.tag
  }
  /// The source span of the tag.
  pub const fn tag_span(&self) -> Span {
    self.tag_span
  }
  /// The rank among all tags, including reservations.
  pub const fn rank(&self) -> u32 {
    self.rank
  }
  /// The field's position in the original declaration.
  pub const fn declaration_order(&self) -> usize {
    self.declaration_order
  }
  /// The selector index variant.
  pub fn index_variant(&self) -> Option<&Ident> {
    self.index_variant.as_ref()
  }
  /// The selector's query method.
  pub fn want_name(&self) -> Option<&Ident> {
    self.want.as_ref()
  }
  /// The selector's update method.
  pub fn set_name(&self) -> Option<&Ident> {
    self.set.as_ref()
  }
  /// The asynchronous selector condition method, if emitted.
  pub fn retain_name(&self) -> Option<&Ident> {
    self.retain.as_ref()
  }
  pub(crate) fn selector_storage(&self) -> Option<&Ident> {
    self.selector_storage.as_ref()
  }
}

/// A source field omitted from the wire representation.
#[derive(Clone, Debug)]
pub struct SkippedFieldPlan {
  ident: Ident,
  visibility: Visibility,
  rust_type: Type,
  declaration_order: usize,
}

/// A field in the original declaration.
#[derive(Clone, Copy, Debug)]
pub enum DeclarationField<'a> {
  /// A field represented on the wire.
  Kept(&'a FieldPlan),
  /// A field omitted from the wire.
  Skipped(&'a SkippedFieldPlan),
}

impl DeclarationField<'_> {
  /// The source field name.
  pub fn ident(&self) -> &Ident {
    match self {
      Self::Kept(field) => &field.ident,
      Self::Skipped(field) => &field.ident,
    }
  }
  /// The source field visibility.
  pub fn visibility(&self) -> &Visibility {
    match self {
      Self::Kept(field) => &field.visibility,
      Self::Skipped(field) => &field.visibility,
    }
  }
  /// The complete source field type.
  pub fn rust_type(&self) -> &Type {
    match self {
      Self::Kept(field) => &field.rust_type,
      Self::Skipped(field) => &field.rust_type,
    }
  }
  /// The field's documentation lines, when supplied.
  pub fn docs(&self) -> &[String] {
    match self {
      Self::Kept(field) => field.docs(),
      Self::Skipped(_) => &[],
    }
  }
  /// Whether the field is omitted from the wire.
  pub const fn is_skipped(&self) -> bool {
    matches!(self, Self::Skipped(_))
  }
}

#[derive(Clone, Copy, Debug)]
enum DeclarationIndex {
  Kept(usize),
  Skipped(usize),
}

fn erase_lifetimes(ty: &Type) -> Type {
  use syn::visit_mut::VisitMut;
  struct StaticLifetimes;
  impl VisitMut for StaticLifetimes {
    fn visit_type_reference_mut(&mut self, reference: &mut syn::TypeReference) {
      reference.lifetime = Some(syn::Lifetime::new("'static", Span::mixed_site()));
      syn::visit_mut::visit_type_reference_mut(self, reference);
    }
    fn visit_lifetime_mut(&mut self, lifetime: &mut syn::Lifetime) {
      *lifetime = syn::Lifetime::new("'static", Span::mixed_site());
    }
  }
  let mut ty = ty.clone();
  StaticLifetimes.visit_type_mut(&mut ty);
  ty
}

/// A field's names in one flavor.
#[derive(Clone, Debug)]
pub struct FlavorFieldNames {
  ident: Ident,
  source_type: Type,
  owned: Option<Ident>,
  partial: Option<Ident>,
  borrowed_accessor: Option<Ident>,
  partial_borrowed_accessor: Option<Ident>,
  encode: Option<Ident>,
  fetch: Option<Ident>,
  decoder_variant: Option<Ident>,
  partial_decoder_variant: Option<Ident>,
}

impl FlavorFieldNames {
  /// The source field.
  pub fn ident(&self) -> &Ident {
    &self.ident
  }
  /// The owned-shape field, if present.
  pub fn owned_field_name(&self) -> Option<&Ident> {
    self.owned.as_ref()
  }
  /// The partial-owned field, if emitted.
  pub fn partial_field_name(&self) -> Option<&Ident> {
    self.partial.as_ref()
  }
  /// The borrowed-shape accessor, if emitted.
  pub fn borrowed_accessor_name(&self) -> Option<&Ident> {
    self.borrowed_accessor.as_ref()
  }
  /// The partial-borrowed accessor, if emitted.
  pub fn partial_borrowed_accessor_name(&self) -> Option<&Ident> {
    self.partial_borrowed_accessor.as_ref()
  }
  /// The field writer method, if emitted.
  pub fn encode_name(&self) -> Option<&Ident> {
    self.encode.as_ref()
  }
  /// The queued writer method, if emitted.
  pub fn fetch_name(&self) -> Option<&Ident> {
    self.fetch.as_ref()
  }
  /// The field reader variant, if emitted.
  pub fn decoder_variant(&self) -> Option<&Ident> {
    self.decoder_variant.as_ref()
  }
  /// The partial field reader variant, if emitted.
  pub fn partial_decoder_variant(&self) -> Option<&Ident> {
    self.partial_decoder_variant.as_ref()
  }
  pub(crate) fn source_type(&self) -> &Type {
    &self.source_type
  }
}

/// One actual flavor entry. Its emission backend is internal to the crate.
#[derive(Clone)]
pub struct FlavorPlan {
  name: &'static str,
  owned: Option<Ident>,
  partial: Option<Ident>,
  borrowed: Option<Ident>,
  partial_borrowed: Option<Ident>,
  encoder: Option<Ident>,
  partial_encoder: Option<Ident>,
  decoder: Option<Ident>,
  partial_decoder: Option<Ident>,
  field_enum: Option<Ident>,
  partial_field_enum: Option<Ident>,
  retain_builder: Option<Ident>,
  fields: Vec<FlavorFieldNames>,
  backend: Rc<dyn crate::emit::FlavorEmitter>,
}

impl fmt::Debug for FlavorPlan {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.debug_struct("FlavorPlan")
      .field("name", &self.name)
      .field("owned", &self.owned)
      .field("fields", &self.fields)
      .finish()
  }
}

impl FlavorPlan {
  /// The flavor's name.
  pub const fn name(&self) -> &'static str {
    self.name
  }
  /// The owned shape used by this flavor.
  pub fn owned_shape_name(&self) -> Option<&Ident> {
    self.owned.as_ref()
  }
  /// The partial owned shape, if emitted.
  pub fn partial_shape_name(&self) -> Option<&Ident> {
    self.partial.as_ref()
  }
  /// The borrowed shape, if emitted.
  pub fn borrowed_shape_name(&self) -> Option<&Ident> {
    self.borrowed.as_ref()
  }
  /// The partial borrowed shape, if emitted.
  pub fn partial_borrowed_shape_name(&self) -> Option<&Ident> {
    self.partial_borrowed.as_ref()
  }
  /// The field encoder, if emitted.
  pub fn encoder_name(&self) -> Option<&Ident> {
    self.encoder.as_ref()
  }
  /// The partial field encoder, if emitted.
  pub fn partial_encoder_name(&self) -> Option<&Ident> {
    self.partial_encoder.as_ref()
  }
  /// The field decoder, if emitted.
  pub fn decoder_name(&self) -> Option<&Ident> {
    self.decoder.as_ref()
  }
  /// The partial field decoder, if emitted.
  pub fn partial_decoder_name(&self) -> Option<&Ident> {
    self.partial_decoder.as_ref()
  }
  /// The whole field enum, if emitted.
  pub fn field_enum_name(&self) -> Option<&Ident> {
    self.field_enum.as_ref()
  }
  /// The partial field enum, if emitted.
  pub fn partial_field_enum_name(&self) -> Option<&Ident> {
    self.partial_field_enum.as_ref()
  }
  /// The asynchronous selector-condition builder, if emitted.
  pub fn retain_builder_name(&self) -> Option<&Ident> {
    self.retain_builder.as_ref()
  }
  /// Field names for this flavor, in the same order as the common fields.
  pub fn fields(&self) -> &[FlavorFieldNames] {
    &self.fields
  }
  pub(crate) fn backend(&self) -> &dyn crate::emit::FlavorEmitter {
    self.backend.as_ref()
  }
  fn new(
    name: &'static str,
    owned: Option<Ident>,
    fields: &[FieldPlan],
    backend: Rc<dyn crate::emit::FlavorEmitter>,
  ) -> Self {
    let fields = fields
      .iter()
      .map(|field| FlavorFieldNames {
        ident: field.ident.clone(),
        source_type: field.rust_type.clone(),
        owned: None,
        partial: None,
        borrowed_accessor: None,
        partial_borrowed_accessor: None,
        encode: None,
        fetch: None,
        decoder_variant: None,
        partial_decoder_variant: None,
      })
      .collect();
    Self {
      name,
      owned,
      partial: None,
      borrowed: None,
      partial_borrowed: None,
      encoder: None,
      partial_encoder: None,
      decoder: None,
      partial_decoder: None,
      field_enum: None,
      partial_field_enum: None,
      retain_builder: None,
      fields,
      backend,
    }
  }
  fn message(
    ident: &Ident,
    fields: &[FieldPlan],
    shapes: Shapes,
    borrowed_declaration: bool,
    selector: bool,
    field_codecs: bool,
    full: bool,
  ) -> Self {
    let mut plan = Self::new(
      "sheer",
      (full && !borrowed_declaration).then(|| ident.clone()),
      fields,
      Rc::new(crate::sheer::SheerEmitter),
    );
    if !full {
      return plan;
    }
    let base = bare_ident(ident);
    let name = |form: GeneratedForm| form.ident(&base, ident.span());
    if borrowed_declaration {
      plan.borrowed = Some(ident.clone());
    } else {
      plan.partial = shapes.partial().then(|| name(GeneratedForm::Partial));
      plan.borrowed = shapes.borrowed().then(|| name(GeneratedForm::Ref));
      plan.partial_borrowed = shapes
        .partial_borrowed()
        .then(|| name(GeneratedForm::PartialRef));
      for (names, field) in plan.fields.iter_mut().zip(fields) {
        names.owned = Some(field.ident.clone());
        names.partial = shapes.partial().then(|| field.ident.clone());
        names.borrowed_accessor = shapes.borrowed().then(|| field.ident.clone());
        names.partial_borrowed_accessor = shapes.partial_borrowed().then(|| field.ident.clone());
      }
    }
    plan.retain_builder = selector.then(|| name(GeneratedForm::Retain));
    if field_codecs {
      plan.encoder = Some(name(GeneratedForm::Encoder));
      plan.decoder = Some(name(GeneratedForm::Decoder));
      plan.field_enum = Some(name(GeneratedForm::Field));
      if shapes.partial() {
        plan.partial_encoder = Some(name(GeneratedForm::PartialEncoder));
        plan.partial_decoder = Some(name(GeneratedForm::PartialDecoder));
        plan.partial_field_enum = Some(name(GeneratedForm::PartialField));
      }
      for (names, field) in plan.fields.iter_mut().zip(fields) {
        let base = bare_ident(&field.ident);
        names.encode = Some(format_ident!("encode_{}", base, span = field.ident.span()));
        names.fetch = Some(format_ident!("fetch_{}", base, span = field.ident.span()));
        names.decoder_variant = index_variant(&field.ident);
        if shapes.partial() {
          names.partial_decoder_variant = index_variant(&field.ident);
        }
      }
    }
    plan
  }
  #[cfg(test)]
  pub(crate) fn new_test(
    name: &'static str,
    owned: Option<Ident>,
    fields: &[FieldPlan],
    backend: Rc<dyn crate::emit::FlavorEmitter>,
  ) -> Self {
    Self::new(name, owned, fields, backend)
  }
}

/// A validated message and the flavor entries actually sent to emission.
#[derive(Clone, Debug)]
pub struct Plan {
  item: PlanItem,
  ident: Ident,
  visibility: Visibility,
  fields: Vec<FieldPlan>,
  skipped: Vec<SkippedFieldPlan>,
  declaration_order: Vec<DeclarationIndex>,
  tags: Vec<u32>,
  selector: Option<Ident>,
  index: Option<Ident>,
  flavors: Vec<FlavorPlan>,
  runtime_path_hint: Option<Path>,
  shapes: Shapes,
  explicit_shapes: bool,
  deny_unknown_fields: bool,
  field_codecs: bool,
  atomic: bool,
  unsupported: Option<PlanError>,
  default_guards: Vec<DefaultGuard>,
  blocking_default: Option<usize>,
}

impl Plan {
  /// The checked declaration kind and its specific facts.
  pub fn item(&self) -> &PlanItem {
    &self.item
  }
  /// The original message identifier.
  pub fn ident(&self) -> &Ident {
    &self.ident
  }
  /// Its declared visibility.
  pub fn visibility(&self) -> &Visibility {
    &self.visibility
  }
  /// Fields in ascending tag order.
  pub fn fields(&self) -> &[FieldPlan] {
    &self.fields
  }
  /// Fields in their original declaration order.
  pub fn declaration_fields(&self) -> impl Iterator<Item = DeclarationField<'_>> {
    self.declaration_order.iter().map(|index| match *index {
      DeclarationIndex::Kept(index) => DeclarationField::Kept(&self.fields[index]),
      DeclarationIndex::Skipped(index) => DeclarationField::Skipped(&self.skipped[index]),
    })
  }
  /// All tag numbers, including reservations.
  pub fn tags(&self) -> &[u32] {
    &self.tags
  }
  /// The generated selector type.
  pub fn selector_name(&self) -> Option<&Ident> {
    self.selector.as_ref()
  }
  /// The generated selector index type.
  pub fn index_name(&self) -> Option<&Ident> {
    self.index.as_ref()
  }
  /// The actual flavor entries consumed by the emitter.
  pub fn flavors(&self) -> &[FlavorPlan] {
    &self.flavors
  }
  /// The eager shapes selected for this message.
  pub fn shapes(&self) -> Option<Shapes> {
    matches!(&self.item, PlanItem::Message(_)).then_some(self.shapes)
  }
  /// Whether the shape selection was specified explicitly.
  pub const fn has_explicit_shapes(&self) -> bool {
    self.explicit_shapes
  }
  /// Whether this message always refuses unknown fields.
  pub const fn deny_unknown_fields(&self) -> bool {
    self.deny_unknown_fields
  }
  /// Whether field-by-field codecs were requested.
  pub const fn field_codecs(&self) -> bool {
    self.field_codecs
  }
  /// Whether an owned declaration was explicitly selected without partial shapes.
  pub const fn atomic(&self) -> bool {
    self.atomic
  }
  /// Checks whether a full codec can be emitted for this plan.
  ///
  /// # Errors
  ///
  /// The declaration is supported only for declaration emission.
  pub fn require_full(&self) -> Result<(), PlanError> {
    match &self.unsupported {
      Some(error) => Err(error.clone()),
      None => Ok(()),
    }
  }
  /// Effective-marker guards for fields with defaults.
  pub fn default_guards(&self) -> &[DefaultGuard] {
    &self.default_guards
  }
  /// A default whose unsupported field requires a guarded refusal, if any.
  pub fn blocking_default(&self) -> Option<&DefaultGuard> {
    self
      .blocking_default
      .and_then(|index| self.default_guards.get(index))
  }
  /// A runtime path requested by an input attribute, for the emitter's options.
  pub fn runtime_path_hint(&self) -> Option<&Path> {
    self.runtime_path_hint.as_ref()
  }
  /// The selector's place-bitset width in bytes.
  pub fn selector_bytes(&self) -> usize {
    self.tags.len() / 8 + 1
  }
  /// The reader's place-bitset width in words.
  pub fn reader_words(&self) -> usize {
    self.tags.len().div_ceil(64)
  }
  #[cfg(test)]
  pub(crate) fn push_test_flavor(&mut self, flavor: FlavorPlan) {
    self.flavors.push(flavor);
  }
}

/// A field input passed to [`MessageBuilder::push`].
#[derive(Clone, Debug)]
pub struct FieldDraft {
  ident: Ident,
  visibility: Visibility,
  rust_type: Type,
  docs: Vec<String>,
  kind: FieldKind,
  options: FieldOptions,
  tag: u32,
  tag_span: Span,
}

impl FieldDraft {
  /// Starts a field from its Rust identifier, visibility, type, wire tag, and kind.
  pub fn new(
    ident: Ident,
    visibility: Visibility,
    rust_type: Type,
    tag: u32,
    kind: FieldKind,
  ) -> Self {
    Self {
      ident,
      visibility,
      rust_type,
      docs: Vec::new(),
      kind,
      options: FieldOptions::default(),
      tag,
      tag_span: Span::call_site(),
    }
  }
  /// Attaches documentation lines from the source field.
  pub fn with_docs(mut self, docs: Vec<String>) -> Self {
    self.docs = docs;
    self
  }
  /// Attaches representation and delivery options.
  pub fn with_options(mut self, options: FieldOptions) -> Self {
    self.options = options;
    self
  }
  /// Attaches the source span of the wire tag for emitted compile-time tag checks.
  pub fn with_tag_span(mut self, span: Span) -> Self {
    self.tag_span = span;
    self
  }
}

struct DraftField {
  name: String,
  ident: Option<Ident>,
  visibility: Visibility,
  rust_type: Type,
  docs: Vec<String>,
  kind: FieldKind,
  options: FieldOptions,
  tag: u32,
  tag_span: Span,
  declaration_order: usize,
  type_facts: Option<TypeFacts>,
}

struct DraftSkipped {
  name: String,
  ident: Option<Ident>,
  visibility: Visibility,
  rust_type: Type,
  declaration_order: usize,
}

struct Draft {
  name: String,
  ident: Option<Ident>,
  visibility: Visibility,
  fields: Vec<DraftField>,
  skipped: Vec<DraftSkipped>,
  reserved: Vec<u32>,
  field_codecs: bool,
  duplicate_field_codecs: bool,
  shapes: Option<Shapes>,
  duplicate_shapes: bool,
  deny_unknown_fields: bool,
  duplicate_deny_unknown_fields: bool,
  borrowed: bool,
  duplicate_borrowed: bool,
  generics: syn::Generics,
  generics_set: bool,
  duplicate_generics: bool,
  allocator: AllocatorMode,
  allocator_set: bool,
  duplicate_allocator: bool,
  equivalent: Option<Path>,
  duplicate_equivalent: bool,
  interface: Option<Vec<Path>>,
  duplicate_interface: bool,
  id: Option<u32>,
  needs: Vec<Path>,
  needs_set: bool,
  keep_source: bool,
  lazy: bool,
  unknown_inline: Option<u32>,
  duplicate_option: Option<(&'static str, &'static str)>,
  runtime_path_hint: Option<Path>,
}

/// Builds a plan without attributes or a procedural macro.
pub struct MessageBuilder {
  draft: Draft,
}

impl MessageBuilder {
  /// Starts a message. Invalid Rust names are reported by [`build`](Self::build).
  pub fn new(name: impl Into<String>, visibility: Visibility) -> Self {
    Self {
      draft: Draft {
        name: name.into(),
        ident: None,
        visibility,
        fields: Vec::new(),
        skipped: Vec::new(),
        reserved: Vec::new(),
        field_codecs: false,
        duplicate_field_codecs: false,
        shapes: None,
        duplicate_shapes: false,
        deny_unknown_fields: false,
        duplicate_deny_unknown_fields: false,
        borrowed: false,
        duplicate_borrowed: false,
        generics: syn::Generics::default(),
        generics_set: false,
        duplicate_generics: false,
        allocator: AllocatorMode::Global,
        allocator_set: false,
        duplicate_allocator: false,
        equivalent: None,
        duplicate_equivalent: false,
        interface: None,
        duplicate_interface: false,
        id: None,
        needs: Vec::new(),
        needs_set: false,
        keep_source: false,
        lazy: false,
        unknown_inline: None,
        duplicate_option: None,
        runtime_path_hint: None,
      },
    }
  }
  /// Starts a message from an already-parsed Rust identifier and visibility.
  pub fn at(ident: Ident, visibility: Visibility) -> Self {
    let mut builder = Self::new(bare_ident(&ident), visibility);
    builder.draft.ident = Some(ident);
    builder
  }
  /// Adds a field built as a [`FieldDraft`].
  pub fn push(mut self, field: FieldDraft) -> Self {
    let declaration_order = self.draft.fields.len() + self.draft.skipped.len();
    self.draft.fields.push(DraftField {
      name: bare_ident(&field.ident),
      ident: Some(field.ident),
      visibility: field.visibility,
      rust_type: field.rust_type,
      docs: field.docs,
      kind: field.kind,
      options: field.options,
      tag: field.tag,
      tag_span: field.tag_span,
      declaration_order,
      type_facts: None,
    });
    self
  }
  /// Adds a field with its Rust type, tag and supported kind.
  pub fn field(
    mut self,
    name: impl Into<String>,
    visibility: Visibility,
    rust_type: Type,
    tag: u32,
    kind: FieldKind,
  ) -> Self {
    let declaration_order = self.draft.fields.len() + self.draft.skipped.len();
    self.draft.fields.push(DraftField {
      name: name.into(),
      ident: None,
      visibility,
      rust_type,
      docs: Vec::new(),
      kind,
      options: FieldOptions::default(),
      tag,
      tag_span: Span::call_site(),
      declaration_order,
      type_facts: None,
    });
    self
  }
  /// Adds a field with a default function.
  pub fn field_with_default(
    mut self,
    name: impl Into<String>,
    visibility: Visibility,
    rust_type: Type,
    tag: u32,
    kind: FieldKind,
    default: Path,
  ) -> Self {
    let declaration_order = self.draft.fields.len() + self.draft.skipped.len();
    self.draft.fields.push(DraftField {
      name: name.into(),
      ident: None,
      visibility,
      rust_type,
      docs: Vec::new(),
      kind,
      options: FieldOptions::default().default_with(default),
      tag,
      tag_span: Span::call_site(),
      declaration_order,
      type_facts: None,
    });
    self
  }
  /// Adds a field with explicit representation and delivery options.
  pub fn field_with_options(
    mut self,
    name: impl Into<String>,
    visibility: Visibility,
    rust_type: Type,
    tag: u32,
    kind: FieldKind,
    options: FieldOptions,
  ) -> Self {
    let declaration_order = self.draft.fields.len() + self.draft.skipped.len();
    self.draft.fields.push(DraftField {
      name: name.into(),
      ident: None,
      visibility,
      rust_type,
      docs: Vec::new(),
      kind,
      options,
      tag,
      tag_span: Span::call_site(),
      declaration_order,
      type_facts: None,
    });
    self
  }
  /// Adds a source field that is omitted from the wire.
  pub fn skipped_field(
    mut self,
    name: impl Into<String>,
    visibility: Visibility,
    rust_type: Type,
  ) -> Self {
    let declaration_order = self.draft.fields.len() + self.draft.skipped.len();
    self.draft.skipped.push(DraftSkipped {
      name: name.into(),
      ident: None,
      visibility,
      rust_type,
      declaration_order,
    });
    self
  }
  /// Adds an omitted source field from an already-parsed Rust identifier.
  pub fn skip_ident(mut self, ident: Ident, visibility: Visibility, rust_type: Type) -> Self {
    let declaration_order = self.draft.fields.len() + self.draft.skipped.len();
    self.draft.skipped.push(DraftSkipped {
      name: bare_ident(&ident),
      ident: Some(ident),
      visibility,
      rust_type,
      declaration_order,
    });
    self
  }
  /// Reserves a former tag.
  pub fn reserve(mut self, tag: u32) -> Self {
    self.draft.reserved.push(tag);
    self
  }
  /// Requests field codecs.
  pub fn field_codecs(mut self) -> Self {
    if self.draft.field_codecs {
      self.draft.duplicate_field_codecs = true;
    } else {
      self.draft.field_codecs = true;
    }
    self
  }
  /// Selects the message's eager shapes.
  pub fn shapes(mut self, shapes: Shapes) -> Self {
    if self.draft.shapes.is_some() {
      self.draft.duplicate_shapes = true;
    } else {
      self.draft.shapes = Some(shapes);
    }
    self
  }
  /// Always refuses fields unknown to this message.
  pub fn deny_unknown_fields(mut self) -> Self {
    if self.draft.deny_unknown_fields {
      self.draft.duplicate_deny_unknown_fields = true;
    } else {
      self.draft.deny_unknown_fields = true;
    }
    self
  }
  /// Supplies declaration parameters and predicates.
  pub fn generics(mut self, generics: syn::Generics) -> Self {
    if self.draft.generics_set {
      self.draft.duplicate_generics = true;
    } else {
      self.draft.generics = generics;
      self.draft.generics_set = true;
    }
    self
  }
  /// Selects the message's allocator mode.
  pub fn allocator(mut self, allocator: AllocatorMode) -> Self {
    if self.draft.allocator_set {
      self.draft.duplicate_allocator = true;
    } else {
      self.draft.allocator = allocator;
      self.draft.allocator_set = true;
    }
    self
  }
  /// Marks the declaration as one that borrows from its input. Lent lifetimes and readability
  /// are inferred from its fields.
  pub fn borrowed(mut self) -> Self {
    if self.draft.borrowed {
      self.draft.duplicate_borrowed = true;
    } else {
      self.draft.borrowed = true;
    }
    self
  }
  /// Uses another message's representation.
  pub fn equivalent(mut self, target: Path) -> Self {
    if self.draft.equivalent.is_some() {
      self.draft.duplicate_equivalent = true;
    } else {
      self.draft.equivalent = Some(target);
    }
    self
  }
  /// Declares interface common fields and their implementors.
  pub fn interface(mut self, implementors: Vec<Path>) -> Self {
    if self.draft.interface.is_some() {
      self.draft.duplicate_interface = true;
    } else {
      self.draft.interface = Some(implementors);
    }
    self
  }
  /// Sets the message's numeric id.
  pub fn id(mut self, id: u32) -> Self {
    if self.draft.id.is_some() {
      self.draft.duplicate_option = Some(("id", "id was specified twice"));
    } else {
      self.draft.id = Some(id);
    }
    self
  }
  /// Carries allocator requirements for the named types.
  pub fn needs(mut self, needs: Vec<Path>) -> Self {
    if self.draft.needs_set {
      self.draft.duplicate_option = Some(("needs", "needs was specified twice"));
    } else {
      self.draft.needs = needs;
      self.draft.needs_set = true;
    }
    self
  }
  /// Retains original sources.
  pub fn keep_source(mut self) -> Self {
    if self.draft.keep_source {
      self.draft.duplicate_option = Some(("keep_source", "source retention was requested twice"));
    } else {
      self.draft.keep_source = true;
    }
    self
  }
  /// Requests lazy shapes.
  pub fn lazy(mut self) -> Self {
    if self.draft.lazy {
      self.draft.duplicate_option = Some(("lazy", "lazy shapes were requested twice"));
    } else {
      self.draft.lazy = true;
    }
    self
  }
  /// Sets the inline capacity for unknown data.
  pub fn unknown_inline(mut self, capacity: u32) -> Self {
    if self.draft.unknown_inline.is_some() {
      self.draft.duplicate_option = Some((
        "unknown_inline",
        "unknown inline capacity was specified twice",
      ));
    } else {
      self.draft.unknown_inline = Some(capacity);
    }
    self
  }
  /// Sets the runtime crate path hint for emitted code. A second call replaces the first.
  pub fn crate_path(mut self, path: Path) -> Self {
    self.draft.runtime_path_hint = Some(path);
    self
  }
  /// Validates the complete message.
  ///
  /// # Errors
  ///
  /// A name, type, tag, reservation or requested feature is not supported.
  pub fn build(self) -> Result<Plan, PlanError> {
    validate(self.draft)
  }
}

struct DraftVariant {
  name: String,
  ident: Option<Ident>,
  number: Option<i64>,
  payloads: Vec<Type>,
  unknown: bool,
}

/// Builds a numbered enum without attributes.
pub struct EnumBuilder {
  name: String,
  ident: Option<Ident>,
  visibility: Visibility,
  generics: syn::Generics,
  repr: EnumRepr,
  variants: Vec<DraftVariant>,
  runtime_path_hint: Option<Path>,
}

impl EnumBuilder {
  /// Starts an enum with its integer representation.
  pub fn new(name: impl Into<String>, visibility: Visibility, repr: EnumRepr) -> Self {
    Self {
      name: name.into(),
      ident: None,
      visibility,
      generics: syn::Generics::default(),
      repr,
      variants: Vec::new(),
      runtime_path_hint: None,
    }
  }
  /// Starts an enum from an already-parsed Rust identifier.
  pub fn at(ident: Ident, visibility: Visibility, repr: EnumRepr) -> Self {
    let mut builder = Self::new(bare_ident(&ident), visibility, repr);
    builder.ident = Some(ident);
    builder
  }
  /// Supplies declaration parameters and predicates. A second call replaces the first.
  pub fn generics(mut self, generics: syn::Generics) -> Self {
    self.generics = generics;
    self
  }
  /// Adds a named number.
  pub fn variant(mut self, name: impl Into<String>, number: i64) -> Self {
    self.variants.push(DraftVariant {
      name: name.into(),
      ident: None,
      number: Some(number),
      payloads: Vec::new(),
      unknown: false,
    });
    self
  }
  /// Adds a named number from an already-parsed Rust identifier.
  pub fn variant_at(mut self, ident: Ident, number: i64) -> Self {
    self.variants.push(DraftVariant {
      name: bare_ident(&ident),
      ident: Some(ident),
      number: Some(number),
      payloads: Vec::new(),
      unknown: false,
    });
    self
  }
  /// Adds the unknown-number variant and opens the enum.
  pub fn unknown(mut self, name: impl Into<String>, payload: Type) -> Self {
    self.variants.push(DraftVariant {
      name: name.into(),
      ident: None,
      number: None,
      payloads: vec![payload],
      unknown: true,
    });
    self
  }
  /// Adds the unknown-number variant from an already-parsed Rust identifier.
  pub fn unknown_at(mut self, ident: Ident, payload: Type) -> Self {
    self.variants.push(DraftVariant {
      name: bare_ident(&ident),
      ident: Some(ident),
      number: None,
      payloads: vec![payload],
      unknown: true,
    });
    self
  }
  /// Sets the runtime crate path hint for emitted code. A second call replaces the first.
  pub fn crate_path(mut self, path: Path) -> Self {
    self.runtime_path_hint = Some(path);
    self
  }
  /// Validates the enum.
  ///
  /// # Errors
  ///
  /// A name, number, representation or unknown variant is invalid.
  pub fn build(self) -> Result<Plan, PlanError> {
    validate_enum(self)
  }
}

/// Builds a numbered union without attributes.
pub struct UnionBuilder {
  name: String,
  ident: Option<Ident>,
  visibility: Visibility,
  generics: syn::Generics,
  allocator: AllocatorMode,
  variants: Vec<DraftVariant>,
  reserved: Vec<u32>,
  runtime_path_hint: Option<Path>,
  duplicate: Option<(&'static str, &'static str)>,
  generics_set: bool,
  allocator_set: bool,
  borrowed_set: bool,
}

impl UnionBuilder {
  /// Starts a union.
  pub fn new(name: impl Into<String>, visibility: Visibility) -> Self {
    Self {
      name: name.into(),
      ident: None,
      visibility,
      generics: syn::Generics::default(),
      allocator: AllocatorMode::Global,
      variants: Vec::new(),
      reserved: Vec::new(),
      runtime_path_hint: None,
      duplicate: None,
      generics_set: false,
      allocator_set: false,
      borrowed_set: false,
    }
  }
  /// Starts a union from an already-parsed Rust identifier.
  pub fn at(ident: Ident, visibility: Visibility) -> Self {
    let mut builder = Self::new(bare_ident(&ident), visibility);
    builder.ident = Some(ident);
    builder
  }
  /// Supplies declaration parameters and predicates.
  pub fn generics(mut self, generics: syn::Generics) -> Self {
    if self.generics_set {
      self.duplicate = Some(("generics", "parameters were specified twice"));
    } else {
      self.generics = generics;
      self.generics_set = true;
    }
    self
  }
  /// Selects the union's allocator mode.
  pub fn allocator(mut self, allocator: AllocatorMode) -> Self {
    if self.allocator_set {
      self.duplicate = Some(("allocator", "allocator was requested twice"));
    } else {
      self.allocator = allocator;
      self.allocator_set = true;
    }
    self
  }
  /// Adds a numbered member with its payload type.
  pub fn member(mut self, name: impl Into<String>, number: u32, payload: Type) -> Self {
    self.variants.push(DraftVariant {
      name: name.into(),
      ident: None,
      number: Some(i64::from(number)),
      payloads: vec![payload],
      unknown: false,
    });
    self
  }
  /// Adds a numbered member from an already-parsed Rust identifier.
  pub fn member_at(mut self, ident: Ident, number: u32, payload: Type) -> Self {
    self.variants.push(DraftVariant {
      name: bare_ident(&ident),
      ident: Some(ident),
      number: Some(i64::from(number)),
      payloads: vec![payload],
      unknown: false,
    });
    self
  }
  /// Adds the unknown member and opens the union.
  pub fn unknown(mut self, name: impl Into<String>, payloads: Vec<Type>) -> Self {
    self.variants.push(DraftVariant {
      name: name.into(),
      ident: None,
      number: None,
      payloads,
      unknown: true,
    });
    self
  }
  /// Adds the unknown member from an already-parsed Rust identifier.
  pub fn unknown_at(mut self, ident: Ident, payloads: Vec<Type>) -> Self {
    self.variants.push(DraftVariant {
      name: bare_ident(&ident),
      ident: Some(ident),
      number: None,
      payloads,
      unknown: true,
    });
    self
  }
  /// Reserves a former member number.
  pub fn reserve(mut self, number: u32) -> Self {
    self.reserved.push(number);
    self
  }
  /// Marks the union as one that borrows from its input. Lent lifetimes and readability are
  /// inferred from its member payloads.
  pub fn borrowed(mut self) -> Self {
    if self.borrowed_set {
      self.duplicate = Some(("borrowed", "borrowing was specified twice"));
    } else {
      self.borrowed_set = true;
    }
    self
  }
  /// Sets the runtime crate path hint for emitted code. A second call replaces the first.
  pub fn crate_path(mut self, path: Path) -> Self {
    self.runtime_path_hint = Some(path);
    self
  }
  /// Validates the union.
  ///
  /// # Errors
  ///
  /// A name, member number, reservation or payload is invalid.
  pub fn build(self) -> Result<Plan, PlanError> {
    validate_union(self)
  }
}

fn validate_enum(mut draft: EnumBuilder) -> Result<Plan, PlanError> {
  let ident = check_rust_ident(draft.ident.take(), &draft.name)
    .ok_or_else(|| PlanError::new(&draft.name, Site::Item, Rule::InvalidTypeName))?;
  if is_reserved_name(&bare_ident(&ident)) {
    return Err(PlanError::new(&draft.name, Site::Item, Rule::ReservedName));
  }
  if let Some(path) = &mut draft.runtime_path_hint {
    *path = resolve_self_path(path, &ident);
  }
  let mut names = BTreeSet::new();
  let mut numbers = BTreeSet::new();
  let mut unknown = false;
  let mut variants = Vec::new();
  for variant in draft.variants {
    let name = check_rust_ident(variant.ident, &variant.name).ok_or_else(|| {
      PlanError::new(
        &draft.name,
        Site::Variant(variant.name.clone()),
        Rule::InvalidVariantName,
      )
    })?;
    let variant_plain = bare_ident(&name);
    if is_reserved_name(&variant_plain) {
      return Err(PlanError::new(
        &draft.name,
        Site::Variant(variant_plain),
        Rule::ReservedName,
      ));
    }
    if !names.insert(variant_plain) {
      return Err(PlanError::new(
        &draft.name,
        Site::Variant(variant.name),
        Rule::DuplicateVariantName,
      ));
    }
    if variant.unknown {
      if unknown {
        return Err(PlanError::new(
          &draft.name,
          Site::Variant(variant.name),
          Rule::DuplicateUnknownVariant,
        ));
      }
      if variant.number.is_some()
        || variant.payloads.len() != 1
        || inspect_type(
          &variant.payloads[0],
          &FieldOptions::default(),
          &draft.generics,
        )
        .wrong_primitive_repr(draft.repr)
      {
        return Err(PlanError::new(
          &draft.name,
          Site::Variant(variant.name),
          Rule::UnknownEnumVariantShape,
        ));
      }
      unknown = true;
    } else {
      let number = variant.number.ok_or_else(|| {
        PlanError::new(
          &draft.name,
          Site::Variant(variant.name.clone()),
          Rule::MissingEnumNumber,
        )
      })?;
      if !variant.payloads.is_empty() || !draft.repr.accepts(number) || !numbers.insert(number) {
        return Err(PlanError::new(
          &draft.name,
          Site::Variant(variant.name),
          Rule::InvalidEnumNumber,
        ));
      }
    }
    variants.push(VariantPlan {
      ident: name,
      number: variant.number,
      payloads: variant.payloads,
      unknown: variant.unknown,
    });
  }
  let unsupported = (!draft.generics.params.is_empty() || draft.generics.where_clause.is_some())
    .then(|| PlanError::new(&draft.name, Site::Item, Rule::UnsupportedEnumCodec));
  let flavor = FlavorPlan::new(
    "sheer",
    unsupported.is_none().then(|| ident.clone()),
    &[],
    Rc::new(crate::sheer::SheerEmitter),
  );
  Ok(Plan {
    item: PlanItem::Enum(EnumPlan {
      generics: draft.generics,
      repr: draft.repr,
      variants,
      open: unknown,
    }),
    ident,
    visibility: draft.visibility,
    fields: Vec::new(),
    skipped: Vec::new(),
    declaration_order: Vec::new(),
    tags: Vec::new(),
    selector: None,
    index: None,
    flavors: vec![flavor],
    runtime_path_hint: draft.runtime_path_hint,
    shapes: Shapes::whole(false),
    explicit_shapes: false,
    deny_unknown_fields: false,
    field_codecs: false,
    atomic: false,
    unsupported,
    default_guards: Vec::new(),
    blocking_default: None,
  })
}

fn validate_union(mut draft: UnionBuilder) -> Result<Plan, PlanError> {
  if let Some((option, message)) = draft.duplicate {
    return Err(PlanError::new(
      &draft.name,
      Site::Option(option),
      Rule::DuplicateOption(message),
    ));
  }
  let ident = check_rust_ident(draft.ident.take(), &draft.name)
    .ok_or_else(|| PlanError::new(&draft.name, Site::Item, Rule::InvalidTypeName))?;
  if is_reserved_name(&bare_ident(&ident)) {
    return Err(PlanError::new(&draft.name, Site::Item, Rule::ReservedName));
  }
  if let AllocatorMode::Fixed(path) = &mut draft.allocator {
    *path = resolve_self_path(path, &ident);
  }
  if let Some(path) = &mut draft.runtime_path_hint {
    *path = resolve_self_path(path, &ident);
  }
  if let AllocatorMode::Parameter(parameter) = &draft.allocator {
    if !draft
      .generics
      .type_params()
      .any(|param| same_name(&param.ident, parameter))
    {
      return Err(PlanError::new(
        &draft.name,
        Site::Option("allocator"),
        Rule::AllocatorParameterUndeclared,
      ));
    }
    if !draft
      .variants
      .iter()
      .flat_map(|variant| &variant.payloads)
      .any(|ty| type_mentions_parameter(ty, parameter))
    {
      return Err(PlanError::new(
        &draft.name,
        Site::AllocatorParameter(bare_ident(parameter)),
        Rule::AllocatorParameterUnusedInMembers,
      ));
    }
  }
  let mut numbers = NumberTable::members();
  for &number in &draft.reserved {
    match numbers.reserve(i128::from(number)) {
      Ok(_) => {}
      Err(NumberFault::OutOfRange(_)) => {
        return Err(PlanError::new(
          &draft.name,
          Site::Reserved(number),
          Rule::ReservedMemberNumberNotPositive,
        ));
      }
      Err(NumberFault::DuplicateReserved(_)) => {
        return Err(PlanError::new(
          &draft.name,
          Site::Reserved(number),
          Rule::DuplicateReservedMemberNumber,
        ));
      }
      Err(NumberFault::Reserved(_) | NumberFault::Taken { .. }) => {
        unreachable!("reserve only produces range or duplicate faults")
      }
    }
  }
  if draft.borrowed_set {
    if draft.generics.lifetimes().next().is_none() {
      return Err(PlanError::new(
        &draft.name,
        Site::Item,
        Rule::BorrowedNeedsLifetime,
      ));
    }
  } else if draft.generics.lifetimes().next().is_some() {
    return Err(PlanError::new(
      &draft.name,
      Site::Item,
      Rule::LifetimesNeedBorrowing,
    ));
  }
  let mut names = BTreeSet::new();
  let mut unknown = false;
  let mut variants = Vec::new();
  let mut lent_idents = Vec::new();
  let mut unreadable = false;
  for variant in draft.variants {
    let name = check_rust_ident(variant.ident, &variant.name).ok_or_else(|| {
      PlanError::new(
        &draft.name,
        Site::Variant(variant.name.clone()),
        Rule::InvalidVariantName,
      )
    })?;
    let variant_plain = bare_ident(&name);
    if is_reserved_name(&variant_plain) {
      return Err(PlanError::new(
        &draft.name,
        Site::Variant(variant_plain),
        Rule::ReservedName,
      ));
    }
    if !names.insert(variant_plain) {
      return Err(PlanError::new(
        &draft.name,
        Site::Variant(variant.name),
        Rule::DuplicateVariantName,
      ));
    }
    for (index, payload) in variant.payloads.iter().enumerate() {
      let options = if variant.unknown && index == 1 {
        FieldOptions::default().layer(LayerPlan::new(LayerKind::Leaf(LeafKind::Bytes)))
      } else {
        FieldOptions::default()
      };
      let facts = inspect_type(payload, &options, &draft.generics);
      if !draft.borrowed_set && facts.has_reference() {
        return Err(PlanError::new(
          &draft.name,
          Site::Variant(variant.name.clone()),
          Rule::BorrowingFieldNeedsLifetime,
        ));
      }
      if draft.borrowed_set {
        for ident in facts.lent_lifetimes() {
          lent_idents.push(ident.clone());
        }
        if facts.unreadable_reference().is_some() {
          unreadable = true;
        }
      }
    }
    if variant.unknown {
      if unknown
        || variant.number.is_some()
        || variant.payloads.len() != 2
        || inspect_type(
          &variant.payloads[0],
          &FieldOptions::default(),
          &draft.generics,
        )
        .wrong_primitive_repr(EnumRepr::U32)
      {
        return Err(PlanError::new(
          &draft.name,
          Site::Variant(variant.name),
          Rule::UnknownUnionMemberShape,
        ));
      }
      unknown = true;
    } else {
      if variant.payloads.len() != 1 {
        return Err(PlanError::new(
          &draft.name,
          Site::Variant(variant.name),
          Rule::UnionMemberPayloadCount,
        ));
      }
      let payload = &variant.payloads[0];
      if union_member_parameter(payload, &draft.generics).is_some() {
        return Err(PlanError::new(
          &draft.name,
          Site::Variant(variant.name),
          Rule::UnionMemberBareParameter,
        ));
      }
      let number = variant.number.ok_or_else(|| {
        PlanError::new(
          &draft.name,
          Site::Variant(variant.name.clone()),
          Rule::MemberNumberNotPositive,
        )
      })?;
      match numbers.assign(i128::from(number), &variant.name) {
        Ok(_) => {}
        Err(NumberFault::OutOfRange(_)) => {
          return Err(PlanError::new(
            &draft.name,
            Site::Variant(variant.name),
            Rule::MemberNumberNotPositive,
          ));
        }
        Err(NumberFault::Reserved(_)) => {
          return Err(PlanError::new(
            &draft.name,
            Site::Variant(variant.name),
            Rule::MemberNumberReserved,
          ));
        }
        Err(NumberFault::Taken { .. }) => {
          return Err(PlanError::new(
            &draft.name,
            Site::Variant(variant.name),
            Rule::DuplicateMemberNumber,
          ));
        }
        Err(NumberFault::DuplicateReserved(_)) => {
          unreachable!("assign never produces duplicate-reserved")
        }
      }
    }
    variants.push(VariantPlan {
      ident: name,
      number: variant.number,
      payloads: variant.payloads,
      unknown: variant.unknown,
    });
  }
  let lent = if draft.borrowed_set {
    draft
      .generics
      .lifetimes()
      .filter(|param| {
        lent_idents
          .iter()
          .any(|ident| same_name(&param.lifetime, ident))
      })
      .map(|param| param.lifetime.clone())
      .collect()
  } else {
    Vec::new()
  };
  let unsupported = Some(PlanError::new(
    &draft.name,
    Site::Item,
    Rule::UnsupportedUnionCodec,
  ));
  let flavor = FlavorPlan::new("sheer", None, &[], Rc::new(crate::sheer::SheerEmitter));
  Ok(Plan {
    item: PlanItem::Union(UnionPlan {
      generics: draft.generics,
      allocator: draft.allocator,
      variants,
      lent,
      unreadable,
    }),
    ident,
    visibility: draft.visibility,
    fields: Vec::new(),
    skipped: Vec::new(),
    declaration_order: Vec::new(),
    tags: numbers.into_numbers(),
    selector: None,
    index: None,
    flavors: vec![flavor],
    runtime_path_hint: draft.runtime_path_hint,
    shapes: Shapes::whole(false),
    explicit_shapes: false,
    deny_unknown_fields: false,
    field_codecs: false,
    atomic: false,
    unsupported,
    default_guards: Vec::new(),
    blocking_default: None,
  })
}

fn index_variant(name: &Ident) -> Option<Ident> {
  let value = bare_ident(name)
    .split('_')
    .filter(|part| !part.is_empty())
    .map(|part| {
      let mut chars = part.chars();
      match chars.next() {
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
        None => String::new(),
      }
    })
    .collect::<String>();
  let mut ident = check_rust_ident(None, &value)?;
  ident.set_span(name.span());
  Some(ident)
}

fn validate(mut draft: Draft) -> Result<Plan, PlanError> {
  if draft.duplicate_field_codecs {
    return Err(PlanError::new(
      &draft.name,
      Site::Option("field_codecs"),
      Rule::DuplicateOption("field codecs were requested twice"),
    ));
  }
  if draft.duplicate_shapes {
    return Err(PlanError::new(
      &draft.name,
      Site::Option("shapes"),
      Rule::DuplicateOption("shapes were selected twice"),
    ));
  }
  if draft.duplicate_deny_unknown_fields {
    return Err(PlanError::new(
      &draft.name,
      Site::Option("deny_unknown_fields"),
      Rule::DuplicateOption("unknown-field policy was requested twice"),
    ));
  }
  if draft.duplicate_equivalent {
    return Err(PlanError::new(
      &draft.name,
      Site::Option("equivalent"),
      Rule::DuplicateOption("equivalent target was requested twice"),
    ));
  }
  if draft.duplicate_interface {
    return Err(PlanError::new(
      &draft.name,
      Site::Option("interface"),
      Rule::DuplicateOption("interface was specified twice"),
    ));
  }
  if draft.duplicate_allocator {
    return Err(PlanError::new(
      &draft.name,
      Site::Option("allocator"),
      Rule::DuplicateOption("allocator was requested twice"),
    ));
  }
  if draft.duplicate_generics {
    return Err(PlanError::new(
      &draft.name,
      Site::Option("generics"),
      Rule::DuplicateOption("parameters were specified twice"),
    ));
  }
  if draft.duplicate_borrowed {
    return Err(PlanError::new(
      &draft.name,
      Site::Option("borrowed"),
      Rule::DuplicateOption("borrowing was specified twice"),
    ));
  }
  if let Some((option, message)) = draft.duplicate_option {
    return Err(PlanError::new(
      &draft.name,
      Site::Option(option),
      Rule::DuplicateOption(message),
    ));
  }
  if draft.id == Some(0) {
    return Err(PlanError::new(
      &draft.name,
      Site::Option("id"),
      Rule::MessageIdNotPositive,
    ));
  }
  if draft.needs_set && draft.needs.is_empty() {
    return Err(PlanError::new(
      &draft.name,
      Site::Option("needs"),
      Rule::EmptyNeeds,
    ));
  }
  if !draft.needs.is_empty()
    && matches!(
      draft.allocator,
      AllocatorMode::Global | AllocatorMode::Fixed(_)
    )
  {
    return Err(PlanError::new(
      &draft.name,
      Site::Option("needs"),
      Rule::NeedsRequiresAllocator,
    ));
  }
  if draft
    .unknown_inline
    .is_some_and(|capacity| inline_capacity(i128::from(capacity)).is_none())
  {
    return Err(PlanError::new(
      &draft.name,
      Site::Option("unknown_inline"),
      Rule::InvalidUnknownInlineCapacity,
    ));
  }
  if let AllocatorMode::Parameter(parameter) = &draft.allocator {
    if !draft
      .generics
      .type_params()
      .any(|param| same_name(&param.ident, parameter))
    {
      return Err(PlanError::new(
        &draft.name,
        Site::Option("allocator"),
        Rule::AllocatorParameterUndeclared,
      ));
    }
    if !draft
      .fields
      .iter()
      .any(|field| type_mentions_parameter(&field.rust_type, parameter))
    {
      return Err(PlanError::new(
        &draft.name,
        Site::AllocatorParameter(bare_ident(parameter)),
        Rule::AllocatorParameterUnusedInFields,
      ));
    }
  }
  if draft.borrowed {
    if draft.generics.lifetimes().next().is_none() {
      return Err(PlanError::new(
        &draft.name,
        Site::Item,
        Rule::BorrowedNeedsLifetime,
      ));
    }
  } else if draft.generics.lifetimes().next().is_some() {
    return Err(PlanError::new(
      &draft.name,
      Site::Item,
      Rule::LifetimesNeedBorrowing,
    ));
  }
  if draft.borrowed {
    let owned_only = if draft.lazy {
      Some("lazy")
    } else if draft.keep_source {
      Some("keep_source")
    } else if draft.unknown_inline.is_some() {
      Some("unknown_inline")
    } else {
      None
    };
    if let Some(option) = owned_only {
      return Err(PlanError::new(
        &draft.name,
        Site::Option(option),
        Rule::OptionRequiresOwned,
      ));
    }
  }
  if draft.interface.is_some()
    && (draft.field_codecs
      || draft.shapes.is_some()
      || draft.deny_unknown_fields
      || draft.equivalent.is_some()
      || draft.id.is_some()
      || draft.borrowed)
  {
    return Err(PlanError::new(
      &draft.name,
      Site::Item,
      Rule::InvalidInterfaceOptions,
    ));
  }
  let explicit_shapes = draft.shapes.is_some();
  let shapes = draft.shapes.unwrap_or(if draft.borrowed {
    Shapes {
      owned: false,
      borrowed: true,
      partial: false,
      partial_borrowed: false,
    }
  } else {
    Shapes {
      owned: true,
      borrowed: true,
      partial: true,
      partial_borrowed: true,
    }
  });
  if draft.borrowed
    && (shapes.owned || !shapes.borrowed || shapes.partial || shapes.partial_borrowed)
  {
    return Err(PlanError::new(
      &draft.name,
      Site::Option("shapes"),
      Rule::BorrowedShapesOnly,
    ));
  }
  if !draft.borrowed && !shapes.owned {
    return Err(PlanError::new(
      &draft.name,
      Site::Option("shapes"),
      Rule::OwnedShapeRequired,
    ));
  }
  let ident = check_rust_ident(draft.ident.take(), &draft.name)
    .ok_or_else(|| PlanError::new(&draft.name, Site::Item, Rule::InvalidTypeName))?;
  if is_reserved_name(&bare_ident(&ident)) {
    return Err(PlanError::new(&draft.name, Site::Item, Rule::ReservedName));
  }
  if let Some(target) = &mut draft.equivalent {
    *target = resolve_self_path(target, &ident);
  }
  if let Some(implementors) = &mut draft.interface {
    for path in implementors {
      *path = resolve_self_path(path, &ident);
    }
  }
  for path in &mut draft.needs {
    *path = resolve_self_path(path, &ident);
  }
  if let AllocatorMode::Fixed(path) = &mut draft.allocator {
    *path = resolve_self_path(path, &ident);
  }
  if let Some(path) = &mut draft.runtime_path_hint {
    *path = resolve_self_path(path, &ident);
  }
  for field in &mut draft.fields {
    if let Some((default, _)) = &mut field.options.default {
      *default = resolve_self_path(default, &ident);
    }
    resolve_self_layer(&mut field.options.layer, &ident);
  }
  let type_params: Vec<String> = draft
    .generics
    .type_params()
    .map(|param| bare_ident(&param.ident))
    .collect();
  for path in &draft.needs {
    if is_projected_type_param_path(path, &type_params) {
      return Err(PlanError::new(
        &draft.name,
        Site::Option("needs"),
        Rule::NeedsBareParameter,
      ));
    }
  }
  if let Some(implementors) = &draft.interface {
    for path in implementors {
      if is_projected_type_param_path(path, &type_params) {
        return Err(PlanError::new(
          &draft.name,
          Site::Option("interface"),
          Rule::InterfaceImplementorBareParameter,
        ));
      }
    }
  }
  let mut tags = NumberTable::tags();
  for &tag in &draft.reserved {
    match tags.reserve(i128::from(tag)) {
      Ok(_) => {}
      Err(NumberFault::OutOfRange(_)) => {
        return Err(PlanError::new(
          &draft.name,
          Site::Reserved(tag),
          Rule::ReservedTagOutOfRange(tag),
        ));
      }
      Err(NumberFault::DuplicateReserved(_)) => {
        return Err(PlanError::new(
          &draft.name,
          Site::Reserved(tag),
          Rule::DuplicateReservedTag(tag),
        ));
      }
      Err(NumberFault::Reserved(_) | NumberFault::Taken { .. }) => {
        unreachable!("reserve only produces range or duplicate faults")
      }
    }
  }
  let mut names = BTreeSet::new();
  for field in &mut draft.fields {
    let field_ident = check_rust_ident(field.ident.take(), &field.name).ok_or_else(|| {
      PlanError::new(
        &draft.name,
        Site::Field {
          name: field.name.clone(),
          part: FieldSitePart::Name,
        },
        Rule::InvalidFieldName,
      )
    })?;
    field.name = bare_ident(&field_ident);
    if is_reserved_name(&field.name) {
      return Err(PlanError::new(
        &draft.name,
        Site::Field {
          name: field.name.clone(),
          part: FieldSitePart::Name,
        },
        Rule::ReservedName,
      ));
    }
    if !names.insert(field.name.clone()) {
      return Err(PlanError::new(
        &draft.name,
        Site::Field {
          name: field.name.clone(),
          part: FieldSitePart::Name,
        },
        Rule::DuplicateFieldName,
      ));
    }
    if let Some(message) = field
      .options
      .duplicate
      .or_else(|| layer_duplicate(&field.options.layer))
    {
      return Err(PlanError::new(
        &draft.name,
        Site::Field {
          name: field.name.clone(),
          part: FieldSitePart::Option,
        },
        Rule::DuplicateOption(message),
      ));
    }
    let facts = inspect_type(&field.rust_type, &field.options, &draft.generics);
    field.rust_type = facts.unwrapped().clone();
    if !draft.borrowed && facts.has_reference() {
      return Err(PlanError::new(
        &draft.name,
        Site::Field {
          name: field.name.clone(),
          part: FieldSitePart::Type,
        },
        Rule::BorrowingFieldNeedsLifetime,
      ));
    }
    if draft.equivalent.is_some() && facts.unreadable_reference().is_some() {
      return Err(PlanError::new(
        &draft.name,
        Site::Field {
          name: field.name.clone(),
          part: FieldSitePart::Type,
        },
        Rule::EquivalentUnreadableReference,
      ));
    }
    let shape = facts.shape();
    if field.options.presence {
      if matches!(shape_pointed(shape), TypeShapeTree::Parameter(_)) {
        return Err(PlanError::new(
          &draft.name,
          Site::Field {
            name: field.name.clone(),
            part: FieldSitePart::Option,
          },
          Rule::OptionOnTypeParameter,
        ));
      }
      if let Err(rule) = validate_layer(
        &field.options.layer,
        shape_inside_nullable(shape),
        LayerLevel::Presence,
      ) {
        return Err(PlanError::new(
          &draft.name,
          Site::Field {
            name: field.name.clone(),
            part: FieldSitePart::Option,
          },
          rule,
        ));
      }
    } else if let Err(rule) = validate_layer(&field.options.layer, shape, LayerLevel::Field) {
      return Err(PlanError::new(
        &draft.name,
        Site::Field {
          name: field.name.clone(),
          part: FieldSitePart::Option,
        },
        rule,
      ));
    }
    if field.options.borrow {
      match cow_shape(shape) {
        Some(false) => {}
        Some(true) => {
          return Err(PlanError::new(
            &draft.name,
            Site::Field {
              name: field.name.clone(),
              part: FieldSitePart::Option,
            },
            Rule::BorrowOfStaticCow,
          ));
        }
        None => {
          return Err(PlanError::new(
            &draft.name,
            Site::Field {
              name: field.name.clone(),
              part: FieldSitePart::Option,
            },
            Rule::BorrowRequiresCow,
          ));
        }
      }
    }
    if field.options.keep_source {
      if draft.borrowed {
        return Err(PlanError::new(
          &draft.name,
          Site::Field {
            name: field.name.clone(),
            part: FieldSitePart::Option,
          },
          Rule::OptionRequiresOwned,
        ));
      }
      if keep_source_invalid(&field.options.layer, shape, field.kind) {
        return Err(PlanError::new(
          &draft.name,
          Site::Field {
            name: field.name.clone(),
            part: FieldSitePart::Option,
          },
          Rule::KeepSourceInvalid,
        ));
      }
    }
    if field.options.stream {
      let stream_shape = if field.options.presence {
        shape_passing(shape_inside_nullable(shape))
      } else {
        shape_passing(shape)
      };
      if matches!(stream_shape, TypeShapeTree::Parameter(_)) {
        return Err(PlanError::new(
          &draft.name,
          Site::Field {
            name: field.name.clone(),
            part: FieldSitePart::Option,
          },
          Rule::OptionOnTypeParameter,
        ));
      }
      if !may_stream(&field.options.layer)
        || matches!(stream_shape, TypeShapeTree::Number | TypeShapeTree::Text)
        || matches!(
          field.kind,
          FieldKind::U32
            | FieldKind::I64
            | FieldKind::Bool
            | FieldKind::Text
            | FieldKind::OptionalText
            | FieldKind::OptionalU32
            | FieldKind::BorrowedText
            | FieldKind::OptionalBorrowedText
        )
      {
        return Err(PlanError::new(
          &draft.name,
          Site::Field {
            name: field.name.clone(),
            part: FieldSitePart::Option,
          },
          Rule::StreamRequiresCollection,
        ));
      }
    }
    if field.options.presence && field.options.default.is_some() {
      return Err(PlanError::new(
        &draft.name,
        Site::Field {
          name: field.name.clone(),
          part: FieldSitePart::Option,
        },
        Rule::PresenceWithDefault,
      ));
    }
    if field.options.default.is_some()
      && matches!(shape_pointed(shape), TypeShapeTree::Parameter(_))
    {
      return Err(PlanError::new(
        &draft.name,
        Site::Field {
          name: field.name.clone(),
          part: FieldSitePart::Default,
        },
        Rule::DefaultOnTypeParameter,
      ));
    }
    let inferred = facts.kind();
    if field.kind == FieldKind::Message && inferred == Some(FieldKind::Natural) {
      field.kind = FieldKind::Natural;
    }
    if inferred != Some(field.kind) && !(inferred.is_none() && field.kind == FieldKind::Structured)
    {
      return Err(PlanError::new(
        &draft.name,
        Site::Field {
          name: field.name.clone(),
          part: FieldSitePart::Type,
        },
        Rule::FieldTypeKindMismatch,
      ));
    }
    field.type_facts = Some(facts);
    match tags.assign(i128::from(field.tag), &field.name) {
      Ok(_) => {}
      Err(NumberFault::OutOfRange(_)) => {
        return Err(PlanError::new(
          &draft.name,
          Site::Field {
            name: field.name.clone(),
            part: FieldSitePart::Tag,
          },
          Rule::TagOutOfRange(field.tag),
        ));
      }
      Err(NumberFault::Reserved(_)) => {
        return Err(PlanError::new(
          &draft.name,
          Site::Field {
            name: field.name.clone(),
            part: FieldSitePart::Tag,
          },
          Rule::TagReserved(field.tag),
        ));
      }
      Err(NumberFault::Taken { owner, .. }) => {
        return Err(PlanError::new(
          &draft.name,
          Site::Field {
            name: field.name.clone(),
            part: FieldSitePart::Tag,
          },
          Rule::TagAlreadyUsed {
            tag: field.tag,
            owner,
          },
        ));
      }
      Err(NumberFault::DuplicateReserved(_)) => {
        unreachable!("assign never produces duplicate-reserved")
      }
    }
    field.ident = Some(field_ident);
  }
  for field in &mut draft.skipped {
    let field_ident = check_rust_ident(field.ident.take(), &field.name).ok_or_else(|| {
      PlanError::new(
        &draft.name,
        Site::Field {
          name: field.name.clone(),
          part: FieldSitePart::Name,
        },
        Rule::InvalidFieldName,
      )
    })?;
    field.name = bare_ident(&field_ident);
    if is_reserved_name(&field.name) {
      return Err(PlanError::new(
        &draft.name,
        Site::Field {
          name: field.name.clone(),
          part: FieldSitePart::Name,
        },
        Rule::ReservedName,
      ));
    }
    if !names.insert(field.name.clone()) {
      return Err(PlanError::new(
        &draft.name,
        Site::Field {
          name: field.name.clone(),
          part: FieldSitePart::Name,
        },
        Rule::DuplicateFieldName,
      ));
    }
    field.ident = Some(field_ident);
  }
  let tags: Vec<_> = tags.into_numbers();
  draft.fields.sort_by_key(|field| field.tag);
  if draft.equivalent.is_some() {
    let disallowed = if draft.field_codecs {
      Some((Site::Option("field_codecs"), "field_codecs"))
    } else if explicit_shapes {
      Some((Site::Option("shapes"), "shapes"))
    } else if draft.deny_unknown_fields {
      Some((Site::Option("deny_unknown_fields"), "deny_unknown_fields"))
    } else if let Some(&tag) = draft.reserved.first() {
      Some((Site::Reserved(tag), "reserved"))
    } else if draft.allocator_set {
      Some((Site::Option("allocator"), "allocator"))
    } else if draft.id.is_some() {
      Some((Site::Option("id"), "id"))
    } else if !draft.needs.is_empty() {
      Some((Site::Option("needs"), "needs"))
    } else if draft.keep_source {
      Some((Site::Option("keep_source"), "keep_source"))
    } else if draft.lazy {
      Some((Site::Option("lazy"), "lazy"))
    } else if draft.unknown_inline.is_some() {
      Some((Site::Option("unknown_inline"), "unknown_inline"))
    } else if let Some(skipped) = draft.skipped.first() {
      Some((
        Site::Field {
          name: skipped.name.clone(),
          part: FieldSitePart::Option,
        },
        "skip",
      ))
    } else {
      draft.fields.iter().find_map(|field| {
        if field.options.default.is_some() {
          Some((
            Site::Field {
              name: field.name.clone(),
              part: FieldSitePart::Default,
            },
            "default",
          ))
        } else if field.options.stream {
          Some((
            Site::Field {
              name: field.name.clone(),
              part: FieldSitePart::Option,
            },
            "stream",
          ))
        } else if field.options.presence {
          Some((
            Site::Field {
              name: field.name.clone(),
              part: FieldSitePart::Option,
            },
            "presence",
          ))
        } else if field.options.borrow {
          Some((
            Site::Field {
              name: field.name.clone(),
              part: FieldSitePart::Option,
            },
            "borrow",
          ))
        } else if field.options.keep_source {
          Some((
            Site::Field {
              name: field.name.clone(),
              part: FieldSitePart::Option,
            },
            "keep_source",
          ))
        } else {
          layer_first_option(&field.options.layer).map(|word| {
            (
              Site::Field {
                name: field.name.clone(),
                part: FieldSitePart::Option,
              },
              word,
            )
          })
        }
      })
    };
    if let Some((site, option)) = disallowed {
      return Err(PlanError::new(
        &draft.name,
        site,
        Rule::DisallowedEquivalentOption(option),
      ));
    }
  }
  let (lent, unreadable) = if draft.borrowed {
    let mut needed = Vec::new();
    let mut unreadable = false;
    for field in &draft.fields {
      let facts = field.type_facts.as_ref().expect("validated type facts");
      for ident in facts.lent_lifetimes() {
        needed.push(ident.clone());
      }
      if facts.unreadable_reference().is_some() {
        unreadable = true;
      }
    }
    let lent = draft
      .generics
      .lifetimes()
      .filter(|param| needed.iter().any(|ident| same_name(&param.lifetime, ident)))
      .map(|param| param.lifetime.clone())
      .collect();
    (lent, unreadable)
  } else {
    (Vec::new(), false)
  };
  if draft.borrowed && unreadable && draft.deny_unknown_fields {
    return Err(PlanError::new(
      &draft.name,
      Site::Option("deny_unknown_fields"),
      Rule::DenyUnknownFieldsWithoutReader,
    ));
  }
  let atomic = !draft.borrowed && explicit_shapes && shapes.whole_only();
  let all = Shapes {
    owned: true,
    borrowed: true,
    partial: true,
    partial_borrowed: true,
  };
  let owned_partial = Shapes {
    owned: true,
    borrowed: false,
    partial: true,
    partial_borrowed: false,
  };
  let unsupported_shape = !draft.borrowed && shapes != all && shapes != owned_partial && !atomic;
  let unsupported_generics = draft
    .generics
    .params
    .iter()
    .any(|param| !matches!(param, syn::GenericParam::Lifetime(_)))
    || draft.generics.where_clause.is_some();
  let unsupported_allocator =
    !matches!(draft.allocator, AllocatorMode::Global | AllocatorMode::Any)
      || (matches!(draft.allocator, AllocatorMode::Any)
        && draft.fields.iter().any(|field| {
          !matches!(
            field.kind,
            FieldKind::U32 | FieldKind::I64 | FieldKind::Bool | FieldKind::OptionalU32
          )
        }));
  let unsupported_field = draft.fields.iter().find(|field| {
    let facts = field.type_facts.as_ref().expect("validated type facts");
    (field.kind == FieldKind::Structured
      && !(draft.equivalent.is_some() && facts.is_alternative_scalar()))
      || field.options.stream
      || field.options.presence
      || field.options.borrow
      || field.options.keep_source
      || unsupported_layer_option(&field.options.layer, field.kind).is_some()
      || (field.options.default.is_some()
        && (draft.borrowed
          || !matches!(
            field.kind,
            FieldKind::U32 | FieldKind::I64 | FieldKind::Bool
          )))
  });
  let unsupported = if draft.interface.is_some() {
    Some(PlanError::new(
      &draft.name,
      Site::Option("interface"),
      Rule::UnsupportedOption("interface"),
    ))
  } else if unsupported_shape {
    Some(PlanError::new(
      &draft.name,
      Site::Option("shapes"),
      Rule::UnsupportedOption("shapes"),
    ))
  } else if unsupported_allocator {
    Some(PlanError::new(
      &draft.name,
      Site::Option("allocator"),
      Rule::UnsupportedOption("allocator"),
    ))
  } else if draft.lazy {
    Some(PlanError::new(
      &draft.name,
      Site::Option("lazy"),
      Rule::UnsupportedOption("lazy"),
    ))
  } else if draft.keep_source {
    Some(PlanError::new(
      &draft.name,
      Site::Option("keep_source"),
      Rule::UnsupportedOption("keep_source"),
    ))
  } else if draft.id.is_some() {
    Some(PlanError::new(
      &draft.name,
      Site::Option("id"),
      Rule::UnsupportedOption("id"),
    ))
  } else if draft.unknown_inline.is_some() {
    Some(PlanError::new(
      &draft.name,
      Site::Option("unknown_inline"),
      Rule::UnsupportedOption("unknown_inline"),
    ))
  } else if !draft.needs.is_empty() {
    Some(PlanError::new(
      &draft.name,
      Site::Option("needs"),
      Rule::UnsupportedOption("needs"),
    ))
  } else if let Some(skipped) = draft.skipped.first() {
    Some(PlanError::new(
      &draft.name,
      Site::Field {
        name: skipped.name.clone(),
        part: FieldSitePart::Option,
      },
      Rule::UnsupportedOption("skip"),
    ))
  } else if unsupported_generics {
    Some(PlanError::new(
      &draft.name,
      Site::Option("generics"),
      Rule::UnsupportedOption("generics"),
    ))
  } else if draft.fields.is_empty() {
    Some(PlanError::new(
      &draft.name,
      Site::Item,
      Rule::UnsupportedMessageCodec,
    ))
  } else if let Some(field) = unsupported_field {
    let field_option = if field.options.stream {
      Some((FieldSitePart::Option, "stream"))
    } else if field.options.presence {
      Some((FieldSitePart::Option, "presence"))
    } else if field.options.borrow {
      Some((FieldSitePart::Option, "borrow"))
    } else if field.options.keep_source {
      Some((FieldSitePart::Option, "keep_source"))
    } else if let Some(word) = unsupported_layer_option(&field.options.layer, field.kind) {
      Some((FieldSitePart::Option, word))
    } else if field.options.default.is_some()
      && (draft.borrowed
        || !matches!(
          field.kind,
          FieldKind::U32 | FieldKind::I64 | FieldKind::Bool
        ))
    {
      Some((FieldSitePart::Default, "default"))
    } else {
      None
    };
    match field_option {
      Some((part, option)) => Some(PlanError::new(
        &draft.name,
        Site::Field {
          name: field.name.clone(),
          part,
        },
        Rule::UnsupportedOption(option),
      )),
      None => Some(PlanError::new(
        &draft.name,
        Site::Field {
          name: field.name.clone(),
          part: FieldSitePart::Type,
        },
        Rule::UnsupportedFieldCodec,
      )),
    }
  } else if draft.borrowed && draft.field_codecs {
    Some(PlanError::new(
      &draft.name,
      Site::Option("field_codecs"),
      Rule::UnsupportedBorrowedFieldCodecs,
    ))
  } else {
    None
  };
  let blocking_field = match unsupported.as_ref().map(PlanError::site) {
    Some(Site::Field {
      name,
      part: FieldSitePart::Default,
    }) => Some(name.clone()),
    _ => None,
  };
  let full = unsupported.is_none();
  let has_selector = full && !atomic && draft.equivalent.is_none();
  let has_index = has_selector || (full && draft.field_codecs);
  let mut variants = BTreeMap::<String, String>::new();
  let mut fields = Vec::with_capacity(draft.fields.len());
  for (i, field) in draft.fields.into_iter().enumerate() {
    let field_ident = field.ident.expect("validated field name");
    let variant = if has_index {
      let variant = index_variant(&field_ident).ok_or_else(|| {
        PlanError::new(
          &draft.name,
          Site::Field {
            name: field.name.clone(),
            part: FieldSitePart::Name,
          },
          Rule::InvalidSelectorIndexVariant,
        )
      })?;
      let variant_name = bare_ident(&variant);
      if let Some(owner) = variants.insert(variant_name, field.name.clone()) {
        return Err(PlanError::new(
          &draft.name,
          Site::Field {
            name: field.name.clone(),
            part: FieldSitePart::Name,
          },
          Rule::SelectorIndexCollision { owner },
        ));
      }
      Some(variant)
    } else {
      None
    };
    let selector_storage = if field.name == "__places" || field.name == "__of" {
      let mut candidate = format!("__brina_selector_{i}");
      while names.contains(&candidate) {
        candidate.push('_');
      }
      format_ident!("{}", candidate, span = Span::mixed_site())
    } else {
      field_ident.clone()
    };
    let rank = tags.binary_search(&field.tag).expect("validated tag");
    let rank = u32::try_from(rank).map_err(|_| {
      PlanError::new(
        &draft.name,
        Site::Field {
          name: field.name.clone(),
          part: FieldSitePart::Type,
        },
        Rule::TooManyFieldPlaces,
      )
    })?;
    let selected = has_selector;
    let facts = field.type_facts.expect("validated type facts");
    let nullness = facts.nullness();
    fields.push(FieldPlan {
      ident: field_ident.clone(),
      visibility: field.visibility,
      rust_type: field.rust_type,
      docs: field.docs,
      kind: field.kind,
      nullness,
      generic_dependent: facts.is_generic_dependent(),
      options: field.options,
      tag: field.tag,
      tag_span: field.tag_span,
      rank,
      declaration_order: field.declaration_order,
      selector_storage: selected.then_some(selector_storage),
      index_variant: variant,
      want: selected.then(|| format_ident!("want_{}", field.name, span = field_ident.span())),
      set: selected.then(|| format_ident!("set_{}", field.name, span = field_ident.span())),
      retain: selected.then(|| format_ident!("retain_{}", field.name, span = field_ident.span())),
    });
  }
  let skipped: Vec<_> = draft
    .skipped
    .into_iter()
    .map(|field| SkippedFieldPlan {
      ident: field.ident.expect("validated skipped field name"),
      visibility: field.visibility,
      rust_type: field.rust_type,
      declaration_order: field.declaration_order,
    })
    .collect();
  let mut declaration_order: Vec<_> = fields
    .iter()
    .enumerate()
    .map(|(index, field)| (field.declaration_order, DeclarationIndex::Kept(index)))
    .chain(
      skipped
        .iter()
        .enumerate()
        .map(|(index, field)| (field.declaration_order, DeclarationIndex::Skipped(index))),
    )
    .collect();
  declaration_order.sort_by_key(|(order, _)| *order);
  let declaration_order = declaration_order
    .into_iter()
    .map(|(_, index)| index)
    .collect();
  let base = bare_ident(&ident);
  let selector = has_selector.then(|| GeneratedForm::Selector.ident(&base, ident.span()));
  let index = has_index.then(|| GeneratedForm::Index.ident(&base, ident.span()));
  let flavor = FlavorPlan::message(
    &ident,
    &fields,
    shapes,
    draft.borrowed,
    has_selector,
    draft.field_codecs,
    full && draft.equivalent.is_none(),
  );
  let default_guards: Vec<_> = fields
    .iter()
    .filter_map(|field| {
      field.default_span().map(|span| DefaultGuard {
        type_name: draft.name.clone(),
        field: field.ident.clone(),
        rust_type: field.rust_type.clone(),
        layer: field.options.layer.clone(),
        nullable: field.nullable(),
        span,
        generic_dependent: field.generic_dependent,
      })
    })
    .collect();
  let blocking_default = blocking_field.and_then(|name| {
    default_guards
      .iter()
      .position(|guard| same_name(&guard.field, name.as_str()))
  });
  let form = match draft.equivalent {
    Some(target) => MessageForm::Equivalent {
      target,
      borrowed: draft.borrowed,
    },
    None if draft.borrowed => MessageForm::Borrowed,
    None => MessageForm::Owned,
  };
  let item = match draft.interface {
    Some(implementors) => PlanItem::Interface(InterfacePlan {
      generics: draft.generics,
      implementors,
    }),
    None => PlanItem::Message(MessagePlan {
      form,
      generics: draft.generics,
      allocator: draft.allocator,
      lent,
      unreadable,
      id: draft.id,
      needs: draft.needs,
      keep_source: draft.keep_source,
      lazy: draft.lazy,
      unknown_inline: draft.unknown_inline,
    }),
  };
  Ok(Plan {
    item,
    ident,
    visibility: draft.visibility,
    fields,
    skipped,
    declaration_order,
    tags,
    selector,
    index,
    flavors: vec![flavor],
    runtime_path_hint: draft.runtime_path_hint,
    shapes,
    explicit_shapes,
    deny_unknown_fields: draft.deny_unknown_fields,
    field_codecs: draft.field_codecs,
    atomic,
    unsupported,
    default_guards,
    blocking_default,
  })
}

fn resolve_self_layer(layer: &mut LayerPlan, item: &Ident) {
  if let Some(proxy) = &mut layer.proxy {
    *proxy = resolve_self_path(proxy, item);
  }
  match &mut layer.kind {
    LayerKind::Nullable(inner) | LayerKind::List(inner) | LayerKind::Set(inner) => {
      resolve_self_layer(inner, item);
    }
    LayerKind::Map(key, value) => {
      resolve_self_layer(key, item);
      resolve_self_layer(value, item);
    }
    LayerKind::Open | LayerKind::Leaf(_) => {}
  }
}

fn layer_first_option(layer: &LayerPlan) -> Option<&'static str> {
  if layer.wire.is_some() {
    return Some("wire");
  }
  if layer.packed {
    return Some("packed");
  }
  if layer.proxy.is_some() {
    return Some("as");
  }
  match &layer.kind {
    LayerKind::Open => None,
    LayerKind::Leaf(LeafKind::String) => Some("string"),
    LayerKind::Leaf(LeafKind::Bytes) => Some("bytes"),
    LayerKind::Leaf(LeafKind::Fixed128) => Some("wire = fixed128"),
    LayerKind::Leaf(LeafKind::Fixed256) => Some("wire = fixed256"),
    LayerKind::Nullable(inner) => layer_first_option(inner).or(Some("nullable")),
    LayerKind::List(inner) => layer_first_option(inner).or(Some("list")),
    LayerKind::Set(inner) => layer_first_option(inner).or(Some("set")),
    LayerKind::Map(key, value) => layer_first_option(key)
      .or_else(|| layer_first_option(value))
      .or(Some("map")),
  }
}

fn unsupported_layer_option(layer: &LayerPlan, kind: FieldKind) -> Option<&'static str> {
  if layer.wire.is_some() {
    return Some("wire");
  }
  if layer.packed {
    return Some("packed");
  }
  if layer.proxy.is_some() {
    return Some("as");
  }
  match &layer.kind {
    LayerKind::Open => matches!(
      kind,
      FieldKind::BorrowedBytes | FieldKind::OptionalBorrowedBytes
    )
    .then_some("bytes"),
    LayerKind::Leaf(LeafKind::String) => (!matches!(
      kind,
      FieldKind::Text
        | FieldKind::OptionalText
        | FieldKind::BorrowedText
        | FieldKind::OptionalBorrowedText
    ))
    .then_some("string"),
    LayerKind::Leaf(LeafKind::Bytes) => (!matches!(
      kind,
      FieldKind::BorrowedBytes | FieldKind::OptionalBorrowedBytes
    ))
    .then_some("bytes"),
    LayerKind::Leaf(LeafKind::Fixed128) => Some("wire = fixed128"),
    LayerKind::Leaf(LeafKind::Fixed256) => Some("wire = fixed256"),
    LayerKind::Nullable(inner) if kind == FieldKind::OptionalText => {
      unsupported_layer_option(inner, FieldKind::Text)
    }
    LayerKind::Nullable(inner) if kind == FieldKind::OptionalU32 => {
      unsupported_layer_option(inner, FieldKind::U32)
    }
    LayerKind::Nullable(inner) if kind == FieldKind::OptionalBorrowedText => {
      unsupported_layer_option(inner, FieldKind::BorrowedText)
    }
    LayerKind::Nullable(inner) if kind == FieldKind::OptionalBorrowedBytes => {
      unsupported_layer_option(inner, FieldKind::BorrowedBytes)
    }
    LayerKind::Nullable(inner) => layer_first_option(inner).or(Some("nullable")),
    LayerKind::List(inner) => layer_first_option(inner).or(Some("list")),
    LayerKind::Set(inner) => layer_first_option(inner).or(Some("set")),
    LayerKind::Map(key, value) => layer_first_option(key)
      .or_else(|| layer_first_option(value))
      .or(Some("map")),
  }
}

fn layer_duplicate(layer: &LayerPlan) -> Option<&'static str> {
  if layer.duplicate.is_some() {
    return layer.duplicate;
  }
  match &layer.kind {
    LayerKind::Nullable(inner) | LayerKind::List(inner) | LayerKind::Set(inner) => {
      layer_duplicate(inner)
    }
    LayerKind::Map(key, value) => layer_duplicate(key).or_else(|| layer_duplicate(value)),
    LayerKind::Open | LayerKind::Leaf(_) => None,
  }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum LayerLevel {
  Field,
  Presence,
  Nullable,
  List,
  Set,
  Key,
  Value,
}

fn shape_past(mut shape: &TypeShapeTree, nulls: bool, lists: bool) -> &TypeShapeTree {
  loop {
    match shape {
      TypeShapeTree::Pointer(_, inner) | TypeShapeTree::Cow(_, inner) => shape = inner,
      TypeShapeTree::Null(_, inner) if nulls => shape = inner,
      TypeShapeTree::List(_, inner) if lists => shape = inner,
      _ => return shape,
    }
  }
}

fn shape_pointed(shape: &TypeShapeTree) -> &TypeShapeTree {
  shape_past(shape, false, false)
}

fn shape_passing(shape: &TypeShapeTree) -> &TypeShapeTree {
  shape_past(shape, true, false)
}

fn shape_through(shape: &TypeShapeTree) -> &TypeShapeTree {
  shape_past(shape, true, true)
}

fn shape_inside_nullable(shape: &TypeShapeTree) -> &TypeShapeTree {
  match shape_pointed(shape) {
    TypeShapeTree::Null(_, inner) => inner,
    _ => &TypeShapeTree::Other,
  }
}

fn shape_inside_list(shape: &TypeShapeTree) -> &TypeShapeTree {
  match shape_passing(shape) {
    TypeShapeTree::List(_, inner) => inner,
    _ => &TypeShapeTree::Other,
  }
}

fn shape_inside_map(shape: &TypeShapeTree) -> (&TypeShapeTree, &TypeShapeTree) {
  match shape_passing(shape) {
    TypeShapeTree::Map(_, pair) => (&pair.0, &pair.1),
    _ => (&TypeShapeTree::Other, &TypeShapeTree::Other),
  }
}

fn cow_shape(shape: &TypeShapeTree) -> Option<bool> {
  match shape {
    TypeShapeTree::Cow(is_static, _) => Some(*is_static),
    TypeShapeTree::Null(Some(name), inner) if name == "Option" => cow_shape(inner),
    _ => None,
  }
}

fn may_stream(layer: &LayerPlan) -> bool {
  match &layer.kind {
    LayerKind::Open => layer.wire.is_none(),
    LayerKind::Leaf(_) => false,
    LayerKind::Nullable(inner) => may_stream(inner),
    LayerKind::List(_) | LayerKind::Set(_) | LayerKind::Map(_, _) => true,
  }
}

fn keep_source_invalid(mut layer: &LayerPlan, shape: &TypeShapeTree, kind: FieldKind) -> bool {
  while let LayerKind::Nullable(inner) = &layer.kind {
    layer = inner;
  }
  if matches!(layer.kind, LayerKind::Leaf(_)) {
    return true;
  }
  if matches!(kind, FieldKind::Text | FieldKind::OptionalText) {
    return true;
  }
  match shape_passing(shape) {
    TypeShapeTree::Parameter(_)
    | TypeShapeTree::Number
    | TypeShapeTree::Text
    | TypeShapeTree::Cow(..) => true,
    passed => {
      let mut inner = match &layer.kind {
        LayerKind::List(element) | LayerKind::Set(element) => Some(&**element),
        _ => None,
      };
      while let Some(LayerKind::Nullable(null)) = inner.map(|node| &node.kind) {
        inner = Some(null);
      }
      if matches!(
        inner.map(|node| &node.kind),
        Some(LayerKind::Leaf(LeafKind::Fixed128 | LeafKind::Fixed256))
      ) {
        return true;
      }
      let mut element = match passed {
        TypeShapeTree::List(_, element) => &**element,
        _ => &TypeShapeTree::Other,
      };
      while let TypeShapeTree::Null(_, null) = element {
        element = null;
      }
      matches!(element, TypeShapeTree::Number)
    }
  }
}

fn validate_layer(layer: &LayerPlan, shape: &TypeShapeTree, level: LayerLevel) -> Result<(), Rule> {
  if matches!(level, LayerLevel::Key | LayerLevel::Set)
    && !matches!(layer.kind, LayerKind::Open | LayerKind::Leaf(_))
  {
    return Err(if level == LayerLevel::Key {
      Rule::MapKeyNotLeaf
    } else {
      Rule::SetElementNotLeaf
    });
  }
  if matches!(layer.kind, LayerKind::Nullable(_)) {
    if level == LayerLevel::Nullable {
      return Err(Rule::NullableInNullable);
    }
    if level == LayerLevel::Presence {
      return Err(Rule::NullableInPresence);
    }
  }
  match &layer.kind {
    LayerKind::Open => {
      if layer.wire.is_some() && matches!(shape_passing(shape), TypeShapeTree::Parameter(_)) {
        return Err(Rule::OptionOnTypeParameter);
      }
      if layer.proxy.is_some() && matches!(shape_pointed(shape), TypeShapeTree::Parameter(_)) {
        return Err(Rule::OptionOnTypeParameter);
      }
      if layer.packed && matches!(shape_through(shape), TypeShapeTree::Parameter(_)) {
        return Err(Rule::OptionOnTypeParameter);
      }
      Ok(())
    }
    LayerKind::Leaf(leaf) => {
      if matches!(shape_passing(shape), TypeShapeTree::Parameter(_)) {
        return Err(Rule::OptionOnTypeParameter);
      }
      if layer.wire.is_some() || layer.packed {
        return Err(Rule::IntegerOptionOnLeaf);
      }
      if layer.proxy.is_some() && matches!(leaf, LeafKind::Bytes | LeafKind::String) {
        return Err(Rule::LeafBesideProxy);
      }
      Ok(())
    }
    LayerKind::Nullable(inner) => {
      if layer.wire.is_some() || layer.packed || layer.proxy.is_some() {
        return Err(Rule::OptionOnContainerLayer);
      }
      if matches!(shape_pointed(shape), TypeShapeTree::Parameter(_)) {
        return Err(Rule::OptionOnTypeParameter);
      }
      validate_layer(inner, shape_inside_nullable(shape), LayerLevel::Nullable)
    }
    LayerKind::List(inner) => {
      if layer.wire.is_some() || layer.packed || layer.proxy.is_some() {
        return Err(Rule::OptionOnContainerLayer);
      }
      if matches!(shape_passing(shape), TypeShapeTree::Parameter(_)) {
        return Err(Rule::OptionOnTypeParameter);
      }
      validate_layer(inner, shape_inside_list(shape), LayerLevel::List)
    }
    LayerKind::Set(inner) => {
      if layer.wire.is_some() || layer.packed || layer.proxy.is_some() {
        return Err(Rule::OptionOnContainerLayer);
      }
      if matches!(shape_passing(shape), TypeShapeTree::Parameter(_)) {
        return Err(Rule::OptionOnTypeParameter);
      }
      validate_layer(inner, shape_inside_list(shape), LayerLevel::Set)
    }
    LayerKind::Map(key, value) => {
      if layer.wire.is_some() || layer.packed || layer.proxy.is_some() {
        return Err(Rule::OptionOnContainerLayer);
      }
      if matches!(shape_passing(shape), TypeShapeTree::Parameter(_)) {
        return Err(Rule::OptionOnTypeParameter);
      }
      let (key_shape, value_shape) = shape_inside_map(shape);
      validate_layer(key, key_shape, LayerLevel::Key)?;
      validate_layer(value, value_shape, LayerLevel::Value)
    }
  }
}

fn is_projected_type_param_path(path: &Path, params: &[String]) -> bool {
  if path.leading_colon.is_some() {
    return false;
  }
  let mut segments = path.segments.iter();
  let Some(first) = segments.next() else {
    return false;
  };
  let matches_param = matches!(first.arguments, syn::PathArguments::None)
    && params.iter().any(|param| same_name(&first.ident, param));
  let valid_tail = match segments.next() {
    None => true,
    Some(next) => {
      same_name(&next.ident, "NonNull")
        && matches!(next.arguments, syn::PathArguments::None)
        && segments.next().is_none()
    }
  };
  matches_param && valid_tail
}
