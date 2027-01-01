use brina_family::{
  sheet::{
    PartialSheet, PartialSheetField, PartialSheetRef, Sheet, SheetField, SheetIndex, SheetRef,
    SheetSelector,
  },
  user::{PartialUser, PartialUserRef, User, UserIndex, UserRef, UserSelector},
};
use brina_proto::{
  alloc::Global,
  brina::{Brina, Context, Out, Reader, SingleOf, ValueOf, selector},
  codec::{Decode, Encode, PartialDecode},
  context::{
    Common, DecodeCx,
    DuplicateFieldPolicy::{self, LastWins, ProtobufMerge, Refuse},
    SizeCx, WriteCx,
  },
  error::{DecodeError, DecodeErrorKind},
  marker::Wire,
  numbers::Numbers,
};

fn write_value<M: Wire<Brina>, T: Encode<Brina, M>>(value: &T, cx: &Context) -> Vec<u8> {
  let mut sizes = SizeCx::new(cx);
  let len = value.encoded_len(&mut sizes);
  let mut bytes = vec![0; len];
  let mut write = WriteCx::after(sizes).unwrap();
  Out::fill(&mut bytes[..], |out| {
    value.encode(out, &mut write)?;
    write.finish()
  })
  .unwrap();
  bytes
}

fn context(policy: DuplicateFieldPolicy) -> Context {
  Context::default().with_common(Common::default().with_duplicates(policy))
}
fn feed(
  body: &[u8],
  policy: DuplicateFieldPolicy,
  skip: usize,
) -> Result<(Option<Vec<u32>>, Option<u32>), DecodeError> {
  let cx = context(policy);
  let mut reader = Sheet::<u32>::decoder(body, &cx);
  let (mut feed, mut first, mut index) = (None, None, 0);
  while let Some(field) = reader.next()? {
    match field {
      SheetField::Feed(handle) => {
        index += 1;
        if index == skip {
          let _ = handle;
        } else {
          handle.decode_into::<Vec<u32>, u32>(&mut feed)?;
        }
      }
      SheetField::First(handle) => first = Some(handle.decode::<u32>()?),
      _ => {}
    }
  }
  Ok((feed, first))
}

