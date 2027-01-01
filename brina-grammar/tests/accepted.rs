//! What is accepted, and the model it gives.

mod common;

use brina_grammar::{
  AllocatorWord, FieldModel, ItemKind, ItemModel, Named, Places, Repr, ShapeWord, Value,
  generated_names, inline_capacity, name_clash,
};
use common::{field, first_field, kept, model};
use quote::ToTokens;

#[test]
fn field_codecs_and_equivalent_type_words() {
  let src = "#[brina(field_codecs, equivalent = api::User)] struct S { #[brina(tag = 1)] id: u32 }";
  let ItemModel::Message(message) = model(src) else {
    panic!("message");
  };
  let flag = message.options().field_codecs().expect("field codecs");
  assert_eq!(flag.start().column, src.find("field_codecs").unwrap());
  let target = message.options().equivalent().expect("equivalent target");
  assert_eq!(target.value().to_token_stream().to_string(), "api :: User");
  assert_eq!(target.span().start().column, src.find("api::User").unwrap());

  let ItemModel::Message(message) =
    model("#[brina(equivalent = User)] struct S { #[brina(tag = 1)] id: u32 }")
  else {
    panic!("message");
  };
  assert!(
    message
      .options()
      .equivalent()
      .unwrap()
      .value()
      .is_ident("User")
  );
  assert!(message.options().field_codecs().is_none());

  let src = "#[brina(equivalent = api::Target<fn(A, B) -> C, Pair<X, Y>>)] struct S { #[brina(tag = 1)] id: u32 }";
  let ItemModel::Message(message) = model(src) else {
    panic!("message");
  };
  let expected: syn::Path = syn::parse_str("api::Target<fn(A, B) -> C, Pair<X, Y>>").unwrap();
  assert_eq!(message.options().equivalent().unwrap().value(), &expected);

  let src = "#[brina(flavors(brina, json))] struct S { #[brina(tag = 1, json(equivalent = User))] id: u32 }";
  let ItemModel::Message(message) = model(src) else {
    panic!("message");
  };
  let FieldModel::Kept(field) = message.fields()[0].model() else {
    panic!("field");
  };
  assert!(matches!(field.json()[0].value(), Value::Word(value) if value.value() == "User"));
}

#[test]
fn shape_selection_and_unknown_policy_words() {
  let src =
    "#[brina(shapes(owned, borrowed), deny_unknown_fields)] struct S { #[brina(tag = 1)] id: u32 }";
  let ItemModel::Message(message) = model(src) else {
    panic!("message");
  };
  let shapes = message.options().shapes().expect("shape selection");
  assert_eq!(shapes.span().start().column, src.find("shapes").unwrap());
  assert_eq!(
    shapes
      .value()
      .iter()
      .map(|shape| *shape.value())
      .collect::<Vec<_>>(),
    [ShapeWord::Owned, ShapeWord::Borrowed]
  );
  assert_eq!(
    shapes.value()[1].span().start().column,
    src.find("borrowed").unwrap()
  );
  assert_eq!(
    message
      .options()
      .deny_unknown_fields()
      .unwrap()
      .start()
      .column,
    src.find("deny_unknown_fields").unwrap()
  );

  let ItemModel::Message(message) = model("struct S { #[brina(tag = 1)] id: u32 }") else {
    panic!("message");
  };
  assert!(message.options().shapes().is_none());
  assert!(message.options().deny_unknown_fields().is_none());
}

