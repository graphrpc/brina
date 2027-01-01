use brina_codegen::{EmitOptions, FieldKind, FieldMarker, MessageBuilder, Shapes, emit_impls};
use proc_macro2::{TokenStream, TokenTree};
use quote::quote;
use syn::{
  Ident, LitInt, Token, Type, Visibility, braced, bracketed,
  parse::{Parse, ParseStream},
  parse_quote,
  spanned::Spanned,
};

fn declaration() -> syn::DeriveInput {
  parse_quote! {
    #[brina(reserved(2))]
    pub struct User {
      #[brina(tag = 4)] pub admin: bool,
      #[brina(tag = 3)] pub name: packvec::Utf8Bytes,
      #[brina(tag = 1)] pub id: u32,
      #[brina(tag = 5)] pub nick: Option<packvec::Utf8Bytes>,
    }
  }
}

fn builder() -> MessageBuilder {
  MessageBuilder::new("User", parse_quote!(pub))
    .field(
      "nick",
      parse_quote!(pub),
      parse_quote!(Option<packvec::Utf8Bytes>),
      5,
      FieldKind::OptionalText,
    )
    .field(
      "id",
      parse_quote!(pub),
      parse_quote!(u32),
      1,
      FieldKind::U32,
    )
    .field(
      "admin",
      parse_quote!(pub),
      parse_quote!(bool),
      4,
      FieldKind::Bool,
    )
    .field(
      "name",
      parse_quote!(pub),
      parse_quote!(packvec::Utf8Bytes),
      3,
      FieldKind::Text,
    )
    .reserve(2)
}

struct SelectorRow {
  field: Ident,
  want: Ident,
  set: Ident,
  ty: Type,
  variant: Ident,
  rank: u32,
}
struct SelectorSyntax {
  selector: Ident,
  index: Ident,
  rows: Vec<SelectorRow>,
}

impl Parse for SelectorSyntax {
  fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
    let _ = input.call(syn::Attribute::parse_outer)?;
    let tagged: Ident = input.parse()?;
    if tagged != "tagged" {
      return Err(syn::Error::new(tagged.span(), "expected tagged selector"));
    }
    let _: Visibility = input.parse()?;
    let selector = input.parse()?;
    let generics;
    bracketed!(generics in input);
    if !generics.is_empty() {
      return Err(generics.error("unexpected selector generics"));
    }
    let index = input.parse()?;
    let _: LitInt = input.parse()?;
    let body;
    braced!(body in input);
    let mut rows = Vec::new();
    while !body.is_empty() {
      let field = body.parse()?;
      let want = body.parse()?;
      let set = body.parse()?;
      let _: Token![:] = body.parse()?;
      let ty = body.parse()?;
      let _: Token![=] = body.parse()?;
      let variant = body.parse()?;
      let rank: LitInt = body.parse()?;
      let _: Token![,] = body.parse()?;
      rows.push(SelectorRow {
        field,
        want,
        set,
        ty,
        variant,
        rank: rank.base10_parse()?,
      });
    }
    Ok(Self {
      selector,
      index,
      rows,
    })
  }
}

fn selector(tokens: TokenStream) -> SelectorSyntax {
  let file: syn::File = syn::parse2(tokens).unwrap();
  let item = file
    .items
    .into_iter()
    .find_map(|item| match item {
      syn::Item::Macro(item)
        if item
          .mac
          .path
          .segments
          .last()
          .is_some_and(|s| s.ident == "message_selector") =>
      {
        Some(item)
      }
      _ => None,
    })
    .expect("selector macro");
  syn::parse2(item.mac.tokens).unwrap()
}

fn contains_ident(tokens: TokenStream, expected: &str) -> bool {
  tokens.into_iter().any(|token| match token {
    TokenTree::Ident(ident) => ident == expected,
    TokenTree::Group(group) => contains_ident(group.stream(), expected),
    _ => false,
  })
}

