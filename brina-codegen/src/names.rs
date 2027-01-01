//! Canonical companion type names generated for an item.

use proc_macro2::{Ident, Span};

/// A generated companion type's prefix and suffix relative to an item's base name.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum GeneratedForm {
  /// The declared item itself (`X`).
  SelfItem,
  /// Partial owned shape (`PartialX`).
  Partial,
  /// Borrowed shape (`XRef`).
  Ref,
  /// Partial borrowed shape (`PartialXRef`).
  PartialRef,
  /// Lazy borrowed shape (`LazyXRef`).
  LazyRef,
  /// Lazy partial borrowed shape (`LazyPartialXRef`).
  LazyPartialRef,
  /// JSON borrowed shape (`XJsonRef`).
  JsonRef,
  /// JSON partial borrowed shape (`PartialXJsonRef`).
  PartialJsonRef,
  /// JSON lazy borrowed shape (`LazyXJsonRef`).
  LazyJsonRef,
  /// JSON lazy partial borrowed shape (`LazyPartialXJsonRef`).
  LazyPartialJsonRef,
  /// Field selector (`XSelector`).
  Selector,
  /// Field index enum (`XIndex`).
  Index,
  /// Asynchronous selector filter builder (`XRetain`).
  Retain,
  /// Whole field-by-field encoder (`XEncoder`).
  Encoder,
  /// Whole field-by-field decoder (`XDecoder`).
  Decoder,
  /// Whole field-by-field decoder item (`XField`).
  Field,
  /// Selected field-by-field encoder (`PartialXEncoder`).
  PartialEncoder,
  /// Selected field-by-field decoder (`PartialXDecoder`).
  PartialDecoder,
  /// Selected field-by-field decoder item (`PartialXField`).
  PartialField,
}

impl GeneratedForm {
  /// The `(prefix, suffix)` pair placed around the item's unraw base name.
  pub const fn affixes(self) -> (&'static str, &'static str) {
    match self {
      Self::SelfItem => ("", ""),
      Self::Partial => ("Partial", ""),
      Self::Ref => ("", "Ref"),
      Self::PartialRef => ("Partial", "Ref"),
      Self::LazyRef => ("Lazy", "Ref"),
      Self::LazyPartialRef => ("LazyPartial", "Ref"),
      Self::JsonRef => ("", "JsonRef"),
      Self::PartialJsonRef => ("Partial", "JsonRef"),
      Self::LazyJsonRef => ("Lazy", "JsonRef"),
      Self::LazyPartialJsonRef => ("LazyPartial", "JsonRef"),
      Self::Selector => ("", "Selector"),
      Self::Index => ("", "Index"),
      Self::Retain => ("", "Retain"),
      Self::Encoder => ("", "Encoder"),
      Self::Decoder => ("", "Decoder"),
      Self::Field => ("", "Field"),
      Self::PartialEncoder => ("Partial", "Encoder"),
      Self::PartialDecoder => ("Partial", "Decoder"),
      Self::PartialField => ("Partial", "Field"),
    }
  }

  /// Formats this companion type's name from an unraw base item name.
  pub fn format(self, base: &str) -> String {
    let (prefix, suffix) = self.affixes();
    format!("{prefix}{base}{suffix}")
  }

  /// Builds this companion type's identifier from an unraw base item name and span.
  pub fn ident(self, base: &str, span: Span) -> Ident {
    let text = self.format(base);
    crate::syntax::check_rust_ident(None, &text)
      .map(|mut ident| {
        ident.set_span(span);
        ident
      })
      .unwrap_or_else(|| Ident::new_raw(&text, span))
  }
}

/// Companion forms generated for a borrowing message or union.
const BORROWING: &[GeneratedForm] = &[
  GeneratedForm::SelfItem,
  GeneratedForm::Selector,
  GeneratedForm::Index,
  GeneratedForm::Retain,
  GeneratedForm::Encoder,
  GeneratedForm::Decoder,
  GeneratedForm::Field,
];

/// Companion forms generated for an owned message or union.
const OWNED: &[GeneratedForm] = &[
  GeneratedForm::SelfItem,
  GeneratedForm::Partial,
  GeneratedForm::Ref,
  GeneratedForm::PartialRef,
  GeneratedForm::LazyRef,
  GeneratedForm::LazyPartialRef,
  GeneratedForm::JsonRef,
  GeneratedForm::PartialJsonRef,
  GeneratedForm::LazyJsonRef,
  GeneratedForm::LazyPartialJsonRef,
  GeneratedForm::Selector,
  GeneratedForm::Index,
  GeneratedForm::Retain,
  GeneratedForm::Encoder,
  GeneratedForm::Decoder,
  GeneratedForm::Field,
  GeneratedForm::PartialEncoder,
  GeneratedForm::PartialDecoder,
  GeneratedForm::PartialField,
];

/// Returns the authoritative list of companion forms generated for an item.
pub const fn generated_forms(borrows: bool) -> &'static [GeneratedForm] {
  if borrows { BORROWING } else { OWNED }
}