#[test]
fn each_accepted_field() {
  for (generics, words, ty, expected) in [
    ("", "tag = 1", "u64", "1 _"),
    ("", "tag = 2, wire = fixed64", "u64", "2 _+Fixed64"),
    ("", "tag = 2, wire = fixed64", "Option<u64>", "2 _+Fixed64"),
    ("", "tag = 3, bytes", "Vec<u8>", "3 bytes"),
    (
      "",
      "tag = 4, nullable(list(bytes))",
      "Option<Vec<Vec<u8>>>",
      "4 nullable(list(bytes))",
    ),
    (
      "",
      "tag = 5, list(packed = varint)",
      "Vec<u64>",
      "5 list(_+packed)",
    ),
    ("", "tag = 5, packed = varint", "Vec<u64>", "5 _+packed"),
    (
      "",
      "tag = 5, list, packed = varint",
      "Vec<u64>",
      "5 list(_+packed)",
    ),
    (
      "",
      "tag = 5, nullable, packed = varint",
      "Option<Vec<u64>>",
      "5 nullable(_+packed)",
    ),
    (
      "<T>",
      "tag = 5, packed = varint",
      "TypedIds<T>",
      "5 _+packed",
    ),
    ("<T>", "tag = 5, packed = varint", "Ids<T>", "5 _+packed"),
    (
      "",
      "tag = 6, map(key(packed = varint), value(packed = varint))",
      "HashMap<u32, u64>",
      "6 map(_+packed, _+packed)",
    ),
    (
      "",
      "tag = 7, list(as = UnixMillis)",
      "Vec<Timestamp>",
      "7 list(_+as=UnixMillis)",
    ),
    (
      "",
      "tag = 7, list(as = UnixMillis, packed = varint)",
      "Vec<Timestamp>",
      "7 list(_+packed+as=UnixMillis)",
    ),
    (
      "",
      "tag = 8, stream, list(string)",
      "Vec<Text>",
      "8 list(string) stream",
    ),
    ("<T>", "tag = 8, stream", "Vec<T>", "8 _ stream"),
    (
      "",
      "tag = 9, wire = fixed256",
      "[u8; 32]",
      "9 wire = fixed256",
    ),
    (
      "",
      "tag = 9, wire = fixed128",
      "[u8; 16]",
      "9 wire = fixed128",
    ),
    (
      "",
      "tag = 9, nullable(wire = fixed256)",
      "Option<[u8; 32]>",
      "9 nullable(wire = fixed256)",
    ),
    (
      "",
      "tag = 9, list(wire = fixed256)",
      "Vec<[u8; 32]>",
      "9 list(wire = fixed256)",
    ),
    (
      "",
      "tag = 9, map(key(wire = fixed256))",
      "HashMap<[u8; 32], u32>",
      "9 map(wire = fixed256, _)",
    ),
    (
      "",
      "tag = 9, set(wire = fixed32)",
      "HashSet<u32>",
      "9 set(_+Fixed32)",
    ),
    (
      "",
      "tag = 10, as = Digest, wire = fixed256",
      "foreign::Hash",
      "10 wire = fixed256+as=Digest",
    ),
    (
      "",
      "tag = 11, presence(list(nullable(string)))",
      "Presence<Vec<Option<String>>>",
      "11 list(nullable(string)) presence",
    ),
    (
      "",
      "tag = 11, presence(list), packed = varint",
      "Presence<Vec<u64>>",
      "11 list(_+packed) presence",
    ),
    ("", "skip", "u32", "skip"),
    ("<T>", "skip", "T", "skip"),
    ("", "tag = 1", "u32", "1 _"),
    ("", "tag = 536870911", "u32", "536870911 _"),
    ("", "tag = 0x10,", "u32", "16 _"),
  ] {
    let src = format!("struct S{generics} {{ #[brina({words})] a: {ty} }}");
    assert_eq!(first_field(&src), expected, "{src}");
  }
}

#[test]
fn json_is_kept_as_it_was_written() {
  let src = "#[brina(flavors(brina, json))] struct S { \
             #[brina(tag = 12, json(name = \"createdAt\", alias = \"created_at\"))] created: i64 }";
  assert_eq!(first_field(src), "12 _ json[name,alias]");
}

#[test]
fn a_type_with_json_alone_needs_no_tag() {
  let src = "#[brina(flavors(json))] struct S { a: u32 }";
  assert_eq!(first_field(src), "- _");
}

#[test]
fn two_attributes_say_what_one_says() {
  let two = "struct S { #[brina(tag = 3)] #[brina(bytes)] a: Vec<u8> }";
  let bare = "struct S { #[brina()] #[brina(tag = 3, bytes)] a: Vec<u8> }";
  assert_eq!(first_field(two), "3 bytes");
  assert_eq!(first_field(bare), "3 bytes");
}

/// `macro_rules!` wraps what it substitutes in a group without delimiters.
#[test]
fn a_substituted_value_is_read() {
  use proc_macro2::{Delimiter, Group};
  let tag = Group::new(Delimiter::None, quote::quote!(3));
  let input: syn::DeriveInput = syn::parse2(quote::quote!(
    struct S {
      #[brina(tag = #tag)]
      a: u32,
    }
  ))
  .expect("an item");
  let ItemModel::Message(message) = brina_grammar::words(&input).expect("accepted") else {
    panic!("not a message");
  };
  assert_eq!(field(message.fields()[0].model()), "3 _");
}

#[test]
fn a_message_and_its_options() {
  let model = model(
    "#[brina(lazy, unknown_inline = 64, crate = ::my::brina, id = 7)] \
     struct S { #[brina(tag = 1)] r#type: u32, #[brina(skip)] b: u32 }",
  );
  let ItemModel::Message(message) = model else {
    panic!("not a message");
  };
  let options = message.options();
  assert!(options.flavors().brina() && !options.flavors().json());
  assert!(options.lazy().is_some());
  assert_eq!(options.unknown_inline().map(|size| *size.value()), Some(64));
  assert_eq!(options.id().map(|id| *id.value()), Some(7));
  assert!(options.crate_path().is_some());
  let fields: Vec<String> = message
    .fields()
    .iter()
    .map(|one| format!("{}: {}", one.name(), field(one.model())))
    .collect();
  assert_eq!(fields, ["r#type: 1 _", "b: skip"]);
  match message.fields()[0].model() {
    FieldModel::Kept(first) => assert_eq!(kept(first), "_"),
    FieldModel::Skipped(_) => panic!("kept"),
  }
}

#[test]
fn an_interface_and_its_implementors() {
  let model = model(
    "#[brina(interface, implementors(User, crate::Post<u8, u16>))] \
     struct Node { #[brina(tag = 1)] id: u64 }",
  );
  let ItemModel::Interface(interface) = model else {
    panic!("not an interface");
  };
  assert_eq!(interface.implementors().len(), 2);
  assert_eq!(interface.fields().len(), 1);
}

