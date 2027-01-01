#![allow(
  clippy::drop_non_drop,
  clippy::forget_non_drop,
  reason = "tests deliberately abandon and forget non-Drop child cursors"
)]
use brina_family::{
  sheet::{PartialSheetField, Sheet, SheetField, SheetIndex, SheetSelector},
  user::{PartialUser, PartialUserField, User, UserField, UserIndex, UserSelector},
};
use brina_proto::{
  alloc::Global,
  brina::{
    self, Brina, Context, Flags, Reader, SingleOf, ValueOf,
    field::{cursor::Cursor, map_form},
    stream::StreamIds,
  },
  codec::Decode,
  context::{
    Common, DecodeCx,
    DuplicateFieldPolicy::{LastWins, ProtobufMerge, Refuse},
  },
  error::{DecodeError, DecodeErrorKind},
  limits::Limits,
  marker::StringMarker,
  selector::{Place, Want},
};
use core::{
  future::{Future, poll_fn},
  pin::pin,
  task::{Context as TaskContext, Poll, Waker},
};
use std::{
  collections::BTreeMap,
  panic::{AssertUnwindSafe, catch_unwind},
};

#[path = "../../brina-proto/tests/allocators/heap.rs"]
#[allow(dead_code)]
mod heap;

fn limited(depth: u32, memory: usize) -> Context {
  Context::default().with_common(
    Common::default().with_limits(
      Limits::DEFAULT
        .with_depth(depth)
        .with_element_memory(memory),
    ),
  )
}

#[test]
fn child_budget_is_shared_across_siblings() {
  let body = [
    0x1a, 5, 0x12, 3, b'A', b'd', b'a', 0x12, 5, 0x12, 3, b'B', b'o', b'b',
  ];
  for memory in [5, 6] {
    let cx = limited(1, memory);
    let mut parent = Sheet::<User>::decoder(&body, &cx);
    let mut first = match parent.next().unwrap().unwrap() {
      SheetField::First(h) => h.decoder().unwrap(),
      _ => panic!("first"),
    };
    let name = match first.next().unwrap().unwrap() {
      UserField::Name(h) => h.decode::<String>().unwrap(),
      _ => panic!("first name"),
    };
    assert_eq!(name, "Ada");
    drop(first);
    let mut second = match parent.next().unwrap().unwrap() {
      SheetField::Maybe(h) => h.decoder().unwrap(),
      _ => panic!("maybe"),
    };
    let name = match second.next().unwrap().unwrap() {
      UserField::Name(h) => h.decode::<String>(),
      _ => panic!("second name"),
    };
    if memory == 5 {
      assert!(name.is_err(), "child reads must share their memory budget");
      let error = name.unwrap_err();
      assert_eq!(error, DecodeError::new(DecodeErrorKind::MemoryLimit, 10));
      drop(second);
      assert_eq!(parent.next().err(), Some(error));
    } else {
      assert_eq!(name.unwrap(), "Bob");
      drop(second);
      assert!(parent.next().unwrap().is_none());
    }
  }
}

