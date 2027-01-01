#![deny(unsafe_code)]
use brina_family::{
  sheet::{SheetIndex, SheetSelector},
  user::{PartialUser, PartialUserField, PartialUserRef, User, UserIndex, UserSelector},
};
use brina_proto::{
  brina::{self, Context, Projection},
  error::DecodeErrorKind,
  selector::Selector,
};
use std::{
  future::{Future, ready},
  pin::{Pin, pin},
  rc::Rc,
  sync::atomic::{AtomicUsize, Ordering::SeqCst},
  task::{Context as TaskContext, Poll, Waker},
};

fn run<F: Future>(future: F) -> F::Output {
  let mut future = pin!(future);
  let mut task = TaskContext::from_waker(Waker::noop());
  loop {
    if let Poll::Ready(output) = future.as_mut().poll(&mut task) {
      return output;
    }
  }
}
fn assert_send<T: Send>(_: &T) {}
#[derive(Debug)]
struct Denial<'a>(&'a str);
struct Condition<'a> {
  value: bool,
  remaining: usize,
  polls: &'a AtomicUsize,
  drops: &'a AtomicUsize,
  error: Option<&'a str>,
}
impl<'a> Future for Condition<'a> {
  type Output = Result<bool, Denial<'a>>;
  fn poll(self: Pin<&mut Self>, cx: &mut TaskContext<'_>) -> Poll<Self::Output> {
    let me = self.get_mut();
    me.polls.fetch_add(1, SeqCst);
    if me.remaining > 0 {
      me.remaining -= 1;
      cx.waker().wake_by_ref();
      return Poll::Pending;
    }
    match me.error {
      Some(error) => Poll::Ready(Err(Denial(error))),
      None => Poll::Ready(Ok(me.value)),
    }
  }
}
impl Drop for Condition<'_> {
  fn drop(&mut self) {
    self.drops.fetch_add(1, SeqCst);
  }
}
fn condition<'a>(
  value: bool,
  remaining: usize,
  polls: &'a AtomicUsize,
  drops: &'a AtomicUsize,
  error: Option<&'a str>,
) -> Condition<'a> {
  Condition {
    value,
    remaining,
    polls,
    drops,
    error,
  }
}

