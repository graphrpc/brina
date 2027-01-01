use brina_family::user::{PartialUserField, User, UserField, UserIndex, UserRef, UserSelector};
use brina_proto::{
  brina::{self, Brina, Context, Flags, Reader},
  codec::PartialDecode,
  context::{
    Common, DecodeCx,
    DuplicateFieldPolicy::{self, LastWins, ProtobufMerge, Refuse},
  },
  error::{DecodeError, DecodeErrorKind, EncodeError},
  marker::{BytesMarker, StringMarker},
};
use std::{
  future::Future,
  pin::Pin,
  rc::Rc,
  sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
  },
  task::{Context as TaskCx, Poll, Wake, Waker},
};

#[path = "../../brina-proto/tests/allocators/heap.rs"]
#[allow(dead_code)]
mod heap;

fn context(policy: DuplicateFieldPolicy) -> Context {
  Context::default().with_common(Common::default().with_duplicates(policy))
}
macro_rules! take_id {
  ($reader:expr, $variant:path) => {
    match $reader.next().unwrap().unwrap() {
      $variant(handle) => handle,
      _ => panic!("expected id"),
    }
  };
}
macro_rules! duplicate_cases {
  ($make:expr, $variant:path, $policy:expr) => {{
    let mut reader = $make();
    let mut prefilled = Some(99_u32);
    take_id!(reader, $variant)
      .decode_into(&mut prefilled)
      .unwrap();
    assert_eq!(prefilled, Some(1));

    let mut reader = $make();
    let first = take_id!(reader, $variant);
    #[allow(clippy::forget_non_drop, reason = "test checks forgetting a handle")]
    std::mem::forget(first);
    assert_eq!(take_id!(reader, $variant).decode::<u32>().unwrap(), 2);
    assert!(reader.next().unwrap().is_none());

    let mut reader = $make();
    assert_eq!(take_id!(reader, $variant).decode::<u32>().unwrap(), 1);
    let _ = take_id!(reader, $variant);
    assert!(reader.next().unwrap().is_none());

    let mut reader = $make();
    let mut slot = None;
    take_id!(reader, $variant)
      .decode_into::<u32>(&mut slot)
      .unwrap();
    let second = take_id!(reader, $variant).decode_into::<u32>(&mut slot);
    if $policy == Refuse {
      assert_eq!(
        second.err(),
        Some(DecodeError::new(DecodeErrorKind::DuplicateField, 2))
      );
      assert_eq!(
        reader.next().err(),
        Some(DecodeError::new(DecodeErrorKind::DuplicateField, 2))
      );
    } else {
      second.unwrap();
      assert_eq!(slot, Some(2));
      assert!(reader.next().unwrap().is_none());
    }

    let mut reader = $make();
    assert_eq!(take_id!(reader, $variant).decode::<u32>().unwrap(), 1);
    let second = take_id!(reader, $variant).decode::<u32>();
    if $policy == Refuse {
      assert_eq!(
        second.err(),
        Some(DecodeError::new(DecodeErrorKind::DuplicateField, 2))
      );
    } else {
      assert_eq!(second.unwrap(), 2);
    }
  }};
}

