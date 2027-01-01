mod numbered_common;
use brina_family::{
  media::Media,
  node::{
    NodeDispatch, NodeDispatchRef, NodeInterface, PartialNodeDispatch, PartialNodeDispatchRef,
  },
  node_selector::NodeSelector,
  numeric::{Alpha, Beta, NodeFieldsIndex, NodeFieldsSelector},
};
use brina_proto::{
  context::DecodeCx,
  error::{CompleteError, DecodeErrorKind},
  limits::{Budget, Limits},
  marker::{InterfaceMarker, UnionMarker},
  selector::Selector,
  shape::{Complete, Shape},
  sheer::{Context, Flags, Reader, Sheer, selector},
};
use numbered_common::*;
type MediaMarker = UnionMarker<Media>;
type NodeMarker = InterfaceMarker<NodeDispatch>;

#[test]
fn interface_unknown_type_keeps_common_and_source() {
  let cx = Context::default();
  let bytes = [5, 5, 8, 1, 24, 9];
  let whole: NodeDispatch = read::<NodeMarker, _>(&bytes, &cx).unwrap();
  assert_eq!(write::<NodeMarker, _>(&whole, &cx).unwrap(), bytes);
  let dyn_node: &dyn NodeInterface = &whole;
  assert_eq!((dyn_node.id(), dyn_node.code()), (Some(1), Some(9)));
  let fields = NodeFieldsSelector::of(&[NodeFieldsIndex::Id]);
  let sel = NodeSelector::common(fields);
  let partial: PartialNodeDispatch = part::<NodeMarker, _>(&bytes, &sel, &cx).unwrap();
  assert_eq!((partial.id(), partial.code()), (Some(1), None));
  if let PartialNodeDispatch::Unknown(v) = &partial {
    assert_eq!(v.body(), None);
  } else {
    panic!("expected unknown type");
  }
  assert_eq!(project::<NodeMarker, _>(&whole, &sel, &cx), [3, 5, 8, 1]);
  let mut r = Reader::new(&bytes);
  let lent: NodeDispatchRef<'_> =
    <NodeDispatch as Shape<Sheer>>::decode_ref(&mut r, &mut DecodeCx::new(&cx)).unwrap();
  assert_eq!(write::<NodeMarker, _>(&lent, &cx).unwrap(), bytes);
  let mut r = Reader::new(&bytes);
  let lent: PartialNodeDispatchRef<'_> =
    <NodeDispatch as Shape<Sheer>>::decode_partial_ref(&mut r, &sel, &mut DecodeCx::new(&cx))
      .unwrap();
  if let PartialNodeDispatchRef::Unknown(v) = lent {
    assert_eq!(v.body(), &[8, 1, 24, 9]);
  } else {
    panic!("expected unknown type");
  }
}

#[test]
fn interface_known_types_and_four_eager_shapes_agree() {
  let cx = Context::default();
  for value in [
    NodeDispatch::<brina_proto::alloc::Global>::Alpha(Alpha {
      id: 5,
      extra: 6,
      code: 7,
    }),
    NodeDispatch::Beta(Beta {
      id: 5,
      code: 7,
      extra: 6,
    }),
  ] {
    let wire = write::<NodeMarker, _>(&value, &cx).unwrap();
    let whole: NodeDispatch = read::<NodeMarker, _>(&wire, &cx).unwrap();
    assert_eq!(write::<NodeMarker, _>(&whole, &cx).unwrap(), wire);
    let partial: PartialNodeDispatch =
      part::<NodeMarker, _>(&wire, &NodeSelector::ALL, &cx).unwrap();
    assert_eq!(write::<NodeMarker, _>(&partial, &cx).unwrap(), wire);
    let mut r = Reader::new(&wire);
    let lent = <NodeDispatch as Shape<Sheer>>::decode_ref(&mut r, &mut DecodeCx::new(&cx)).unwrap();
    assert_eq!(write::<NodeMarker, _>(&lent, &cx).unwrap(), wire);
    let mut r = Reader::new(&wire);
    let part = <NodeDispatch as Shape<Sheer>>::decode_partial_ref(
      &mut r,
      &NodeSelector::ALL,
      &mut DecodeCx::new(&cx),
    )
    .unwrap();
    assert_eq!(write::<NodeMarker, _>(&part, &cx).unwrap(), wire);
  }
}