#[test]
fn what_an_enum_is() {
  for (src, union, numbers, unknown) in [
    ("enum E {}", false, 0, false),
    (
      "enum E { #[brina(number = 0)] A, #[brina(number = 4294967295)] B = 7 }",
      false,
      2,
      false,
    ),
    (
      "enum E { #[brina(number = 1)] A(X), #[brina(number = 4294967295)] B(Y) }",
      true,
      2,
      false,
    ),
    (
      "#[non_exhaustive] enum E { #[brina(unknown)] U(u32) }",
      false,
      0,
      true,
    ),
    (
      "#[non_exhaustive] enum E { #[brina(unknown)] U(u32, Bytes) }",
      true,
      0,
      true,
    ),
    (
      "#[non_exhaustive] enum E { #[brina(unknown)] U(u32), #[brina(number = 1)] A }",
      false,
      1,
      true,
    ),
    ("#[brina(flavors(json))] enum E { A, B }", false, 2, false),
  ] {
    match model(src) {
      ItemModel::Enum(found) => {
        assert!(!union, "{src}");
        assert_eq!(found.values().len(), numbers, "{src}");
        assert_eq!(found.unknown().is_some(), unknown, "{src}");
      }
      ItemModel::Union(found) => {
        assert!(union, "{src}");
        assert_eq!(found.members().len(), numbers, "{src}");
        assert_eq!(found.unknown().is_some(), unknown, "{src}");
      }
      other => panic!("{src}: {other:?}"),
    }
  }
}

/// The text of the refusal of `words` on a field of type `ty` in `struct S<generics>`.
fn refused(generics: &str, words: &str, ty: &str) -> String {
  let src = format!("struct S<{generics}> {{ #[brina(tag = 1, {words})] a: {ty} }}");
  match common::parse_src(&src) {
    Ok(_) => panic!("accepted: {src}"),
    Err(error) => error.to_string(),
  }
}

fn element_of(container: &str) -> String {
  format!(
    "the element is the type parameter `T`, which can be any type. If this `{container}` is a \
     container of your own that holds something else, name it by an alias: \
     `type Ids<T> = my::{container}<T>`"
  )
}

#[test]
fn a_parameter_is_found_behind_every_container_that_brina_knows() {
  for name in [
    "Option", "Presence", "Box", "Rc", "Arc", "Vec", "VecDeque", "SmallVec", "ArrayVec",
    "BTreeSet", "HashSet", "IndexSet",
  ] {
    let found = refused("T", "packed = varint", &format!("{name}<T>"));
    assert_eq!(found, element_of(name));
  }
  for name in ["BTreeMap", "HashMap", "IndexMap"] {
    let found = refused("T", "map(key(bytes))", &format!("{name}<T, u32>"));
    assert_eq!(found, element_of(name));
  }
  for (generics, words, ty, container) in [
    ("T", "packed = varint", "ArrayVec<T, 16>", "ArrayVec"),
    ("T", "packed = varint", "SmallVec<[T; 4]>", "SmallVec"),
    (
      "K, T, H",
      "map(value(bytes))",
      "HashMap<K, T, H>",
      "HashMap",
    ),
    ("T", "list(bytes)", "Box<[T]>", "Box"),
    ("T", "packed = varint", "std::vec::Vec<T>", "Vec"),
    ("T", "packed = varint", "Option<Vec<T>>", "Vec"),
  ] {
    assert_eq!(refused(generics, words, ty), element_of(container), "{ty}");
  }
  assert_eq!(
    refused("T", "packed = varint", "[T; 4]"),
    "the element is the type parameter `T`, which can be any type"
  );
}

#[test]
fn nothing_is_said_of_a_type_that_brina_does_not_know() {
  for (words, ty) in [
    ("packed = varint", "Ring<T>"),
    ("list(bytes)", "Ring<T>"),
    ("packed = varint", "T::Item"),
    ("wire = fixed64", "Vec<T>"),
    ("bytes", "Vec<T>"),
    ("list", "Vec<T>"),
  ] {
    let src = format!("struct S<T> {{ #[brina(tag = 1, {words})] a: {ty} }}");
    model(&src);
  }
}

#[test]
fn handle_sizes() {
  for (size, holds) in [
    (24, 22),
    (32, 30),
    (56, 54),
    (64, 62),
    (128, 126),
    (136, 132),
    (8192, 8188),
  ] {
    assert_eq!(inline_capacity(size), Some(holds), "{size}");
  }
  for size in [0, 16, 23, 60, 8191, 8200, -8] {
    assert_eq!(inline_capacity(size), None, "{size}");
  }
}

#[test]
fn the_names_that_an_item_takes() {
  assert_eq!(
    generated_names(Named::new(ItemKind::Message, "User")),
    [
      "User",
      "PartialUser",
      "UserRef",
      "PartialUserRef",
      "LazyUserRef",
      "LazyPartialUserRef",
      "UserJsonRef",
      "PartialUserJsonRef",
      "LazyUserJsonRef",
      "LazyPartialUserJsonRef",
      "UserSelector",
      "UserIndex",
      "UserRetain",
      "UserEncoder",
      "UserDecoder",
      "UserField",
      "PartialUserEncoder",
      "PartialUserDecoder",
      "PartialUserField",
    ]
  );
  assert_eq!(
    generated_names(Named::new(ItemKind::Union, "User")),
    generated_names(Named::new(ItemKind::Message, "User"))
  );
  let interface = generated_names(Named::new(ItemKind::Interface, "Node"));
  assert_eq!(interface.len(), 40);
  for name in [
    "Node",
    "NodeRetain",
    "NodeDecoder",
    "NodeField",
    "PartialNodeEncoder",
    "PartialNodeDecoder",
    "PartialNodeField",
    "NodeDispatch",
    "PartialNodeDispatch",
    "NodeDispatchRef",
    "NodeInterface",
    "NodeValue",
  ] {
    assert!(interface.iter().any(|found| found == name), "{name}");
  }
  assert_eq!(
    generated_names(Named::new(ItemKind::Enum, "r#Role")),
    ["Role"]
  );
}

