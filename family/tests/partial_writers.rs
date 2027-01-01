#![deny(unsafe_code)]
use brina_family::{
  sheet::{Sheet, SheetIndex, SheetSelector},
  user::{PartialUser, PartialUserField, PartialUserRef, User, UserIndex, UserRef, UserSelector},
};
use brina_proto::{
  codec::{Decode, Encode, PartialDecode, PartialEncode},
  context::{DecodeCx, SizeCx, WriteCx},
  error::EncodeError,
  marker::Wire,
  sheer::{self, Context, Out, Projection, Reader, Sheer, SingleOf, ValueOf},
  source::each,
};
use std::{
  future::{Future, ready},
  pin::{Pin, pin},
  rc::Rc,
  sync::atomic::{AtomicUsize, Ordering::SeqCst},
  task::{Context as TaskContext, Poll, Waker},
};

fn user(nick: Option<&str>) -> User {
  User {
    id: 7,
    name: "Ada".into(),
    nick: nick.map(packvec::Utf8Bytes::copy_from_str),
    admin: true,
  }
}
fn supplied(
  mask: u8,
  wanted: &UserSelector,
  nick: Option<&str>,
  cx: &Context,
) -> Result<Vec<u8>, EncodeError> {
  let e = User::partial_encoder(Vec::new(), wanted, cx);
  match mask {
    0 => e.finish(),
    1 => e.encode_id(7_u32)?.finish(),
    2 => e.encode_name("Ada")?.finish(),
    3 => e.encode_id(7_u32)?.encode_name("Ada")?.finish(),
    4 => e.encode_nick(nick)?.finish(),
    5 => e.encode_id(7_u32)?.encode_nick(nick)?.finish(),
    6 => e.encode_name("Ada")?.encode_nick(nick)?.finish(),
    7 => e
      .encode_id(7_u32)?
      .encode_name("Ada")?
      .encode_nick(nick)?
      .finish(),
    8 => e.encode_admin(true)?.finish(),
    9 => e.encode_id(7_u32)?.encode_admin(true)?.finish(),
    10 => e.encode_name("Ada")?.encode_admin(true)?.finish(),
    11 => e
      .encode_id(7_u32)?
      .encode_name("Ada")?
      .encode_admin(true)?
      .finish(),
    12 => e.encode_nick(nick)?.encode_admin(true)?.finish(),
    13 => e
      .encode_id(7_u32)?
      .encode_nick(nick)?
      .encode_admin(true)?
      .finish(),
    14 => e
      .encode_name("Ada")?
      .encode_nick(nick)?
      .encode_admin(true)?
      .finish(),
    15 => e
      .encode_id(7_u32)?
      .encode_name("Ada")?
      .encode_nick(nick)?
      .encode_admin(true)?
      .finish(),
    _ => unreachable!(),
  }
}
#[test]
fn partial_user_subsets_match_records_and_projection() {
  let cx = Context::default();
  let indices = [
    UserIndex::Id,
    UserIndex::Name,
    UserIndex::Nick,
    UserIndex::Admin,
  ];
  for selection in 0_u8..16 {
    let wanted: Vec<_> = indices
      .iter()
      .copied()
      .enumerate()
      .filter_map(|(i, v)| (selection & (1 << i) != 0).then_some(v))
      .collect();
    let selector = UserSelector::of(&wanted);
    for calls in 0_u8..16 {
      for nick in [None, Some("")] {
        let actual = supplied(calls, &selector, nick, &cx).unwrap();
        let selected = selection & calls;
        let mut expected = Vec::new();
        if selected & 1 != 0 {
          expected.extend_from_slice(&[8, 7]);
        }
        if selected & 2 != 0 {
          expected.extend_from_slice(b"\x12\x03Ada");
        }
        if selected & 4 != 0 && nick.is_some() {
          expected.extend_from_slice(&[0x1a, 0]);
        }
        if selected & 8 != 0 {
          expected.extend_from_slice(&[0x20, 1]);
        }
        assert_eq!(
          actual, expected,
          "selection {selection} calls {calls} nick {nick:?}"
        );
        let mut effective = selector.clone();
        for (i, index) in indices.iter().copied().enumerate() {
          if calls & (1 << i) == 0 {
            effective.remove(index);
          }
        }
        assert_eq!(
          actual,
          sheer::to_vec(&Projection::new(&user(nick), &effective), &cx).unwrap()
        );
        let mut fields = User::partial_decoder(&actual, &selector, &cx);
        let mut seen = 0;
        while let Some(field) = fields.next().unwrap() {
          match field {
            PartialUserField::Id(v) => {
              assert_eq!(v.decode::<u32>().unwrap(), 7);
              seen |= 1;
            }
            PartialUserField::Name(v) => {
              assert_eq!(v.decode::<&str>().unwrap(), "Ada");
              seen |= 2;
            }
            PartialUserField::Nick(v) => {
              assert_eq!(v.decode::<&str>().unwrap(), "");
              seen |= 4;
            }
            PartialUserField::Admin(v) => {
              assert!(v.decode::<bool>().unwrap());
              seen |= 8;
            }
          }
        }
        assert_eq!(seen, selected & if nick.is_some() { 15 } else { 11 });
      }
    }
  }
  let only_id = UserSelector::of(&[UserIndex::Id]);
  let mut exact = [0_u8; 2];
  assert_eq!(
    User::partial_encoder(&mut exact[..], &only_id, &cx)
      .encode_id(7_u32)
      .unwrap()
      .finish()
      .unwrap(),
    [8, 7]
  );
  let mut short = [0_u8; 1];
  assert!(matches!(
    User::partial_encoder(&mut short[..], &only_id, &cx).encode_id(7_u32),
    Err(EncodeError::NoRoom(_))
  ));
}