#[test]
fn sheet_stream_policy_and_null_matrix() {
  let packed3 = [0x23, 5, 1, 3, 0, 0, 0];
  let empty = [0x23, 1, 0];
  let stream = [0x20, 1, 0x18, 9, 0x20, 3];
  let skipped = [0x20, 1, 0x20, 2, 0x20, 3];
  for policy in [Refuse, LastWins, ProtobufMerge] {
    assert_eq!(feed(&empty, policy, 0).unwrap().0, Some(vec![]));
    assert_eq!(
      feed(&stream, policy, 0).unwrap(),
      (Some(vec![1, 3]), Some(9))
    );
    assert_eq!(feed(&skipped, policy, 2).unwrap().0, Some(vec![1, 3]));
    let mut element_packed = vec![0x20, 1];
    element_packed.extend(packed3);
    let mut packed_element = packed3.to_vec();
    packed_element.extend([0x20, 1]);
    let mut packed_empty = packed3.to_vec();
    packed_empty.extend(empty);
    match policy {
      Refuse => {
        assert_eq!(
          feed(&element_packed, policy, 0).err(),
          Some(DecodeError::new(DecodeErrorKind::MixedDelivery, 2))
        );
        assert_eq!(
          feed(&packed_element, policy, 0).err(),
          Some(DecodeError::new(DecodeErrorKind::MixedDelivery, 7))
        );
        assert_eq!(
          feed(&packed_empty, policy, 0).err(),
          Some(DecodeError::new(DecodeErrorKind::DuplicateField, 7))
        );
      }
      LastWins => {
        assert_eq!(feed(&element_packed, policy, 0).unwrap().0, Some(vec![3]));
        assert_eq!(feed(&packed_element, policy, 0).unwrap().0, Some(vec![1]));
        assert_eq!(feed(&packed_empty, policy, 0).unwrap().0, Some(vec![]));
      }
      ProtobufMerge => {
        assert_eq!(
          feed(&element_packed, policy, 0).unwrap().0,
          Some(vec![1, 3])
        );
        assert_eq!(
          feed(&packed_element, policy, 0).unwrap().0,
          Some(vec![3, 1])
        );
        assert_eq!(feed(&packed_empty, policy, 0).unwrap().0, Some(vec![3]));
      }
      _ => unreachable!(),
    }
    let cx = context(policy);
    let mut reader = Sheet::<u32>::decoder(&[0x27, 2, 0], &cx);
    let error = match reader.next().unwrap().unwrap() {
      SheetField::Feed(handle) => handle
        .decode_into::<Vec<u32>, u32>(&mut None)
        .err()
        .unwrap(),
      _ => unreachable!(),
    };
    assert_eq!(
      error,
      DecodeError::new(DecodeErrorKind::UnexpectedNullElement, 0)
    );
    let mut reader = Sheet::<Option<u32>>::decoder(&[0x27, 2, 0], &cx);
    let mut nullable = None;
    match reader.next().unwrap().unwrap() {
      SheetField::Feed(handle) => handle
        .decode_into::<Vec<Option<u32>>, Option<u32>>(&mut nullable)
        .unwrap(),
      _ => unreachable!(),
    }
    assert_eq!(nullable, Some(vec![None]));

    let mut reader = Sheet::<Vec<u32>>::decoder(&[0x10, 1], &cx);
    let error = match reader.next().unwrap().unwrap() {
      SheetField::Maybe(handle) => handle.decode::<Vec<u32>>().err().unwrap(),
      _ => unreachable!(),
    };
    assert_eq!(
      error,
      DecodeError::new(DecodeErrorKind::UnexpectedElement, 0)
    );
  }
  // A singular generic field accepts a fixed array from its packed record.
  let body = [0x13, 9, 2, 1, 0, 0, 0, 3, 0, 0, 0];
  let cx = Context::default();
  let mut whole = Sheet::<Vec<u32>>::decoder(&body, &cx);
  match whole.next().unwrap().unwrap() {
    SheetField::Maybe(h) => assert_eq!(h.decode::<[u32; 2]>().unwrap(), [1, 3]),
    _ => unreachable!(),
  }
  let selector = SheetSelector::<()>::of(&[SheetIndex::Maybe]);
  let mut partial = Sheet::<Vec<u32>>::partial_decoder(&body, &selector, &cx);
  match partial.next().unwrap().unwrap() {
    PartialSheetField::Maybe(h) => assert_eq!(h.decode::<[u32; 2]>().unwrap(), [1, 3]),
    _ => unreachable!(),
  }
}