#[test]
fn a_type_that_borrows_takes_its_companion_names() {
  let event = Named::new(ItemKind::Message, "Event").borrowing();
  assert_eq!(
    generated_names(event),
    [
      "Event",
      "EventSelector",
      "EventIndex",
      "EventRetain",
      "EventEncoder",
      "EventDecoder",
      "EventField",
    ]
  );
  assert_eq!(
    name_clash([event, Named::new(ItemKind::Message, "EventRef")]),
    None
  );
  assert!(name_clash([event, Named::new(ItemKind::Message, "EventRetain")]).is_some());
}

/// The `borrows`, `unreadable` and `lent` of the message or union that `src` is, the two spans as
/// the columns they cover.
type Borrowed = (Option<(usize, usize)>, Option<(usize, usize)>, Vec<String>);

fn borrowed(src: &str) -> Borrowed {
  let columns = |span: &proc_macro2::Span| (span.start().column, span.end().column);
  let (borrows, unreadable, lent) = match model(src) {
    ItemModel::Message(message) => (
      message.borrows().map(columns),
      message.unreadable().map(columns),
      message.lent().to_vec(),
    ),
    ItemModel::Union(union) => (
      union.borrows().map(columns),
      union.unreadable().map(columns),
      union.lent().to_vec(),
    ),
    other => panic!("{src}: {other:?}"),
  };
  let lent = lent.iter().map(ToString::to_string).collect();
  (borrows, unreadable, lent)
}

/// A field of type `ty` under `#[brina(words)]`, in a type with the lifetime `'a`. `«` marks what
/// cannot be lent.
#[track_caller]
fn read_as(words: &str, ty: &str, lent: &[&str]) {
  let marked = format!("struct E<'a> {{ #[brina(tag = 1{words})] a: {ty} }}");
  let at = marked.find('«').map(|byte| marked[..byte].chars().count());
  let src = marked.replace(['«', '»'], "");
  let end = marked
    .find('»')
    .map(|byte| marked[..byte].chars().count() - 1);
  let (borrows, unreadable, found) = borrowed(&src);
  assert_eq!(borrows, Some((9, 11)), "{src}");
  assert_eq!(unreadable, at.zip(end), "{src}");
  assert_eq!(found, lent, "{src}");
}

#[test]
fn what_an_input_can_lend() {
  read_as("", "&'a str", &["a"]);
  read_as(", bytes", "&'a [u8]", &["a"]);
  read_as(", bytes", "Option<&'a [u8]>", &["a"]);
  read_as(", list(bytes)", "Option<Vec<&'a [u8]>>", &["a"]);
  read_as("", "Address<'a>", &["a"]);
  read_as("", "Box<&'a str>", &["a"]);
  read_as("", "Cow<'a, str>", &[]);
  read_as("", "Cow<'static, str>", &[]);
  read_as("", "cower::Cow<'a, str, Inline>", &[]);
  read_as(", list(bytes)", "Vec<&'a [u8]>", &["a"]);
  read_as(", nullable(list(bytes))", "Option<Vec<&'a [u8]>>", &["a"]);
  read_as(", presence(bytes)", "Presence<&'a [u8]>", &["a"]);
  read_as(", list(bytes)", "SmallVec<[&'a [u8]; 4]>", &["a"]);
  read_as(", map(value(bytes))", "HashMap<&'a str, &'a [u8]>", &["a"]);
  read_as("", "Lines<'a>", &["a"]);
  read_as("", "&'a ::core::primitive::str", &["a"]);
  read_as(", bytes", "&'a [::core::primitive::u8]", &["a"]);
}

#[test]
fn what_no_input_can_lend() {
  read_as("", "«&»'a User", &[]);
  read_as("", "Vec<«&»'a User>", &[]);
  read_as("", "Option<«&»'a [u32]>", &[]);
  read_as("", "«&»'a [u8]", &[]);
  read_as("", "«&»'a mut str", &[]);
  read_as("", "«&»'a &'a str", &[]);
  read_as("", "«&»'static str", &[]);
  read_as("", "Page<«&»'a User>", &[]);
  read_as("", "Page<«&»'a str>", &[]);
  read_as(", list(bytes)", "Ring<«&»'a [u8]>", &[]);
  read_as(", map(key(bytes))", "HashMap<&'a [u8], «&»'a [u8]>", &["a"]);
  read_as("", "Address<«'static»>", &[]);
}

#[test]
fn a_skipped_field_is_not_looked_at() {
  let src = "struct E<'a> { #[brina(skip)] p: PhantomData<&'a ()>, #[brina(tag = 1)] a: u32 }";
  assert_eq!(borrowed(src), (Some((9, 11)), None, Vec::new()));
  let src = "struct S { #[brina(skip)] s: &'static str, #[brina(tag = 1)] a: u32 }";
  assert_eq!(borrowed(src), (None, None, Vec::new()));
}

