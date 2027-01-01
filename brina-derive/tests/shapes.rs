#![deny(unsafe_code)]
use brina_derive::Brina;
use brina_proto::{
  context::DecodeCx,
  error::{DecodeError, DecodeErrorKind},
  shape::Selectable,
  sheer::{self, Context, DecodeBody, Flags, Projection, Reader, Sheer},
};

#[derive(Debug, Clone, PartialEq, Brina)]
#[brina(shapes(owned), deny_unknown_fields, field_codecs)]
struct Filter {
  #[brina(tag = 1)]
  minimum: u32,
  #[brina(tag = 2)]
  maximum: u32,
}

#[derive(Debug, Clone, PartialEq, Brina)]
#[brina(shapes(owned, partial), field_codecs)]
struct Parent {
  #[brina(tag = 1)]
  filter: Filter,
  #[brina(tag = 2)]
  sibling: u32,
}

#[derive(Debug, Clone, PartialEq, Brina)]
#[brina(shapes(owned, borrowed), deny_unknown_fields)]
struct BorrowedFilter {
  #[brina(tag = 1)]
  minimum: u32,
  #[brina(tag = 2)]
  maximum: u32,
}

#[derive(Debug, Clone, PartialEq, Brina)]
struct Lenient {
  #[brina(tag = 1)]
  id: u32,
}

#[derive(Debug, Clone, PartialEq, Brina)]
#[brina(deny_unknown_fields)]
struct StrictOuter {
  #[brina(tag = 1)]
  inner: Lenient,
}

#[derive(Debug, Clone, PartialEq, Brina)]
#[brina(shapes(owned, partial))]
struct Paired {
  #[brina(tag = 1)]
  strict: Filter,
  #[brina(tag = 2)]
  sibling: Lenient,
}

#[derive(Debug, Clone, PartialEq, Brina)]
#[brina(deny_unknown_fields, field_codecs)]
struct StrictProjected {
  #[brina(tag = 1)]
  id: u32,
  #[brina(tag = 2)]
  name: packvec::Utf8Bytes,
}

#[test]
fn atomic_child_projection_keeps_both_conditions() {
  fn atomic<T: Selectable<Selector = ()>>() {}
  atomic::<Filter>();
  let cx = Context::default();
  let value = Parent {
    filter: Filter {
      minimum: 1,
      maximum: 2,
    },
    sibling: 9,
  };
  let whole = Filter::encoder(Vec::new(), &cx)
    .encode_minimum(1_u32)
    .unwrap()
    .encode_maximum(2_u32)
    .unwrap()
    .finish()
    .unwrap();
  assert_eq!(whole, [8, 1, 16, 2]);
  let selector = ParentSelector::of(&[ParentIndex::Filter]);
  let bytes = sheer::to_vec(&Projection::new(&value, &selector), &cx).unwrap();
  assert_eq!(bytes, [0x0a, 4, 8, 1, 16, 2]);
  let read: PartialParent = sheer::partial_decode(&bytes, &selector, &cx).unwrap();
  assert_eq!(
    read.filter,
    Some(Filter {
      minimum: 1,
      maximum: 2
    })
  );
  assert_eq!(read.sibling, None);
  let missing = [0x0a, 2, 8, 1];
  let error = sheer::partial_decode::<PartialParent, _>(&missing, &selector, &cx)
    .err()
    .unwrap();
  assert_eq!(
    error.kind(),
    DecodeErrorKind::MissingField("Filter.maximum")
  );
  let borrowed = sheer::decode::<BorrowedFilterRef<'_>>(&[8, 1, 16, 2], &cx).unwrap();
  assert_eq!((borrowed.minimum(), borrowed.maximum()), (1, 2));
  assert_eq!(
    sheer::decode::<BorrowedFilterRef<'_>>(&[8, 1, 16, 2, 24, 1], &cx).unwrap_err(),
    DecodeError::new(DecodeErrorKind::UnknownField, 4)
  );
}