#[test]
fn child_context_allocator_and_loan_are_shared() {
  let body = [0x1a, 2, 0x28, 1];
  let cx = Context::default().with_flag(Flags::ERR_ON_UNKNOWN);
  let mut parent = Sheet::<User>::decoder(&body, &cx);
  let mut child = match parent.next().unwrap().unwrap() {
    SheetField::First(h) => h.decoder().unwrap(),
    _ => panic!("first"),
  };
  let result = child.next();
  assert!(
    result.is_err(),
    "child must honor the strict unknown policy"
  );
  let error = result.err().unwrap();
  assert_eq!(error, DecodeError::new(DecodeErrorKind::UnknownField, 2));
  drop(child);
  assert_eq!(parent.next().err(), Some(error));

  let body = [0x1a, 5, 0x12, 3, b'A', b'd', b'a'];
  let arena = heap::Arena::granting(0);
  let cx = Context::default();
  let name = heap::without_heap(|| {
    let mut parent = Sheet::<User, &heap::Arena>::decoder_in(&body, &cx, &arena);
    let mut child = match parent.next().unwrap().unwrap() {
      SheetField::First(h) => h.decoder().unwrap(),
      _ => panic!("first"),
    };
    match child.next().unwrap().unwrap() {
      UserField::Name(h) => h.decode::<&str>().unwrap(),
      _ => panic!("name"),
    }
  });
  assert_eq!(name, "Ada");
  assert_eq!(name.as_ptr(), body[4..].as_ptr());
  assert_eq!(arena.asked(), 0);

  let text = b"a text of more than thirty bytes, which takes a block";
  let mut body = vec![0x1a, (text.len() + 2) as u8, 0x12, text.len() as u8];
  body.extend_from_slice(text);
  let arena = heap::Arena::new();
  let value = heap::without_heap(|| {
    let mut parent = Sheet::<User, &heap::Arena>::decoder_in(&body, &cx, &arena);
    let mut child = match parent.next().unwrap().unwrap() {
      SheetField::First(h) => h.decoder().unwrap(),
      _ => panic!("first"),
    };
    match child.next().unwrap().unwrap() {
      UserField::Name(h) => h.decode::<packvec::Utf8Bytes<&heap::Arena>>().unwrap(),
      _ => panic!("name"),
    }
  });
  assert_eq!(value.as_bytes(), text);
  assert!(arena.asked() > 0);
  drop(value);
  assert!(arena.is_even());

  async fn loan<'de>(body: &'de [u8], cx: &Context) -> Result<&'de str, DecodeError> {
    let mut parent = Sheet::<User>::decoder(body, cx);
    let mut child = match parent.next()?.unwrap() {
      SheetField::First(h) => h.decoder()?,
      _ => unreachable!(),
    };
    let name = match child.next()?.unwrap() {
      UserField::Name(h) => h.decode::<&str>()?,
      _ => unreachable!(),
    };
    let mut first = true;
    poll_fn(|task| {
      if first {
        first = false;
        task.waker().wake_by_ref();
        Poll::Pending
      } else {
        Poll::Ready(())
      }
    })
    .await;
    drop(child);
    assert!(parent.next()?.is_none());
    Ok(name)
  }
  fn send<F: Future + Send>(future: F) -> F {
    future
  }
  let body = [0x1a, 5, 0x12, 3, b'A', b'd', b'a'];
  let mut future = pin!(send(loan(&body, &cx)));
  let mut task = TaskContext::from_waker(Waker::noop());
  assert!(future.as_mut().poll(&mut task).is_pending());
  let name = match future.as_mut().poll(&mut task) {
    Poll::Ready(Ok(name)) => name,
    _ => panic!("loan"),
  };
  assert_eq!(name.as_ptr(), body[4..].as_ptr());
}

struct Deeper(u32);
impl<'de, A> Decode<'de, Brina, SingleOf<u32>, A> for Deeper {
  fn decode(r: &mut Reader<'de>, cx: &mut DecodeCx<'_, Brina, A>) -> Result<Self, DecodeError> {
    let at = r.offset();
    cx.deeper::<(), _>(at, |cx| {
      <u32 as Decode<'de, Brina, SingleOf<u32>, A>>::decode(r, cx)
    })
    .map(Self)
  }
}

