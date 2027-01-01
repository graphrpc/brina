//! Regressions for selection by concrete interface type.
mod numbered_common;

use brina_family::{
  node::{NodeDispatch, NodeInterface, PartialNodeDispatch},
  node_selector::NodeSelector,
  numeric::Alpha,
};
use brina_proto::{
  brina::{Context, selector},
  context::Common,
  error::DecodeErrorKind,
  limits::{Budget, Limits},
  marker::InterfaceMarker,
  selector::{Merge, Selector},
};
use numbered_common::*;

type NodeMarker = InterfaceMarker<NodeDispatch>;

fn union<S: Merge>(mut left: S, right: S) -> S {
  left
    .merge(right, &mut Budget::default())
    .expect("selector union");
  left
}

#[test]
fn unknown_type_all_roundtrips_and_projects_common_fields() {
  let cx = Context::default();
  let bytes = [7, 5, 8, 1, 16, 42, 24, 9];
  let whole: NodeDispatch = read::<NodeMarker, _>(&bytes, &cx).unwrap();
  let (sigma, r1) = selector::decode::<NodeSelector>(&[7, 5, 2, 0], &cx).unwrap();
  let (tau, r2) = selector::decode::<NodeSelector>(&[4], &cx).unwrap();
  assert!(r1.is_none() && r2.is_none());
  let merged = union(sigma.clone(), tau.clone());
  assert_eq!(merged, union(tau.clone(), sigma.clone()));
  assert!(sigma.is_subset_of(&merged) && tau.is_subset_of(&merged));
  assert_eq!(selector::to_vec(&merged).unwrap(), [7, 5, 6, 1]);
  let through = |sel: &NodeSelector| project::<NodeMarker, _>(&whole, sel, &cx);
  assert_eq!(through(&sigma), [1, 5]);
  assert_eq!(through(&tau), [3, 5, 24, 9]);
  assert_eq!(through(&merged), [5, 5, 8, 1, 24, 9]);
  let part: PartialNodeDispatch = part::<NodeMarker, _>(&bytes, &merged, &cx).unwrap();
  assert_eq!((part.id(), part.code()), (Some(1), Some(9)));
  let PartialNodeDispatch::Unknown(value) = part else {
    panic!("expected unknown type");
  };
  assert!(value.body().is_none());
  let (again, report) =
    selector::decode::<NodeSelector>(&selector::to_vec(&merged).unwrap(), &cx).unwrap();
  assert!(report.is_none());
  assert_eq!(again, merged);
  assert_eq!(through(&again), [5, 5, 8, 1, 24, 9]);
  let (all, report) = selector::decode::<NodeSelector>(&[7, 5, 2, 1], &cx).unwrap();
  assert!(report.is_none());
  assert_eq!(selector::to_vec(&all).unwrap(), [7, 5, 2, 1]);
  assert_eq!(through(&all), [5, 5, 8, 1, 24, 9]);
  let mut flipped = all;
  flipped.flip();
  assert!(flipped.common_for_unknown(5).is_none());
}

#[test]
fn selector_lookup_scales_for_known_and_unknown_values() {
  let cx = Context::default();
  let known: NodeDispatch = NodeDispatch::Alpha(Alpha {
    id: 5,
    extra: 6,
    code: 7,
  });
  let known_wire = write::<NodeMarker, _>(&known, &cx).unwrap();
  let unknown_wire = [8, 0xe8, 0x07, 8, 5, 16, 42, 24, 9];
  let unknown: NodeDispatch = read::<NodeMarker, _>(&unknown_wire, &cx).unwrap();
  let counts: &[u32] = if cfg!(miri) {
    &[0, 16, 64]
  } else {
    &[0, 25_000, 50_000, 100_000, 200_000, 400_000]
  };
  let rounds = if cfg!(miri) { 4 } else { 2_000 };
  for &named in counts {
    let mut input = Vec::new();
    if named > 0 {
      let mut x = (u64::from(named) << 2) | 3;
      while x >= 0x80 {
        input.push(x as u8 | 0x80);
        x >>= 7;
      }
      input.push(x as u8);
      input.extend([0xe8, 0x07]);
      input.extend(std::iter::repeat_n(1_u8, named as usize - 1));
    }
    input.push(2);
    input.extend(std::iter::repeat_n(0_u8, named as usize));
    let (selector, report) = selector::decode::<NodeSelector>(&input, &cx).unwrap();
    assert!(report.is_none());
    assert_eq!(selector::to_vec(&selector).unwrap(), input);
    for _ in 0..rounds {
      assert_eq!(
        project::<NodeMarker, _>(&known, &selector, &cx),
        [4, 0xac, 0x02, 8, 5]
      );
      let actual: PartialNodeDispatch = part::<NodeMarker, _>(&known_wire, &selector, &cx).unwrap();
      assert_eq!((actual.id(), actual.code()), (Some(5), None));
      let PartialNodeDispatch::Alpha(actual) = actual else {
        panic!("expected alpha");
      };
      assert_eq!(actual.extra, None);
      let expected_unknown: &[u8] = if named == 0 {
        &[4, 0xe8, 0x07, 8, 5]
      } else {
        &[2, 0xe8, 0x07]
      };
      assert_eq!(
        project::<NodeMarker, _>(&unknown, &selector, &cx),
        expected_unknown
      );
      let actual: PartialNodeDispatch =
        part::<NodeMarker, _>(&unknown_wire, &selector, &cx).unwrap();
      assert_eq!(
        (actual.id(), actual.code()),
        (if named == 0 { Some(5) } else { None }, None)
      );
      let PartialNodeDispatch::Unknown(actual) = actual else {
        panic!("expected unknown");
      };
      assert!(actual.body().is_none());
    }
  }
}