#[test]
fn sheet_lost_destination_and_before_payload_loan_refusal() {
  let cx = context(Refuse);
  let mut reader = Sheet::<u32>::decoder(&[0x20, 1], &cx);
  let mut slot = Some(vec![99_u32]);
  if let SheetField::Feed(h) = reader.next().unwrap().unwrap() {
    h.decode_into(&mut slot).unwrap();
  }
  assert_eq!(slot, Some(vec![1]));
  let selector = SheetSelector::<()>::of(&[SheetIndex::Feed]);
  let mut reader = Sheet::<u32>::partial_decoder(&[0x20, 1], &selector, &cx);
  let mut slot = Some(vec![99_u32]);
  if let PartialSheetField::Feed(h) = reader.next().unwrap().unwrap() {
    h.decode_into(&mut slot).unwrap();
  }
  assert_eq!(slot, Some(vec![1]));
  let mut reader = Sheet::<u32>::decoder(&[0x20, 0x80], &cx);
  let mut slot = Some(vec![99_u32]);
  if let SheetField::Feed(h) = reader.next().unwrap().unwrap() {
    assert_eq!(
      h.decode_into(&mut slot).err().unwrap().kind(),
      DecodeErrorKind::UnexpectedEnd
    );
  }
  assert_eq!(slot, Some(vec![99]));
  let mut reader = Sheet::<u32>::partial_decoder(&[0x20, 0x80], &selector, &cx);
  if let PartialSheetField::Feed(h) = reader.next().unwrap().unwrap() {
    assert_eq!(
      h.decode_into(&mut slot).err().unwrap().kind(),
      DecodeErrorKind::UnexpectedEnd
    );
  }
  assert_eq!(slot, Some(vec![99]));
  for policy in [Refuse, LastWins, ProtobufMerge] {
    let cx = context(policy);
    let mut reader = Sheet::<u32>::decoder(&[0x20, 1, 0x20, 0x80], &cx);
    let mut first = None;
    if let SheetField::Feed(h) = reader.next().unwrap().unwrap() {
      h.decode_into::<Vec<u32>, u32>(&mut first).unwrap();
    }
    assert_eq!(first.take(), Some(vec![1]));
    let error = match reader.next().unwrap().unwrap() {
      SheetField::Feed(h) => h.decode_into::<Vec<u32>, u32>(&mut first).err().unwrap(),
      _ => unreachable!(),
    };
    assert_eq!(error, DecodeError::new(DecodeErrorKind::DuplicateField, 2));
  }
  let mixed = [0x23, 5, 1, 3, 0, 0, 0, 0x20, 1];
  for policy in [Refuse, LastWins, ProtobufMerge] {
    let cx = context(policy);
    let mut reader = Sheet::<u32>::decoder(&mixed, &cx);
    let mut slot = None;
    if let SheetField::Feed(h) = reader.next().unwrap().unwrap() {
      h.decode_into::<Vec<u32>, u32>(&mut slot).unwrap();
    }
    assert_eq!(slot.take(), Some(vec![3]));
    let result = match reader.next().unwrap().unwrap() {
      SheetField::Feed(h) => h.decode_into::<Vec<u32>, u32>(&mut slot),
      _ => unreachable!(),
    };
    if policy == LastWins {
      result.unwrap();
      assert_eq!(slot, Some(vec![1]));
    } else {
      assert_eq!(
        result.err(),
        Some(DecodeError::new(DecodeErrorKind::MixedDelivery, 7))
      );
    }
  }
  let cx = context(ProtobufMerge);
  // The first message is complete; even a truncated second length is never entered.
  let body = [0x1a, 7, 8, 1, 18, 1, b'a', 32, 1, 0x1a, 0x80];
  let mut reader = Sheet::<User>::decoder(&body, &cx);
  let loan = match reader.next().unwrap().unwrap() {
    SheetField::First(h) => h.decode::<UserRef<'_>>().unwrap(),
    _ => unreachable!(),
  };
  let mut slot = Some(loan);
  let error = match reader.next().unwrap().unwrap() {
    SheetField::First(h) => h.decode_into::<UserRef<'_>>(&mut slot).err().unwrap(),
    _ => unreachable!(),
  };
  assert_eq!(error, DecodeError::new(DecodeErrorKind::DuplicateField, 9));

  let all = SheetSelector::<UserSelector>::ALL;
  let mut reader = Sheet::<User>::partial_decoder(&body, &all, &cx);
  let loan = match reader.next().unwrap().unwrap() {
    PartialSheetField::First(h) => h.decode::<PartialUserRef<'_>>().unwrap(),
    _ => unreachable!(),
  };
  let mut slot = Some(loan);
  let error = match reader.next().unwrap().unwrap() {
    PartialSheetField::First(h) => h
      .decode_into::<PartialUserRef<'_>>(&mut slot)
      .err()
      .unwrap(),
    _ => unreachable!(),
  };
  assert_eq!(error, DecodeError::new(DecodeErrorKind::DuplicateField, 9));

  // A generic sheet also accepts Price's loan, with the same early refusal.
  use brina_family::price::{PartialPriceRef, Price, PriceRef, PriceSelector};
  let body = [0x1a, 2, 8, 2, 0x1a, 0x80];
  let mut reader = Sheet::<Price>::decoder(&body, &cx);
  let first = match reader.next().unwrap().unwrap() {
    SheetField::First(h) => h.decode::<PriceRef<'_>>().unwrap(),
    _ => unreachable!(),
  };
  let mut slot = Some(first);
  let error = match reader.next().unwrap().unwrap() {
    SheetField::First(h) => h.decode_into::<PriceRef<'_>>(&mut slot).err().unwrap(),
    _ => unreachable!(),
  };
  assert_eq!(error, DecodeError::new(DecodeErrorKind::DuplicateField, 4));
  let all = SheetSelector::<PriceSelector>::ALL;
  let mut reader = Sheet::<Price>::partial_decoder(&body, &all, &cx);
  let first = match reader.next().unwrap().unwrap() {
    PartialSheetField::First(h) => h.decode::<PartialPriceRef<'_>>().unwrap(),
    _ => unreachable!(),
  };
  let mut slot = Some(first);
  let error = match reader.next().unwrap().unwrap() {
    PartialSheetField::First(h) => h
      .decode_into::<PartialPriceRef<'_>>(&mut slot)
      .err()
      .unwrap(),
    _ => unreachable!(),
  };
  assert_eq!(error, DecodeError::new(DecodeErrorKind::DuplicateField, 4));

  // The owned target retains its first value and accepts an actual merge.
  let body = [0x1a, 7, 8, 1, 18, 1, b'a', 32, 1, 0x1a, 2, 8, 2];
  let mut reader = Sheet::<User>::decoder(&body, &cx);
  let mut value = None;
  while let Some(field) = reader.next().unwrap() {
    if let SheetField::First(h) = field {
      h.decode_into::<User>(&mut value).unwrap();
    }
  }
  assert_eq!(value.unwrap().id, 2);
}

