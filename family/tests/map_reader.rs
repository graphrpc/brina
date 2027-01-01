use brina_family::user::{PartialUser, User, UserIndex, UserSelector};
use brina_proto::{
  alloc::Global,
  error::DecodeErrorKind,
  selector::{Place, Want},
  sheer::{
    Context, SingleOf, ValueOf,
    field::{cursor::Cursor, map_form},
    stream::StreamIds,
  },
};
use std::collections::BTreeMap;
#[derive(Clone, Copy)]
enum Field {
  Values,
}
impl From<Field> for u32 {
  fn from(_: Field) -> Self {
    0
  }
}
impl Place for Field {
  const PLACES: u32 = 1;
}

#[test]
fn selected_map_reads_whole_keys_and_projected_values() {
  // Two streamed entries: keys 7 and 9, and two complete User values.
  let body = [
    0x2a, 11, 8, 7, 18, 7, 8, 1, 18, 1, b'a', 32, 1, 0x2a, 11, 8, 9, 18, 7, 8, 2, 18, 1, b'b', 32,
    1,
  ];
  let cx = Context::default();
  let selector = UserSelector::of(&[UserIndex::Name]);
  let classify = |key: brina_proto::sheer::Key| {
    if key.tag() == 5 {
      map_form(key).map(|form| (Field::Values, form))
    } else {
      None
    }
  };
  let mut cursor = Cursor::<Field, 1>::new_in(&body, &cx, Global);
  let old = PartialUser {
    id: Some(99),
    ..PartialUser::default()
  };
  let mut result: Option<BTreeMap<u32, PartialUser>> = Some(BTreeMap::from([(99, old)]));
  while cursor.next(classify, |_| true).unwrap().is_some() {
    let handle = cursor.partial_map::<ValueOf<BTreeMap<u32, User>>, SingleOf<u32>, SingleOf<User>>(
      StreamIds::map(5),
      Want::Part(&selector),
    );
    handle
      .decode_into::<BTreeMap<u32, PartialUser>, u32, PartialUser>(&mut result)
      .unwrap();
  }
  let result = result.unwrap();
  assert_eq!(result.keys().copied().collect::<Vec<_>>(), [7, 9]);
  assert_eq!(
    (result[&7].id, result[&7].name.as_deref()),
    (None, Some("a"))
  );
  assert_eq!(
    (result[&9].id, result[&9].name.as_deref()),
    (None, Some("b"))
  );

  let mut cursor = Cursor::<Field, 1>::new_in(&body, &cx, Global);
  let previous = User {
    id: 99,
    name: "old".into(),
    nick: None,
    admin: true,
  };
  let mut result: Option<BTreeMap<u32, User>> = Some(BTreeMap::from([(99, previous)]));
  while cursor.next(classify, |_| true).unwrap().is_some() {
    cursor
      .map::<SingleOf<BTreeMap<u32, User>>, SingleOf<u32>, SingleOf<User>>(StreamIds::map(5))
      .decode_into::<BTreeMap<u32, User>, u32, User>(&mut result)
      .unwrap();
  }
  let result = result.unwrap();
  assert_eq!(result.keys().copied().collect::<Vec<_>>(), [7, 9]);
  assert_eq!(result[&7].id, 1);
  assert_eq!(result[&9].id, 2);

  let truncated = [0x2a, 11, 8, 7, 18, 7, 8, 1];
  let old = PartialUser {
    id: Some(99),
    ..PartialUser::default()
  };
  let mut selected: Option<BTreeMap<u32, PartialUser>> = Some(BTreeMap::from([(99, old)]));
  let mut cursor = Cursor::<Field, 1>::new_in(&truncated, &cx, Global);
  assert!(cursor.next(classify, |_| true).unwrap().is_some());
  let error = cursor
    .partial_map::<ValueOf<BTreeMap<u32, User>>, SingleOf<u32>, SingleOf<User>>(
      StreamIds::map(5),
      Want::Part(&selector),
    )
    .decode_into::<BTreeMap<u32, PartialUser>, u32, PartialUser>(&mut selected)
    .unwrap_err();
  assert_eq!(error.kind(), DecodeErrorKind::UnexpectedEnd);
  let selected = selected.unwrap();
  assert_eq!(selected.len(), 1);
  assert_eq!(selected[&99].id, Some(99));

  let old = User {
    id: 99,
    name: "old".into(),
    nick: None,
    admin: true,
  };
  let mut whole: Option<BTreeMap<u32, User>> = Some(BTreeMap::from([(99, old)]));
  let mut cursor = Cursor::<Field, 1>::new_in(&truncated, &cx, Global);
  assert!(cursor.next(classify, |_| true).unwrap().is_some());
  let error = cursor
    .map::<SingleOf<BTreeMap<u32, User>>, SingleOf<u32>, SingleOf<User>>(StreamIds::map(5))
    .decode_into::<BTreeMap<u32, User>, u32, User>(&mut whole)
    .unwrap_err();
  assert_eq!(error.kind(), DecodeErrorKind::UnexpectedEnd);
  let whole = whole.unwrap();
  assert_eq!(whole.len(), 1);
  assert_eq!((whole[&99].id, whole[&99].name.as_str()), (99, "old"));
}