#[test]
fn local_unknown_policy_is_nested_and_does_not_leak() {
  let cx = Context::default();
  let child_unknown = [0x0a, 6, 8, 1, 16, 2, 24, 1, 16, 9];
  let error = sheer::decode::<Parent>(&child_unknown, &cx).unwrap_err();
  assert_eq!(error, DecodeError::new(DecodeErrorKind::UnknownField, 6));
  let selected = ParentSelector::of(&[ParentIndex::Sibling]);
  let skipped: PartialParent = sheer::partial_decode(&child_unknown, &selected, &cx).unwrap();
  assert!(skipped.filter.is_none());
  assert_eq!(skipped.sibling, Some(9));
  let selected = ParentSelector::of(&[ParentIndex::Filter]);
  assert_eq!(
    sheer::partial_decode::<PartialParent, _>(&child_unknown, &selected, &cx)
      .err()
      .unwrap(),
    error
  );
  let mut fields = Parent::partial_decoder(&child_unknown, &selected, &cx);
  match fields.next().unwrap().unwrap() {
    PartialParentField::Filter(h) => assert_eq!(h.decode::<Filter>().unwrap_err(), error),
    _ => panic!("selected child"),
  }
  let mut filter_fields = Filter::decoder(&[8, 1, 24, 1], &cx);
  match filter_fields.next().unwrap().unwrap() {
    FilterField::Minimum(h) => assert_eq!(h.decode::<u32>().unwrap(), 1),
    _ => panic!("minimum"),
  }
  assert_eq!(
    filter_fields.next().err(),
    Some(DecodeError::new(DecodeErrorKind::UnknownField, 2))
  );
  let earlier_bad = [8, 0xff, 0xff, 0xff, 0xff, 0x10, 24, 1];
  assert_ne!(
    sheer::decode::<Filter>(&earlier_bad, &cx)
      .unwrap_err()
      .kind(),
    DecodeErrorKind::UnknownField
  );

  let outer_unknown = [0x0a, 4, 8, 1, 16, 2, 16, 9, 24, 1];
  let decoded = sheer::decode::<Parent>(&outer_unknown, &cx).unwrap();
  assert_eq!(decoded.sibling, 9);
  let strict_context = Context::default().with_flag(Flags::ERR_ON_UNKNOWN);
  assert_eq!(
    sheer::decode::<Parent>(&outer_unknown, &strict_context).unwrap_err(),
    DecodeError::new(DecodeErrorKind::UnknownField, 8)
  );

  let mut shared = DecodeCx::<Sheer>::new(&cx);
  assert!(Parent::decode_body(&mut Reader::new(&child_unknown), &mut shared).is_err());
  let next = Lenient::decode_body(&mut Reader::new(&[8, 7, 16, 1]), &mut shared).unwrap();
  assert_eq!(next.id, 7);
  let mut shared = DecodeCx::<Sheer>::new(&cx);
  assert!(Parent::decode_body(&mut Reader::new(&outer_unknown), &mut shared).is_ok());
  let next = Lenient::decode_body(&mut Reader::new(&[8, 7, 16, 1]), &mut shared).unwrap();
  assert_eq!(next.id, 7);
}

#[test]
fn atomic_child_merges_only_through_its_whole_codec() {
  use brina_proto::context::{Common, DuplicateFieldPolicy};
  let cx = Context::default()
    .with_common(Common::default().with_duplicates(DuplicateFieldPolicy::ProtobufMerge));
  let body = [0x0a, 4, 8, 1, 16, 2, 0x0a, 2, 8, 3];
  let selector = ParentSelector::of(&[ParentIndex::Filter]);
  let projected: PartialParent = sheer::partial_decode(&body, &selector, &cx).unwrap();
  assert_eq!(
    projected.filter,
    Some(Filter {
      minimum: 3,
      maximum: 2
    })
  );
  let mut fields = Parent::partial_decoder(&body, &selector, &cx);
  let mut child = None;
  while let Some(field) = fields.next().unwrap() {
    if let PartialParentField::Filter(h) = field {
      h.decode_into::<Filter>(&mut child).unwrap();
    }
  }
  assert_eq!(
    child,
    Some(Filter {
      minimum: 3,
      maximum: 2
    })
  );
}

#[test]
fn local_unknown_policy_stays_with_each_message() {
  let cx = Context::default();
  let inner_unknown = [0x0a, 4, 8, 7, 16, 1];
  assert_eq!(
    sheer::decode::<StrictOuter>(&inner_unknown, &cx)
      .unwrap()
      .inner
      .id,
    7
  );
  let outer_unknown = [0x0a, 4, 8, 7, 16, 1, 16, 9];
  assert_eq!(
    sheer::decode::<StrictOuter>(&outer_unknown, &cx).unwrap_err(),
    DecodeError::new(DecodeErrorKind::UnknownField, 6)
  );
  let siblings = [0x0a, 4, 8, 1, 16, 2, 0x12, 4, 8, 7, 16, 1];
  let pair = sheer::decode::<Paired>(&siblings, &cx).unwrap();
  assert_eq!(
    (pair.strict.minimum, pair.strict.maximum, pair.sibling.id),
    (1, 2, 7)
  );
  let bad_strict = [0x0a, 6, 8, 1, 16, 2, 24, 1, 0x12, 4, 8, 7, 16, 1];
  assert_eq!(
    sheer::decode::<Paired>(&bad_strict, &cx).unwrap_err(),
    DecodeError::new(DecodeErrorKind::UnknownField, 6)
  );
  let selected = StrictProjectedSelector::of(&[StrictProjectedIndex::Id]);
  let body = [18, 1, 0xff, 8, 7, 40, 1];
  assert_eq!(
    sheer::partial_decode::<PartialStrictProjected, _>(&body, &selected, &cx).unwrap_err(),
    DecodeError::new(DecodeErrorKind::UnknownField, 5)
  );
  let mut fields = StrictProjected::partial_decoder(&body, &selected, &cx);
  match fields.next().unwrap().unwrap() {
    PartialStrictProjectedField::Id(h) => assert_eq!(h.decode::<u32>().unwrap(), 7),
    _ => panic!("id"),
  }
  assert_eq!(
    fields.next().err(),
    Some(DecodeError::new(DecodeErrorKind::UnknownField, 5))
  );
}