#[test]
fn sheet_skipped_element_breaks_only_its_span() {
  let cx = Context::default();
  let body = [0x20, 1, 0x20, 2, 0x20, 3];
  let mut reader = Sheet::<u32>::decoder(&body, &cx);
  let mut numbers: Option<Numbers<'_, u32>> = None;
  if let SheetField::Feed(h) = reader.next().unwrap().unwrap() {
    h.decode_into::<Numbers<'_, u32>, u32>(&mut numbers)
      .unwrap();
  }
  let _ = reader.next().unwrap().unwrap();
  if let SheetField::Feed(h) = reader.next().unwrap().unwrap() {
    h.decode_into::<Numbers<'_, u32>, u32>(&mut numbers)
      .unwrap();
  }
  assert!(reader.next().unwrap().is_none());
  assert_eq!(numbers.unwrap().iter().collect::<Vec<_>>(), vec![1, 3]);
  assert_eq!(feed(&body, Refuse, 2).unwrap().0, Some(vec![1, 3]));

  let body = [0x20, 1, 0x18, 9, 0x20, 3];
  let mut reader = Sheet::<u32>::decoder(&body, &cx);
  let mut numbers: Option<Numbers<'_, u32>> = None;
  while let Some(field) = reader.next().unwrap() {
    if let SheetField::Feed(h) = field {
      h.decode_into::<Numbers<'_, u32>, u32>(&mut numbers)
        .unwrap();
    }
  }
  assert_eq!(numbers.unwrap().iter().collect::<Vec<_>>(), vec![1, 3]);
}

