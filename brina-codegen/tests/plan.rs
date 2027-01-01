use brina_codegen::{EnumBuilder, EnumRepr, FieldKind, FieldSitePart, MessageBuilder, Rule, Site};
use syn::parse_quote;

#[test]
fn manifest_does_not_name_brina_grammar() {
  let manifest = include_str!("../Cargo.toml");
  assert!(
    !manifest.contains("brina-grammar"),
    "brina-codegen must not depend on brina-grammar"
  );
}

#[test]
fn builders_refuse_invalid_fields_with_context() {
  let error = MessageBuilder::new("User", parse_quote!())
    .field("id", parse_quote!(), parse_quote!(u64), 1, FieldKind::U32)
    .build()
    .unwrap_err();
  assert_eq!(
    (error.type_name(), error.field_name()),
    ("User", Some("id"))
  );
  assert_eq!(
    error.site(),
    &Site::Field {
      name: "id".to_owned(),
      part: FieldSitePart::Type,
    }
  );
  assert_eq!(error.rule(), &Rule::FieldTypeKindMismatch);
  assert!(error.message().contains("type"));

  let error = MessageBuilder::new("User", parse_quote!())
    .field("id", parse_quote!(), parse_quote!(u32), 0, FieldKind::U32)
    .build()
    .unwrap_err();
  assert_eq!(
    (error.type_name(), error.field_name()),
    ("User", Some("id"))
  );
  assert_eq!(
    error.site(),
    &Site::Field {
      name: "id".to_owned(),
      part: FieldSitePart::Tag,
    }
  );
  assert_eq!(error.rule(), &Rule::TagOutOfRange(0));
  assert!(error.message().contains("range"));

  let error = MessageBuilder::new("User", parse_quote!())
    .reserve(1)
    .field("id", parse_quote!(), parse_quote!(u32), 1, FieldKind::U32)
    .build()
    .unwrap_err();
  assert_eq!(
    (error.type_name(), error.field_name()),
    ("User", Some("id"))
  );
  assert_eq!(
    error.site(),
    &Site::Field {
      name: "id".to_owned(),
      part: FieldSitePart::Tag,
    }
  );
  assert_eq!(error.rule(), &Rule::TagReserved(1));
  assert!(error.message().contains("reserved"));

  let error = MessageBuilder::new("User", parse_quote!())
    .field("id", parse_quote!(), parse_quote!(u32), 1, FieldKind::U32)
    .field(
      "other",
      parse_quote!(),
      parse_quote!(bool),
      1,
      FieldKind::Bool,
    )
    .build()
    .unwrap_err();
  assert_eq!(
    (error.type_name(), error.field_name()),
    ("User", Some("other"))
  );
  assert_eq!(
    error.site(),
    &Site::Field {
      name: "other".to_owned(),
      part: FieldSitePart::Tag,
    }
  );
  assert_eq!(
    error.rule(),
    &Rule::TagAlreadyUsed {
      tag: 1,
      owner: "id".to_owned(),
    }
  );
  assert!(error.message().contains("already used"));

  let error = MessageBuilder::new("User", parse_quote!())
    .field(
      "field",
      parse_quote!(),
      parse_quote!(u32),
      1,
      FieldKind::U32,
    )
    .field(
      "__field",
      parse_quote!(),
      parse_quote!(bool),
      2,
      FieldKind::Bool,
    )
    .build()
    .unwrap_err();
  assert_eq!(
    (error.type_name(), error.field_name()),
    ("User", Some("__field"))
  );
  assert_eq!(
    error.site(),
    &Site::Field {
      name: "__field".to_owned(),
      part: FieldSitePart::Name,
    }
  );
  assert_eq!(
    error.rule(),
    &Rule::SelectorIndexCollision {
      owner: "field".to_owned(),
    }
  );
  assert!(error.message().contains("index variant"));

  let error = MessageBuilder::new("User", parse_quote!())
    .field("id", parse_quote!(), parse_quote!(u32), 1, FieldKind::U32)
    .field_codecs()
    .field_codecs()
    .build()
    .unwrap_err();
  assert_eq!((error.type_name(), error.field_name()), ("User", None));
  assert_eq!(error.site(), &Site::Option("field_codecs"));
  assert!(error.message().contains("field codecs"));

  let error = MessageBuilder::new("Empty", parse_quote!())
    .build()
    .unwrap()
    .require_full()
    .unwrap_err();
  assert_eq!((error.type_name(), error.field_name()), ("Empty", None));
  assert_eq!(error.site(), &Site::Item);
  assert_eq!(error.rule(), &Rule::UnsupportedMessageCodec);
  assert!(error.message().contains("not yet supported"));

  let error = EnumBuilder::new("Color", parse_quote!(), EnumRepr::U8)
    .variant("TooBig", 300)
    .build()
    .unwrap_err();
  assert_eq!(
    (error.type_name(), error.field_name()),
    ("Color", Some("TooBig"))
  );
  assert_eq!(error.site(), &Site::Variant("TooBig".to_owned()));
  assert_eq!(error.rule(), &Rule::InvalidEnumNumber);
}