#[test]
fn a_type_that_owns_borrows_nothing() {
  for (words, ty) in [
    ("", "Cow<'static, str>"),
    ("", "Vec<Cow<'static, str>>"),
    (", nullable(bytes)", "Option<Cow<'static, [u8]>>"),
  ] {
    let src = format!("struct S {{ #[brina(tag = 1{words})] a: {ty} }}");
    assert_eq!(borrowed(&src), (None, None, Vec::new()), "{src}");
  }
}

#[test]
fn each_lifetime_is_lent_by_what_holds_it() {
  for (words, ty, lent) in [
    ("", "Cow<'b, str>", &["a"][..]),
    (", borrow", "Cow<'b, str>", &["a", "b"]),
    ("", "Address<'b>", &["a", "b"]),
  ] {
    let src = format!(
      "struct E<'a, 'b> {{ #[brina(tag = 1)] a: &'a str, #[brina(tag = 2{words})] b: {ty} }}"
    );
    assert_eq!(borrowed(&src).2, lent, "{src}");
  }
}

#[test]
fn borrow_stands_on_a_cow() {
  read_as(", borrow", "Cow<'a, str>", &["a"]);
  read_as(", borrow", "Option<Cow<'a, str>>", &["a"]);
  read_as(", borrow, bytes", "Cow<'a, [u8]>", &["a"]);
  read_as(", borrow, nullable(bytes)", "Option<Cow<'a, [u8]>>", &["a"]);
  read_as(", borrow", "cower::Cow<'a, str, Inline>", &["a"]);
}

#[test]
fn a_union_borrows_as_a_message_does() {
  let src = "enum Media<'a> { #[brina(number = 1)] E(Event<'a>) }";
  assert_eq!(borrowed(src), (Some((11, 13)), None, vec!["a".to_owned()]));
  let src = "enum Media<'a> { #[brina(number = 1)] U(&'a User) }";
  let at = src.find('&').expect("a reference");
  assert_eq!(borrowed(src).1, Some((at, at + 1)));
}

/// The type of the numbers of the enum that `src` is, and its numbers.
fn numbered(src: &str) -> (Repr, Vec<i64>) {
  let ItemModel::Enum(found) = model(src) else {
    panic!("{src}: not an enum");
  };
  let numbers = found
    .values()
    .iter()
    .filter_map(|value| value.number().map(|number| *number.value()))
    .collect();
  (found.repr(), numbers)
}

#[test]
fn each_type_of_numbers_holds_its_two_ends() {
  for (written, repr, low, high) in [
    ("u8", Repr::U8, 0, 255),
    ("u16", Repr::U16, 0, 65_535),
    ("u32", Repr::U32, 0, 4_294_967_295),
    ("i8", Repr::I8, -128, 127),
    ("i16", Repr::I16, -32_768, 32_767),
    ("i32", Repr::I32, -2_147_483_648, 2_147_483_647_i64),
  ] {
    let src = format!(
      "#[brina(repr = {written})] enum E {{ #[brina(number = {low})] A, \
       #[brina(number = {high})] B }}"
    );
    assert_eq!(numbered(&src), (repr, vec![low, high]), "{src}");
    assert_eq!(repr.range(), low..=high);
    assert_eq!(repr.written(), written);
  }
}

#[test]
fn the_memory_layout_is_not_looked_at() {
  let src = "#[repr(u8)] #[brina(repr = i32)] enum E { #[brina(number = -1)] A = 0 }";
  assert_eq!(numbered(src), (Repr::I32, vec![-1]));
  let src = "#[repr(u8)] enum E { #[brina(number = 300)] A = 0 }";
  assert_eq!(numbered(src), (Repr::U32, vec![300]));
}

#[test]
fn an_unknown_variant_holds_the_type_of_the_numbers() {
  for (src, repr) in [
    (
      "#[non_exhaustive] #[brina(repr = i8)] enum E { #[brina(unknown)] U(i8) }",
      Repr::I8,
    ),
    (
      "#[non_exhaustive] #[brina(repr = i32)] enum E { #[brina(unknown)] U(i32) }",
      Repr::I32,
    ),
    (
      "#[non_exhaustive] #[brina(repr = i32)] enum E { #[brina(unknown)] U(Number) }",
      Repr::I32,
    ),
  ] {
    assert_eq!(numbered(src), (repr, Vec::new()), "{src}");
  }
}

/// The places of the message or union that `src` is.
fn placed(src: &str) -> Option<Places> {
  match model(src) {
    ItemModel::Message(message) => message.places().cloned(),
    ItemModel::Union(union) => union.places().cloned(),
    other => panic!("{src}: {other:?}"),
  }
}

#[test]
fn a_place_is_the_rank_among_all_the_numbers() {
  let places = placed(
    "#[brina(reserved(3, 4))] struct S { #[brina(tag = 5)] a: u32, #[brina(tag = 1)] b: u32, \
     #[brina(tag = 2)] c: u32 }",
  )
  .expect("places");
  assert_eq!(places.numbers(), [1, 2, 3, 4, 5]);
  assert_eq!(places.of(5), Some(4));
  assert_eq!(places.of(6), None);
}