#[test]
fn user_duplicate_and_dropped_handle_matrix() {
  let body = [8, 1, 8, 2];
  let only_id = UserSelector::of(&[UserIndex::Id]);
  for policy in [Refuse, LastWins, ProtobufMerge] {
    let cx = context(policy);
    duplicate_cases!(|| User::decoder(&body, &cx), UserField::Id, policy);
    duplicate_cases!(
      || User::partial_decoder(&body, &only_id, &cx),
      PartialUserField::Id,
      policy
    );
    let mut none = User::partial_decoder(&body, &UserSelector::NONE, &cx);
    assert!(none.next().unwrap().is_none());
  }
  let strict = context(Refuse);
  let truncated = [8, 1, 8, 0x80];
  let mut whole = User::decoder(&truncated, &strict);
  assert_eq!(take_id!(whole, UserField::Id).decode::<u32>().unwrap(), 1);
  assert_eq!(
    take_id!(whole, UserField::Id).decode::<u32>().err(),
    Some(DecodeError::new(DecodeErrorKind::DuplicateField, 2))
  );
  let mut partial = User::partial_decoder(&truncated, &only_id, &strict);
  assert_eq!(
    take_id!(partial, PartialUserField::Id)
      .decode::<u32>()
      .unwrap(),
    1
  );
  assert_eq!(
    take_id!(partial, PartialUserField::Id)
      .decode::<u32>()
      .err(),
    Some(DecodeError::new(DecodeErrorKind::DuplicateField, 2))
  );
  let invalid_first = [8, 0x80];
  let mut whole = User::decoder(&invalid_first, &strict);
  let mut prefilled = Some(99_u32);
  assert_eq!(
    take_id!(whole, UserField::Id)
      .decode_into(&mut prefilled)
      .err()
      .unwrap()
      .kind(),
    DecodeErrorKind::UnexpectedEnd
  );
  assert_eq!(prefilled, Some(99));
  let mut partial = User::partial_decoder(&invalid_first, &only_id, &strict);
  assert_eq!(
    take_id!(partial, PartialUserField::Id)
      .decode_into(&mut prefilled)
      .err()
      .unwrap()
      .kind(),
    DecodeErrorKind::UnexpectedEnd
  );
  assert_eq!(prefilled, Some(99));
  let wrong_form = [8, 1, 0x0f, 2, 0];
  let mut whole = User::decoder(&wrong_form, &strict);
  assert_eq!(take_id!(whole, UserField::Id).decode::<u32>().unwrap(), 1);
  assert_eq!(
    take_id!(whole, UserField::Id).decode::<u32>().err(),
    Some(DecodeError::new(DecodeErrorKind::UnexpectedNullElement, 2))
  );
}

#[test]
fn user_classification_and_sticky_skips() {
  let strict = Context::default().with_flag(Flags::ERR_ON_UNKNOWN);
  let selector = UserSelector::of(&[UserIndex::Id]);
  let body = [18, 1, b'x', 8, 7, 40, 1];
  let mut fields = User::partial_decoder(&body, &selector, &strict);
  assert_eq!(
    take_id!(fields, PartialUserField::Id)
      .decode::<u32>()
      .unwrap(),
    7
  );
  let expected = Some(DecodeError::new(DecodeErrorKind::UnknownField, 5));
  assert_eq!(fields.next().err(), expected);
  assert_eq!(fields.next().err(), expected);
  let lenient = Context::default();
  let mut fields = User::partial_decoder(&body, &selector, &lenient);
  assert_eq!(
    take_id!(fields, PartialUserField::Id)
      .decode::<u32>()
      .unwrap(),
    7
  );
  assert!(fields.next().unwrap().is_none());

  // An untaken varint must be framed before another field may be offered.
  let malformed = [8, 0x80];
  let mut fields = User::decoder(&malformed, &strict);
  let _ = take_id!(fields, UserField::Id);
  assert_eq!(
    fields.next().err().unwrap().kind(),
    DecodeErrorKind::UnexpectedEnd
  );
  assert_eq!(
    fields.next().err().unwrap().kind(),
    DecodeErrorKind::UnexpectedEnd
  );
  let invalid_utf8_but_framed = [18, 1, 0xff, 8, 7];
  let mut fields = User::partial_decoder(&invalid_utf8_but_framed, &selector, &strict);
  assert_eq!(
    take_id!(fields, PartialUserField::Id)
      .decode::<u32>()
      .unwrap(),
    7
  );
  assert!(fields.next().unwrap().is_none());
  let malformed_unselected = [18, 2, b'x'];
  let mut fields = User::partial_decoder(&malformed_unselected, &selector, &strict);
  assert_eq!(
    fields.next().err().unwrap().kind(),
    DecodeErrorKind::UnexpectedEnd
  );
}