fn run<F: Future>(future: F) -> F::Output {
  let mut future = pin!(future);
  let mut cx = TaskContext::from_waker(Waker::noop());
  loop {
    if let Poll::Ready(output) = future.as_mut().poll(&mut cx) {
      return output;
    }
  }
}
fn assert_send<T: Send>(_: &T) {}
#[derive(Debug)]
struct BorrowedError<'a>(&'a str);
impl From<EncodeError> for BorrowedError<'_> {
  fn from(_: EncodeError) -> Self {
    Self("encode")
  }
}
struct Load<'a, V> {
  value: Option<V>,
  polls: &'a AtomicUsize,
  drops: &'a AtomicUsize,
  remaining: usize,
  fail: Option<&'a str>,
}
impl<'a, V: Unpin> Future for Load<'a, V> {
  type Output = Result<V, BorrowedError<'a>>;
  fn poll(self: Pin<&mut Self>, cx: &mut TaskContext<'_>) -> Poll<Self::Output> {
    let me = self.get_mut();
    me.polls.fetch_add(1, SeqCst);
    if me.remaining > 0 {
      me.remaining -= 1;
      cx.waker().wake_by_ref();
      return Poll::Pending;
    }
    if let Some(error) = me.fail {
      Poll::Ready(Err(BorrowedError(error)))
    } else {
      Poll::Ready(Ok(me.value.take().unwrap()))
    }
  }
}
impl<V> Drop for Load<'_, V> {
  fn drop(&mut self) {
    self.drops.fetch_add(1, SeqCst);
  }
}
fn load<'a, V>(
  value: V,
  polls: &'a AtomicUsize,
  drops: &'a AtomicUsize,
  remaining: usize,
  fail: Option<&'a str>,
) -> Load<'a, V> {
  Load {
    value: Some(value),
    polls,
    drops,
    remaining,
    fail,
  }
}

struct Observed<'a> {
  calls: &'a AtomicUsize,
  drops: &'a AtomicUsize,
}
impl Drop for Observed<'_> {
  fn drop(&mut self) {
    self.drops.fetch_add(1, SeqCst);
  }
}
impl Encode<Sheer, SingleOf<packvec::Utf8Bytes>> for Observed<'_> {
  fn present(&self) -> bool {
    self.calls.fetch_add(1, SeqCst);
    true
  }
  fn encoded_len(&self, _: &mut SizeCx<'_, Sheer>) -> usize {
    self.calls.fetch_add(1, SeqCst);
    2
  }
  fn encode(&self, out: &mut Out<'_>, _: &mut WriteCx<'_, Sheer>) -> Result<(), EncodeError> {
    self.calls.fetch_add(1, SeqCst);
    out.put(b"\x01x")
  }
}
impl PartialEncode<Sheer, SingleOf<packvec::Utf8Bytes>> for Observed<'_> {
  fn partial_encoded_len(&self, _: &(), cx: &mut SizeCx<'_, Sheer>) -> usize {
    self.encoded_len(cx)
  }
  fn partial_encode(
    &self,
    _: &(),
    out: &mut Out<'_>,
    cx: &mut WriteCx<'_, Sheer>,
  ) -> Result<(), EncodeError> {
    self.encode(out, cx)
  }
}

