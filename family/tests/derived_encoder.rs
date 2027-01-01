#![deny(unsafe_code)]

use brina_derive::Brina;
use brina_family::user::{User as FamilyUser, UserRef as FamilyUserRef};
use brina_proto::sheer::{self, Context};
use packvec::Utf8Bytes;

#[derive(Debug, Clone, PartialEq, Brina)]
struct DerivedUser {
  #[brina(tag = 1)]
  id: u32,
  #[brina(tag = 2)]
  name: Utf8Bytes,
  #[brina(tag = 3)]
  nick: Option<Utf8Bytes>,
  #[brina(tag = 4)]
  admin: bool,
}

#[derive(Debug, Clone, PartialEq, Brina)]
#[brina(equivalent = DerivedUser)]
struct DerivedUserView<'a> {
  #[brina(tag = 1)]
  id: u32,
  #[brina(tag = 2)]
  name: &'a str,
  #[brina(tag = 3)]
  nick: Option<&'a str>,
  #[brina(tag = 4)]
  admin: bool,
}

#[derive(Debug, Clone, PartialEq, Brina)]
#[brina(shapes(owned, borrowed))]
struct WholeLoanChild {
  #[brina(tag = 1)]
  code: u32,
  #[brina(tag = 2)]
  label: Utf8Bytes,
}

#[derive(Debug, Clone, PartialEq, Brina)]
#[brina(field_codecs)]
struct Envelope {
  #[brina(tag = 1)]
  hand: FamilyUser,
  #[brina(tag = 2)]
  derived: DerivedUser,
  #[brina(tag = 3)]
  view_slot: DerivedUser,
  #[brina(tag = 4)]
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
