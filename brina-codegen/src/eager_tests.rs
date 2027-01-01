use crate::{EmitOptions, FieldKind, MessageBuilder, Plan, Shapes, emit_impls};

fn built_plan(shape: Shapes) -> Plan {
  MessageBuilder::new("User", syn::Visibility::Inherited)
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
    .shapes(shape)
    .build()
    .unwrap()
}
fn compare(shape: Shapes, golden: &str) {
  let plan = built_plan(shape);
  let emitted = emit_impls(&plan, &EmitOptions::default()).unwrap();
  assert_eq!(crate::tests::pretty(&emitted), golden.replace("\r\n", "\n"));
}

mod owned {
  use super::*;
  #[derive(Debug, Clone, PartialEq)]
  struct User {
    id: u32,
    name: packvec::Utf8Bytes,
    nick: Option<packvec::Utf8Bytes>,
    admin: bool,
  }
  include!("../tests/golden/eager/owned.rs");
  #[test]
  fn tokens_and_codec() {
    let cx = brina_proto::brina::Context::default();
    compare(
      Shapes::whole(false),
      include_str!("../tests/golden/eager/owned.rs"),
    );
    let value = User {
      id: 7,
      name: "a".into(),
      nick: None,
      admin: true,
    };
    let bytes = brina_proto::brina::to_vec(&value, &cx).unwrap();
    assert_eq!(bytes, [8, 7, 18, 1, b'a', 32, 1]);
    assert_eq!(
      brina_proto::brina::decode::<User>(&bytes, &cx).unwrap(),
      value
    );
  }
}

mod borrowed {
  use super::*;
  #[derive(Debug, Clone, PartialEq)]
  struct User {
    id: u32,
    name: packvec::Utf8Bytes,
    nick: Option<packvec::Utf8Bytes>,
    admin: bool,
  }
  include!("../tests/golden/eager/borrowed.rs");
  #[test]
  fn tokens_and_codec() {
    let cx = brina_proto::brina::Context::default();
    compare(
      Shapes::whole(true),
      include_str!("../tests/golden/eager/borrowed.rs"),
    );
    let body = [8, 7, 18, 1, b'a', 32, 1];
    let loan = brina_proto::brina::decode::<UserRef<'_>>(&body, &cx).unwrap();
    assert_eq!((loan.id(), loan.name(), loan.admin()), (7, "a", true));
    assert_eq!(loan.name().as_ptr(), body[4..].as_ptr());
  }
}

mod partial {
  use super::*;
  #[derive(Debug, Clone, PartialEq)]
  struct User {
    id: u32,
    name: packvec::Utf8Bytes,
    nick: Option<packvec::Utf8Bytes>,
    admin: bool,
  }
  include!("../tests/golden/eager/partial.rs");
  #[test]
  fn tokens_and_codec() {
    let cx = brina_proto::brina::Context::default();
    compare(
      Shapes::try_new(true, false, true, false).unwrap(),
      include_str!("../tests/golden/eager/partial.rs"),
    );
    let body = [8, 7, 18, 1, b'a', 32, 1];
    let wanted = UserSelector::of(&[UserIndex::Name]);
    let part: PartialUser = brina_proto::brina::partial_decode(&body, &wanted, &cx).unwrap();
    assert_eq!(
      (part.id, part.name.as_deref(), part.admin),
      (None, Some("a"), None)
    );
  }
}

mod partial_borrowed {
  use super::*;
  #[derive(Debug, Clone, PartialEq)]
  struct User {
    id: u32,
    name: packvec::Utf8Bytes,
    nick: Option<packvec::Utf8Bytes>,
    admin: bool,
  }
  include!("../tests/golden/eager/partial_borrowed.rs");
  #[test]
  fn tokens_and_codec() {
    let cx = brina_proto::brina::Context::default();
    compare(
      Shapes::try_new(true, true, true, true).unwrap(),
      include_str!("../tests/golden/eager/partial_borrowed.rs"),
    );
    let body = [8, 7, 18, 1, b'a', 32, 1];
    let wanted = UserSelector::of(&[UserIndex::Name]);
    let part: PartialUserRef<'_> = brina_proto::brina::partial_decode(&body, &wanted, &cx).unwrap();
    assert_eq!(
      (part.id(), part.name(), part.admin()),
      (None, Some("a"), None)
    );
    assert_eq!(part.name().unwrap().as_ptr(), body[4..].as_ptr());
  }
}
