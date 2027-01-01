#[path = "../../brina-proto/tests/text/flavor.rs"]
mod fixture;

use crate::{
  EmitOptions, FieldKind, FlavorPlan, MessageBuilder, Plan,
  emit::{self, FlavorEmitter},
};
use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use std::rc::Rc;
use syn::ext::IdentExt;

struct TextEmitter {
  reverse: bool,
}

trait TestText: Sized {
  fn read(
    value: &str,
    at: usize,
    cx: &mut brina_proto::context::DecodeCx<'_, fixture::Json>,
  ) -> Result<Self, brina_proto::error::DecodeError>;
}

impl TestText for packvec::Utf8Bytes {
  fn read(
    value: &str,
    at: usize,
    cx: &mut brina_proto::context::DecodeCx<'_, fixture::Json>,
  ) -> Result<Self, brina_proto::error::DecodeError> {
    use brina_proto::error::{DecodeError, DecodeErrorKind};
    cx.budget().charge_elements(value.len(), 1, at)?;
    let allocator = *cx.budget().allocator();
    Self::try_copy_from_str_in(value, allocator)
      .map_err(|_| DecodeError::new(DecodeErrorKind::OutOfMemory, at))
  }
}

impl TestText for String {
  fn read(
    value: &str,
    at: usize,
    cx: &mut brina_proto::context::DecodeCx<'_, fixture::Json>,
  ) -> Result<Self, brina_proto::error::DecodeError> {
    use brina_proto::error::{DecodeError, DecodeErrorKind};
    cx.budget().charge_elements(value.len(), 1, at)?;
    let mut result = String::new();
    result
      .try_reserve_exact(value.len())
      .map_err(|_| DecodeError::new(DecodeErrorKind::OutOfMemory, at))?;
    result.push_str(value);
    Ok(result)
  }
}

impl<T: TestText> TestText for Option<T> {
  fn read(
    value: &str,
    at: usize,
    cx: &mut brina_proto::context::DecodeCx<'_, fixture::Json>,
  ) -> Result<Self, brina_proto::error::DecodeError> {
    T::read(value, at, cx).map(Some)
  }
}

