//! Single-pass normalized type inspection shared by `brina-codegen` and `brina-grammar`.
//!
//! Invisible macro groups, grouping parentheses, and raw identifier prefixes (`r#`) are peeled
//! here once so field kind, nullness, lending/readability, primitive representation, and type
//! shape all agree.

use std::collections::BTreeSet;

use proc_macro2::Span;
use syn::{
  GenericArgument, Ident, Lifetime, Path, PathArguments, Type, TypePath, TypeReference,
  visit::Visit,
};

use crate::{
  EnumRepr, FieldKind, FieldNullness, FieldOptions, LayerKind, LayerPlan, LeafKind, bare_ident,
  peel_type, same_name, unwrap_type,
};

/// Containers of one element, by the unrawed last segment of their path.
const ONE_CONTAINERS: &[&str] = &[
  "Option", "Presence", "Box", "Rc", "Arc", "Vec", "VecDeque", "SmallVec", "ArrayVec", "BTreeSet",
  "HashSet", "IndexSet",
];

/// Map containers, by the unrawed last segment of their path.
const TWO_CONTAINERS: &[&str] = &["BTreeMap", "HashMap", "IndexMap"];

/// Integer primitive names.
const INTEGER_PRIMITIVES: &[&str] = &[
  "u8", "u16", "u32", "u64", "u128", "usize", "i8", "i16", "i32", "i64", "i128", "isize",
];

/// Numeric, boolean, and character primitives.
const NUMBER_PRIMITIVES: &[&str] = &[
  "u8", "u16", "u32", "u64", "u128", "usize", "i8", "i16", "i32", "i64", "i128", "isize", "f32",
  "f64", "bool", "char",
];

/// Scalar primitives that can serve as equivalent alternatives (`usize` and `isize` have no wire
/// width and no codec).
const ALTERNATIVE_SCALAR_PRIMITIVES: &[&str] = &[
  "u8", "u16", "u32", "u64", "u128", "i8", "i16", "i32", "i64", "i128", "f32", "f64", "bool",
  "char",
];

/// All scalar primitives including `str`.
const ALL_PRIMITIVES: &[&str] = &[
  "u8", "u16", "u32", "u64", "u128", "usize", "i8", "i16", "i32", "i64", "i128", "isize", "f32",
  "f64", "bool", "char", "str",
];

/// Normalized structural shape of a Rust field type, used for type-parameter option rules.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TypeShapeTree {
  /// A declared type parameter (`T`, `T::NonNull`, or `<T as ..>::NonNull`).
  Parameter(String),
  /// A nullable wrapper (`Option` or `Presence`).
  Null(Option<String>, Box<Self>),
  /// A pointer or reference wrapper (`Box`, `Rc`, `Arc`, or `&T`).
  Pointer(Option<String>, Box<Self>),
  /// A list, set, array, or slice.
  List(Option<String>, Box<Self>),
  /// A map container with key and value shapes.
  Map(Option<String>, Box<(Self, Self)>),
  /// A `Cow`, whether its lifetime is `'static`, and what it holds.
  Cow(bool, Box<Self>),
  /// A primitive number, `bool`, or `char`.
  Number,
  /// `String` or `str`.
  Text,
  /// Any other nominal or compound type.
  Other,
}

/// Complete normalized facts extracted from a Rust type under its field options and enclosing
/// generics.
#[derive(Clone, Debug)]
pub struct TypeFacts {
  unwrapped: Type,
  kind: Option<FieldKind>,
  alternative_scalar: bool,
  nullness: FieldNullness,
  has_reference: bool,
  lent_lifetimes: Vec<Ident>,
  unreadable_reference: Option<Span>,
  generic_dependent: bool,
  primitive: Option<&'static str>,
  projected_param: Option<String>,
  bare_param: bool,
  shape: TypeShapeTree,
}

impl TypeFacts {
  /// The written type with invisible macro groups and grouping parentheses removed.
  pub fn unwrapped(&self) -> &Type {
    &self.unwrapped
  }

  /// The inferred supported [`FieldKind`], or `None` when the type is structured.
  pub const fn kind(&self) -> Option<FieldKind> {
    self.kind
  }