#[test]
fn interface_captured_unknown_can_complete_without_losing_body() {
  let cx = Context::default();
  let input = [7, 5, 8, 1, 16, 42, 24, 9];
  let discarded: PartialNodeDispatch =
    part::<NodeMarker, _>(&input, &NodeSelector::ALL, &cx).unwrap();
  if let PartialNodeDispatch::Unknown(v) = &discarded {
    assert_eq!(v.body(), None);
  } else {
    panic!("expected unknown");
  }
  assert_eq!((discarded.id(), discarded.code()), (Some(1), Some(9)));
  assert!(matches!(
    <NodeDispatch as Complete>::complete(discarded, &mut Budget::default()),
    Err(CompleteError::Incomplete(_))
  ));
  let captured: PartialNodeDispatch =
    part::<NodeMarker, _>(&input, &NodeSelector::ALL, &captures()).unwrap();
  if let PartialNodeDispatch::Unknown(v) = &captured {
    assert_eq!(v.body(), Some(&input[2..]));
  } else {
    panic!("expected unknown");
  }
  assert_eq!(
    write::<NodeMarker, _>(&captured, &cx).unwrap(),
    [5, 5, 8, 1, 24, 9]
  );
  let complete = <NodeDispatch as Complete>::complete(captured, &mut Budget::default()).unwrap();
  assert_eq!(write::<NodeMarker, _>(&complete, &cx).unwrap(), input);
}

#[test]
fn unknown_type_exclusion_affects_partial_decode() {
  let cx = Context::default();
  let (sel, report) = selector::decode::<NodeSelector>(&[7, 5, 2, 0], &cx).unwrap();
  assert!(report.is_none());
  let bytes = [5, 5, 8, 1, 24, 9];
  let partial: PartialNodeDispatch = part::<NodeMarker, _>(&bytes, &sel, &cx).unwrap();
  assert_eq!((partial.id(), partial.code()), (None, None));
  assert_eq!(write::<NodeMarker, _>(&partial, &cx).unwrap(), [1, 5]);
}

#[test]
fn strict_unknown_policy_distinguishes_open_choice_and_unselected_fields() {
  let plain = Context::default();
  let strict = Context::default().with_flag(Flags::ERR_ON_UNKNOWN);
  let union: Media = read::<MediaMarker, _>(&[1, 7], &strict).unwrap();
  assert!(matches!(union, Media::Unknown(7, body) if body.is_empty()));
  let known_common = [5_u8, 5, 8, 1, 24, 9];
  let interface: NodeDispatch = read::<NodeMarker, _>(&known_common, &strict).unwrap();
  assert_eq!((interface.id(), interface.code()), (Some(1), Some(9)));
  let with_unknown = [7_u8, 5, 8, 1, 16, 42, 24, 9];
  let value: NodeDispatch = read::<NodeMarker, _>(&with_unknown, &plain).unwrap();
  assert_eq!((value.id(), value.code()), (Some(1), Some(9)));
  for error in [
    read::<NodeMarker, NodeDispatch>(&with_unknown, &strict).unwrap_err(),
    read::<NodeMarker, NodeDispatchRef<'_>>(&with_unknown, &strict).unwrap_err(),
  ] {
    assert_eq!(
      (error.kind(), error.offset()),
      (DecodeErrorKind::UnknownField, 4)
    );
  }
  let none = NodeSelector::common(NodeFieldsSelector::NONE);
  let selected: PartialNodeDispatch = part::<NodeMarker, _>(&with_unknown, &none, &plain).unwrap();
  assert_eq!((selected.id(), selected.code()), (None, None));
  for error in [
    part::<NodeMarker, PartialNodeDispatch>(&with_unknown, &none, &strict).unwrap_err(),
    part::<NodeMarker, PartialNodeDispatchRef<'_>>(&with_unknown, &none, &strict).unwrap_err(),
  ] {
    assert_eq!(
      (error.kind(), error.offset()),
      (DecodeErrorKind::UnknownField, 4)
    );
  }
  let known: NodeDispatch = NodeDispatch::Alpha(Alpha {
    id: 5,
    extra: 6,
    code: 7,
  });
  let bytes = write::<NodeMarker, _>(&known, &strict).unwrap();
  let id = NodeSelector::common(NodeFieldsSelector::of(&[NodeFieldsIndex::Id]));
  let value: PartialNodeDispatch = part::<NodeMarker, _>(&bytes, &id, &strict).unwrap();
  assert_eq!((value.id(), value.code()), (Some(5), None));
  let malformed = [4_u8, 0xac, 2, 0x10, 0x80];
  let error = part::<NodeMarker, PartialNodeDispatch>(&malformed, &id, &strict).unwrap_err();
  assert_eq!(
    (error.kind(), error.offset()),
    (DecodeErrorKind::UnexpectedEnd, 4)
  );
}

