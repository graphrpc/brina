#![deny(unsafe_code)]

#[cfg(any(feature = "std", feature = "alloc"))]
use brina_proto::limits::Limits;
use brina_proto::{
  brina::{
    Brina, Context, Flags, Key, Reader, SingleOf,
    field::{Form, cursor::Cursor, read_fields_with_policy, read_selected_fields_with_policy},
  },
  context::{Common, DecodeCx, DuplicateFieldPolicy},
  error::{DecodeError, DecodeErrorKind},
  selector::Place,
};

#[derive(Clone, Copy)]
enum Field {
  Id,
  Name,
}
impl From<Field> for u32 {
  fn from(field: Field) -> u32 {
    match field {
      Field::Id => 0,
      Field::Name => 1,
    }
  }
}
impl Place for Field {
  const PLACES: u32 = 2;
}
fn classify(key: Key) -> Option<(Field, Form)> {
  match key.identifier() {
    8 => Some((Field::Id, Form::Value)),
    18 => Some((Field::Name, Form::Value)),
    _ => None,
  }
}

#[test]
fn local_policy_checks_original_order_and_preserves_context() {
  let cx = Context::default();
  let body = [8, 7, 40, 1];
  let mut dcx = DecodeCx::<Brina>::new(&cx);
  let mut id: Option<u32> = None;
  let error = read_fields_with_policy::<1, _, _>(
    &mut Reader::new(&body),
    &mut dcx,
    true,
    classify,
    |field, record| match field {
      Field::Id => record.value::<SingleOf<u32>, _>(&mut id),
      Field::Name => unreachable!(),
    },
  )
  .unwrap_err();
  assert_eq!(
    (id, error),
    (Some(7), DecodeError::new(DecodeErrorKind::UnknownField, 2))
  );
  let mut id: Option<u32> = None;
  read_fields_with_policy::<1, _, _>(
    &mut Reader::new(&body),
    &mut dcx,
    false,
    classify,
    |field, record| match field {
      Field::Id => record.value::<SingleOf<u32>, _>(&mut id),
      Field::Name => unreachable!(),
    },
  )
  .unwrap();
  assert_eq!(id, Some(7));

  let bad_before_unknown = [18, 1, 0xff, 40, 1];
  let mut name: Option<&str> = None;
  let error = read_fields_with_policy::<1, _, _>(
    &mut Reader::new(&bad_before_unknown),
    &mut dcx,
    true,
    classify,
    |field, record| match field {
      Field::Name => record.value::<SingleOf<str>, _>(&mut name),
      Field::Id => unreachable!(),
    },
  )
  .unwrap_err();
  assert_eq!(error, DecodeError::new(DecodeErrorKind::InvalidUtf8, 2));
  let duplicate = [8, 1, 8, 0x80];
  let strict_duplicates =
    Context::default().with_common(Common::default().with_duplicates(DuplicateFieldPolicy::Refuse));
  let mut id: Option<u32> = None;
  let error = read_fields_with_policy::<1, _, _>(
    &mut Reader::new(&duplicate),
    &mut DecodeCx::new(&strict_duplicates),
    true,
    classify,
    |field, record| match field {
      Field::Id => record.value::<SingleOf<u32>, _>(&mut id),
      Field::Name => unreachable!(),
    },
  )
  .unwrap_err();
  assert_eq!(error, DecodeError::new(DecodeErrorKind::DuplicateField, 2));
}

#[test]
fn selected_and_cursor_policies_keep_classification_and_offsets() {
  let cx = Context::default();
  let body = [18, 1, 0xff, 8, 7, 40, 1];
  for deny in [false, true] {
    let mut id: Option<u32> = None;
    let result = read_selected_fields_with_policy::<1, _, _>(
      &mut Reader::new(&body),
      &mut DecodeCx::new(&cx),
      deny,
      classify,
      |field| matches!(field, Field::Id),
      |field, record| match field {
        Field::Id => record.value::<SingleOf<u32>, _>(&mut id),
        Field::Name => unreachable!(),
      },
    );
    assert_eq!(id, Some(7));
    assert_eq!(
      result.err(),
      deny.then_some(DecodeError::new(DecodeErrorKind::UnknownField, 5))
    );
    let mut cursor = Cursor::<Field, 1>::new_in(&body, &cx, brina_proto::alloc::global());
    assert!(matches!(
      cursor
        .next_with_policy(classify, |f| matches!(f, Field::Id), deny)
        .unwrap(),
      Some(Field::Id)
    ));
    assert_eq!(cursor.value::<SingleOf<u32>>().decode::<u32>().unwrap(), 7);
    let result = cursor.next_with_policy(classify, |_| true, deny);
    if deny {
      assert_eq!(
        result.err(),
        Some(DecodeError::new(DecodeErrorKind::UnknownField, 5))
      );
      assert_eq!(
        cursor.next_with_policy(classify, |_| true, false).err(),
        Some(DecodeError::new(DecodeErrorKind::UnknownField, 5))
      );
    } else {
      assert!(result.unwrap().is_none());
    }
  }
  let strict = Context::default().with_flag(Flags::ERR_ON_UNKNOWN);
  let mut id: Option<u32> = None;
  let error = read_selected_fields_with_policy::<1, _, _>(
    &mut Reader::new(&body),
    &mut DecodeCx::new(&strict),
    false,
    classify,
    |field| matches!(field, Field::Id),
    |field, record| match field {
      Field::Id => record.value::<SingleOf<u32>, _>(&mut id),
      Field::Name => unreachable!(),
    },
  )
  .unwrap_err();
  assert_eq!(error, DecodeError::new(DecodeErrorKind::UnknownField, 5));
}

#[test]
#[cfg(any(feature = "std", feature = "alloc"))]
fn policy_does_not_reset_the_decode_budget() {
  let body = [0x0b, 5, 1, 1, 0, 0, 0];
  let cx = Context::default().with_common(
    Common::default().with_limits(Limits::DEFAULT.with_element_memory(size_of::<u32>())),
  );
  let classify_list = |key: Key| (key.identifier() == 0x0b).then_some((Field::Id, Form::Value));
  let mut dcx = DecodeCx::<Brina>::new(&cx);
  let mut first = None;
  read_fields_with_policy::<1, _, _>(
    &mut Reader::new(&body),
    &mut dcx,
    true,
    classify_list,
    |_, record| record.value::<SingleOf<Vec<u32>>, _>(&mut first),
  )
  .unwrap();
  assert_eq!(first, Some(vec![1]));
  let mut second: Option<Vec<u32>> = None;
  let error = read_fields_with_policy::<1, _, _>(
    &mut Reader::new(&body),
    &mut dcx,
    false,
    classify_list,
    |_, record| record.value::<SingleOf<Vec<u32>>, _>(&mut second),
  )
  .unwrap_err();
  assert_eq!(error.kind(), DecodeErrorKind::MemoryLimit);
}
