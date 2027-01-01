//! Shared constants, number-table checks, and Rust type walks used by both `brina-codegen` and
//! `brina-grammar`.

use std::{borrow::Cow, collections::BTreeMap};

use proc_macro2::{Spacing, TokenStream, TokenTree};
use syn::{Ident, Lifetime, Path, PathArguments, Type, TypePath, ext::IdentExt, visit::Visit};

mod sealed {
  pub trait Sealed {}
}

/// A Rust identifier, lifetime, single-segment path, or name string compared without any `r#` raw
/// prefix.
pub trait Name: sealed::Sealed {
  #[doc(hidden)]
  fn bare_name(&self) -> Option<Cow<'_, str>>;
}

impl<T: Name + ?Sized> sealed::Sealed for &T {}
impl<T: Name + ?Sized> Name for &T {
  fn bare_name(&self) -> Option<Cow<'_, str>> {
    (**self).bare_name()
  }
}

/// Returns the identifier's text without any `r#` raw-identifier prefix.
pub fn bare_ident(ident: &Ident) -> String {
  ident.unraw().to_string()
}

impl sealed::Sealed for Ident {}
impl Name for Ident {
  fn bare_name(&self) -> Option<Cow<'_, str>> {
    Some(Cow::Owned(bare_ident(self)))
  }
}

impl sealed::Sealed for Lifetime {}
impl Name for Lifetime {
  fn bare_name(&self) -> Option<Cow<'_, str>> {
    self.ident.bare_name()
  }
}

impl sealed::Sealed for Path {}
impl Name for Path {
  fn bare_name(&self) -> Option<Cow<'_, str>> {
    self.get_ident().and_then(Name::bare_name)
  }
}

impl sealed::Sealed for str {}
impl Name for str {
  fn bare_name(&self) -> Option<Cow<'_, str>> {
    Some(Cow::Borrowed(self.strip_prefix("r#").unwrap_or(self)))
  }
}

impl sealed::Sealed for String {}
impl Name for String {
  fn bare_name(&self) -> Option<Cow<'_, str>> {
    self.as_str().bare_name()
  }
}

/// Compares two Rust names (identifiers, lifetimes, single-segment paths, or strings) ignoring any
/// `r#` raw-identifier prefix.
pub fn same_name(left: impl Name, right: impl Name) -> bool {
  match (left.bare_name(), right.bare_name()) {
    (Some(a), Some(b)) => a == b,
    _ => false,
  }
}

/// The largest valid wire field tag (`2^29 - 1`).
pub const MAX_TAG: u32 = (1 << 29) - 1;
/// The smallest inline unknown-data handle size, in bytes.
pub const MIN_HANDLE: i128 = 24;
/// The largest inline unknown-data handle size, in bytes.
pub const MAX_HANDLE: i128 = 8192;

/// How many bytes a handle of `size` bytes holds inline, or `None` if no handle has that size. A
/// handle size is a multiple of 8 from 24 to 8192.
pub fn inline_capacity(size: i128) -> Option<u32> {
  if !(MIN_HANDLE..=MAX_HANDLE).contains(&size) || size % 8 != 0 {
    return None;
  }
  let size = u32::try_from(size).ok()?;
  Some(if size <= 128 { size - 2 } else { size - 4 })
}

/// Whether `tag` is within the valid wire field tag range `1..=MAX_TAG`.
pub const fn is_valid_tag(tag: i128) -> bool {
  tag >= 1 && tag <= MAX_TAG as i128
}

/// Whether `number` is within the valid union member number range `1..=u32::MAX`.
pub const fn is_valid_member_number(number: i128) -> bool {
  number >= 1 && number <= u32::MAX as i128
}

/// Whether `name` (without `r#`) uses the prefix reserved for generated helpers (`__Brina` or
/// `__brina`).
pub fn is_reserved_name(name: &str) -> bool {
  name.starts_with("__Brina") || name.starts_with("__brina")
}

/// Validates a Rust identifier supplied either as an [`Ident`] or as a string, escaping Rust
/// 2024's `gen` keyword as `r#gen`.
pub(crate) fn check_rust_ident(ident: Option<Ident>, name: &str) -> Option<Ident> {
  let (text, span) = match ident {
    Some(ident) => (ident.to_string(), ident.span()),
    None => (name.to_owned(), proc_macro2::Span::call_site()),
  };
  let mut parsed = syn::parse_str::<Ident>(&text).ok()?;
  parsed.set_span(span);
  if same_name(&parsed, "gen") {
    Some(Ident::new_raw("gen", span))
  } else {
    Some(parsed)
  }
}

