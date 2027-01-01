#![deny(unsafe_code)]
use brina_family::user::User;
use brina_proto::{error::EncodeError, sheer::Context};
use std::{
  future::{Future, ready},
  pin::{Pin, pin},
  rc::Rc,
  sync::atomic::{AtomicUsize, Ordering::SeqCst},
  task::{Context as TaskContext, Poll, Waker},
};

fn poll<F: Future>(future: Pin<&mut F>) -> Poll<F::Output> {
  future.poll(&mut TaskContext::from_waker(Waker::noop()))
}
fn run_counted<F: Future>(future: F) -> (F::Output, usize) {
  let mut future = pin!(future);
  for count in 1..=100 {
    if let Poll::Ready(value) = poll(future.as_mut()) {
      return (value, count);
    }
  }
  panic!("future did not complete within 100 polls")
}
fn run<F: Future>(future: F) -> F::Output {
  run_counted(future).0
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
  remaining: usize,
  polls: &'a AtomicUsize,
  drops: &'a AtomicUsize,
  fail: Option<&'a str>,
}
impl<'a, V: Unpin> Future for Load<'a, V> {
  type Output = Result<V, BorrowedError<'a>>;
  fn poll(self: Pin<&mut Self>, cx: &mut TaskContext<'_>) -> Poll<Self::Output> {
    let this = self.get_mut();
    this.polls.fetch_add(1, SeqCst);
    if this.remaining != 0 {
      this.remaining -= 1;
      cx.waker().wake_by_ref();
      return Poll::Pending;
    }
    if let Some(error) = this.fail {
      return Poll::Ready(Err(BorrowedError(error)));
    }
    Poll::Ready(Ok(this.value.take().unwrap()))
  }
}
impl<V> Drop for Load<'_, V> {
  fn drop(&mut self) {
    self.drops.fetch_add(1, SeqCst);
  }
}
fn load<'a, V>(
  value: V,
  remaining: usize,
  polls: &'a AtomicUsize,
  drops: &'a AtomicUsize,
  fail: Option<&'a str>,
) -> Load<'a, V> {
  Load {
    value: Some(value),
    remaining,
    polls,
    drops,
    fail,
  }
}

#[test]
fn joined_order_and_borrowed_send() {
  let context = Context::default();
  let name = String::from("Ada");
  let nickname = String::from("bee");
  for (first, second, expected) in [(9, 5, (10, 6)), (5, 9, (6, 10))] {
    let (pa, pb, da, db) = (
      AtomicUsize::new(0),
      AtomicUsize::new(0),
      AtomicUsize::new(0),
      AtomicUsize::new(0),
    );
    let mut memory = [0_u8; 128];
    let encoder = User::encoder(&mut memory[..], &context)
      .encode_id(300_u32)
      .unwrap()
      .fetch_name(load(name.as_str(), first, &pa, &da, None))
      .fetch_nick(load(Some(nickname.as_str()), second, &pb, &db, None));
    let joined = encoder.join::<BorrowedError<'_>>();
    assert_send(&joined);
    let wrapper = async move {
      joined
        .await?
        .encode_admin(true)?
        .finish()
        .map_err(BorrowedError::from)
    };
    assert_send(&wrapper);
    let (result, outer_polls) = run_counted(wrapper);
    assert_eq!(
      result.unwrap(),
      b"\x08\xac\x02\x12\x03Ada\x1a\x03bee\x20\x01"
    );
    assert_eq!(outer_polls, 10, "both loads make progress on each poll");
    assert_eq!((pa.load(SeqCst), pb.load(SeqCst)), expected);
    assert_eq!((da.load(SeqCst), db.load(SeqCst)), (1, 1));
  }
}