#[test]
fn invalid_rows_are_refused_before_memory_limits() {
  let none = Context::default()
    .with_common(Common::default().with_limits(Limits::default().with_element_memory(0)));
  let inputs: &[(&[u8], DecodeErrorKind, usize)] = &[
    (&[7, 5, 0, 0], DecodeErrorKind::InvalidSelector, 3),
    (&[7, 5, 1, 1], DecodeErrorKind::InvalidSelector, 3),
    (&[7, 0xac, 2, 0, 0], DecodeErrorKind::InvalidSelector, 4),
    (&[7, 0xac, 2, 1, 1], DecodeErrorKind::InvalidSelector, 4),
    (&[7, 5, 2, 7, 6, 2, 4], DecodeErrorKind::InvalidSelector, 3),
    (&[7, 0xac, 2, 2], DecodeErrorKind::UnexpectedEnd, 4),
    (&[7, 0xac, 2, 2, 7], DecodeErrorKind::InvalidSelector, 4),
  ];
  for &(input, kind, offset) in inputs {
    for cx in [&Context::default(), &none] {
      let error = selector::decode::<NodeSelector>(input, cx).unwrap_err();
      assert_eq!(
        (error.kind(), error.offset()),
        (kind, offset),
        "{input:02x?}"
      );
    }
  }
}

brina_proto::message_selector! {
  /// A message with one field that holds a node.
  tagged pub HolderSelector [; A] HolderIndex 1 {
    node want_node set_node set_node_in: NodeSelector<A> = Node 0,
  }
}

#[test]
fn merging_interface_parts_canonicalizes_whole() {
  let cx = Context::default();
  let (a, ra) = selector::decode::<HolderSelector>(&[5, 1, 7, 5, 1, 0], &cx).unwrap();
  let (b, rb) = selector::decode::<HolderSelector>(&[5, 1, 2], &cx).unwrap();
  assert!(ra.is_none() && rb.is_none());
  let merged = union(a.clone(), b.clone());
  let whole = HolderSelector::of(&[HolderIndex::Node]);
  assert_eq!(merged, whole);
  assert!(whole.is_subset_of(&merged) && merged.is_subset_of(&whole));
  let wire = selector::to_vec(&merged).unwrap();
  assert_eq!(wire, [2]);
  let (again, report) = selector::decode::<HolderSelector>(&wire, &cx).unwrap();
  assert!(report.is_none());
  assert_eq!(again, merged);
}

#[test]
fn failed_selector_read_leaves_writable_selector() {
  use brina_proto::{
    brina::{Reader, selector::ReadSelector},
    context::DecodeCx,
  };
  let cx = Context::default();
  let input = [0x0f_u8, 5, 1, 1, 2, 0, 0];
  let (_, mut report) =
    selector::decode_in::<(), _>(&[1], &cx, brina_proto::alloc::Global).unwrap();
  let mut sel = NodeSelector::<brina_proto::alloc::Global>::ALL;
  let mut reader = Reader::new(&input);
  let error = sel
    .read(&mut reader, &mut report, &mut DecodeCx::new(&cx))
    .unwrap_err();
  assert_eq!(
    (error.kind(), error.offset()),
    (DecodeErrorKind::UnexpectedEnd, 7)
  );
  assert!(sel.is_none());
  let wire = selector::to_vec(&sel).unwrap();
  assert_eq!(wire, [0]);
  let (again, report) = selector::decode::<NodeSelector>(&wire, &cx).unwrap();
  assert!(report.is_none());
  assert_eq!(again, sel);
}

mod nested {
  use brina_family::{
    media::{Media, MediaSelector},
    node::NodeDispatch,
    node_selector::NodeSelector,
  };
  use brina_proto::{
    brina::{Pass, Whole, WriteFields, field::Head},
    marker::{InterfaceMarker, ObjectMarker, UnionMarker},
    shape::{Message, Never, Selectable, ascending},
  };
  pub type MediaMarker = UnionMarker<Media>;
  pub type NodeMarker = InterfaceMarker<NodeDispatch>;

  brina_proto::message_selector! {
    tagged pub InnerSelector [; A] InnerIndex 1 {
      media want_media set_media set_media_in: MediaSelector = Media 0,
      node want_node set_node set_node_in: NodeSelector<A> = Node 1,
    }
  }
  brina_proto::message_selector! {
    tagged pub OuterSelector [; A] OuterIndex 1 {
      inner want_inner set_inner set_inner_in: InnerSelector<A> = Inner 0,
    }
  }
  pub struct Inner {
    pub media: Media,
    pub node: NodeDispatch,
  }
  pub struct Outer {
    pub inner: Inner,
  }
  impl Selectable for Inner {
    type Selector = InnerSelector;
    type Null = Never;
  }
  impl Message for Inner {
    type Index = InnerIndex;
    const NAME: &'static str = "Inner";
    const TAGS: &'static [u32] = ascending(&[1, 2]);
    fn selects(sel: &Self::Selector, field: Self::Index) -> bool {
      sel.contains(field)
    }
  }
  impl Whole for Inner {
    type Selector = InnerSelector;
  }
  impl WriteFields<InnerSelector> for Inner {
    fn write_fields<P: Pass>(&self, sel: &InnerSelector, to: &mut P) -> Result<(), P::Stop> {
      to.field::<MediaMarker, _>(
        &Head::field::<MediaMarker>(1),
        Some(&self.media),
        sel.want_media(),
      )?;
      to.field::<NodeMarker, _>(
        &Head::field::<NodeMarker>(2),
        Some(&self.node),
        sel.want_node(),
      )
    }
  }
  brina_proto::brina_codec! { message [] Inner; }
  impl Whole for Outer {
    type Selector = OuterSelector;
  }
  impl WriteFields<OuterSelector> for Outer {
    fn write_fields<P: Pass>(&self, sel: &OuterSelector, to: &mut P) -> Result<(), P::Stop> {
      to.field::<ObjectMarker<Inner>, _>(
        &Head::field::<ObjectMarker<Inner>>(1),
        Some(&self.inner),
        sel.want_inner(),
      )
    }
  }
}

