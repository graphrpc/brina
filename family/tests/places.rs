//! Output places for field encoders.
use brina_family::user::User;
use brina_proto::{
  brina::{self, Brina, Context, Out, SingleOf},
  codec::Encode,
  context::{SizeCx, WriteCx},
  error::EncodeError,
};
use core::mem::MaybeUninit;
use packvec::{BytesMut, Utf8Bytes};

#[allow(dead_code)]
#[path = "../../brina-proto/tests/allocators/heap.rs"]
mod heap;

macro_rules! write_user {
  ($place:expr, $cx:expr) => {
    User::encoder($place, $cx)
      .encode_id(300_u32)?
      .encode_name("Ada")?
      .encode_nick(None::<&str>)?
      .encode_admin(true)?
      .finish()?
  };
}
fn expected(context: &Context) -> Vec<u8> {
  brina::to_vec(
    &User {
      id: 300,
      name: "Ada".into(),
      nick: None,
      admin: true,
    },
    context,
  )
  .unwrap()
}
fn prefix_mut() -> Result<BytesMut, EncodeError> {
  let mut buffer = BytesMut::new();
  Out::append(&mut buffer, 3, |out| out.put(b"pre"))?;
  Ok(buffer)
}

#[test]
fn fixed_owned_and_lent_places() -> Result<(), EncodeError> {
  let context = Context::default();
  let expected = expected(&context);
  let mut memory = [0_u8; 128];
  assert_eq!(&*write_user!(&mut memory, &context), expected.as_slice());
  let mut memory = [MaybeUninit::<u8>::uninit(); 128];
  assert_eq!(&*write_user!(&mut memory, &context), expected.as_slice());
  let mut empty: [u8; 0] = [];
  assert!(matches!(
    User::encoder(&mut empty, &context).encode_id(1_u32),
    Err(EncodeError::NoRoom(_))
  ));

  let mut owned = Vec::with_capacity(3);
  owned.extend_from_slice(b"pre");
  let capacity = owned.capacity();
  let owned = write_user!(owned, &context);
  assert_eq!(&owned[..3], b"pre");
  assert_eq!(&owned[3..], expected.as_slice());
  assert!(owned.capacity() > capacity);

  let mut lent = b"pre".to_vec();
  let written = write_user!(&mut lent, &context);
  assert_eq!(&*written, expected.as_slice());
  assert_eq!(&lent[..3], b"pre");
  assert_eq!(&lent[3..], expected.as_slice());

  let owned = prefix_mut()?;
  let capacity = owned.capacity();
  let owned = write_user!(owned, &context);
  assert_eq!(&owned[..3], b"pre");
  assert_eq!(&owned[3..], expected.as_slice());
  assert!(owned.capacity() >= capacity);
  let mut lent = prefix_mut()?;
  let written = write_user!(&mut lent, &context);
  assert_eq!(&*written, expected.as_slice());
  assert_eq!(&lent[..3], b"pre");
  assert_eq!(&lent[3..], expected.as_slice());
  Ok(())
}

#[test]
fn lent_place_rolls_back_on_drop_and_panic() -> Result<(), EncodeError> {
  let context = Context::default();
  let mut vec = b"pre".to_vec();
  let encoder = User::encoder(&mut vec, &context).encode_id(1_u32)?;
  drop(encoder);
  assert_eq!(vec.as_slice(), b"pre");
  let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
    let encoder = User::encoder(&mut vec, &context).encode_id(1_u32).unwrap();
    let _encoder = encoder;
    panic!("drop before finish");
  }));
  assert!(result.is_err());
  assert_eq!(vec.as_slice(), b"pre");
  {
    use core::{
      future::{Future, pending},
      pin::pin,
      task::{Context as PollContext, Poll, Waker},
    };
    let future = async {
      let _encoder = User::encoder(&mut vec, &context).encode_id(1_u32).unwrap();
      pending::<()>().await;
    };
    let mut future = pin!(future);
    assert!(matches!(
      future
        .as_mut()
        .poll(&mut PollContext::from_waker(Waker::noop())),
      Poll::Pending
    ));
  }
  assert_eq!(vec.as_slice(), b"pre");
  let written = write_user!(&mut vec, &context);
  assert_eq!(&*written, expected(&context).as_slice());

  let mut bytes = prefix_mut()?;
  let encoder = User::encoder(&mut bytes, &context).encode_id(1_u32)?;
  drop(encoder);
  assert_eq!(&bytes[..], b"pre");
  let written = write_user!(&mut bytes, &context);
  assert_eq!(&*written, expected(&context).as_slice());
  Ok(())
}