#[test]
fn mixed_synchronous_and_queued_order() -> Result<(), EncodeError> {
  let context = Context::default();
  let mut memory = [0_u8; 128];
  let encoder = User::encoder(&mut memory[..], &context)
    .encode_id(300_u32)?
    .fetch_name(ready(Ok::<_, EncodeError>("Ada")))
    .encode_admin(true)?
    .fetch_nick(ready(Ok::<_, EncodeError>(Some("bee"))));
  let bytes = run(encoder.join::<EncodeError>())?.finish()?;
  assert_eq!(bytes, b"\x08\xac\x02\x20\x01\x12\x03Ada\x1a\x03bee");
  let mut memory = [0_u8; 128];
  let encoder = User::encoder(&mut memory[..], &context)
    .fetch_id(ready(Ok::<_, EncodeError>(300_u32)))
    .fetch_name(ready(Ok::<_, EncodeError>("Ada")));
  let encoder = run(encoder.join::<EncodeError>())?
    .encode_admin(true)?
    .fetch_nick(ready(Ok::<_, EncodeError>(Some("bee"))));
  let bytes = run(encoder.join::<EncodeError>())?.finish()?;
  assert_eq!(bytes, b"\x08\xac\x02\x12\x03Ada\x20\x01\x1a\x03bee");
  Ok(())
}