#[test]
fn nested_projection_omits_opaque_bodies() {
  use brina_proto::brina::{Projection, to_vec};
  use nested::*;
  let cx = Context::default();
  let media =
    brina_family::media::Media::unknown(7, packvec::Bytes::copy_from_slice(&[8, 1])).unwrap();
  let node: NodeDispatch =
    read::<nested::NodeMarker, _>(&[7, 5, 8, 1, 16, 42, 24, 9], &cx).unwrap();
  let outer = Outer {
    inner: Inner { media, node },
  };
  let whole = to_vec(&outer, &cx).unwrap();
  let everything = to_vec(&Projection::new(&outer, &OuterSelector::ALL), &cx).unwrap();
  let field = to_vec(
    &Projection::new(&outer, &OuterSelector::of(&[OuterIndex::Inner])),
    &cx,
  )
  .unwrap();
  let mut part = OuterSelector::none();
  part
    .set_inner(InnerSelector::of(&[InnerIndex::Media, InnerIndex::Node]))
    .unwrap();
  let named = to_vec(&Projection::new(&outer, &part), &cx).unwrap();
  let want = [
    0x0a, 0x0a, 0x0a, 0x01, 0x07, 0x12, 0x05, 0x05, 0x08, 0x01, 0x18, 0x09,
  ];
  assert_eq!(
    whole,
    [
      0x0a, 0x0e, 0x0a, 0x03, 0x07, 0x08, 0x01, 0x12, 0x07, 0x05, 0x08, 0x01, 0x10, 0x2a, 0x18,
      0x09
    ]
  );
  assert_eq!(everything, want);
  assert_eq!(field, want);
  assert_eq!(named, want);
}

fn selector_in<'a>(wire: &[u8], arena: &'a heap::Arena) -> NodeSelector<&'a heap::Arena> {
  let (selector, report) =
    selector::decode_in::<NodeSelector<&heap::Arena>, _>(wire, &Context::default(), arena).unwrap();
  assert!(report.is_none());
  selector
}

#[test]
fn selector_clone_obeys_budget_and_uses_requested_allocator() {
  use brina_proto::{error::MergeError, selector::TryCloneIn};
  let source_arena = heap::Arena::new();
  let source = selector_in(&[15, 5, 1, 1, 2, 0, 0, 0], &source_arena);
  let before = selector::to_vec(&source).unwrap();
  let source_asks = source_arena.asked();

  let destination = heap::Arena::new();
  let mut budget = Budget::new_in(Limits::default(), &destination);
  let copied = heap::without_heap(|| source.try_clone_in(&mut budget)).unwrap();
  let required = destination.given();
  assert!(required > 0);
  assert_eq!(source_arena.asked(), source_asks);
  assert_eq!(selector::to_vec(&copied).unwrap(), before);
  drop(copied);
  assert!(destination.is_even());

  let exact = heap::Arena::new();
  let mut budget = Budget::new_in(Limits::default().with_element_memory(required), &exact);
  let copied = heap::without_heap(|| source.try_clone_in(&mut budget)).unwrap();
  assert_eq!(selector::to_vec(&copied).unwrap(), before);
  drop(copied);
  assert!(exact.is_even());

  let short = heap::Arena::new();
  let mut budget = Budget::new_in(Limits::default().with_element_memory(required - 1), &short);
  let result = heap::without_heap(|| source.try_clone_in(&mut budget));
  assert!(matches!(result, Err(MergeError::MemoryLimit)));
  assert_eq!(short.asked(), 0);
  assert_eq!(selector::to_vec(&source).unwrap(), before);

  let denied = heap::Arena::granting(0);
  let mut budget = Budget::new_in(Limits::default(), &denied);
  let result = heap::without_heap(|| source.try_clone_in(&mut budget));
  assert!(matches!(result, Err(MergeError::OutOfMemory)));
  assert!(denied.asked() > 0);
  assert_eq!(selector::to_vec(&source).unwrap(), before);
}

#[test]
fn selector_merge_respects_allocation_and_refusal_boundaries() {
  use brina_proto::error::MergeError;
  const LEFT: &[u8] = &[7, 5, 2, 0];
  const RIGHT: &[u8] = &[19, 6, 1, 1, 1, 2, 0, 0, 0, 0];
  const UNION: &[u8] = &[23, 5, 1, 1, 1, 1, 2, 1, 1, 1, 1, 1];
  let left_arena = heap::Arena::new();
  let right_arena = heap::Arena::new();
  let destination = heap::Arena::new();
  let short = heap::Arena::new();
  let denied = heap::Arena::granting(0);
  let exact = heap::Arena::new();
  let spare_denied = heap::Arena::granting(0);

  let mut left = selector_in(LEFT, &left_arena);
  let right = selector_in(RIGHT, &right_arena);
  let left_asks = left_arena.asked();
  let right_asks = right_arena.asked();
  let mut budget = Budget::new_in(Limits::default(), &destination);
  let result = heap::without_heap(|| left.merge(right, &mut budget));
  assert!(result.is_ok());
  assert_eq!(selector::to_vec(&left).unwrap(), UNION);
  assert_eq!(
    (left_arena.asked(), right_arena.asked()),
    (left_asks, right_asks)
  );
  let required = destination.given();
  assert!(required > 0);
  drop(left);
  assert!(destination.is_even());

  let mut left = selector_in(LEFT, &left_arena);
  let right = selector_in(RIGHT, &right_arena);
  let mut budget = Budget::new_in(Limits::default().with_element_memory(required - 1), &short);
  let result = heap::without_heap(|| left.merge(right, &mut budget));
  assert!(matches!(result, Err(MergeError::MemoryLimit)));
  assert_eq!(short.asked(), 0);
  assert_eq!(selector::to_vec(&left).unwrap(), LEFT);

  let mut left = selector_in(LEFT, &left_arena);
  let right = selector_in(RIGHT, &right_arena);
  let mut budget = Budget::new_in(Limits::default(), &denied);
  let result = heap::without_heap(|| left.merge(right, &mut budget));
  assert!(matches!(result, Err(MergeError::OutOfMemory)));
  assert!(denied.asked() > 0);
  assert_eq!(selector::to_vec(&left).unwrap(), LEFT);

  let mut left = selector_in(LEFT, &left_arena);
  let right = selector_in(RIGHT, &right_arena);
  let mut budget = Budget::new_in(Limits::default().with_element_memory(required), &exact);
  let result = heap::without_heap(|| left.merge(right, &mut budget));
  assert!(result.is_ok());
  assert_eq!(selector::to_vec(&left).unwrap(), UNION);
  drop(left);
  assert!(exact.is_even());

  // The known row is normalized away, leaving room for one more named type.
  let mut left = selector_in(&[11, 5, 0xa7, 2, 2, 0, 2], &left_arena);
  let right = selector_in(&[7, 6, 2, 0], &right_arena);
  let left_asks = left_arena.asked();
  let right_asks = right_arena.asked();
  let mut budget = Budget::new_in(Limits::default().with_element_memory(0), &spare_denied);
  let result = heap::without_heap(|| left.merge(right, &mut budget));
  assert!(result.is_ok());
  assert_eq!(spare_denied.asked(), 0);
  assert_eq!(
    (left_arena.asked(), right_arena.asked()),
    (left_asks, right_asks)
  );
  assert_eq!(selector::to_vec(&left).unwrap(), [11, 5, 1, 2, 1, 1]);
}