#[test]
fn producers_agree_on_fields_names_and_output() {
  let syntax = brina_grammar::parse(&declaration()).unwrap();
  let built = builder().build().unwrap();
  let public: Visibility = parse_quote!(pub);
  assert_eq!(syntax.visibility(), &public);
  assert_eq!(syntax.tags(), [1, 2, 3, 4, 5]);
  assert_eq!(
    syntax.fields().iter().map(|f| f.rank()).collect::<Vec<_>>(),
    [0, 2, 3, 4]
  );
  assert_eq!(
    syntax
      .fields()
      .iter()
      .map(|f| f.marker())
      .collect::<Vec<_>>(),
    [
      FieldMarker::U32,
      FieldMarker::Text,
      FieldMarker::Bool,
      FieldMarker::NullableText
    ]
  );
  assert_eq!(
    syntax
      .fields()
      .iter()
      .map(|f| f.nullable())
      .collect::<Vec<_>>(),
    [false, false, false, true]
  );
  assert!(syntax.fields().iter().all(|f| f.default().is_none()));
  assert_eq!(syntax.selector_bytes(), 1);
  assert_eq!(syntax.reader_words(), 1);
  let options = EmitOptions::default();
  let from_syntax = emit_impls(&syntax, &options).unwrap();
  let from_builder = emit_impls(&built, &options).unwrap();
  assert_eq!(from_syntax.to_string(), from_builder.to_string());

  let emitted = selector(from_syntax.clone());
  assert_eq!(Some(&emitted.selector), syntax.selector_name());
  assert_eq!(Some(&emitted.index), syntax.index_name());
  assert_eq!(emitted.selector, "UserSelector");
  assert_eq!(emitted.index, "UserIndex");
  assert_eq!(emitted.rows.len(), syntax.fields().len());
  let expected_names = [
    ("id", "want_id", "set_id", "Id"),
    ("name", "want_name", "set_name", "Name"),
    ("admin", "want_admin", "set_admin", "Admin"),
    ("nick", "want_nick", "set_nick", "Nick"),
  ];
  let expected_types: Vec<Type> = vec![
    parse_quote!(<u32 as ::brina_proto::shape::Selectable>::Selector),
    parse_quote!(<packvec::Utf8Bytes as ::brina_proto::shape::Selectable>::Selector),
    parse_quote!(<bool as ::brina_proto::shape::Selectable>::Selector),
    parse_quote!(<Option<packvec::Utf8Bytes> as ::brina_proto::shape::Selectable>::Selector),
  ];
  let expected_field_types: Vec<Type> = vec![
    parse_quote!(u32),
    parse_quote!(packvec::Utf8Bytes),
    parse_quote!(bool),
    parse_quote!(Option<packvec::Utf8Bytes>),
  ];
  for ((((row, field), names), expected_type), field_type) in emitted
    .rows
    .iter()
    .zip(syntax.fields())
    .zip(expected_names)
    .zip(expected_types)
    .zip(expected_field_types)
  {
    assert_eq!(
      (
        row.field.to_string(),
        row.want.to_string(),
        row.set.to_string(),
        row.variant.to_string()
      ),
      (
        names.0.to_owned(),
        names.1.to_owned(),
        names.2.to_owned(),
        names.3.to_owned()
      )
    );
    assert_eq!(&row.field, field.ident());
    assert_eq!(field.visibility(), &public);
    assert_eq!(field.rust_type(), &field_type);
    assert_eq!(
      (
        Some(&row.want),
        Some(&row.set),
        Some(&row.variant),
        row.rank
      ),
      (
        field.want_name(),
        field.set_name(),
        field.index_variant(),
        field.rank()
      )
    );
    assert_eq!(row.ty, expected_type);
    assert_eq!(Some(row.ty.clone()), field.selector_type(&options));
  }
  assert_eq!(syntax.flavors().len(), 1);
  let flavor = &syntax.flavors()[0];
  assert_eq!(flavor.name(), "brina");
  assert_eq!(flavor.owned_shape_name(), Some(syntax.ident()));
  assert!(contains_ident(
    from_syntax.clone(),
    &syntax.ident().to_string()
  ));
  assert!(
    flavor.partial_shape_name().is_some()
      && flavor.borrowed_shape_name().is_some()
      && flavor.partial_borrowed_shape_name().is_some()
  );
  assert!(
    flavor.encoder_name().is_none()
      && flavor.partial_encoder_name().is_none()
      && flavor.decoder_name().is_none()
      && flavor.partial_decoder_name().is_none()
  );
  assert_eq!(flavor.fields().len(), syntax.fields().len());
  for (names, field) in flavor.fields().iter().zip(syntax.fields()) {
    assert_eq!(names.ident(), field.ident());
    assert!(contains_ident(
      from_syntax.clone(),
      &names.ident().to_string()
    ));
    assert!(
      names.encode_name().is_none()
        && names.fetch_name().is_none()
        && names.decoder_variant().is_none()
    );
    assert!(field.retain_name().is_some());
    for prefix in ["encode_", "fetch_"] {
      assert!(!contains_ident(
        from_syntax.clone(),
        &format!("{prefix}{}", field.ident())
      ));
    }
  }
  for absent in [
    "UserEncoder",
    "PartialUserEncoder",
    "UserDecoder",
    "PartialUserDecoder",
  ] {
    assert!(
      !contains_ident(from_syntax.clone(), absent),
      "unexpected emitted name {absent}"
    );
  }
}