#[test]
fn error_drops_siblings_before_return() {
  let context = Context::default();
  let (pa, pb, da, db) = (
    AtomicUsize::new(0),
    AtomicUsize::new(0),
    AtomicUsize::new(0),
    AtomicUsize::new(0),
  );
  let down = String::from("down");
  let mut buffer = b"prefix".to_vec();
  let encoder = User::encoder(&mut buffer, &context)
    .encode_id(1_u32)
    .unwrap()
    .fetch_name(load("Ada", 9, &pa, &da, None))
    .fetch_nick(load(Some("bee"), 2, &pb, &db, Some(down.as_str())))
    .encode_admin(true)
    .unwrap();
  let joined = encoder.join::<BorrowedError<'_>>();
  assert_send(&joined);
  let mut joined = Box::pin(joined);
  assert!(poll(joined.as_mut()).is_pending());
  assert!(poll(joined.as_mut()).is_pending());
  let error = match poll(joined.as_mut()) {
    Poll::Ready(Err(e)) => e,
    _ => panic!("expected error"),
  };
  assert_eq!(error.0, "down");
  assert_eq!(
    (da.load(SeqCst), db.load(SeqCst)),
    (1, 1),
    "siblings were dropped before Ready"
  );
  assert_eq!((pa.load(SeqCst), pb.load(SeqCst)), (3, 3));
  drop(joined);
  assert_eq!(&buffer, b"prefix");
  let bytes = User::encoder(&mut buffer, &context)
    .encode_id(2_u32)
    .unwrap()
    .encode_name("B")
    .unwrap()
    .encode_admin(true)
    .unwrap()
    .finish()
    .unwrap();
  assert_eq!(bytes, b"\x08\x02\x12\x01B\x20\x01");

  let (pa, pb, da, db) = (
    AtomicUsize::new(0),
    AtomicUsize::new(0),
    AtomicUsize::new(0),
    AtomicUsize::new(0),
  );
  let mut memory = [0_u8; 128];
  let encoder = User::encoder(&mut memory[..], &context)
    .encode_id(1_u32)
    .unwrap()
    .fetch_name(load("Ada", 0, &pa, &da, Some(down.as_str())))
    .fetch_nick(load(Some("bee"), 5, &pb, &db, None))
    .encode_admin(true)
    .unwrap();
  let mut joined = std::pin::pin!(encoder.join::<BorrowedError<'_>>());
  assert!(matches!(poll(joined.as_mut()), Poll::Ready(Err(_))));
  assert_eq!(
    pb.load(SeqCst),
    0,
    "a later future is not polled after the first error"
  );
  assert_eq!((da.load(SeqCst), db.load(SeqCst)), (1, 1));
}

#[test]
fn outside_drop_and_local_futures() {
  let context = Context::default();
  let (pa, pb, da, db) = (
    AtomicUsize::new(0),
    AtomicUsize::new(0),
    AtomicUsize::new(0),
    AtomicUsize::new(0),
  );
  let mut memory = [0_u8; 128];
  let encoder = User::encoder(&mut memory[..], &context)
    .encode_id(1_u32)
    .unwrap()
    .fetch_name(load("Ada", 9, &pa, &da, None))
    .fetch_nick(load(Some("bee"), 5, &pb, &db, None))
    .encode_admin(true)
    .unwrap();
  let mut joined = Box::pin(encoder.join::<BorrowedError<'_>>());
  assert!(poll(joined.as_mut()).is_pending());
  assert_eq!(
    (da.load(SeqCst), db.load(SeqCst)),
    (0, 0),
    "loads stay alive while the join is pending"
  );
  drop(joined);
  assert_eq!((da.load(SeqCst), db.load(SeqCst)), (1, 1));
  let name = Rc::<str>::from("Ada");
  let nick = Rc::<str>::from("bee");
  let mut memory = [0_u8; 128];
  let encoder = User::encoder(&mut memory[..], &context)
    .encode_id(1_u32)
    .unwrap()
    .fetch_name(async move { Ok::<_, EncodeError>(name) })
    .fetch_nick(async move { Ok::<_, EncodeError>(Some(nick)) })
    .encode_admin(true)
    .unwrap();
  let bytes = run(encoder.join::<EncodeError>())
    .unwrap()
    .finish()
    .unwrap();
  assert_eq!(bytes, b"\x08\x01\x20\x01\x12\x03Ada\x1a\x03bee");
}

macro_rules! a_text {
  ($($ty:ty),*) => {$(
    impl brina_proto::shape::Selectable for $ty {
      type Selector = ();
      type Null = brina_proto::shape::Never;
    }
  )*};
}
a_text!(Observed<'_>, ImmediateFailure, Earlier<'_>, Later<'_>);

struct Observed<'a> {
  text: &'a str,
  calls: &'a AtomicUsize,
}
impl
  brina_proto::codec::Encode<
    brina_proto::sheer::Sheer,
    brina_proto::sheer::SingleOf<packvec::Utf8Bytes>,
  > for Observed<'_>
{
  fn present(&self) -> bool {
    self.calls.fetch_add(1, SeqCst);
    true
  }
  fn encoded_len(
    &self,
    cx: &mut brina_proto::context::SizeCx<'_, brina_proto::sheer::Sheer>,
  ) -> usize {
    self.calls.fetch_add(1, SeqCst);
    <str as brina_proto::codec::Encode<
      brina_proto::sheer::Sheer,
      brina_proto::sheer::SingleOf<packvec::Utf8Bytes>,
    >>::encoded_len(self.text, cx)
  }
  fn encode(
    &self,
    out: &mut brina_proto::sheer::Out<'_>,
    cx: &mut brina_proto::context::WriteCx<'_, brina_proto::sheer::Sheer>,
  ) -> Result<(), EncodeError> {
    self.calls.fetch_add(1, SeqCst);
    <str as brina_proto::codec::Encode<
      brina_proto::sheer::Sheer,
      brina_proto::sheer::SingleOf<packvec::Utf8Bytes>,
    >>::encode(self.text, out, cx)
  }
}

#[test]
fn no_group_write_until_every_load_is_ready() {
  let context = Context::default();
  let calls = AtomicUsize::new(0);
  let polls = AtomicUsize::new(0);
  let drops = AtomicUsize::new(0);
  let mut memory = [0_u8; 128];
  let encoder = User::encoder(&mut memory[..], &context)
    .encode_id(1_u32)
    .unwrap()
    .fetch_name(ready(Ok::<_, BorrowedError<'_>>(Observed {
      text: "Ada",
      calls: &calls,
    })))
    .fetch_nick(load(Some("bee"), 1, &polls, &drops, None))
    .encode_admin(true)
    .unwrap();
  let mut joined = std::pin::pin!(encoder.join::<BorrowedError<'_>>());
  assert!(poll(joined.as_mut()).is_pending());
  assert_eq!(
    calls.load(SeqCst),
    0,
    "ready value is not measured or written while a sibling waits"
  );
  let encoder = match poll(joined.as_mut()) {
    Poll::Ready(Ok(e)) => e,
    _ => panic!("expected complete group"),
  };
  assert!(calls.load(SeqCst) > 0);
  assert_eq!(
    encoder.finish().unwrap(),
    b"\x08\x01\x20\x01\x12\x03Ada\x1a\x03bee"
  );
}

#[test]
fn generic_map_and_stream_inference() -> Result<(), EncodeError> {
  use brina_family::sheet::Sheet;
  use brina_proto::{
    sheer,
    source::{distinct, each, entries},
  };
  use packvec::Utf8Bytes;
  use std::collections::{BTreeMap, BTreeSet};
  type Map = BTreeMap<Utf8Bytes, Option<u32>>;
  let context = Context::default();
  #[allow(
    clippy::mutable_key_type,
    reason = "Utf8Bytes keys compare by immutable UTF-8 bytes"
  )]
  let mut map = Map::new();
  map.insert("a".into(), Some(1));
  let expected = Sheet::<Map> {
    items: vec![],
    maybe: map.clone(),
    first: map,
    feed: vec![],
  };
  let expected = sheer::to_vec(&expected, &context).unwrap();
  let mut memory = [0_u8; 256];
  let encoder = Sheet::<Map>::encoder(&mut memory[..], &context)
    .fetch_items(ready(Ok::<_, EncodeError>(each([] as [Map; 0]))))
    .fetch_maybe(ready(Ok::<_, EncodeError>(entries([("a", Some(1_u32))]))))
    .fetch_first(ready(Ok::<_, EncodeError>(entries([("a", Some(1_u32))]))))
    .fetch_feed(ready(Ok::<_, EncodeError>(each([] as [Map; 0]))));
  assert_eq!(run(encoder.join::<EncodeError>())?.finish()?, expected);
  type Set = BTreeSet<u32>;
  let set = Set::from([1_u32, 2]);
  let expected = sheer::to_vec(
    &Sheet::<Set> {
      items: vec![],
      maybe: set.clone(),
      first: set,
      feed: vec![],
    },
    &context,
  )
  .unwrap();
  let mut memory = [0_u8; 256];
  let encoder = Sheet::<Set>::encoder(&mut memory[..], &context)
    .fetch_items(ready(Ok::<_, EncodeError>(each([] as [Set; 0]))))
    .fetch_maybe(ready(Ok::<_, EncodeError>(distinct([1_u32, 2]))))
    .fetch_first(ready(Ok::<_, EncodeError>(distinct([1_u32, 2]))))
    .fetch_feed(ready(Ok::<_, EncodeError>(each([] as [Set; 0]))));
  assert_eq!(run(encoder.join::<EncodeError>())?.finish()?, expected);
  let expected = sheer::to_vec(
    &Sheet::<u32> {
      items: vec![1],
      maybe: 2,
      first: 3,
      feed: vec![4, 5],
    },
    &context,
  )
  .unwrap();
  let mut memory = [0_u8; 256];
  let encoder = Sheet::<u32>::encoder(&mut memory[..], &context)
    .fetch_items(ready(Ok::<_, EncodeError>(each([1_u32]))))
    .fetch_maybe(ready(Ok::<_, EncodeError>(2_u32)))
    .fetch_first(ready(Ok::<_, EncodeError>(3_u32)))
    .fetch_feed(ready(Ok::<_, EncodeError>(each([4_u32, 5]))));
  assert_eq!(
    run(encoder.join::<EncodeError>())?.finish()?,
    expected,
    "nonempty queued stream"
  );
  Ok(())
}