#[test]
fn user_loans_and_incomplete_body() {
  let body = [8, 1, 18, 1, b'a', 26, 0, 32, 1];
  let cx = Context::default();
  let mut fields = User::decoder(&body, &cx);
  assert_eq!(take_id!(fields, UserField::Id).decode::<u32>().unwrap(), 1);
  let name = match fields.next().unwrap().unwrap() {
    UserField::Name(field) => field.decode::<&str>().unwrap(),
    _ => unreachable!(),
  };
  assert_eq!(name.as_ptr(), body[4..].as_ptr());
  let nick = match fields.next().unwrap().unwrap() {
    UserField::Nick(field) => field.decode::<Option<&str>>().unwrap(),
    _ => unreachable!(),
  };
  assert_eq!(nick, Some(""));
  match fields.next().unwrap().unwrap() {
    UserField::Admin(field) => assert!(field.decode::<bool>().unwrap()),
    _ => unreachable!(),
  }
  assert!(fields.next().unwrap().is_none());
  assert_eq!(name, "a");
  let mut parts = User::partial_decoder(&body, &UserSelector::ALL, &cx);
  let mut part_nick = None;
  while let Some(field) = parts.next().unwrap() {
    if let PartialUserField::Nick(nick) = field {
      part_nick = Some(nick.decode::<&str>().unwrap());
    }
  }
  assert_eq!(part_nick, Some(""));
  let no_nick = [8, 1, 18, 1, b'a', 32, 1];
  let mut fields = User::decoder(&no_nick, &cx);
  let mut found_nick = false;
  while let Some(field) = fields.next().unwrap() {
    if let UserField::Nick(_) = field {
      found_nick = true;
    }
  }
  assert!(!found_nick);
  assert_eq!(
    brina::decode::<UserRef<'_>>(&no_nick, &cx).unwrap().nick(),
    None
  );

  let body = [8, 5];
  let mut fields = User::decoder(&body, &cx);
  let mut id: Option<u32> = None;
  take_id!(fields, UserField::Id)
    .decode_into(&mut id)
    .unwrap();
  assert_eq!(id, Some(5));
  assert!(fields.next().unwrap().is_none());
  assert_eq!(
    brina::decode::<User>(&body, &cx).err().unwrap().kind(),
    DecodeErrorKind::MissingField("User.name")
  );
}

#[test]
fn borrowed_partial_leaf_preserves_frames_and_allocator() {
  let cx = Context::default();
  let arena = heap::Arena::granting(0);
  let text = [3, b'a', b'b', b'c'];
  let bytes = [3, 0, 0x80, 0xff];
  let (text_value, text_end, bytes_value, bytes_end, invalid, truncated) =
    heap::without_heap(|| {
      let mut reader = Reader::new(&text);
      let value = <&str as PartialDecode<'_, Brina, StringMarker, _>>::partial_decode(
        &mut reader,
        &(),
        &mut DecodeCx::new_in(&cx, &arena),
      );
      let text_end = reader.is_empty();
      let mut reader = Reader::new(&bytes);
      let bytes_value = <&[u8] as PartialDecode<'_, Brina, BytesMarker, _>>::partial_decode(
        &mut reader,
        &(),
        &mut DecodeCx::new_in(&cx, &arena),
      );
      let bytes_end = reader.is_empty();
      let invalid = [1, 0xff];
      let error = <&str as PartialDecode<'_, Brina, StringMarker, _>>::partial_decode(
        &mut Reader::new(&invalid),
        &(),
        &mut DecodeCx::new_in(&cx, &arena),
      )
      .err();
      let truncated = [2, b'a'];
      let truncated = <&[u8] as PartialDecode<'_, Brina, BytesMarker, _>>::partial_decode(
        &mut Reader::new(&truncated),
        &(),
        &mut DecodeCx::new_in(&cx, &arena),
      )
      .err();
      (value, text_end, bytes_value, bytes_end, error, truncated)
    });
  let text_value = text_value.unwrap();
  assert_eq!(text_value, "abc");
  assert_eq!(text_value.as_ptr(), text[1..].as_ptr());
  assert!(text_end);
  let bytes_value = bytes_value.unwrap();
  assert_eq!(bytes_value, &bytes[1..]);
  assert_eq!(bytes_value.as_ptr(), bytes[1..].as_ptr());
  assert!(bytes_end);
  assert_eq!(
    invalid,
    Some(DecodeError::new(DecodeErrorKind::InvalidUtf8, 1))
  );
  assert_eq!(truncated.unwrap().kind(), DecodeErrorKind::UnexpectedEnd);
  assert_eq!(arena.asked(), 0);
  assert!(arena.is_even());
}