#[test]
fn when_a_type_has_places() {
  let cases: [(&str, Option<&[u32]>); 6] = [
    ("#[brina(flavors(json))] struct S { a: u32 }", None),
    (
      "#[brina(flavors(json), reserved(2))] struct S { #[brina(tag = 1)] a: u32 }",
      Some(&[1, 2][..]),
    ),
    ("#[brina(reserved(1))] struct S {}", Some(&[1])),
    (
      "#[brina(flavors(json), reserved(1))] struct S {}",
      Some(&[1]),
    ),
    ("struct S {}", Some(&[])),
    (
      "#[brina(reserved(2))] enum E { #[brina(number = 3)] A(X), #[brina(number = 1)] B(Y) }",
      Some(&[1, 2, 3]),
    ),
  ];
  for (src, numbers) in cases {
    let found = placed(src);
    assert_eq!(found.as_ref().map(Places::numbers), numbers, "{src}");
  }
}

#[test]
fn a_skipped_field_needs_no_tag_beside_those_that_have_one() {
  for src in [
    "struct S { #[brina(tag = 1)] a: u32, #[brina(skip)] cache: Cell<u32> }",
    "#[brina(flavors(json))] struct S { #[brina(tag = 1)] a: u32, #[brina(skip)] c: Cell<u32> }",
  ] {
    assert_eq!(placed(src).expect("places").numbers(), [1], "{src}");
  }
}

#[test]
fn a_new_tag_below_another_is_no_refusal() {
  let places =
    placed("struct S { #[brina(tag = 7)] a: u32, #[brina(tag = 3)] new: u32 }").expect("places");
  assert_eq!((places.of(3), places.of(7)), (Some(0), Some(1)));
}

#[test]
fn what_stands_in_json_is_kept_as_it_was_written() {
  let src = "#[brina(flavors(brina, json))] struct S { \
             #[brina(tag = 1, json(reserved(x), implementors(y)))] a: u32 }";
  assert_eq!(first_field(src), "1 _ json[reserved,implementors]");
  let ItemModel::Message(message) = model(src) else {
    panic!("not a message");
  };
  let FieldModel::Kept(kept) = message.fields()[0].model() else {
    panic!("skipped");
  };
  for entry in kept.json() {
    assert!(matches!(entry.value(), Value::Group(_)), "{entry:?}");
  }
}

#[test]
fn a_default_is_a_path() {
  for (generics, words, ty, expected) in [
    ("", "default = f", "i32", "f"),
    ("", "default = Args::f", "Option<i32>", "Args :: f"),
    ("<T>", "default = Self::f", "Option<T>", "Self :: f"),
    (
      "",
      "default = crate::defaults::first, list(packed = varint)",
      "Vec<u64>",
      "crate :: defaults :: first",
    ),
    ("", "default = f, nullable", "Alias", "f"),
  ] {
    let src = format!("struct S{generics} {{ #[brina(tag = 1, {words})] a: {ty} }}");
    let ItemModel::Message(message) = model(&src) else {
      panic!("not a message");
    };
    let FieldModel::Kept(kept) = message.fields()[0].model() else {
      panic!("skipped");
    };
    let path = kept.default().expect("a default").value();
    assert_eq!(path.to_token_stream().to_string(), expected, "{src}");
  }
}

#[test]
fn keep_source_on_a_type() {
  let src = "#[brina(keep_source)] struct S { #[brina(tag = 1)] a: u32 }";
  let ItemModel::Message(message) = model(src) else {
    panic!("not a message");
  };
  assert!(message.options().keep_source().is_some());
  let src = "#[brina(interface, keep_source)] struct S {}";
  let ItemModel::Interface(interface) = model(src) else {
    panic!("not an interface");
  };
  assert!(interface.options().keep_source().is_some());
}

#[test]
fn keep_source_where_it_gains_something() {
  for (generics, words, ty) in [
    ("", "keep_source", "Vec<String>"),
    ("", "keep_source", "Vec<Vec<u32>>"),
    ("", "keep_source", "HashMap<u32, u32>"),
    ("<T>", "keep_source", "Vec<T>"),
    ("", "keep_source", "Tags"),
    ("", "keep_source, list(bytes)", "Vec<Vec<u8>>"),
  ] {
    let src = format!("struct S{generics} {{ #[brina(tag = 1, {words})] a: {ty} }}");
    let ItemModel::Message(message) = model(&src) else {
      panic!("not a message");
    };
    let FieldModel::Kept(kept) = message.fields()[0].model() else {
      panic!("skipped");
    };
    assert!(kept.keep_source().is_some(), "{src}");
  }
}

#[test]
fn what_the_words_leave_to_the_compiler() {
  for (generics, words, ty) in [
    ("<'a>", "bytes", "&'a [u8]"),
    ("<'a>", "borrow, bytes", "Cow<'a, [u8]>"),
    ("<'a, T>", "stream", "&'a [T]"),
    ("<T>", "as = P", "Option<T>"),
    ("<T>", "nullable", "Option<T>"),
    ("<T>", "nullable(bytes)", "Vec<T>"),
    ("", "keep_source", "Vec<Option<String>>"),
    ("", "keep_source", "Vec<Box<u32>>"),
    ("", "keep_source", "Vec<User>"),
    ("", "stream", "Vec<u8>"),
  ] {
    let src = format!("struct S{generics} {{ #[brina(tag = 1, {words})] a: {ty} }}");
    model(&src);
  }
}

