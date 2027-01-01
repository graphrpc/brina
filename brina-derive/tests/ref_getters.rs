#![deny(unsafe_code)]

use brina_derive::Brina;
use brina_proto::brina::{self, Context};
use packvec::Utf8Bytes;

fn default_count() -> u32 {
  42
}

#[derive(Debug, Clone, PartialEq, Brina)]
struct Child {
  #[brina(tag = 1)]
  code: u32,
  #[brina(tag = 2)]
  label: Utf8Bytes,
}

#[derive(Debug, Clone, PartialEq, Brina)]
struct Envelope {
  #[brina(tag = 1)]
  id: u32,
  #[brina(tag = 2, default = default_count)]
  count: u32,
  #[brina(tag = 3)]
  child: Child,
}

#[derive(Debug, Clone, PartialEq, Brina)]
struct IntoClash {
  #[brina(tag = 1)]
  a: u32,
  #[brina(tag = 2)]
  into_a: Utf8Bytes,
  #[brina(tag = 3)]
  b: bool,
}

#[derive(Debug, Clone, PartialEq, Brina)]
struct ReversedIntoClash {
  #[brina(tag = 1)]
  into_a: Child,
  #[brina(tag = 2)]
  a: Child,
}

#[test]
fn ref_and_partial_ref_expose_getters_and_into_getters() {
  let cx = Context::default();
  let value = Envelope {
    id: 7,
    count: 9,
    child: Child {
      code: 11,
      label: "hi".into(),
    },
  };
  let bytes = brina::to_vec(&value, &cx).unwrap();

  let loan: EnvelopeRef<'_> = brina::decode(&bytes, &cx).unwrap();
  assert_eq!(loan.id(), 7);
  assert_eq!(loan.count(), Some(9));
  assert_eq!(loan.child().code(), 11);
  assert_eq!(loan.child().label(), "hi");
  assert_eq!(loan.clone().into_id(), 7);
  assert_eq!(loan.clone().into_count(), Some(9));
  let child_loan: ChildRef<'_> = loan.into_child();
  assert_eq!(child_loan.clone().into_code(), 11);
  assert_eq!(child_loan.into_label(), "hi");

  let all = EnvelopeSelector::ALL;
  let partial: PartialEnvelopeRef<'_> = brina::partial_decode(&bytes, &all, &cx).unwrap();
  assert_eq!(partial.id(), Some(7));
  assert_eq!(partial.count(), Some(9));
  assert_eq!(partial.child().unwrap().code(), Some(11));
  assert_eq!(partial.child().unwrap().label(), Some("hi"));
  assert_eq!(partial.clone().into_id(), Some(7));
  assert_eq!(partial.clone().into_count(), Some(9));
  let partial_child: PartialChildRef<'_> = partial.into_child().unwrap();
  assert_eq!(partial_child.clone().into_code(), Some(11));
  assert_eq!(partial_child.into_label(), Some("hi"));
}

#[test]
fn field_into_a_keeps_its_getter_and_suppresses_derived_into_a() {
  let cx = Context::default();
  let value = IntoClash {
    a: 5,
    into_a: "kept".into(),
    b: true,
  };
  let bytes = brina::to_vec(&value, &cx).unwrap();

  let loan: IntoClashRef<'_> = brina::decode(&bytes, &cx).unwrap();
  assert_eq!(loan.a(), 5);
  assert_eq!(loan.into_a(), "kept");
  assert_eq!(loan.clone().into_into_a(), "kept");
  assert!(loan.into_b());

  let all = IntoClashSelector::ALL;
  let partial: PartialIntoClashRef<'_> = brina::partial_decode(&bytes, &all, &cx).unwrap();
  assert_eq!(partial.a(), Some(5));
  assert_eq!(partial.into_a(), Some("kept"));
  assert_eq!(partial.clone().into_into_a(), Some("kept"));
  assert_eq!(partial.into_b(), Some(true));

  let reversed = ReversedIntoClash {
    into_a: Child {
      code: 1,
      label: "first".into(),
    },
    a: Child {
      code: 2,
      label: "second".into(),
    },
  };
  let rev_bytes = brina::to_vec(&reversed, &cx).unwrap();
  let rev_loan: ReversedIntoClashRef<'_> = brina::decode(&rev_bytes, &cx).unwrap();
  assert_eq!(rev_loan.a().code(), 2);
  assert_eq!(rev_loan.into_a().label(), "first");
  let moved_into_a: ChildRef<'_> = rev_loan.into_into_a();
  assert_eq!(moved_into_a.code(), 1);
  assert_eq!(moved_into_a.into_label(), "first");

  let rev_partial: PartialReversedIntoClashRef<'_> =
    brina::partial_decode(&rev_bytes, &ReversedIntoClashSelector::ALL, &cx).unwrap();
  assert_eq!(rev_partial.a().unwrap().code(), Some(2));
  assert_eq!(rev_partial.into_a().unwrap().label(), Some("first"));
  let moved_partial_into_a: PartialChildRef<'_> = rev_partial.into_into_a().unwrap();
  assert_eq!(moved_partial_into_a.code(), Some(1));
  assert_eq!(moved_partial_into_a.into_label(), Some("first"));
}

#[derive(Debug, Clone, PartialEq, Brina)]
struct Raws {
  #[brina(tag = 1)]
  r#type: u32,
  #[brina(tag = 2)]
  r#in: Utf8Bytes,
  #[brina(tag = 3)]
  r#match: Child,
  #[brina(tag = 4)]
  r#fn: Option<Utf8Bytes>,
}

#[test]
fn raw_identifier_fields_keep_their_raw_getter_names() {
  let cx = Context::default();
  let value = Raws {
    r#type: 10,
    r#in: "inside".into(),
    r#match: Child {
      code: 20,
      label: "arm".into(),
    },
    r#fn: Some("call".into()),
  };
  let bytes = brina::to_vec(&value, &cx).unwrap();

  let loan: RawsRef<'_> = brina::decode(&bytes, &cx).unwrap();
  assert_eq!(loan.r#type(), 10);
  assert_eq!(loan.r#in(), "inside");
  assert_eq!(loan.r#match().code(), 20);
  assert_eq!(loan.r#match().label(), "arm");
  assert_eq!(loan.r#fn(), Some("call"));
  assert_eq!(loan.clone().into_type(), 10);
  assert_eq!(loan.clone().into_in(), "inside");
  assert_eq!(loan.clone().into_match().code(), 20);
  assert_eq!(loan.into_fn(), Some("call"));

  let partial: PartialRawsRef<'_> = brina::partial_decode(&bytes, &RawsSelector::ALL, &cx).unwrap();
  assert_eq!(partial.r#type(), Some(10));
  assert_eq!(partial.r#in(), Some("inside"));
  assert_eq!(partial.r#match().unwrap().code(), Some(20));
  assert_eq!(partial.r#fn(), Some("call"));
  assert_eq!(partial.clone().into_type(), Some(10));
  assert_eq!(partial.clone().into_in(), Some("inside"));
  assert_eq!(partial.clone().into_match().unwrap().code(), Some(20));
  assert_eq!(partial.into_fn(), Some("call"));
}