#[test]
fn borrowed_selector_merge_keeps_source_and_uses_only_needed_memory() {
  use brina_proto::{error::MergeError, selector::MergeRef};
  const LEFT: &[u8] = &[7, 5, 2, 0];
  const RIGHT: &[u8] = &[19, 6, 1, 1, 1, 2, 0, 0, 0, 0];
  const UNION: &[u8] = &[23, 5, 1, 1, 1, 1, 2, 1, 1, 1, 1, 1];
  let left_arena = heap::Arena::new();
  let right_arena = heap::Arena::new();
  let denied = heap::Arena::granting(0);
  let destination = heap::Arena::new();
  let spare_denied = heap::Arena::granting(0);
  let right = selector_in(RIGHT, &right_arena);
  let right_before = selector::to_vec(&right).unwrap();
  let right_asks = right_arena.asked();

  let mut left = selector_in(LEFT, &left_arena);
  let mut budget = Budget::new_in(Limits::default(), &denied);
  let result = heap::without_heap(|| left.merge_ref(&right, &mut budget));
  assert!(matches!(result, Err(MergeError::OutOfMemory)));
  assert_eq!(selector::to_vec(&left).unwrap(), LEFT);
  assert_eq!(selector::to_vec(&right).unwrap(), right_before);
  assert_eq!(right_arena.asked(), right_asks);

  let mut left = selector_in(LEFT, &left_arena);
  let mut budget = Budget::new_in(Limits::default(), &destination);
  let result = heap::without_heap(|| left.merge_ref(&right, &mut budget));
  assert!(result.is_ok());
  assert_eq!(selector::to_vec(&left).unwrap(), UNION);
  assert_eq!(selector::to_vec(&right).unwrap(), right_before);
  assert_eq!(right_arena.asked(), right_asks);
  drop(left);
  assert!(destination.is_even());

  let mut left = selector_in(&[11, 5, 0xa7, 2, 2, 0, 2], &left_arena);
  let right = selector_in(&[7, 6, 2, 0], &right_arena);
  let right_before = selector::to_vec(&right).unwrap();
  let left_asks = left_arena.asked();
  let right_asks = right_arena.asked();
  let mut budget = Budget::new_in(Limits::default().with_element_memory(0), &spare_denied);
  let result = heap::without_heap(|| left.merge_ref(&right, &mut budget));
  assert!(result.is_ok());
  assert_eq!(spare_denied.asked(), 0);
  assert_eq!(
    (left_arena.asked(), right_arena.asked()),
    (left_asks, right_asks)
  );
  assert_eq!(selector::to_vec(&left).unwrap(), [11, 5, 1, 2, 1, 1]);
  assert_eq!(selector::to_vec(&right).unwrap(), right_before);

  // The eight distinct input ids normalize to four rows, which fit in the left array.
  let cases: &[(&[u8], &[u8], &[u8])] = &[
    (
      &[19, 4, 5, 5, 5, 0, 1, 1, 1, 1],
      &[23, 3, 2, 3, 1, 13, 1, 0, 0, 0, 0, 0],
      &[19, 3, 2, 3, 14, 1, 0, 0, 0, 0],
    ),
    (
      &[19, 7, 5, 5, 5, 0, 1, 1, 1, 1],
      &[23, 4, 13, 1, 3, 2, 1, 0, 0, 0, 0, 0],
      &[19, 4, 14, 3, 2, 1, 0, 0, 0, 0],
    ),
  ];
  for &(left_wire, right_wire, expected) in cases {
    let denied = heap::Arena::granting(0);
    let mut left = selector_in(left_wire, &left_arena);
    let right = selector_in(right_wire, &right_arena);
    let left_asks = left_arena.asked();
    let right_asks = right_arena.asked();
    let mut budget = Budget::new_in(Limits::default().with_element_memory(0), &denied);
    let result = heap::without_heap(|| left.merge_ref(&right, &mut budget));
    assert!(result.is_ok());
    assert_eq!(denied.asked(), 0);
    assert_eq!(
      (left_arena.asked(), right_arena.asked()),
      (left_asks, right_asks)
    );
    assert_eq!(selector::to_vec(&left).unwrap(), expected);
    assert_eq!(selector::to_vec(&right).unwrap(), right_wire);
  }
}

