//! Lowering parsed `#[brina(..)]` words into a checked [`brina_codegen::Plan`], with token spans
//! mapped back from model sites.

use std::collections::BTreeMap;

use brina_codegen::{
  AllocatorMode, EnumBuilder, EnumRepr, FieldDraft, FieldKind, FieldOptions, FieldSitePart,
  LayerKind, LayerPlan, LeafKind, MessageBuilder, Plan, PlanError, Shapes, Site, UnionBuilder,
  WireEncoding,
};
use proc_macro2::Span;
use syn::{Data, DeriveInput, Fields, spanned::Spanned as _};

use crate::{
  AllocatorWord, EnumModel, Field, FieldModel, Inside, InterfaceModel, ItemModel, Layer, LeafWord,
  MessageModel, Repr, ShapeWord, Spanned, TypeOptions, UnionModel, WireWord,
};

#[derive(Clone, Copy, Debug)]
struct FieldSpans {
  name: Span,
  ty: Span,
  tag: Span,
  option: Span,
  default: Span,
}

/// Token spans retained from a derive input so model and emission refusals can place their caret
/// at the author's token.
#[derive(Clone, Debug)]
pub struct Spans {
  item: Span,
  options: BTreeMap<&'static str, Span>,
  reserved: BTreeMap<u32, Span>,
  allocator_param: Option<(String, Span)>,
  lent_lifetimes: BTreeMap<String, Span>,
  fields: BTreeMap<String, FieldSpans>,
  variants: BTreeMap<String, Span>,
  variant_payloads: BTreeMap<String, Span>,
}

impl Spans {
  fn new(item: Span) -> Self {
    Self {
      item,
      options: BTreeMap::new(),
      reserved: BTreeMap::new(),
      allocator_param: None,
      lent_lifetimes: BTreeMap::new(),
      fields: BTreeMap::new(),
      variants: BTreeMap::new(),
      variant_payloads: BTreeMap::new(),
    }
  }

  fn record_type_options(&mut self, options: &TypeOptions<Span>) {
    if let Some(&span) = options.flavors_span() {
      self.options.insert("flavors", span);
    }
    if let Some(&span) = options.interface_span() {
      self.options.insert("interface", span);
    }
    if let Some(&span) = options.field_codecs() {
      self.options.insert("field_codecs", span);
    }
    if let Some(selection) = options.shapes() {
      self.options.insert("shapes", *selection.span());
    }
    if let Some(&span) = options.deny_unknown_fields() {
      self.options.insert("deny_unknown_fields", span);
    }
    if let Some(target) = options.equivalent() {
      self.options.insert("equivalent", target.value().span());
    }
    if let Some(allocator) = options.allocator() {
      self.options.insert("allocator", *allocator.span());
      if let AllocatorWord::Parameter(parameter) = allocator.value() {
        self.allocator_param = Some((brina_codegen::bare_ident(parameter), parameter.span()));
      }
    }
    if let Some(id) = options.id() {
      self.options.insert("id", *id.span());
    }
    if let Some(&span) = options.needs_span() {
      self.options.insert("needs", span);
    } else if let Some(first) = options.needs().first() {
      self.options.insert("needs", *first.span());
    }
    if let Some(&span) = options.keep_source() {
      self.options.insert("keep_source", span);
    }
    if let Some(&span) = options.lazy() {
      self.options.insert("lazy", span);
    }
    if let Some(size) = options.unknown_inline() {
      self.options.insert("unknown_inline", *size.span());
    }
    for word in options.reserved() {
      self.reserved.entry(*word.value()).or_insert(*word.span());
    }
  }

  fn record_generics(&mut self, generics: &syn::Generics) {
    let span = generics
      .params
      .iter()
      .find(|param| !matches!(param, syn::GenericParam::Lifetime(_)))
      .map(|param| param.span())
      .or_else(|| {
        generics
          .where_clause
          .as_ref()
          .map(|clause| clause.where_token.span())
      });
    if let Some(span) = span {
      self.options.insert("generics", span);
    }
  }

