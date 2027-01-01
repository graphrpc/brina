use std::{
  alloc::System,
  cell::Cell,
  future::{Future, pending, ready},
  pin::Pin,
  sync::atomic::{AtomicUsize, Ordering},
  task::{Context as TaskContext, Poll, Waker},
};

#[path = "../../brina-proto/tests/allocators/heap.rs"]
#[allow(dead_code)]
mod heap;

use brina_family::{
  fill::Fill,
  price::Price,
  trade::{Trade, TradeRef},
  user::User,
};
use brina_proto::{
  codec::{Encode, PartialEncode},
  context::{SizeCx, WriteCx},
  error::EncodeError,
  marker::StringMarker,
  selector::Want,
  sheer::{self, Context, Out, Pass, Sheer, SingleOf, Whole, WriteFields, field::Head},
  source::{each, joined},
};
use packvec::{Bytes, Utf8Bytes};

fn fill() -> Fill {
  Fill {
    price: Price {
      mantissa: -125,
      exponent: Some(2),
    },
    note: "one".into(),
    tag: Some("tag".into()),
  }
}

fn trade(next: bool) -> Trade {
  Trade {
    id: 42,
    fills: vec![fill()],
    marks: vec![1, 300, 7],
    tags: vec![Some("hi".into()), None, Some("".into())],
    raw: Bytes::copy_from_slice(b"abc"),
    next: next.then(|| {
      Box::new(Trade {
        id: 43,
        fills: vec![],
        marks: vec![],
        tags: vec![],
        raw: Bytes::new(),
        next: None,
      })
    }),
  }
}

fn user_subsets() -> Result<(), EncodeError> {
  let context = Context::default();
  for nick in [None, Some("bee")] {
    let value = User {
      id: 300,
      name: "Ada".into(),
      nick: nick.map(Into::into),
      admin: true,
    };
    let expected = sheer::to_vec(&value, &context).unwrap();
    let mut memory = [0_u8; 128];
    let id: &u32 = &value.id;
    let handle = value.name.clone();
    let actual = User::encoder(&mut memory[..], &context)
      .encode_id(id)?
      .encode_name(handle)?
      .encode_nick(nick)?
      .encode_admin(value.admin)?
      .finish()?;
    assert_eq!(actual, expected, "nickname presence");
  }
  Ok(())
}

fn trade_subsets() -> Result<(), EncodeError> {
  let context = Context::default();
  for next in [false, true] {
    let value = trade(next);
    let expected = sheer::to_vec(&value, &context).unwrap();
    let mut memory = [0_u8; 512];
    let actual = Trade::encoder(&mut memory[..], &context)
      .encode_id(value.id)?
      .encode_fills(&value.fills[..])?
      .encode_marks(&value.marks[..])?
      .encode_tags(&value.tags[..])?
      .encode_raw(&value.raw)?
      .encode_next(value.next.as_deref())?
      .finish()?;
    assert_eq!(actual, expected, "next presence");
  }
  Ok(())
}

struct TextBody<T>(T);
impl<T> Whole for TextBody<T> {
  type Selector = ();
}
impl<T: PartialEncode<Sheer, StringMarker>> WriteFields<()> for TextBody<T> {
  fn write_fields<P: Pass>(&self, _: &(), pass: &mut P) -> Result<(), P::Stop> {
    const HEAD: Head = Head::field::<StringMarker>(1);
    pass.field::<StringMarker, _>(&HEAD, Some(&self.0), Want::All)
  }
}