#[test]
fn child_depth_abandonment_and_forget() {
  let body = [0x1a, 4, 0x08, 1, 0x12, 0x80, 0x12, 2, 0x08, 2];
  for forget in [true, false] {
    let cx = limited(1, usize::MAX);
    let mut parent = Sheet::<User>::decoder(&body, &cx);
    let mut child = match parent.next().unwrap().unwrap() {
      SheetField::First(h) => h.decoder().unwrap(),
      _ => panic!("first"),
    };
    match child.next().unwrap().unwrap() {
      UserField::Id(h) => assert_eq!(h.decode::<u32>().unwrap(), 1),
      _ => panic!("id"),
    }
    if forget {
      core::mem::forget(child);
    } else {
      drop(child);
    }
    let mut child = match parent.next().unwrap().unwrap() {
      SheetField::Maybe(h) => {
        let opened = h.decoder();
        assert!(opened.is_ok(), "forgotten child depth must be restored");
        opened.unwrap()
      }
      _ => panic!("maybe"),
    };
    match child.next().unwrap().unwrap() {
      UserField::Id(h) => assert_eq!(h.decode::<u32>().unwrap(), 2),
      _ => panic!("id"),
    }
  }

  let cx = limited(0, usize::MAX);
  let mut parent = Sheet::<User>::decoder(&[0x1a, 2, 0x08, 1], &cx);
  let error = match parent.next().unwrap().unwrap() {
    SheetField::First(h) => {
      let opened = h.decoder();
      assert!(opened.is_err(), "child must enter shared depth");
      opened.err().unwrap()
    }
    _ => panic!("first"),
  };
  assert_eq!(error, DecodeError::new(DecodeErrorKind::DepthLimit, 1));
  assert_eq!(parent.next().err(), Some(error));

  let mut parent = Sheet::<User>::decoder(&[0x1a, 3, 0x08], &cx);
  let error = match parent.next().unwrap().unwrap() {
    SheetField::First(h) => h.decoder().err().unwrap(),
    _ => panic!("first"),
  };
  assert_eq!(error, DecodeError::new(DecodeErrorKind::UnexpectedEnd, 2));

  for depth in [1, 2] {
    let cx = limited(depth, usize::MAX);
    let body = [0x1a, 2, 0x08, 1];
    let mut parent = Sheet::<User>::decoder(&body, &cx);
    let mut child = match parent.next().unwrap().unwrap() {
      SheetField::First(h) => h.decoder().unwrap(),
      _ => panic!("first"),
    };
    let result = match child.next().unwrap().unwrap() {
      UserField::Id(h) => h.decode::<Deeper>(),
      _ => panic!("id"),
    };
    if depth == 1 {
      let error = result.err().unwrap();
      assert_eq!(error, DecodeError::new(DecodeErrorKind::DepthLimit, 3));
      drop(child);
      assert_eq!(parent.next().err(), Some(error));
    } else {
      assert_eq!(result.unwrap().0, 1);
    }
  }

  let body = [0x1a, 4, 0x1a, 2, 0x08, 1];
  for depth in [1, 2] {
    let cx = limited(depth, usize::MAX);
    let mut parent = Sheet::<Sheet<User>>::decoder(&body, &cx);
    let mut sheet = match parent.next().unwrap().unwrap() {
      SheetField::First(h) => h.decoder().unwrap(),
      _ => panic!("first sheet"),
    };
    let opened = match sheet.next().unwrap().unwrap() {
      SheetField::First(h) => h.decoder(),
      _ => panic!("first user"),
    };
    if depth == 1 {
      let error = opened.err().unwrap();
      assert_eq!(error, DecodeError::new(DecodeErrorKind::DepthLimit, 3));
      assert_eq!(sheet.next().err(), Some(error));
      drop(sheet);
      assert_eq!(parent.next().err(), Some(error));
    } else {
      let mut child = opened.unwrap();
      match child.next().unwrap().unwrap() {
        UserField::Id(h) => assert_eq!(h.decode::<u32>().unwrap(), 1),
        _ => panic!("id"),
      }
    }
  }

  let body = [0x1a, 4, 0x1a, 2, 0x08, 1, 0x12, 4, 0x1a, 2, 0x08, 2];
  let cx = limited(2, usize::MAX);
  let mut parent = Sheet::<Sheet<User>>::decoder(&body, &cx);
  for expected in [1, 2] {
    let mut sheet = match parent.next().unwrap().unwrap() {
      SheetField::First(h) | SheetField::Maybe(h) => h.decoder().unwrap(),
      _ => panic!("sheet"),
    };
    let mut child = match sheet.next().unwrap().unwrap() {
      SheetField::First(h) => h.decoder().unwrap(),
      _ => panic!("user"),
    };
    match child.next().unwrap().unwrap() {
      UserField::Id(h) => assert_eq!(h.decode::<u32>().unwrap(), expected),
      _ => panic!("id"),
    }
    core::mem::forget(child);
    core::mem::forget(sheet);
  }
  assert!(parent.next().unwrap().is_none());
}