#[test]
fn disabled_values_and_futures_do_not_run() {
  let cx = Context::default();
  let wanted = UserSelector::of(&[UserIndex::Id]);
  let (calls, drops, polls, future_drops) = (
    AtomicUsize::new(0),
    AtomicUsize::new(0),
    AtomicUsize::new(0),
    AtomicUsize::new(0),
  );
  let encoder = User::partial_encoder(Vec::new(), &wanted, &cx)
    .encode_name(Observed {
      calls: &calls,
      drops: &drops,
    })
    .unwrap();
  assert_eq!((calls.load(SeqCst), drops.load(SeqCst)), (0, 1));
  let encoder = encoder.fetch_nick(load(Some("no"), &polls, &future_drops, 0, None));
  assert_eq!((polls.load(SeqCst), future_drops.load(SeqCst)), (0, 1));
  assert_eq!(
    run(encoder.join::<BorrowedError<'_>>())
      .unwrap()
      .finish()
      .unwrap(),
    b""
  );
  assert_eq!(polls.load(SeqCst), 0);
  // A wanted load alongside a disabled load still makes progress.
  let encoder = User::partial_encoder(Vec::new(), &wanted, &cx)
    .fetch_id(ready(Ok::<_, BorrowedError<'_>>(7_u32)))
    .fetch_name(load("no", &polls, &future_drops, 0, None));
  assert_eq!(
    run(encoder.join::<BorrowedError<'_>>())
      .unwrap()
      .finish()
      .unwrap(),
    [8, 7]
  );
  assert_eq!((polls.load(SeqCst), future_drops.load(SeqCst)), (0, 2));
}

#[test]
fn partial_group_waits_before_writing() {
  let cx = Context::default();
  let wanted = UserSelector::ALL;
  let (calls, drops, polls, future_drops) = (
    AtomicUsize::new(0),
    AtomicUsize::new(0),
    AtomicUsize::new(0),
    AtomicUsize::new(0),
  );
  let e = User::partial_encoder(Vec::new(), &wanted, &cx)
    .fetch_name(ready(Ok::<_, BorrowedError<'_>>(Observed {
      calls: &calls,
      drops: &drops,
    })))
    .fetch_nick(load(Some("bee"), &polls, &future_drops, 1, None));
  let mut joined = core::pin::pin!(e.join::<BorrowedError<'_>>());
  let mut task = TaskContext::from_waker(Waker::noop());
  assert!(joined.as_mut().poll(&mut task).is_pending());
  assert_eq!(
    calls.load(SeqCst),
    0,
    "a ready value stays untouched while its sibling waits"
  );
  let encoder = match joined.as_mut().poll(&mut task) {
    Poll::Ready(Ok(encoder)) => encoder,
    _ => panic!("expected group"),
  };
  assert!(calls.load(SeqCst) > 0);
  assert_eq!(encoder.finish().unwrap(), b"\x12\x01x\x1a\x03bee");
}

#[test]
fn partial_fetch_order_send_errors_and_cancellation() {
  let cx = Context::default();
  let wanted = UserSelector::ALL;
  let name = String::from("Ada");
  let nick = String::from("bee");
  let down = String::from("down");
  for (a, b) in [(5, 1), (1, 5)] {
    let (pa, pb, da, db) = (
      AtomicUsize::new(0),
      AtomicUsize::new(0),
      AtomicUsize::new(0),
      AtomicUsize::new(0),
    );
    let e = User::partial_encoder(Vec::new(), &wanted, &cx)
      .encode_id(7_u32)
      .unwrap()
      .fetch_name(load(name.as_str(), &pa, &da, a, None))
      .encode_admin(true)
      .unwrap()
      .fetch_nick(load(Some(nick.as_str()), &pb, &db, b, None));
    let joined = e.join::<BorrowedError<'_>>();
    assert_send(&joined);
    assert_eq!(
      run(joined).unwrap().finish().unwrap(),
      b"\x08\x07\x20\x01\x12\x03Ada\x1a\x03bee"
    );
    assert_eq!((da.load(SeqCst), db.load(SeqCst)), (1, 1));
  }
  let (pa, pb, da, db) = (
    AtomicUsize::new(0),
    AtomicUsize::new(0),
    AtomicUsize::new(0),
    AtomicUsize::new(0),
  );
  let mut buffer = b"prefix".to_vec();
  let e = User::partial_encoder(&mut buffer, &wanted, &cx)
    .encode_id(7_u32)
    .unwrap()
    .fetch_name(load(name.as_str(), &pa, &da, 5, None))
    .fetch_nick(load(Some(nick.as_str()), &pb, &db, 1, Some(&down)));
  let mut joined = Box::pin(e.join::<BorrowedError<'_>>());
  assert_send(&joined);
  let mut task = TaskContext::from_waker(Waker::noop());
  assert!(joined.as_mut().poll(&mut task).is_pending());
  let error = match joined.as_mut().poll(&mut task) {
    Poll::Ready(Err(error)) => error,
    _ => panic!("expected error"),
  };
  assert_eq!(error.0.as_ptr(), down.as_ptr());
  assert_eq!((da.load(SeqCst), db.load(SeqCst)), (1, 1));
  drop(joined);
  assert_eq!(buffer, b"prefix");
  let e = User::partial_encoder(&mut buffer, &wanted, &cx)
    .fetch_name(load(name.as_str(), &pa, &da, 5, None))
    .fetch_nick(load(Some(nick.as_str()), &pb, &db, 5, None));
  let mut joined = Box::pin(e.join::<BorrowedError<'_>>());
  assert!(joined.as_mut().poll(&mut task).is_pending());
  drop(joined);
  assert_eq!((da.load(SeqCst), db.load(SeqCst)), (2, 2));
  assert_eq!(buffer, b"prefix");
  let (pa, pb, da, db) = (
    AtomicUsize::new(0),
    AtomicUsize::new(0),
    AtomicUsize::new(0),
    AtomicUsize::new(0),
  );
  let e = User::partial_encoder(&mut buffer, &wanted, &cx)
    .fetch_name(load(name.as_str(), &pa, &da, 0, Some(&down)))
    .fetch_nick(load(Some(nick.as_str()), &pb, &db, 5, None));
  let mut joined = Box::pin(e.join::<BorrowedError<'_>>());
  assert_send(&joined);
  assert!(matches!(
    joined.as_mut().poll(&mut task),
    Poll::Ready(Err(_))
  ));
  assert_eq!(
    (
      pa.load(SeqCst),
      pb.load(SeqCst),
      da.load(SeqCst),
      db.load(SeqCst)
    ),
    (1, 0, 1, 1)
  );
  drop(joined);
  assert_eq!(buffer, b"prefix");
  let name = Rc::<str>::from("Ada");
  let nick = Rc::<str>::from("bee");
  let e = User::partial_encoder(Vec::new(), &wanted, &cx)
    .fetch_name(async move { Ok::<_, EncodeError>(name) })
    .fetch_nick(async move { Ok::<_, EncodeError>(Some(nick)) });
  assert_eq!(
    run(e.join::<EncodeError>()).unwrap().finish().unwrap(),
    b"\x12\x03Ada\x1a\x03bee"
  );
}

fn framed<M: Wire<Sheer>, V: Encode<Sheer, M> + ?Sized>(value: &V, cx: &Context) -> Vec<u8> {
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

fn framed_partial<M: Wire<Sheer>, V: PartialEncode<Sheer, M> + ?Sized>(
  value: &V,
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

#[test]
fn projected_children_all_shapes_and_empty_frames() {
  let cx = Context::default();
  let source = user(Some("bee"));
  let body = sheer::to_vec(&source, &cx).unwrap();
  let loan: UserRef<'_> = sheer::decode(&body, &cx).unwrap();
  let owned_part: PartialUser = sheer::partial_decode(&body, &UserSelector::ALL, &cx).unwrap();
  let loan_part: PartialUserRef<'_> =
    sheer::partial_decode(&body, &UserSelector::ALL, &cx).unwrap();
  let child = UserSelector::of(&[UserIndex::Name]);
  let mut narrow = SheetSelector::<UserSelector>::NONE;
  narrow.set_first(child.clone()).unwrap();
  narrow.set_feed(child.clone()).unwrap();
  let mut all = SheetSelector::<UserSelector>::NONE;
  all.set_first(UserSelector::ALL).unwrap();
  all.set_feed(UserSelector::ALL).unwrap();
  macro_rules! check {
    ($value:expr) => {{
      let bytes = Sheet::<User>::partial_encoder(Vec::new(), &narrow, &cx)
        .encode_first($value)
        .unwrap()
        .encode_feed(each([$value, $value]))
        .unwrap()
        .finish()
        .unwrap();
      assert_eq!(
        bytes,
        b"\x1a\x05\x12\x03Ada\x22\x05\x12\x03Ada\x22\x05\x12\x03Ada"
      );
      let bytes = Sheet::<User>::partial_encoder(Vec::new(), &all, &cx)
        .encode_first($value)
        .unwrap()
        .encode_feed(each([$value, $value]))
        .unwrap()
        .finish()
        .unwrap();
      let mut expected = vec![0x1a, body.len() as u8];
      expected.extend_from_slice(&body);
      for _ in 0..2 {
        expected.extend([0x22, body.len() as u8]);
        expected.extend_from_slice(&body);
      }
      assert_eq!(bytes, expected);
    }};
  }
  check!(&source);
  check!(&loan);
  check!(&owned_part);
  check!(&loan_part);

  let (future_first, _) =
    sheer::selector::decode::<SheetSelector<UserSelector>>(&[0x11, 1, 0x20], &cx).unwrap();
  assert_eq!(
    Sheet::<User>::partial_encoder(Vec::new(), &future_first, &cx)
      .encode_first(&source)
      .unwrap()
      .finish()
      .unwrap(),
    [0x1a, 0]
  );
  let (future_feed, _) =
    sheer::selector::decode::<SheetSelector<UserSelector>>(&[0x21, 1, 0x20], &cx).unwrap();
  assert_eq!(
    Sheet::<User>::partial_encoder(Vec::new(), &future_feed, &cx)
      .encode_feed(each([&source, &source]))
      .unwrap()
      .finish()
      .unwrap(),
    [0x22, 0, 0x22, 0]
  );
  let mut none = SheetSelector::<UserSelector>::NONE;
  none.set_first(UserSelector::NONE).unwrap();
  assert!(
    Sheet::<User>::partial_encoder(Vec::new(), &none, &cx)
      .encode_first(&source)
      .unwrap()
      .finish()
      .unwrap()
      .is_empty()
  );
}

#[test]
fn sheet_selected_fetches_match_projection() {
  let cx = Context::default();
  let source = user(Some("bee"));
  let child = UserSelector::of(&[UserIndex::Name]);
  let mut selected = SheetSelector::<UserSelector>::NONE;
  selected.set_items(child.clone()).unwrap();
  selected.set_first(child.clone()).unwrap();
  selected.set_feed(child).unwrap();
  let immediate = Sheet::<User>::partial_encoder(Vec::new(), &selected, &cx)
    .encode_items(each([&source]))
    .unwrap()
    .encode_first(&source)
    .unwrap()
    .encode_feed(each([&source]))
    .unwrap()
    .finish()
    .unwrap();
  let e = Sheet::<User>::partial_encoder(Vec::new(), &selected, &cx)
    .fetch_items(ready(Ok::<_, EncodeError>(each([&source]))))
    .fetch_first(ready(Ok::<_, EncodeError>(&source)))
    .fetch_feed(ready(Ok::<_, EncodeError>(each([&source]))));
  assert_eq!(
    run(e.join::<EncodeError>()).unwrap().finish().unwrap(),
    immediate
  );
  let sheet = Sheet {
    items: vec![source.clone()],
    maybe: source.clone(),
    first: source.clone(),
    feed: vec![source.clone()],
  };
  assert_eq!(
    immediate,
    sheer::to_vec(&Projection::new(&sheet, &selected), &cx).unwrap()
  );
  let mut only_first = SheetSelector::<UserSelector>::NONE;
  only_first
    .set_first(UserSelector::of(&[UserIndex::Name]))
    .unwrap();
  let (polls, drops) = (AtomicUsize::new(0), AtomicUsize::new(0));
  let e = Sheet::<User>::partial_encoder(Vec::new(), &only_first, &cx)
    .fetch_first(ready(Ok::<_, BorrowedError<'_>>(&source)))
    .fetch_feed(load(each([&source]), &polls, &drops, 0, None));
  assert_eq!((polls.load(SeqCst), drops.load(SeqCst)), (0, 1));
  assert_eq!(
    run(e.join::<BorrowedError<'_>>())
      .unwrap()
      .finish()
      .unwrap(),
    b"\x1a\x05\x12\x03Ada"
  );
  assert_eq!(polls.load(SeqCst), 0);
}

#[test]
fn marked_children_and_selected_all_numbered_value() {
  use brina_family::{
    fill::{Fill, FillIndex, FillRef, FillSelector, PartialFill, PartialFillRef},
    media::Media,
    price::Price,
  };
  use packvec::{Bytes, Utf8Bytes};
  use std::alloc::System;
  let cx = Context::default();
  let value = Fill {
    price: Price {
      mantissa: 1,
      exponent: None,
    },
    note: Utf8Bytes::copy_from_str_in("note", System),
    tag: None,
  };
  let input = framed::<SingleOf<Fill<System>>, _>(&value, &cx);
  let loan = <FillRef<'_, System> as Decode<'_, Sheer, SingleOf<Fill<System>>, System>>::decode(
    &mut Reader::new(&input),
    &mut DecodeCx::new_in(&cx, System),
  )
  .unwrap();
  let part = <PartialFill<System> as PartialDecode<'_, Sheer, ValueOf<Fill<System>>, System>>::partial_decode(&mut Reader::new(&input), &FillSelector::ALL, &mut DecodeCx::new_in(&cx, System)).unwrap();
  let part_loan = <PartialFillRef<'_, System> as PartialDecode<
    '_,
    Sheer,
    ValueOf<Fill<System>>,
    System,
  >>::partial_decode(
    &mut Reader::new(&input),
    &FillSelector::ALL,
    &mut DecodeCx::new_in(&cx, System),
  )
  .unwrap();
  let mut selected = SheetSelector::<FillSelector>::NONE;
  selected
    .set_first(FillSelector::of(&[FillIndex::Note]))
    .unwrap();
  macro_rules! check {
    ($v:expr) => {{
      let bytes =
        Sheet::<Fill<System>, System>::partial_encoder_in(Vec::new(), &selected, &cx, &System)
          .encode_first($v)
          .unwrap()
          .finish()
          .unwrap();
      assert_eq!(bytes, b"\x1a\x06\x12\x04note");
    }};
  }
  check!(&value);
  check!(&loan);
  check!(&part);
  check!(&part_loan);
  // An unmarked member also accepts an independently supplied cache allocator.
  let only_name = UserSelector::of(&[UserIndex::Name]);
  let _ = User::partial_encoder_in(Vec::new(), &only_name, &cx, &System)
    .encode_name("a")
    .unwrap()
    .finish()
    .unwrap();
  let selected_user = SheetSelector::<UserSelector>::ALL;
  let _ = Sheet::<User>::partial_encoder_in(Vec::new(), &selected_user, &cx, &System)
    .encode_first(user(None))
    .unwrap()
    .finish()
    .unwrap();

  let media = Media::unknown(7, Bytes::copy_from_slice(&[8, 1])).unwrap();
  type Marker = brina_proto::marker::UnionMarker<Media>;
  let mut whole = brina_proto::sheer::field_encoder::FieldWriter::new(
    Vec::new(),
    &cx,
    &brina_proto::alloc::Global,
  );
  whole
    .field::<Marker, _>(&brina_proto::sheer::field::Head::field::<Marker>(3), &media)
    .unwrap();
  assert_eq!(whole.finish().unwrap(), [0x1a, 3, 7, 8, 1]);
  let mut writer = brina_proto::sheer::field_encoder::FieldWriter::new(
    Vec::new(),
    &cx,
    &brina_proto::alloc::Global,
  );
  writer
    .selected_field::<Marker, _>(
      &brina_proto::sheer::field::Head::field::<Marker>(3),
      &media,
      brina_proto::selector::Want::All,
    )
    .unwrap();
  let bytes = writer.finish().unwrap();
  assert_eq!(bytes, [0x1a, 1, 7]);
}

struct Absent;
impl Encode<Sheer, SingleOf<u32>> for Absent {
  fn present(&self) -> bool {
    false
  }
  fn encoded_len(&self, _: &mut SizeCx<'_, Sheer>) -> usize {
    panic!("absent was measured")
  }
  fn encode(&self, _: &mut Out<'_>, _: &mut WriteCx<'_, Sheer>) -> Result<(), EncodeError> {
    panic!("absent was written")
  }
}
impl PartialEncode<Sheer, SingleOf<u32>> for Absent {
  fn partial_encoded_len(&self, _: &(), _: &mut SizeCx<'_, Sheer>) -> usize {
    panic!("absent was measured")
  }
  fn partial_encode(
    &self,
    _: &(),
    _: &mut Out<'_>,
    _: &mut WriteCx<'_, Sheer>,
  ) -> Result<(), EncodeError> {
    panic!("absent was written")
  }
}
struct Changing<'a>(&'a std::cell::Cell<usize>);
impl brina_proto::codec::EachRef<u32> for Changing<'_> {
  fn each<X>(&self, mut f: impl FnMut(&u32) -> Result<(), X>) -> Result<(), X> {
    let calls = self.0.get();
    self.0.set(calls + 1);
    if calls == 0 {
      f(&16_384)?;
    } else {
      f(&1)?;
      f(&2)?;
    }
    Ok(())
  }
}
#[test]
fn nullable_absent_and_stream_count() {
  let cx = Context::default();
  let nullable = SheetSelector::<()>::of(&[SheetIndex::Maybe]);
  assert!(
    Sheet::<Option<u32>>::partial_encoder(Vec::new(), &nullable, &cx)
      .encode_maybe(None::<u32>)
      .unwrap()
      .finish()
      .unwrap()
      .is_empty()
  );
  let first = SheetSelector::<()>::of(&[SheetIndex::First]);
  assert_eq!(
    Sheet::<u32>::partial_encoder(Vec::new(), &first, &cx)
      .encode_first(Absent)
      .err(),
    Some(EncodeError::SizeMismatch)
  );
  let none = SheetSelector::<()>::NONE;
  assert!(
    Sheet::<u32>::partial_encoder(Vec::new(), &none, &cx)
      .encode_first(Absent)
      .unwrap()
      .finish()
      .unwrap()
      .is_empty()
  );
  let feed = SheetSelector::<()>::of(&[SheetIndex::Feed]);
  let nullable_stream = Sheet::<Option<u32>>::partial_encoder(Vec::new(), &feed, &cx)
    .encode_feed(each([None, Some(1_u32)]))
    .unwrap()
    .finish()
    .unwrap();
  assert_eq!(nullable_stream, [0x27, 2, 0, 0x20, 1]);
  let mut fields = Sheet::<Option<u32>>::partial_decoder(&nullable_stream, &feed, &cx);
  let mut values = None;
  while let Some(field) = fields.next().unwrap() {
    if let brina_family::sheet::PartialSheetField::Feed(h) = field {
      h.decode_into::<Vec<Option<u32>>, Option<u32>>(&mut values)
        .unwrap();
    }
  }
  assert_eq!(values, Some(vec![None, Some(1)]));
  let calls = std::cell::Cell::new(0);
  assert_eq!(
    Sheet::<u32>::partial_encoder(Vec::new(), &feed, &cx)
      .encode_feed(Changing(&calls))
      .err(),
    Some(EncodeError::SizeMismatch)
  );
}

#[test]
fn selected_packed_map_preserves_keys_and_projects_values() {
  use brina_proto::{
    selector::Want,
    sheer::{field::Head, field_encoder::FieldWriter},
  };
  use std::collections::BTreeMap;
  let cx = Context::default();
  let values = BTreeMap::from([
    (
      7_u32,
      User {
        id: 1,
        name: "a".into(),
        nick: None,
        admin: true,
      },
    ),
    (
      9_u32,
      User {
        id: 2,
        name: "b".into(),
        nick: None,
        admin: true,
      },
    ),
  ]);
  type Marker = SingleOf<BTreeMap<u32, User>>;
  let head = Head::field::<Marker>(5);
  let selected = UserSelector::of(&[UserIndex::Name]);
  let mut writer = FieldWriter::new(Vec::new(), &cx, &brina_proto::alloc::Global);
  writer
    .selected_field::<Marker, _>(&head, &values, Want::Part(&selected))
    .unwrap();
  let actual = writer.finish().unwrap();
  assert_eq!(
    actual,
    [
      0x2b, 0x11, 2, 7, 0, 0, 0, 9, 0, 0, 0, 3, 0x12, 1, b'a', 3, 0x12, 1, b'b'
    ]
  );
  let mut expected = head.as_bytes().to_vec();
  expected.extend(framed_partial::<Marker, _>(&values, &selected, &cx));
  assert_eq!(actual, expected);
  let mut reader = Reader::new(&actual);
  assert_eq!(
    reader.key().unwrap().unwrap().identifier(),
    head.identifier()
  );
  let result = <BTreeMap<u32, PartialUser> as PartialDecode<'_, Sheer, Marker>>::partial_decode(
    &mut reader,
    &selected,
    &mut DecodeCx::new(&cx),
  )
  .unwrap();
  assert!(reader.is_empty());
  assert_eq!(result.keys().copied().collect::<Vec<_>>(), [7, 9]);
  assert_eq!(
    (result[&7].id, result[&7].name.as_deref()),
    (None, Some("a"))
  );
  assert_eq!(
    (result[&9].id, result[&9].name.as_deref()),
    (None, Some("b"))
  );
}

#[test]
fn partial_prior_error_prevents_future_construction() {
  let cx = Context::default();
  let selected = UserSelector::ALL;
  let (made, polled) = (std::cell::Cell::new(0), std::cell::Cell::new(0));
  let mut short = [0_u8; 0];
  let failed: Result<(), EncodeError> = (|| {
    let _pending = User::partial_encoder(&mut short[..], &selected, &cx)
      .encode_id(7_u32)?
      .fetch_name({
        made.set(made.get() + 1);
        async {
          polled.set(polled.get() + 1);
          Ok::<_, EncodeError>("Ada")
        }
      });
    Ok(())
  })();
  assert!(matches!(failed, Err(EncodeError::NoRoom(_))));
  assert_eq!((made.get(), polled.get()), (0, 0));
  let e = User::partial_encoder(Vec::new(), &selected, &cx)
    .encode_id(7_u32)
    .unwrap()
    .fetch_name({
      made.set(made.get() + 1);
      async {
        polled.set(polled.get() + 1);
        Ok::<_, EncodeError>("Ada")
      }
    });
  assert_eq!(
    run(e.join::<EncodeError>()).unwrap().finish().unwrap(),
    b"\x08\x07\x12\x03Ada"
  );
  assert_eq!((made.get(), polled.get()), (1, 1));
}

#[test]
fn selected_field_and_list_match_projection_on_unknown_union_members() {
  use brina_family::media::{Media, MediaSelector};
  use brina_proto::{
    codec::{Encode, PartialEncode},
    marker::{ObjectMarker, UnionMarker},
    selector::Want,
    shape::{Message, Never, Selectable, ascending},
    sheer::{
      Pass, Projection, Whole, WriteFields,
      field::Head,
      field_encoder::{FieldWriter, Unnamed},
      stream::StreamIds,
      to_vec,
    },
  };
  use packvec::Bytes;

  type MediaMarker = UnionMarker<Media>;

  struct Wrapper {
    media: Media,
  }
  brina_proto::message_selector! {
    tagged WrapperSelector [] WrapperIndex 1 {
      media want_media set_media: MediaSelector = Media 0,
    }
  }
  impl Selectable for Wrapper {
    type Selector = WrapperSelector;
    type Null = Never;
  }
  impl Message for Wrapper {
    type Index = WrapperIndex;
    const NAME: &'static str = "Wrapper";
    const TAGS: &'static [u32] = ascending(&[1]);
    fn selects(sel: &Self::Selector, field: WrapperIndex) -> bool {
      sel.contains(field)
    }
  }
  impl Whole for Wrapper {
    type Selector = WrapperSelector;
  }
  impl WriteFields<WrapperSelector> for Wrapper {
    fn write_fields<P: Pass>(&self, sel: &WrapperSelector, to: &mut P) -> Result<(), P::Stop> {
      to.field::<MediaMarker, _>(
        &Head::field::<MediaMarker>(1),
        Some(&self.media),
        sel.want_media(),
      )
    }
  }
  brina_proto::sheer_codec! { message [] Wrapper; }

  struct Envelope {
    media: Media,
    child: Wrapper,
    stream: Vec<Media>,
    children: Vec<Wrapper>,
  }
  brina_proto::message_selector! {
    tagged EnvelopeSelector [] EnvelopeIndex 1 {
      media want_media set_media: MediaSelector = Media 0,
      child want_child set_child: WrapperSelector = Child 1,
      stream want_stream set_stream: MediaSelector = Stream 2,
      children want_children set_children: WrapperSelector = Children 3,
    }
  }
  impl Whole for Envelope {
    type Selector = EnvelopeSelector;
  }
  impl WriteFields<EnvelopeSelector> for Envelope {
    fn write_fields<P: Pass>(&self, sel: &EnvelopeSelector, to: &mut P) -> Result<(), P::Stop> {
      to.field::<MediaMarker, _>(
        &Head::field::<MediaMarker>(1),
        Some(&self.media),
        sel.want_media(),
      )?;
      to.field::<ObjectMarker<Wrapper>, _>(
        &Head::field::<ObjectMarker<Wrapper>>(2),
        Some(&self.child),
        sel.want_child(),
      )?;
      to.list::<MediaMarker, _, _>(
        &StreamIds::list::<MediaMarker>(3),
        Some(&self.stream),
        sel.want_stream(),
      )?;
      to.list::<ObjectMarker<Wrapper>, _, _>(
        &StreamIds::list::<ObjectMarker<Wrapper>>(4),
        Some(&self.children),
        sel.want_children(),
      )
    }
  }

  let cx = Context::default();
  let unknown = Media::unknown(7, Bytes::copy_from_slice(&[8, 1])).unwrap();
  let envelope = Envelope {
    media: unknown.clone(),
    child: Wrapper {
      media: unknown.clone(),
    },
    stream: vec![unknown.clone()],
    children: vec![Wrapper {
      media: unknown.clone(),
    }],
  };

  let media_head = Head::field::<MediaMarker>(1);
  let child_head = Head::field::<ObjectMarker<Wrapper>>(2);
  let stream_ids = StreamIds::list::<MediaMarker>(3);
  let children_ids = StreamIds::list::<ObjectMarker<Wrapper>>(4);

  // Whole encoding preserves the unknown member's body in both encoders.
  let whole_projection = to_vec(&envelope, &cx).unwrap();
  let mut whole_writer = FieldWriter::new(Vec::new(), &cx, Unnamed);
  whole_writer
    .field::<MediaMarker, _>(&media_head, &envelope.media)
    .unwrap();
  whole_writer
    .field::<ObjectMarker<Wrapper>, _>(&child_head, &envelope.child)
    .unwrap();
  whole_writer
    .list::<MediaMarker, _, _>(&stream_ids, &envelope.stream)
    .unwrap();
  whole_writer
    .list::<ObjectMarker<Wrapper>, _, _>(&children_ids, &envelope.children)
    .unwrap();
  let whole_field = whole_writer.finish().unwrap();
  assert_eq!(whole_field, whole_projection);
  assert_eq!(
    whole_projection,
    [
      0x0a, 3, 7, 8, 1, // media
      0x12, 5, 0x0a, 3, 7, 8, 1, // child { media }
      0x1a, 3, 7, 8, 1, // stream[0]
      0x22, 5, 0x0a, 3, 7, 8, 1, // children[0] { media }
    ]
  );

  // Projected encoding omits the unknown body everywhere under both Want::All and Want::Part.
  let mut named = EnvelopeSelector::NONE;
  named.set_media(MediaSelector::ALL).unwrap();
  named
    .set_child(WrapperSelector::of(&[WrapperIndex::Media]))
    .unwrap();
  named.set_stream(MediaSelector::ALL).unwrap();
  named
    .set_children(WrapperSelector::of(&[WrapperIndex::Media]))
    .unwrap();

  let expected_projected = [
    0x0a, 1, 7, // media
    0x12, 3, 0x0a, 1, 7, // child { media }
    0x1a, 1, 7, // stream[0]
    0x22, 3, 0x0a, 1, 7, // children[0] { media }
  ];

  for sel in [EnvelopeSelector::ALL, named] {
    let projected = to_vec(&Projection::new(&envelope, &sel), &cx).unwrap();
    assert_eq!(projected, expected_projected);

    let mut writer = FieldWriter::new(Vec::new(), &cx, Unnamed);
    writer
      .selected_field::<MediaMarker, _>(&media_head, &envelope.media, sel.want_media())
      .unwrap();
    writer
      .selected_field::<ObjectMarker<Wrapper>, _>(&child_head, &envelope.child, sel.want_child())
      .unwrap();
    writer
      .selected_list::<MediaMarker, _, _>(&stream_ids, &envelope.stream, sel.want_stream())
      .unwrap();
    writer
      .selected_list::<ObjectMarker<Wrapper>, _, _>(
        &children_ids,
        &envelope.children,
        sel.want_children(),
      )
      .unwrap();
    assert_eq!(writer.finish().unwrap(), projected);
  }

  // Want::All takes the whole-child shortcut while keeping cx.projects() set.
  struct WholeShortcutOnly;
  impl Encode<Sheer, SingleOf<u32>> for WholeShortcutOnly {
    fn encoded_len(&self, cx: &mut SizeCx<'_, Sheer>) -> usize {
      assert!(cx.projects(), "size pass must mark projection");
      1
    }
    fn encode(&self, out: &mut Out<'_>, cx: &mut WriteCx<'_, Sheer>) -> Result<(), EncodeError> {
      assert!(cx.projects(), "write pass must mark projection");
      out.varint32(5)
    }
  }
  impl PartialEncode<Sheer, SingleOf<u32>> for WholeShortcutOnly {
    fn partial_encoded_len(&self, _: &(), _: &mut SizeCx<'_, Sheer>) -> usize {
      panic!("Want::All must use the whole-child shortcut");
    }
    fn partial_encode(
      &self,
      _: &(),
      _: &mut Out<'_>,
      _: &mut WriteCx<'_, Sheer>,
    ) -> Result<(), EncodeError> {
      panic!("Want::All must use the whole-child shortcut");
    }
  }

  let mut shortcut = FieldWriter::new(Vec::new(), &cx, Unnamed);
  shortcut
    .selected_field::<SingleOf<u32>, _>(
      &Head::field::<SingleOf<u32>>(1),
      &WholeShortcutOnly,
      Want::All,
    )
    .unwrap();
  shortcut
    .selected_list::<SingleOf<u32>, _, _>(
      &StreamIds::list::<SingleOf<u32>>(2),
      &[WholeShortcutOnly][..],
      Want::All,
    )
    .unwrap();
  assert_eq!(shortcut.finish().unwrap(), [0x08, 5, 0x10, 5]);
}