fn alternate_sources() -> Result<(), EncodeError> {
  let context = Context::default();
  let value = User {
    id: 300,
    name: "Ada".into(),
    nick: Some("bee".into()),
    admin: true,
  };
  let expected = sheer::to_vec(&value, &context).unwrap();
  let mut memory = [0_u8; 128];
  let actual = User::encoder(&mut memory[..], &context)
    .encode_id(300)?
    .encode_name(joined(["A", "a"], "d"))?
    .encode_nick(Some(joined(["b", "e"], "e")))?
    .encode_admin(true)?
    .finish()?;
  assert_eq!(actual, expected, "joined text");
  let mut no_heap = [0_u8; 128];
  let written = heap::without_heap(|| {
    User::encoder(&mut no_heap[..], &context)
      .encode_id(300)?
      .encode_name(joined(["A", "a"], "d"))?
      .encode_admin(true)?
      .finish()
  })?;
  assert_eq!(
    written, b"\x08\xac\x02\x12\x03Ada\x20\x01",
    "joined helper needs no memory"
  );
  let body = TextBody(joined(["A", "a"], "d"));
  assert_eq!(sheer::to_vec(&body, &context).unwrap(), b"\x0a\x03Ada");
  for (pieces, separator, expected) in [
    (&[][..], ":", ""),
    (&["a"][..], ":", "a"),
    (&["a", "b"][..], ":", "a:b"),
  ] {
    let body = TextBody(joined(pieces.iter().copied(), separator));
    let bytes = sheer::to_vec(&body, &context).unwrap();
    assert_eq!(&bytes[2..], expected.as_bytes());
  }
  let value = trade(false);
  let expected = sheer::to_vec(&value, &context).unwrap();
  let mut memory = [0_u8; 512];
  let marks: Vec<u32> = [[1_u32], [300], [7]].into_iter().flatten().collect();
  let actual = Trade::encoder(&mut memory[..], &context)
    .encode_id(value.id)?
    .encode_fills(value.fills.as_slice())?
    .encode_marks(&marks[..])?
    .encode_tags(&value.tags[..])?
    .encode_raw(joined([&b"a"[..], &b"c"[..]], b"b"))?
    .encode_next(None::<&Trade>)?
    .finish()?;
  assert_eq!(
    actual, expected,
    "joined bytes and caller-collected iterator"
  );
  Ok(())
}

fn non_global_fills() -> Result<(), EncodeError> {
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
  let mut first = [0_u8; 128];
  let bytes = Trade::encoder(&mut first[..], &context)
    .encode_id(value.id)?
    .encode_fills(&value.fills[..])?
    .encode_marks(&value.marks[..])?
    .encode_tags(&value.tags[..])?
    .encode_raw(&value.raw)?
    .encode_next(None::<&Trade>)?
    .finish()?;
  assert_eq!(bytes, expected, "allocator-specific owned fills");
  let loan: TradeRef<'_, System> = sheer::decode_in(&expected, &context, System).unwrap();
  let mut second = [0_u8; 128];
  let bytes = Trade::encoder(&mut second[..], &context)
    .encode_id(loan.id())?
    .encode_fills(loan.fills())?
    .encode_marks(loan.marks())?
    .encode_tags(loan.tags())?
    .encode_raw(loan.raw())?
    .encode_next(None::<&Trade>)?
    .finish()?;
  assert_eq!(bytes, expected, "allocator-specific borrowed fills");
  let mut third = [0_u8; 128];
  let bytes = Trade::encoder(&mut third[..], &context)
    .encode_id(loan.id())?
    .encode_fills(each(loan.fills().iter()))?
    .encode_marks(loan.marks())?
    .encode_tags(loan.tags())?
    .encode_raw(loan.raw())?
    .encode_next(None::<&Trade>)?
    .finish()?;
  assert_eq!(
    bytes, expected,
    "allocator-specific borrowed fills through each"
  );
  Ok(())
}

macro_rules! a_text {
  ($($ty:ty),*) => {$(
    impl brina_proto::shape::Selectable for $ty {
      type Selector = ();
      type Null = brina_proto::shape::Never;
    }
  )*};
}
a_text!(Liar, Changes, UnusedLength, Bad, Replace);

struct Liar {
  measured: usize,
  bytes: &'static [u8],
  present: bool,
}
impl Encode<Sheer, SingleOf<Utf8Bytes>> for Liar {
  fn present(&self) -> bool {
    self.present
  }
  fn encoded_len(&self, _: &mut SizeCx<'_, Sheer>) -> usize {
    self.measured
  }
  fn encode(&self, out: &mut Out<'_>, _: &mut WriteCx<'_, Sheer>) -> Result<(), EncodeError> {
    out.put(self.bytes)
  }
}