struct YieldOnce(bool);
impl Future for YieldOnce {
  type Output = ();
  fn poll(mut self: Pin<&mut Self>, cx: &mut TaskCx<'_>) -> Poll<()> {
    if self.0 {
      Poll::Ready(())
    } else {
      self.0 = true;
      cx.waker().wake_by_ref();
      Poll::Pending
    }
  }
}
#[derive(Debug)]
#[allow(dead_code)]
enum BorrowedError<'a> {
  Decode(DecodeError),
  Encode(EncodeError),
  Database(&'a str),
}
impl From<DecodeError> for BorrowedError<'_> {
  fn from(e: DecodeError) -> Self {
    Self::Decode(e)
  }
}
impl From<EncodeError> for BorrowedError<'_> {
  fn from(e: EncodeError) -> Self {
    Self::Encode(e)
  }
}
#[derive(Default)]
struct Counts {
  made: AtomicUsize,
  polls: AtomicUsize,
  pending: AtomicUsize,
  dropped: AtomicUsize,
}
struct Load<'a, T> {
  db: &'a str,
  counts: &'a Counts,
  value: T,
  waited: bool,
  fail: bool,
}
impl<T> Drop for Load<'_, T> {
  fn drop(&mut self) {
    self.counts.dropped.fetch_add(1, Ordering::SeqCst);
  }
}
impl<'a, T: Copy + Unpin> Future for Load<'a, T> {
  type Output = Result<T, BorrowedError<'a>>;
  fn poll(self: Pin<&mut Self>, cx: &mut TaskCx<'_>) -> Poll<Self::Output> {
    let this = self.get_mut();
    this.counts.polls.fetch_add(1, Ordering::SeqCst);
    if !this.waited {
      this.waited = true;
      this.counts.pending.fetch_add(1, Ordering::SeqCst);
      cx.waker().wake_by_ref();
      return Poll::Pending;
    }
    assert!(
      this.counts.pending.load(Ordering::SeqCst) >= 2,
      "both loads must be pending"
    );
    Poll::Ready(if this.fail {
      Err(BorrowedError::Database(this.db))
    } else {
      Ok(this.value)
    })
  }
}
fn load<'a, T>(db: &'a str, counts: &'a Counts, value: T, fail: bool) -> Load<'a, T> {
  counts.made.fetch_add(1, Ordering::SeqCst);
  Load {
    db,
    counts,
    value,
    waited: false,
    fail,
  }
}
fn require_send<F: Future + Send>(future: F) -> F {
  future
}

async fn checked_then_load<'a>(
  input: &'a [u8],
  db: &'a str,
  counts: &'a Counts,
  structured: bool,
  fail: bool,
) -> Result<(Vec<u8>, usize), BorrowedError<'a>> {
  let cx = Context::default();
  let (id, name, admin) = if structured {
    let user = brina::decode::<UserRef<'_>>(input, &cx)?;
    (user.id(), user.name(), user.admin())
  } else {
    let mut fields = User::decoder(input, &cx);
    let (mut id, mut name, mut admin) = (None, None, None);
    while let Some(field) = fields.next()? {
      match field {
        UserField::Id(handle) => id = Some(handle.decode::<u32>()?),
        UserField::Name(handle) => {
          YieldOnce(false).await;
          name = Some(handle.decode::<&str>()?);
        }
        UserField::Admin(handle) => admin = Some(handle.decode::<bool>()?),
        _ => {}
      }
    }
    let missing =
      |name| BorrowedError::Decode(DecodeError::new(DecodeErrorKind::MissingField(name), 0));
    (
      id.ok_or_else(|| missing("User.id"))?,
      name.ok_or_else(|| missing("User.name"))?,
      admin.ok_or_else(|| missing("User.admin"))?,
    )
  };
  // No load is constructed until the entire source has been validated.
  let encoder = User::encoder(Vec::new(), &cx)
    .encode_id(id)?
    .fetch_name(load(db, counts, name, fail))
    .fetch_nick(load(db, counts, Some(name), false));
  let bytes = encoder
    .join::<BorrowedError<'a>>()
    .await?
    .encode_admin(admin)?
    .finish()?;
  Ok((bytes, name.as_ptr().addr()))
}

