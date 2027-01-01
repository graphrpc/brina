//! Plan validation and emission refusals, carrying a site and rule without a token span.

use std::{error::Error, fmt};

/// Where a plan rule is broken, without a token span.
///
/// A grammar maps the site back to the author's token; a schema compiler maps it to its own
/// source position.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Site {
  /// The declaration itself.
  Item,
  /// A type-level option (`field_codecs`, `shapes`, `deny_unknown_fields`, `equivalent`,
  /// `interface`, `allocator`, `generics`, `borrowed`, `id`, `needs`, `keep_source`, `lazy`,
  /// `unknown_inline`, `flavors`).
  Option(&'static str),
  /// A reserved tag or member number.
  Reserved(u32),
  /// A declared allocator type parameter.
  AllocatorParameter(String),
  /// A declared lent lifetime.
  LentLifetime(String),
  /// A field of a message or interface.
  Field {
    /// The field's Rust name without `r#`.
    name: String,
    /// Which part of the field broke the rule.
    part: FieldSitePart,
  },
  /// A variant of an enum or union.
  Variant(String),
}

/// Which part of a field broke a rule.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum FieldSitePart {
  /// The field's Rust identifier.
  Name,
  /// The field's Rust type.
  Type,
  /// The field's wire tag.
  Tag,
  /// A field option (`layer`, `stream`, `presence`, `borrow`, `keep_source`).
  Option,
  /// A field default option.
  Default,
}