#[test]
fn interface_cross_allocator_selection() {
  let cx = Context::default();
  let arena = heap::Arena::new();
  let (sel, report) = heap::without_heap(|| {
    selector::decode_in::<NodeSelector<&heap::Arena>, _>(&[7, 5, 2, 0], &cx, &arena).unwrap()
  });
  assert!(report.is_none());
  let value: NodeDispatch = read::<NodeMarker, _>(&[5, 5, 8, 1, 24, 9], &cx).unwrap();
  assert_eq!(
    project::<InterfaceMarker<NodeDispatch<&heap::Arena>>, _>(&value, &sel, &cx),
    [1, 5]
  );
  drop(report);
  drop(sel);
  assert!(arena.is_even());
}

#[test]
fn interface_shapes_are_sources_and_targets_across_allocators() {
  use std::alloc::System;
  let cx = Context::default();
  let arena = heap::Arena::new();
  type Interface = InterfaceMarker<NodeDispatch<System>>;
  for value in [
    NodeDispatch::<brina_proto::alloc::Global>::Alpha(Alpha {
      id: 5,
      extra: 6,
      code: 7,
    }),
    NodeDispatch::Beta(Beta {
      id: 5,
      code: 7,
      extra: 6,
    }),
  ] {
    let bytes = write::<Interface, _>(&value, &cx).unwrap();
    let owned: NodeDispatch<&heap::Arena> =
      read_in::<Interface, _, _>(&bytes, &cx, &arena).unwrap();
    let loan: NodeDispatchRef<'_> = read_in::<Interface, _, _>(&bytes, &cx, &arena).unwrap();
    let part: PartialNodeDispatch<&heap::Arena> =
      part_in::<Interface, _, _>(&bytes, &NodeSelector::<System>::ALL, &cx, &arena).unwrap();
    let loan_part: PartialNodeDispatchRef<'_> =
      part_in::<Interface, _, _>(&bytes, &NodeSelector::<System>::ALL, &cx, &arena).unwrap();
    assert_eq!(write::<Interface, _>(&owned, &cx).unwrap(), bytes);
    assert_eq!(write::<Interface, _>(&loan, &cx).unwrap(), bytes);
    assert_eq!(write::<Interface, _>(&part, &cx).unwrap(), bytes);
    assert_eq!(write::<Interface, _>(&loan_part, &cx).unwrap(), bytes);
    let selected = NodeSelector::<System>::common(NodeFieldsSelector::of(&[NodeFieldsIndex::Id]));
    let number: u8 = match &value {
      NodeDispatch::Alpha(_) => 0xac,
      NodeDispatch::Beta(_) => 0xad,
      _ => unreachable!(),
    };
    let expected = [4, number, 2, 8, 5];
    assert_eq!(project::<Interface, _>(&owned, &selected, &cx), expected);
    assert_eq!(project::<Interface, _>(&loan, &selected, &cx), expected);
    assert_eq!(project::<Interface, _>(&part, &selected, &cx), expected);
    assert_eq!(
      project::<Interface, _>(&loan_part, &selected, &cx),
      expected
    );
  }
  assert!(arena.is_even());
}