#[test]
fn projection_flag_restores_after_success_and_error() {
  use brina_family::media::Media;
  use brina_proto::{
    brina::{Body, Out, Projection, encode},
    context::{SizeCx, WriteCx},
    error::EncodeError,
  };
  use core::mem::MaybeUninit;
  use nested::*;

  let cx = Context::default();
  let media = Media::unknown(7, packvec::Bytes::copy_from_slice(&[8, 1])).unwrap();
  let node: NodeDispatch =
    read::<nested::NodeMarker, _>(&[7, 5, 8, 1, 16, 42, 24, 9], &cx).unwrap();
  let outer = Outer {
    inner: Inner {
      media: media.clone(),
      node: node.clone(),
    },
  };

  let mut size_cx = SizeCx::new(&cx);
  assert!(!size_cx.projects());
  let projected_len = Projection::new(&outer, &OuterSelector::ALL).body_len(&mut size_cx);
  assert!(!size_cx.projects());

  // Successful projection restores the flag to false on WriteCx.
  let mut write_cx = WriteCx::after(size_cx).unwrap();
  assert!(!write_cx.projects());
  let mut buf = [0_u8; 64];
  let mut out = Out::new(&mut buf);
  Projection::new(&outer, &OuterSelector::ALL)
    .encode_body(&mut out, &mut write_cx)
    .unwrap();
  assert_eq!(out.finish().len(), projected_len);
  assert!(!write_cx.projects());

  // NoRoom error during a projection still restores `projects()` to false.
  let mut write_cx = WriteCx::new(&cx);
  let mut tiny = [0_u8; 2];
  let mut small_out = Out::new(&mut tiny);
  let err = Projection::new(&outer, &OuterSelector::ALL)
    .encode_body(&mut small_out, &mut write_cx)
    .unwrap_err();
  assert!(matches!(err, EncodeError::NoRoom(_)));
  assert!(!write_cx.projects());

  // InvalidMember error during a projection also restores `projects()` to false.
  let bad_outer = Outer {
    inner: Inner {
      media: Media::Unknown(1, packvec::Bytes::copy_from_slice(&[8, 1])),
      node: node.clone(),
    },
  };
  let mut big = [0_u8; 64];
  let mut big_out = Out::new(&mut big);
  let err = Projection::new(&bad_outer, &OuterSelector::ALL)
    .encode_body(&mut big_out, &mut write_cx)
    .unwrap_err();
  assert_eq!(err, EncodeError::InvalidMember);
  assert!(!write_cx.projects());

  // Reusing the same WriteCx after errors still writes unknown union and interface bodies whole.
  let mut whole_media_buf = [0_u8; 32];
  let mut media_out = Out::new(&mut whole_media_buf);
  media.encode_body(&mut media_out, &mut write_cx).unwrap();
  assert_eq!(media_out.finish(), [7, 8, 1]);

  let mut whole_node_buf = [0_u8; 32];
  let mut node_out = Out::new(&mut whole_node_buf);
  node.encode_body(&mut node_out, &mut write_cx).unwrap();
  assert_eq!(node_out.finish(), [5, 8, 1, 16, 42, 24, 9]);

  // Direct `encode` into stack memory matches whole vs projected lengths.
  let mut stack = [MaybeUninit::uninit(); 64];
  assert_eq!(
    encode(
      &Projection::new(&outer, &OuterSelector::ALL),
      &mut stack,
      &cx
    )
    .unwrap()
    .len(),
    projected_len
  );
}

#[test]
fn node_selector_superfluous_known_row_round_trips_canonically() {
  let cx = Context::default();
  // By-type selector with 1 type (300 = Alpha), common = {id} (0x04), Alpha row = {id} (0x08).
  let input = [0x07, 0xac, 0x02, 0x04, 0x08];
  let (sel, unknown) = selector::decode::<NodeSelector>(&input, &cx).unwrap();
  assert!(unknown.is_none());
  let written = selector::to_vec(&sel).unwrap();
  assert_eq!(written, [0x04]);
  let (again, rest) = selector::decode::<NodeSelector>(&written, &cx).unwrap();
  assert!(rest.is_none());
  assert_eq!(again, sel);
  assert_eq!(selector::to_vec(&again).unwrap(), written);
}

mod recursive_interface {
  use brina_proto::{
    alloc::{Allocator, Global},
    brina::{
      Brina, Out, Reader,
      selector::{ReadSelector, UnknownPart, WireSelector},
    },
    context::DecodeCx,
    error::{DecodeError, EncodeError, MergeError},
    limits::Budget,
    selector::{Merge, MergeRef, Part, Selector, TryCloneIn, Want},
  };

  const A_ID: u32 = 300;
  const B_ID: u32 = 301;

  brina_proto::message_selector! {
    tagged pub CommonSel [] CommonIndex 1 {
      parent want_parent set_parent: RecNodeSel = Parent 0,
      id want_id set_id: () = Id 1,
    }
  }

  brina_proto::message_selector! {
    tagged pub AlphaSel [] AlphaIndex 1 {
      parent want_parent set_parent: RecNodeSel = Parent 0,
      extra want_extra set_extra: () = Extra 1,
      id want_id set_id: () = Id 2,
    }
  }

  brina_proto::message_selector! {
    tagged pub BetaSel [] BetaIndex 1 {
      parent want_parent set_parent: RecNodeSel = Parent 0,
      id want_id set_id: () = Id 1,
      extra want_extra set_extra: () = Extra 2,
    }
  }

  #[derive(Clone, Debug, PartialEq, Eq, Hash)]
  enum Row {
    Alpha(AlphaSel),
    Beta(BetaSel),
  }

  impl Row {
    fn len(&self) -> usize {
      match self {
        Self::Alpha(s) => s.encoded_len(),
        Self::Beta(s) => s.encoded_len(),
      }
    }
    fn write(&self, out: &mut Out<'_>) -> Result<(), EncodeError> {
      match self {
        Self::Alpha(s) => s.write(out),
        Self::Beta(s) => s.write(out),
      }
    }
    fn says_nothing(&self) -> bool {
      match self {
        Self::Alpha(s) => s.says_nothing(),
        Self::Beta(s) => s.says_nothing(),
      }
    }
    fn within(&self, other: &Self) -> bool {
      match (self, other) {
        (Self::Alpha(a), Self::Alpha(b)) => a.is_subset_of(b),
        (Self::Beta(a), Self::Beta(b)) => a.is_subset_of(b),
        _ => false,
      }
    }
  }