#[test]
fn refusal_rolls_back_prior_records() {
  let context = Context::default();
  let arena = heap::Arena::granting(1);
  let mut vec = Vec::new_in(&arena);
  vec.try_reserve_exact(5).unwrap();
  vec.extend_from_slice(b"pre");
  let text = "a".repeat(256);
  let error = User::encoder(&mut vec, &context)
    .encode_id(1_u32)
    .unwrap()
    .encode_name(text.as_str())
    .err()
    .unwrap();
  assert!(matches!(error, EncodeError::NoRoom(_)));
  assert_eq!(&vec[..], b"pre");
  drop(vec);
  assert!(arena.is_even());

  let arena = heap::Arena::granting(0);
  let mut bytes = BytesMut::new_in(&arena);
  Out::append(&mut bytes, 3, |out| out.put(b"pre")).unwrap();
  let error = User::encoder(&mut bytes, &context)
    .encode_id(1_u32)
    .unwrap()
    .encode_name(text.as_str())
    .err()
    .unwrap();
  assert!(matches!(error, EncodeError::NoRoom(_)));
  assert_eq!(&bytes[..], b"pre");
  drop(bytes);
  assert!(arena.is_even());
}

macro_rules! a_text {
  ($($ty:ty),*) => {$(
    impl brina_proto::shape::Selectable for $ty {
      type Selector = ();
      type Null = brina_proto::shape::Never;
    }
  )*};
}
a_text!(Replace, ReplaceFixed, Understates);

struct Replace;
impl Encode<Brina, SingleOf<Utf8Bytes>> for Replace {
  fn encoded_len(&self, _: &mut SizeCx<'_, Brina>) -> usize {
    2
  }
  fn encode(&self, out: &mut Out<'_>, _: &mut WriteCx<'_, Brina>) -> Result<(), EncodeError> {
    out.put(&[0; 16])?;
    let old = core::mem::replace(out, Out::new(&mut []));
    let initialized = old.finish();
    let mut shifted = Out::new(&mut initialized[1..]);
    shifted.put(b"\x12\x01x")?;
    *out = shifted;
    Ok(())
  }
}
struct ReplaceFixed;
impl Encode<Brina, SingleOf<Utf8Bytes>> for ReplaceFixed {
  fn encoded_len(&self, _: &mut SizeCx<'_, Brina>) -> usize {
    2
  }
  fn encode(&self, out: &mut Out<'_>, _: &mut WriteCx<'_, Brina>) -> Result<(), EncodeError> {
    out.put(&[0; 16])?;
    let old = core::mem::replace(out, Out::new(&mut []));
    let initialized = old.finish();
    let mut shifted = Out::new(&mut initialized[1..]);
    shifted.put(b"\x08\x01\x12\x01x")?;
    *out = shifted;
    Ok(())
  }
}
#[test]
fn replaced_writer_never_commits() {
  let context = Context::default();
  let mut buffer = Vec::with_capacity(128);
  buffer.extend_from_slice(b"pre");
  let result = User::encoder(&mut buffer, &context)
    .encode_id(1_u32)
    .unwrap()
    .encode_name(Replace);
  assert!(matches!(result, Err(EncodeError::WriterReplaced)));
  drop(result);
  assert_eq!(buffer.as_slice(), b"pre");
  let mut memory = [0_u8; 128];
  let result = User::encoder(&mut memory, &context)
    .encode_id(1_u32)
    .unwrap()
    .encode_name(ReplaceFixed)
    .unwrap()
    .encode_admin(true)
    .unwrap()
    .finish();
  assert!(matches!(result, Err(EncodeError::WriterReplaced)));
}