/// A fault discovered while recording a tag or union member number.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NumberFault {
  /// The number is outside the allowed positive range.
  OutOfRange(i128),
  /// The number was reserved more than once.
  DuplicateReserved(u32),
  /// The number is reserved and cannot be assigned.
  Reserved(u32),
  /// The number is already assigned to `owner`.
  Taken {
    /// The repeated number.
    number: u32,
    /// The field or member that already owns it.
    owner: String,
  },
}

/// Checked table of reserved and assigned field tags or union member numbers.
#[derive(Clone, Debug)]
pub struct NumberTable {
  max: u32,
  entries: BTreeMap<u32, Option<String>>,
}

impl NumberTable {
  /// Starts a table for field tags (`1..=MAX_TAG`).
  pub const fn tags() -> Self {
    Self {
      max: MAX_TAG,
      entries: BTreeMap::new(),
    }
  }

  /// Starts a table for union member numbers (`1..=u32::MAX`).
  pub const fn members() -> Self {
    Self {
      max: u32::MAX,
      entries: BTreeMap::new(),
    }
  }

  fn check_range(&self, number: i128) -> Result<u32, NumberFault> {
    if number < 1 || number > i128::from(self.max) {
      return Err(NumberFault::OutOfRange(number));
    }
    u32::try_from(number).map_err(|_| NumberFault::OutOfRange(number))
  }

  /// Records a reserved number.
  ///
  /// # Errors
  ///
  /// Returns [`NumberFault::OutOfRange`], [`NumberFault::DuplicateReserved`], or
  /// [`NumberFault::Taken`]. A refused reservation leaves the table unchanged.
  pub fn reserve(&mut self, number: i128) -> Result<u32, NumberFault> {
    let number = self.check_range(number)?;
    match self.entries.get(&number) {
      Some(None) => Err(NumberFault::DuplicateReserved(number)),
      Some(Some(existing)) => Err(NumberFault::Taken {
        number,
        owner: existing.clone(),
      }),
      None => {
        self.entries.insert(number, None);
        Ok(number)
      }
    }
  }

  /// Assigns a number to `owner`.
  ///
  /// # Errors
  ///
  /// Returns [`NumberFault::OutOfRange`], [`NumberFault::Reserved`], or [`NumberFault::Taken`].
  pub fn assign(&mut self, number: i128, owner: &str) -> Result<u32, NumberFault> {
    let number = self.check_range(number)?;
    match self.entries.get(&number) {
      Some(None) => Err(NumberFault::Reserved(number)),
      Some(Some(existing)) => Err(NumberFault::Taken {
        number,
        owner: existing.clone(),
      }),
      None => {
        self.entries.insert(number, Some(owner.to_owned()));
        Ok(number)
      }
    }
  }

  /// Returns all reserved and assigned numbers in ascending order.
  pub fn into_numbers(self) -> Vec<u32> {
    self.entries.into_keys().collect()
  }
}

/// Strips outer invisible macro groups (`Type::Group`) and grouping parentheses (`Type::Paren`).
pub fn peel_type(mut ty: &Type) -> &Type {
  loop {
    match ty {
      Type::Group(group) => ty = &group.elem,
      Type::Paren(paren) => ty = &paren.elem,
      _ => return ty,
    }
  }
}

/// Returns `ty` with all nested invisible macro groups and grouping parentheses removed.
pub fn unwrap_type(ty: &Type) -> Type {
  struct Open;
  impl syn::visit_mut::VisitMut for Open {
    fn visit_type_mut(&mut self, ty: &mut Type) {
      loop {
        match ty {
          Type::Group(group) => *ty = (*group.elem).clone(),
          Type::Paren(paren) => *ty = (*paren.elem).clone(),
          _ => break,
        }
      }
      syn::visit_mut::visit_type_mut(self, ty);
    }
  }
  let mut ty = ty.clone();
  syn::visit_mut::VisitMut::visit_type_mut(&mut Open, &mut ty);
  ty
}