  #[derive(Clone, Debug, PartialEq, Eq, Hash)]
  pub struct RecNodeSel {
    pub common: CommonSel,
    pub own: u8,
    entries: Option<Vec<(u32, Row)>>,
  }

  fn project(common: &CommonSel, own: u8, id: u32) -> Option<Row> {
    match id {
      A_ID => {
        if common.is_all() {
          return Some(Row::Alpha(AlphaSel::ALL));
        }
        let mut row = AlphaSel::NONE;
        match common.want_parent() {
          Want::None => {}
          Want::All => row.insert(AlphaIndex::Parent),
          Want::Part(p) => row.set_parent(p.clone()).unwrap(),
        }
        if common.contains(CommonIndex::Id) {
          row.insert(AlphaIndex::Id);
        }
        if own & 1 != 0 {
          row.insert(AlphaIndex::Extra);
        }
        Some(Row::Alpha(row))
      }
      B_ID => {
        if common.is_all() {
          return Some(Row::Beta(BetaSel::ALL));
        }
        let mut row = BetaSel::NONE;
        match common.want_parent() {
          Want::None => {}
          Want::All => row.insert(BetaIndex::Parent),
          Want::Part(p) => row.set_parent(p.clone()).unwrap(),
        }
        if common.contains(CommonIndex::Id) {
          row.insert(BetaIndex::Id);
        }
        if own & 2 != 0 {
          row.insert(BetaIndex::Extra);
        }
        Some(Row::Beta(row))
      }
      _ => None,
    }
  }

  impl RecNodeSel {
    pub const fn common(common: CommonSel) -> Self {
      Self {
        common,
        own: 0,
        entries: None,
      }
    }

    fn entries(&self) -> core::slice::Iter<'_, (u32, Row)> {
      self.entries.as_deref().unwrap_or(&[]).iter()
    }

    fn wire_rows(&self) -> impl Iterator<Item = (u32, Row)> + '_ {
      let common_nothing = self.common.says_nothing();
      let mut entries = self.entries().peekable();
      let mut known = [A_ID, B_ID].into_iter().peekable();
      core::iter::from_fn(move || {
        loop {
          let next_e = entries.peek().map(|(id, _)| *id);
          let next_k = known.peek().copied();
          let id = match (next_e, next_k) {
            (None, None) => return None,
            (Some(a), None) | (None, Some(a)) => a,
            (Some(a), Some(b)) => a.min(b),
          };
          let entry = if next_e == Some(id) {
            entries.next()
          } else {
            None
          };
          if next_k == Some(id) {
            known.next();
          }
          if entry.is_none() && (self.own & if id == A_ID { 1 } else { 2 }) == 0 {
            continue;
          }
          let row = entry
            .map(|(_, r)| r.clone())
            .or_else(|| project(&self.common, self.own, id))
            .expect("candidate");
          let redundant = project(&self.common, 0, id).as_ref() == Some(&row)
            || (common_nothing && row.says_nothing());
          if !redundant {
            return Some((id, row));
          }
        }
      })
    }
  }

  impl Selector for RecNodeSel {
    const ALL: Self = Self {
      common: CommonSel::ALL,
      own: 0,
      entries: None,
    };
    type Held<B: Allocator + Clone> = Part<Self, B>;
    fn is_all(&self) -> bool {
      self.common.is_all() && self.entries.is_none()
    }
    fn is_none(&self) -> bool {
      self.common.is_none() && self.own == 0 && self.entries.is_none()
    }
    fn flip(&mut self) {
      self.common.flip();
    }
    fn is_subset_of(&self, wider: &Self) -> bool {
      if !self.common.is_subset_of(&wider.common) {
        return false;
      }
      let own_bits = self.own | wider.own;
      let mut left = self.entries().peekable();
      let mut right = wider.entries().peekable();
      let mut checked = 0_u8;
      while left.peek().is_some() || right.peek().is_some() {
        let id = match (left.peek(), right.peek()) {
          (Some((a, _)), Some((b, _))) => (*a).min(*b),
          (Some((a, _)), None) => *a,
          (None, Some((b, _))) => *b,
          (None, None) => unreachable!(),
        };
        let a = if left.peek().is_some_and(|(i, _)| *i == id) {
          left.next()
        } else {
          None
        };
        let b = if right.peek().is_some_and(|(i, _)| *i == id) {
          right.next()
        } else {
          None
        };
        let bit = if id == A_ID { 1 } else { 2 };
        checked |= bit;
        let l = a
          .map(|(_, r)| r.clone())
          .or_else(|| project(&self.common, self.own, id))
          .unwrap();
        let r = b
          .map(|(_, r)| r.clone())
          .or_else(|| project(&wider.common, wider.own, id))
          .unwrap();
        if !l.within(&r) {
          return false;
        }
      }
      let remaining = own_bits & !checked;
      for (id, bit) in [(A_ID, 1_u8), (B_ID, 2_u8)] {
        if remaining & bit != 0
          && !project(&self.common, self.own, id)
            .unwrap()
            .within(&project(&wider.common, wider.own, id).unwrap())
        {
          return false;
        }
      }
      true
    }
  }

  fn varint_len(mut n: u64) -> usize {
    let mut len = 1;
    while n >= 128 {
      n >>= 7;
      len += 1;
    }
    len
  }

  impl Merge for RecNodeSel {
    fn merge(&mut self, other: Self, budget: &mut Budget) -> Result<(), MergeError> {
      self.common.merge(other.common, budget)
    }
  }

  impl MergeRef for RecNodeSel {
    fn merge_ref(&mut self, other: &Self, budget: &mut Budget) -> Result<(), MergeError> {
      self.common.merge_ref(&other.common, budget)
    }
  }

  impl TryCloneIn for RecNodeSel {
    type Output = Self;
    fn try_clone_into(
      &self,
      output: &mut Self::Output,
      budget: &mut Budget,
    ) -> Result<(), MergeError> {
      let mut common = CommonSel::NONE;
      self.common.try_clone_into(&mut common, budget)?;
      *output = Self {
        common,
        own: self.own,
        entries: self.entries.clone(),
      };
      Ok(())
    }
  }

  impl WireSelector for RecNodeSel {
    fn encoded_len(&self) -> usize {
      let mut count = 0_u64;
      let mut prev = 0_u32;
      let mut len = self.common.encoded_len();
      for (id, row) in self.wire_rows() {
        count += 1;
        len = len
          .saturating_add(varint_len(u64::from(id - prev)))
          .saturating_add(row.len());
        prev = id;
      }
      if count == 0 {
        len
      } else {
        len.saturating_add(varint_len((count << 2) | 3))
      }
    }
    fn write(&self, out: &mut Out<'_>) -> Result<(), EncodeError> {
      let count = self.wire_rows().count();
      if count == 0 {
        return self.common.write(out);
      }
      out.varint64(((count as u64) << 2) | 3)?;
      let mut prev = 0_u32;
      for (id, _) in self.wire_rows() {
        out.varint32(id - prev)?;
        prev = id;
      }
      self.common.write(out)?;
      for (_, row) in self.wire_rows() {
        row.write(out)?;
      }
      Ok(())
    }
    fn says_nothing(&self) -> bool {
      self.common.says_nothing() && self.wire_rows().next().is_none()
    }
  }

  impl ReadSelector<Global> for RecNodeSel {
    fn read(
      &mut self,
      r: &mut Reader<'_>,
      unknown: &mut UnknownPart<Global>,
      cx: &mut DecodeCx<'_, Brina, Global>,
    ) -> Result<(), DecodeError> {
      self.own = 0;
      self.entries = None;
      self.common.read(r, unknown, cx)
    }
  }
}

