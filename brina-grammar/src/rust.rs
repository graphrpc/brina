//! From a `syn::DeriveInput` to words, and from refusals back to `syn::Error`.

use brina_codegen::{FieldOptions, TypeFacts, TypeShapeTree, inspect_type};
use proc_macro2::{Delimiter, Group, Span, TokenStream, TokenTree};
use syn::{Attribute, Data, DeriveInput, Fields, Ident, Lifetime, Lit, MacroDelimiter, Meta, Type};

use crate::{
  entry::{Entry, MAX_DEPTH, Spanned, Value},
  item::{self, Body, FieldItem, Item, ItemModel, VariantItem, plain},
  layer::{Shape, TypeShape},
  refusal::{Refusal, RefusalKind},
};

/// Reads a derive's input into its attribute word model.
///
/// # Errors
///
/// Every refusal of the input, combined into one error, each at its own token.
pub fn words(input: &DeriveInput) -> syn::Result<ItemModel> {
  let mut refusals = Vec::new();
  let item = take_apart(input, &mut refusals);
  let model = item::read(item, &mut refusals);
  let mut errors = refusals
    .iter()
    .map(|refusal| syn::Error::new(*refusal.span(), refusal));
  match errors.next() {
    Some(mut error) => {
      for next in errors {
        error.combine(next);
      }
      Err(error)
    }
    None => Ok(model),
  }
}

fn take_apart(input: &DeriveInput, refusals: &mut Vec<Refusal<Span>>) -> Item {
  check_packed_repr(&input.attrs, refusals);
  let words = words_of(&input.attrs, refusals).entries;
  let params: Vec<String> = input
    .generics
    .type_params()
    .map(|param| plain(&param.ident))
    .collect();
  let lifetimes = input
    .generics
    .lifetimes()
    .map(|param| param.lifetime.clone())
    .collect();
  for param in &input.generics.params {
    let attrs = match param {
      syn::GenericParam::Lifetime(param) => &param.attrs,
      syn::GenericParam::Type(param) => &param.attrs,
      syn::GenericParam::Const(param) => &param.attrs,
    };
    misplaced(attrs, refusals);
  }

  let body = match &input.data {
    Data::Struct(data) => match &data.fields {
      Fields::Named(fields) => Body::Named(
        fields
          .named
          .iter()
          .filter_map(|field| {
            let parsed = words_of(&field.attrs, refusals);
            let facts = inspect_type(&field.ty, &FieldOptions::default(), &input.generics);
            field.ident.clone().map(|name| FieldItem {
              name,
              words: parsed.entries,
              refused_tag: parsed.refused_tag,
              shape: TypeShape(shape_from_tree(facts.shape())),
              ty: field.ty.clone(),
            })
          })
          .collect(),
      ),
      _ => Body::Unnamed,
    },
    Data::Enum(data) => Body::Variants(
      data
        .variants
        .iter()
        .map(|variant| {
          let parsed = words_of(&variant.attrs, refusals);
          for field in &variant.fields {
            misplaced(&field.attrs, refusals);
          }
          let first = variant.fields.iter().next();
          VariantItem {
            name: variant.ident.clone(),
            words: parsed.entries,
            refused_number: parsed.refused_number,
            holds: variant.fields.len(),
            named: matches!(variant.fields, Fields::Named(_)),
            types: variant
              .fields
              .iter()
              .map(|field| field.ty.clone())
              .collect(),
            parameter: first
              .filter(|_| variant.fields.len() == 1)
              .and_then(|field| {
                brina_codegen::union_member_parameter(&field.ty, &input.generics)
                  .map(|name| (name, syn::spanned::Spanned::span(&field.ty)))
              }),
          }
        })
        .collect(),
    ),
    Data::Union(_) => Body::Unnamed,
  };

  Item {
    name: input.ident.clone(),
    generics: input.generics.clone(),
    lifetimes,
    params,
    words,
    body,
    non_exhaustive: input
      .attrs
      .iter()
      .any(|attr| brina_codegen::same_name(attr.path(), "non_exhaustive")),
  }
}