#[test]
fn sheet_child_selection_keeps_empty_frame_and_cardinality() {
  let cx = Context::default();
  let body = [
    0x1a, 7, 8, 1, 18, 1, b'a', 32, 1, 0x22, 7, 8, 2, 18, 1, b'b', 32, 1,
  ];
  let mut selected = SheetSelector::<UserSelector>::NONE;
  selected
    .set_first(UserSelector::of(&[UserIndex::Name]))
    .unwrap();
  selected
    .set_feed(UserSelector::of(&[UserIndex::Name]))
    .unwrap();
  let mut reader = Sheet::<User>::partial_decoder(&body, &selected, &cx);
  let (mut first, mut feed) = (None, None);
  while let Some(field) = reader.next().unwrap() {
    match field {
      PartialSheetField::First(h) => first = Some(h.decode::<PartialUser>().unwrap()),
      PartialSheetField::Feed(h) => h
        .decode_into::<Vec<PartialUser>, PartialUser>(&mut feed)
        .unwrap(),
      _ => {}
    }
  }
  let first = first.unwrap();
  assert_eq!((first.id, first.name.as_deref()), (None, Some("a")));
  let feed = feed.unwrap();
  assert_eq!(
    (feed.len(), feed[0].id, feed[0].name.as_deref()),
    (1, None, Some("b"))
  );
  // A future field in the child still selects the enclosing record locally.
  let (selected, report) =
    selector::decode::<SheetSelector<UserSelector>>(&[0x11, 1, 0x20], &cx).unwrap();
  assert!(!report.is_none());
  let mut reader = Sheet::<User>::partial_decoder(&body, &selected, &cx);
  let empty = match reader.next().unwrap().unwrap() {
    PartialSheetField::First(h) => h.decode::<PartialUserRef<'_>>().unwrap(),
    _ => unreachable!(),
  };
  assert_eq!((empty.id(), empty.name()), (None, None));
  assert!(reader.next().unwrap().is_none());
  let (selected, _) =
    selector::decode::<SheetSelector<UserSelector>>(&[0x21, 1, 0x20], &cx).unwrap();
  let mut reader = Sheet::<User>::partial_decoder(&body, &selected, &cx);
  let mut items: Option<Vec<PartialUserRef<'_>>> = None;
  while let Some(field) = reader.next().unwrap() {
    if let PartialSheetField::Feed(h) = field {
      h.decode_into::<Vec<PartialUserRef<'_>>, PartialUserRef<'_>>(&mut items)
        .unwrap();
    }
  }
  let items = items.unwrap();
  assert_eq!(items.len(), 1);
  assert_eq!((items[0].id(), items[0].name()), (None, None));
}

#[path = "../../brina-proto/tests/allocators/heap.rs"]
#[allow(dead_code)]
mod heap;

#[test]
fn sheet_marked_allocator_is_shared_and_refuses() {
  use brina_family::{
    fill::{Fill, FillSelector, PartialFill},
    price::Price,
  };
  use brina_proto::{context::Common, limits::Limits};
  let cx = Context::default();
  let fill = Fill {
    price: Price {
      mantissa: 1,
      exponent: None,
    },
    note: "note".into(),
    tag: None,
  };
  let value = Sheet {
    items: vec![fill.clone()],
    maybe: fill.clone(),
    first: fill.clone(),
    feed: vec![fill],
  };
  let bytes = brina_proto::brina::to_vec(&value, &cx).unwrap();
  let arena = heap::Arena::new();
  heap::without_heap(|| {
    let mut reader = Sheet::<Fill<&heap::Arena>, &heap::Arena>::decoder_in(&bytes, &cx, &arena);
    let mut items = None;
    let mut feed = None;
    let mut first = None;
    while let Some(field) = reader.next().unwrap() {
      match field {
        SheetField::Items(h) => h
          .decode_into::<Vec<Fill<&heap::Arena>, &heap::Arena>, Fill<&heap::Arena>>(&mut items)
          .unwrap(),
        SheetField::First(h) => first = Some(h.decode::<Fill<&heap::Arena>>().unwrap()),
        SheetField::Feed(h) => h
          .decode_into::<Vec<Fill<&heap::Arena>, &heap::Arena>, Fill<&heap::Arena>>(&mut feed)
          .unwrap(),
        _ => {}
      }
    }
    assert_eq!(items.unwrap().len(), 1);
    assert_eq!(first.unwrap().note.as_str(), "note");
    assert_eq!(feed.unwrap().len(), 1);
  });
  assert!(arena.is_even());

  let arena = heap::Arena::new();
  let sel = SheetSelector::<FillSelector>::of(&[SheetIndex::Items]);
  heap::without_heap(|| {
    let mut reader =
      Sheet::<Fill<&heap::Arena>, &heap::Arena>::partial_decoder_in(&bytes, &sel, &cx, &arena);
    let mut items = None;
    if let PartialSheetField::Items(h) = reader.next().unwrap().unwrap() {
      h.decode_into::<Vec<PartialFill<&heap::Arena>, &heap::Arena>, PartialFill<&heap::Arena>>(
        &mut items,
      )
      .unwrap();
    } else {
      panic!("items");
    }
    assert_eq!(items.unwrap().len(), 1);
    assert!(reader.next().unwrap().is_none());
  });
  assert!(arena.is_even());

  for limited in [false, true] {
    let arena = heap::Arena::granting(0);
    let cx = if limited {
      Context::default()
        .with_common(Common::default().with_limits(Limits::DEFAULT.with_element_memory(0)))
    } else {
      Context::default()
    };
    let error = heap::without_heap(|| {
      let mut reader = Sheet::<Fill<&heap::Arena>, &heap::Arena>::decoder_in(&bytes, &cx, &arena);
      match reader.next().unwrap().unwrap() {
        SheetField::Items(h) => h
          .decode_into::<Vec<Fill<&heap::Arena>, &heap::Arena>, Fill<&heap::Arena>>(&mut None)
          .err()
          .unwrap(),
        _ => unreachable!(),
      }
    });
    assert_eq!(
      error.kind(),
      if limited {
        DecodeErrorKind::MemoryLimit
      } else {
        DecodeErrorKind::OutOfMemory
      }
    );
    assert_eq!(arena.asked(), usize::from(!limited));
    assert!(arena.is_even());
  }
}