  /// Whether this type is a supported scalar alternative on an equivalent declaration.
  pub const fn is_alternative_scalar(&self) -> bool {
    self.alternative_scalar
  }

  /// Known or parameter-dependent nullness of the field.
  pub const fn nullness(&self) -> FieldNullness {
    self.nullness
  }

  /// Whether the type contains any Rust reference (`&` / `&mut`).
  pub const fn has_reference(&self) -> bool {
    self.has_reference
  }

  /// Declared lifetime parameters (in declaration order, without `'`) that an input must outlive.
  pub fn lent_lifetimes(&self) -> &[Ident] {
    &self.lent_lifetimes
  }

  /// The first reference or `'static` lifetime that no input can lend, if any.
  pub const fn unreadable_reference(&self) -> Option<Span> {
    self.unreadable_reference
  }

  /// Whether the type mentions any type, const, or lifetime parameter from its enclosing generics.
  pub const fn is_generic_dependent(&self) -> bool {
    self.generic_dependent
  }

  /// The canonical primitive name (`u8`..`isize`, `f32`, `f64`, `bool`, `char`, `str`) when the
  /// peeled type is a bare or `core::primitive::*` / `std::primitive::*` primitive.
  pub const fn primitive(&self) -> Option<&'static str> {
    self.primitive
  }

  /// The canonical integer primitive name when the peeled type is a primitive integer.
  pub fn primitive_integer(&self) -> Option<&'static str> {
    self
      .primitive
      .filter(|name| INTEGER_PRIMITIVES.contains(name))
  }

  /// Whether the peeled type names a primitive other than `expected`'s Rust integer type.
  pub fn wrong_primitive_repr(&self, expected: EnumRepr) -> bool {
    let expected = match expected {
      EnumRepr::U8 => "u8",
      EnumRepr::U16 => "u16",
      EnumRepr::U32 => "u32",
      EnumRepr::I8 => "i8",
      EnumRepr::I16 => "i16",
      EnumRepr::I32 => "i32",
    };
    self
      .primitive
      .is_some_and(|found| found != "str" && found != expected)
  }

  /// The declared type parameter named directly or through `::NonNull`.
  pub fn projected_type_parameter(&self) -> Option<&str> {
    self.projected_param.as_deref()
  }

  /// Whether the peeled type is a bare declared type parameter `T` (without `::NonNull`).
  pub const fn is_bare_type_parameter(&self) -> bool {
    self.bare_param
  }

  /// The structural shape tree used by grammar type-parameter checks.
  pub fn shape(&self) -> &TypeShapeTree {
    &self.shape
  }
}

/// Returns the declared type parameter name when `ty` cannot stand as a union member payload
/// because it is a bare or `::NonNull`-projected type parameter of `generics`.
pub fn union_member_parameter(ty: &Type, generics: &syn::Generics) -> Option<String> {
  inspect_type(ty, &FieldOptions::default(), generics)
    .projected_type_parameter()
    .map(str::to_owned)
}

/// Inspects `ty` once under `options` and `generics`, returning its unwrapped type, kind,
/// nullness, borrowing/readability facts, primitive identity, parameter identity, and shape.
pub fn inspect_type(ty: &Type, options: &FieldOptions, generics: &syn::Generics) -> TypeFacts {
  let unwrapped = unwrap_type(ty);
  let peeled = peel_type(ty);
  let params: Vec<String> = generics
    .type_params()
    .map(|param| bare_ident(&param.ident))
    .collect();
  let declared_lifetimes: Vec<&Lifetime> =
    generics.lifetimes().map(|param| &param.lifetime).collect();

  let primitive = primitive_of(peeled);
  let kind = classify_field_kind(peeled);
  let alternative_scalar = is_alternative_scalar(peeled);
  let projected_param = projected_parameter(peeled, &params);
  let bare_param = is_bare_parameter(peeled, &params);
  let non_null_projection = projected_param.is_some() && !bare_param;
  let nullness = classify_nullness(peeled, kind, options, bare_param, non_null_projection);
  let has_reference = contains_reference(peeled);
  let generic_dependent = is_generic_dependent(peeled, generics);
  let shape = build_shape(peeled, &params);

  let mut lending = LendingWalk::new(&declared_lifetimes);
  lending.walk(
    ty,
    WalkAt {
      layer: Some(options.layer_ref()),
      lends: true,
      borrow: options.is_borrow(),
    },
  );

  TypeFacts {
    unwrapped,
    kind,
    alternative_scalar,
    nullness,
    has_reference,
    lent_lifetimes: lending.lent_lifetimes(),
    unreadable_reference: lending.unreadable,
    generic_dependent,
    primitive,
    projected_param,
    bare_param,
    shape,
  }
}