#[test]
fn canonical_user_has_the_same_plan_from_both_makers() {
  let input: syn::DeriveInput = parse_quote! {
    pub struct User {
      #[brina(tag = 1)] pub id: u32,
      #[brina(tag = 2)] pub name: packvec::Utf8Bytes,
      #[brina(tag = 3)] pub nick: Option<packvec::Utf8Bytes>,
      #[brina(tag = 4)] pub admin: bool,
    }
  };
  let syntax = brina_grammar::parse(&input).unwrap();
  let built = MessageBuilder::new("User", parse_quote!(pub))
    .field(
      "id",
      parse_quote!(pub),
      parse_quote!(u32),
      1,
      FieldKind::U32,
    )
    .field(
      "name",
      parse_quote!(pub),
      parse_quote!(packvec::Utf8Bytes),
      2,
      FieldKind::Text,
    )
    .field(
      "nick",
      parse_quote!(pub),
      parse_quote!(Option<packvec::Utf8Bytes>),
      3,
      FieldKind::OptionalText,
    )
    .field(
      "admin",
      parse_quote!(pub),
      parse_quote!(bool),
      4,
      FieldKind::Bool,
    )
    .build()
    .unwrap();
  assert_eq!(syntax.tags(), [1, 2, 3, 4]);
  assert_eq!(
    syntax
      .fields()
      .iter()
      .map(|field| field.rank())
      .collect::<Vec<_>>(),
    [0, 1, 2, 3]
  );
  assert_eq!(
    emit_impls(&syntax, &EmitOptions::default())
      .unwrap()
      .to_string(),
    emit_impls(&built, &EmitOptions::default())
      .unwrap()
      .to_string()
  );
}

#[test]
fn eager_shapes_agree_across_both_makers() {
  for (shape, words) in [
    (Shapes::whole(false), "owned"),
    (Shapes::whole(true), "owned, borrowed"),
    (
      Shapes::try_new(true, false, true, false).unwrap(),
      "owned, partial",
    ),
    (
      Shapes::try_new(true, true, true, true).unwrap(),
      "owned, borrowed, partial, partial_borrowed",
    ),
  ] {
    let source = format!(
      "#[brina(shapes({words}))] struct User {{ #[brina(tag=1)] id:u32, #[brina(tag=2)] name:packvec::Utf8Bytes, #[brina(tag=3)] nick:Option<packvec::Utf8Bytes>, #[brina(tag=4)] admin:bool }}"
    );
    let input: syn::DeriveInput = syn::parse_str(&source).unwrap();
    let syntax = brina_grammar::parse(&input).unwrap();
    let built = MessageBuilder::new("User", Visibility::Inherited)
      .field(
        "id",
        Visibility::Inherited,
        parse_quote!(u32),
        1,
        FieldKind::U32,
      )
      .field(
        "name",
        Visibility::Inherited,
        parse_quote!(packvec::Utf8Bytes),
        2,
        FieldKind::Text,
      )
      .field(
        "nick",
        Visibility::Inherited,
        parse_quote!(Option<packvec::Utf8Bytes>),
        3,
        FieldKind::OptionalText,
      )
      .field(
        "admin",
        Visibility::Inherited,
        parse_quote!(bool),
        4,
        FieldKind::Bool,
      )
      .shapes(shape)
      .build()
      .unwrap();
    assert_eq!(
      emit_impls(&syntax, &EmitOptions::default())
        .unwrap()
        .to_string(),
      emit_impls(&built, &EmitOptions::default())
        .unwrap()
        .to_string(),
      "{words}"
    );
  }
}