  /// Resolves a spanless [`Site`] back to the author's token span.
  pub fn span(&self, site: &Site) -> Span {
    match site {
      Site::Item => self.item,
      Site::Option(name) => self.options.get(name).copied().unwrap_or(self.item),
      Site::Reserved(tag) => self.reserved.get(tag).copied().unwrap_or(self.item),
      Site::AllocatorParameter(name) => self
        .allocator_param
        .as_ref()
        .filter(|(recorded, _)| recorded == name)
        .map_or(self.item, |(_, span)| *span),
      Site::LentLifetime(name) => self.lent_lifetimes.get(name).copied().unwrap_or(self.item),
      Site::Field { name, part } => self.fields.get(name).map_or(self.item, |spans| match part {
        FieldSitePart::Name => spans.name,
        FieldSitePart::Type => spans.ty,
        FieldSitePart::Tag => spans.tag,
        FieldSitePart::Option => spans.option,
        FieldSitePart::Default => spans.default,
        _ => spans.ty,
      }),
      Site::Variant(name) => self.variants.get(name).copied().unwrap_or(self.item),
      _ => self.item,
    }
  }

  /// Attaches the author's token span to a spanless [`PlanError`].
  pub fn error(&self, error: PlanError) -> syn::Error {
    let span = match (error.rule(), error.site()) {
      (brina_codegen::Rule::UnionMemberBareParameter, Site::Variant(name)) => self
        .variant_payloads
        .get(name)
        .copied()
        .unwrap_or_else(|| self.span(error.site())),
      _ => self.span(error.site()),
    };
    syn::Error::new(span, error)
  }
}

/// Reads a derive's `#[brina(..)]` attributes and validates them into a checked [`Plan`].
///
/// # Errors
///
/// Grammar refusals and plan validation failures carry the author's token spans.
pub fn parse(input: &DeriveInput) -> syn::Result<Plan> {
  parse_with_spans(input).map(|(plan, _)| plan)
}

/// Reads a derive's `#[brina(..)]` attributes into a checked [`Plan`] and retains [`Spans`] for
/// deferred emission diagnostics.
///
/// # Errors
///
/// Returns the same errors as [`parse`].
pub fn parse_with_spans(input: &DeriveInput) -> syn::Result<(Plan, Spans)> {
  let model = crate::words(input)?;
  match model {
    ItemModel::Message(model) => message_from_derive(input, &model),
    ItemModel::Enum(model) => enum_from_derive(input, &model),
    ItemModel::Union(model) => union_from_derive(input, &model),
    ItemModel::Interface(model) => interface_from_derive(input, &model),
  }
}

fn enum_repr(repr: Repr) -> EnumRepr {
  match repr {
    Repr::U8 => EnumRepr::U8,
    Repr::U16 => EnumRepr::U16,
    Repr::U32 => EnumRepr::U32,
    Repr::I8 => EnumRepr::I8,
    Repr::I16 => EnumRepr::I16,
    Repr::I32 => EnumRepr::I32,
  }
}

fn allocator_mode<S>(word: Option<&Spanned<AllocatorWord, S>>) -> AllocatorMode {
  match word.map(Spanned::value) {
    None => AllocatorMode::Global,
    Some(AllocatorWord::Any) => AllocatorMode::Any,
    Some(AllocatorWord::Parameter(parameter)) => AllocatorMode::Parameter(parameter.clone()),
    Some(AllocatorWord::Fixed(path)) => AllocatorMode::Fixed(path.clone()),
  }
}