struct Changes {
  current: Cell<&'static [u8]>,
  after: &'static [u8],
  measured: Cell<usize>,
  written: Cell<usize>,
}
impl Encode<Sheer, SingleOf<Utf8Bytes>> for Changes {
  fn encoded_len(&self, _: &mut SizeCx<'_, Sheer>) -> usize {
    self.measured.set(self.measured.get() + 1);
    let before = self.current.get();
    self.current.set(self.after);
    1 + before.len()
  }
  fn encode(&self, out: &mut Out<'_>, _: &mut WriteCx<'_, Sheer>) -> Result<(), EncodeError> {
    self.written.set(self.written.get() + 1);
    let now = self.current.get();
    out.varint32(now.len() as u32)?;
    out.put(now)
  }
}

struct UnusedLength;
impl Encode<Sheer, SingleOf<Utf8Bytes>> for UnusedLength {
  fn encoded_len(&self, cx: &mut SizeCx<'_, Sheer>) -> usize {
    cx.measure(|_| 1);
    2
  }
  fn encode(&self, out: &mut Out<'_>, _: &mut WriteCx<'_, Sheer>) -> Result<(), EncodeError> {
    out.put(b"\x01x")
  }
}

fn size_and_room_errors() {
  let context = Context::default();
  for (before, after) in [(&b"a"[..], &b"long"[..]), (&b"long"[..], &b"a"[..])] {
    let source = Changes {
      current: Cell::new(before),
      after,
      measured: Cell::new(0),
      written: Cell::new(0),
    };
    let mut memory = [0_u8; 128];
    let result = (|| {
      User::encoder(&mut memory[..], &context)
        .encode_id(1_u32)?
        .encode_name(&source)?
        .encode_admin(true)?
        .finish()
        .map(|_| ())
    })();
    assert!(
      matches!(result, Err(EncodeError::SizeMismatch)),
      "source changed between passes"
    );
    assert_eq!((source.measured.get(), source.written.get()), (1, 1));
  }
  for source in [
    Liar {
      measured: 4,
      bytes: b"\x01x",
      present: true,
    },
    Liar {
      measured: 2,
      bytes: b"\x02xy",
      present: true,
    },
    Liar {
      measured: 2,
      bytes: b"\x01x",
      present: false,
    },
  ] {
    let mut memory = [0_u8; 128];
    let error = (|| {
      User::encoder(&mut memory[..], &context)
        .encode_id(1_u32)?
        .encode_name(&source)?
        .encode_admin(true)?
        .finish()
        .map(|_| ())
    })()
    .unwrap_err();
    assert_eq!(
      error,
      EncodeError::SizeMismatch,
      "changed or absent required value"
    );
  }
  let mut memory = [0_u8; 128];
  let error = (|| {
    User::encoder(&mut memory[..], &context)
      .encode_id(1_u32)?
      .encode_name(UnusedLength)?
      .encode_admin(true)?
      .finish()
      .map(|_| ())
  })();
  assert!(
    matches!(error, Err(EncodeError::SizeMismatch)),
    "unused length"
  );
  let grows = Liar {
    measured: 2,
    bytes: b"\x02xy",
    present: true,
  };
  let mut promised = [0_u8; 5];
  let error = (|| {
    User::encoder(&mut promised[..], &context)
      .encode_id(1_u32)?
      .encode_name(grows)?
      .encode_admin(true)?
      .finish()
      .map(|_| ())
  })()
  .unwrap_err();
  assert_eq!(
    error,
    EncodeError::SizeMismatch,
    "growth on a promise-sized output"
  );
  let mut short = [0_u8; 3];
  let error = (|| {
    User::encoder(&mut short[..], &context)
      .encode_id(1_u32)?
      .encode_name("Ada")?
      .encode_admin(true)?
      .finish()
      .map(|_| ())
  })()
  .unwrap_err();
  assert!(
    matches!(error, EncodeError::NoRoom(_)),
    "actual shortage: {error:?}"
  );
}

struct Bad;
impl Encode<Sheer, SingleOf<Utf8Bytes>> for Bad {
  fn encoded_len(&self, _: &mut SizeCx<'_, Sheer>) -> usize {
    2
  }
  fn encode(&self, _: &mut Out<'_>, _: &mut WriteCx<'_, Sheer>) -> Result<(), EncodeError> {
    Err(EncodeError::TooLong)
  }
}