#[test]
fn runtime_path_is_an_explicit_emitter_option() {
  let tokens = quote! {
    #[brina(crate = renamed_runtime)]
    struct User { #[brina(tag = 1)] id: u32 }
  };
  let declaration: syn::DeriveInput = syn::parse2(tokens).unwrap();
  let plan = brina_grammar::parse(&declaration).unwrap();
  let path: syn::Path = parse_quote!(renamed_runtime);
  assert_eq!(plan.runtime_path_hint(), Some(&path));
  let emitted = emit_impls(&plan, &EmitOptions::new(path)).unwrap();
  assert!(contains_ident(emitted.clone(), "renamed_runtime"));
  assert!(!contains_ident(emitted.clone(), "brina_proto"));
  assert_eq!(
    brina_codegen::emit(&plan, &EmitOptions::for_plan(&plan))
      .unwrap()
      .to_string(),
    emitted.to_string()
  );
}

#[test]
fn both_makers_refuse_invalid_messages() {
  let cases: Vec<(&str, syn::DeriveInput, MessageBuilder, &str, &str)> = vec![
    (
      "unsupported type",
      parse_quote!(
        struct User {
          #[brina(tag = 1)]
          id: u64,
        }
      ),
      MessageBuilder::new("User", parse_quote!()).field(
        "id",
        parse_quote!(),
        parse_quote!(u64),
        1,
        FieldKind::U32,
      ),
      "id",
      "type",
    ),
    (
      "tag range",
      parse_quote!(
        struct User {
          #[brina(tag = 0)]
          id: u32,
        }
      ),
      MessageBuilder::new("User", parse_quote!()).field(
        "id",
        parse_quote!(),
        parse_quote!(u32),
        0,
        FieldKind::U32,
      ),
      "id",
      "range",
    ),
    (
      "duplicate tag",
      parse_quote!(
        struct User {
          #[brina(tag = 1)]
          id: u32,
          #[brina(tag = 1)]
          other: bool,
        }
      ),
      MessageBuilder::new("User", parse_quote!())
        .field("id", parse_quote!(), parse_quote!(u32), 1, FieldKind::U32)
        .field(
          "other",
          parse_quote!(),
          parse_quote!(bool),
          1,
          FieldKind::Bool,
        ),
      "other",
      "already used",
    ),
    (
      "reserved tag",
      parse_quote!(
        #[brina(reserved(1))]
        struct User {
          #[brina(tag = 1)]
          id: u32,
        }
      ),
      MessageBuilder::new("User", parse_quote!())
        .reserve(1)
        .field("id", parse_quote!(), parse_quote!(u32), 1, FieldKind::U32),
      "id",
      "reserved",
    ),
    (
      "duplicate field",
      parse_quote!(
        struct User {
          #[brina(tag = 1)]
          id: u32,
          #[brina(tag = 2)]
          id: bool,
        }
      ),
      MessageBuilder::new("User", parse_quote!())
        .field("id", parse_quote!(), parse_quote!(u32), 1, FieldKind::U32)
        .field("id", parse_quote!(), parse_quote!(bool), 2, FieldKind::Bool),
      "id",
      "field name is repeated",
    ),
    (
      "index collision",
      parse_quote!(
        struct User {
          #[brina(tag = 1)]
          field: u32,
          #[brina(tag = 2)]
          __field: bool,
        }
      ),
      MessageBuilder::new("User", parse_quote!())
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
        ),
      "__field",
      "index variant",
    ),
  ];
  for (label, input, builder, field, reason) in cases {
    let error = builder.build().expect_err(label);
    assert_eq!(
      (error.type_name(), error.field_name()),
      ("User", Some(field)),
      "{label}"
    );
    assert!(error.message().contains(reason), "{label}: {error}");
    assert!(
      brina_grammar::parse(&input).map_or(true, |plan| plan.require_full().is_err()),
      "derive input accepted {label}"
    );
  }
}

#[test]
fn derive_refusals_keep_source_spans() {
  let declaration: syn::DeriveInput =
    syn::parse_str("struct User {\n  #[brina(tag = 1)] id: u64,\n}").unwrap();
  let syn::Data::Struct(data) = &declaration.data else {
    unreachable!()
  };
  let expected = data.fields.iter().next().unwrap().ty.span().start();
  let (plan, spans) = brina_grammar::parse_with_spans(&declaration).unwrap();
  let error = spans.error(plan.require_full().unwrap_err());
  assert_eq!(error.span().start(), expected);
  assert!(error.to_string().contains("field form"));

  let declaration: syn::DeriveInput = syn::parse_str(
    "struct User {\n  #[brina(tag = 1)] field: u32,\n  #[brina(tag = 2)] __field: bool,\n}",
  )
  .unwrap();
  let syn::Data::Struct(data) = &declaration.data else {
    unreachable!()
  };
  let expected = data.fields.iter().nth(1).unwrap().ident.span().start();
  let error = brina_grammar::parse(&declaration).unwrap_err();
  assert_eq!(error.span().start(), expected);
  assert!(error.to_string().contains("index variant"));
  let declaration: syn::DeriveInput = parse_quote!(
    #[brina(field_codecs)]
    struct User {
      #[brina(tag = 1)]
      id: u32,
    }
  );
  assert!(brina_grammar::parse(&declaration).unwrap().field_codecs());
  let declaration: syn::DeriveInput = parse_quote!(
    struct User {
      #[brina(tag = 1, default = initial)]
      id: u32,
    }
  );
  assert!(
    brina_grammar::parse(&declaration)
      .unwrap()
      .require_full()
      .is_ok()
  );
  let declaration: syn::DeriveInput = parse_quote!(
    struct Empty {}
  );
  assert!(
    brina_grammar::parse(&declaration)
      .unwrap()
      .require_full()
      .is_err()
  );
  let declaration: syn::DeriveInput = parse_quote!(
    #[brina(flavors(brina, json))]
    struct User {
      #[brina(tag = 1)]
      id: u32,
    }
  );
  assert!(
    brina_grammar::parse(&declaration)
      .unwrap_err()
      .to_string()
      .contains("not yet supported")
  );
}

