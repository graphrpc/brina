use brina_family::{
  page::{PageSelector, PartialPage, PartialPageRef},
  user::{PartialUser, PartialUserRef, User, UserIndex, UserRef, UserSelector},
};
use brina_proto::{
  error::{DecodeError, DecodeErrorKind},
  sheer::{self, Context, Flags},
};

fn refused<T>(result: Result<T, DecodeError>, kind: DecodeErrorKind, offset: usize) {
  assert_eq!(result.err(), Some(DecodeError::new(kind, offset)));
}

#[test]
fn strict_unknown_and_selection() {
  let lenient = Context::default();
  assert!(!lenient.flags().contains(Flags::ERR_ON_UNKNOWN));
  let strict = lenient.with_flag(Flags::ERR_ON_UNKNOWN);
  assert_eq!(strict.without_flag(Flags::ERR_ON_UNKNOWN), lenient);
  let body = [8, 1, 18, 1, b'a', 32, 1, 40, 1];
  let expected = User {
    id: 1,
    name: "a".into(),
    nick: None,
    admin: true,
  };
  assert_eq!(sheer::decode::<User>(&body, &lenient).unwrap(), expected);
  let loan = sheer::decode::<UserRef<'_>>(&body, &lenient).unwrap();
  assert_eq!((loan.id(), loan.name(), loan.admin()), (1, "a", true));
  refused(
    sheer::decode::<User>(&body, &strict),
    DecodeErrorKind::UnknownField,
    7,
  );
  refused(
    sheer::decode::<UserRef<'_>>(&body, &strict),
    DecodeErrorKind::UnknownField,
    7,
  );

  for selector in [
    UserSelector::ALL,
    UserSelector::NONE,
    UserSelector::of(&[UserIndex::Id]),
  ] {
    assert!(sheer::partial_decode::<PartialUser, _>(&body, &selector, &lenient).is_ok());
    assert!(sheer::partial_decode::<PartialUserRef<'_>, _>(&body, &selector, &lenient).is_ok());
    refused(
      sheer::partial_decode::<PartialUser, _>(&body, &selector, &strict),
      DecodeErrorKind::UnknownField,
      7,
    );
    refused(
      sheer::partial_decode::<PartialUserRef<'_>, _>(&body, &selector, &strict),
      DecodeErrorKind::UnknownField,
      7,
    );
  }

  // A known tag with an unknown wire form is unknown to the full classifier.
  let wrong_wire = [10, 1, 0xff, 8, 1, 18, 1, b'a', 32, 1];
  assert_eq!(
    sheer::decode::<User>(&wrong_wire, &lenient).unwrap(),
    expected
  );
  refused(
    sheer::decode::<User>(&wrong_wire, &strict),
    DecodeErrorKind::UnknownField,
    0,
  );
  assert!(
    sheer::partial_decode::<PartialUser, _>(&wrong_wire, &UserSelector::NONE, &lenient).is_ok()
  );
  refused(
    sheer::partial_decode::<PartialUserRef<'_>, _>(&wrong_wire, &UserSelector::NONE, &strict),
    DecodeErrorKind::UnknownField,
    0,
  );

  // A known, unselected field is skipped as framing, not treated as unknown or duplicated.
  let duplicate = [8, 1, 8, 2];
  for context in [lenient, strict] {
    assert!(
      sheer::partial_decode::<PartialUser, _>(&duplicate, &UserSelector::NONE, &context).is_ok()
    );
    assert!(
      sheer::partial_decode::<PartialUserRef<'_>, _>(&duplicate, &UserSelector::NONE, &context)
        .is_ok()
    );
    let id = UserSelector::of(&[UserIndex::Id]);
    refused(
      sheer::partial_decode::<PartialUser, _>(&duplicate, &id, &context),
      DecodeErrorKind::DuplicateField,
      2,
    );
    refused(
      sheer::partial_decode::<PartialUserRef<'_>, _>(&duplicate, &id, &context),
      DecodeErrorKind::DuplicateField,
      2,
    );
    let truncated_name = [18, 2, b'a'];
    refused(
      sheer::partial_decode::<PartialUser, _>(&truncated_name, &UserSelector::NONE, &context),
      DecodeErrorKind::UnexpectedEnd,
      2,
    );
    refused(
      sheer::partial_decode::<PartialUserRef<'_>, _>(
        &truncated_name,
        &UserSelector::NONE,
        &context,
      ),
      DecodeErrorKind::UnexpectedEnd,
      2,
    );
    let null_element = [23, 2, 0];
    assert!(
      sheer::partial_decode::<PartialUser, _>(&null_element, &UserSelector::NONE, &context).is_ok()
    );
    let name = UserSelector::of(&[UserIndex::Name]);
    refused(
      sheer::partial_decode::<PartialUser, _>(&null_element, &name, &context),
      DecodeErrorKind::UnexpectedNullElement,
      0,
    );
  }

  // The selected child is checked; an unselected child is skipped without inspecting its body.
  let nested = [18, 7, 18, 3, b'A', b'd', b'a', 40, 1];
  let mut select_name = PageSelector::<UserSelector>::NONE;
  select_name
    .set_maybe(UserSelector::of(&[UserIndex::Name]))
    .unwrap();
  let part =
    sheer::partial_decode::<PartialPage<User>, _>(&nested, &select_name, &lenient).unwrap();
  assert_eq!(part.maybe.unwrap().name.as_deref(), Some("Ada"));
  let loan =
    sheer::partial_decode::<PartialPageRef<'_, User>, _>(&nested, &select_name, &lenient).unwrap();
  assert_eq!(loan.maybe().unwrap().name(), Some("Ada"));
  refused(
    sheer::partial_decode::<PartialPage<User>, _>(&nested, &select_name, &strict),
    DecodeErrorKind::UnknownField,
    7,
  );
  refused(
    sheer::partial_decode::<PartialPageRef<'_, User>, _>(&nested, &select_name, &strict),
    DecodeErrorKind::UnknownField,
    7,
  );
  assert!(
    sheer::partial_decode::<PartialPage<User>, _>(
      &nested,
      &PageSelector::<UserSelector>::NONE,
      &strict
    )
    .is_ok()
  );
  assert!(
    sheer::partial_decode::<PartialPageRef<'_, User>, _>(
      &nested,
      &PageSelector::<UserSelector>::NONE,
      &strict
    )
    .is_ok()
  );
}