#[test]
fn sheet_fields_consume_one_cumulative_budget() {
  use brina_proto::limits::Limits;
  let body = [0x0b, 5, 1, 1, 0, 0, 0, 0x23, 5, 1, 3, 0, 0, 0];
  let cx = Context::default().with_common(
    Common::default().with_limits(Limits::DEFAULT.with_element_memory(size_of::<u32>())),
  );
  let arena = heap::Arena::new();
  let mut reader = Sheet::<u32, &heap::Arena>::decoder_in(&body, &cx, &arena);
  let mut items = None;
  let mut feed = None;
  if let SheetField::Items(h) = reader.next().unwrap().unwrap() {
    h.decode_into::<Vec<u32, &heap::Arena>, u32>(&mut items)
      .unwrap();
  } else {
    panic!("items");
  }
  let error = match reader.next().unwrap().unwrap() {
    SheetField::Feed(h) => h
      .decode_into::<Vec<u32, &heap::Arena>, u32>(&mut feed)
      .err()
      .unwrap(),
    _ => unreachable!(),
  };
  assert_eq!(error.kind(), DecodeErrorKind::MemoryLimit);
  assert_eq!(arena.asked(), 1);
  drop((reader, items, feed));
  assert!(arena.is_even());

  // A second walk taking only the latter list can spend the same budget there.
  let arena = heap::Arena::new();
  let selector = SheetSelector::<()>::of(&[SheetIndex::Feed]);
  let mut reader = Sheet::<u32, &heap::Arena>::partial_decoder_in(&body, &selector, &cx, &arena);
  let mut feed = None;
  if let PartialSheetField::Feed(h) = reader.next().unwrap().unwrap() {
    h.decode_into::<Vec<u32, &heap::Arena>, u32>(&mut feed)
      .unwrap();
  } else {
    panic!("feed");
  }
  assert_eq!(feed.as_deref(), Some(&[3][..]));
  drop((reader, feed));
  assert!(arena.is_even());
}

