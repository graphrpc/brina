mod numbered_common;
use brina_family::{
  media::{Media, MediaSelector, PartialMedia, PartialMediaRef},
  node::{NodeDispatch, NodeInterface, PartialNodeDispatch, PartialNodeDispatchRef},
  node_selector::NodeSelector,
};
use brina_proto::{
  brina::Context,
  context::DecodeCx,
  error::DecodeErrorKind,
  limits::{Budget, Limits},
  marker::{InterfaceMarker, UnionMarker},
  selector::Selector,
  shape::{Complete, IntoOwnedShape},
};
use numbered_common::*;
use std::alloc::System;

type Union = UnionMarker<Media<System>>;
type Interface = InterfaceMarker<NodeDispatch<System>>;

#[test]
fn borrowed_union_capture_copies_with_destination_allocator() {
  let arena = heap::Arena::new();
  let denied = heap::Arena::granting(0);
  let plain = Context::default();
  let capture = captures();
  let copied: PartialMedia<&heap::Arena> = {
    let mut input = [7_u8; 66];
    input[0] = 65;
    input[1] = 7;
    let loan: PartialMediaRef<'_> = part::<Union, _>(&input, &MediaSelector::ALL, &plain).unwrap();
    let rejected: Result<PartialMedia<&heap::Arena>, _> =
      heap::without_heap(|| loan.to_owned_shape(&mut DecodeCx::new_in(&capture, &denied)));
    let error = rejected.unwrap_err();
    assert_eq!(
      (error.kind(), error.offset()),
      (DecodeErrorKind::OutOfMemory, 0)
    );
    assert_eq!(denied.asked(), 1);
    let without: PartialMedia<&heap::Arena> = heap::without_heap(|| {
      loan
        .to_owned_shape(&mut DecodeCx::new_in(&plain, &arena))
        .unwrap()
    });
    assert!(matches!(without, PartialMedia::Unknown(7, None)));
    assert_eq!(arena.asked(), 0);
    heap::without_heap(|| {
      loan
        .to_owned_shape(&mut DecodeCx::new_in(&capture, &arena))
        .unwrap()
    })
  };
  assert!(matches!(&copied, PartialMedia::Unknown(7, Some(body)) if body.as_ref() == [7_u8; 64]));
  assert_eq!(arena.asked(), 1);
  assert_eq!(write::<Union, _>(&copied, &plain).unwrap(), [1, 7]);
  let full = <Media<&heap::Arena> as Complete<&heap::Arena>>::complete(
    copied,
    &mut Budget::new_in(Limits::default(), &arena),
  )
  .unwrap();
  let mut expected = [7_u8; 66];
  expected[0] = 65;
  expected[1] = 7;
  assert_eq!(write::<Union, _>(&full, &plain).unwrap(), expected);
  assert_eq!(arena.asked(), 1);
  drop(full);
  assert!(arena.is_even());
  assert!(denied.is_even());
}

#[test]
fn borrowed_interface_capture_copies_with_destination_allocator() {
  let arena = heap::Arena::new();
  let denied = heap::Arena::granting(0);
  let plain = Context::default();
  let capture = captures();
  let copied: PartialNodeDispatch<&heap::Arena> = {
    let mut input = [7_u8; 68];
    input[0] = 67;
    input[1] = 5;
    input[2..6].copy_from_slice(&[8, 1, 0x12, 60]);
    input[66..].copy_from_slice(&[24, 9]);
    let loan: PartialNodeDispatchRef<'_> =
      part::<Interface, _>(&input, &NodeSelector::<System>::ALL, &plain).unwrap();
    let rejected: Result<PartialNodeDispatch<&heap::Arena>, _> =
      heap::without_heap(|| loan.to_owned_shape(&mut DecodeCx::new_in(&capture, &denied)));
    let error = rejected.unwrap_err();
    assert_eq!(
      (error.kind(), error.offset()),
      (DecodeErrorKind::OutOfMemory, 0)
    );
    assert_eq!(denied.asked(), 1);
    let without: PartialNodeDispatch<&heap::Arena> = heap::without_heap(|| {
      loan
        .to_owned_shape(&mut DecodeCx::new_in(&plain, &arena))
        .unwrap()
    });
    if let PartialNodeDispatch::Unknown(value) = without {
      assert!(value.body().is_none());
    } else {
      panic!("unknown type");
    }
    assert_eq!(arena.asked(), 0);
    heap::without_heap(|| {
      loan
        .to_owned_shape(&mut DecodeCx::new_in(&capture, &arena))
        .unwrap()
    })
  };
  assert_eq!((copied.id(), copied.code()), (Some(1), Some(9)));
  let mut expected = [7_u8; 68];
  expected[0] = 67;
  expected[1] = 5;
  expected[2..6].copy_from_slice(&[8, 1, 0x12, 60]);
  expected[66..].copy_from_slice(&[24, 9]);
  if let PartialNodeDispatch::Unknown(value) = &copied {
    assert_eq!(value.body(), Some(&expected[2..]));
  } else {
    panic!("unknown type");
  }
  assert_eq!(arena.asked(), 1);
  assert_eq!(
    write::<Interface, _>(&copied, &plain).unwrap(),
    [5, 5, 8, 1, 24, 9]
  );
  let full = <NodeDispatch<&heap::Arena> as Complete<&heap::Arena>>::complete(
    copied,
    &mut Budget::new_in(Limits::default(), &arena),
  )
  .unwrap();
  assert_eq!(write::<Interface, _>(&full, &plain).unwrap(), expected);
  assert_eq!(arena.asked(), 1);
  drop(full);
  assert!(arena.is_even());
  assert!(denied.is_even());
}