#[test]
fn shared_constants_number_table_and_type_walks_work() {
  use brina_codegen::{
    MAX_HANDLE, MAX_TAG, MIN_HANDLE, NumberFault, NumberTable, inline_capacity,
    is_valid_member_number, is_valid_tag, type_mentions_parameter, unwrap_type,
  };

  assert_eq!(MAX_TAG, (1 << 29) - 1);
  assert_eq!((MIN_HANDLE, MAX_HANDLE), (24, 8192));
  assert!(is_valid_tag(1));
  assert!(is_valid_tag(i128::from(MAX_TAG)));
  assert!(!is_valid_tag(0));
  assert!(!is_valid_tag(i128::from(MAX_TAG) + 1));
  assert!(is_valid_member_number(i128::from(u32::MAX)));
  assert!(!is_valid_member_number(0));
  assert_eq!(inline_capacity(24), Some(22));
  assert_eq!(inline_capacity(16), None);

  let mut table = NumberTable::tags();
  assert_eq!(table.reserve(2), Ok(2));
  assert_eq!(table.reserve(2), Err(NumberFault::DuplicateReserved(2)));
  assert_eq!(table.assign(2, "a"), Err(NumberFault::Reserved(2)));
  assert_eq!(table.assign(1, "a"), Ok(1));
  assert_eq!(
    table.assign(1, "b"),
    Err(NumberFault::Taken {
      number: 1,
      owner: "a".to_owned(),
    })
  );
  assert_eq!(table.into_numbers(), vec![1, 2]);

  let wrapped: syn::Type = parse_quote!((Option<((u32))>));
  let plain: syn::Type = parse_quote!(Option<u32>);
  assert_eq!(
    quote::ToTokens::to_token_stream(&unwrap_type(&wrapped)).to_string(),
    quote::ToTokens::to_token_stream(&plain).to_string()
  );

  let param: syn::Ident = parse_quote!(A);
  assert!(type_mentions_parameter(&parse_quote!(Vec<u8, A>), &param));
  assert!(type_mentions_parameter(
    &parse_quote!(<A as Trait>::Assoc),
    &param
  ));
  assert!(!type_mentions_parameter(&parse_quote!(module::A), &param));
  assert!(!type_mentions_parameter(&parse_quote!(Vec<u8>), &param));
}

