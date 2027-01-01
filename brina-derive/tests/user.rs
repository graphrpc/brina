#![deny(unsafe_code)]

use brina_derive::Brina;
use brina_proto as wire;
use packvec::Utf8Bytes;
use wire::{
  context::{Common, DuplicateFieldPolicy},
  error::{DecodeError, DecodeErrorKind},
  sheer::{self, Context, Flags, Projection},
};

#[derive(Debug, Clone, PartialEq, Brina)]
#[brina(crate = wire)]
struct User {
  #[brina(tag = 1)]
  id: u32,
  #[brina(tag = 2)]
  name: Utf8Bytes,
  #[brina(tag = 3)]
  nick: Option<Utf8Bytes>,
  #[brina(tag = 4)]
  admin: bool,
}

#[test]
fn owned_user_bytes_and_projection() {
  use wire::{
    codec::Decode,
    context::DecodeCx,
    sheer::{Reader, Sheer, SingleOf},
  };
  let cx = Context::default();
  let mut user = User {
    id: 300,
    name: "Ada".into(),
    nick: None,
    admin: true,
  };
  let expected = b"\x08\xac\x02\x12\x03Ada\x20\x01";
  assert_eq!(sheer::to_vec(&user, &cx).unwrap(), expected);
  assert_eq!(sheer::decode::<User>(expected, &cx).unwrap(), user);
  let mut framed = vec![0x0a];
  framed.extend_from_slice(expected);
  let direct = <User as Decode<'_, Sheer, SingleOf<User>>>::decode(
    &mut Reader::new(&framed),
    &mut DecodeCx::new(&cx),
  )
  .unwrap();
  assert_eq!(direct, user);
  let selected = UserSelector::of(&[UserIndex::Name]);
  assert_eq!(
    sheer::to_vec(&Projection::new(&user, &selected), &cx).unwrap(),
    b"\x12\x03Ada"
  );
  user.nick = Some("".into());
  assert_eq!(
    sheer::to_vec(&user, &cx).unwrap(),
    b"\x08\xac\x02\x12\x03Ada\x1a\x00\x20\x01"
  );
  assert_eq!(
    sheer::decode::<User>(&sheer::to_vec(&user, &cx).unwrap(), &cx).unwrap(),
    user
  );
}

#[test]
fn owned_user_classification_and_duplicates() {
  assert_eq!(
    sheer::decode::<User>(&[8, 1], &Context::default())
      .unwrap_err()
      .kind(),
    DecodeErrorKind::MissingField("User.name")
  );
  let base = [8, 1, 18, 1, b'a', 32, 1];
  let mut unknown = base.to_vec();
  unknown.extend([40, 1]);
  assert_eq!(
    sheer::decode::<User>(&unknown, &Context::default())
      .unwrap()
      .id,
    1
  );
  let strict = Context::default().with_flag(Flags::ERR_ON_UNKNOWN);
  assert_eq!(
    sheer::decode::<User>(&unknown, &strict).unwrap_err(),
    DecodeError::new(DecodeErrorKind::UnknownField, 7)
  );
  let mut duplicate = base.to_vec();
  duplicate.extend([8, 2]);
  let refuse =
    Context::default().with_common(Common::default().with_duplicates(DuplicateFieldPolicy::Refuse));
  assert_eq!(
    sheer::decode::<User>(&duplicate, &refuse).unwrap_err(),
    DecodeError::new(DecodeErrorKind::DuplicateField, 7)
  );
}