/// Refuses `#[repr(packed)]` and `#[repr(packed(N))]` at the `packed` item in the attribute.
fn check_packed_repr(attrs: &[Attribute], refusals: &mut Vec<Refusal<Span>>) {
  for attr in attrs {
    if !brina_codegen::same_name(attr.path(), "repr") {
      continue;
    }
    let mut packed = None;
    let _ = attr.parse_nested_meta(|meta| {
      if brina_codegen::same_name(&meta.path, "packed") {
        packed = Some(syn::spanned::Spanned::span(&meta.path));
      }
      if meta.input.peek(syn::token::Paren) {
        let content;
        syn::parenthesized!(content in meta.input);
        let _: TokenStream = content.parse()?;
      }
      Ok(())
    });
    if let Some(span) = packed {
      refusals.push(Refusal::new(RefusalKind::PackedRepr, span));
    }
  }
}

/// Refuses `#[brina(..)]` where nothing reads it.
fn misplaced(attrs: &[Attribute], refusals: &mut Vec<Refusal<Span>>) {
  for attr in attrs {
    if brina_codegen::same_name(attr.path(), "brina") {
      let span = syn::spanned::Spanned::span(attr.path());
      refusals.push(Refusal::new(RefusalKind::MisplacedAttribute, span));
    }
  }
}

struct ParsedWords {
  entries: Vec<Entry<Span>>,
  refused_tag: bool,
  refused_number: bool,
}

/// The words of every `#[brina(..)]` among `attrs`: two attributes say what one says.
fn words_of(attrs: &[Attribute], refusals: &mut Vec<Refusal<Span>>) -> ParsedWords {
  let mut parsed = ParsedWords {
    entries: Vec::new(),
    refused_tag: false,
    refused_number: false,
  };
  for attr in attrs {
    if !brina_codegen::same_name(attr.path(), "brina") {
      continue;
    }
    match &attr.meta {
      Meta::List(list) if matches!(list.delimiter, MacroDelimiter::Paren(_)) => {
        entries(list.tokens.clone(), 0, refusals, &mut parsed);
      }
      _ => {
        let span = syn::spanned::Spanned::span(attr.path());
        refusals.push(Refusal::new(RefusalKind::AttributeForm, span));
      }
    }
  }
  parsed
}

/// Splits tokens at the commas that are not inside a group, nor, after a `=`, inside the angle
/// brackets of a path. Gives each part, and the comma that ends it.
fn split(tokens: TokenStream) -> Vec<(Vec<TokenTree>, Option<Span>)> {
  let mut parts = Vec::new();
  let mut part = Vec::new();
  let mut angles = 0usize;
  let mut in_value = false;
  let mut after_minus = false;
  for token in tokens {
    let mut minus = false;
    if let TokenTree::Punct(punct) = &token {
      match punct.as_char() {
        ',' if angles == 0 => {
          parts.push((std::mem::take(&mut part), Some(punct.span())));
          in_value = false;
          continue;
        }
        '=' => in_value = true,
        '<' if in_value => angles += 1,
        // The `>` of `->` closes nothing.
        '>' if !after_minus => angles = angles.saturating_sub(1),
        '-' => minus = punct.spacing() == proc_macro2::Spacing::Joint,
        _ => {}
      }
    }
    after_minus = minus;
    part.push(token);
  }
  if !part.is_empty() {
    parts.push((part, None));
  }
  parts
}

/// Puts the content of a group without delimiters in its place: `macro_rules!` wraps what it
/// substitutes in one.
fn flatten(tokens: Vec<TokenTree>) -> Vec<TokenTree> {
  let mut flat = Vec::with_capacity(tokens.len());
  let mut pending: Vec<std::vec::IntoIter<TokenTree>> = vec![tokens.into_iter()];
  while let Some(last) = pending.last_mut() {
    match last.next() {
      Some(TokenTree::Group(group)) if group.delimiter() == Delimiter::None => {
        pending.push(group.stream().into_iter().collect::<Vec<_>>().into_iter());
      }
      Some(token) => flat.push(token),
      None => {
        pending.pop();
      }
    }
  }
  flat
}