#[test]
fn recursive_interface_selector_60_levels_deep_is_linear() {
  use brina_proto::brina::selector::WireSelector;
  use recursive_interface::*;

  let build = |depth: usize, leaf: CommonSel| {
    let mut current = RecNodeSel::common(leaf);
    for _ in 0..depth {
      let mut next = CommonSel::NONE;
      next.set_parent(current).unwrap();
      current = RecNodeSel::common(next);
    }
    current
  };

  let deep = build(60, CommonSel::of(&[CommonIndex::Id]));
  let wider = build(60, CommonSel::ALL);
  let narrower = build(60, CommonSel::NONE);

  // 60 levels of `[0x05, 0x01]` followed by `[0x04]` = 121 bytes.
  assert_eq!(deep.encoded_len(), 121);
  let wire = selector::to_vec(&deep).unwrap();
  let mut expected = Vec::with_capacity(121);
  for _ in 0..60 {
    expected.extend_from_slice(&[0x05, 0x01]);
  }
  expected.push(0x04);
  assert_eq!(wire, expected);

  assert!(deep.is_subset_of(&deep));
  assert!(deep.is_subset_of(&wider));
  assert!(narrower.is_subset_of(&deep));
  assert!(!deep.is_subset_of(&narrower));
  assert!(!wider.is_subset_of(&deep));

  let mut with_own = deep.clone();
  with_own.own = 1;
  let mut wider_with_own = wider.clone();
  wider_with_own.own = 1;
  assert!(deep.is_subset_of(&with_own));
  assert!(!with_own.is_subset_of(&deep));
  assert!(!with_own.is_subset_of(&wider));
  assert!(with_own.is_subset_of(&wider_with_own));
  assert!(with_own.is_subset_of(&RecNodeSel::ALL));
  assert!(!wider_with_own.is_subset_of(&with_own));
  assert_eq!(
    with_own.encoded_len(),
    selector::to_vec(&with_own).unwrap().len()
  );
}