#[test]
fn borrowed_non_global_fill_inference() -> Result<(), EncodeError> {
  use brina_family::{
    fill::Fill,
    price::Price,
    trade::{Trade, TradeRef},
  };
  use brina_proto::{
    sheer,
    source::{each, joined},
  };
  use packvec::{Bytes, Utf8Bytes};
  use std::alloc::System;
  let context = Context::default();
  let mut fills = Vec::new_in(System);
  fills.push(Fill {
    price: Price {
      mantissa: 8,
      exponent: None,
    },
    note: Utf8Bytes::copy_from_str_in("filled", System),
    tag: None,
  });
  let value = Trade {
    id: 7,
    fills,
    marks: Vec::new_in(System),
    tags: Vec::new_in(System),
    raw: Bytes::new_in(System),
    next: None,
  };
  let expected = sheer::to_vec(&value, &context).unwrap();
  let loan: TradeRef<'_, System> = sheer::decode_in(&expected, &context, System).unwrap();
  let mut memory = [0_u8; 256];
  let encoder = Trade::encoder(&mut memory[..], &context)
    .fetch_id(ready(Ok::<_, EncodeError>(loan.id())))
    .fetch_fills(ready(Ok::<_, EncodeError>(each(loan.fills().iter()))))
    .fetch_marks(ready(Ok::<_, EncodeError>(loan.marks())))
    .fetch_tags(ready(Ok::<_, EncodeError>(loan.tags())))
    .fetch_raw(ready(Ok::<_, EncodeError>(loan.raw())))
    .fetch_next(ready(Ok::<_, EncodeError>(None::<&Trade>)));
  assert_eq!(run(encoder.join::<EncodeError>())?.finish()?, expected);
  let plain = Trade {
    id: 8,
    fills: vec![],
    marks: vec![],
    tags: vec![],
    raw: Bytes::copy_from_slice(b"abc"),
    next: None,
  };
  let expected = sheer::to_vec(&plain, &context).unwrap();
  let mut memory = [0_u8; 256];
  let encoder = Trade::encoder(&mut memory[..], &context)
    .fetch_id(ready(Ok::<_, EncodeError>(8_u32)))
    .fetch_fills(ready(Ok::<_, EncodeError>([] as [Fill; 0])))
    .fetch_marks(ready(Ok::<_, EncodeError>([] as [u32; 0])))
    .fetch_tags(ready(Ok::<_, EncodeError>([] as [Option<Utf8Bytes>; 0])))
    .fetch_raw(ready(Ok::<_, EncodeError>(joined(
      [&b"a"[..], &b"c"[..]],
      &b"b"[..],
    ))))
    .fetch_next(ready(Ok::<_, EncodeError>(None::<&Trade>)));
  assert_eq!(run(encoder.join::<EncodeError>())?.finish()?, expected);
  Ok(())
}