pub(crate) fn lower_layer(layer: &Layer<Span>) -> LayerPlan {
  let kind = match layer.inside() {
    Inside::Open => LayerKind::Open,
    Inside::Leaf(word) => LayerKind::Leaf(match word.value() {
      LeafWord::String => LeafKind::String,
      LeafWord::Bytes => LeafKind::Bytes,
      LeafWord::Fixed128 => LeafKind::Fixed128,
      LeafWord::Fixed256 => LeafKind::Fixed256,
    }),
    Inside::Nullable(inner) => LayerKind::Nullable(Box::new(lower_layer(inner))),
    Inside::List(inner) => LayerKind::List(Box::new(lower_layer(inner))),
    Inside::Set(inner) => LayerKind::Set(Box::new(lower_layer(inner))),
    Inside::Map(pair) => LayerKind::Map(
      Box::new(lower_layer(pair.key())),
      Box::new(lower_layer(pair.value())),
    ),
  };
  let mut lowered = LayerPlan::new(kind);
  if let Some(word) = layer.options().wire() {
    let wire = match word.value() {
      WireWord::Varint => WireEncoding::Varint,
      WireWord::Fixed32 => WireEncoding::Fixed32,
      WireWord::Fixed64 => WireEncoding::Fixed64,
    };
    lowered = lowered.with_wire(wire);
  }
  if layer.options().packed().is_some() {
    lowered = lowered.packed();
  }
  if let Some(proxy) = layer.options().proxy() {
    lowered = lowered.with_proxy(proxy.value().clone());
  }
  lowered
}

fn unsupported_flavors(options: &TypeOptions<Span>, input: &DeriveInput) -> syn::Result<()> {
  if !options.flavors().sheer() || options.flavors().json() {
    let span = options
      .flavors_span()
      .copied()
      .unwrap_or_else(|| input.ident.span());
    return Err(syn::Error::new(
      span,
      "option `flavors` with non-brina flavors is not yet supported",
    ));
  }
  Ok(())
}

fn layer_option_span(layer: &Layer<Span>) -> Option<Span> {
  if let Some(wire) = layer.options().wire() {
    return Some(*wire.span());
  }
  if let Some(&packed) = layer.options().packed() {
    return Some(packed);
  }
  if let Some(proxy) = layer.options().proxy() {
    return Some(*proxy.span());
  }
  match layer.inside() {
    Inside::Open => None,
    Inside::Leaf(leaf) => Some(*leaf.span()),
    Inside::Nullable(inner) | Inside::List(inner) | Inside::Set(inner) => {
      layer_option_span(inner).or_else(|| layer.span().copied())
    }
    Inside::Map(pair) => layer_option_span(pair.key())
      .or_else(|| layer_option_span(pair.value()))
      .or_else(|| layer.span().copied()),
  }
}

fn lower_fields(
  input: &DeriveInput,
  model_fields: &[Field],
  mut builder: MessageBuilder,
  spans: &mut Spans,
) -> syn::Result<MessageBuilder> {
  let Data::Struct(data) = &input.data else {
    return Err(syn::Error::new(
      input.ident.span(),
      "a message must be a struct",
    ));
  };
  let Fields::Named(named) = &data.fields else {
    return Err(syn::Error::new(
      input.ident.span(),
      "a message needs named fields",
    ));
  };
  for field in &named.named {
    let ident = field.ident.as_ref().expect("named field");
    let key = brina_codegen::bare_ident(ident);
    let model_field = model_fields
      .iter()
      .find(|item| brina_codegen::same_name(item.name(), ident))
      .expect("same field");
    let kept = match model_field.model() {
      FieldModel::Kept(kept) => kept,
      FieldModel::Skipped(skipped) => {
        spans.fields.insert(
          key,
          FieldSpans {
            name: ident.span(),
            ty: field.ty.span(),
            tag: ident.span(),
            option: *skipped.span(),
            default: ident.span(),
          },
        );
        builder = builder.skip_ident(ident.clone(), field.vis.clone(), field.ty.clone());
        continue;
      }
    };
    if let Some(inline) = kept.inline() {
      return Err(syn::Error::new(
        *inline.span(),
        "option `inline` is not yet supported",
      ));
    }
    if let Some(first) = kept.json().first() {
      return Err(syn::Error::new(
        *first.word().span(),
        "option `json` is not yet supported",
      ));
    }
    if kept.args().is_some() {
      return Err(syn::Error::new(
        field.span(),
        "option `args` is not yet supported",
      ));
    }
    let tag = kept
      .tag()
      .ok_or_else(|| syn::Error::new(ident.span(), "a field needs a tag"))?;
    let option_span = kept
      .stream()
      .or(kept.presence())
      .or(kept.borrow())
      .or(kept.keep_source())
      .copied()
      .or_else(|| layer_option_span(kept.layer()))
      .unwrap_or_else(|| field.ty.span());
    let default_span = kept
      .default()
      .map(|default| *default.span())
      .unwrap_or_else(|| field.ty.span());
    spans.fields.insert(
      key,
      FieldSpans {
        name: ident.span(),
        ty: field.ty.span(),
        tag: *tag.span(),
        option: option_span,
        default: default_span,
      },
    );
    let kind = model_field
      .type_facts()
      .and_then(|facts| facts.kind())
      .unwrap_or(FieldKind::Structured);
    let mut options = FieldOptions::default().layer(lower_layer(kept.layer()));
    if kept.stream().is_some() {
      options = options.stream();
    }
    if kept.presence().is_some() {
      options = options.presence();
    }
    if kept.borrow().is_some() {
      options = options.borrow();
    }
    if kept.keep_source().is_some() {
      options = options.keep_source();
    }
    if let Some(default) = kept.default() {
      options = options.default_with_span(default.value().clone(), *default.span());
    }
    let draft = FieldDraft::new(
      ident.clone(),
      field.vis.clone(),
      field.ty.clone(),
      *tag.value(),
      kind,
    )
    .with_options(options)
    .with_tag_span(*tag.span())
    .with_docs(doc_lines(&field.attrs));
    builder = builder.push(draft);
  }
  Ok(builder)
}