#[test]
fn failed_by_type_read_clears_common_on_every_error_exit() {
  use brina_proto::{
    alloc::Global,
    brina::{Reader, selector::ReadSelector},
    context::DecodeCx,
  };

  let none_sel = || {
    let mut s = NodeSelector::<Global>::ALL;
    s.flip();
    s
  };

  let read_err = |initial: NodeSelector<Global>, input: &[u8], limits: Limits| {
    let cx = Context::default().with_common(Common::default().with_limits(limits));
    let (_, mut report) = selector::decode_in::<(), _>(&[1], &cx, Global).unwrap();
    let mut sel = initial;
    let mut reader = Reader::new(input);
    let err = sel
      .read(&mut reader, &mut report, &mut DecodeCx::new(&cx))
      .unwrap_err();
    assert!(
      sel.is_none(),
      "input {input:02x?} left non-empty selector {sel:?} after {err:?}"
    );
    assert_eq!(selector::to_vec(&sel).unwrap(), [0]);
    err
  };

  // All except Alpha with zero element memory: reading common `ALL` succeeds, then allocating
  // Alpha's exclusion fails; cleanup must clear common too rather than leaving `ALL`.
  for initial in [none_sel(), NodeSelector::ALL] {
    let err = read_err(
      initial,
      &[0x07, 0xac, 0x02, 0x01, 0x00],
      Limits::default().with_element_memory(0),
    );
    assert_eq!(err.kind(), DecodeErrorKind::MemoryLimit);
  }

  let fixed_cases: &[(&[u8], Limits, DecodeErrorKind)] = &[
    // Head / count / type-id list errors.
    (&[], Limits::default(), DecodeErrorKind::UnexpectedEnd),
    (&[0x80], Limits::default(), DecodeErrorKind::UnexpectedEnd),
    (&[0x03], Limits::default(), DecodeErrorKind::InvalidSelector),
    (&[0x07], Limits::default(), DecodeErrorKind::UnexpectedEnd),
    (
      &[0x07, 0x80],
      Limits::default(),
      DecodeErrorKind::UnexpectedEnd,
    ),
    (
      &[0x07, 0x00, 0x01, 0x00],
      Limits::default(),
      DecodeErrorKind::InvalidSelector,
    ),
    (
      &[0x0b, 0xff, 0xff, 0xff, 0xff, 0x0f, 0x01, 0x01, 0x00, 0x00],
      Limits::default(),
      DecodeErrorKind::IntegerOverflow,
    ),
    // Depth limit on entering by-type body.
    (
      &[0x07, 0x05, 0x01, 0x00],
      Limits::default().with_depth(0),
      DecodeErrorKind::DepthLimit,
    ),
    // Common selector read errors.
    (
      &[0x07, 0x05],
      Limits::default(),
      DecodeErrorKind::UnexpectedEnd,
    ),
    (
      &[0x07, 0x05, 0x03],
      Limits::default(),
      DecodeErrorKind::InvalidSelector,
    ),
    // Known-type row exits after `common = ALL` has already been read.
    (
      &[0x07, 0xac, 0x02, 0x01],
      Limits::default(),
      DecodeErrorKind::UnexpectedEnd,
    ),
    (
      &[0x07, 0xac, 0x02, 0x01, 0x07],
      Limits::default(),
      DecodeErrorKind::InvalidSelector,
    ),
    (
      &[0x07, 0xac, 0x02, 0x01, 0x01],
      Limits::default(),
      DecodeErrorKind::InvalidSelector,
    ),
    (
      &[0x07, 0xac, 0x02, 0x01, 0x80],
      Limits::default(),
      DecodeErrorKind::UnexpectedEnd,
    ),
    // Unknown-type row exits after `common = ALL` has already been read.
    (
      &[0x07, 0x05, 0x01],
      Limits::default(),
      DecodeErrorKind::UnexpectedEnd,
    ),
    (
      &[0x07, 0x05, 0x01, 0x03],
      Limits::default(),
      DecodeErrorKind::InvalidSelector,
    ),
    (
      &[0x07, 0x05, 0x01, 0x01],
      Limits::default(),
      DecodeErrorKind::InvalidSelector,
    ),
  ];

  for &(input, limits, expected_kind) in fixed_cases {
    for initial in [none_sel(), NodeSelector::ALL] {
      let err = read_err(initial, input, limits);
      assert_eq!(err.kind(), expected_kind, "input {input:02x?}");
    }
  }

  // Sweep element-memory budgets from zero until the first success so every allocation failure
  // exit (`read_known`, `unknown.push`, `exclude_unknown`, `others` report zero, and `put_header`)
  // is exercised and leaves an empty selector.
  let sweep_inputs: &[&[u8]] = &[
    &[0x07, 0xac, 0x02, 0x01, 0x00],
    &[0x07, 0x05, 0x01, 0x00],
    &[0x07, 0x05, 0x01, 0x04],
    &[0x07, 0x05, 0x10, 0x00],
  ];

  for &input in sweep_inputs {
    let mut saw_error = false;
    let mut saw_ok = false;
    for budget in 0..=1024 {
      let cx = Context::default()
        .with_common(Common::default().with_limits(Limits::default().with_element_memory(budget)));
      let (_, mut report) = selector::decode_in::<(), _>(&[1], &cx, Global).unwrap();
      let mut sel = NodeSelector::<Global>::ALL;
      let mut reader = Reader::new(input);
      match sel.read(&mut reader, &mut report, &mut DecodeCx::new(&cx)) {
        Ok(()) => {
          saw_ok = true;
          break;
        }
        Err(err) => {
          saw_error = true;
          assert_eq!(err.kind(), DecodeErrorKind::MemoryLimit);
          assert!(sel.is_none());
          assert_eq!(selector::to_vec(&sel).unwrap(), [0]);
        }
      }
    }
    assert!(
      saw_error && saw_ok,
      "budget sweep did not cross boundary for {input:02x?}"
    );
  }
}

#[test]
fn partial_selector_with_empty_known_child_roundtrips_canonical_bytes() {
  use brina_family::{comment::CommentSelector, thread::ThreadSelector, user::UserSelector};
  let cx = Context::default();
  // `0d 02 20` on `ThreadSelector`: `id` plus `owner` selecting only an unknown child bit.
  // In memory `owner` holds an empty child selector, while writing omits it (`[0x02]`).
  let input = [0x0d, 0x02, 0x20];
  let (sel, unknown) = selector::decode::<ThreadSelector>(&input, &cx).unwrap();
  assert!(!unknown.is_none());
  let written = selector::to_vec(&sel).unwrap();
  assert_ne!(written, input);
  assert_eq!(written, [0x02]);
  let (read, rest) = selector::decode::<ThreadSelector>(&written, &cx).unwrap();
  assert!(rest.is_none());
  assert_ne!(read, sel);
  assert_eq!(selector::to_vec(&read).unwrap(), written);

  let report = unknown.as_bytes();
  let (of_report, again) = selector::decode::<ThreadSelector>(report, &cx).unwrap();
  assert_eq!(selector::to_vec(&of_report).unwrap(), [0]);
  assert_eq!(again.as_bytes(), report);

  // Check the same invariant across all selectors exercised by the fuzz target.
  fn check<S: selector::ReadSelector + PartialEq + std::fmt::Debug>(input: &[u8], cx: &Context) {
    let Ok((sel, unknown)) = selector::decode::<S>(input, cx) else {
      return;
    };
    let written = selector::to_vec(&sel).unwrap();
    let (read, rest) = selector::decode::<S>(&written, cx).unwrap();
    assert!(rest.is_none());
    if unknown.is_none() {
      assert_eq!(read, sel);
    }
    assert_eq!(selector::to_vec(&read).unwrap(), written);
  }
  check::<UserSelector>(&input, &cx);
  check::<ThreadSelector>(&input, &cx);
  check::<CommentSelector>(&input, &cx);
  check::<NodeSelector>(&input, &cx);
}