struct ImmediateFailure;
impl
  brina_proto::codec::Encode<
    brina_proto::sheer::Sheer,
    brina_proto::sheer::SingleOf<packvec::Utf8Bytes>,
  > for ImmediateFailure
{
  fn encoded_len(
    &self,
    _: &mut brina_proto::context::SizeCx<'_, brina_proto::sheer::Sheer>,
  ) -> usize {
    2
  }
  fn encode(
    &self,
    _: &mut brina_proto::sheer::Out<'_>,
    _: &mut brina_proto::context::WriteCx<'_, brina_proto::sheer::Sheer>,
  ) -> Result<(), EncodeError> {
    Err(EncodeError::TooLong)
  }
}
#[test]
fn prior_error_never_constructs_a_load() {
  let context = Context::default();
  let made = AtomicUsize::new(0);
  let polls = AtomicUsize::new(0);
  let drops = AtomicUsize::new(0);
  let queued_polls = AtomicUsize::new(0);
  let queued_drops = AtomicUsize::new(0);
  let mut memory = [0_u8; 128];
  let result = (|| -> Result<(), EncodeError> {
    let encoder = User::encoder(&mut memory[..], &context)
      .encode_id(1_u32)?
      .fetch_nick(load(Some("queued"), 5, &queued_polls, &queued_drops, None))
      .encode_name(ImmediateFailure)?;
    let _pending = encoder.fetch_admin({
      made.fetch_add(1, SeqCst);
      load(true, 5, &polls, &drops, None)
    });
    Ok(())
  })();
  assert!(matches!(result, Err(EncodeError::TooLong)));
  assert_eq!(
    (made.load(SeqCst), polls.load(SeqCst), drops.load(SeqCst)),
    (0, 0, 0)
  );
  assert_eq!(
    (queued_polls.load(SeqCst), queued_drops.load(SeqCst)),
    (0, 1)
  );
}