struct WakeCount(AtomicUsize);
impl Wake for WakeCount {
  fn wake(self: Arc<Self>) {
    self.0.fetch_add(1, Ordering::SeqCst);
  }
  fn wake_by_ref(self: &Arc<Self>) {
    self.0.fetch_add(1, Ordering::SeqCst);
  }
}
fn drive<F: Future>(future: F) -> F::Output {
  let mut future = core::pin::pin!(future);
  let wakes = Arc::new(WakeCount(AtomicUsize::new(0)));
  let waker = Waker::from(wakes.clone());
  let mut cx = TaskCx::from_waker(&waker);
  let mut pending = 0;
  loop {
    match future.as_mut().poll(&mut cx) {
      Poll::Pending => {
        pending += 1;
        assert!(wakes.0.load(Ordering::SeqCst) >= pending);
      }
      Poll::Ready(result) => return result,
    }
  }
}

#[test]
fn user_send_waits_for_validation_and_rc_is_local() {
  let body = [8, 1, 18, 1, b'a', 26, 1, b'a', 32, 1];
  let malformed = [8, 1, 18, 1, b'a', 26, 1, b'a', 32, 0x80];
  let db = String::from("borrowed database");
  for structured in [false, true] {
    let counts = Counts::default();
    let (bytes, name) = drive(require_send(checked_then_load(
      &body, &db, &counts, structured, false,
    )))
    .unwrap();
    assert_eq!(bytes, body);
    assert_eq!(name, body[4..].as_ptr().addr());
    assert_eq!(
      (
        counts.made.load(Ordering::SeqCst),
        counts.pending.load(Ordering::SeqCst),
        counts.dropped.load(Ordering::SeqCst)
      ),
      (2, 2, 2)
    );
    assert!(counts.polls.load(Ordering::SeqCst) >= 4);

    let counts = Counts::default();
    assert!(matches!(
      drive(require_send(checked_then_load(
        &malformed, &db, &counts, structured, false
      ))),
      Err(BorrowedError::Decode(_))
    ));
    assert_eq!(
      (
        counts.made.load(Ordering::SeqCst),
        counts.polls.load(Ordering::SeqCst)
      ),
      (0, 0)
    );

    let counts = Counts::default();
    match drive(require_send(checked_then_load(
      &body, &db, &counts, structured, true,
    ))) {
      Err(BorrowedError::Database(error)) => assert_eq!(error.as_ptr(), db.as_ptr()),
      other => panic!("expected borrowed database error, got {other:?}"),
    }
    assert_eq!(
      (
        counts.made.load(Ordering::SeqCst),
        counts.pending.load(Ordering::SeqCst),
        counts.dropped.load(Ordering::SeqCst)
      ),
      (2, 2, 2)
    );

    // Cancel only after both queued loads have actually started.
    let counts = Counts::default();
    let mut future = Box::pin(require_send(checked_then_load(
      &body, &db, &counts, structured, false,
    )));
    let wake = Waker::from(Arc::new(WakeCount(AtomicUsize::new(0))));
    let mut cx = TaskCx::from_waker(&wake);
    while counts.pending.load(Ordering::SeqCst) < 2 {
      assert!(matches!(future.as_mut().poll(&mut cx), Poll::Pending));
    }
    drop(future);
    assert_eq!(counts.dropped.load(Ordering::SeqCst), 2);
  }

  // No Send bound is required for the same two queued operations locally.
  let local = Rc::new(String::from("local"));
  let name_rc = local.clone();
  let nick_rc = local.clone();
  let out = drive(async move {
    let cx = Context::default();
    User::encoder(Vec::new(), &cx)
      .encode_id(1)
      .unwrap()
      .fetch_name(async move {
        YieldOnce(false).await;
        assert_eq!(&*name_rc, "local");
        Ok::<_, EncodeError>("a")
      })
      .fetch_nick(async move {
        YieldOnce(false).await;
        assert_eq!(&*nick_rc, "local");
        Ok::<_, EncodeError>(Some("a"))
      })
      .join::<EncodeError>()
      .await
      .unwrap()
      .encode_admin(true)
      .unwrap()
      .finish()
      .unwrap()
  });
  assert_eq!(out, body);
}