#[test]
fn builders_enforce_borrowing_paths_reserved_names_keywords_and_table_immutability() {
  use brina_codegen::{
    AllocatorMode, EmitOptions, FieldDraft, FieldOptions, LayerKind, LayerPlan, NumberFault,
    NumberTable, PlanItem, Shapes, UnionBuilder, WireEncoding, emit, emit_declaration, emit_impls,
  };

  // Borrowed builders infer lent lifetimes and readability directly from fields.
  let borrowed = MessageBuilder::new("Borrowed", parse_quote!())
    .generics(parse_quote!(<'a>))
    .borrowed()
    .field(
      "text",
      parse_quote!(),
      parse_quote!(&'a str),
      1,
      FieldKind::BorrowedText,
    )
    .build()
    .unwrap();
  let PlanItem::Message(msg) = borrowed.item() else {
    panic!("expected message");
  };
  assert_eq!(msg.lent_lifetimes().len(), 1);
  assert!(!msg.unreadable());
  let emitted = emit_impls(&borrowed, &EmitOptions::default())
    .unwrap()
    .to_string();
  assert!(emitted.contains("DecodeBody"));

  let write_only = MessageBuilder::new("WriteOnly", parse_quote!())
    .generics(parse_quote!(<'a>))
    .borrowed()
    .field(
      "text",
      parse_quote!(),
      parse_quote!(&'a mut str),
      1,
      FieldKind::BorrowedText,
    )
    .build()
    .unwrap();
  let PlanItem::Message(wo_msg) = write_only.item() else {
    panic!("expected message");
  };
  assert!(wo_msg.unreadable());
  let wo_emitted = emit_impls(&write_only, &EmitOptions::default())
    .unwrap()
    .to_string();
  assert!(!wo_emitted.contains("DecodeBody"));

  // Equivalent declarations refuse unreadable references.
  let eq_err = MessageBuilder::new("Alt", parse_quote!())
    .generics(parse_quote!(<'a>))
    .borrowed()
    .equivalent(parse_quote!(Target))
    .field(
      "name",
      parse_quote!(),
      parse_quote!(&'a mut str),
      1,
      FieldKind::BorrowedText,
    )
    .build()
    .unwrap_err();
  assert_eq!(eq_err.rule(), &Rule::EquivalentUnreadableReference);

  // `nested::Option` is Natural and non-nullable.
  let nested_opt = MessageBuilder::new("Holder", parse_quote!())
    .field(
      "inner",
      parse_quote!(),
      parse_quote!(nested::Option),
      1,
      FieldKind::Natural,
    )
    .build()
    .unwrap();
  assert!(!nested_opt.fields()[0].nullable());

  // Leading `Self` is resolved across every path site.
  let resolved = MessageBuilder::new("Packet", parse_quote!())
    .field_with_options(
      "id",
      parse_quote!(),
      parse_quote!(u32),
      1,
      FieldKind::U32,
      FieldOptions::default()
        .default_with(parse_quote!(Self::initial))
        .layer(LayerPlan::open().with_proxy(parse_quote!(Self::Proxy))),
    )
    .allocator(AllocatorMode::Fixed(parse_quote!(Self::Lane)))
    .crate_path(parse_quote!(Self::runtime))
    .build()
    .unwrap();
  assert_eq!(
    quote::ToTokens::to_token_stream(resolved.fields()[0].default().unwrap()).to_string(),
    "Packet :: initial"
  );
  assert_eq!(
    quote::ToTokens::to_token_stream(resolved.fields()[0].layer().proxy().unwrap()).to_string(),
    "Packet :: Proxy"
  );
  assert_eq!(
    quote::ToTokens::to_token_stream(resolved.runtime_path_hint().unwrap()).to_string(),
    "Packet :: runtime"
  );

  // Reserved `__Brina` / `__brina` prefix is refused across builders.
  assert_eq!(
    MessageBuilder::new("__BrinaItem", parse_quote!())
      .build()
      .unwrap_err()
      .rule(),
    &Rule::ReservedName
  );
  assert_eq!(
    MessageBuilder::new("Ok", parse_quote!())
      .field(
        "__brina_f",
        parse_quote!(),
        parse_quote!(u32),
        1,
        FieldKind::U32
      )
      .build()
      .unwrap_err()
      .rule(),
    &Rule::ReservedName
  );
  assert_eq!(
    EnumBuilder::new("E", parse_quote!(), EnumRepr::U8)
      .variant("__BrinaV", 1)
      .build()
      .unwrap_err()
      .rule(),
    &Rule::ReservedName
  );
  assert_eq!(
    UnionBuilder::new("U", parse_quote!())
      .member("__brina_m", 1, parse_quote!(Alpha))
      .build()
      .unwrap_err()
      .rule(),
    &Rule::ReservedName
  );

  // `gen` is normalized to `r#gen` on items, fields, and variants.
  let gen_msg = MessageBuilder::new("gen", parse_quote!(pub))
    .shapes(Shapes::whole(false))
    .field(
      "gen",
      parse_quote!(pub),
      parse_quote!(u32),
      1,
      FieldKind::U32,
    )
    .build()
    .unwrap();
  assert_eq!(gen_msg.ident().to_string(), "r#gen");
  assert_eq!(gen_msg.fields()[0].ident().to_string(), "r#gen");
  let gen_enum = EnumBuilder::new("gen", parse_quote!(pub), EnumRepr::U8)
    .variant("gen", 1)
    .build()
    .unwrap();
  assert_eq!(gen_enum.ident().to_string(), "r#gen");
  let PlanItem::Enum(en) = gen_enum.item() else {
    panic!("expected enum");
  };
  assert_eq!(en.variants()[0].ident().to_string(), "r#gen");

  // Enum `emit_declaration` emits required derives.
  let enum_decl = emit_declaration(&gen_enum).to_string();
  assert!(enum_decl.contains(":: core :: marker :: Copy"));
  assert!(enum_decl.contains(":: core :: fmt :: Debug"));

  // Enum unknown payload checks strip grouping parentheses and raw prefix.
  let bad_paren = EnumBuilder::new("Code", parse_quote!(), EnumRepr::U32)
    .unknown("Unknown", parse_quote!((u16)))
    .build()
    .unwrap_err();
  assert_eq!(bad_paren.rule(), &Rule::UnknownEnumVariantShape);
  let bad_raw = EnumBuilder::new("Code", parse_quote!(), EnumRepr::U32)
    .unknown("Unknown", parse_quote!(r#u16))
    .build()
    .unwrap_err();
  assert_eq!(bad_raw.rule(), &Rule::UnknownEnumVariantShape);
  assert!(
    EnumBuilder::new("Code", parse_quote!(), EnumRepr::U32)
      .unknown("Unknown", parse_quote!((r#u32)))
      .build()
      .is_ok()
  );

  // Valid default beside unsupported wire option preserves wire refusal.
  let masked = MessageBuilder::new("Masked", parse_quote!())
    .field_with_options(
      "n",
      parse_quote!(),
      parse_quote!(u32),
      1,
      FieldKind::U32,
      FieldOptions::default()
        .default_with(parse_quote!(zero))
        .layer(LayerPlan::new(LayerKind::Open).with_wire(WireEncoding::Varint)),
    )
    .build()
    .unwrap();
  assert!(masked.blocking_default().is_none());
  assert_eq!(
    emit(&masked, &EmitOptions::default()).unwrap_err().rule(),
    &Rule::UnsupportedOption("wire")
  );

  // `emit_declaration` preserves supplied field docs.
  let documented = MessageBuilder::new("Documented", parse_quote!(pub))
    .shapes(Shapes::whole(false))
    .push(
      FieldDraft::new(
        parse_quote!(id),
        parse_quote!(pub),
        parse_quote!(u32),
        1,
        FieldKind::U32,
      )
      .with_docs(vec!["Identifier.".to_owned()]),
    )
    .build()
    .unwrap();
  let doc_decl = emit_declaration(&documented).to_string();
  assert!(doc_decl.contains("Identifier."));

  // A refused `NumberTable::reserve` does not overwrite an existing owner.
  let mut table = NumberTable::tags();
  assert_eq!(table.assign(1, "id"), Ok(1));
  assert_eq!(
    table.reserve(1),
    Err(NumberFault::Taken {
      number: 1,
      owner: "id".to_owned(),
    })
  );
  assert_eq!(
    table.assign(1, "other"),
    Err(NumberFault::Taken {
      number: 1,
      owner: "id".to_owned(),
    })
  );
}

#[test]
fn plan_invariants_and_name_validation() {
  use brina_codegen::{
    EnumBuilder, EnumRepr, FieldDraft, FieldKind, MessageBuilder, Rule, Shapes, Site, UnionBuilder,
    emit_declaration, same_name,
  };
  use proc_macro2::{Ident, Span};
  use syn::{Lifetime, Path};

  // FieldDraft computes type facts from its own declared type, options, and generics.
  let string_plan = MessageBuilder::new("TextMsg", parse_quote!(pub))
    .shapes(Shapes::whole(false))
    .push(FieldDraft::new(
      parse_quote!(name),
      parse_quote!(pub),
      parse_quote!((String)),
      1,
      FieldKind::Text,
    ))
    .build()
    .unwrap();
  assert_eq!(
    quote::ToTokens::to_token_stream(string_plan.fields()[0].rust_type()).to_string(),
    "String"
  );
  assert!(
    emit_declaration(&string_plan)
      .to_string()
      .contains("name : String")
  );

  let mismatched_kind = MessageBuilder::new("BadKind", parse_quote!())
    .push(FieldDraft::new(
      parse_quote!(name),
      parse_quote!(),
      parse_quote!(String),
      1,
      FieldKind::OptionalText,
    ))
    .build()
    .unwrap_err();
  assert_eq!(mismatched_kind.rule(), &Rule::FieldTypeKindMismatch);

  // `same_name` compares idents, lifetimes, single-segment paths, and strings without `r#`.
  let raw_ident = Ident::new_raw("type", Span::call_site());
  let raw_a = Ident::new_raw("a", Span::call_site());
  let plain_a = Ident::new("a", Span::call_site());
  let raw_lt: Lifetime = parse_quote!('r#a);
  let plain_lt: Lifetime = parse_quote!('a);
  let raw_attr: Path = parse_quote!(r#brina);
  let qualified_attr: Path = parse_quote!(foo::brina);
  assert!(same_name(&raw_ident, "type"));
  assert!(same_name(&raw_a, &plain_a));
  assert!(same_name(&raw_lt, &plain_lt));
  assert!(same_name(&raw_lt, "a"));
  assert!(same_name(&raw_attr, "brina"));
  assert!(!same_name(&qualified_attr, "brina"));

  // Identifier-taking builders validate names through the same Rust identifier check as strings.
  let bad_field = MessageBuilder::new("M", parse_quote!())
    .shapes(Shapes::whole(false))
    .push(FieldDraft::new(
      Ident::new("type", Span::call_site()),
      parse_quote!(),
      parse_quote!(u32),
      1,
      FieldKind::U32,
    ))
    .build()
    .unwrap_err();
  assert_eq!(bad_field.rule(), &Rule::InvalidFieldName);

  let bad_msg = MessageBuilder::at(Ident::new("type", Span::call_site()), parse_quote!())
    .shapes(Shapes::whole(false))
    .field("id", parse_quote!(), parse_quote!(u32), 1, FieldKind::U32)
    .build()
    .unwrap_err();
  assert_eq!(bad_msg.rule(), &Rule::InvalidTypeName);

  let bad_enum = EnumBuilder::at(
    Ident::new("type", Span::call_site()),
    parse_quote!(),
    EnumRepr::U8,
  )
  .variant("One", 1)
  .build()
  .unwrap_err();
  assert_eq!(bad_enum.rule(), &Rule::InvalidTypeName);

  let bad_enum_var = EnumBuilder::new("Good", parse_quote!(), EnumRepr::U8)
    .variant_at(Ident::new("type", Span::call_site()), 1)
    .build()
    .unwrap_err();
  assert_eq!(bad_enum_var.rule(), &Rule::InvalidVariantName);

  let bad_union = UnionBuilder::at(Ident::new("type", Span::call_site()), parse_quote!())
    .member("A", 1, parse_quote!(Alpha))
    .build()
    .unwrap_err();
  assert_eq!(bad_union.rule(), &Rule::InvalidTypeName);

  let bad_union_var = UnionBuilder::new("U", parse_quote!())
    .member_at(
      Ident::new("type", Span::call_site()),
      1,
      parse_quote!(Alpha),
    )
    .build()
    .unwrap_err();
  assert_eq!(bad_union_var.rule(), &Rule::InvalidVariantName);

  let ok_raw = MessageBuilder::at(Ident::new_raw("type", Span::call_site()), parse_quote!())
    .shapes(Shapes::whole(false))
    .push(FieldDraft::new(
      Ident::new_raw("type", Span::call_site()),
      parse_quote!(),
      parse_quote!(u32),
      1,
      FieldKind::U32,
    ))
    .build()
    .unwrap();
  assert_eq!(ok_raw.ident().to_string(), "r#type");
  assert_eq!(ok_raw.fields()[0].ident().to_string(), "r#type");

  // `emit_declaration` supplies fallback docs for items, variants, and undocumented fields.
  let state = EnumBuilder::new("State", parse_quote!(pub), EnumRepr::U8)
    .variant("Ready", 1)
    .build()
    .unwrap();
  let state_decl = emit_declaration(&state).to_string();
  assert!(state_decl.contains("Enum `State`."));
  assert!(state_decl.contains("Variant `Ready`."));

  // `UnionBuilder` refuses projected type parameters like `T::NonNull` identically to the grammar.
  for payload in [
    parse_quote!(T),
    parse_quote!(T::NonNull),
    parse_quote!(<T as Arg>::NonNull),
  ] {
    let err = UnionBuilder::new("U", parse_quote!())
      .generics(parse_quote!(<T>))
      .member("Value", 1, payload)
      .build()
      .unwrap_err();
    assert_eq!(err.site(), &Site::Variant("Value".to_owned()));
    assert_eq!(err.rule(), &Rule::UnionMemberBareParameter);
  }

  // Selector index collisions are not checked when no selector or public index is emitted.
  let no_selector = MessageBuilder::new("M", parse_quote!())
    .shapes(Shapes::whole(false))
    .field("id", parse_quote!(), parse_quote!(u32), 1, FieldKind::U32)
    .field("_id", parse_quote!(), parse_quote!(u32), 2, FieldKind::U32)
    .build()
    .unwrap();
  assert!(no_selector.selector_name().is_none());
  assert!(no_selector.index_name().is_none());
}

#[test]
fn plan_refuses_structural_option_and_layer_violations_and_emits_diagnostics() {
  use brina_codegen::{
    EmitOptions, FieldOptions, LayerKind, LayerPlan, LeafKind, WireEncoding, emit_declaration,
    emit_impls,
  };

  // `deny_unknown_fields` on an unreadable borrowing message is refused at build().
  let unreadable_deny = MessageBuilder::new("Output", parse_quote!())
    .generics(parse_quote!(<'a>))
    .borrowed()
    .deny_unknown_fields()
    .field(
      "text",
      parse_quote!(),
      parse_quote!(&'a mut str),
      1,
      FieldKind::BorrowedText,
    )
    .build()
    .unwrap_err();
  assert_eq!(unreadable_deny.site(), &Site::Option("deny_unknown_fields"));
  assert_eq!(
    unreadable_deny.rule(),
    &Rule::DenyUnknownFieldsWithoutReader
  );

  let readable_deny = MessageBuilder::new("Input", parse_quote!())
    .generics(parse_quote!(<'a>))
    .borrowed()
    .deny_unknown_fields()
    .field(
      "text",
      parse_quote!(),
      parse_quote!(&'a str),
      1,
      FieldKind::BorrowedText,
    )
    .build();
  assert!(readable_deny.is_ok());

  // `borrow` on `u32` (and `Cow<'static, str>`) is refused at build(), not require_full().
  let borrow_u32 = MessageBuilder::new("M", parse_quote!())
    .field_with_options(
      "id",
      parse_quote!(),
      parse_quote!(u32),
      1,
      FieldKind::U32,
      FieldOptions::default().borrow(),
    )
    .build()
    .unwrap_err();
  assert_eq!(
    borrow_u32.site(),
    &Site::Field {
      name: "id".to_owned(),
      part: FieldSitePart::Option,
    }
  );
  assert_eq!(borrow_u32.rule(), &Rule::BorrowRequiresCow);

  let borrow_static_cow = MessageBuilder::new("M", parse_quote!())
    .field_with_options(
      "text",
      parse_quote!(),
      parse_quote!(Cow<'static, str>),
      1,
      FieldKind::Structured,
      FieldOptions::default().borrow(),
    )
    .build()
    .unwrap_err();
  assert_eq!(borrow_static_cow.rule(), &Rule::BorrowOfStaticCow);

  let borrow_valid_cow = MessageBuilder::new("M", parse_quote!())
    .generics(parse_quote!(<'a>))
    .borrowed()
    .field_with_options(
      "text",
      parse_quote!(),
      parse_quote!(Option<Cow<'a, str>>),
      1,
      FieldKind::Structured,
      FieldOptions::default().borrow(),
    )
    .build();
  assert!(borrow_valid_cow.is_ok());

  // Other structural field, layer, and type-option checks enforced at build().
  let ks_borrowed = MessageBuilder::new("M", parse_quote!())
    .generics(parse_quote!(<'a>))
    .borrowed()
    .field_with_options(
      "items",
      parse_quote!(),
      parse_quote!(Vec<String>),
      1,
      FieldKind::Structured,
      FieldOptions::default().keep_source(),
    )
    .build()
    .unwrap_err();
  assert_eq!(ks_borrowed.rule(), &Rule::OptionRequiresOwned);

  for (ty, kind, layer) in [
    (parse_quote!(u32), FieldKind::U32, LayerPlan::open()),
    (
      parse_quote!(packvec::Utf8Bytes),
      FieldKind::Text,
      LayerPlan::open(),
    ),
    (
      parse_quote!(Vec<u32>),
      FieldKind::Structured,
      LayerPlan::open(),
    ),
    (
      parse_quote!(Vec<u8>),
      FieldKind::Structured,
      LayerPlan::new(LayerKind::Leaf(LeafKind::Bytes)),
    ),
    (
      parse_quote!(Vec<[u8; 16]>),
      FieldKind::Structured,
      LayerPlan::new(LayerKind::List(Box::new(LayerPlan::new(LayerKind::Leaf(
        LeafKind::Fixed128,
      ))))),
    ),
  ] {
    let err = MessageBuilder::new("M", parse_quote!())
      .field_with_options(
        "f",
        parse_quote!(),
        ty,
        1,
        kind,
        FieldOptions::default().layer(layer).keep_source(),
      )
      .build()
      .unwrap_err();
    assert_eq!(err.rule(), &Rule::KeepSourceInvalid);
  }
  assert!(
    MessageBuilder::new("M", parse_quote!())
      .field_with_options(
        "items",
        parse_quote!(),
        parse_quote!(Vec<String>),
        1,
        FieldKind::Structured,
        FieldOptions::default().keep_source(),
      )
      .build()
      .is_ok()
  );

  // `stream` on non-collections (u64, Leaf, wire) and on type parameter `T`.
  for (ty, layer) in [
    (parse_quote!(u64), LayerPlan::open()),
    (
      parse_quote!(Vec<u8>),
      LayerPlan::new(LayerKind::Leaf(LeafKind::Bytes)),
    ),
    (
      parse_quote!(Vec<u32>),
      LayerPlan::open().with_wire(WireEncoding::Varint),
    ),
  ] {
    let err = MessageBuilder::new("M", parse_quote!())
      .field_with_options(
        "f",
        parse_quote!(),
        ty,
        1,
        FieldKind::Structured,
        FieldOptions::default().layer(layer).stream(),
      )
      .build()
      .unwrap_err();
    assert_eq!(err.rule(), &Rule::StreamRequiresCollection);
  }
  let stream_param = MessageBuilder::new("M", parse_quote!())
    .generics(parse_quote!(<T>))
    .field_with_options(
      "f",
      parse_quote!(),
      parse_quote!(T),
      1,
      FieldKind::Natural,
      FieldOptions::default().stream(),
    )
    .build()
    .unwrap_err();
  assert_eq!(stream_param.rule(), &Rule::OptionOnTypeParameter);

  // `default` on a type parameter.
  let default_param = MessageBuilder::new("M", parse_quote!())
    .generics(parse_quote!(<T>))
    .field_with_options(
      "f",
      parse_quote!(),
      parse_quote!(Box<T>),
      1,
      FieldKind::Structured,
      FieldOptions::default().default_with(parse_quote!(fallback)),
    )
    .build()
    .unwrap_err();
  assert_eq!(default_param.rule(), &Rule::DefaultOnTypeParameter);
  assert_eq!(
    default_param.site(),
    &Site::Field {
      name: "f".to_owned(),
      part: FieldSitePart::Default,
    }
  );

  // `presence` with direct `Nullable` and on a type parameter.
  let nullable_in_presence = MessageBuilder::new("M", parse_quote!())
    .field_with_options(
      "f",
      parse_quote!(),
      parse_quote!(Presence<Option<u32>>),
      1,
      FieldKind::Structured,
      FieldOptions::default()
        .presence()
        .layer(LayerPlan::new(LayerKind::Nullable(Box::new(
          LayerPlan::open(),
        )))),
    )
    .build()
    .unwrap_err();
  assert_eq!(nullable_in_presence.rule(), &Rule::NullableInPresence);

  let presence_param = MessageBuilder::new("M", parse_quote!())
    .generics(parse_quote!(<T>))
    .field_with_options(
      "f",
      parse_quote!(),
      parse_quote!(T),
      1,
      FieldKind::Natural,
      FieldOptions::default().presence(),
    )
    .build()
    .unwrap_err();
  assert_eq!(presence_param.rule(), &Rule::OptionOnTypeParameter);

  // Layer structural rules.
  let layer_cases = [
    (
      LayerPlan::new(LayerKind::Nullable(Box::new(LayerPlan::new(
        LayerKind::Nullable(Box::new(LayerPlan::open())),
      )))),
      Rule::NullableInNullable,
    ),
    (
      LayerPlan::new(LayerKind::Set(Box::new(LayerPlan::new(LayerKind::List(
        Box::new(LayerPlan::open()),
      ))))),
      Rule::SetElementNotLeaf,
    ),
    (
      LayerPlan::new(LayerKind::Map(
        Box::new(LayerPlan::new(LayerKind::Nullable(Box::new(
          LayerPlan::open(),
        )))),
        Box::new(LayerPlan::open()),
      )),
      Rule::MapKeyNotLeaf,
    ),
    (
      LayerPlan::new(LayerKind::Leaf(LeafKind::Bytes)).with_wire(WireEncoding::Varint),
      Rule::IntegerOptionOnLeaf,
    ),
    (
      LayerPlan::new(LayerKind::Leaf(LeafKind::String)).packed(),
      Rule::IntegerOptionOnLeaf,
    ),
    (
      LayerPlan::new(LayerKind::Leaf(LeafKind::Bytes)).with_proxy(parse_quote!(Proxy)),
      Rule::LeafBesideProxy,
    ),
    (
      LayerPlan::new(LayerKind::List(Box::new(LayerPlan::open()))).with_wire(WireEncoding::Varint),
      Rule::OptionOnContainerLayer,
    ),
    (
      LayerPlan::new(LayerKind::List(Box::new(LayerPlan::open()))).packed(),
      Rule::OptionOnContainerLayer,
    ),
    (
      LayerPlan::new(LayerKind::Nullable(Box::new(LayerPlan::open())))
        .with_proxy(parse_quote!(Proxy)),
      Rule::OptionOnContainerLayer,
    ),
  ];
  for (layer, expected_rule) in layer_cases {
    let err = MessageBuilder::new("M", parse_quote!())
      .field_with_options(
        "f",
        parse_quote!(),
        parse_quote!(Vec<u8>),
        1,
        FieldKind::Structured,
        FieldOptions::default().layer(layer),
      )
      .build()
      .unwrap_err();
    assert_eq!(err.rule(), &expected_rule);
  }
  assert!(
    MessageBuilder::new("M", parse_quote!())
      .field_with_options(
        "f",
        parse_quote!(),
        parse_quote!([u8; 16]),
        1,
        FieldKind::Structured,
        FieldOptions::default().layer(
          LayerPlan::new(LayerKind::Leaf(LeafKind::Fixed128)).with_proxy(parse_quote!(Proxy)),
        ),
      )
      .build()
      .is_ok()
  );

  let layer_on_param = MessageBuilder::new("M", parse_quote!())
    .generics(parse_quote!(<T>))
    .field_with_options(
      "f",
      parse_quote!(),
      parse_quote!(Option<T>),
      1,
      FieldKind::Structured,
      FieldOptions::default().layer(LayerPlan::new(LayerKind::Leaf(LeafKind::Bytes))),
    )
    .build()
    .unwrap_err();
  assert_eq!(layer_on_param.rule(), &Rule::OptionOnTypeParameter);

  // `needs` and `interface` `implementors` refuse bare/projected type parameters.
  let needs_param = MessageBuilder::new("M", parse_quote!())
    .generics(parse_quote!(<T, A>))
    .allocator(brina_codegen::AllocatorMode::Parameter(parse_quote!(A)))
    .needs(vec![parse_quote!(T::NonNull)])
    .field(
      "a",
      parse_quote!(),
      parse_quote!(Vec<u8, A>),
      1,
      FieldKind::Structured,
    )
    .build()
    .unwrap_err();
  assert_eq!(needs_param.site(), &Site::Option("needs"));
  assert_eq!(needs_param.rule(), &Rule::NeedsBareParameter);

  let iface_param = MessageBuilder::new("I", parse_quote!())
    .generics(parse_quote!(<T>))
    .interface(vec![parse_quote!(T)])
    .field("id", parse_quote!(), parse_quote!(u32), 1, FieldKind::U32)
    .build()
    .unwrap_err();
  assert_eq!(iface_param.site(), &Site::Option("interface"));
  assert_eq!(iface_param.rule(), &Rule::InterfaceImplementorBareParameter);

  // `_Packet` direct emission applies `#[allow(non_camel_case_types)]` to companion types.
  let underscore = MessageBuilder::new("_Packet", parse_quote!(pub))
    .field(
      "id",
      parse_quote!(pub),
      parse_quote!(u32),
      1,
      FieldKind::U32,
    )
    .build()
    .unwrap();
  let underscore_decl = emit_declaration(&underscore).to_string();
  let underscore_impls = emit_impls(&underscore, &EmitOptions::default())
    .unwrap()
    .to_string();
  assert!(underscore_decl.contains("struct _Packet"));
  assert!(underscore_impls.contains("allow (non_camel_case_types)"));

  // `usize` and `isize` (and `Option` of them) are refused as scalar alternatives at Type.
  for ty in [
    parse_quote!(::core::primitive::usize),
    parse_quote!(usize),
    parse_quote!(isize),
    parse_quote!(::core::primitive::isize),
    parse_quote!(Option<usize>),
    parse_quote!(Option<isize>),
  ] {
    let err = MessageBuilder::new("Alt", parse_quote!())
      .equivalent(parse_quote!(Target))
      .field("id", parse_quote!(), ty, 1, FieldKind::Structured)
      .build()
      .unwrap()
      .require_full()
      .unwrap_err();
    assert_eq!(
      err.site(),
      &Site::Field {
        name: "id".to_owned(),
        part: FieldSitePart::Type,
      }
    );
    assert_eq!(err.rule(), &Rule::UnsupportedFieldCodec);
  }
  assert!(
    MessageBuilder::new("AltOk", parse_quote!())
      .equivalent(parse_quote!(Target))
      .field(
        "id",
        parse_quote!(),
        parse_quote!(u64),
        1,
        FieldKind::Structured,
      )
      .field(
        "nick",
        parse_quote!(),
        parse_quote!(Option<u16>),
        2,
        FieldKind::Structured,
      )
      .build()
      .unwrap()
      .require_full()
      .is_ok()
  );

  // Generated encoders and retainers carry `#[must_use]`.
  let codecs = MessageBuilder::new("Packet", parse_quote!(pub))
    .field_codecs()
    .field(
      "id",
      parse_quote!(pub),
      parse_quote!(u32),
      1,
      FieldKind::U32,
    )
    .build()
    .unwrap();
  let codecs_tokens = emit_impls(&codecs, &EmitOptions::default())
    .unwrap()
    .to_string();
  assert!(codecs_tokens.matches("# [must_use]").count() >= 3);

  // Getter-generation errors preserve the offending field's site.
  let bad_getter = MessageBuilder::new("Holder", parse_quote!())
    .field(
      "__vitrina_value",
      parse_quote!(),
      parse_quote!(u32),
      1,
      FieldKind::U32,
    )
    .build()
    .unwrap();
  let getter_err = emit_impls(&bad_getter, &EmitOptions::default()).unwrap_err();
  assert_eq!(getter_err.type_name(), "Holder");
  assert_eq!(getter_err.field_name(), Some("__vitrina_value"));
  assert_eq!(
    getter_err.site(),
    &Site::Field {
      name: "__vitrina_value".to_owned(),
      part: FieldSitePart::Name,
    }
  );

  // Defaulted scalar fields emit constant null identifiers instead of match-guard calls.
  let defaulted = MessageBuilder::new("Defaults", parse_quote!())
    .field_with_default(
      "a",
      parse_quote!(),
      parse_quote!(u32),
      1,
      FieldKind::U32,
      parse_quote!(default_a),
    )
    .field_with_default(
      "b",
      parse_quote!(),
      parse_quote!(bool),
      2,
      FieldKind::Bool,
      parse_quote!(default_b),
    )
    .build()
    .unwrap();
  let defaulted_tokens = emit_impls(&defaulted, &EmitOptions::default())
    .unwrap()
    .to_string();
  assert!(defaulted_tokens.contains("const __brina_head_null_0"));
  assert!(defaulted_tokens.contains("const __brina_head_null_1"));
  assert!(!defaulted_tokens.contains("if __brina_identifier =="));
}