#[derive(Brina)]
#[brina(shapes(owned))]
struct BareFilter {
  #[brina(tag = 1)]
  minimum: u32,
  #[brina(tag = 2)]
  maximum: u32,
}

#[derive(Brina)]
#[brina(shapes(owned, partial))]
struct BareParent {
  #[brina(tag = 1)]
  filter: BareFilter,
  #[brina(tag = 2)]
  sibling: u32,
}

#[test]
fn atomic_child_requires_no_optional_traits() {
  let cx = Context::default();
  let value = BareParent {
    filter: BareFilter {
      minimum: 1,
      maximum: 2,
    },
    sibling: 9,
  };
  let selector = BareParentSelector::of(&[BareParentIndex::Filter]);
  let bytes = sheer::to_vec(&Projection::new(&value, &selector), &cx).unwrap();
  assert_eq!(bytes, [10, 4, 8, 1, 16, 2]);
  let decoded: PartialBareParent = sheer::partial_decode(&bytes, &selector, &cx).unwrap();
  let filter = decoded.filter.unwrap();
  assert_eq!((filter.minimum, filter.maximum), (1, 2));
  assert!(decoded.sibling.is_none());
}

#[derive(Debug, Clone, PartialEq, Brina)]
#[brina(shapes(owned, borrowed))]
struct WholeLoanParent {
  #[brina(tag = 1)]
  filter: BorrowedFilter,
  #[brina(tag = 2)]
  sibling: u32,
}

#[derive(Debug, Clone, PartialEq, Brina)]
struct DefaultParentOverBorrowedFilter {
  #[brina(tag = 1)]
  filter: BorrowedFilter,
  #[brina(tag = 2)]
  sibling: u32,
}

#[test]
fn whole_loan_child_fits_in_whole_loan_and_default_parents() {
  use brina_proto::{
    limits::{Budget, Limits},
    shape::Keep,
  };

  let cx = Context::default();
  let value = WholeLoanParent {
    filter: BorrowedFilter {
      minimum: 3,
      maximum: 8,
    },
    sibling: 12,
  };
  let bytes = sheer::to_vec(&value, &cx).unwrap();

  let mut whole_loan: WholeLoanParentRef<'_> = sheer::decode(&bytes, &cx).unwrap();
  assert_eq!(
    (
      whole_loan.filter().minimum(),
      whole_loan.filter().maximum(),
      whole_loan.sibling()
    ),
    (3, 8, 12)
  );
  let mut budget = Budget::new(Limits::default());
  whole_loan.keep(&(), &mut budget).unwrap();

  let default_loan: DefaultParentOverBorrowedFilterRef<'_> = sheer::decode(&bytes, &cx).unwrap();
  assert_eq!(
    (
      default_loan.filter().minimum(),
      default_loan.filter().maximum(),
      default_loan.sibling()
    ),
    (3, 8, 12)
  );

  let only_filter =
    DefaultParentOverBorrowedFilterSelector::of(&[DefaultParentOverBorrowedFilterIndex::Filter]);
  let mut partial_loan: PartialDefaultParentOverBorrowedFilterRef<'_> =
    sheer::partial_decode(&bytes, &only_filter, &cx).unwrap();
  assert_eq!(
    (
      partial_loan.filter().unwrap().minimum(),
      partial_loan.filter().unwrap().maximum(),
      partial_loan.sibling()
    ),
    (3, 8, None)
  );
  partial_loan.keep(&only_filter, &mut budget).unwrap();
  assert!(partial_loan.filter().is_some());

  // Selected read still refuses a child missing a required field.
  let missing_maximum = [0x0a, 2, 8, 3, 16, 12];
  let error = sheer::partial_decode::<PartialDefaultParentOverBorrowedFilterRef<'_>, _>(
    &missing_maximum,
    &only_filter,
    &cx,
  )
  .unwrap_err();
  assert_eq!(
    error.kind(),
    DecodeErrorKind::MissingField("BorrowedFilter.maximum")
  );
}
