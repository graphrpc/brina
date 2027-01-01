//! The derive entry point for Brina messages.

use proc_macro::TokenStream;

/// Generates the codecs, companion shapes, and field selector described by `#[brina(...)]`
/// attributes.
///
/// # Supported declarations
///
/// - **Owned structs** with named fields (`u32`, `i64`, `bool`, `String`, `packvec::Utf8Bytes`,
///   `Option<String>`, `Option<packvec::Utf8Bytes>`, `Option<u32>`, or nested messages). By default
///   emits the owned codec, `PartialX`, `XRef`, `PartialXRef`, `XSelector`, `XIndex`, and
///   `XRetain`. On borrowed shapes (`XRef` and `PartialXRef`), a field's own inherent getter comes
///   first: a field named `into_<field>` beside `<field>` compiles and keeps the field's own getter
///   (omitting the consuming `into_<field>` accessor for `<field>`), and fields named `clone` or
///   `to_owned_shape` likewise keep their field getters ahead of the trait methods (which remain
///   callable through `Clone::clone` and `IntoOwnedShape::to_owned_shape`).
/// - **Borrowing structs** with lifetime parameters (fields holding `&'a str`, `Option<&'a str>`,
///   `&'a [u8]` / `Option<&'a [u8]>` with `bytes` or `nullable(bytes)`, and supported scalars).
/// - **Equivalent representations** via `#[brina(equivalent = Target)]`, encoding and decoding
///   under `Target`'s wire marker.
/// - **Enums** with unit variants (and an optional single-payload `#[brina(unknown)]` variant on a
///   `#[non_exhaustive]` enum). Enums must also implement `Copy`, `Clone`, `Debug`, and
///   `PartialEq`.
///
/// # Attribute words
///
/// ## Type-level words (`#[brina(...)]` on the item)
///
/// - `shapes(...)`: selects eager shapes (`owned`, `borrowed`, `partial`, `partial_borrowed`).
///   Currently supported combinations are all four (default), `owned`, `owned, borrowed`, and
///   `owned, partial`.
/// - `field_codecs`: emits field-by-field encoders and decoders (`XEncoder`, `XDecoder`, `XField`,
///   and when partial shapes are enabled, `PartialXEncoder`, `PartialXDecoder`, `PartialXField`).
/// - `deny_unknown_fields`: always refuses unknown wire fields on this message.
/// - `reserved(1, 2, ...)`: reserves retired wire tags so field places remain stable.
/// - `allocator`: marks a message whose fields own no heap memory so it decodes under any
///   allocator (also accepts `allocator = A` or `allocator = Path` in the grammar).
/// - `equivalent = Target`: derives an alternative representation under `Target`'s marker.
/// - `repr = u8 | u16 | u32 | i8 | i16 | i32`: sets an enum's wire number representation
///   (defaults to `u32`).
/// - `crate = path`: overrides the path to `brina_proto`.
/// - Grammar words parsed and reserved for upcoming releases: `flavors(...)`, `lazy`,
///   `keep_source`, `unknown_inline = N`, `id = N`, `needs(...)`, `interface`, `implementors(...)`.
///
/// ## Field and variant words (`#[brina(...)]` on a field or variant)
///
/// - `tag = N`: assigns a message field's wire tag (`1..=536_870_911`).
/// - `default = path`: fills an omitted scalar field (`u32`, `i64`, `bool`) by calling `path()`.
/// - `bytes` / `string` / `nullable(...)`: labels lent byte/text layers (e.g. `&'a [u8]` or
///   `Option<&'a [u8]>`).
/// - `number = N` / `unknown`: assigns an enum variant's wire number or marks the catch-all
///   variant of a `#[non_exhaustive]` enum.
/// - Grammar words parsed and reserved for upcoming releases: `skip`, `list(...)`, `set(...)`,
///   `map(...)`, `wire = ...`, `packed`, `as = ...`, `stream`, `presence`, `borrow`,
///   `keep_source`, `inline = N`, `args(...)`, `json(...)`.
///
/// # Not supported yet
///
/// - Generic type/const parameters or `where` clauses on derived messages or enums.
/// - Derived enums used directly as message fields, collections (`Vec`, sets, maps), `Box`,
///   `Option<i64>`, `Option<bool>`, optional messages, and other unannotated scalar types.
/// - Unions, interfaces, tuple structs, and empty structs.
/// - The `json` flavor, `lazy`, `keep_source`, `id`, `unknown_inline`, `needs`, `skip`,
///   `field_codecs` on borrowing messages, `allocator = A` / fixed allocators, `allocator` on
///   heap-owning fields, and shape subsets other than those listed above.
#[cfg_attr(
  doctest,
  doc = r#"
```compile_fail
use brina_derive::Brina;
use brina_proto::shape::Selectable;

#[derive(Brina)]
struct User {
  #[brina(tag = 1)]
  id: u32,
}

fn require_selectable<T: Selectable>() {}

fn main() {
  require_selectable::<PartialUserRef<'static>>();
}
```