struct CountingFuture<'a> {
  polls: &'a AtomicUsize,
}
impl Future for CountingFuture<'_> {
  type Output = &'static str;
  fn poll(self: Pin<&mut Self>, _: &mut TaskContext<'_>) -> Poll<Self::Output> {
    self.polls.fetch_add(1, Ordering::SeqCst);
    Poll::Ready("later")
  }
}
fn make_future<'a>(made: &AtomicUsize, polls: &'a AtomicUsize) -> CountingFuture<'a> {
  made.fetch_add(1, Ordering::SeqCst);
  CountingFuture { polls }
}
fn poll_once<F: Future>(future: Pin<&mut F>) -> Poll<F::Output> {
  let mut cx = TaskContext::from_waker(Waker::noop());
  future.poll(&mut cx)
}
fn assert_send<T: Send>(_: &T) {}

fn short_circuit_and_cancellation() -> Result<(), EncodeError> {
  let context = Context::default();
  let made = AtomicUsize::new(0);
  let polled = AtomicUsize::new(0);
  let mut memory = [0xaa; 128];
  let future = async {
    User::encoder(&mut memory[..], &context)
      .encode_id(1_u32)?
      .encode_name(Bad)?
      .encode_nick(Some(make_future(&made, &polled).await))?
      .encode_admin(true)?
      .finish()
      .map(|_| ())
  };
  assert_send(&future);
  let mut future = Box::pin(future);
  let result = match poll_once(future.as_mut()) {
    Poll::Ready(r) => r,
    Poll::Pending => panic!("ready future"),
  };
  drop(future);
  assert_eq!(
    (made.load(Ordering::SeqCst), polled.load(Ordering::SeqCst)),
    (0, 0),
    "no later future was made or polled"
  );
  assert_eq!(result, Err(EncodeError::TooLong));
  assert_eq!(&memory[..3], &[8, 1, 18]);
  assert!(
    memory[3..].iter().all(|b| *b == 0xaa),
    "nothing written after error"
  );

  let mut memory = [0_u8; 128];
  let future = async {
    let encoder = User::encoder(&mut memory[..], &context)
      .encode_id(1_u32)?
      .encode_name(ready("Ada").await)?
      .encode_nick(Some(make_future(&made, &polled).await))?
      .encode_admin(true)?;
    ready(()).await;
    encoder.finish().map(|_| ())
  };
  assert_send(&future);
  let mut future = Box::pin(future);
  match poll_once(future.as_mut()) {
    Poll::Ready(r) => r?,
    Poll::Pending => panic!("ready future"),
  }
  drop(future);
  assert_eq!(
    (made.load(Ordering::SeqCst), polled.load(Ordering::SeqCst)),
    (1, 1),
    "control made and polled the future"
  );

  let mut memory = [0xaa; 32];
  let future = async {
    let encoder = User::encoder(&mut memory[..], &context).encode_id(1_u32)?;
    pending::<()>().await;
    encoder
      .encode_name("Ada")?
      .encode_admin(true)?
      .finish()
      .map(|_| ())
  };
  assert_send(&future);
  let mut future = Box::pin(future);
  assert!(poll_once(future.as_mut()).is_pending());
  drop(future);
  assert_eq!(&memory[..2], &[8, 1]);
  let reused = User::encoder(&mut memory[..], &context)
    .encode_id(2_u32)?
    .encode_name("B")?
    .encode_admin(false)?
    .finish()?;
  assert_eq!(reused, b"\x08\x02\x12\x01B\x20\x00");
  Ok(())
}

struct Replace;
impl Encode<Sheer, SingleOf<Utf8Bytes>> for Replace {
  fn encoded_len(&self, _: &mut SizeCx<'_, Sheer>) -> usize {
    2
  }
  fn encode(&self, out: &mut Out<'_>, _: &mut WriteCx<'_, Sheer>) -> Result<(), EncodeError> {
    out.put(&[0; 16])?;
    let displaced = core::mem::replace(out, Out::new(&mut []));
    let initialized = displaced.finish();
    let mut shifted = Out::new(&mut initialized[1..]);
    shifted.put(b"\x08\x01\x12\x01x")?;
    *out = shifted;
    Ok(())
  }
}
fn replacement() -> Result<(), EncodeError> {
  let context = Context::default();
  let mut memory = [0_u8; 128];
  let error = User::encoder(&mut memory[..], &context)
    .encode_id(1_u32)?
    .encode_name(Replace)?
    .encode_admin(true)?
    .finish()
    .unwrap_err();
  assert_eq!(
    error,
    EncodeError::WriterReplaced,
    "same-mark shifted writer replacement"
  );
  Ok(())
}