fn plain_path(path: &Path, names: &[&str]) -> bool {
  path.segments.len() == names.len()
    && path.segments.iter().zip(names).all(|(segment, expected)| {
      same_name(&segment.ident, *expected) && matches!(segment.arguments, PathArguments::None)
    })
}

fn primitive_name_of_path(path: &Path) -> Option<&'static str> {
  let segments: Vec<&syn::PathSegment> = path.segments.iter().collect();
  let last = match segments.as_slice() {
    [only] if path.leading_colon.is_none() => *only,
    [root, module, last]
      if (same_name(&root.ident, "core") || same_name(&root.ident, "std"))
        && same_name(&module.ident, "primitive")
        && matches!(root.arguments, PathArguments::None)
        && matches!(module.arguments, PathArguments::None) =>
    {
      *last
    }
    _ => return None,
  };
  if !matches!(last.arguments, PathArguments::None) {
    return None;
  }
  ALL_PRIMITIVES
    .iter()
    .copied()
    .find(|&primitive| same_name(&last.ident, primitive))
}

fn primitive_of(ty: &Type) -> Option<&'static str> {
  match peel_type(ty) {
    Type::Path(TypePath {
      qself: None, path, ..
    }) => primitive_name_of_path(path),
    _ => None,
  }
}

fn is_primitive(ty: &Type, expected: &str) -> bool {
  primitive_of(ty) == Some(expected)
}

fn is_text_type(ty: &Type) -> bool {
  let Type::Path(path) = peel_type(ty) else {
    return false;
  };
  if path.qself.is_some() {
    return false;
  }
  [
    &["Utf8Bytes"][..],
    &["packvec", "Utf8Bytes"][..],
    &["String"][..],
    &["std", "string", "String"][..],
    &["alloc", "string", "String"][..],
  ]
  .iter()
  .any(|names| plain_path(&path.path, names))
}

/// If `ty` is `Option<T>`, `core::option::Option<T>`, or `std::option::Option<T>` (with one
/// angle-bracketed type argument), returns `&T`.
fn option_inner(ty: &Type) -> Option<&Type> {
  let Type::Path(path) = peel_type(ty) else {
    return None;
  };
  if path.qself.is_some() {
    return None;
  }
  let segments: Vec<_> = path.path.segments.iter().collect();
  let last = *segments.last()?;
  if !same_name(&last.ident, "Option") {
    return None;
  }
  let valid_prefix = match &segments[..segments.len() - 1] {
    [] => path.path.leading_colon.is_none(),
    [a, b] => {
      (same_name(&a.ident, "core") || same_name(&a.ident, "std"))
        && same_name(&b.ident, "option")
        && matches!(a.arguments, PathArguments::None)
        && matches!(b.arguments, PathArguments::None)
    }
    _ => false,
  };
  if !valid_prefix {
    return None;
  }
  let PathArguments::AngleBracketed(args) = &last.arguments else {
    return None;
  };
  if args.args.len() != 1 {
    return None;
  }
  match args.args.first()? {
    GenericArgument::Type(inner) => Some(inner),
    _ => None,
  }
}

/// Whether `ty` is a `Presence<T>` wrapper with one type argument.
fn is_presence_wrapper(ty: &Type) -> bool {
  let Type::Path(path) = peel_type(ty) else {
    return false;
  };
  if path.qself.is_some() {
    return false;
  }
  let Some(last) = path.path.segments.last() else {
    return false;
  };
  if !same_name(&last.ident, "Presence") {
    return false;
  }
  let PathArguments::AngleBracketed(args) = &last.arguments else {
    return false;
  };
  args
    .args
    .iter()
    .any(|arg| matches!(arg, GenericArgument::Type(_)))
}