fn collect_inherent_methods(items: &[syn::Item], target: &str) -> Vec<(String, Vec<String>)> {
  let mut methods = Vec::new();
  for item in items {
    match item {
      syn::Item::Impl(item_impl) if item_impl.trait_.is_none() => {
        if let syn::Type::Path(path) = &*item_impl.self_ty
          && path
            .path
            .segments
            .last()
            .is_some_and(|segment| segment.ident == target)
        {
          for impl_item in &item_impl.items {
            if let syn::ImplItem::Fn(func) = impl_item
              && matches!(func.vis, syn::Visibility::Public(_))
            {
              methods.push((func.sig.ident.to_string(), doc_strings(&func.attrs)));
            }
          }
        }
      }
      syn::Item::Const(item_const) => {
        if let syn::Expr::Block(block) = &*item_const.expr {
          let nested: Vec<syn::Item> = block
            .block
            .stmts
            .iter()
            .filter_map(|stmt| match stmt {
              syn::Stmt::Item(item) => Some(item.clone()),
              _ => None,
            })
            .collect();
          methods.extend(collect_inherent_methods(&nested, target));
        }
      }
      _ => {}
    }
  }
  methods
}

fn doc_strings(attrs: &[syn::Attribute]) -> Vec<String> {
  attrs
    .iter()
    .filter(|attr| attr.path().is_ident("doc"))
    .filter_map(|attr| match &attr.meta {
      syn::Meta::NameValue(nv) => match &nv.value {
        syn::Expr::Lit(syn::ExprLit {
          lit: syn::Lit::Str(lit),
          ..
        }) => Some(lit.value().trim().to_owned()),
        _ => None,
      },
      _ => None,
    })
    .collect()
}

#[test]
fn reported_borrowed_accessor_names_match_emitted_methods() {
  let input: syn::DeriveInput = parse_quote! {
    pub struct Raws {
      #[brina(tag = 1)]
      pub id: u32,
      #[brina(tag = 2)]
      pub r#type: u32,
      #[brina(tag = 3)]
      pub r#match: packvec::Utf8Bytes,
      #[brina(tag = 4)]
      pub r#fn: Option<packvec::Utf8Bytes>,
    }
  };
  let plan = brina_grammar::parse(&input).unwrap();
  let emitted = emit_impls(&plan, &EmitOptions::default()).unwrap();
  let file: syn::File = syn::parse2(emitted).unwrap();
  let loan_methods: Vec<String> = collect_inherent_methods(&file.items, "RawsRef")
    .into_iter()
    .map(|(name, _)| name)
    .collect();
  let partial_methods: Vec<String> = collect_inherent_methods(&file.items, "PartialRawsRef")
    .into_iter()
    .map(|(name, _)| name)
    .collect();

  let flavor = &plan.flavors()[0];
  for field in flavor.fields() {
    let borrowed = field.borrowed_accessor_name().unwrap().to_string();
    let partial = field.partial_borrowed_accessor_name().unwrap().to_string();
    assert!(
      loan_methods.contains(&borrowed),
      "expected {borrowed} among RawsRef methods: {loan_methods:?}"
    );
    assert!(
      partial_methods.contains(&partial),
      "expected {partial} among PartialRawsRef methods: {partial_methods:?}"
    );
  }
  assert!(loan_methods.contains(&"r#type".to_owned()));
  assert!(!loan_methods.contains(&"type_".to_owned()));
  assert!(partial_methods.contains(&"r#type".to_owned()));
  assert!(!partial_methods.contains(&"type_".to_owned()));
}