/// A rule broken by a plan or its emission.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Rule {
  /// An option was specified more than once.
  DuplicateOption(&'static str),
  /// The declaration name is not a valid Rust identifier.
  InvalidTypeName,
  /// A field name is not a valid Rust identifier.
  InvalidFieldName,
  /// A variant name is not a valid Rust identifier.
  InvalidVariantName,
  /// A declaration, field, or variant name starts with the reserved `__Brina` / `__brina` prefix.
  ReservedName,
  /// Two fields share a Rust name.
  DuplicateFieldName,
  /// Two variants share a Rust name.
  DuplicateVariantName,
  /// More than one unknown variant was declared.
  DuplicateUnknownVariant,
  /// An enum unknown variant does not hold the enum representation.
  UnknownEnumVariantShape,
  /// An enum variant is missing its number.
  MissingEnumNumber,
  /// An enum variant number is invalid, out of representation range, or repeated.
  InvalidEnumNumber,
  /// A union unknown member does not hold a u32 number and a body payload.
  UnknownUnionMemberShape,
  /// A union member does not hold exactly one payload.
  UnionMemberPayloadCount,
  /// A union member payload is a type parameter (directly or projected through `::NonNull`).
  UnionMemberBareParameter,
  /// A union member number is zero or negative.
  MemberNumberNotPositive,
  /// A union member number is reserved.
  MemberNumberReserved,
  /// Two union members share a number.
  DuplicateMemberNumber,
  /// A reserved union member number is zero.
  ReservedMemberNumberNotPositive,
  /// A union member number is reserved twice.
  DuplicateReservedMemberNumber,
  /// A message id is zero.
  MessageIdNotPositive,
  /// `needs` was given an empty type list.
  EmptyNeeds,
  /// `needs` was specified without an allocator parameter.
  NeedsRequiresAllocator,
  /// The unknown-data inline handle size is invalid.
  InvalidUnknownInlineCapacity,
  /// The named allocator parameter is not declared on the item.
  AllocatorParameterUndeclared,
  /// The named allocator parameter is not used by any field.
  AllocatorParameterUnusedInFields,
  /// The named allocator parameter is not used by any union member.
  AllocatorParameterUnusedInMembers,
  /// A borrowing declaration has no declared lifetime.
  BorrowedNeedsLifetime,
  /// A lent lifetime is undeclared or repeated.
  InvalidLentLifetime,
  /// A declaration with lifetimes did not describe its borrowing.
  LifetimesNeedBorrowing,
  /// An owned-only option was requested on a borrowing declaration.
  OptionRequiresOwned,
  /// Disallowed message options were requested on an interface.
  InvalidInterfaceOptions,
  /// A borrowing declaration requested shapes other than its own borrowed shape.
  BorrowedShapesOnly,
  /// An owned declaration omitted its owned shape.
  OwnedShapeRequired,
  /// A reserved tag is outside `1..=536_870_911`.
  ReservedTagOutOfRange(u32),
  /// A tag is reserved more than once.
  DuplicateReservedTag(u32),
  /// A field holds a reference on a non-borrowing declaration.
  BorrowingFieldNeedsLifetime,
  /// `borrow` was requested on a field that does not hold a `Cow`.
  BorrowRequiresCow,
  /// `borrow` was requested on a `Cow<'static, ..>`.
  BorrowOfStaticCow,
  /// `keep_source` was requested on a field that cannot benefit from source retention.
  KeepSourceInvalid,
  /// `stream` was requested on a non-collection field.
  StreamRequiresCollection,
  /// `presence` and `default` were combined on one field.
  PresenceWithDefault,
  /// `default` was requested on a field whose type is a type parameter.
  DefaultOnTypeParameter,
  /// A field or layer option cannot describe a declared type parameter.
  OptionOnTypeParameter,
  /// `nullable` was nested directly inside `nullable`.
  NullableInNullable,
  /// `nullable` was placed directly inside `presence`.
  NullableInPresence,
  /// A set element layer must be a leaf.
  SetElementNotLeaf,
  /// A map key layer must be a leaf.
  MapKeyNotLeaf,
  /// `wire` or `packed` was placed on a leaf layer (`bytes`, `string`, `fixed128`, `fixed256`).
  IntegerOptionOnLeaf,
  /// `bytes` or `string` was combined with a proxy (`as`).
  LeafBesideProxy,
  /// `wire`, `packed`, or `as` was placed directly on a container layer instead of its contents.
  OptionOnContainerLayer,
  /// `needs` named a declared type parameter instead of a concrete field type.
  NeedsBareParameter,
  /// `implementors` named a declared type parameter instead of a concrete message type.
  InterfaceImplementorBareParameter,
  /// A field's Rust type does not match its stated `FieldKind`.
  FieldTypeKindMismatch,
  /// A field tag is outside `1..=536_870_911`.
  TagOutOfRange(u32),
  /// A field uses a reserved tag.
  TagReserved(u32),
  /// A field tag is already used by another field.
  TagAlreadyUsed {
    /// The repeated tag.
    tag: u32,
    /// The field that already owns the tag.
    owner: String,
  },
  /// `deny_unknown_fields` was requested on a borrowing declaration that has no reader.
  DenyUnknownFieldsWithoutReader,
  /// Disallowed message policies were requested on an equivalent declaration.
  InvalidEquivalentOptions,
  /// A specific option is not allowed on an equivalent declaration.
  DisallowedEquivalentOption(&'static str),
  /// An equivalent declaration holds a reference that no input can lend.
  EquivalentUnreadableReference,
  /// A borrowed field reference is missing an explicit lifetime.
  BorrowedFieldNeedsLifetime,
  /// The declared lent lifetimes do not match the borrowing fields.
  LentLifetimesMismatch,
  /// The borrowing readability flag does not match the fields.
  BorrowingReadabilityMismatch,
  /// A field identifier cannot form a PascalCase selector index variant.
  InvalidSelectorIndexVariant,
  /// Two fields produce the same selector index variant.
  SelectorIndexCollision {
    /// The field that already owns the variant.
    owner: String,
  },
  /// The declaration has more places than `u32` can index.
  TooManyFieldPlaces,
  /// Generic enums are not yet supported for a full codec.
  UnsupportedEnumCodec,
  /// Union codecs are not yet supported.
  UnsupportedUnionCodec,
  /// A specific option is not yet supported for a full codec.
  UnsupportedOption(&'static str),
  /// This message form is not yet supported for a full codec.
  UnsupportedMessageCodec,
  /// This field form is not yet supported for a full codec.
  UnsupportedFieldCodec,
  /// Field codecs for borrowing declarations are not yet supported.
  UnsupportedBorrowedFieldCodecs,
  /// An equivalent declaration must be a message.
  EquivalentMustBeMessage,
  /// Generic equivalent targets are not yet supported.
  UnsupportedGenericEquivalentTarget,
  /// A default's marker cannot be proven on a generic-dependent field.
  GenericDependentDefault,
  /// A default's selected marker cannot yet be resolved.
  UnresolvedDefaultMarker,
  /// Lower-layer accessor emission failed.
  VitrinaEmitter(String),
}

impl fmt::Display for Rule {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self {
      Self::DuplicateOption(message) => f.write_str(message),
      Self::InvalidTypeName => f.write_str("invalid Rust type name"),
      Self::InvalidFieldName => f.write_str("invalid Rust field name"),
      Self::InvalidVariantName => f.write_str("invalid Rust variant name"),
      Self::ReservedName => {
        f.write_str("names starting with `__Brina` or `__brina` are reserved for generated code")
      }
      Self::DuplicateFieldName => f.write_str("field name is repeated"),
      Self::DuplicateVariantName => f.write_str("variant name is repeated"),
      Self::DuplicateUnknownVariant => f.write_str("unknown variant is repeated"),
      Self::UnknownEnumVariantShape => {
        f.write_str("unknown variant must hold the enum representation")
      }
      Self::MissingEnumNumber => f.write_str("variant needs a number"),
      Self::InvalidEnumNumber => f.write_str("invalid or repeated enum number"),
      Self::UnknownUnionMemberShape => f.write_str("unknown member needs a number and body"),
      Self::UnionMemberPayloadCount => f.write_str("a union member needs one payload"),
      Self::UnionMemberBareParameter => f.write_str("a union member cannot be a type parameter"),
      Self::MemberNumberNotPositive => f.write_str("member number must be positive"),
      Self::MemberNumberReserved => f.write_str("member number is reserved"),
      Self::DuplicateMemberNumber => f.write_str("member number is repeated"),
      Self::ReservedMemberNumberNotPositive => {
        f.write_str("reserved member number must be positive")
      }
      Self::DuplicateReservedMemberNumber => f.write_str("member number is reserved twice"),
      Self::MessageIdNotPositive => f.write_str("message id must be positive"),
      Self::EmptyNeeds => f.write_str("needs requires at least one type"),
      Self::NeedsRequiresAllocator => f.write_str("needs requires an allocator parameter"),
      Self::InvalidUnknownInlineCapacity => f.write_str("invalid unknown inline capacity"),
      Self::AllocatorParameterUndeclared => f.write_str("allocator parameter is not declared"),
      Self::AllocatorParameterUnusedInFields => {
        f.write_str("allocator parameter is not used by a field")
      }
      Self::AllocatorParameterUnusedInMembers => {
        f.write_str("allocator parameter is not used by a member")
      }
      Self::BorrowedNeedsLifetime => f.write_str("a borrowing declaration needs a lifetime"),
      Self::InvalidLentLifetime => {
        f.write_str("lent lifetimes must be distinct declared lifetimes")
      }
      Self::LifetimesNeedBorrowing => {
        f.write_str("a declaration with lifetimes must describe its borrowing")
      }
      Self::OptionRequiresOwned => f.write_str("this option requires an owned declaration"),
      Self::InvalidInterfaceOptions => f.write_str("these options do not apply to an interface"),
      Self::BorrowedShapesOnly => {
        f.write_str("a borrowing declaration only has its existing borrowed shape")
      }
      Self::OwnedShapeRequired => f.write_str("an owned declaration requires its owned shape"),
      Self::ReservedTagOutOfRange(tag) => write!(f, "reserved tag {tag} is out of range"),
      Self::DuplicateReservedTag(tag) => write!(f, "tag {tag} is reserved more than once"),
      Self::BorrowingFieldNeedsLifetime => {
        f.write_str("a borrowing field requires a declaration lifetime")
      }
      Self::BorrowRequiresCow => {
        f.write_str("`borrow` requires a field holding `Cow` (or `Option<Cow>`)")
      }
      Self::BorrowOfStaticCow => f.write_str("`borrow` cannot be used on `Cow<'static, ..>`"),
      Self::KeepSourceInvalid => {
        f.write_str("`keep_source` requires a retainable collection field")
      }
      Self::StreamRequiresCollection => f.write_str("stream requires a collection"),
      Self::PresenceWithDefault => f.write_str("presence and a default cannot be combined"),
      Self::DefaultOnTypeParameter => {
        f.write_str("`default` cannot be placed on a field whose type is a type parameter")
      }
      Self::OptionOnTypeParameter => {
        f.write_str("this option cannot describe a declared type parameter")
      }
      Self::NullableInNullable => f.write_str("`nullable` cannot be nested inside `nullable`"),
      Self::NullableInPresence => f.write_str("`nullable` cannot stand directly inside `presence`"),
      Self::SetElementNotLeaf => f.write_str("a set element layer must be a leaf"),
      Self::MapKeyNotLeaf => f.write_str("a map key layer must be a leaf"),
      Self::IntegerOptionOnLeaf => {
        f.write_str("`wire` and `packed` cannot be combined with a leaf layer")
      }
      Self::LeafBesideProxy => {
        f.write_str("`bytes` and `string` cannot be combined with a proxy (`as`)")
      }
      Self::OptionOnContainerLayer => {
        f.write_str("`wire`, `packed`, and `as` belong inside the container layer, not on it")
      }
      Self::NeedsBareParameter => {
        f.write_str("`needs` names concrete field types, not a type parameter")
      }
      Self::InterfaceImplementorBareParameter => {
        f.write_str("an interface implementor cannot be a type parameter")
      }
      Self::FieldTypeKindMismatch => f.write_str("field type does not match its supported kind"),
      Self::TagOutOfRange(tag) => write!(f, "tag {tag} is out of range"),
      Self::TagReserved(tag) => write!(f, "tag {tag} is reserved"),
      Self::TagAlreadyUsed { tag, owner } => write!(f, "tag {tag} is already used by {owner}"),
      Self::DenyUnknownFieldsWithoutReader => {
        f.write_str("`deny_unknown_fields` is a decoding policy, and this type has no reader")
      }
      Self::InvalidEquivalentOptions => {
        f.write_str("an equivalent declaration cannot request these message policies")
      }
      Self::DisallowedEquivalentOption(option) => {
        write!(
          f,
          "option `{option}` is not allowed on an equivalent declaration"
        )
      }
      Self::EquivalentUnreadableReference => {
        f.write_str("an equivalent declaration cannot hold a reference that cannot be lent")
      }
      Self::BorrowedFieldNeedsLifetime => {
        f.write_str("a borrowed field needs an explicit lifetime")
      }
      Self::LentLifetimesMismatch => {
        f.write_str("lent lifetimes do not match the borrowing fields")
      }
      Self::BorrowingReadabilityMismatch => {
        f.write_str("borrowing readability does not match the fields")
      }
      Self::InvalidSelectorIndexVariant => f.write_str("cannot form a selector index variant"),
      Self::SelectorIndexCollision { owner } => {
        write!(f, "selector index variant also belongs to {owner}")
      }
      Self::TooManyFieldPlaces => f.write_str("too many field places"),
      Self::UnsupportedEnumCodec => {
        f.write_str("generic enums are not yet supported for a full codec")
      }
      Self::UnsupportedUnionCodec => f.write_str("union codecs are not yet supported"),
      Self::UnsupportedOption(option) => {
        write!(f, "option `{option}` is not yet supported for a full codec")
      }
      Self::UnsupportedMessageCodec => {
        f.write_str("this message form is not yet supported for a full codec")
      }
      Self::UnsupportedFieldCodec => {
        f.write_str("this field form is not yet supported for a full codec")
      }
      Self::UnsupportedBorrowedFieldCodecs => {
        f.write_str("field codecs for borrowing declarations are not yet supported")
      }
      Self::EquivalentMustBeMessage => f.write_str("an equivalent must be a message"),
      Self::UnsupportedGenericEquivalentTarget => {
        f.write_str("generic equivalent targets are not yet supported")
      }
      Self::GenericDependentDefault => {
        f.write_str("cannot prove the marker for default on generic-dependent field")
      }
      Self::UnresolvedDefaultMarker => {
        f.write_str("cannot resolve the selected marker for this default")
      }
      Self::VitrinaEmitter(message) => f.write_str(message),
    }
  }
}

/// A refusal: the rule a plan breaks and the site where it breaks it, without a token span.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlanError {
  type_name: String,
  site: Site,
  rule: Rule,
}