impl FlavorEmitter for TextEmitter {
  fn emit(
    &self,
    plan: &Plan,
    _flavor: &FlavorPlan,
    options: &EmitOptions,
  ) -> Result<TokenStream, crate::PlanError> {
    let runtime = options.runtime();
    let name = plan.ident();
    let mut fields: Vec<_> = plan.fields().iter().collect();
    if self.reverse {
      fields.reverse();
    }
    let fields: Vec<_> = fields.into_iter().enumerate().map(|(i, field)| {
      let ident = field.ident();
      let label = format!("{}\"{}\":", if i == 0 { "" } else { "," }, ident.unraw());
      let value = match field.kind() {
        FieldKind::U32 => quote! {
          <::core::primitive::u32 as #runtime::codec::Encode<fixture::Json, #runtime::marker::ScalarMarker<::core::primitive::u32, fixture::Number>>>::encode(&self.#ident, out, cx)?;
        },
        FieldKind::Bool => quote! { out.push_str(if self.#ident { "1" } else { "0" }); },
        FieldKind::Text => quote! {
          <str as #runtime::codec::Encode<fixture::Json, #runtime::marker::StringMarker>>::encode(self.#ident.as_str(), out, cx)?;
        },
        FieldKind::OptionalText => quote! {
          match self.#ident.as_ref() {
            Some(value) => <str as #runtime::codec::Encode<fixture::Json, #runtime::marker::StringMarker>>::encode(value.as_str(), out, cx)?,
            None => out.push_str("null"),
          }
        },
        _ => panic!("unsupported test-flavor field"),
      };
      quote! { out.push_str(#label); #value }
    }).collect();
    let sink = format_ident!("__TextSink{}", name);
    let shared = plan.fields();
    let slots: Vec<_> = (0..shared.len())
      .map(|i| format_ident!("__slot_{i}"))
      .collect();
    let types: Vec<_> = shared.iter().map(|field| field.rust_type()).collect();
    let keys: Vec<_> = shared
      .iter()
      .enumerate()
      .map(|(i, field)| {
        let key = field.ident().unraw().to_string();
        quote! { #key => Some(#i), }
      })
      .collect();
    let values: Vec<_> = shared.iter().zip(&slots).enumerate().map(|(i, (field, slot))| {
      let ty = field.rust_type();
      let value = match field.kind() {
        FieldKind::U32 => quote! {
          <u32 as #runtime::codec::Decode<'de, fixture::Json, #runtime::marker::ScalarMarker<u32, fixture::Number>>>::decode(r, cx)?
        },
        FieldKind::Bool => quote! {
          match <u32 as #runtime::codec::Decode<'de, fixture::Json, #runtime::marker::ScalarMarker<u32, fixture::Number>>>::decode(r, cx)? {
            0 => false, 1 => true,
            _ => return Err(#runtime::error::DecodeError::new(#runtime::error::DecodeErrorKind::Rejected(#runtime::error::Rejected::new("boolean")), at)),
          }
        },
        FieldKind::Text | FieldKind::OptionalText => quote! {{
          let text = <&str as #runtime::codec::Decode<'de, fixture::Json, #runtime::marker::StringMarker>>::decode(r, cx)?;
          <#ty as TestText>::read(text, at, cx)?
        }},
        _ => panic!("unsupported test-flavor field"),
      };
      quote! {
        Some(#i) => {
          if self.#slot.is_some() && matches!(cx.context().duplicates(), #runtime::context::DuplicateFieldPolicy::Refuse) {
            return Err(#runtime::error::DecodeError::new(#runtime::error::DecodeErrorKind::DuplicateField, self.at));
          }
          self.#slot = Some(#value);
          Ok(())
        }
      }
    }).collect();
    let nulls: Vec<_> = shared.iter().zip(&slots).enumerate().map(|(i, (field, slot))| {
      if field.kind() == FieldKind::OptionalText {
        quote! {
          Some(#i) => {
            if self.#slot.is_some() && matches!(cx.context().duplicates(), #runtime::context::DuplicateFieldPolicy::Refuse) {
              return Err(#runtime::error::DecodeError::new(#runtime::error::DecodeErrorKind::DuplicateField, self.at));
            }
            self.#slot = Some(None); Ok(())
          }
        }
      } else { quote! { Some(#i) => Err(#runtime::error::DecodeError::new(#runtime::error::DecodeErrorKind::UnexpectedNull, self.at)) } }
    }).collect();
    let complete: Vec<_> = shared.iter().zip(&slots).map(|(field, slot)| {
      let ident = field.ident();
      let qualified = format!("{}.{}", name, ident.unraw());
      if field.nullable() { quote!(#ident: sink.#slot.unwrap_or(None)) }
      else { quote!(#ident: sink.#slot.ok_or(#runtime::error::DecodeError::new(#runtime::error::DecodeErrorKind::MissingField(#qualified), at))?) }
    }).collect();
    Ok(quote! {
      impl #runtime::marker::Wire<fixture::Json> for #runtime::marker::ObjectMarker<#name> {
        const WIRE_TYPE: Option<()> = Some(());
      }
      impl #runtime::codec::Encode<fixture::Json, #runtime::marker::ObjectMarker<#name>> for #name {
        fn encoded_len(&self, cx: &mut #runtime::context::SizeCx<'_, fixture::Json>) -> usize {
          let mut output = String::new();
          let mut write = #runtime::context::WriteCx::new(cx.context());
          <Self as #runtime::codec::Encode<fixture::Json, #runtime::marker::ObjectMarker<#name>>>::encode(self, &mut output, &mut write).expect("text writer");
          output.len()
        }
        fn encode(&self, out: &mut String, cx: &mut #runtime::context::WriteCx<'_, fixture::Json>) -> Result<(), #runtime::error::EncodeError> {
          out.push('{');
          #(#fields)*
          out.push('}');
          Ok(())
        }
      }
      #[derive(Default)]
      struct #sink { key: Option<usize>, at: usize, #(#slots: Option<#types>,)* }
      impl<'de> #runtime::codec::Entries<'de, fixture::Json> for #sink {
        fn begin(&mut self, _: Option<usize>, _: usize, _: &mut #runtime::context::DecodeCx<'_, fixture::Json>) -> Result<(), #runtime::error::DecodeError> { Ok(()) }
        fn key(&mut self, r: &mut fixture::Reader<'de>, cx: &mut #runtime::context::DecodeCx<'_, fixture::Json>) -> Result<(), #runtime::error::DecodeError> {
          self.at = <fixture::Json as #runtime::flavor::Flavor>::offset(r);
          let key = <&str as #runtime::codec::Decode<'de, fixture::Json, #runtime::marker::StringMarker>>::decode(r, cx)?;
          self.key = match key { #(#keys)* _ => return Err(#runtime::error::DecodeError::new(#runtime::error::DecodeErrorKind::UnknownField, self.at)), };
          Ok(())
        }
        fn value(&mut self, r: &mut fixture::Reader<'de>, cx: &mut #runtime::context::DecodeCx<'_, fixture::Json>) -> Result<(), #runtime::error::DecodeError> {
          let at = <fixture::Json as #runtime::flavor::Flavor>::offset(r);
          match self.key.take() { #(#values,)* _ => Err(#runtime::error::DecodeError::new(#runtime::error::DecodeErrorKind::UnknownField, self.at)), }
        }
        fn null(&mut self, _: usize, cx: &mut #runtime::context::DecodeCx<'_, fixture::Json>) -> Result<(), #runtime::error::DecodeError> {
          match self.key.take() { #(#nulls,)* _ => Err(#runtime::error::DecodeError::new(#runtime::error::DecodeErrorKind::UnknownField, self.at)), }
        }
      }
      impl<'de> #runtime::codec::Decode<'de, fixture::Json, #runtime::marker::ObjectMarker<#name>> for #name {
        fn decode(r: &mut fixture::Reader<'de>, cx: &mut #runtime::context::DecodeCx<'_, fixture::Json>) -> Result<Self, #runtime::error::DecodeError> {
          let at = <fixture::Json as #runtime::flavor::Flavor>::offset(r);
          let mut sink = #sink::default();
          <fixture::Json as #runtime::flavor::Flavor>::read_map::<#runtime::marker::StringMarker, #runtime::marker::StringMarker, _, _>(r, &mut sink, cx)?;
          Ok(#name { #(#complete,)* })
        }
      }
    })
  }
}

fn plan() -> Plan {
  let mut plan = MessageBuilder::new("User", syn::Visibility::Inherited)
    .field(
      "id",
      syn::Visibility::Inherited,
      syn::parse_quote!(u32),
      1,
      FieldKind::U32,
    )
    .field(
      "name",
      syn::Visibility::Inherited,
      syn::parse_quote!(packvec::Utf8Bytes),
      2,
      FieldKind::Text,
    )
    .field(
      "nick",
      syn::Visibility::Inherited,
      syn::parse_quote!(Option<packvec::Utf8Bytes>),
      3,
      FieldKind::OptionalText,
    )
    .field(
      "admin",
      syn::Visibility::Inherited,
      syn::parse_quote!(bool),
      4,
      FieldKind::Bool,
    )
    .build()
    .unwrap();
  let extra = FlavorPlan::new_test(
    "test",
    Some(plan.ident().clone()),
    plan.fields(),
    Rc::new(TextEmitter { reverse: true }),
  );
  plan.push_test_flavor(extra);
  plan
}

pub(crate) fn pretty(tokens: &TokenStream) -> String {
  let file: syn::File = syn::parse2(tokens.clone()).expect("the emitted tokens parse as a file");
  prettyplease::unparse(&file)
}

#[derive(Debug, Clone, PartialEq)]
struct User {
  id: u32,
  name: packvec::Utf8Bytes,
  nick: Option<packvec::Utf8Bytes>,
  admin: bool,
}

include!("../tests/golden/dual_user.rs");

#[test]
fn dual_flavor_user_codec_and_names() {
  use brina_proto::{
    codec::{Decode, Encode},
    context::{Common, DecodeCx, SizeCx, WriteCx},
    flavor::Flavor,
    marker::ObjectMarker,
    selector::Want,
    sheer::{self, Context},
  };
  let plan = plan();
  assert_eq!(plan.flavors().len(), 2);
  let user = User {
    id: 300,
    name: "Ada".into(),
    nick: Some("bee".into()),
    admin: true,
  };
  let sheer = sheer::to_vec(&user, &Context::default()).unwrap();
  assert_eq!(sheer, b"\x08\xac\x02\x12\x03Ada\x1a\x03bee\x20\x01");
  assert_eq!(
    sheer::decode::<User>(&sheer, &Context::default()).unwrap(),
    user
  );
  let loan: UserRef<'_> = sheer::decode(&sheer, &Context::default()).unwrap();
  assert_eq!(
    (loan.id(), loan.name(), loan.nick(), loan.admin()),
    (300, "Ada", Some("bee"), true)
  );
  let all = UserSelector::ALL;
  let partial: PartialUser = sheer::partial_decode(&sheer, &all, &Context::default()).unwrap();
  assert_eq!(
    (
      partial.id,
      partial.name.as_deref(),
      partial.nick.as_deref(),
      partial.admin
    ),
    (Some(300), Some("Ada"), Some("bee"), Some(true))
  );
  let partial_loan: PartialUserRef<'_> =
    sheer::partial_decode(&sheer, &all, &Context::default()).unwrap();
  assert_eq!(
    (
      partial_loan.id(),
      partial_loan.name(),
      partial_loan.nick(),
      partial_loan.admin()
    ),
    (Some(300), Some("Ada"), Some("bee"), Some(true))
  );
  let context = Common::default();
  let mut text = String::new();
  let mut write = WriteCx::<fixture::Json>::new(&context);
  <User as Encode<fixture::Json, ObjectMarker<User>>>::encode(&user, &mut text, &mut write)
    .unwrap();
  assert_eq!(text, r#"{"admin":1,"nick":"bee","name":"Ada","id":300}"#);
  assert_eq!(
    <User as Encode<fixture::Json, ObjectMarker<User>>>::encoded_len(
      &user,
      &mut SizeCx::new(&context)
    ),
    text.len()
  );
  let mut reader = fixture::Json::reader(text.as_bytes());
  assert_eq!(
    <User as Decode<'_, fixture::Json, ObjectMarker<User>>>::decode(
      &mut reader,
      &mut DecodeCx::new(&context)
    )
    .unwrap(),
    user
  );
  let without_nick = User {
    nick: None,
    ..user.clone()
  };
  let mut text = String::new();
  <User as Encode<fixture::Json, ObjectMarker<User>>>::encode(
    &without_nick,
    &mut text,
    &mut WriteCx::new(&context),
  )
  .unwrap();
  assert_eq!(text, r#"{"admin":1,"nick":null,"name":"Ada","id":300}"#);
  let mut reader = fixture::Json::reader(text.as_bytes());
  assert_eq!(
    <User as Decode<'_, fixture::Json, ObjectMarker<User>>>::decode(
      &mut reader,
      &mut DecodeCx::new(&context)
    )
    .unwrap(),
    without_nick
  );

  assert_eq!(
    plan.selector_name().unwrap().to_string(),
    stringify!(UserSelector)
  );
  assert_eq!(
    plan.index_name().unwrap().to_string(),
    stringify!(UserIndex)
  );
  let names = [
    ("id", "Id", "want_id", "set_id"),
    ("name", "Name", "want_name", "set_name"),
    ("nick", "Nick", "want_nick", "set_nick"),
    ("admin", "Admin", "want_admin", "set_admin"),
  ];
  let indices = [
    UserIndex::Id,
    UserIndex::Name,
    UserIndex::Nick,
    UserIndex::Admin,
  ];
  assert_eq!(indices.len(), plan.fields().len());
  for (field, expected) in plan.fields().iter().zip(names) {
    assert_eq!(
      (
        field.ident().to_string(),
        field.index_variant().unwrap().to_string(),
        field.want_name().unwrap().to_string(),
        field.set_name().unwrap().to_string()
      ),
      (
        expected.0.to_owned(),
        expected.1.to_owned(),
        expected.2.to_owned(),
        expected.3.to_owned()
      )
    );
    assert!(field.retain_name().is_some());
  }
  let mut selector = UserSelector::NONE;
  selector.set_id(()).unwrap();
  selector.set_name(()).unwrap();
  selector.set_nick(()).unwrap();
  selector.set_admin(()).unwrap();
  assert!(matches!(selector.want_id(), Want::All));
  assert!(matches!(selector.want_name(), Want::All));
  assert!(matches!(selector.want_nick(), Want::All));
  assert!(matches!(selector.want_admin(), Want::All));
  let brina = &plan.flavors()[0];
  assert_eq!(
    brina.owned_shape_name().unwrap().to_string(),
    stringify!(User)
  );
  assert_eq!(
    brina.partial_shape_name().unwrap().to_string(),
    stringify!(PartialUser)
  );
  assert_eq!(
    brina.borrowed_shape_name().unwrap().to_string(),
    stringify!(UserRef)
  );
  assert_eq!(
    brina.partial_borrowed_shape_name().unwrap().to_string(),
    stringify!(PartialUserRef)
  );
  assert!(brina.encoder_name().is_none() && brina.decoder_name().is_none());
  for field in brina.fields() {
    assert!(
      field.encode_name().is_none()
        && field.fetch_name().is_none()
        && field.decoder_variant().is_none()
    );
  }
  let text_flavor = &plan.flavors()[1];
  assert_eq!(
    text_flavor.owned_shape_name().unwrap().to_string(),
    stringify!(User)
  );
  assert!(
    text_flavor.partial_shape_name().is_none()
      && text_flavor.borrowed_shape_name().is_none()
      && text_flavor.partial_borrowed_shape_name().is_none()
  );
  let tokens = emit::emit_impls(&plan, &EmitOptions::default()).unwrap();
  let golden = include_str!("../tests/golden/dual_user.rs");
  let source = pretty(&tokens);
  assert_eq!(source, golden.replace("\r\n", "\n"));
  let parsed = syn::parse_file(&source).unwrap();
  assert_eq!(parsed.items.iter().filter(|item| matches!(item, syn::Item::Macro(m) if m.mac.path.segments.last().is_some_and(|s| crate::same_name(&s.ident, "message_selector")))).count(), 1);
}

mod direct_declarations {
  include!("../tests/golden/direct_declarations.rs");
}

#[test]
fn direct_declarations_compile_and_round_trip() {
  use crate::{EnumBuilder, EnumRepr, FieldDraft, Shapes};
  use brina_proto::{
    enumeration::Enum,
    sheer::{Context, decode, to_vec},
  };

  let color = EnumBuilder::new("Color", syn::parse_quote!(pub), EnumRepr::U8)
    .variant("Red", 1)
    .build()
    .unwrap();
  let gen_msg = MessageBuilder::new("gen", syn::parse_quote!(pub))
    .shapes(Shapes::whole(false))
    .field(
      "gen",
      syn::parse_quote!(pub),
      syn::parse_quote!(u32),
      1,
      FieldKind::U32,
    )
    .build()
    .unwrap();
  let gen_enum = EnumBuilder::new("gen", syn::parse_quote!(pub), EnumRepr::U8)
    .variant("gen", 1)
    .build()
    .unwrap();
  let documented = MessageBuilder::new("Documented", syn::parse_quote!(pub))
    .shapes(Shapes::whole(false))
    .push(
      FieldDraft::new(
        syn::parse_quote!(id),
        syn::parse_quote!(pub),
        syn::parse_quote!(u32),
        1,
        FieldKind::U32,
      )
      .with_docs(vec!["Identifier.".to_owned()]),
    )
    .field(
      "fallback_doc",
      syn::parse_quote!(pub),
      syn::parse_quote!(u32),
      2,
      FieldKind::U32,
    )
    .build()
    .unwrap();
  let private_child = MessageBuilder::new("Child", syn::parse_quote!())
    .shapes(Shapes::try_new(true, false, true, false).unwrap())
    .field(
      "id",
      syn::parse_quote!(),
      syn::parse_quote!(u32),
      1,
      FieldKind::U32,
    )
    .build()
    .unwrap();
  let public_parent = MessageBuilder::new("Parent", syn::parse_quote!(pub))
    .shapes(Shapes::try_new(true, false, true, false).unwrap())
    .field_codecs()
    .field(
      "child",
      syn::parse_quote!(),
      syn::parse_quote!(Child),
      1,
      FieldKind::Message,
    )
    .build()
    .unwrap();

  let color_decl = emit::emit_declaration(&color);
  let color_impls = emit::emit_impls(&color, &EmitOptions::default()).unwrap();
  let gen_msg_decl = emit::emit_declaration(&gen_msg);
  let gen_msg_impls = emit::emit_impls(&gen_msg, &EmitOptions::default()).unwrap();
  let gen_enum_decl = emit::emit_declaration(&gen_enum);
  let gen_enum_impls = emit::emit_impls(&gen_enum, &EmitOptions::default()).unwrap();
  let doc_decl = emit::emit_declaration(&documented);
  let doc_impls = emit::emit_impls(&documented, &EmitOptions::default()).unwrap();
  let child_decl = emit::emit_declaration(&private_child);
  let child_impls = emit::emit_impls(&private_child, &EmitOptions::default()).unwrap();
  let parent_decl = emit::emit_declaration(&public_parent);
  let parent_impls = emit::emit_impls(&public_parent, &EmitOptions::default()).unwrap();

  let combined = quote! {
    #[deny(missing_docs)]
    pub mod enum_decl {
      #color_decl
      #color_impls
    }
    #[deny(missing_docs)]
    #[allow(non_camel_case_types)]
    pub mod gen_msg_decl {
      #gen_msg_decl
      #gen_msg_impls
    }
    #[deny(missing_docs)]
    #[allow(non_camel_case_types)]
    pub mod gen_enum_decl {
      #gen_enum_decl
      #gen_enum_impls
    }
    #[deny(missing_docs)]
    pub mod documented_decl {
      #doc_decl
      #doc_impls
    }
    #[deny(warnings)]
    pub mod private_field_codecs {
      #child_decl
      #child_impls
      #parent_decl
      #parent_impls

      /// Encodes a sample `Parent` through its field-by-field encoder and skips the decoded child.
      pub fn round_trip_private_child(cx: &::brina_proto::sheer::Context) -> ::core::primitive::bool {
        let bytes = Parent::encoder(::std::vec::Vec::new(), cx)
          .encode_child(Child { id: 5 })
          .unwrap()
          .finish()
          .unwrap();
        let mut dec = Parent::decoder(&bytes, cx);
        let mut saw_child = false;
        while let ::core::option::Option::Some(field) = dec.next().unwrap() {
          match field {
            ParentField::Child(v) => {
              let child: Child = v.decode().unwrap();
              ::core::assert_eq!(child.id, 5);
              saw_child = true;
            }
          }
        }
        saw_child
      }
    }
  };
  assert_eq!(
    pretty(&combined),
    include_str!("../tests/golden/direct_declarations.rs").replace("\r\n", "\n")
  );

  let cx = Context::default();
  assert_eq!(
    direct_declarations::enum_decl::Color::from_number(1),
    Some(direct_declarations::enum_decl::Color::Red)
  );
  let g = direct_declarations::gen_msg_decl::r#gen { r#gen: 7 };
  let bytes = to_vec(&g, &cx).unwrap();
  let decoded: direct_declarations::gen_msg_decl::r#gen = decode(&bytes, &cx).unwrap();
  assert_eq!(decoded.r#gen, 7);
  assert_eq!(
    direct_declarations::gen_enum_decl::r#gen::from_number(1),
    Some(direct_declarations::gen_enum_decl::r#gen::r#gen)
  );
  let d = direct_declarations::documented_decl::Documented {
    id: 9,
    fallback_doc: 11,
  };
  let dbytes = to_vec(&d, &cx).unwrap();
  let ddec: direct_declarations::documented_decl::Documented = decode(&dbytes, &cx).unwrap();
  assert_eq!((ddec.id, ddec.fallback_doc), (9, 11));
  assert!(direct_declarations::private_field_codecs::round_trip_private_child(&cx));
}