#[test]
fn field_docs_precede_generated_summaries() {
  let input: syn::DeriveInput = parse_quote! {
    #[brina(field_codecs)]
    pub struct Documented {
      /// User identifier.
      #[brina(tag = 1)]
      pub id: u32,
    }
  };
  let plan = brina_grammar::parse(&input).unwrap();
  let emitted = emit_impls(&plan, &EmitOptions::default()).unwrap();
  let file: syn::File = syn::parse2(emitted).unwrap();

  let partial_struct = file
    .items
    .iter()
    .find_map(|item| match item {
      syn::Item::Struct(s) if s.ident == "PartialDocumented" => Some(s),
      _ => None,
    })
    .expect("PartialDocumented");
  let id_field = partial_struct.fields.iter().next().unwrap();
  let id_docs = doc_strings(&id_field.attrs);
  assert_eq!(
    id_docs.first().map(String::as_str),
    Some("User identifier.")
  );
  assert!(id_docs.len() >= 3 && !id_docs.last().unwrap().is_empty());

  for (ty_name, method_name) in [
    ("DocumentedRef", "id"),
    ("PartialDocumentedRef", "id"),
    ("DocumentedEncoder", "encode_id"),
    ("DocumentedEncoder", "fetch_id"),
    ("PartialDocumentedEncoder", "encode_id"),
    ("DocumentedSelector", "retain_id"),
  ] {
    let methods = collect_inherent_methods(&file.items, ty_name);
    let (_, docs) = methods
      .iter()
      .find(|(name, _)| name == method_name)
      .unwrap_or_else(|| panic!("missing {ty_name}::{method_name}"));
    assert_eq!(
      docs.first().map(String::as_str),
      Some("User identifier."),
      "{ty_name}::{method_name} docs: {docs:?}"
    );
    assert!(
      docs.len() >= 3 && !docs.last().unwrap().is_empty(),
      "{ty_name}::{method_name} missing generated summary: {docs:?}"
    );
  }
}

#[test]
fn every_emitted_type_name_is_in_generated_names() {
  use brina_grammar::{ItemKind, Named, generated_names, name_clash};

  let cases = [
    (
      Named::new(ItemKind::Message, "User"),
      parse_quote! {
        #[brina(field_codecs)]
        pub struct User {
          #[brina(tag = 1)]
          pub id: u32,
          #[brina(tag = 2)]
          pub name: packvec::Utf8Bytes,
        }
      },
    ),
    (
      Named::new(ItemKind::Message, "WholeLoan"),
      parse_quote! {
        #[brina(shapes(owned, borrowed), field_codecs)]
        pub struct WholeLoan {
          #[brina(tag = 1)]
          pub id: u32,
        }
      },
    ),
    (
      Named::new(ItemKind::Message, "Event").borrowing(),
      parse_quote! {
        pub struct Event<'a> {
          #[brina(tag = 1)]
          pub text: &'a str,
        }
      },
    ),
  ];

  for (named, input) in cases {
    let plan = brina_grammar::parse(&input).unwrap();
    let emitted = emit_impls(&plan, &EmitOptions::default()).unwrap();
    let file: syn::File = syn::parse2(emitted).unwrap();
    let allowed = generated_names(named);
    let mut emitted_names = Vec::new();
    for item in &file.items {
      match item {
        syn::Item::Struct(s) => emitted_names.push(s.ident.to_string()),
        syn::Item::Enum(e) => emitted_names.push(e.ident.to_string()),
        syn::Item::Macro(m)
          if m
            .mac
            .path
            .segments
            .last()
            .is_some_and(|s| s.ident == "message_selector") =>
        {
          let parsed: SelectorSyntax = syn::parse2(m.mac.tokens.clone()).unwrap();
          emitted_names.push(parsed.selector.to_string());
          emitted_names.push(parsed.index.to_string());
        }
        _ => {}
      }
    }
    assert!(
      !emitted_names.is_empty(),
      "expected generated types for {}",
      named.name()
    );
    for name in emitted_names {
      assert!(
        allowed.contains(&name),
        "emitted type `{name}` missing from generated_names({named:?}): {allowed:?}"
      );
    }
  }

  for clash_name in [
    "UserRetain",
    "UserDecoder",
    "UserField",
    "PartialUserEncoder",
    "PartialUserDecoder",
    "PartialUserField",
  ] {
    let clash = name_clash([
      Named::new(ItemKind::Message, "User"),
      Named::new(ItemKind::Message, clash_name),
    ]);
    assert!(clash.is_some(), "expected name clash for {clash_name}");
  }
}