#[test]
fn child_errors_are_sticky_even_when_forgotten() {
  let cx = Context::default();
  let body = [0x1a, 3, 0x12, 1, 0xff, 0x12, 2, 0x08, 2];
  let mut parent = Sheet::<User>::decoder(&body, &cx);
  let mut child = match parent.next().unwrap().unwrap() {
    SheetField::First(h) => h.decoder().unwrap(),
    _ => panic!("first"),
  };
  let error = match child.next().unwrap().unwrap() {
    UserField::Name(h) => h.decode::<&str>().err().unwrap(),
    _ => panic!("name"),
  };
  assert_eq!(error, DecodeError::new(DecodeErrorKind::InvalidUtf8, 4));
  core::mem::forget(child);
  assert_eq!(
    parent.next().err(),
    Some(error),
    "child value error must remain sticky after forget"
  );
  assert_eq!(parent.next().err(), Some(error));

  let body = [0x1a, 1, 0x00, 0x12, 2, 0x08, 2];
  let mut parent = Sheet::<User>::decoder(&body, &cx);
  let mut child = match parent.next().unwrap().unwrap() {
    SheetField::First(h) => h.decoder().unwrap(),
    _ => panic!("first"),
  };
  let error = child.next().err().unwrap();
  assert_eq!(error, DecodeError::new(DecodeErrorKind::InvalidTag, 2));
  core::mem::forget(child);
  assert_eq!(
    parent.next().err(),
    Some(error),
    "child reader error must remain sticky after forget"
  );

  let body = [0x1a, 3, 0x12, 2, b'a', 0x12, 2, 0x08, 2];
  let mut parent = Sheet::<User>::decoder(&body, &cx);
  let mut child = match parent.next().unwrap().unwrap() {
    SheetField::First(h) => h.decoder().unwrap(),
    _ => panic!("first"),
  };
  drop(child.next().unwrap().unwrap());
  let error = child.next().err().unwrap();
  assert_eq!(error, DecodeError::new(DecodeErrorKind::UnexpectedEnd, 4));
  core::mem::forget(child);
  assert_eq!(parent.next().err(), Some(error));
}

#[test]
fn child_duplicate_policy_precedes_second_frame() {
  let body = [0x1a, 2, 0x08, 1, 0x1a, 3, 0x08];
  for policy in [Refuse, ProtobufMerge, LastWins] {
    let cx = Context::default().with_common(Common::default().with_duplicates(policy));
    let mut parent = Sheet::<User>::decoder(&body, &cx);
    match parent.next().unwrap().unwrap() {
      SheetField::First(h) => drop(h.decoder().unwrap()),
      _ => panic!("first"),
    }
    let error = match parent.next().unwrap().unwrap() {
      SheetField::First(h) => h.decoder().err().unwrap(),
      _ => panic!("second"),
    };
    let expected = if policy == LastWins {
      DecodeError::new(DecodeErrorKind::UnexpectedEnd, 6)
    } else {
      DecodeError::new(DecodeErrorKind::DuplicateField, 4)
    };
    assert_eq!(
      error, expected,
      "duplicate check must precede the second frame"
    );
    assert_eq!(parent.next().err(), Some(error));
  }
  let cx = Context::default().with_common(Common::default().with_duplicates(LastWins));
  let body = [0x1a, 2, 0x08, 1, 0x1a, 2, 0x08, 2];
  let mut parent = Sheet::<User>::decoder(&body, &cx);
  match parent.next().unwrap().unwrap() {
    SheetField::First(h) => drop(h.decoder().unwrap()),
    _ => panic!("first"),
  }
  let mut child = match parent.next().unwrap().unwrap() {
    SheetField::First(h) => h.decoder().unwrap(),
    _ => panic!("second"),
  };
  match child.next().unwrap().unwrap() {
    UserField::Id(h) => assert_eq!(h.decode::<u32>().unwrap(), 2),
    _ => panic!("id"),
  }
}