#[test]
fn unknown_interface_shapes_preserve_sources_and_project_safely() {
  use std::alloc::System;
  type Interface = InterfaceMarker<NodeDispatch<System>>;
  let cx = Context::default();
  let capture = captures();
  let arena = heap::Arena::new();
  let interface = [7_u8, 5, 8, 1, 16, 42, 24, 9];
  let whole: NodeDispatch<&heap::Arena> =
    read_in::<Interface, _, _>(&interface, &cx, &arena).unwrap();
  let loan: NodeDispatchRef<'_> = read_in::<Interface, _, _>(&interface, &cx, &arena).unwrap();
  let part: PartialNodeDispatch<&heap::Arena> =
    part_in::<Interface, _, _>(&interface, &NodeSelector::<System>::ALL, &capture, &arena).unwrap();
  let loan_part: PartialNodeDispatchRef<'_> =
    part_in::<Interface, _, _>(&interface, &NodeSelector::<System>::ALL, &cx, &arena).unwrap();
  assert_eq!(write::<Interface, _>(&whole, &cx).unwrap(), interface);
  assert_eq!(write::<Interface, _>(&loan, &cx).unwrap(), interface);
  assert_eq!(
    write::<Interface, _>(&part, &cx).unwrap(),
    [5, 5, 8, 1, 24, 9]
  );
  assert_eq!(
    write::<Interface, _>(&loan_part, &cx).unwrap(),
    [5, 5, 8, 1, 24, 9]
  );
  if let NodeDispatchRef::Unknown(value) = loan {
    assert_eq!(value.body().as_ptr(), interface[2..].as_ptr());
  } else {
    panic!("unknown loan");
  }
  if let PartialNodeDispatchRef::Unknown(value) = loan_part {
    assert_eq!(value.body().as_ptr(), interface[2..].as_ptr());
  } else {
    panic!("unknown partial loan");
  }
  let completed = <NodeDispatch<&heap::Arena> as Complete<&heap::Arena>>::complete(
    part,
    &mut Budget::new_in(Limits::default(), &arena),
  )
  .unwrap();
  assert_eq!(write::<Interface, _>(&completed, &cx).unwrap(), interface);
  drop(completed);
  drop(whole);
  assert!(arena.is_even());
}

#[test]
fn interface_partial_loans_in_lists() {
  use brina_proto::marker::ListMarker;
  use std::alloc::System;
  type List = ListMarker<InterfaceMarker<NodeDispatch<System>>>;
  let context = Context::default();
  let arena = heap::Arena::new();
  let values = [
    NodeDispatch::<brina_proto::alloc::Global>::Alpha(Alpha {
      id: 5,
      extra: 6,
      code: 7,
    }),
    NodeDispatch::Beta(Beta {
      id: 8,
      code: 9,
      extra: 10,
    }),
  ];
  let bytes = write::<List, _>(&values, &context).unwrap();
  let parts: Vec<PartialNodeDispatchRef<'_>, &heap::Arena> =
    part_in::<List, _, _>(&bytes, &NodeSelector::<System>::ALL, &context, &arena).unwrap();
  assert_eq!(parts.len(), 2);
  assert_eq!(write::<List, _>(&parts, &context).unwrap(), bytes);
  drop(parts);
  assert!(arena.is_even());
}

#[test]
fn node_dispatch_and_partial_implement_partial_eq() {
  type Interface = InterfaceMarker<NodeDispatch>;
  let cx = Context::default();
  let a1 = NodeDispatch::<brina_proto::alloc::Global>::Alpha(Alpha {
    id: 1,
    extra: 2,
    code: 3,
  });
  let a2 = a1.clone();
  let b1 = NodeDispatch::Beta(Beta {
    id: 1,
    code: 3,
    extra: 2,
  });
  assert_eq!(a1, a2);
  assert_ne!(a1, b1);

  let u1: NodeDispatch = read::<Interface, _>(&[7, 5, 8, 1, 16, 42, 24, 9], &cx).unwrap();
  let u2: NodeDispatch = read::<Interface, _>(&[7, 5, 8, 1, 16, 42, 24, 9], &cx).unwrap();
  let u3: NodeDispatch = read::<Interface, _>(&[7, 6, 8, 1, 16, 42, 24, 9], &cx).unwrap();
  assert_eq!(u1, u2);
  assert_ne!(u1, u3);
  assert_ne!(u1, a1);

  let p1: PartialNodeDispatch =
    part::<Interface, _>(&[7, 5, 8, 1, 16, 42, 24, 9], &NodeSelector::ALL, &cx).unwrap();
  let p2: PartialNodeDispatch =
    part::<Interface, _>(&[7, 5, 8, 1, 16, 42, 24, 9], &NodeSelector::ALL, &cx).unwrap();
  let p3: PartialNodeDispatch = part::<Interface, _>(
    &[7, 5, 8, 1, 16, 42, 24, 9],
    &NodeSelector::common(NodeFieldsSelector::of(&[NodeFieldsIndex::Id])),
    &cx,
  )
  .unwrap();
  assert_eq!(p1, p2);
  assert_ne!(p1, p3);
}