fn is_alternative_scalar(ty: &Type) -> bool {
  let peeled = peel_type(ty);
  if let Some(prim) = primitive_of(peeled)
    && ALTERNATIVE_SCALAR_PRIMITIVES.contains(&prim)
  {
    return true;
  }
  if let Some(inner) = option_inner(peeled) {
    return option_inner(inner).is_none()
      && primitive_of(inner).is_some_and(|prim| ALTERNATIVE_SCALAR_PRIMITIVES.contains(&prim));
  }
  false
}

fn classify_field_kind(ty: &Type) -> Option<FieldKind> {
  match peel_type(ty) {
    Type::Reference(reference) => match peel_type(&reference.elem) {
      elem if is_primitive(elem, "str") => Some(FieldKind::BorrowedText),
      Type::Slice(slice) if is_primitive(&slice.elem, "u8") => Some(FieldKind::BorrowedBytes),
      _ => None,
    },
    peeled @ Type::Path(path) => {
      if path.qself.is_some() {
        return None;
      }
      if let Some(prim) = primitive_name_of_path(&path.path) {
        return match prim {
          "u32" => Some(FieldKind::U32),
          "i64" => Some(FieldKind::I64),
          "bool" => Some(FieldKind::Bool),
          _ => None,
        };
      }
      if is_text_type(peeled) {
        return Some(FieldKind::Text);
      }
      if let Some(inner) = option_inner(peeled) {
        return match classify_field_kind(inner) {
          Some(FieldKind::Text) => Some(FieldKind::OptionalText),
          Some(FieldKind::U32) => Some(FieldKind::OptionalU32),
          Some(FieldKind::BorrowedText) => Some(FieldKind::OptionalBorrowedText),
          Some(FieldKind::BorrowedBytes) => Some(FieldKind::OptionalBorrowedBytes),
          _ => None,
        };
      }
      // Bare `Option` without `<T>` is not a known std option wrapper; keep nominal message
      // handling only for paths whose segments carry no generic arguments.
      path
        .path
        .segments
        .iter()
        .all(|segment| matches!(segment.arguments, PathArguments::None))
        .then_some(FieldKind::Natural)
    }
    _ => None,
  }
}

fn projected_parameter(ty: &Type, params: &[String]) -> Option<String> {
  match peel_type(ty) {
    Type::Path(TypePath {
      qself: Some(qself),
      path,
      ..
    }) => {
      let projected = path
        .segments
        .last()
        .is_some_and(|last| same_name(&last.ident, "NonNull"));
      if projected {
        projected_parameter(&qself.ty, params)
      } else {
        None
      }
    }
    Type::Path(TypePath {
      qself: None, path, ..
    }) if path.leading_colon.is_none() => {
      let mut segments = path.segments.iter();
      let first = segments.next()?;
      let named = params.iter().any(|param| same_name(&first.ident, param))
        && matches!(first.arguments, PathArguments::None);
      let whole = match segments.next() {
        None => true,
        Some(next) => same_name(&next.ident, "NonNull") && segments.next().is_none(),
      };
      (named && whole).then(|| bare_ident(&first.ident))
    }
    _ => None,
  }
}

fn is_bare_parameter(ty: &Type, params: &[String]) -> bool {
  match peel_type(ty) {
    Type::Path(TypePath {
      qself: None, path, ..
    }) if path.leading_colon.is_none() && path.segments.len() == 1 => {
      let first = &path.segments[0];
      matches!(first.arguments, PathArguments::None)
        && params.iter().any(|param| same_name(&first.ident, param))
    }
    _ => false,
  }
}