fn message_from_derive(input: &DeriveInput, model: &MessageModel) -> syn::Result<(Plan, Spans)> {
  unsupported_flavors(model.options(), input)?;
  let mut spans = Spans::new(input.ident.span());
  spans.record_type_options(model.options());
  spans.record_generics(&input.generics);
  let mut builder = MessageBuilder::at(input.ident.clone(), input.vis.clone());
  builder = lower_fields(input, model.fields(), builder, &mut spans)?;
  if !input.generics.params.is_empty() || input.generics.where_clause.is_some() {
    builder = builder.generics(input.generics.clone());
  }
  if let Some(selection) = model.options().shapes() {
    let mut owned = false;
    let mut borrowed = false;
    let mut partial = false;
    let mut partial_borrowed = false;
    for shape in selection.value() {
      match shape.value() {
        ShapeWord::Owned => owned = true,
        ShapeWord::Borrowed => borrowed = true,
        ShapeWord::Partial => partial = true,
        ShapeWord::PartialBorrowed => partial_borrowed = true,
      }
    }
    let shapes = Shapes::try_new(owned, borrowed, partial, partial_borrowed)
      .map_err(|error| syn::Error::new(*selection.span(), error))?;
    builder = builder.shapes(shapes);
  }
  if model.options().allocator().is_some() {
    builder = builder.allocator(allocator_mode(model.options().allocator()));
  }
  for word in model.options().reserved() {
    builder = builder.reserve(*word.value());
  }
  if model.options().field_codecs().is_some() {
    builder = builder.field_codecs();
  }
  if model.options().deny_unknown_fields().is_some() {
    builder = builder.deny_unknown_fields();
  }
  if model.borrows().is_some() {
    builder = builder.borrowed();
  }
  if let Some(target) = model.options().equivalent() {
    builder = builder.equivalent(target.value().clone());
  }
  if let Some(id) = model.options().id() {
    builder = builder.id(*id.value());
  }
  if !model.options().needs().is_empty() {
    builder = builder.needs(
      model
        .options()
        .needs()
        .iter()
        .map(|path| path.value().clone())
        .collect(),
    );
  }
  if model.options().keep_source().is_some() {
    builder = builder.keep_source();
  }
  if model.options().lazy().is_some() {
    builder = builder.lazy();
  }
  if let Some(size) = model.options().unknown_inline() {
    builder = builder.unknown_inline(*size.value());
  }
  if let Some(path) = model.options().crate_path() {
    builder = builder.crate_path(path.clone());
  }
  let plan = builder.build().map_err(|error| spans.error(error))?;
  Ok((plan, spans))
}