#[test]
fn marked_sheet_direct_whole_and_partial_loans() {
  use brina_family::{
    fill::{Fill, FillSelector},
    price::Price,
  };
  let cx = Context::default();
  let fill = Fill {
    price: Price {
      mantissa: 1,
      exponent: None,
    },
    note: "note".into(),
    tag: None,
  };
  let value = Sheet {
    items: vec![fill.clone()],
    maybe: fill.clone(),
    first: fill.clone(),
    feed: vec![fill],
  };
  let body = brina_proto::brina::to_vec(&value, &cx).unwrap();
  assert!(body.len() < 128);
  let mut wire = vec![body.len() as u8];
  wire.extend_from_slice(&body);
  let arena = heap::Arena::new();
  {
    type Target<'arena> = Sheet<Fill<&'arena heap::Arena>, &'arena heap::Arena>;
    type Marker<'arena> = SingleOf<Target<'arena>>;
    let mut reader = Reader::new(&wire);
    let mut dcx = DecodeCx::new_in(&cx, &arena);
    let owned =
      <Target<'_> as Decode<'_, Brina, Marker<'_>, _>>::decode(&mut reader, &mut dcx).unwrap();
    assert_eq!(write_value::<Marker<'_>, _>(&owned, &cx), wire);
  }
  assert!(arena.is_even());
  {
    type Target<'a, 'arena> = SheetRef<'a, Fill<&'arena heap::Arena>, &'arena heap::Arena>;
    type Marker<'arena> = SingleOf<Sheet<Fill<&'arena heap::Arena>, &'arena heap::Arena>>;
    let mut reader = Reader::new(&wire);
    let mut dcx = DecodeCx::new_in(&cx, &arena);
    let loan =
      <Target<'_, '_> as Decode<'_, Brina, Marker<'_>, _>>::decode(&mut reader, &mut dcx).unwrap();
    assert!(reader.is_empty());
    assert_eq!(loan.items().len(), 1);
    assert_eq!(loan.first().note(), "note");
    assert_eq!(loan.feed().len(), 1);
    assert_eq!(write_value::<Marker<'_>, _>(&loan, &cx), wire);
  }
  assert!(arena.is_even());
  {
    type Target<'arena> = PartialSheet<Fill<&'arena heap::Arena>, &'arena heap::Arena>;
    type Marker<'arena> = ValueOf<Sheet<Fill<&'arena heap::Arena>, Global>>;
    let wanted = SheetSelector::<FillSelector>::ALL;
    let mut reader = Reader::new(&wire);
    let mut dcx = DecodeCx::new_in(&cx, &arena);
    let partial = <Target<'_> as PartialDecode<'_, Brina, Marker<'_>, _>>::partial_decode(
      &mut reader,
      &wanted,
      &mut dcx,
    )
    .unwrap();
    assert_eq!(write_value::<Marker<'_>, _>(&partial, &cx), wire);
  }
  assert!(arena.is_even());
  {
    type Target<'a, 'arena> = PartialSheetRef<'a, Fill<&'arena heap::Arena>, &'arena heap::Arena>;
    type Marker<'arena> = ValueOf<Sheet<Fill<&'arena heap::Arena>, Global>>;
    let wanted = SheetSelector::<FillSelector>::ALL;
    let mut reader = Reader::new(&wire);
    let mut dcx = DecodeCx::new_in(&cx, &arena);
    let loan = <Target<'_, '_> as PartialDecode<'_, Brina, Marker<'_>, _>>::partial_decode(
      &mut reader,
      &wanted,
      &mut dcx,
    )
    .unwrap();
    assert!(reader.is_empty());
    assert_eq!(loan.items().unwrap().len(), 1);
    assert_eq!(loan.first().unwrap().note(), Some("note"));
    assert_eq!(loan.feed().unwrap().len(), 1);
    assert_eq!(write_value::<Marker<'_>, _>(&loan, &cx), wire);
  }
  assert!(arena.is_even());
}

#[test]
fn marked_sheet_four_shapes_reproject_identically() {
  use brina_family::{
    fill::{Fill, FillIndex, FillSelector, PartialFill},
    price::Price,
  };
  use brina_proto::{brina::ValueOf, codec::PartialEncode};
  fn projected<M: Wire<Brina>, T: PartialEncode<Brina, M>>(
    value: &T,
    selector: &M::Selector,
    cx: &Context,
  ) -> Vec<u8> {
    let mut sizes = SizeCx::new(cx);
    let len = value.partial_encoded_len(selector, &mut sizes);
    let mut bytes = vec![0; len];
    let mut write = WriteCx::after(sizes).unwrap();
    Out::fill(&mut bytes[..], |out| {
      value.partial_encode(selector, out, &mut write)?;
      write.finish()
    })
    .unwrap();
    bytes
  }
  let cx = Context::default();
  let fill = Fill {
    price: Price {
      mantissa: 1,
      exponent: None,
    },
    note: "note".into(),
    tag: None,
  };
  let source = Sheet {
    items: vec![fill.clone()],
    maybe: fill.clone(),
    first: fill.clone(),
    feed: vec![fill],
  };
  let body = brina_proto::brina::to_vec(&source, &cx).unwrap();
  assert!(body.len() < 128);
  let mut wire = vec![body.len() as u8];
  wire.extend_from_slice(&body);
  let arena = heap::Arena::new();
  {
    type Full<'a> = Sheet<Fill<&'a heap::Arena>, &'a heap::Arena>;
    type Part<'a> = PartialSheet<Fill<&'a heap::Arena>, &'a heap::Arena>;
    type Loan<'a, 'b> = SheetRef<'a, Fill<&'b heap::Arena>, &'b heap::Arena>;
    type PartLoan<'a, 'b> = PartialSheetRef<'a, Fill<&'b heap::Arena>, &'b heap::Arena>;
    type Marker<'a> = ValueOf<Sheet<Fill<&'a heap::Arena>, Global>>;
    let all = SheetSelector::<FillSelector>::ALL;
    let mut reader = Reader::new(&wire);
    let owned = <Full<'_> as Decode<'_, Brina, SingleOf<Full<'_>>, _>>::decode(
      &mut reader,
      &mut DecodeCx::new_in(&cx, &arena),
    )
    .unwrap();
    let mut reader = Reader::new(&wire);
    let borrowed = <Loan<'_, '_> as Decode<'_, Brina, Marker<'_>, _>>::decode(
      &mut reader,
      &mut DecodeCx::new_in(&cx, &arena),
    )
    .unwrap();
    let mut reader = Reader::new(&wire);
    let partial = <Part<'_> as PartialDecode<'_, Brina, Marker<'_>, _>>::partial_decode(
      &mut reader,
      &all,
      &mut DecodeCx::new_in(&cx, &arena),
    )
    .unwrap();
    let mut reader = Reader::new(&wire);
    let partial_borrowed =
      <PartLoan<'_, '_> as PartialDecode<'_, Brina, Marker<'_>, _>>::partial_decode(
        &mut reader,
        &all,
        &mut DecodeCx::new_in(&cx, &arena),
      )
      .unwrap();
    let mut wanted = SheetSelector::<FillSelector>::NONE;
    wanted
      .set_first(FillSelector::of(&[FillIndex::Note]))
      .unwrap();
    let expected = projected::<Marker<'_>, _>(&owned, &wanted, &cx);
    assert_eq!(
      projected::<Marker<'_>, _>(&borrowed, &wanted, &cx),
      expected
    );
    assert_eq!(projected::<Marker<'_>, _>(&partial, &wanted, &cx), expected);
    assert_eq!(
      projected::<Marker<'_>, _>(&partial_borrowed, &wanted, &cx),
      expected
    );
    let mut fields =
      Sheet::<Fill<&heap::Arena>, &heap::Arena>::partial_decoder_in(&body, &wanted, &cx, &arena);
    let chosen = match fields.next().unwrap().unwrap() {
      PartialSheetField::First(field) => field.decode::<PartialFill<&heap::Arena>>().unwrap(),
      _ => unreachable!(),
    };
    assert_eq!(chosen.note.as_deref(), Some("note"));
    assert!(chosen.price.is_none());
    assert!(fields.next().unwrap().is_none());
  }
  assert!(arena.is_even());
}