/// Reads `word`, `word = value` and `word(..)`, separated by commas. A part that is none of these is
/// refused and left out, and the others are read.
fn entries(
  tokens: TokenStream,
  depth: usize,
  refusals: &mut Vec<Refusal<Span>>,
  out: &mut ParsedWords,
) {
  for (part, comma) in split(tokens) {
    let part = flatten(part);
    let mut rest = part.into_iter();
    let ident = match rest.next() {
      Some(TokenTree::Ident(ident)) => ident,
      Some(other) => {
        refusals.push(Refusal::new(RefusalKind::ExpectedWord, other.span()));
        continue;
      }
      None => {
        if let Some(comma) = comma {
          refusals.push(Refusal::new(RefusalKind::ExpectedWord, comma));
        }
        continue;
      }
    };
    let word = Spanned::new(plain(&ident), ident.span());
    let rest: Vec<TokenTree> = rest.collect();
    if let Some(value) = value(&word, &rest, depth, refusals) {
      out.entries.push(Entry::new(word, value));
    } else if depth == 0 {
      if word.value() == "tag" {
        out.refused_tag = true;
      } else if word.value() == "number" {
        out.refused_number = true;
      }
    }
  }
}

/// Reads what follows a word.
fn value(
  word: &Spanned<String, Span>,
  rest: &[TokenTree],
  depth: usize,
  refusals: &mut Vec<Refusal<Span>>,
) -> Option<Value<Span>> {
  match rest {
    [] => Some(Value::Bare),
    [TokenTree::Group(group)] if group.delimiter() == Delimiter::Parenthesis => {
      grouped(word, group, depth, refusals)
    }
    [TokenTree::Punct(punct), after @ ..] if punct.as_char() == '=' => {
      match assigned(word.value(), depth, after) {
        ParsedValue::Value(value) => Some(value),
        ParsedValue::UnknownSuffix(suffix, span) => {
          refusals.push(Refusal::new(
            RefusalKind::UnknownIntegerSuffix(suffix),
            span,
          ));
          None
        }
        ParsedValue::Invalid => {
          let span = after.first().map_or_else(|| punct.span(), TokenTree::span);
          refusals.push(Refusal::new(RefusalKind::ExpectedValue, span));
          None
        }
      }
    }
    [first, ..] => {
      refusals.push(Refusal::new(RefusalKind::UnexpectedToken, first.span()));
      None
    }
  }
}

fn grouped(
  word: &Spanned<String, Span>,
  group: &Group,
  depth: usize,
  refusals: &mut Vec<Refusal<Span>>,
) -> Option<Value<Span>> {
  // Inside `json(..)` these two are words like any other, and are kept as they were written.
  if depth == 0 && word.value() == "reserved" {
    return reserved_integers(group.stream(), refusals);
  }
  // `allocator` never takes a parenthesized group; leaving it empty keeps one error at `allocator`.
  if depth == 0 && word.value() == "allocator" {
    return Some(Value::Group(Vec::new()));
  }
  if depth == 0 && matches!(word.value().as_str(), "implementors" | "needs") {
    let before = refusals.len();
    let mut paths = Vec::new();
    for (part, _) in split_types(group.stream()) {
      let span = part.first().map_or_else(|| group.span(), TokenTree::span);
      match syn::parse2::<syn::Path>(part.into_iter().collect()) {
        Ok(path) => paths.push(Spanned::new(path, span)),
        Err(_) => refusals.push(Refusal::new(RefusalKind::ExpectedValue, span)),
      }
    }
    // A list with no type in it is refused as `implementors()` or `needs()` is, and once.
    if paths.is_empty() {
      refusals.truncate(before);
    }
    return Some(Value::Paths(paths));
  }
  if depth >= MAX_DEPTH {
    refusals.push(Refusal::new(RefusalKind::TooDeep, *word.span()));
    return Some(Value::Group(Vec::new()));
  }
  let before = refusals.len();
  let mut inner = ParsedWords {
    entries: Vec::new(),
    refused_tag: false,
    refused_number: false,
  };
  entries(group.stream(), depth + 1, refusals, &mut inner);
  // The same for `json(..)` with no word in it.
  if depth == 0 && word.value() == "json" && inner.entries.is_empty() {
    refusals.truncate(before);
  }
  Some(Value::Group(inner.entries))
}