#[derive(Debug)]
enum LoadError<'a> {
  Encode(EncodeError),
  Borrowed(&'a str),
}
impl From<EncodeError> for LoadError<'_> {
  fn from(error: EncodeError) -> Self {
    Self::Encode(error)
  }
}
async fn load_name<'a>(value: &'a str) -> Result<&'a str, LoadError<'a>> {
  core::future::ready(()).await;
  if value.is_empty() {
    Err(LoadError::Borrowed(value))
  } else {
    Ok(value)
  }
}
async fn send_with_borrowed_load<'a, 'b>(
  buffer: &'a mut Vec<u8>,
  context: &Context,
  name: &'b str,
) -> Result<&'a mut [u8], LoadError<'b>> {
  let encoder = User::encoder(buffer, context).encode_id(1_u32)?;
  let name = load_name(name).await?;
  Ok(encoder.encode_name(name)?.encode_admin(true)?.finish()?)
}
fn require_send<T: Send>(future: T) -> T {
  future
}
#[test]
fn borrowed_load_is_send_and_local_rc_runs() -> Result<(), EncodeError> {
  let context = Context::default();
  let mut buffer = Vec::new();
  let text = String::from("Ada");

  use core::{
    future::Future,
    pin::pin,
    task::{Context as PollContext, Poll, Waker},
  };
  {
    let future = require_send(send_with_borrowed_load(&mut buffer, &context, &text));
    let mut future = pin!(future);
    let result = future
      .as_mut()
      .poll(&mut PollContext::from_waker(Waker::noop()));
    let Poll::Ready(Ok(written)) = result else {
      panic!("borrowed load did not finish")
    };
    assert_eq!(&*written, &b"\x08\x01\x12\x03Ada\x20\x01"[..]);
  }
  let mut failed = b"pre".to_vec();
  {
    let future = require_send(send_with_borrowed_load(&mut failed, &context, &text[..0]));
    let mut future = pin!(future);
    let error = match future
      .as_mut()
      .poll(&mut PollContext::from_waker(Waker::noop()))
    {
      Poll::Ready(Err(LoadError::Borrowed(value))) => value,
      Poll::Ready(Err(LoadError::Encode(error))) => {
        panic!("unexpected encoder error: {error}")
      }
      _ => panic!("expected borrowed load error"),
    };
    assert_eq!(error, "");
  }
  assert_eq!(failed.as_slice(), b"pre");
  let value = std::rc::Rc::<str>::from("Ada");
  let mut buffer = Vec::new();
  let future = async {
    let encoder = User::encoder(&mut buffer, &context).encode_id(1_u32)?;
    core::future::ready(()).await;
    let value = value.clone();
    encoder
      .encode_name(value.as_ref())?
      .encode_admin(true)?
      .finish()
      .map(|_| ())
  };
  let mut future = pin!(future);
  assert!(matches!(
    future
      .as_mut()
      .poll(&mut PollContext::from_waker(Waker::noop())),
    Poll::Ready(Ok(()))
  ));
  Ok(())
}

struct Understates;
impl Encode<Brina, SingleOf<Utf8Bytes>> for Understates {
  fn encoded_len(&self, _: &mut SizeCx<'_, Brina>) -> usize {
    1
  }
  fn encode(&self, out: &mut Out<'_>, _: &mut WriteCx<'_, Brina>) -> Result<(), EncodeError> {
    out.put(&[0; 4])
  }
}
#[test]
fn size_mismatch_is_distinct_from_real_no_room() {
  let context = Context::default();
  let mut short = [0_u8; 4];
  let error = User::encoder(&mut short, &context)
    .encode_id(1_u32)
    .unwrap()
    .encode_name(Understates)
    .err()
    .unwrap();
  assert_eq!(error, EncodeError::SizeMismatch);
  let mut short = [0_u8; 4];
  let error = User::encoder(&mut short, &context)
    .encode_id(1_u32)
    .unwrap()
    .encode_name("Ada")
    .err()
    .unwrap();
  assert!(matches!(error, EncodeError::NoRoom(_)));
}