#[test]
fn child_selection_skips_unselected_and_supports_all() {
  let child_selector = UserSelector::of(&[UserIndex::Id]);
  let mut selector = SheetSelector::<UserSelector>::NONE;
  selector.set_first(child_selector).unwrap();
  let body = [0x1a, 5, 0x08, 1, 0x12, 1, 0xff];
  let cx = Context::default();
  let mut parent = Sheet::<User>::partial_decoder(&body, &selector, &cx);
  let mut child = match parent.next().unwrap().unwrap() {
    PartialSheetField::First(h) => h.decoder().unwrap(),
    _ => panic!("first"),
  };
  match child.next().unwrap().unwrap() {
    PartialUserField::Id(h) => assert_eq!(h.decode::<u32>().unwrap(), 1),
    _ => panic!("id"),
  }
  assert!(
    child.next().unwrap().is_none(),
    "selected child must skip unselected fields"
  );

  let body = [0x1a, 7, 0x08, 1, 0x12, 3, b'A', b'd', b'a'];
  let selector = SheetSelector::<UserSelector>::ALL;
  let mut parent = Sheet::<User>::partial_decoder(&body, &selector, &cx);
  let mut child = match parent.next().unwrap().unwrap() {
    PartialSheetField::First(h) => h.decoder().unwrap(),
    _ => panic!("first"),
  };
  match child.next().unwrap().unwrap() {
    PartialUserField::Id(h) => assert_eq!(h.decode::<u32>().unwrap(), 1),
    _ => panic!("id"),
  }
  match child.next().unwrap().unwrap() {
    PartialUserField::Name(h) => assert_eq!(h.decode::<&str>().unwrap(), "Ada"),
    _ => panic!("name"),
  }
}

#[test]
fn sheet_child_decoder_reads_lists_and_nested_user_whole_and_selected() {
  let cx = Context::default();
  let ada = User {
    id: 1,
    name: "Ada".into(),
    nick: Some("countess".into()),
    admin: true,
  };
  let bob = User {
    id: 2,
    name: "Bob".into(),
    nick: None,
    admin: false,
  };
  let inner = Sheet {
    items: vec![ada.clone(), bob.clone()],
    maybe: bob.clone(),
    first: ada.clone(),
    feed: vec![ada.clone()],
  };
  let outer = Sheet {
    items: vec![],
    maybe: inner.clone(),
    first: inner,
    feed: vec![],
  };
  let body = brina::to_vec(&outer, &cx).unwrap();

  // Whole child walk over Sheet<User>: packed items, streamed feed, and nested User child.
  let mut parent = Sheet::<Sheet<User>>::decoder(&body, &cx);
  let mut got_first = false;
  while let Some(field) = parent.next().unwrap() {
    if let SheetField::First(h) = field {
      let mut child = h.decoder().unwrap();
      let (mut items, mut feed, mut first_name) = (None, None, None);
      while let Some(f) = child.next().unwrap() {
        match f {
          SheetField::Items(lh) => lh.decode_into::<Vec<User>, User>(&mut items).unwrap(),
          SheetField::Feed(lh) => lh.decode_into::<Vec<User>, User>(&mut feed).unwrap(),
          SheetField::First(uh) => {
            let mut user_child = uh.decoder().unwrap();
            while let Some(uf) = user_child.next().unwrap() {
              if let UserField::Name(nh) = uf {
                first_name = Some(nh.decode::<&str>().unwrap());
              }
            }
          }
          SheetField::Maybe(_) => {}
        }
      }
      assert_eq!(items.unwrap(), vec![ada.clone(), bob.clone()]);
      assert_eq!(feed.unwrap(), vec![ada.clone()]);
      assert_eq!(first_name, Some("Ada"));
      got_first = true;
    }
  }
  assert!(got_first);

  // Selected child walk over Sheet<User> selecting items.name, feed.id, and first.name.
  let name_only = UserSelector::of(&[UserIndex::Name]);
  let id_only = UserSelector::of(&[UserIndex::Id]);
  let mut inner_sel = SheetSelector::<UserSelector>::NONE;
  inner_sel.set_items(name_only.clone()).unwrap();
  inner_sel.set_feed(id_only).unwrap();
  inner_sel.set_first(name_only).unwrap();
  let mut outer_sel = SheetSelector::<SheetSelector<UserSelector>>::NONE;
  outer_sel.set_first(inner_sel).unwrap();

  let mut parent = Sheet::<Sheet<User>>::partial_decoder(&body, &outer_sel, &cx);
  let mut child = match parent.next().unwrap().unwrap() {
    PartialSheetField::First(h) => h.decoder().unwrap(),
    _ => panic!("expected first"),
  };
  let (mut items, mut feed, mut first_name) = (None, None, None);
  while let Some(f) = child.next().unwrap() {
    match f {
      PartialSheetField::Items(lh) => lh
        .decode_into::<Vec<PartialUser>, PartialUser>(&mut items)
        .unwrap(),
      PartialSheetField::Feed(lh) => lh
        .decode_into::<Vec<PartialUser>, PartialUser>(&mut feed)
        .unwrap(),
      PartialSheetField::First(uh) => {
        let mut user_child = uh.decoder().unwrap();
        while let Some(uf) = user_child.next().unwrap() {
          if let PartialUserField::Name(nh) = uf {
            first_name = Some(nh.decode::<&str>().unwrap());
          }
        }
      }
      PartialSheetField::Maybe(_) => panic!("unselected maybe yielded"),
    }
  }
  assert_eq!(
    items
      .unwrap()
      .iter()
      .map(|u| (u.id, u.name.as_deref()))
      .collect::<Vec<_>>(),
    vec![(None, Some("Ada")), (None, Some("Bob"))]
  );
  assert_eq!(
    feed
      .unwrap()
      .iter()
      .map(|u| (u.id, u.name.as_deref()))
      .collect::<Vec<_>>(),
    vec![(Some(1), None)]
  );
  assert_eq!(first_name, Some("Ada"));
  drop(child);
  assert!(parent.next().unwrap().is_none());
}