```compile_fail
use brina_derive::Brina;
use brina_proto::sheer::Context;

#[derive(Brina)]
struct Target {
  #[brina(tag = 1)]
  id: u32,
  #[brina(tag = 2)]
  required: bool,
}

#[derive(Brina)]
#[brina(equivalent = Target)]
struct MissingRequired {
  #[brina(tag = 1)]
  id: u32,
}

#[derive(Brina)]
#[brina(field_codecs)]
struct Parent {
  #[brina(tag = 1)]
  target: Target,
}

fn main() {
  let cx = Context::default();
  let _ = Parent::encoder(Vec::new(), &cx).encode_target(&MissingRequired { id: 1 });
}
```

```compile_fail
use brina_derive::Brina;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Brina)]
#[brina(repr = u8)]
enum Color {
  #[brina(number = 1)]
  Red,
}

#[derive(Brina)]
struct HasEnumField {
  #[brina(tag = 1)]
  color: Color,
}

fn main() {}
```

```compile_fail
use brina_derive::Brina;
use std::time::Duration;

#[derive(Brina)]
struct HasDurationField {
  #[brina(tag = 1)]
  timeout: Duration,
}

fn main() {}
```

```compile_fail
#![deny(unused_must_use)]
use brina_derive::Brina;
use brina_proto::sheer::Context;

#[derive(Brina)]
#[brina(field_codecs)]
struct Packet {
  #[brina(tag = 1)]
  id: u32,
}

fn main() {
  let cx = Context::default();
  let mut buf = Vec::new();
  Packet::encoder(&mut buf, &cx).encode_id(7u32).unwrap();
}
```

```compile_fail
#![deny(unused_must_use)]
use brina_derive::Brina;
use brina_proto::{selector::Selector, sheer::Context};

#[derive(Brina)]
#[brina(field_codecs)]
struct Packet {
  #[brina(tag = 1)]
  id: u32,
}

fn main() {
  let cx = Context::default();
  let sel = PacketSelector::ALL;
  let mut buf = Vec::new();
  Packet::partial_encoder(&mut buf, &sel, &cx).encode_id(7u32).unwrap();
}
```

```compile_fail
#![deny(unused_must_use)]
use brina_derive::Brina;
use brina_proto::selector::Selector;

#[derive(Brina)]
struct Packet {
  #[brina(tag = 1)]
  id: u32,
}

fn main() {
  PacketSelector::ALL.retain_id(async { Ok::<_, ()>(true) });
}
```

```compile_fail
#![deny(deprecated)]
use brina_derive::Brina;

#[deprecated(note = "use `NewMessage`")]
#[derive(Brina)]
struct OldMessage {
  #[brina(tag = 1)]
  id: u32,
}

fn main() {
  let _ = OldMessage { id: 1 };
}
```

```compile_fail
#![deny(deprecated)]
use brina_derive::Brina;

#[deprecated(note = "use `NewColor`")]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Brina)]
#[brina(repr = u8)]
enum OldColor {
  #[brina(number = 1)]
  Red,
}

fn main() {
  let _ = OldColor::Red;
}
```

```compile_fail
#![deny(deprecated)]
use brina_derive::Brina;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Brina)]
#[brina(repr = u8)]
enum Color {
  #[brina(number = 1)]
  Red,
  #[deprecated(note = "use `Red`")]
  #[brina(number = 2)]
  Blue,
}

fn main() {
  let _ = Color::Blue;
}
```

```compile_fail
#![deny(deprecated)]
use brina_derive::Brina;

#[derive(Brina)]
struct Record {
  #[brina(tag = 1)]
  id: u32,
  #[deprecated(note = "use `id`")]
  #[brina(tag = 2)]
  old_id: u32,
}

fn main() {
  let record = Record { id: 1, old_id: 2 };
  let _ = record.old_id;
}
```
"#
)]
#[proc_macro_derive(Brina, attributes(brina))]
pub fn derive(input: TokenStream) -> TokenStream {
  adapt(input.into()).into()
}

fn adapt(input: proc_macro2::TokenStream) -> proc_macro2::TokenStream {
  let input: syn::DeriveInput = match syn::parse2(input) {
    Ok(input) => input,
    Err(error) => return error.into_compile_error(),
  };
  let (plan, spans) = match brina_grammar::parse_with_spans(&input) {
    Ok(parsed) => parsed,
    Err(error) => return error.into_compile_error(),
  };
  let options = brina_codegen::EmitOptions::for_plan(&plan);
  brina_codegen::emit(&plan, &options)
    .unwrap_or_else(|error| spans.error(error).into_compile_error())
}

#[cfg(test)]
mod tests {
  use super::adapt;

  #[test]
  fn adapter_matches_the_library_emitter() {
    let input: proc_macro2::TokenStream =
      "struct User { #[brina(tag = 1)] id: u32, #[brina(tag = 2)] name: String }"
        .parse()
        .unwrap();
    let declaration: syn::DeriveInput = syn::parse2(input.clone()).unwrap();
    let plan = brina_grammar::parse(&declaration).unwrap();
    let expected =
      brina_codegen::emit_impls(&plan, &brina_codegen::EmitOptions::default()).unwrap();
    assert_eq!(adapt(input).to_string(), expected.to_string());
  }

  #[test]
  fn adapter_returns_plan_diagnostics() {
    let input: proc_macro2::TokenStream =
      "struct User { #[brina(tag = 0)] id: u32 }".parse().unwrap();
    let output = adapt(input).to_string();
    assert!(output.contains("compile_error"));
    assert!(output.contains("tag"));
  }
}