#[test]
fn the_bytes_of_an_unknown_member_can_be_lent() {
  let src = |member: &str, bytes: &str| {
    format!(
      "#[non_exhaustive] enum M<'a> {{ #[brina(number = 1)] E({member}), \
       #[brina(unknown)] U(u32, {bytes}) }}"
    )
  };
  let lent = src("Event<'a>", "&'a [u8]");
  let (borrows, unreadable, found) = borrowed(&lent);
  assert!(borrows.is_some(), "{lent}");
  assert_eq!((unreadable, found), (None, vec!["a".to_owned()]), "{lent}");
  // The first `&` is the one that stops the reading.
  for unread in [src("Event<'a>", "&'a [u32]"), src("&'a [u8]", "&'a [u8]")] {
    let at = unread.find('&').expect("a reference");
    assert_eq!(borrowed(&unread).1, Some((at, at + 1)), "{unread}");
  }
}

#[test]
fn a_tag_with_a_suffix_is_read() {
  assert_eq!(
    first_field("struct S { #[brina(tag = 5u8)] a: u32 }"),
    "5 _"
  );
  assert_eq!(
    first_field("struct S { #[brina(tag = 5_usize)] a: u32 }"),
    "5 _"
  );
  let ItemModel::Message(msg) =
    model("#[brina(reserved(3u32, 7_u16, 9isize))] struct S { #[brina(tag = 1u64)] a: u32 }")
  else {
    panic!("not a message");
  };
  let reserved: Vec<u32> = msg
    .options()
    .reserved()
    .iter()
    .map(|n| *n.value())
    .collect();
  assert_eq!(reserved, [3, 7, 9]);
  let ItemModel::Enum(en) = model(
    "#[brina(repr = i32)] enum E { #[brina(number = -3i32)] Neg, #[brina(number = 4_i128)] Pos }",
  ) else {
    panic!("not an enum");
  };
  assert_eq!(en.values().len(), 2);
}

#[test]
fn a_label_is_right_without_a_binary_flavor() {
  for (words, ty, expected) in [
    ("wire = fixed256", "[u8; 32]", "- wire = fixed256"),
    ("wire = fixed128", "[u8; 16]", "- wire = fixed128"),
  ] {
    let src = format!("#[brina(flavors(json))] struct S {{ #[brina({words})] a: {ty} }}");
    assert_eq!(first_field(&src), expected, "{src}");
  }
}