/// The numbers of a `reserved(..)` list, refusing unknown integer suffixes at each literal.
fn reserved_integers(
  tokens: TokenStream,
  refusals: &mut Vec<Refusal<Span>>,
) -> Option<Value<Span>> {
  let mut numbers = Vec::new();
  let mut saw_bad_suffix = false;
  let mut saw_non_int = false;
  for (part, _) in split(tokens) {
    match assigned("reserved", 0, &flatten(part)) {
      ParsedValue::Value(Value::Integer(number)) => numbers.push(number),
      ParsedValue::UnknownSuffix(suffix, span) => {
        refusals.push(Refusal::new(
          RefusalKind::UnknownIntegerSuffix(suffix),
          span,
        ));
        saw_bad_suffix = true;
      }
      _ => saw_non_int = true,
    }
  }
  if saw_non_int {
    Some(Value::Integers(Vec::new()))
  } else if saw_bad_suffix && numbers.is_empty() {
    None
  } else {
    Some(Value::Integers(numbers))
  }
}

/// The same as [`split`] for a list of types, in which every `<` opens.
fn split_types(tokens: TokenStream) -> Vec<(Vec<TokenTree>, Option<Span>)> {
  let mut parts = Vec::new();
  let mut part = Vec::new();
  let mut angles = 0usize;
  let mut after_minus = false;
  for token in tokens {
    let mut minus = false;
    if let TokenTree::Punct(punct) = &token {
      match punct.as_char() {
        ',' if angles == 0 => {
          parts.push((std::mem::take(&mut part), Some(punct.span())));
          after_minus = false;
          continue;
        }
        '<' => angles += 1,
        // The `>` of `->` closes nothing.
        '>' if !after_minus => angles = angles.saturating_sub(1),
        '-' => minus = punct.spacing() == proc_macro2::Spacing::Joint,
        _ => {}
      }
    }
    after_minus = minus;
    part.push(token);
  }
  if !part.is_empty() {
    parts.push((part, None));
  }
  parts
}

enum ParsedValue {
  Value(Value<Span>),
  UnknownSuffix(String, Span),
  Invalid,
}

/// Reads what follows `word =`.
fn assigned(word: &str, depth: usize, tokens: &[TokenTree]) -> ParsedValue {
  match tokens {
    [TokenTree::Punct(minus), TokenTree::Literal(literal)] if minus.as_char() == '-' => {
      match literal_value(literal.clone()) {
        ParsedValue::Value(Value::Integer(number)) => {
          let span = minus.span().join(literal.span()).unwrap_or(literal.span());
          ParsedValue::Value(Value::Integer(Spanned::new(
            number.value().saturating_neg(),
            span,
          )))
        }
        ParsedValue::UnknownSuffix(suffix, span) => ParsedValue::UnknownSuffix(suffix, span),
        _ => ParsedValue::Invalid,
      }
    }
    [TokenTree::Literal(literal)] => literal_value(literal.clone()),
    [] => ParsedValue::Invalid,
    [TokenTree::Ident(ident)]
      if !matches!(word, "as" | "crate" | "default")
        && !(depth == 0 && matches!(word, "allocator" | "equivalent")) =>
    {
      ParsedValue::Value(Value::Word(Spanned::new(plain(ident), ident.span())))
    }
    [first, ..] => match syn::parse2::<syn::Path>(tokens.iter().cloned().collect()) {
      Ok(path) => ParsedValue::Value(Value::Path(Spanned::new(path, first.span()))),
      Err(_) => ParsedValue::Invalid,
    },
  }
}

fn is_rust_integer_suffix(suffix: &str) -> bool {
  matches!(
    suffix,
    "" | "i8"
      | "i16"
      | "i32"
      | "i64"
      | "i128"
      | "isize"
      | "u8"
      | "u16"
      | "u32"
      | "u64"
      | "u128"
      | "usize"
  )
}