async fn borrowed_text<'a>(text: &'a str) -> Result<&'a str, BorrowedError<'a>> {
  ready(()).await;
  if text.is_empty() {
    Err(BorrowedError(text))
  } else {
    Ok(text)
  }
}
async fn borrowed_nick<'a>(text: &'a str) -> Result<Option<&'a str>, BorrowedError<'a>> {
  Ok(Some(borrowed_text(text).await?))
}
async fn inferred_join<'b, 'a>(
  memory: &'b mut [u8],
  context: &Context,
  name: &'a str,
  nick: &'a str,
) -> Result<&'b mut [u8], BorrowedError<'a>> {
  let encoder = User::encoder(memory, context)
    .encode_id(300_u32)?
    .fetch_name(borrowed_text(name))
    .fetch_nick(borrowed_nick(nick))
    .join()
    .await?
    .encode_admin(true)?;
  Ok(encoder.finish()?)
}
#[test]
fn borrowed_loads_infer_join_error() {
  let context = Context::default();
  let name = String::from("Ada");
  let nick = String::from("bee");
  let mut memory = [0_u8; 128];
  let future = inferred_join(&mut memory, &context, &name, &nick);
  assert_send(&future);
  assert_eq!(
    run(future).unwrap(),
    b"\x08\xac\x02\x12\x03Ada\x1a\x03bee\x20\x01"
  );
}

#[test]
fn all_user_fields_fetched() -> Result<(), EncodeError> {
  use brina_proto::source::{joined, shown};
  let context = Context::default();
  let mut memory = [0_u8; 128];
  let encoder = User::encoder(&mut memory[..], &context)
    .fetch_id(ready(Ok::<_, EncodeError>(300_u32)))
    .fetch_name(ready(Ok::<_, EncodeError>(joined(["A", "a"], "d"))))
    .fetch_nick(ready(Ok::<_, EncodeError>(Some(joined(["b", "e"], "e")))))
    .fetch_admin(ready(Ok::<_, EncodeError>(true)));
  assert_eq!(
    run(encoder.join::<EncodeError>())?.finish()?,
    b"\x08\xac\x02\x12\x03Ada\x1a\x03bee\x20\x01"
  );
  let mut memory = [0_u8; 128];
  let encoder = User::encoder(&mut memory[..], &context)
    .fetch_id(ready(Ok::<_, EncodeError>(300_u32)))
    .fetch_name(ready(Ok::<_, EncodeError>(shown("Ada"))))
    .fetch_nick(ready(Ok::<_, EncodeError>(None::<&str>)))
    .fetch_admin(ready(Ok::<_, EncodeError>(true)));
  assert_eq!(
    run(encoder.join::<EncodeError>())?.finish()?,
    b"\x08\xac\x02\x12\x03Ada\x20\x01"
  );
  Ok(())
}

struct EnteredGuard<'a>(&'a AtomicUsize);
impl Drop for EnteredGuard<'_> {
  fn drop(&mut self) {
    self.0.fetch_add(1, SeqCst);
  }
}
#[test]
fn join_drops_entered_guard_before_return() {
  use brina_proto::sheer::fetch;
  let guard_drops = AtomicUsize::new(0);
  let (pa, pb, da, db) = (
    AtomicUsize::new(0),
    AtomicUsize::new(0),
    AtomicUsize::new(0),
    AtomicUsize::new(0),
  );
  let group = fetch::more(
    fetch::more(fetch::Nil, load("Ada", 10, &pa, &da, None), ()),
    load("bee", 0, &pb, &db, Some("down")),
    (),
  );
  let mut joined = std::pin::pin!(fetch::join::<_, _, BorrowedError<'_>>(
    EnteredGuard(&guard_drops),
    group,
    |_, _| Ok(()),
  ));
  assert!(matches!(poll(joined.as_mut()), Poll::Ready(Err(_))));
  assert_eq!((da.load(SeqCst), db.load(SeqCst)), (1, 1));
  assert_eq!(
    guard_drops.load(SeqCst),
    1,
    "entered guard is dropped before Ready while Join remains alive"
  );
}