fn classify_nullness(
  peeled: &Type,
  kind: Option<FieldKind>,
  options: &FieldOptions,
  bare_param: bool,
  non_null_projection: bool,
) -> FieldNullness {
  if kind.is_some_and(FieldKind::nullable)
    || matches!(options.layer_ref().kind(), LayerKind::Nullable(_))
    || options.is_presence()
    || option_inner(peeled).is_some()
    || is_presence_wrapper(peeled)
  {
    return FieldNullness::Nullable;
  }
  if non_null_projection {
    return FieldNullness::NonNull;
  }
  if bare_param {
    return FieldNullness::Parameter;
  }
  FieldNullness::NonNull
}

fn build_shape(ty: &Type, params: &[String]) -> TypeShapeTree {
  if let Some(name) = projected_parameter(ty, params) {
    return TypeShapeTree::Parameter(name);
  }
  match peel_type(ty) {
    Type::Reference(reference) => {
      TypeShapeTree::Pointer(None, Box::new(build_shape(&reference.elem, params)))
    }
    Type::Array(array) => TypeShapeTree::List(None, Box::new(build_shape(&array.elem, params))),
    Type::Slice(slice) => TypeShapeTree::List(None, Box::new(build_shape(&slice.elem, params))),
    Type::Path(TypePath {
      qself: None, path, ..
    }) => path.segments.last().map_or(TypeShapeTree::Other, |last| {
      let name = bare_ident(&last.ident);
      match (name.as_str(), cow_lifetime(&last.arguments)) {
        ("Cow", Some(lifetime)) => {
          let held = type_arguments(&last.arguments)
            .first()
            .map_or(TypeShapeTree::Other, |ty| build_shape(ty, params));
          TypeShapeTree::Cow(same_name(lifetime, "static"), Box::new(held))
        }
        ("String", _) if matches!(last.arguments, PathArguments::None) => TypeShapeTree::Text,
        (name, _) => match primitive_name_of_path(path) {
          Some("str") => TypeShapeTree::Text,
          Some(primitive) if NUMBER_PRIMITIVES.contains(&primitive) => TypeShapeTree::Number,
          _ => container_shape(name, &last.arguments, params),
        },
      }
    }),
    _ => TypeShapeTree::Other,
  }
}

fn container_shape(name: &str, arguments: &PathArguments, params: &[String]) -> TypeShapeTree {
  let PathArguments::AngleBracketed(arguments) = arguments else {
    return TypeShapeTree::Other;
  };
  let mut types = arguments.args.iter().filter_map(|argument| match argument {
    GenericArgument::Type(ty) => Some(ty),
    _ => None,
  });
  let Some(first) = types.next() else {
    return TypeShapeTree::Other;
  };
  if ONE_CONTAINERS.contains(&name) {
    let element = match peel_type(first) {
      Type::Array(array) if matches!(name, "SmallVec" | "ArrayVec") => &*array.elem,
      _ => first,
    };
    let element = Box::new(build_shape(element, params));
    let owned_name = Some(name.to_owned());
    match name {
      "Option" | "Presence" => TypeShapeTree::Null(owned_name, element),
      "Box" | "Rc" | "Arc" => TypeShapeTree::Pointer(owned_name, element),
      _ => TypeShapeTree::List(owned_name, element),
    }
  } else if TWO_CONTAINERS.contains(&name)
    && let Some(second) = types.next()
  {
    let pair = (build_shape(first, params), build_shape(second, params));
    TypeShapeTree::Map(Some(name.to_owned()), Box::new(pair))
  } else {
    TypeShapeTree::Other
  }
}

fn cow_lifetime(arguments: &PathArguments) -> Option<&Lifetime> {
  let PathArguments::AngleBracketed(arguments) = arguments else {
    return None;
  };
  arguments.args.iter().find_map(|argument| match argument {
    GenericArgument::Lifetime(lifetime) => Some(lifetime),
    _ => None,
  })
}

fn type_arguments(arguments: &PathArguments) -> Vec<&Type> {
  let PathArguments::AngleBracketed(arguments) = arguments else {
    return Vec::new();
  };
  arguments
    .args
    .iter()
    .filter_map(|argument| match argument {
      GenericArgument::Type(ty) => Some(ty),
      GenericArgument::AssocType(binding) => Some(&binding.ty),
      _ => None,
    })
    .collect()
}