#[test]
fn allocator_and_needs_on_messages_interfaces_and_unions() {
  // Bare `allocator` (owns no memory).
  let ItemModel::Message(price) =
    model("#[brina(allocator)] struct Price { #[brina(tag = 1)] amount: i64 }")
  else {
    panic!("message");
  };
  assert_eq!(
    price.options().allocator().map(|word| word.value()),
    Some(&AllocatorWord::Any)
  );
  assert!(price.options().needs().is_empty());

  // Parameter `allocator = A` with default and `needs(..)`.
  let ItemModel::Message(trade) = model(
    "#[brina(allocator = A, needs(url::Url, crate::Wrap<T>))] \
     struct Trade<T, A: Allocator = Global> { \
       #[brina(tag = 1)] items: Vec<T, A>, \
       #[brina(tag = 2)] link: url::Url \
     }",
  ) else {
    panic!("message");
  };
  match trade.options().allocator().map(|word| word.value()) {
    Some(AllocatorWord::Parameter(ident)) => assert_eq!(ident, "A"),
    other => panic!("expected Parameter(A), got {other:?}"),
  }
  let needed: Vec<String> = trade
    .options()
    .needs()
    .iter()
    .map(|path| path.value().to_token_stream().to_string())
    .collect();
  assert_eq!(needed, ["url :: Url", "crate :: Wrap < T >"]);

  // Bare `allocator` with `needs(..)` (e.g. a wrapper holding a field whose allocator bound flows).
  let ItemModel::Message(holder) =
    model("#[brina(allocator, needs(url::Url))] struct Holder { #[brina(tag = 1)] u: url::Url }")
  else {
    panic!("message");
  };
  assert_eq!(
    holder.options().allocator().map(|word| word.value()),
    Some(&AllocatorWord::Any)
  );
  assert_eq!(holder.options().needs().len(), 1);

  // Concrete fixed allocator paths (single-segment non-param, qualified path, leading `::`, generic).
  for (generics, path, expected) in [
    ("", "Lane", "Lane"),
    ("", "crate::Lane", "crate :: Lane"),
    ("<A>", "::A", ":: A"),
    ("<A>", "A<u8>", "A < u8 >"),
  ] {
    let src =
      format!("#[brina(allocator = {path})] struct S{generics} {{ #[brina(tag = 1)] id: u32 }}");
    let ItemModel::Message(message) = model(&src) else {
      panic!("message: {src}");
    };
    match message.options().allocator().map(|word| word.value()) {
      Some(AllocatorWord::Fixed(found)) => {
        assert_eq!(found.to_token_stream().to_string(), expected, "{src}");
      }
      other => panic!("expected Fixed, got {other:?} for {src}"),
    }
  }

  // Borrowing struct and borrowing union accept `allocator` and `needs`.
  let ItemModel::Message(borrowing) = model(
    "#[brina(allocator = A, needs(url::Url))] \
     struct View<'a, A> { #[brina(tag = 1)] names: Vec<&'a str, A>, #[brina(tag = 2)] u: url::Url }",
  ) else {
    panic!("message");
  };
  assert!(borrowing.borrows().is_some());
  assert!(matches!(
    borrowing.options().allocator().map(|word| word.value()),
    Some(AllocatorWord::Parameter(ident)) if ident == "A"
  ));

  // Interface accepts `allocator` and `needs`.
  let ItemModel::Interface(iface) = model(
    "#[brina(interface, allocator = A, needs(url::Url), implementors(Foo<A>))] \
     struct Node<A> { #[brina(tag = 1)] tags: Vec<Utf8Bytes<A>, A>, #[brina(tag = 2)] u: url::Url }",
  ) else {
    panic!("interface");
  };
  assert!(matches!(
    iface.options().allocator().map(|word| word.value()),
    Some(AllocatorWord::Parameter(ident)) if ident == "A"
  ));
  assert_eq!(iface.options().needs().len(), 1);

  // Unions accept `allocator` (bare, parameter, fixed) and `needs`, including open union unknown.
  let ItemModel::Union(union) = model(
    "#[brina(allocator = A, needs(url::Url))] \
     enum Event<A> { #[brina(number = 1)] Trade(Trade<A>), #[brina(number = 2)] Price(Price) }",
  ) else {
    panic!("union");
  };
  assert!(matches!(
    union.options().allocator().map(|word| word.value()),
    Some(AllocatorWord::Parameter(ident)) if ident == "A"
  ));
  assert_eq!(union.options().needs().len(), 1);

  let ItemModel::Union(open_union) = model(
    "#[brina(allocator = A)] #[non_exhaustive] \
     enum Open<A> { #[brina(unknown)] Unknown(u32, Bytes<A>) }",
  ) else {
    panic!("union");
  };
  assert!(matches!(
    open_union.options().allocator().map(|word| word.value()),
    Some(AllocatorWord::Parameter(ident)) if ident == "A"
  ));

  // `allocator` parameter found through arrays, tuples, references, qualified paths, and type
  // macros.
  for ty in [
    "[Vec<u32, A>; 2]",
    "(u32, Utf8Bytes<A>)",
    "<T as Trait<A>>::Out",
    "Option<Box<Trade<A>, A>>",
    "buf!(A)",
    "buf!(Vec<u8, r#A>)",
    "buf!(&'A Vec<u8, A>)",
  ] {
    let src = format!("#[brina(allocator = A)] struct S<T, A> {{ #[brina(tag = 1)] a: {ty} }}");
    model(&src);
  }

  // Raw and ordinary spellings of the same allocator parameter match, keeping the original ident.
  for (src, expected_ident) in [
    (
      "#[brina(allocator = r#A)] struct M<A> { #[brina(tag = 1)] x: Buf<A> }",
      "r#A",
    ),
    (
      "#[brina(allocator = A)] struct M<A> { #[brina(tag = 1)] x: Buf<r#A> }",
      "A",
    ),
    (
      "#[brina(allocator = A)] struct M<r#A> { #[brina(tag = 1)] x: Buf<A> }",
      "A",
    ),
  ] {
    let ItemModel::Message(message) = model(src) else {
      panic!("message: {src}");
    };
    match message.options().allocator().map(|word| word.value()) {
      Some(AllocatorWord::Parameter(ident)) => {
        assert_eq!(ident.to_string(), expected_ident, "{src}");
      }
      other => panic!("expected Parameter({expected_ident}), got {other:?} for {src}"),
    }
  }

  // `needs(..)` keeps paths containing `->` arrows intact when splitting on commas.
  let ItemModel::Message(arrow_needs) = model(
    "#[brina(allocator, needs(Pair<fn() -> u8, u16>, Box<dyn Fn(u8) -> u16>))] \
     struct ArrowNeeds { #[brina(tag = 1)] x: Pair<fn() -> u8, u16> }",
  ) else {
    panic!("message");
  };
  let arrow_paths: Vec<&syn::Path> = arrow_needs
    .options()
    .needs()
    .iter()
    .map(|path| path.value())
    .collect();
  assert_eq!(arrow_paths.len(), 2);
  assert_eq!(
    *arrow_paths[0],
    syn::parse_str::<syn::Path>("Pair<fn() -> u8, u16>").expect("path")
  );
  assert_eq!(
    *arrow_paths[1],
    syn::parse_str::<syn::Path>("Box<dyn Fn(u8) -> u16>").expect("path")
  );

  // Inside `json(..)`, `allocator` and `needs` are ordinary json words (including keywords).
  let json_src = "#[brina(flavors(brina, json))] struct S { \
                  #[brina(tag = 1, json(allocator = x, needs(y)))] a: u32 }";
  assert_eq!(first_field(json_src), "1 _ json[allocator,needs]");
  let ItemModel::Message(json_msg) = model(json_src) else {
    panic!("message");
  };
  let FieldModel::Kept(json_field) = json_msg.fields()[0].model() else {
    panic!("kept");
  };
  assert!(matches!(
    json_field.json()[0].value(),
    Value::Word(word) if word.value() == "x"
  ));

  let ItemModel::Message(json_kw_msg) =
    model("#[brina(flavors(json))] struct M { #[brina(json(allocator = true))] x: u8 }")
  else {
    panic!("message");
  };
  let FieldModel::Kept(json_kw) = json_kw_msg.fields()[0].model() else {
    panic!("kept");
  };
  assert_eq!(json_kw.json()[0].word().value(), "allocator");
  assert!(matches!(
    json_kw.json()[0].value(),
    Value::Word(word) if word.value() == "true"
  ));
}