#[test]
fn child_cursor_reads_whole_and_selected_maps() {
  #[derive(Clone, Copy)]
  enum MapField {
    Entries,
  }
  impl From<MapField> for u32 {
    fn from(_: MapField) -> Self {
      0
    }
  }
  impl Place for MapField {
    const PLACES: u32 = 1;
  }

  // Child body with two streamed map entries on tag 5: 7 -> User(1, "a"), 9 -> User(2, "b").
  let inner_body = [
    0x2a, 11, 8, 7, 18, 7, 8, 1, 18, 1, b'a', 32, 1, 0x2a, 11, 8, 9, 18, 7, 8, 2, 18, 1, b'b', 32,
    1,
  ];
  let mut outer = vec![0x1a, inner_body.len() as u8];
  outer.extend_from_slice(&inner_body);
  let cx = Context::default();

  let classify_map = |key: brina_proto::brina::Key| {
    if key.tag() == 5 {
      map_form(key).map(|form| (MapField::Entries, form))
    } else {
      None
    }
  };
  let classify_parent = |key: brina_proto::brina::Key| {
    if key.tag() == 3 {
      Some((SheetIndex::First, brina_proto::brina::field::Form::Value))
    } else {
      None
    }
  };

  let mut cursor = Cursor::<SheetIndex, 1>::new_in(&outer, &cx, Global);
  assert!(cursor.next(classify_parent, |_| true).unwrap().is_some());
  let mut child = cursor.value::<SingleOf<User>>().child::<1>().unwrap();
  let mut whole: Option<BTreeMap<u32, User>> = None;
  while child
    .next(
      |key| {
        if key.tag() == 5 {
          map_form(key).map(|form| (UserIndex::Id, form))
        } else {
          None
        }
      },
      |_| true,
    )
    .unwrap()
    .is_some()
  {
    child
      .map::<SingleOf<BTreeMap<u32, User>>, SingleOf<u32>, SingleOf<User>>(StreamIds::map(5))
      .decode_into::<BTreeMap<u32, User>, u32, User>(&mut whole)
      .unwrap();
  }
  let whole = whole.unwrap();
  assert_eq!((whole[&7].id, whole[&9].id), (1, 2));

  let name_only = UserSelector::of(&[UserIndex::Name]);
  let mut cursor = Cursor::<SheetIndex, 1>::new_in(&outer, &cx, Global);
  assert!(cursor.next(classify_parent, |_| true).unwrap().is_some());
  let (mut child, _) = cursor
    .partial_value::<ValueOf<User>>(Want::All)
    .child::<1>()
    .unwrap();
  let mut partial: Option<BTreeMap<u32, PartialUser>> = None;
  while child
    .next(
      |key| classify_map(key).map(|(_, form)| (UserIndex::Id, form)),
      |_| true,
    )
    .unwrap()
    .is_some()
  {
    child
      .partial_map::<ValueOf<BTreeMap<u32, User>>, SingleOf<u32>, SingleOf<User>>(
        StreamIds::map(5),
        Want::Part(&name_only),
      )
      .decode_into::<BTreeMap<u32, PartialUser>, u32, PartialUser>(&mut partial)
      .unwrap();
  }
  let partial = partial.unwrap();
  assert_eq!(
    (partial[&7].id, partial[&7].name.as_deref()),
    (None, Some("a"))
  );
  assert_eq!(
    (partial[&9].id, partial[&9].name.as_deref()),
    (None, Some("b"))
  );
}