/// Replaces `Self` at the head of `path` (and any path nested inside its generic arguments) with
/// `item`, preserving the original span.
pub fn resolve_self_path(path: &Path, item: &Ident) -> Path {
  struct Replace<'a>(&'a Ident);
  impl syn::visit_mut::VisitMut for Replace<'_> {
    fn visit_path_mut(&mut self, path: &mut Path) {
      if path.leading_colon.is_none()
        && let Some(first) = path.segments.first_mut()
        && same_name(&first.ident, "Self")
      {
        let mut replacement = self.0.clone();
        replacement.set_span(first.ident.span());
        first.ident = replacement;
      }
      syn::visit_mut::visit_path_mut(self, path);
    }
  }
  let mut resolved = path.clone();
  syn::visit_mut::VisitMut::visit_path_mut(&mut Replace(item), &mut resolved);
  resolved
}

/// Whether `ty` syntactically names the type parameter `param`.
pub fn type_mentions_parameter(ty: &Type, param: &Ident) -> bool {
  struct Probe<'a> {
    name: &'a Ident,
    found: bool,
  }
  impl<'ast> Visit<'ast> for Probe<'_> {
    fn visit_expr(&mut self, _: &'ast syn::Expr) {}

    fn visit_type_path(&mut self, node: &'ast TypePath) {
      if self.found {
        return;
      }
      if node.qself.is_none()
        && node.path.leading_colon.is_none()
        && node.path.segments.first().is_some_and(|first| {
          same_name(&first.ident, self.name) && matches!(first.arguments, PathArguments::None)
        })
      {
        self.found = true;
        return;
      }
      syn::visit::visit_type_path(self, node);
    }

    fn visit_type_macro(&mut self, node: &'ast syn::TypeMacro) {
      if !self.found && tokens_mention_parameter(node.mac.tokens.clone(), self.name) {
        self.found = true;
      }
    }

    fn visit_type_param_bound(&mut self, node: &'ast syn::TypeParamBound) {
      if self.found {
        return;
      }
      if let syn::TypeParamBound::Verbatim(tokens) = node
        && tokens_mention_parameter(tokens.clone(), self.name)
      {
        self.found = true;
        return;
      }
      syn::visit::visit_type_param_bound(self, node);
    }

    fn visit_type(&mut self, node: &'ast Type) {
      if self.found {
        return;
      }
      if let Type::Verbatim(tokens) = node
        && tokens_mention_parameter(tokens.clone(), self.name)
      {
        self.found = true;
        return;
      }
      syn::visit::visit_type(self, node);
    }
  }
  let mut probe = Probe {
    name: param,
    found: false,
  };
  probe.visit_type(ty);
  probe.found
}

/// Whether opaque `tokens` names `param` anywhere outside a path tail (`::param`), member
/// access (`.param`), or lifetime (`'param`).
fn tokens_mention_parameter(tokens: TokenStream, param: &Ident) -> bool {
  #[derive(Clone, Copy, PartialEq, Eq)]
  enum Prev {
    Other,
    Colon,
    DoubleColon,
    DotJoint,
    MemberDot,
    Quote,
  }

  let mut pending = vec![(tokens.into_iter(), Prev::Other)];
  while let Some((iter, prev)) = pending.last_mut() {
    let Some(token) = iter.next() else {
      pending.pop();
      continue;
    };
    match token {
      TokenTree::Ident(ident) => {
        if !matches!(*prev, Prev::DoubleColon | Prev::MemberDot | Prev::Quote)
          && same_name(&ident, param)
        {
          return true;
        }
        *prev = Prev::Other;
      }
      TokenTree::Punct(punct) => {
        *prev = match punct.as_char() {
          ':' if *prev == Prev::Colon => Prev::DoubleColon,
          ':' if punct.spacing() == Spacing::Joint => Prev::Colon,
          '.' if punct.spacing() == Spacing::Joint => Prev::DotJoint,
          '.' if *prev != Prev::DotJoint => Prev::MemberDot,
          '\'' if punct.spacing() == Spacing::Joint => Prev::Quote,
          _ => Prev::Other,
        };
      }
      TokenTree::Group(group) => {
        *prev = Prev::Other;
        pending.push((group.stream().into_iter(), Prev::Other));
      }
      TokenTree::Literal(_) => {
        *prev = Prev::Other;
      }
    }
  }
  false
}