fn held_layer(layer: Option<&LayerPlan>, index: usize) -> Option<&LayerPlan> {
  match (layer?.kind(), index) {
    (LayerKind::Nullable(inner) | LayerKind::List(inner) | LayerKind::Set(inner), 0) => Some(inner),
    (LayerKind::Map(key, _), 0) => Some(key),
    (LayerKind::Map(_, value), 1) => Some(value),
    _ => None,
  }
}

#[derive(Clone, Copy)]
struct WalkAt<'l> {
  layer: Option<&'l LayerPlan>,
  lends: bool,
  borrow: bool,
}

struct LendingWalk<'n> {
  declared: &'n [&'n Lifetime],
  lent: Vec<bool>,
  unreadable: Option<Span>,
}

impl<'n> LendingWalk<'n> {
  fn new(declared: &'n [&'n Lifetime]) -> Self {
    Self {
      declared,
      lent: vec![false; declared.len()],
      unreadable: None,
    }
  }

  fn lent_lifetimes(&self) -> Vec<Ident> {
    self
      .declared
      .iter()
      .zip(&self.lent)
      .filter(|(_, lent)| **lent)
      .map(|(lifetime, _)| lifetime.ident.clone())
      .collect()
  }

  fn refuse(&mut self, span: Span) {
    self.unreadable.get_or_insert(span);
  }

  fn index(&self, lifetime: &Lifetime) -> Option<usize> {
    self
      .declared
      .iter()
      .position(|declared| same_name(*declared, lifetime))
  }

  fn lend(&mut self, lifetime: &Lifetime) {
    if let Some(index) = self.index(lifetime) {
      self.lent[index] = true;
    }
  }

  fn walk(&mut self, ty: &Type, at: WalkAt<'_>) {
    let under_nothing = WalkAt {
      layer: None,
      borrow: false,
      ..at
    };
    match peel_type(ty) {
      Type::Reference(reference) => self.reference(reference, at),
      Type::Array(array) => self.walk(
        &array.elem,
        WalkAt {
          layer: held_layer(at.layer, 0),
          borrow: false,
          ..at
        },
      ),
      Type::Slice(slice) => self.walk(
        &slice.elem,
        WalkAt {
          layer: held_layer(at.layer, 0),
          borrow: false,
          ..at
        },
      ),
      Type::Tuple(tuple) => {
        for element in &tuple.elems {
          self.walk(element, under_nothing);
        }
      }
      Type::Path(path) => self.path(path, at),
      _ => {}
    }
  }

  fn reference(&mut self, reference: &TypeReference, at: WalkAt<'_>) {
    let referent = peel_type(&reference.elem);
    let bytes = at
      .layer
      .is_some_and(|layer| matches!(layer.kind(), LayerKind::Leaf(LeafKind::Bytes)));
    let lendable = is_primitive(referent, "str")
      || bytes && matches!(referent, Type::Slice(slice) if is_primitive(&slice.elem, "u8"));
    let index = reference
      .lifetime
      .as_ref()
      .and_then(|lifetime| self.index(lifetime));
    match index {
      Some(index) if at.lends && lendable && reference.mutability.is_none() => {
        self.lent[index] = true;
      }
      _ => self.refuse(reference.and_token.spans[0]),
    }
  }

  fn argument(&mut self, lifetime: &Lifetime) {
    if same_name(lifetime, "static") {
      self.refuse(lifetime.span());
    } else {
      self.lend(lifetime);
    }
  }

  fn path(&mut self, path: &TypePath, at: WalkAt<'_>) {
    let Some(last) = path.path.segments.last() else {
      return;
    };
    let name = bare_ident(&last.ident);
    let types = type_arguments(&last.arguments);
    let known = path.qself.is_none();

    if known
      && name == "Cow"
      && let Some(lifetime) = cow_lifetime(&last.arguments)
    {
      if at.borrow {
        self.lend(lifetime);
      }
      for ty in types {
        self.walk(
          ty,
          WalkAt {
            layer: None,
            borrow: false,
            ..at
          },
        );
      }
      return;
    }

    let pointer = known && matches!(name.as_str(), "Box" | "Rc" | "Arc" | "Presence");
    let container = known
      && !types.is_empty()
      && (ONE_CONTAINERS.contains(&name.as_str()) || TWO_CONTAINERS.contains(&name.as_str()));
    if pointer || container {
      self.lifetimes_of(&last.arguments);
      for (index, ty) in types.into_iter().enumerate() {
        let layer = if pointer && index == 0 {
          at.layer
        } else if pointer {
          None
        } else if name == "Option" && index == 0 {
          match at.layer.map(LayerPlan::kind) {
            Some(LayerKind::Nullable(inner)) => Some(inner.as_ref()),
            Some(
              LayerKind::Leaf(_) | LayerKind::List(_) | LayerKind::Set(_) | LayerKind::Map(_, _),
            ) => at.layer,
            _ => None,
          }
        } else {
          held_layer(at.layer, index)
        };
        let ty = match peel_type(ty) {
          Type::Array(array) if index == 0 && matches!(name.as_str(), "SmallVec" | "ArrayVec") => {
            &*array.elem
          }
          _ => ty,
        };
        let borrow = at.borrow && (pointer || name == "Option");
        self.walk(
          ty,
          WalkAt {
            layer,
            borrow,
            ..at
          },
        );
      }
      return;
    }

    let unknown = WalkAt {
      layer: None,
      lends: false,
      borrow: false,
    };
    if let Some(qself) = &path.qself {
      self.walk(&qself.ty, unknown);
    }
    for segment in &path.path.segments {
      self.lifetimes_of(&segment.arguments);
      for ty in type_arguments(&segment.arguments) {
        self.walk(ty, unknown);
      }
    }
  }

  fn lifetimes_of(&mut self, arguments: &PathArguments) {
    let PathArguments::AngleBracketed(arguments) = arguments else {
      return;
    };
    for argument in &arguments.args {
      if let GenericArgument::Lifetime(lifetime) = argument {
        self.argument(lifetime);
      }
    }
  }
}