#[test]
fn nullable_message_whole_and_selected_handles_open_child_decoder() {
  let cx = Context::default();
  let body = [0x12, 7, 0x08, 42, 0x12, 3, b'A', b'd', b'a'];

  let mut parent = Sheet::<Option<User>>::decoder(&body, &cx);
  let mut child = match parent.next().unwrap().unwrap() {
    SheetField::Maybe(h) => h.decoder().unwrap(),
    _ => panic!("expected maybe"),
  };
  let (mut id, mut name) = (None, None);
  while let Some(field) = child.next().unwrap() {
    match field {
      UserField::Id(h) => id = Some(h.decode::<u32>().unwrap()),
      UserField::Name(h) => name = Some(h.decode::<&str>().unwrap()),
      _ => {}
    }
  }
  assert_eq!((id, name), (Some(42), Some("Ada")));
  drop(child);
  assert!(parent.next().unwrap().is_none());

  let mut selector = SheetSelector::<UserSelector>::NONE;
  selector
    .set_maybe(UserSelector::of(&[UserIndex::Name]))
    .unwrap();
  let mut parent = Sheet::<Option<User>>::partial_decoder(&body, &selector, &cx);
  let mut child = match parent.next().unwrap().unwrap() {
    PartialSheetField::Maybe(h) => h.decoder().unwrap(),
    _ => panic!("expected maybe"),
  };
  let mut got = None;
  while let Some(field) = child.next().unwrap() {
    match field {
      PartialUserField::Name(h) => got = Some(h.decode::<&str>().unwrap()),
      _ => panic!("unexpected selected field"),
    }
  }
  assert_eq!(got, Some("Ada"));
  drop(child);
  assert!(parent.next().unwrap().is_none());
}

struct PanickingName;
impl<'de, A> Decode<'de, Brina, StringMarker, A> for PanickingName {
  fn decode(r: &mut Reader<'de>, _: &mut DecodeCx<'_, Brina, A>) -> Result<Self, DecodeError> {
    // Advance past the length byte so the reader sits inside the string payload before panicking.
    let _ = r.varint32()?;
    panic!("caller codec panicked mid-payload");
  }
}

#[test]
fn caught_panic_in_caller_codec_poisons_decoder_and_parent() {
  // Tag 2 (name), length 4, payload `[8, 5, 32, 1]` which looks like valid `id = 5, admin = true`.
  let user_body = [0x12, 4, 8, 5, 32, 1];
  let cx = Context::default();
  let mut decoder = User::decoder(&user_body, &cx);
  let panicked = catch_unwind(AssertUnwindSafe(|| {
    if let UserField::Name(h) = decoder.next().unwrap().unwrap() {
      let _ = h.decode::<PanickingName>();
    }
  }));
  assert!(panicked.is_err());
  let after = decoder.next().err().expect("poisoned decoder must error");
  assert!(matches!(after.kind(), DecodeErrorKind::Rejected(_)));
  assert_eq!(decoder.next().err(), Some(after));

  // Same panic inside a child decoder must poison both child and parent cursors.
  let mut sheet_body = vec![0x1a, user_body.len() as u8];
  sheet_body.extend_from_slice(&user_body);
  sheet_body.extend_from_slice(&[0x12, 2, 0x08, 9]);
  let mut parent = Sheet::<User>::decoder(&sheet_body, &cx);
  let mut child = match parent.next().unwrap().unwrap() {
    SheetField::First(h) => h.decoder().unwrap(),
    _ => panic!("expected first"),
  };
  let panicked = catch_unwind(AssertUnwindSafe(|| {
    if let UserField::Name(h) = child.next().unwrap().unwrap() {
      let _ = h.decode::<PanickingName>();
    }
  }));
  assert!(panicked.is_err());
  assert!(matches!(
    child.next().err().expect("child must be poisoned").kind(),
    DecodeErrorKind::Rejected(_)
  ));
  drop(child);
  assert!(matches!(
    parent.next().err().expect("parent must be poisoned").kind(),
    DecodeErrorKind::Rejected(_)
  ));
}