impl PlanError {
  pub(crate) fn new(type_name: &str, site: Site, rule: Rule) -> Self {
    Self {
      type_name: type_name.to_owned(),
      site,
      rule,
    }
  }
  /// The containing type.
  pub fn type_name(&self) -> &str {
    &self.type_name
  }
  /// Where the rule was broken.
  pub fn site(&self) -> &Site {
    &self.site
  }
  /// The rule that was broken.
  pub fn rule(&self) -> &Rule {
    &self.rule
  }
  /// The field or variant name, when the refusal belongs to one.
  pub fn field_name(&self) -> Option<&str> {
    match &self.site {
      Site::Field { name, .. } | Site::Variant(name) => Some(name.as_str()),
      _ => None,
    }
  }
  /// The reason the plan was refused.
  pub fn message(&self) -> String {
    self.rule.to_string()
  }
  /// Consumes the error into its type name, site, and broken rule.
  pub fn into_parts(self) -> (String, Site, Rule) {
    (self.type_name, self.site, self.rule)
  }
}

impl fmt::Display for PlanError {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self.field_name() {
      Some(field) => write!(f, "{}.{}: {}", self.type_name, field, self.rule),
      None => write!(f, "{}: {}", self.type_name, self.rule),
    }
  }
}
impl Error for PlanError {}