#[test]
fn option_refusals_point_at_the_option_word_and_name_it() {
  let cases = [
    (
      "#[brina(id = 7)]\nstruct A { #[brina(tag = 1)] x: u32 }",
      "7",
      "id",
    ),
    (
      "#[brina(keep_source)]\nstruct A { #[brina(tag = 1)] x: u32 }",
      "keep_source",
      "keep_source",
    ),
    (
      "#[brina(lazy)]\nstruct A { #[brina(tag = 1)] x: u32 }",
      "lazy",
      "lazy",
    ),
    (
      "#[brina(unknown_inline = 24)]\nstruct A { #[brina(tag = 1)] x: u32 }",
      "24",
      "unknown_inline",
    ),
    (
      "#[brina(shapes(owned, borrowed, partial))]\nstruct A { #[brina(tag = 1)] x: u32 }",
      "shapes",
      "shapes",
    ),
    (
      "#[brina(allocator)]\nstruct A { #[brina(tag = 1)] x: String }",
      "allocator",
      "allocator",
    ),
    (
      "struct A {\n  #[brina(tag = 1)] x: u32,\n  #[brina(skip)] y: u32,\n}",
      "skip",
      "skip",
    ),
    (
      "struct A<T> { #[brina(tag = 1)] x: u32, #[brina(tag = 2)] y: T }",
      "T",
      "generics",
    ),
    (
      "struct A where (): Copy { #[brina(tag = 1)] x: u32 }",
      "where",
      "generics",
    ),
    (
      "#[brina(flavors(json))]\nstruct A { #[brina(tag = 1)] x: u32 }",
      "flavors",
      "flavors",
    ),
    (
      "struct A { #[brina(tag = 1, wire = fixed32)] x: u32 }",
      "wire",
      "wire",
    ),
    (
      "struct A { #[brina(tag = 1, as = Proxy)] x: u32 }",
      "as",
      "as",
    ),
    (
      "#[brina(equivalent = Target, field_codecs)]\nstruct A { #[brina(tag = 1)] x: u32 }",
      "field_codecs",
      "field_codecs",
    ),
    (
      "struct A { #[brina(tag = 1, default = zero, wire = varint)] n: u32 }",
      "wire",
      "wire",
    ),
    (
      "struct A { #[brina(tag = 1, list)] items: Vec<u32> }",
      "list",
      "list",
    ),
    (
      "struct A { #[brina(tag = 1, set)] items: BTreeSet<u32> }",
      "set",
      "set",
    ),
    (
      "struct A { #[brina(tag = 1, map)] items: BTreeMap<u32, u32> }",
      "map",
      "map",
    ),
    (
      "struct A { #[brina(tag = 1, nullable)] items: Option<Vec<u32>> }",
      "nullable",
      "nullable",
    ),
  ];

  for (src, needle, expected_word) in cases {
    let input: syn::DeriveInput = syn::parse_str(src).unwrap();
    let error = match brina_grammar::parse_with_spans(&input) {
      Err(err) => err,
      Ok((plan, spans)) => {
        spans.error(brina_codegen::emit(&plan, &EmitOptions::default()).expect_err(src))
      }
    };
    let message = error.to_string();
    assert!(
      message.contains(expected_word),
      "expected `{expected_word}` in `{message}` for:\n{src}"
    );
    let offset = src.find(needle).expect("needle in src");
    let line = src[..offset].bytes().filter(|&b| b == b'\n').count() + 1;
    let column = offset - src[..offset].rfind('\n').map_or(0, |i| i + 1);
    let start = error.span().start();
    assert_eq!(
      (start.line, start.column),
      (line, column),
      "wrong caret for `{expected_word}` in `{message}`:\n{src}"
    );
  }
}