#[test]
fn conditions_narrow_only_and_drive_both_directions() {
  let cx = Context::default();
  let user = User {
    id: 7,
    name: "Ada".into(),
    nick: Some("bee".into()),
    admin: true,
  };
  let body = brina::to_vec(&user, &cx).unwrap();
  let wanted = UserSelector::of(&[UserIndex::Id, UserIndex::Name, UserIndex::Nick]);
  let (polls, drops) = (AtomicUsize::new(0), AtomicUsize::new(0));
  let joined = wanted
    .clone()
    .retain_id(condition(true, 1, &polls, &drops, None))
    .retain_name(condition(false, 0, &polls, &drops, None))
    .retain_nick(condition(true, 0, &polls, &drops, None))
    .retain_admin(condition(true, 0, &polls, &drops, None))
    .join::<Denial<'_>>();
  assert_send(&joined);
  assert_eq!(
    drops.load(SeqCst),
    1,
    "unrequested condition is dropped immediately"
  );
  let allowed = run(joined).unwrap();
  assert_eq!(polls.load(SeqCst), 4);
  assert_eq!(drops.load(SeqCst), 4);
  assert!(allowed.is_subset_of(&wanted));
  assert_eq!(
    (
      allowed.contains(UserIndex::Id),
      allowed.contains(UserIndex::Name),
      allowed.contains(UserIndex::Nick),
      allowed.contains(UserIndex::Admin)
    ),
    (true, false, true, false)
  );
  let output = User::partial_encoder(Vec::new(), &allowed, &cx)
    .encode_id(7_u32)
    .unwrap()
    .encode_name("Ada")
    .unwrap()
    .encode_nick(Some("bee"))
    .unwrap()
    .encode_admin(true)
    .unwrap()
    .finish()
    .unwrap();
  assert_eq!(output, b"\x08\x07\x1a\x03bee");
  assert_eq!(
    output,
    brina::to_vec(&Projection::new(&user, &allowed), &cx).unwrap()
  );
  let result: PartialUser = brina::partial_decode(&body, &allowed, &cx).unwrap();
  assert_eq!(
    (result.id, result.name, result.nick.as_deref(), result.admin),
    (Some(7), None, Some("bee"), None)
  );
  let mut fields = User::partial_decoder(&body, &allowed, &cx);
  let (mut id, mut nick) = (None, None);
  while let Some(field) = fields.next().unwrap() {
    match field {
      PartialUserField::Id(h) => id = Some(h.decode::<u32>().unwrap()),
      PartialUserField::Nick(h) => nick = Some(h.decode::<&str>().unwrap()),
      _ => panic!("denied field was delivered"),
    }
  }
  assert_eq!((id, nick), (Some(7), Some("bee")));
  for answers in [(false, true), (true, false)] {
    let selection = UserSelector::ALL
      .retain_name(ready(Ok::<_, Denial<'_>>(answers.0)))
      .retain_name(ready(Ok::<_, Denial<'_>>(answers.1)))
      .join::<Denial<'_>>();
    let selection = run(selection).unwrap();
    assert!(!selection.contains(UserIndex::Name));
    assert!(selection.contains(UserIndex::Id));
  }
  let mut requested = SheetSelector::<UserSelector>::NONE;
  let child = UserSelector::of(&[UserIndex::Name]);
  requested.set_first(child.clone()).unwrap();
  requested.set_feed(child.clone()).unwrap();
  let allowed = run(
    requested
      .clone()
      .retain_first(ready(Ok::<_, Denial<'_>>(true)))
      .retain_feed(ready(Ok::<_, Denial<'_>>(false)))
      .join::<Denial<'_>>(),
  )
  .unwrap();
  assert!(allowed.is_subset_of(&requested));
  assert!(!allowed.contains(SheetIndex::Feed));
  assert_eq!(allowed.want_first(), requested.want_first());
}

#[path = "../../brina-proto/tests/allocators/heap.rs"]
#[allow(dead_code, unsafe_code)]
mod heap;
#[test]
fn denied_frames_are_checked_without_decoding_or_allocation() {
  let cx = Context::default();
  let allowed = run(
    UserSelector::ALL
      .retain_name(ready(Ok::<_, Denial<'_>>(false)))
      .retain_nick(ready(Ok::<_, Denial<'_>>(false)))
      .retain_admin(ready(Ok::<_, Denial<'_>>(false)))
      .join::<Denial<'_>>(),
  )
  .unwrap();
  let valid_frame = [0x12, 1, 0xff, 8, 7];
  let partial: PartialUserRef<'_> = brina::partial_decode(&valid_frame, &allowed, &cx).unwrap();
  assert_eq!(partial.id(), Some(7));
  assert!(partial.name().is_none());
  let arena = heap::Arena::granting(0);
  heap::without_heap(|| {
    let mut fields = User::partial_decoder_in(&valid_frame, &allowed, &cx, &arena);
    match fields.next().unwrap().unwrap() {
      PartialUserField::Id(h) => assert_eq!(h.decode::<u32>().unwrap(), 7),
      _ => unreachable!(),
    }
    assert!(fields.next().unwrap().is_none());
  });
  assert_eq!(arena.asked(), 0);
  let truncated = [0x12, 2, 0xff];
  let error = brina::partial_decode::<PartialUserRef<'_>, _>(&truncated, &allowed, &cx)
    .err()
    .unwrap();
  assert_eq!(error.kind(), DecodeErrorKind::UnexpectedEnd);
  let mut fields = User::partial_decoder(&truncated, &allowed, &cx);
  assert_eq!(
    fields.next().err().unwrap().kind(),
    DecodeErrorKind::UnexpectedEnd
  );
}

#[test]
fn condition_errors_cancel_and_local_futures_run() {
  let message = String::from("denied");
  let (pa, pb, da, db) = (
    AtomicUsize::new(0),
    AtomicUsize::new(0),
    AtomicUsize::new(0),
    AtomicUsize::new(0),
  );
  let mut joined = Box::pin(
    UserSelector::ALL
      .retain_name(condition(true, 5, &pa, &da, None))
      .retain_nick(condition(true, 1, &pb, &db, Some(&message)))
      .join::<Denial<'_>>(),
  );
  assert_send(&joined);
  let mut task = TaskContext::from_waker(Waker::noop());
  assert!(joined.as_mut().poll(&mut task).is_pending());
  let error = match joined.as_mut().poll(&mut task) {
    Poll::Ready(Err(error)) => error,
    _ => panic!("expected denial"),
  };
  assert_eq!(error.0.as_ptr(), message.as_ptr());
  assert_eq!((da.load(SeqCst), db.load(SeqCst)), (1, 1));
  drop(joined);
  let mut joined = Box::pin(
    UserSelector::ALL
      .retain_name(condition(true, 5, &pa, &da, None))
      .retain_nick(condition(true, 5, &pb, &db, None))
      .join::<Denial<'_>>(),
  );
  assert!(joined.as_mut().poll(&mut task).is_pending());
  drop(joined);
  assert_eq!((da.load(SeqCst), db.load(SeqCst)), (2, 2));
  let (pa, pb, da, db) = (
    AtomicUsize::new(0),
    AtomicUsize::new(0),
    AtomicUsize::new(0),
    AtomicUsize::new(0),
  );
  let mut joined = core::pin::pin!(
    UserSelector::ALL
      .retain_name(condition(true, 0, &pa, &da, Some(&message)))
      .retain_nick(condition(true, 0, &pb, &db, None))
      .join::<Denial<'_>>()
  );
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
  let local = Rc::new(true);
  let another = local.clone();
  let selected = run(
    UserSelector::ALL
      .retain_name(async move { Ok::<_, Denial<'_>>(*local) })
      .retain_nick(async move { Ok::<_, Denial<'_>>(!*another) })
      .join::<Denial<'_>>(),
  )
  .unwrap();
  assert!(selected.contains(UserIndex::Name));
  assert!(!selected.contains(UserIndex::Nick));
}