fn literal_value(literal: proc_macro2::Literal) -> ParsedValue {
  let span = literal.span();
  let Ok(lit) = syn::parse2::<Lit>(TokenTree::Literal(literal).into()) else {
    return ParsedValue::Invalid;
  };
  match lit {
    Lit::Int(number) => {
      let suffix = number.suffix();
      if !is_rust_integer_suffix(suffix) {
        return ParsedValue::UnknownSuffix(suffix.to_owned(), span);
      }
      let value = number.base10_parse::<i128>().unwrap_or_else(|_| {
        // Too large for any word, on whichever side of zero.
        if number.base10_digits().starts_with('-') {
          i128::MIN
        } else {
          i128::MAX
        }
      });
      ParsedValue::Value(Value::Integer(Spanned::new(value, span)))
    }
    Lit::Str(text) => ParsedValue::Value(Value::Text(Spanned::new(text.value(), span))),
    _ => ParsedValue::Invalid,
  }
}

fn shape_from_tree(tree: &TypeShapeTree) -> Shape {
  match tree {
    TypeShapeTree::Parameter(name) => Shape::Parameter(name.clone()),
    TypeShapeTree::Null(name, inner) => Shape::Null(name.clone(), Box::new(shape_from_tree(inner))),
    TypeShapeTree::Pointer(name, inner) => {
      Shape::Pointer(name.clone(), Box::new(shape_from_tree(inner)))
    }
    TypeShapeTree::List(name, inner) => Shape::List(name.clone(), Box::new(shape_from_tree(inner))),
    TypeShapeTree::Map(name, pair) => Shape::Map(
      name.clone(),
      Box::new((shape_from_tree(&pair.0), shape_from_tree(&pair.1))),
    ),
    TypeShapeTree::Cow(is_static, inner) => {
      Shape::Cow(*is_static, Box::new(shape_from_tree(inner)))
    }
    TypeShapeTree::Number => Shape::Number,
    TypeShapeTree::Text => Shape::Text,
    TypeShapeTree::Other => Shape::Other,
  }
}

/// What an item borrows, gathered field by field from [`TypeFacts`].
pub(crate) struct Lending<'n> {
  name: &'n str,
  declared: &'n [Lifetime],
  /// Which of the declared lifetimes an input has to outlive.
  lent: Vec<bool>,
  /// The first thing that no input can lend.
  unreadable: Option<Span>,
}

impl<'n> Lending<'n> {
  pub(crate) fn new(name: &'n str, declared: &'n [Lifetime]) -> Self {
    Self {
      name,
      declared,
      lent: vec![false; declared.len()],
      unreadable: None,
    }
  }

  pub(crate) const fn name(&self) -> &'n str {
    self.name
  }

  pub(crate) const fn unreadable(&self) -> Option<Span> {
    self.unreadable
  }

  /// The lifetimes that an input has to outlive, without their `'`.
  pub(crate) fn lent(&self) -> Vec<Ident> {
    self
      .declared
      .iter()
      .zip(&self.lent)
      .filter(|(_, lent)| **lent)
      .map(|(lifetime, _)| lifetime.ident.clone())
      .collect()
  }

  /// Records lending facts computed by [`inspect_type`] for one field or payload.
  /// In a type without a lifetime parameter, returns the first place where it borrows.
  pub(crate) fn record(&mut self, facts: &TypeFacts) -> Option<Span> {
    for ident in facts.lent_lifetimes() {
      if let Some(index) = self
        .declared
        .iter()
        .position(|declared| brina_codegen::same_name(declared, ident))
      {
        self.lent[index] = true;
      }
    }
    let found = facts.unreadable_reference()?;
    if self.declared.is_empty() {
      return Some(found);
    }
    self.unreadable.get_or_insert(found);
    None
  }
}

/// Whether `ty` names the type parameter `param` syntactically.
pub(crate) fn mentions_param(ty: &Type, param: &Ident) -> bool {
  brina_codegen::type_mentions_parameter(ty, param)
}