#[test]
fn union_needs_and_lazy_are_refused_at_the_word() {
  for (src, needle, word) in [
    (
      "#[brina(allocator, needs(Child))]\nenum U { #[brina(number = 1)] Child(Child) }",
      "needs",
      "needs",
    ),
    (
      "#[brina(lazy)]\nenum U { #[brina(number = 1)] Child(Child) }",
      "lazy",
      "lazy",
    ),
    (
      "#[brina(allocator, needs(Child), lazy)]\nenum U { #[brina(number = 1)] Child(Child) }",
      "needs",
      "needs",
    ),
  ] {
    let input: syn::DeriveInput = syn::parse_str(src).unwrap();
    let error = brina_grammar::parse(&input).expect_err(src);
    let errors: Vec<_> = error.into_iter().collect();
    let first = &errors[0];
    let message = first.to_string();
    assert!(
      message.contains(word),
      "expected `{word}` in `{message}` for:\n{src}"
    );
    let offset = src.find(needle).expect("needle in src");
    let line = src[..offset].bytes().filter(|&b| b == b'\n').count() + 1;
    let column = offset - src[..offset].rfind('\n').map_or(0, |i| i + 1);
    let start = first.span().start();
    assert_eq!(
      (start.line, start.column),
      (line, column),
      "wrong caret for `{word}` in `{message}`:\n{src}"
    );
    if src.contains("needs(Child), lazy") {
      assert_eq!(errors.len(), 2, "expected both `needs` and `lazy` refusals");
      let second = &errors[1];
      assert!(second.to_string().contains("lazy"));
      let lazy_offset = src.find("lazy").unwrap();
      let lazy_line = src[..lazy_offset].bytes().filter(|&b| b == b'\n').count() + 1;
      let lazy_col = lazy_offset - src[..lazy_offset].rfind('\n').map_or(0, |i| i + 1);
      assert_eq!(
        (second.span().start().line, second.span().start().column),
        (lazy_line, lazy_col)
      );
    }
  }
}

#[test]
fn raw_brina_attribute_and_raw_lifetime_lower_into_plan() {
  let deny_src = "#[r#brina(deny_unknown_fields)] struct M { #[brina(tag = 1)] x: u32 }";
  let deny_input: syn::DeriveInput = syn::parse_str(deny_src).unwrap();
  let deny_plan = brina_grammar::parse(&deny_input).unwrap();
  assert!(deny_plan.deny_unknown_fields());

  let text_src = "struct Text<'a> { #[brina(tag = 1)] value: &'r#a str }";
  let text_input: syn::DeriveInput = syn::parse_str(text_src).unwrap();
  let text_plan = brina_grammar::parse(&text_input).unwrap();
  let brina_codegen::PlanItem::Message(msg) = text_plan.item() else {
    panic!("expected message");
  };
  assert!(!msg.unreadable());
  assert_eq!(msg.lent_lifetimes().len(), 1);
}

#[test]
fn unreadable_policy_pointer_sized_alternatives_and_getter_errors_keep_exact_spans() {
  let cases = [
    (
      "#[brina(deny_unknown_fields)]\nstruct Output<'a> { #[brina(tag = 1)] text: &'a mut str }",
      "deny_unknown_fields",
      "deny_unknown_fields",
    ),
    (
      "#[brina(equivalent = Target)]\nstruct Alt { #[brina(tag = 1)] id: ::core::primitive::usize }",
      "::core::primitive::usize",
      "not yet supported",
    ),
    (
      "#[brina(equivalent = Target)]\nstruct Alt { #[brina(tag = 1)] id: isize }",
      "isize",
      "not yet supported",
    ),
    (
      "#[brina(equivalent = Target)]\nstruct Alt { #[brina(tag = 1)] id: Option<usize> }",
      "Option<usize>",
      "not yet supported",
    ),
    (
      "#[brina(equivalent = Target)]\nstruct Alt { #[brina(tag = 1)] id: Option<isize> }",
      "Option<isize>",
      "not yet supported",
    ),
    (
      "struct BadGetter {\n  #[brina(tag = 1)]\n  __vitrina_value: u32,\n}",
      "__vitrina_value",
      "__vitrina_value",
    ),
  ];

  for (src, needle, expected) in cases {
    let input: syn::DeriveInput = syn::parse_str(src).unwrap();
    let error = match brina_grammar::parse_with_spans(&input) {
      Err(err) => err,
      Ok((plan, spans)) => {
        spans.error(brina_codegen::emit(&plan, &EmitOptions::default()).expect_err(src))
      }
    };
    let message = error.to_string();
    assert!(
      message.contains(expected),
      "expected `{expected}` in `{message}` for:\n{src}"
    );
    let offset = src.find(needle).expect("needle in src");
    let line = src[..offset].bytes().filter(|&b| b == b'\n').count() + 1;
    let column = offset - src[..offset].rfind('\n').map_or(0, |i| i + 1);
    let start = error.span().start();
    assert_eq!(
      (start.line, start.column),
      (line, column),
      "wrong caret for `{needle}` in `{message}`:\n{src}"
    );
  }
}
