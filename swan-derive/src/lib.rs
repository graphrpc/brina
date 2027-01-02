//! The derive entry point for Swan messages.
#![doc(
  html_logo_url = "https://raw.githubusercontent.com/graphrpc/swan/main/art/logo.webp",
  html_favicon_url = "https://raw.githubusercontent.com/graphrpc/swan/main/art/logo_72x72.png"
)]

use proc_macro::TokenStream;

/// Generates the codecs, companion shapes, and field selector described by `#[swan(...)]`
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
/// - **Equivalent representations** via `#[swan(equivalent = Target)]`, encoding and decoding
///   under `Target`'s wire marker.
/// - **Enums** with unit variants (and an optional single-payload `#[swan(unknown)]` variant on a
///   `#[non_exhaustive]` enum). Enums must also implement `Copy`, `Clone`, `Debug`, and
///   `PartialEq`.
///
/// # Attribute words
///
/// ## Type-level words (`#[swan(...)]` on the item)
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
/// - `crate = path`: overrides the path to `swan_proto`.
/// - Grammar words parsed and reserved for upcoming releases: `flavors(...)`, `lazy`,
///   `keep_source`, `unknown_inline = N`, `id = N`, `needs(...)`, `interface`, `implementors(...)`.
///
/// ## Field and variant words (`#[swan(...)]` on a field or variant)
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
use swan_derive::Swan;
use swan_proto::shape::Selectable;

#[derive(Swan)]
struct User {
  #[swan(tag = 1)]
  id: u32,
}

fn require_selectable<T: Selectable>() {}

fn main() {
  require_selectable::<PartialUserRef<'static>>();
}
```

```compile_fail
use swan_derive::Swan;
use swan_proto::sheer::Context;

#[derive(Swan)]
struct Target {
  #[swan(tag = 1)]
  id: u32,
  #[swan(tag = 2)]
  required: bool,
}

#[derive(Swan)]
#[swan(equivalent = Target)]
struct MissingRequired {
  #[swan(tag = 1)]
  id: u32,
}

#[derive(Swan)]
#[swan(field_codecs)]
struct Parent {
  #[swan(tag = 1)]
  target: Target,
}

fn main() {
  let cx = Context::default();
  let _ = Parent::encoder(Vec::new(), &cx).encode_target(&MissingRequired { id: 1 });
}
```

```compile_fail
use swan_derive::Swan;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Swan)]
#[swan(repr = u8)]
enum Color {
  #[swan(number = 1)]
  Red,
}

#[derive(Swan)]
struct HasEnumField {
  #[swan(tag = 1)]
  color: Color,
}

fn main() {}
```

```compile_fail
use swan_derive::Swan;
use std::time::Duration;

#[derive(Swan)]
struct HasDurationField {
  #[swan(tag = 1)]
  timeout: Duration,
}

fn main() {}
```

```compile_fail
#![deny(unused_must_use)]
use swan_derive::Swan;
use swan_proto::sheer::Context;

#[derive(Swan)]
#[swan(field_codecs)]
struct Packet {
  #[swan(tag = 1)]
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
use swan_derive::Swan;
use swan_proto::{selector::Selector, sheer::Context};

#[derive(Swan)]
#[swan(field_codecs)]
struct Packet {
  #[swan(tag = 1)]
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
use swan_derive::Swan;
use swan_proto::selector::Selector;

#[derive(Swan)]
struct Packet {
  #[swan(tag = 1)]
  id: u32,
}

fn main() {
  PacketSelector::ALL.retain_id(async { Ok::<_, ()>(true) });
}
```

```compile_fail
#![deny(deprecated)]
use swan_derive::Swan;

#[deprecated(note = "use `NewMessage`")]
#[derive(Swan)]
struct OldMessage {
  #[swan(tag = 1)]
  id: u32,
}

fn main() {
  let _ = OldMessage { id: 1 };
}
```

```compile_fail
#![deny(deprecated)]
use swan_derive::Swan;

#[deprecated(note = "use `NewColor`")]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Swan)]
#[swan(repr = u8)]
enum OldColor {
  #[swan(number = 1)]
  Red,
}

fn main() {
  let _ = OldColor::Red;
}
```

```compile_fail
#![deny(deprecated)]
use swan_derive::Swan;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Swan)]
#[swan(repr = u8)]
enum Color {
  #[swan(number = 1)]
  Red,
  #[deprecated(note = "use `Red`")]
  #[swan(number = 2)]
  Blue,
}

fn main() {
  let _ = Color::Blue;
}
```

```compile_fail
#![deny(deprecated)]
use swan_derive::Swan;

#[derive(Swan)]
struct Record {
  #[swan(tag = 1)]
  id: u32,
  #[deprecated(note = "use `id`")]
  #[swan(tag = 2)]
  old_id: u32,
}

fn main() {
  let record = Record { id: 1, old_id: 2 };
  let _ = record.old_id;
}
```
"#
)]
#[proc_macro_derive(Swan, attributes(swan))]
pub fn derive(input: TokenStream) -> TokenStream {
  adapt(input.into()).into()
}

fn adapt(input: proc_macro2::TokenStream) -> proc_macro2::TokenStream {
  let input: syn::DeriveInput = match syn::parse2(input) {
    Ok(input) => input,
    Err(error) => return error.into_compile_error(),
  };
  let (plan, spans) = match swan_grammar::parse_with_spans(&input) {
    Ok(parsed) => parsed,
    Err(error) => return error.into_compile_error(),
  };
  let options = swan_codegen::EmitOptions::for_plan(&plan);
  swan_codegen::emit(&plan, &options)
    .unwrap_or_else(|error| spans.error(error).into_compile_error())
}

#[cfg(test)]
mod tests {
  use super::adapt;

  #[test]
  fn adapter_matches_the_library_emitter() {
    let input: proc_macro2::TokenStream =
      "struct User { #[swan(tag = 1)] id: u32, #[swan(tag = 2)] name: String }"
        .parse()
        .unwrap();
    let declaration: syn::DeriveInput = syn::parse2(input.clone()).unwrap();
    let plan = swan_grammar::parse(&declaration).unwrap();
    let expected = swan_codegen::emit_impls(&plan, &swan_codegen::EmitOptions::default()).unwrap();
    assert_eq!(adapt(input).to_string(), expected.to_string());
  }

  #[test]
  fn adapter_returns_plan_diagnostics() {
    let input: proc_macro2::TokenStream =
      "struct User { #[swan(tag = 0)] id: u32 }".parse().unwrap();
    let output = adapt(input).to_string();
    assert!(output.contains("compile_error"));
    assert!(output.contains("tag"));
  }
}