fn contains_reference(ty: &Type) -> bool {
  struct Probe(bool);
  impl<'ast> Visit<'ast> for Probe {
    fn visit_type_reference(&mut self, _: &'ast TypeReference) {
      self.0 = true;
    }
  }
  let mut probe = Probe(false);
  probe.visit_type(ty);
  probe.0
}

fn is_generic_dependent(ty: &Type, generics: &syn::Generics) -> bool {
  struct Probe<'a> {
    types: BTreeSet<String>,
    lifetimes: Vec<&'a Lifetime>,
    found: bool,
  }
  impl<'ast> Visit<'ast> for Probe<'_> {
    fn visit_type_path(&mut self, path: &'ast TypePath) {
      if path.qself.is_none()
        && path
          .path
          .segments
          .first()
          .is_some_and(|segment| self.types.contains(&bare_ident(&segment.ident)))
      {
        self.found = true;
      }
      syn::visit::visit_type_path(self, path);
    }
    fn visit_expr_path(&mut self, path: &'ast syn::ExprPath) {
      if path.qself.is_none()
        && path
          .path
          .segments
          .first()
          .is_some_and(|segment| self.types.contains(&bare_ident(&segment.ident)))
      {
        self.found = true;
      }
      syn::visit::visit_expr_path(self, path);
    }
    fn visit_lifetime(&mut self, lifetime: &'ast Lifetime) {
      if self
        .lifetimes
        .iter()
        .any(|declared| same_name(*declared, lifetime))
      {
        self.found = true;
      }
      syn::visit::visit_lifetime(self, lifetime);
    }
  }
  let mut probe = Probe {
    types: generics
      .params
      .iter()
      .filter_map(|param| match param {
        syn::GenericParam::Type(param) => Some(bare_ident(&param.ident)),
        syn::GenericParam::Const(param) => Some(bare_ident(&param.ident)),
        _ => None,
      })
      .collect(),
    lifetimes: generics.lifetimes().map(|param| &param.lifetime).collect(),
    found: false,
  };
  probe.visit_type(ty);
  probe.found
}