#[derive(Debug, PartialEq)]
struct MappedError(EncodeError);
impl From<EncodeError> for MappedError {
  fn from(error: EncodeError) -> Self {
    Self(error)
  }
}
struct Earlier<'a>(&'a AtomicUsize);
impl
  brina_proto::codec::Encode<
    brina_proto::sheer::Sheer,
    brina_proto::sheer::SingleOf<packvec::Utf8Bytes>,
  > for Earlier<'_>
{
  fn encoded_len(
    &self,
    cx: &mut brina_proto::context::SizeCx<'_, brina_proto::sheer::Sheer>,
  ) -> usize {
    <str as brina_proto::codec::Encode<
      brina_proto::sheer::Sheer,
      brina_proto::sheer::SingleOf<packvec::Utf8Bytes>,
    >>::encoded_len("Ada", cx)
  }
  fn encode(
    &self,
    out: &mut brina_proto::sheer::Out<'_>,
    cx: &mut brina_proto::context::WriteCx<'_, brina_proto::sheer::Sheer>,
  ) -> Result<(), EncodeError> {
    self.0.fetch_add(1, SeqCst);
    <str as brina_proto::codec::Encode<
      brina_proto::sheer::Sheer,
      brina_proto::sheer::SingleOf<packvec::Utf8Bytes>,
    >>::encode("Ada", out, cx)
  }
}
struct Later<'a>(&'a AtomicUsize);
impl brina_proto::codec::Encode<brina_proto::sheer::Sheer, brina_proto::sheer::SingleOf<bool>>
  for Later<'_>
{
  fn present(&self) -> bool {
    self.0.fetch_add(1, SeqCst);
    true
  }
  fn encoded_len(
    &self,
    cx: &mut brina_proto::context::SizeCx<'_, brina_proto::sheer::Sheer>,
  ) -> usize {
    self.0.fetch_add(1, SeqCst);
    <bool as brina_proto::codec::Encode<
      brina_proto::sheer::Sheer,
      brina_proto::sheer::SingleOf<bool>,
    >>::encoded_len(&true, cx)
  }
  fn encode(
    &self,
    out: &mut brina_proto::sheer::Out<'_>,
    cx: &mut brina_proto::context::WriteCx<'_, brina_proto::sheer::Sheer>,
  ) -> Result<(), EncodeError> {
    self.0.fetch_add(1, SeqCst);
    <bool as brina_proto::codec::Encode<
      brina_proto::sheer::Sheer,
      brina_proto::sheer::SingleOf<bool>,
    >>::encode(&true, out, cx)
  }
}
#[test]
fn join_maps_encode_error_and_rolls_back() {
  let context = Context::default();
  let earlier = AtomicUsize::new(0);
  let later = AtomicUsize::new(0);
  let mut buffer = b"prefix".to_vec();
  let encoder = User::encoder(&mut buffer, &context)
    .encode_id(1_u32)
    .unwrap()
    .fetch_name(ready(Ok::<_, MappedError>(Earlier(&earlier))))
    .fetch_nick(ready(Ok::<_, MappedError>(Some(ImmediateFailure))))
    .fetch_admin(ready(Ok::<_, MappedError>(Later(&later))));
  let error = match run(encoder.join::<MappedError>()) {
    Err(error) => error,
    Ok(_) => panic!("expected encode error"),
  };
  assert_eq!(error, MappedError(EncodeError::TooLong));
  assert_eq!(
    earlier.load(SeqCst),
    1,
    "a previous fetched field was written"
  );
  assert_eq!(
    later.load(SeqCst),
    0,
    "fields behind an encode error are not touched"
  );
  assert_eq!(&buffer, b"prefix");
}