fn interface_from_derive(
  input: &DeriveInput,
  model: &InterfaceModel,
) -> syn::Result<(Plan, Spans)> {
  unsupported_flavors(model.options(), input)?;
  let mut spans = Spans::new(input.ident.span());
  spans.record_type_options(model.options());
  spans.record_generics(&input.generics);
  let mut builder = MessageBuilder::at(input.ident.clone(), input.vis.clone());
  builder = lower_fields(input, model.fields(), builder, &mut spans)?;
  if !input.generics.params.is_empty() || input.generics.where_clause.is_some() {
    builder = builder.generics(input.generics.clone());
  }
  if model.options().allocator().is_some() {
    builder = builder.allocator(allocator_mode(model.options().allocator()));
  }
  for word in model.options().reserved() {
    builder = builder.reserve(*word.value());
  }
  builder = builder.interface(
    model
      .implementors()
      .iter()
      .map(|path| path.value().clone())
      .collect(),
  );
  if !model.options().needs().is_empty() {
    builder = builder.needs(
      model
        .options()
        .needs()
        .iter()
        .map(|path| path.value().clone())
        .collect(),
    );
  }
  if model.options().keep_source().is_some() {
    builder = builder.keep_source();
  }
  if model.options().lazy().is_some() {
    builder = builder.lazy();
  }
  if let Some(size) = model.options().unknown_inline() {
    builder = builder.unknown_inline(*size.value());
  }
  if let Some(path) = model.options().crate_path() {
    builder = builder.crate_path(path.clone());
  }
  let plan = builder.build().map_err(|error| spans.error(error))?;
  Ok((plan, spans))
}

fn enum_from_derive(input: &DeriveInput, model: &EnumModel) -> syn::Result<(Plan, Spans)> {
  unsupported_flavors(model.options(), input)?;
  let Data::Enum(data) = &input.data else {
    return Err(syn::Error::new(
      input.ident.span(),
      "an enum needs variants",
    ));
  };
  let mut spans = Spans::new(input.ident.span());
  spans.record_type_options(model.options());
  let mut builder = EnumBuilder::at(
    input.ident.clone(),
    input.vis.clone(),
    enum_repr(model.repr()),
  )
  .generics(input.generics.clone());
  for variant in &data.variants {
    spans.variants.insert(
      brina_codegen::bare_ident(&variant.ident),
      variant.ident.span(),
    );
    let unknown = model
      .unknown()
      .is_some_and(|name| brina_codegen::same_name(name, &variant.ident));
    let number = model
      .values()
      .iter()
      .find(|value| brina_codegen::same_name(value.name(), &variant.ident))
      .and_then(|value| value.number())
      .map(|number| *number.value());
    let payloads = match &variant.fields {
      Fields::Unit => Vec::new(),
      Fields::Unnamed(fields) if fields.unnamed.len() == 1 => fields
        .unnamed
        .iter()
        .map(|field| brina_codegen::unwrap_type(&field.ty))
        .collect(),
      _ => {
        return Err(syn::Error::new(
          variant.span(),
          "this enum variant form is not supported",
        ));
      }
    };
    if unknown {
      let Some(payload) = payloads.into_iter().next() else {
        return Err(syn::Error::new(
          variant.ident.span(),
          "unknown variant must hold the enum representation",
        ));
      };
      builder = builder.unknown_at(variant.ident.clone(), payload);
    } else {
      let Some(number) = number else {
        return Err(syn::Error::new(
          variant.ident.span(),
          "variant needs a number",
        ));
      };
      if !payloads.is_empty() {
        return Err(syn::Error::new(
          variant.span(),
          "this enum variant form is not supported",
        ));
      }
      builder = builder.variant_at(variant.ident.clone(), number);
    }
  }
  if let Some(path) = model.options().crate_path() {
    builder = builder.crate_path(path.clone());
  }
  let plan = builder.build().map_err(|error| spans.error(error))?;
  Ok((plan, spans))
}