struct PanickingDropU32 {
  value: u32,
  armed: bool,
}
impl Drop for PanickingDropU32 {
  fn drop(&mut self) {
    if self.armed {
      panic!("slot drop panicked");
    }
  }
}
impl<'de, A> Decode<'de, Brina, SingleOf<u32>, A> for PanickingDropU32 {
  fn decode(r: &mut Reader<'de>, cx: &mut DecodeCx<'_, Brina, A>) -> Result<Self, DecodeError> {
    let value = <u32 as Decode<'de, Brina, SingleOf<u32>, A>>::decode(r, cx)?;
    Ok(Self { value, armed: true })
  }
}

#[test]
fn caught_panic_in_slot_drop_poisons_field_decoder() {
  use brina_proto::context::DuplicateFieldPolicy;
  // Input 1: repeated `id` under LastWins and ProtobufMerge where dropping the replaced value
  // panics before the second record is decoded.
  let repeated = [
    0x08, 0x05, 0x08, 0x08, 0x12, 0x08, 0x61, 0x20, 0x01, 0x12, 0x03, 0x62, 0x63, 0x64,
  ];
  for policy in [
    DuplicateFieldPolicy::LastWins,
    DuplicateFieldPolicy::ProtobufMerge,
  ] {
    let cx = Context::default().with_common(Common::default().with_duplicates(policy));
    let mut decoder = User::decoder(&repeated, &cx);
    let mut slot: Option<PanickingDropU32> = None;
    match decoder.next().unwrap().unwrap() {
      UserField::Id(h) => h.decode_into(&mut slot).unwrap(),
      _ => panic!("expected first id"),
    }
    assert_eq!(slot.as_ref().unwrap().value, 5);
    let panicked = catch_unwind(AssertUnwindSafe(|| {
      match decoder.next().unwrap().unwrap() {
        UserField::Id(h) => {
          let _ = h.decode_into(&mut slot);
        }
        _ => panic!("expected second id"),
      }
    }));
    assert!(panicked.is_err());
    if let Some(left) = slot.as_mut() {
      left.armed = false;
    }
    let after = decoder.next().err().expect("poisoned decoder must error");
    assert!(matches!(after.kind(), DecodeErrorKind::Rejected(_)));
    assert_eq!(decoder.next().err(), Some(after));
  }

  // Input 2: first `id` under Refuse replacing a prefilled slot whose Drop panics.
  let prefilled_body = [0x08, 0x05, 0x08, 0x08, 0x20, 0x01];
  let cx =
    Context::default().with_common(Common::default().with_duplicates(DuplicateFieldPolicy::Refuse));
  let mut decoder = User::decoder(&prefilled_body, &cx);
  let mut slot = Some(PanickingDropU32 {
    value: 99,
    armed: true,
  });
  let panicked = catch_unwind(AssertUnwindSafe(|| {
    match decoder.next().unwrap().unwrap() {
      UserField::Id(h) => {
        let _ = h.decode_into(&mut slot);
      }
      _ => panic!("expected first id"),
    }
  }));
  assert!(panicked.is_err());
  if let Some(left) = slot.as_mut() {
    left.armed = false;
  }
  let after = decoder.next().err().expect("poisoned decoder must error");
  assert!(matches!(after.kind(), DecodeErrorKind::Rejected(_)));
  assert_eq!(decoder.next().err(), Some(after));
}