fn allocator_cache_fallback() -> Result<(), EncodeError> {
  let context = Context::default();
  let arena = heap::Arena::granting(0);
  let mut many = trade(false);
  many.fills = vec![fill(); 20];
  let expected = sheer::to_vec(&many, &context).unwrap();
  let mut memory = [0_u8; 2048];
  let bytes = heap::without_heap(|| {
    Trade::encoder_in(&mut memory[..], &context, &arena)
      .encode_id(many.id)?
      .encode_fills(&many.fills[..])?
      .encode_marks(&many.marks[..])?
      .encode_tags(&many.tags[..])?
      .encode_raw(&many.raw)?
      .encode_next(None::<&Trade>)?
      .finish()
  })?;
  assert_eq!(bytes, expected, "length cache falls back after refusal");
  assert!(arena.asked() > 0, "length cache asked supplied allocator");
  Ok(())
}

#[test]
fn field_encoder() -> Result<(), EncodeError> {
  user_subsets()?;
  trade_subsets()?;
  alternate_sources()?;
  non_global_fills()?;
  size_and_room_errors();
  replacement()?;
  allocator_cache_fallback()?;
  Ok(())
}

#[test]
fn async_short_circuit() -> Result<(), EncodeError> {
  short_circuit_and_cancellation()
}

#[derive(Debug)]
struct BorrowedError<'a>(&'a str);
impl From<EncodeError> for BorrowedError<'_> {
  fn from(_: EncodeError) -> Self {
    Self("encode")
  }
}
async fn borrowed_load<'a>(text: &'a str) -> Result<&'a str, BorrowedError<'a>> {
  ready(()).await;
  if text.is_empty() {
    Err(BorrowedError(text))
  } else {
    Ok(text)
  }
}
async fn borrowed_write<'b, 'a>(
  memory: &'b mut [u8],
  context: &Context,
  text: &'a str,
) -> Result<&'b mut [u8], BorrowedError<'a>> {
  let encoder = User::encoder(memory, context).encode_id(7_u32)?;
  let encoder = encoder
    .encode_name(borrowed_load(text).await?)?
    .encode_admin(true)?;
  ready(()).await;
  Ok(encoder.finish()?)
}

#[test]
fn borrowed_send_and_local_rc() {
  use std::rc::Rc;
  let context = Context::default();
  let text = String::from("Ada");
  let mut memory = [0_u8; 64];
  let future = borrowed_write(&mut memory, &context, &text);
  assert_send(&future);
  let mut future = Box::pin(future);
  let bytes = match poll_once(future.as_mut()) {
    Poll::Ready(r) => r.unwrap().to_vec(),
    Poll::Pending => panic!("ready future"),
  };
  drop(future);
  assert_eq!(bytes, b"\x08\x07\x12\x03Ada\x20\x01");
  let empty = String::new();
  let mut memory = [0_u8; 64];
  let future = borrowed_write(&mut memory, &context, &empty);
  assert_send(&future);
  let mut future = Box::pin(future);
  let error = match poll_once(future.as_mut()) {
    Poll::Ready(Err(error)) => error,
    _ => panic!("borrowed error"),
  };
  assert_eq!(error.0, "");
  drop(future);

  let local = Rc::<str>::from("Ada");
  let mut memory = [0_u8; 64];
  let future = async {
    let text = ready(local.clone()).await;
    User::encoder(&mut memory[..], &context)
      .encode_id(7_u32)?
      .encode_name(text)?
      .encode_admin(true)?
      .finish()
      .map(|b| b.to_vec())
  };
  let mut future = std::pin::pin!(future);
  let bytes = match poll_once(future.as_mut()) {
    Poll::Ready(r) => r.unwrap(),
    Poll::Pending => panic!("ready future"),
  };
  assert_eq!(bytes, b"\x08\x07\x12\x03Ada\x20\x01");
}
