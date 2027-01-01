#![deny(unsafe_code)]

use packvec::Utf8Bytes;
use swan_derive::Swan;
use swan_family::user::{User as FamilyUser, UserRef as FamilyUserRef};
use swan_proto::sheer::{self, Context};

#[derive(Debug, Clone, PartialEq, Swan)]
struct DerivedUser {
  #[swan(tag = 1)]
  id: u32,
  #[swan(tag = 2)]
  name: Utf8Bytes,
  #[swan(tag = 3)]
  nick: Option<Utf8Bytes>,
  #[swan(tag = 4)]
  admin: bool,
}

#[derive(Debug, Clone, PartialEq, Swan)]
#[swan(equivalent = DerivedUser)]
struct DerivedUserView<'a> {
  #[swan(tag = 1)]
  id: u32,
  #[swan(tag = 2)]
  name: &'a str,
  #[swan(tag = 3)]
  nick: Option<&'a str>,
  #[swan(tag = 4)]
  admin: bool,
}

#[derive(Debug, Clone, PartialEq, Swan)]
#[swan(shapes(owned, borrowed))]
struct WholeLoanChild {
  #[swan(tag = 1)]
  code: u32,
  #[swan(tag = 2)]
  label: Utf8Bytes,
}

#[derive(Debug, Clone, PartialEq, Swan)]
#[swan(field_codecs)]
struct Envelope {
  #[swan(tag = 1)]
  hand: FamilyUser,
  #[swan(tag = 2)]
  derived: DerivedUser,
  #[swan(tag = 3)]
  view_slot: DerivedUser,
  #[swan(tag = 4)]
  whole_loan: WholeLoanChild,
}

#[test]
fn derived_ref_and_equivalent_stand_beside_family_ref_in_field_encoder() {
  let cx = Context::default();
  let family_user = FamilyUser {
    id: 1,
    name: "Ada".into(),
    nick: Some("countess".into()),
    admin: true,
  };
  let derived_user = DerivedUser {
    id: 2,
    name: "Grace".into(),
    nick: None,
    admin: false,
  };
  let view_expected = DerivedUser {
    id: 3,
    name: "Alan".into(),
    nick: Some("turing".into()),
    admin: true,
  };
  let whole_child = WholeLoanChild {
    code: 42,
    label: "ok".into(),
  };

  let family_bytes = sheer::to_vec(&family_user, &cx).unwrap();
  let derived_bytes = sheer::to_vec(&derived_user, &cx).unwrap();
  let whole_bytes = sheer::to_vec(&whole_child, &cx).unwrap();

  let family_ref: FamilyUserRef<'_> = sheer::decode(&family_bytes, &cx).unwrap();
  let derived_ref: DerivedUserRef<'_> = sheer::decode(&derived_bytes, &cx).unwrap();
  let whole_ref: WholeLoanChildRef<'_> = sheer::decode(&whole_bytes, &cx).unwrap();
  let view = DerivedUserView {
    id: 3,
    name: "Alan",
    nick: Some("turing"),
    admin: true,
  };

  let encoded = Envelope::encoder(Vec::new(), &cx)
    .encode_hand(&family_ref)
    .unwrap()
    .encode_derived(&derived_ref)
    .unwrap()
    .encode_view_slot(&view)
    .unwrap()
    .encode_whole_loan(&whole_ref)
    .unwrap()
    .finish()
    .unwrap();

  let expected = Envelope {
    hand: family_user,
    derived: derived_user,
    view_slot: view_expected,
    whole_loan: whole_child,
  };
  assert_eq!(encoded, sheer::to_vec(&expected, &cx).unwrap());
  assert_eq!(sheer::decode::<Envelope>(&encoded, &cx).unwrap(), expected);
}