fn union_from_derive(input: &DeriveInput, model: &UnionModel) -> syn::Result<(Plan, Spans)> {
  unsupported_flavors(model.options(), input)?;
  let mut unsupported: Option<syn::Error> = None;
  if !model.options().needs().is_empty() {
    let span = model
      .options()
      .needs_span()
      .copied()
      .unwrap_or_else(|| *model.options().needs()[0].span());
    let err = syn::Error::new(span, "option `needs` is not yet supported on a union");
    unsupported = Some(err);
  }
  if let Some(&span) = model.options().lazy() {
    let err = syn::Error::new(span, "option `lazy` is not yet supported on a union");
    match &mut unsupported {
      Some(existing) => existing.combine(err),
      None => unsupported = Some(err),
    }
  }
  if let Some(err) = unsupported {
    return Err(err);
  }
  let Data::Enum(data) = &input.data else {
    return Err(syn::Error::new(
      input.ident.span(),
      "a union needs variants",
    ));
  };
  let mut spans = Spans::new(input.ident.span());
  spans.record_type_options(model.options());
  let mut builder = UnionBuilder::at(input.ident.clone(), input.vis.clone());
  if !input.generics.params.is_empty() || input.generics.where_clause.is_some() {
    builder = builder.generics(input.generics.clone());
  }
  if model.options().allocator().is_some() {
    builder = builder.allocator(allocator_mode(model.options().allocator()));
  }
  for word in model.options().reserved() {
    builder = builder.reserve(*word.value());
  }
  if model.borrows().is_some() {
    builder = builder.borrowed();
  }
  for variant in &data.variants {
    spans.variants.insert(
      brina_codegen::bare_ident(&variant.ident),
      variant.ident.span(),
    );
    let unknown = model
      .unknown()
      .is_some_and(|name| brina_codegen::same_name(name, &variant.ident));
    let number = model
      .members()
      .iter()
      .find(|member| brina_codegen::same_name(member.name(), &variant.ident))
      .and_then(|member| member.number())
      .map(|number| *number.value());
    let payloads: Vec<_> = match &variant.fields {
      Fields::Unnamed(fields) if fields.unnamed.len() == if unknown { 2 } else { 1 } => {
        if !unknown && let Some(first) = fields.unnamed.first() {
          spans
            .variant_payloads
            .insert(brina_codegen::bare_ident(&variant.ident), first.ty.span());
        }
        fields
          .unnamed
          .iter()
          .map(|field| brina_codegen::unwrap_type(&field.ty))
          .collect()
      }
      _ => {
        return Err(syn::Error::new(
          variant.span(),
          "this union member has the wrong number of payloads",
        ));
      }
    };
    if unknown {
      builder = builder.unknown_at(variant.ident.clone(), payloads);
    } else {
      let Some(number) = number else {
        return Err(syn::Error::new(
          variant.ident.span(),
          "member number must be positive",
        ));
      };
      let payload = payloads.into_iter().next().expect("checked union payload");
      builder = builder.member_at(variant.ident.clone(), number, payload);
    }
  }
  if let Some(path) = model.options().crate_path() {
    builder = builder.crate_path(path.clone());
  }
  let plan = builder.build().map_err(|error| spans.error(error))?;
  Ok((plan, spans))
}

/// Extracts string-literal documentation lines (`///` and `#[doc = "..."]`) from `attrs`.
fn doc_lines(attrs: &[syn::Attribute]) -> Vec<String> {
  let mut lines = Vec::new();
  for attr in attrs {
    if !brina_codegen::same_name(attr.path(), "doc") {
      continue;
    }
    let syn::Meta::NameValue(name_value) = &attr.meta else {
      continue;
    };
    let syn::Expr::Lit(syn::ExprLit {
      lit: syn::Lit::Str(text),
      ..
    }) = &name_value.value
    else {
      continue;
    };
    let value = text.value();
    if value.is_empty() {
      lines.push(String::new());
    } else {
      for line in value.lines() {
        lines.push(line.strip_prefix(' ').unwrap_or(line).to_owned());
      }
    }
  }
  lines
}
