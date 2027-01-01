use core::fmt::Debug;
#[cfg(target_has_atomic = "ptr")]
use std::sync::Arc;
use std::{
  borrow::Cow,
  boxed::Box,
  collections::{BTreeMap, BTreeSet},
  rc::Rc,
  string::String,
  vec,
  vec::Vec,
};

use super::*;
use crate::{
  context::Common,
  error::{DecodeErrorKind, Rejected},
  limits::Limits,
  marker::{Marker, StringMarker},
  sheer::{Context, Sheer},
  testing::{Single, borrow, read, read_within, refusals, same, written, written_part},
};

/// What an `Rc` and an `Arc` allocate beside their value.
type Counters = [usize; 2];

/// The bytes of a value of which nothing is known but how it is written.
fn bytes<T: Encodable<Sheer> + ?Sized>(value: &T) -> Vec<u8> {
  let bytes = written::<Single<T>, T>(value);
  assert_eq!(written_part::<Single<T>, T>(value), bytes);
  bytes
}

/// What points to a value is written as the value is.
#[test]
fn whatever_points_to_a_value() {
  const A: &[u8] = &[1, b'a'];
  const LIST: &[u8] = &[0x06, 0x02, 1, b'a', 2, b'b', b'c'];
  assert_eq!(bytes(&String::from("a")), A);
  assert_eq!(bytes("a"), A);
  assert_eq!(bytes(&"a"), A);
  assert_eq!(bytes(&&mut "a"), A);
  assert_eq!(bytes(&Cow::Borrowed("a")), A);
  assert_eq!(bytes(&Cow::<str>::Owned(String::from("a"))), A);
  assert_eq!(bytes(&Box::<str>::from("a")), A);
  assert_eq!(bytes(&Rc::new("a")), A);
  assert_eq!(bytes(&Some("a")), A);

  assert_eq!(bytes(&vec![String::from("a"), String::from("bc")]), LIST);
  assert_eq!(bytes(&["a", "bc"][..]), LIST);
  assert_eq!(bytes(&&["a", "bc"][..]), LIST);
  assert_eq!(bytes(&vec!["a", "bc"]), LIST);
  assert_eq!(bytes(&Box::<[&str]>::from(vec!["a", "bc"])), LIST);
  #[cfg(target_has_atomic = "ptr")]
  assert_eq!(bytes(&Arc::<[&str]>::from(vec!["a", "bc"])), LIST);

  let mut number = 300_u32;
  assert_eq!(bytes(&number), [0xac, 0x02]);
  assert_eq!(bytes(&&Some(number)), [0xac, 0x02]);
  assert_eq!(bytes(&&mut number), [0xac, 0x02]);
}

#[test]
fn every_shape() {
  same(300_u32, &[0xac, 0x02]);
  same(String::from("é"), &[0x02, 0xc3, 0xa9]);
  same(String::new(), &[0x00]);
  same(Some(300_u32), &[0xac, 0x02]);
  same(Box::new(300_u32), &[0xac, 0x02]);
  same(Rc::new(String::from("a")), &[1, b'a']);
  #[cfg(target_has_atomic = "ptr")]
  same(Arc::new(vec![7_u32]), &[0x05, 0x01, 7, 0, 0, 0]);
  same(Some(Box::new(vec![7_u32])), &[0x05, 0x01, 7, 0, 0, 0]);
  same(
    vec![Some(Box::new(7_u32)), None],
    &[0x0a, 0x05, 0x01, 7, 0, 0, 0, 0, 0, 0, 0],
  );
  same::<Vec<Cow<'static, str>>>(
    vec![Cow::Borrowed("a"), Cow::Borrowed("")],
    &[0x04, 0x02, 1, b'a', 0],
  );
}

/// A `Box` around an `Option` has a null, as the `Option` has.
#[test]
fn a_null_inside_a_box() {
  same(
    vec![Box::new(Some(7_u32)), Box::new(None)],
    &[0x0a, 0x05, 0x01, 7, 0, 0, 0, 0, 0, 0, 0],
  );
}

/// Only `Option` has a null, and what points to one.
#[test]
fn a_null() {
  fn nulls<T: Shape<Sheer>>() -> (bool, bool, bool) {
    let context = Context::default();
    let mut cx = DecodeCx::new(&context);
    (
      <T as Decode<'_, Sheer, Single<T>>>::null(0, &mut cx)
        .unwrap()
        .is_some(),
      T::null_ref(0, &mut cx).unwrap().is_some(),
      T::null_partial_ref(0, &mut cx).unwrap().is_some(),
    )
  }
  assert_eq!(nulls::<u32>(), (false, false, false));
  assert_eq!(nulls::<String>(), (false, false, false));
  assert_eq!(nulls::<Vec<u32>>(), (false, false, false));
  assert_eq!(nulls::<Box<u32>>(), (false, false, false));
  assert_eq!(nulls::<Option<u32>>(), (true, true, true));
  assert_eq!(nulls::<Box<Option<u32>>>(), (true, true, true));
  assert_eq!(nulls::<Rc<Option<String>>>(), (true, true, true));

  let budget = &mut Budget::default();
  assert_eq!(u32::absent(budget), Ok(None));
  assert_eq!(<Vec<u32>>::absent(budget), Ok(None));
  assert_eq!(<Box<u32>>::absent(budget), Ok(None));
  assert_eq!(<Option<u32>>::absent(budget), Ok(Some(None)));
  assert_eq!(<Box<Option<u32>>>::absent(budget), Ok(Some(Box::new(None))));
}

/// A missing field costs what its pointer holds, before that is allocated.
#[test]
fn what_a_missing_field_is_charged() {
  #[track_caller]
  fn costs<T: Complete>(cost: usize) {
    let limit = |memory| Budget::new(Limits::DEFAULT.with_element_memory(memory));
    let budget = &mut limit(2 * cost);
    assert!(matches!(T::absent(budget), Ok(Some(_))));
    assert!(matches!(T::absent(budget), Ok(Some(_))));
    assert_eq!(*budget, limit(0));
    if cost > 0 {
      let refused = T::absent(&mut limit(cost - 1)).err();
      assert_eq!(refused, Some(CompleteError::MemoryLimit));
    }
  }
  let pointer = size_of::<Box<u32>>();
  let inside = size_of::<Option<u32>>();
  costs::<Option<u32>>(0);
  costs::<Option<Box<u32>>>(0);
  costs::<Box<Option<u32>>>(inside);
  let shared = size_of::<(Counters, Option<u32>)>();
  costs::<Rc<Option<u32>>>(shared);
  #[cfg(target_has_atomic = "ptr")]
  costs::<Arc<Option<u32>>>(shared);
  costs::<Box<Rc<Option<u32>>>>(pointer + shared);
}

/// A `Cow` is read as a copy, so one that is `'static` can be a field of a type that owns its data.
#[test]
fn a_cow_owns() {
  let text = "x".repeat(100);
  let read = {
    let input = bytes(&text);
    let refused = read_within::<StringMarker, Cow<'static, str>>(&input, 99);
    assert_eq!(refused, Err((DecodeErrorKind::MemoryLimit, 0)));
    read_within::<StringMarker, Cow<'static, str>>(&input, 100).unwrap()
  };
  assert!(matches!(&read, Cow::Owned(owned) if *owned == text));

  let budget = &mut Budget::default();
  let part: Cow<'static, str> = read.into_partial(budget).unwrap();
  let whole = <Cow<'static, str> as Complete>::complete(part, budget).unwrap();
  assert!(matches!(whole, Cow::Owned(_)));

  let input = bytes(&whole);
  let lent: &str = borrow::<Cow<'static, str>>(&input, 0).unwrap();
  assert_eq!(lent, text);
  same::<Cow<'static, str>>(whole, &input);
}

/// What a `&str` points to stands in the input.
#[test]
fn what_the_input_lends() {
  /// The caller picks how long the texts live, and the input lives longer.
  fn shorter<'a>() -> Vec<&'a str> {
    const INPUT: &[u8] = &[0x06, 0x02, 1, b'a', 2, b'b', b'c'];
    read::<Single<Vec<&'a str>>, Vec<&'a str>>(INPUT).unwrap()
  }
  let own = String::from("own");
  let mut texts = shorter();
  texts.push(&own);
  assert_eq!(texts, ["a", "bc", "own"]);

  let input = [0x06, 0x02, 1, b'a', 2, b'b', b'c'];
  let texts = read::<Single<Vec<&str>>, Vec<&str>>(&input).unwrap();
  assert_eq!(texts[0].as_ptr(), &raw const input[3]);
  assert_eq!(texts[1].as_ptr(), &raw const input[5]);
  let text = read::<StringMarker, &str>(&input[4..]).unwrap();
  assert_eq!(text.as_ptr(), &raw const input[5]);
}

/// `cost` bytes are enough to read `value` and to copy a borrowed one, and one less is not.
#[track_caller]
fn costs<T: Shape<Sheer> + PartialEq + Debug + 'static>(value: T, borrowed: usize, cost: usize) {
  let input = bytes(&value);
  let read = |memory| read_within::<Single<T>, T>(&input, memory);
  assert_eq!(read(cost).as_ref(), Ok(&value));
  let limit = |refusal: (DecodeErrorKind, usize)| refusal.0;
  assert_eq!(
    read(cost - 1).map_err(limit),
    Err(DecodeErrorKind::MemoryLimit)
  );

  assert_eq!(borrow::<T>(&input, borrowed).err(), None);
  if let Some(less) = borrowed.checked_sub(1) {
    assert_eq!(
      borrow::<T>(&input, less).err().map(limit),
      Some(DecodeErrorKind::MemoryLimit)
    );
  }

  let lent = borrow::<T>(&input, borrowed).unwrap();
  let copy = |memory| {
    let limits = Limits::DEFAULT.with_element_memory(memory);
    let context = Context::default().with_common(Common::default().with_limits(limits));
    IntoOwnedShape::<Sheer, T>::to_owned_shape(&lent, &mut DecodeCx::new(&context))
  };
  assert_eq!(copy(cost).as_ref(), Ok(&value));
  assert_eq!(
    copy(cost - 1).map_err(|error| (error.kind(), error.offset())),
    Err((DecodeErrorKind::MemoryLimit, 0))
  );
}

#[test]
fn what_is_charged() {
  let pointer = size_of::<Box<u32>>();
  costs(vec![7_u32; 1_000], 0, 4_000);
  costs(
    vec![Box::new(7_u32); 1_000],
    1_000 * (pointer + 4),
    1_000 * (pointer + 4),
  );
  costs(Rc::new(7_u32), 4, size_of::<(Counters, u32)>());
  #[cfg(target_has_atomic = "ptr")]
  costs(Arc::new(7_u8), 1, size_of::<(Counters, u8)>());
  costs(Box::<str>::from("ab"), 0, 2);
  costs(Rc::<str>::from("ab"), 0, size_of::<(Counters, [u8; 2])>());
  #[cfg(target_has_atomic = "ptr")]
  costs(Arc::<str>::from("ab"), 0, size_of::<(Counters, [u8; 2])>());
  costs(
    vec![Box::new(7_u64); 1_000],
    1_000 * (size_of::<Box<u64>>() + 8),
    1_000 * (size_of::<Box<u64>>() + 8),
  );
  costs(
    vec![String::from("ab"); 1_000],
    1_000 * size_of::<&str>(),
    1_000 * (size_of::<String>() + 2),
  );
}

/// A thousand nulls need `cost` bytes in both shapes that own, and `borrowed` in both that borrow.
/// With one less the last of them is refused, at its slot of `slot` bytes.
#[track_caller]
fn nulls_cost<T: Shape<Sheer> + 'static>(
  null: impl Fn() -> T,
  slot: usize,
  cost: usize,
  borrowed: usize,
) {
  let list: Vec<T> = (0..1_000).map(|_| null()).collect();
  let input = bytes(&list);
  let last = Some((DecodeErrorKind::MemoryLimit, input.len() - slot));
  for (shapes, cost) in [(0..2, cost), (2..4, borrowed)] {
    let refusals = |memory| refusals::<Vec<T>>(&input, memory);
    assert_eq!(refusals(cost)[shapes.clone()], [None; 2]);
    assert_eq!(refusals(cost - 1)[shapes], [last; 2]);
  }
}

/// A null costs a bit and its slot in the input. In a pointer it takes what the pointer holds.
#[test]
fn what_a_null_is_charged() {
  let pointer = size_of::<Box<u32>>();
  let inside = size_of::<Option<u32>>();
  let boxed = 1_000 * (pointer + inside);
  nulls_cost(|| Box::new(None::<u32>), 4, boxed, boxed);
  let shared = 1_000 * (pointer + size_of::<(Counters, Option<u32>)>());
  nulls_cost(|| Rc::new(None::<u32>), 4, shared, boxed);
  let twice = 1_000 * (2 * pointer + inside);
  nulls_cost(|| Box::new(Box::new(None::<u32>)), 4, twice, twice);
  let wide = 1_000 * (size_of::<Box<u64>>() + size_of::<Option<u64>>());
  nulls_cost(|| Box::new(None::<u64>), 8, wide, wide);

  // Outside of the pointer it takes no more than its place in the list.
  let list: Vec<Option<Box<u64>>> = vec![None; 1_000];
  let input = bytes(&list);
  assert_eq!(
    refusals::<Vec<Option<Box<u64>>>>(&input, 1_000 * size_of::<Box<u64>>()),
    [None; 4]
  );
  let list: Vec<Option<Box<u32>>> = vec![None; 1_000];
  let input = bytes(&list);
  type List = Vec<Option<Box<u32>>>;
  assert_eq!(refusals::<List>(&input, 1_000 * pointer), [None; 4]);
  let header = (DecodeErrorKind::MemoryLimit, 2);
  assert_eq!(
    refusals::<List>(&input, 1_000 * pointer - 1),
    [Some(header); 4]
  );
}

/// `second` read into `first`, whole and in part.
fn merged<T>(first: T, second: &T, memory: usize) -> Result<T, (DecodeErrorKind, usize)>
where
  T: Shape<Sheer> + Clone + PartialEq + Debug,
{
  let limits = Limits::DEFAULT.with_element_memory(memory);
  let context = Context::default().with_common(Common::default().with_limits(limits));
  let bytes = written::<Single<T>, T>(second);
  let refusal = |error: DecodeError| (error.kind(), error.offset());

  let whole = <T as Decode<'_, Sheer, Single<T>>>::merge(
    first.clone(),
    &mut Sheer::reader(&bytes),
    &mut DecodeCx::new(&context),
  )
  .map_err(refusal);
  let part = <T::Partial as PartialDecode<'_, Sheer, Single<T>>>::partial_merge(
    first.into_partial(&mut Budget::default()).unwrap(),
    &mut Sheer::reader(&bytes),
    &<T as Selectable>::Selector::ALL,
    &mut DecodeCx::new(&context),
  )
  .map_err(refusal)
  .map(|part| T::complete(part, &mut Budget::default()).unwrap());
  assert_eq!(whole, part);
  whole
}

/// A leaf takes the place of the one before it. A container adds up, and what stands around one hands
/// the record inward.
#[test]
fn a_second_record() {
  fn adds_up<T: Shape<Sheer> + Clone + PartialEq + Debug>(first: T, second: T, both: T) {
    assert_eq!(merged(first, &second, 1 << 20), Ok(both));
  }
  fn list(items: &[u32]) -> Vec<u32> {
    items.into()
  }
  adds_up(1_u32, 2, 2);
  adds_up(String::from("a"), String::from("b"), String::from("b"));
  adds_up(Some(1_u32), Some(2), Some(2));
  adds_up(None, Some(2_u32), Some(2));
  adds_up(list(&[1]), list(&[2, 1]), list(&[1, 2, 1]));
  adds_up(Some(list(&[1])), Some(list(&[2])), Some(list(&[1, 2])));
  adds_up(None, Some(list(&[2])), Some(list(&[2])));
  adds_up(
    Box::new(list(&[1])),
    Box::new(list(&[2])),
    Box::new(list(&[1, 2])),
  );
  adds_up(
    Rc::new(list(&[1])),
    Rc::new(list(&[2])),
    Rc::new(list(&[1, 2])),
  );
  #[cfg(target_has_atomic = "ptr")]
  adds_up(
    Arc::new(list(&[1])),
    Arc::new(list(&[2])),
    Arc::new(list(&[1, 2])),
  );
  adds_up(
    BTreeSet::from([1_u32, 3]),
    BTreeSet::from([2]),
    BTreeSet::from([1, 2, 3]),
  );
  adds_up(
    BTreeMap::from([(1_u32, list(&[1]))]),
    BTreeMap::from([(2, list(&[2]))]),
    BTreeMap::from([(1, list(&[1])), (2, list(&[2]))]),
  );
}

/// What the two have in common is a repeat, as it is in one record.
#[test]
fn a_second_record_with_a_repeat() {
  let set = BTreeSet::from([1_u32]);
  let refused = merged(set.clone(), &set, 1 << 20);
  assert_eq!(refused, Err((DecodeErrorKind::DuplicateElement, 0)));
  let map = BTreeMap::from([(1_u32, 2_u32)]);
  let refused = merged(map.clone(), &map, 1 << 20);
  assert_eq!(refused, Err((DecodeErrorKind::DuplicateKey, 0)));
}

/// What the second list holds is paid for when it is read, and that pays for its room in the first.
#[test]
fn what_a_second_record_is_charged() {
  let first = vec![1_u32];
  let second = vec![2; 100];
  assert!(merged(first.clone(), &second, 400).is_ok());
  let refused = merged(first, &second, 399);
  assert_eq!(refused, Err((DecodeErrorKind::MemoryLimit, 2)));
}

#[test]
fn what_adds_up() {
  fn adds<T: Shape<Sheer>>() -> bool {
    assert_eq!(
      <Single<T>>::MERGES,
      <<T as Encodable<Sheer>>::Value>::MERGES
    );
    <Single<T>>::MERGES
  }
  assert!(!adds::<u32>() && !adds::<bool>() && !adds::<f64>() && !adds::<char>());
  assert!(!adds::<String>() && !adds::<Cow<'static, str>>() && !adds::<Rc<str>>());
  assert!(!adds::<Option<u32>>() && !adds::<Box<String>>() && !adds::<Option<Rc<u32>>>());
  assert!(adds::<Vec<u32>>() && adds::<Option<Box<Vec<u32>>>>());
  assert!(adds::<BTreeSet<u32>>() && adds::<BTreeMap<u32, u32>>());
}

/// A list keeps each element in its partial shapes, and on the way back.
#[test]
fn a_list_in_its_other_shapes() {
  let list = vec![Some(7_u32), None];
  let budget = &mut Budget::default();
  assert_eq!(list.clone().into_partial(budget), Ok(list.clone()));
  assert_eq!(
    list.clone().into_partial_value(budget),
    Ok(Some(list.clone()))
  );
  let whole = <Vec<Option<u32>>>::complete_value(list.clone(), budget);
  assert_eq!(whole, Ok(list));
}

/// What a list is asked to keep, each of its elements is asked to keep.
#[test]
fn a_list_asks_each_element_to_keep() {
  /// Refuses to be asked twice.
  struct Asked(bool);
  impl Keep<()> for Asked {
    fn keep(&mut self, _: &(), _: &mut Budget) -> Result<(), crate::error::KeepError> {
      if core::mem::replace(&mut self.0, true) {
        Err(crate::error::Edited.into())
      } else {
        Ok(())
      }
    }
  }

  let mut budget = Budget::default();
  let mut list = vec![Asked(false), Asked(false)];
  assert_eq!(list.keep(&(), &mut budget), Ok(()));
  assert!(list.iter().all(|element| element.0));
  assert_eq!(
    list.keep(&(), &mut budget),
    Err(crate::error::Edited.into())
  );
}

#[derive(Clone, Copy)]
struct Field0;

impl From<Field0> for u32 {
  fn from(_: Field0) -> u32 {
    0
  }
}

impl crate::selector::Place for Field0 {
  const PLACES: u32 = 1;
}

#[test]
fn arrays_and_vecdeque_and_slices() {
  use std::collections::VecDeque;

  use crate::{
    codec::EachRef,
    marker::{BytesMarker, ScalarMarker},
    sheer::{
      Reader,
      encoding::Fixed8,
      field::{list_form, read_fields},
      stream::{StreamIds, list_len, write_list},
    },
    testing::both_ways,
  };

  // Fixed-length arrays `[T; N]` in all four shapes and under `BytesMarker`.
  same(
    [1_u32, 2, 3],
    &[0x0d, 0x03, 1, 0, 0, 0, 2, 0, 0, 0, 3, 0, 0, 0],
  );
  same([0_u32; 0], &[0x01, 0x00]);
  same(
    [Some(7_u32), None],
    &[0x0a, 0x05, 0x01, 7, 0, 0, 0, 0, 0, 0, 0],
  );
  same(
    [String::from("a"), String::from("bc")],
    &[0x06, 0x02, 1, b'a', 2, b'b', b'c'],
  );
  same([1_u8, 2, 3], &[0x04, 0x03, 1, 2, 3]);
  assert_eq!(written::<BytesMarker, [u8; 3]>(&[1, 2, 3]), [0x03, 1, 2, 3]);
  assert_eq!(
    written_part::<BytesMarker, [u8; 3]>(&[1, 2, 3]),
    [0x03, 1, 2, 3]
  );
  assert_eq!(
    read::<BytesMarker, [u8; 3]>(&[0x03, 1, 2, 3]),
    Ok([1, 2, 3])
  );
  assert_eq!(
    read::<BytesMarker, [u8; 2]>(&[0x03, 1, 2, 3]),
    Err((DecodeErrorKind::CapacityExceeded, 0))
  );
  assert_eq!(
    read::<BytesMarker, [u8; 4]>(&[0x03, 1, 2, 3]),
    Err((
      DecodeErrorKind::Rejected(Rejected::new("fewer elements than the array holds")),
      0
    ))
  );

  // Too many or too few elements on `[T; N]`.
  let three = [0x0d, 0x03, 1, 0, 0, 0, 2, 0, 0, 0, 3, 0, 0, 0];
  let one = [0x05, 0x01, 1, 0, 0, 0];
  assert_eq!(
    read::<Single<[u32; 2]>, [u32; 2]>(&three),
    Err((DecodeErrorKind::CapacityExceeded, 1))
  );
  assert_eq!(
    read::<Single<[u32; 2]>, [u32; 2]>(&one),
    Err((
      DecodeErrorKind::Rejected(Rejected::new("fewer elements than the array holds")),
      1
    ))
  );
  assert_eq!(
    read::<Single<[u32; 2]>, [u32; 2]>(&[0x01, 0x00]),
    Err((
      DecodeErrorKind::Rejected(Rejected::new("fewer elements than the array holds")),
      1
    ))
  );
  // Merging empty into `[T; N]` succeeds; non-empty returns `CapacityExceeded`.
  let empty_list = [0x01, 0x00];
  let context = Context::default();
  assert_eq!(
    <[u32; 2] as Decode<'_, Sheer, Single<[u32; 2]>>>::merge(
      [1, 2],
      &mut Reader::new(&empty_list),
      &mut DecodeCx::new(&context),
    ),
    Ok([1, 2])
  );
  assert_eq!(
    <[u32; 2] as Decode<'_, Sheer, Single<[u32; 2]>>>::merge(
      [1, 2],
      &mut Reader::new(&one),
      &mut DecodeCx::new(&context),
    )
    .map_err(|e| (e.kind(), e.offset())),
    Err((DecodeErrorKind::CapacityExceeded, 1))
  );
  // `IntoOwnedShape` checks length.
  let borrowed_three = borrow::<[u32; 2]>(&three, 0).unwrap();
  assert_eq!(
    IntoOwnedShape::<Sheer, [u32; 2]>::to_owned_shape(
      &borrowed_three,
      &mut DecodeCx::new(&context)
    )
    .map_err(|e| (e.kind(), e.offset())),
    Err((DecodeErrorKind::CapacityExceeded, 0))
  );
  let borrowed_one = borrow::<[u32; 2]>(&one, 0).unwrap();
  assert_eq!(
    IntoOwnedShape::<Sheer, [u32; 2]>::to_owned_shape(&borrowed_one, &mut DecodeCx::new(&context))
      .map_err(|e| (e.kind(), e.offset())),
    Err((
      DecodeErrorKind::Rejected(Rejected::new("fewer elements than the array holds")),
      0
    ))
  );

  // `VecDeque` encodes in logical order even when wrapped across two slices.
  let mut deque = VecDeque::with_capacity(4);
  deque.push_back(10_u32);
  deque.push_back(20);
  deque.push_front(5);
  deque.pop_back();
  deque.push_back(30);
  assert_eq!(
    bytes(&deque),
    [0x0d, 0x03, 5, 0, 0, 0, 10, 0, 0, 0, 30, 0, 0, 0]
  );
  let mut seen = Vec::new();
  deque
    .each(|&n| {
      seen.push(n);
      Ok::<(), ()>(())
    })
    .unwrap();
  assert_eq!(seen, [5, 10, 30]);

  // `Box<[T]>`, `Rc<[T]>`, `Arc<[T]>`: all four shapes, `BytesMarker`, `merge`, `Grow`, `Keep`.
  same(
    Box::<[u32]>::from([1_u32, 2]),
    &[0x09, 0x02, 1, 0, 0, 0, 2, 0, 0, 0],
  );
  same(
    Box::<[Option<u32>]>::from([Some(7), None]),
    &[0x0a, 0x05, 0x01, 7, 0, 0, 0, 0, 0, 0, 0],
  );
  same(
    Rc::<[u32]>::from([1_u32, 2]),
    &[0x09, 0x02, 1, 0, 0, 0, 2, 0, 0, 0],
  );
  same(
    Rc::<[String]>::from([String::from("a"), String::from("bc")]),
    &[0x06, 0x02, 1, b'a', 2, b'b', b'c'],
  );
  #[cfg(target_has_atomic = "ptr")]
  same(
    Arc::<[u32]>::from([1_u32, 2]),
    &[0x09, 0x02, 1, 0, 0, 0, 2, 0, 0, 0],
  );

  // `BytesMarker` vs `ListMarker` on slice pointers.
  let octets = [0x03, 0xde, 0xad, 0xbe];
  let list_u8 = [0x04, 0x03, 0xde, 0xad, 0xbe];
  assert_eq!(
    written::<BytesMarker, _>(&Box::<[u8]>::from([0xde, 0xad, 0xbe])),
    octets
  );
  assert_eq!(
    read::<BytesMarker, Box<[u8]>>(&octets).unwrap().as_ref(),
    &[0xde, 0xad, 0xbe]
  );
  assert_eq!(
    written::<ListMarker<ScalarMarker<u8, Fixed8>>, _>(&Box::<[u8]>::from([0xde, 0xad, 0xbe])),
    list_u8
  );
  assert_eq!(
    read::<BytesMarker, Rc<[u8]>>(&octets).unwrap().as_ref(),
    &[0xde, 0xad, 0xbe]
  );
  #[cfg(target_has_atomic = "ptr")]
  assert_eq!(
    read::<BytesMarker, Arc<[u8]>>(&octets).unwrap().as_ref(),
    &[0xde, 0xad, 0xbe]
  );

  // `merge` on `Box<[u32]>`, `Rc<[u32]>`, `Arc<[u32]>`.
  assert_eq!(
    merged(
      Box::<[u32]>::from([1]),
      &Box::<[u32]>::from([2, 3]),
      1 << 20
    ),
    Ok(Box::<[u32]>::from([1, 2, 3]))
  );
  assert_eq!(
    merged(Rc::<[u32]>::from([1]), &Rc::<[u32]>::from([2, 3]), 1 << 20),
    Ok(Rc::<[u32]>::from([1, 2, 3]))
  );
  #[cfg(target_has_atomic = "ptr")]
  assert_eq!(
    merged(
      Arc::<[u32]>::from([1]),
      &Arc::<[u32]>::from([2, 3]),
      1 << 20
    ),
    Ok(Arc::<[u32]>::from([1, 2, 3]))
  );

  // Streamed `Grow` on `Box<[u32]>` and `Rc<[u32]>`.
  let ids = StreamIds::list::<Single<u32>>(2);
  let streamed = both_ways(
    |cx| list_len::<Single<u32>, u32, _, _>(&ids, &vec![10_u32, 20, 30], &crate::codec::Whole, cx),
    |out, cx| {
      write_list::<Single<u32>, u32, _, _>(
        &ids,
        &vec![10_u32, 20, 30],
        &crate::codec::Whole,
        out,
        cx,
      )
    },
  );
  let mut cx = DecodeCx::new(&context);
  let mut box_slot = crate::sheer::field::Filling::Empty;
  read_fields::<1, _, _>(
    &mut Reader::new(&streamed),
    &mut cx,
    |key| {
      list_form::<Single<u32>>(key)
        .filter(|_| key.tag() == 2)
        .map(|form| (Field0, form))
    },
    |_, record| record.list::<Single<Box<[u32]>>, Single<u32>, _, _>(&ids, &mut box_slot),
  )
  .unwrap();
  let box_val = crate::sheer::field::close_container::<Box<[u32]>, u32, _>(box_slot, 0, &mut cx)
    .unwrap()
    .unwrap();
  assert_eq!(box_val.as_ref(), &[10, 20, 30]);

  let mut cx = DecodeCx::new(&context);
  let mut rc_slot = crate::sheer::field::Filling::Empty;
  read_fields::<1, _, _>(
    &mut Reader::new(&streamed),
    &mut cx,
    |key| {
      list_form::<Single<u32>>(key)
        .filter(|_| key.tag() == 2)
        .map(|form| (Field0, form))
    },
    |_, record| record.list::<Single<Rc<[u32]>>, Single<u32>, _, _>(&ids, &mut rc_slot),
  )
  .unwrap();
  let rc_val = crate::sheer::field::close_container::<Rc<[u32]>, u32, _>(rc_slot, 0, &mut cx)
    .unwrap()
    .unwrap();
  assert_eq!(rc_val.as_ref(), &[10, 20, 30]);

  // `Keep` on both unique and shared `Rc<[R]>`.
  #[derive(Clone)]
  struct Track(bool);
  impl Keep<()> for Track {
    fn keep(&mut self, _: &(), _: &mut Budget) -> Result<(), crate::error::KeepError> {
      self.0 = true;
      Ok(())
    }
  }
  let mut budget = Budget::default();
  let mut unique = Rc::<[Track]>::from([Track(false)]);
  unique.keep(&(), &mut budget).unwrap();
  assert!(unique[0].0);
  let mut shared = Rc::<[Track]>::from([Track(false)]);
  let alias = Rc::clone(&shared);
  shared.keep(&(), &mut budget).unwrap();
  assert!(shared[0].0);
  assert!(!alias[0].0);
}

#[cfg(feature = "std")]
#[test]
fn hash_maps_and_hash_sets() {
  use core::hash::{BuildHasherDefault, Hasher};
  use std::collections::{HashMap, HashSet};

  use crate::{
    context::{DuplicateFieldPolicy, Flags},
    sheer::{
      Reader,
      field::{list_form, map_form, read_fields},
      stream::{StreamIds, list_len, map_len, write_list, write_map},
    },
    testing::both_ways,
  };

  #[derive(Default)]
  struct Fnv(u64);
  impl Hasher for Fnv {
    fn finish(&self) -> u64 {
      self.0
    }
    fn write(&mut self, bytes: &[u8]) {
      for &b in bytes {
        self.0 = self.0.wrapping_mul(0x100000001b3) ^ u64::from(b);
      }
    }
  }
  type CustomBuild = BuildHasherDefault<Fnv>;

  // Empty and single-entry hash containers have a unique wire encoding.
  same::<HashMap<String, u32>>(HashMap::new(), &[0x01, 0x00]);
  same(
    HashMap::from([(String::from("a"), 7_u32)]),
    &[0x07, 0x01, 1, b'a', 7, 0, 0, 0],
  );
  same::<HashSet<u32>>(HashSet::new(), &[0x01, 0x00]);
  same(HashSet::from([7_u32]), &[0x05, 0x01, 7, 0, 0, 0]);

  // Multi-entry hash containers: never compare serialized bytes, only decoded values.
  let map = HashMap::from([
    (String::from("a"), Some(1_u32)),
    (String::from("b"), None),
    (String::from("c"), Some(3)),
  ]);
  let encoded_map = written::<Single<HashMap<String, Option<u32>>>, _>(&map);
  assert_eq!(
    read::<Single<HashMap<String, Option<u32>>>, HashMap<String, Option<u32>>>(&encoded_map),
    Ok(map.clone())
  );
  let borrowed = borrow::<HashMap<String, Option<u32>>>(&encoded_map, 1 << 20).unwrap();
  let context = Context::default();
  let copied: HashMap<String, Option<u32>> = borrowed
    .to_owned_shape(&mut DecodeCx::new(&context))
    .unwrap();
  assert_eq!(copied, map);

  // Custom hasher `S` works for `HashMap` and `HashSet`.
  let mut custom_map: HashMap<u32, String, CustomBuild> = HashMap::with_hasher(Default::default());
  custom_map.insert(1, String::from("one"));
  custom_map.insert(2, String::from("two"));
  let raw = written::<Single<HashMap<u32, String, CustomBuild>>, _>(&custom_map);
  let back =
    read::<Single<HashMap<u32, String, CustomBuild>>, HashMap<u32, String, CustomBuild>>(&raw)
      .unwrap();
  assert_eq!(back, custom_map);

  let mut custom_set: HashSet<u32, CustomBuild> = HashSet::with_hasher(Default::default());
  custom_set.insert(10);
  custom_set.insert(20);
  let raw_set = written::<Single<HashSet<u32, CustomBuild>>, _>(&custom_set);
  let back_set =
    read::<Single<HashSet<u32, CustomBuild>>, HashSet<u32, CustomBuild>>(&raw_set).unwrap();
  assert_eq!(back_set, custom_set);

  // Duplicate keys/elements refused by default, allowed when flag is off.
  let dup_map = [0x0d, 0x02, 1, b'a', 1, b'a', 1, 0, 0, 0, 2, 0, 0, 0];
  assert_eq!(
    read::<Single<HashMap<String, u32>>, HashMap<String, u32>>(&dup_map),
    Err((DecodeErrorKind::DuplicateKey, 4))
  );
  let dup_set = [0x09, 0x02, 1, 0, 0, 0, 1, 0, 0, 0];
  assert_eq!(
    read::<Single<HashSet<u32>>, HashSet<u32>>(&dup_set),
    Err((DecodeErrorKind::DuplicateElement, 6))
  );
  let allow_dups = Context::default().with_common(
    Common::default()
      .without_flag(Flags::ERR_ON_DUPLICATED_MAP_KEYS | Flags::ERR_ON_DUPLICATED_KEYS),
  );
  let map_dup = <HashMap<String, u32> as Decode<'_, Sheer, Single<HashMap<String, u32>>>>::decode(
    &mut Reader::new(&dup_map),
    &mut DecodeCx::new(&allow_dups),
  )
  .unwrap();
  assert_eq!(map_dup, HashMap::from([(String::from("a"), 2)]));
  let set_dup = <HashSet<u32> as Decode<'_, Sheer, Single<HashSet<u32>>>>::decode(
    &mut Reader::new(&dup_set),
    &mut DecodeCx::new(&allow_dups),
  )
  .unwrap();
  assert_eq!(set_dup, HashSet::from([1]));

  // `merge` and streamed `Grow`.
  assert_eq!(
    merged(
      HashMap::from([(1_u32, 10_u32)]),
      &HashMap::from([(2, 20)]),
      1 << 20
    ),
    Ok(HashMap::from([(1, 10), (2, 20)]))
  );
  assert_eq!(
    merged(
      HashMap::from([(1_u32, 10_u32)]),
      &HashMap::from([(1, 20)]),
      1 << 20
    ),
    Err((DecodeErrorKind::DuplicateKey, 0))
  );
  assert_eq!(
    merged(HashSet::from([1_u32]), &HashSet::from([2]), 1 << 20),
    Ok(HashSet::from([1, 2]))
  );
  assert_eq!(
    merged(HashSet::from([1_u32]), &HashSet::from([1]), 1 << 20),
    Err((DecodeErrorKind::DuplicateElement, 0))
  );

  let map_ids = StreamIds::map(1);
  let streamed_map = both_ways(
    |cx| {
      map_len::<Single<u32>, Single<u32>, u32, u32, _, _>(
        &map_ids,
        &BTreeMap::from([(1_u32, 10_u32), (2, 20)]),
        &crate::codec::Whole,
        cx,
      )
    },
    |out, cx| {
      write_map::<Single<u32>, Single<u32>, u32, u32, _, _>(
        &map_ids,
        &BTreeMap::from([(1_u32, 10_u32), (2, 20)]),
        &crate::codec::Whole,
        out,
        cx,
      )
    },
  );
  let merging_ctx = Context::default()
    .with_common(Common::default().with_duplicates(DuplicateFieldPolicy::ProtobufMerge));
  let mut cx = DecodeCx::new(&merging_ctx);
  let mut hmap_slot = crate::sheer::field::Filling::Empty;
  read_fields::<1, _, _>(
    &mut Reader::new(&streamed_map),
    &mut cx,
    |key| {
      map_form(key)
        .filter(|_| key.tag() == 1)
        .map(|form| (Field0, form))
    },
    |_, record| {
      record.map::<Single<HashMap<u32, u32>>, Single<u32>, Single<u32>, _, _, _>(
        &map_ids,
        &mut hmap_slot,
      )
    },
  )
  .unwrap();
  let hmap =
    crate::sheer::field::close_container::<HashMap<u32, u32>, (u32, u32), _>(hmap_slot, 0, &mut cx)
      .unwrap()
      .unwrap();
  assert_eq!(hmap, HashMap::from([(1, 10), (2, 20)]));

  let set_ids = StreamIds::list::<Single<u32>>(3);
  let streamed_set = both_ways(
    |cx| list_len::<Single<u32>, u32, _, _>(&set_ids, &vec![4_u32, 5], &crate::codec::Whole, cx),
    |out, cx| {
      write_list::<Single<u32>, u32, _, _>(&set_ids, &vec![4_u32, 5], &crate::codec::Whole, out, cx)
    },
  );
  let mut cx = DecodeCx::new(&merging_ctx);
  let mut hset_slot = crate::sheer::field::Filling::Empty;
  read_fields::<1, _, _>(
    &mut Reader::new(&streamed_set),
    &mut cx,
    |key| {
      list_form::<Single<u32>>(key)
        .filter(|_| key.tag() == 3)
        .map(|form| (Field0, form))
    },
    |_, record| record.list::<Single<HashSet<u32>>, Single<u32>, _, _>(&set_ids, &mut hset_slot),
  )
  .unwrap();
  let hset = crate::sheer::field::close_container::<HashSet<u32>, u32, _>(hset_slot, 0, &mut cx)
    .unwrap()
    .unwrap();
  assert_eq!(hset, HashSet::from([4, 5]));
}

#[cfg(feature = "arrayvec_0_7")]
#[test]
fn arrayvec_containers() {
  use arrayvec_0_7::ArrayVec;

  use crate::{
    marker::BytesMarker,
    sheer::{
      Reader,
      field::{list_form, read_fields},
      stream::{StreamIds, list_len, write_list},
    },
    testing::both_ways,
  };

  let mut av = ArrayVec::<u32, 3>::new();
  same(av.clone(), &[0x01, 0x00]);
  av.push(1);
  av.push(2);
  same(av.clone(), &[0x09, 0x02, 1, 0, 0, 0, 2, 0, 0, 0]);
  let mut opt_av = ArrayVec::<Option<u32>, 3>::new();
  opt_av.push(Some(7));
  opt_av.push(None);
  same(opt_av, &[0x0a, 0x05, 0x01, 7, 0, 0, 0, 0, 0, 0, 0]);

  let four = [0x11, 0x04, 1, 0, 0, 0, 2, 0, 0, 0, 3, 0, 0, 0, 4, 0, 0, 0];
  assert_eq!(
    read::<Single<ArrayVec<u32, 3>>, ArrayVec<u32, 3>>(&four),
    Err((DecodeErrorKind::CapacityExceeded, 1))
  );
  // Merge within capacity succeeds; over capacity fails with `CapacityExceeded`.
  let mut one = ArrayVec::<u32, 3>::new();
  one.push(3);
  let mut expected = av.clone();
  expected.push(3);
  assert_eq!(merged(av.clone(), &one, 1 << 20), Ok(expected));
  assert_eq!(
    merged(av.clone(), &av, 1 << 20),
    Err((DecodeErrorKind::CapacityExceeded, 1))
  );

  // `BytesMarker`.
  let mut bytes_av = ArrayVec::<u8, 3>::new();
  bytes_av.try_extend_from_slice(&[0xaa, 0xbb]).unwrap();
  assert_eq!(written::<BytesMarker, _>(&bytes_av), [0x02, 0xaa, 0xbb]);
  assert_eq!(
    read::<BytesMarker, ArrayVec<u8, 3>>(&[0x02, 0xaa, 0xbb]),
    Ok(bytes_av)
  );
  assert_eq!(
    read::<BytesMarker, ArrayVec<u8, 3>>(&[0x04, 1, 2, 3, 4]),
    Err((DecodeErrorKind::CapacityExceeded, 0))
  );

  // Streamed `Grow`: 3 items fit, 4th exceeds capacity.
  let ids = StreamIds::list::<Single<u32>>(4);
  let streamed4 = both_ways(
    |cx| list_len::<Single<u32>, u32, _, _>(&ids, &vec![1_u32, 2, 3, 4], &crate::codec::Whole, cx),
    |out, cx| {
      write_list::<Single<u32>, u32, _, _>(
        &ids,
        &vec![1_u32, 2, 3, 4],
        &crate::codec::Whole,
        out,
        cx,
      )
    },
  );
  let context = Context::default();
  let mut slot = crate::sheer::field::Filling::<ArrayVec<u32, 3>, ArrayVec<u32, 3>>::Empty;
  let err = read_fields::<1, _, _>(
    &mut Reader::new(&streamed4),
    &mut DecodeCx::new(&context),
    |key| {
      list_form::<Single<u32>>(key)
        .filter(|_| key.tag() == 4)
        .map(|form| (Field0, form))
    },
    |_, record| record.list::<Single<ArrayVec<u32, 3>>, Single<u32>, _, _>(&ids, &mut slot),
  )
  .unwrap_err();
  assert_eq!(err.kind(), DecodeErrorKind::CapacityExceeded);
}

#[cfg(feature = "smallvec_1")]
#[test]
fn smallvec_containers() {
  use smallvec_1::SmallVec;

  use crate::{
    marker::BytesMarker,
    sheer::{
      Reader,
      field::{list_form, read_fields},
      stream::{StreamIds, list_len, write_list},
    },
    testing::both_ways,
  };

  // Inline (`len <= 2`) and spilled (`len > 2`) in all four shapes.
  same(
    SmallVec::<[u32; 2]>::from_slice(&[1, 2]),
    &[0x09, 0x02, 1, 0, 0, 0, 2, 0, 0, 0],
  );
  same(
    SmallVec::<[u32; 2]>::from_slice(&[1, 2, 3]),
    &[0x0d, 0x03, 1, 0, 0, 0, 2, 0, 0, 0, 3, 0, 0, 0],
  );
  same(
    SmallVec::<[Option<u32>; 2]>::from_slice(&[Some(7), None]),
    &[0x0a, 0x05, 0x01, 7, 0, 0, 0, 0, 0, 0, 0],
  );

  // `merge` spilling from inline to heap.
  assert_eq!(
    merged(
      SmallVec::<[u32; 2]>::from_slice(&[1, 2]),
      &SmallVec::<[u32; 2]>::from_slice(&[3, 4]),
      1 << 20,
    ),
    Ok(SmallVec::<[u32; 2]>::from_slice(&[1, 2, 3, 4]))
  );

  // `BytesMarker` inline and spilled.
  assert_eq!(
    read::<BytesMarker, SmallVec<[u8; 2]>>(&[0x02, 0xaa, 0xbb])
      .unwrap()
      .as_slice(),
    &[0xaa, 0xbb]
  );
  assert_eq!(
    read::<BytesMarker, SmallVec<[u8; 2]>>(&[0x04, 1, 2, 3, 4])
      .unwrap()
      .as_slice(),
    &[1, 2, 3, 4]
  );
  assert_eq!(
    read_within::<BytesMarker, SmallVec<[u8; 2]>>(&[0x02, 0xaa, 0xbb], 0)
      .unwrap()
      .as_slice(),
    &[0xaa, 0xbb]
  );
  assert_eq!(
    read_within::<BytesMarker, SmallVec<[u8; 2]>>(&[0x04, 1, 2, 3, 4], 3),
    Err((DecodeErrorKind::MemoryLimit, 0))
  );

  // Streamed `Grow` transitioning from inline across spill boundary.
  let ids = StreamIds::list::<Single<u32>>(5);
  let streamed = both_ways(
    |cx| {
      list_len::<Single<u32>, u32, _, _>(&ids, &vec![1_u32, 2, 3, 4, 5], &crate::codec::Whole, cx)
    },
    |out, cx| {
      write_list::<Single<u32>, u32, _, _>(
        &ids,
        &vec![1_u32, 2, 3, 4, 5],
        &crate::codec::Whole,
        out,
        cx,
      )
    },
  );
  let context = Context::default();
  let mut cx = DecodeCx::new(&context);
  let mut slot = crate::sheer::field::Filling::Empty;
  read_fields::<1, _, _>(
    &mut Reader::new(&streamed),
    &mut cx,
    |key| {
      list_form::<Single<u32>>(key)
        .filter(|_| key.tag() == 5)
        .map(|form| (Field0, form))
    },
    |_, record| record.list::<Single<SmallVec<[u32; 2]>>, Single<u32>, _, _>(&ids, &mut slot),
  )
  .unwrap();
  let sv = crate::sheer::field::close_container::<SmallVec<[u32; 2]>, u32, _>(slot, 0, &mut cx)
    .unwrap()
    .unwrap();
  assert_eq!(sv.as_slice(), &[1, 2, 3, 4, 5]);
}

#[cfg(feature = "indexmap_2")]
#[test]
fn indexmap_and_indexset() {
  use core::hash::{BuildHasherDefault, Hasher};

  use indexmap_2::{IndexMap, IndexSet};

  #[derive(Default)]
  struct Fnv(u64);
  impl Hasher for Fnv {
    fn finish(&self) -> u64 {
      self.0
    }
    fn write(&mut self, bytes: &[u8]) {
      for &b in bytes {
        self.0 = self.0.wrapping_mul(0x100000001b3) ^ u64::from(b);
      }
    }
  }
  type CustomBuild = BuildHasherDefault<Fnv>;

  // Insertion order is preserved verbatim on the wire (unlike sorted `BTreeMap`/`BTreeSet`).
  let mut map: IndexMap<u32, Option<u32>, CustomBuild> = IndexMap::with_hasher(Default::default());
  map.insert(2, Some(20));
  map.insert(1, None);
  same(
    map,
    &[
      0x12, 0x05, 2, 0, 0, 0, 1, 0, 0, 0, 0x01, 20, 0, 0, 0, 0, 0, 0, 0,
    ],
  );

  let mut set: IndexSet<u32, CustomBuild> = IndexSet::with_hasher(Default::default());
  set.insert(3);
  set.insert(1);
  same(set, &[0x09, 0x02, 3, 0, 0, 0, 1, 0, 0, 0]);

  // Duplicates refused by default.
  let dup_map = [0x0d, 0x02, 1, b'a', 1, b'a', 1, 0, 0, 0, 2, 0, 0, 0];
  assert_eq!(
    read::<Single<IndexMap<String, u32, CustomBuild>>, IndexMap<String, u32, CustomBuild>>(
      &dup_map
    ),
    Err((DecodeErrorKind::DuplicateKey, 4))
  );
  let dup_set = [0x09, 0x02, 1, 0, 0, 0, 1, 0, 0, 0];
  assert_eq!(
    read::<Single<IndexSet<u32, CustomBuild>>, IndexSet<u32, CustomBuild>>(&dup_set),
    Err((DecodeErrorKind::DuplicateElement, 6))
  );

  // Merge preserves insertion order of `first` followed by `second`.
  let mut a: IndexMap<u32, u32, CustomBuild> = IndexMap::with_hasher(Default::default());
  a.insert(2, 20);
  let mut b: IndexMap<u32, u32, CustomBuild> = IndexMap::with_hasher(Default::default());
  b.insert(1, 10);
  let joined = merged(a, &b, 1 << 20).unwrap();
  let entries: Vec<(u32, u32)> = joined.into_iter().collect();
  assert_eq!(entries, [(2, 20), (1, 10)]);
}

#[cfg(all(feature = "triomphe_0_1", target_has_atomic = "ptr"))]
#[test]
fn triomphe_arcs() {
  use triomphe_0_1::Arc as TriompheArc;

  use crate::marker::BytesMarker;

  same(TriompheArc::new(300_u32), &[0xac, 0x02]);
  same(TriompheArc::new(Some(7_u32)), &[7]);
  same(TriompheArc::<str>::from("é"), &[0x02, 0xc3, 0xa9]);
  same(
    TriompheArc::<[u32]>::from(vec![1_u32, 2]),
    &[0x09, 0x02, 1, 0, 0, 0, 2, 0, 0, 0],
  );
  same(
    TriompheArc::<[Option<u32>]>::from(vec![Some(7), None]),
    &[0x0a, 0x05, 0x01, 7, 0, 0, 0, 0, 0, 0, 0],
  );

  // `BytesMarker` on `triomphe::Arc<[u8]>`.
  let octets = [0x03, 0xde, 0xad, 0xbe];
  let arc_bytes = TriompheArc::<[u8]>::from(&[0xde_u8, 0xad, 0xbe][..]);
  assert_eq!(written::<BytesMarker, _>(&arc_bytes), octets);
  assert_eq!(
    read::<BytesMarker, TriompheArc<[u8]>>(&octets)
      .unwrap()
      .as_ref(),
    &[0xde, 0xad, 0xbe]
  );

  // `merge` on `triomphe::Arc<[u32]>`.
  assert_eq!(
    merged(
      TriompheArc::<[u32]>::from(vec![1_u32]),
      &TriompheArc::<[u32]>::from(vec![2, 3]),
      1 << 20,
    ),
    Ok(TriompheArc::<[u32]>::from(vec![1_u32, 2, 3]))
  );

  // Single counter cost (not two!).
  costs(TriompheArc::new(7_u8), 1, size_of::<(usize, u8)>());
}

#[test]
fn slice_stream_and_joins_charge_whole_room() {
  use crate::{
    codec::{Grow, Whole},
    context::DuplicateFieldPolicy,
    sheer::{
      Reader,
      field::{Head, list_form, read_fields},
      stream::{StreamIds, list_len, write_list},
    },
    testing::both_ways,
  };

  type U32List = Single<Vec<u32>>;
  let ids = StreamIds::list::<Single<u32>>(2);
  let head = Head::field::<U32List>(2);

  let whole_4 = bytes(&vec![1_u32, 2, 3, 4]);
  let stream_4 = both_ways(
    |cx| list_len::<Single<u32>, u32, _, _>(&ids, &vec![10_u32, 20, 30, 40], &Whole, cx),
    |out, cx| {
      write_list::<Single<u32>, u32, _, _>(&ids, &vec![10_u32, 20, 30, 40], &Whole, out, cx)
    },
  );
  let mut joined_3 = Vec::new();
  for chunk in [[1_u32, 2], [3, 4], [5, 6]] {
    joined_3.extend_from_slice(head.as_bytes());
    joined_3.extend_from_slice(&bytes(&chunk.to_vec()));
  }
  let chunk_1 = bytes(&vec![1_u32, 2]);
  let chunk_2 = bytes(&vec![3_u32, 4]);

  let with_limit = |limit: usize| -> Context {
    Context::default().with_common(
      Common::default()
        .with_limits(Limits::DEFAULT.with_element_memory(limit))
        .with_duplicates(DuplicateFieldPolicy::ProtobufMerge),
    )
  };

  struct CountedWires<'a> {
    ids: &'a StreamIds,
    whole_4: &'a [u8],
    stream_4: &'a [u8],
    joined_3: &'a [u8],
    chunk_1: &'a [u8],
    chunk_2: &'a [u8],
  }

  fn check_counted<C>(
    slice_cost: fn(usize) -> usize,
    build_cost: fn(usize) -> usize,
    wires: &CountedWires<'_>,
    with_limit: &impl Fn(usize) -> Context,
  ) where
    C: for<'de> Decode<'de, Sheer, U32List> + for<'a> Grow<'a, Sheer, u32> + AsRef<[u32]> + Debug,
  {
    let CountedWires {
      ids,
      whole_4,
      stream_4,
      joined_3,
      chunk_1,
      chunk_2,
    } = *wires;
    // Whole packed list unchanged.
    let whole_cost = build_cost(4);
    assert_eq!(
      read_within::<U32List, C>(whole_4, whole_cost)
        .unwrap()
        .as_ref(),
      &[1, 2, 3, 4]
    );
    assert_eq!(
      read_within::<U32List, C>(whole_4, whole_cost - 1)
        .unwrap_err()
        .0,
      DecodeErrorKind::MemoryLimit
    );

    // Streamed `Grow`: grows in a `Vec` (capacity 4) and pays the shared slice block once at close.
    let stream_cost = build_cost(4);
    let run_stream = |limit: usize| -> Result<Option<C>, DecodeErrorKind> {
      let context = with_limit(limit);
      let mut cx = DecodeCx::new(&context);
      let mut slot = crate::sheer::field::Filling::Empty;
      read_fields::<1, _, _>(
        &mut Reader::new(stream_4),
        &mut cx,
        |key| {
          list_form::<Single<u32>>(key)
            .filter(|_| key.tag() == 2)
            .map(|form| (Field0, form))
        },
        |_, record| record.list::<U32List, Single<u32>, _, _>(ids, &mut slot),
      )
      .map_err(|e| e.kind())?;
      crate::sheer::field::close_container::<C, u32, _>(slot, 0, &mut cx).map_err(|e| e.kind())
    };
    assert_eq!(
      run_stream(stream_cost).unwrap().unwrap().as_ref(),
      &[10, 20, 30, 40]
    );
    assert_eq!(
      run_stream(stream_cost - 1).unwrap_err(),
      DecodeErrorKind::MemoryLimit
    );

    // Run of `Grow::join` (3 packed chunks of 2 elements):
    // 3 packed decodes (`3 * build_cost(2)`) + `resume` of chunk 1 (`2 * 4`) +
    // `join` chunk 2 (4 -> cap 6, +4 * 4 = 16) + `join` chunk 3 (cap 6 already fits) +
    // `close` (`slice_cost(6)`).
    let join_cost = 3 * build_cost(2) + 6 * size_of::<u32>() + slice_cost(6);
    let run_join = |limit: usize| -> Result<Option<C>, DecodeErrorKind> {
      let context = with_limit(limit);
      let mut cx = DecodeCx::new(&context);
      let mut slot = crate::sheer::field::Filling::Empty;
      read_fields::<1, _, _>(
        &mut Reader::new(joined_3),
        &mut cx,
        |key| {
          list_form::<Single<u32>>(key)
            .filter(|_| key.tag() == 2)
            .map(|form| (Field0, form))
        },
        |_, record| record.list::<U32List, Single<u32>, _, _>(ids, &mut slot),
      )
      .map_err(|e| e.kind())?;
      crate::sheer::field::close_container::<C, u32, _>(slot, 0, &mut cx).map_err(|e| e.kind())
    };
    assert_eq!(
      run_join(join_cost).unwrap().unwrap().as_ref(),
      &[1, 2, 3, 4, 5, 6]
    );
    assert_eq!(
      run_join(join_cost - 1).unwrap_err(),
      DecodeErrorKind::MemoryLimit
    );

    // `Decode::merge`: initial decode + `more: Vec<u32>` + whole new build room.
    let merge_cost = build_cost(2) + 2 * size_of::<u32>() + build_cost(4);
    let run_merge = |limit: usize| -> Result<C, DecodeErrorKind> {
      let context = with_limit(limit);
      let mut cx = DecodeCx::new(&context);
      let first = C::decode(&mut Reader::new(chunk_1), &mut cx).map_err(|e| e.kind())?;
      C::merge(first, &mut Reader::new(chunk_2), &mut cx).map_err(|e| e.kind())
    };
    assert_eq!(run_merge(merge_cost).unwrap().as_ref(), &[1, 2, 3, 4]);
    assert_eq!(
      run_merge(merge_cost - 1).unwrap_err(),
      DecodeErrorKind::MemoryLimit
    );
  }

  let wires = CountedWires {
    ids: &ids,
    whole_4: &whole_4,
    stream_4: &stream_4,
    joined_3: &joined_3,
    chunk_1: &chunk_1,
    chunk_2: &chunk_2,
  };
  let std_slice =
    |k: usize| -> usize { crate::limits::header_and_items::<[usize; 2], u32>(k, 0).unwrap() };
  let std_cost = |k: usize| -> usize {
    k * size_of::<u32>() + crate::limits::header_and_items::<[usize; 2], u32>(k, 0).unwrap()
  };
  check_counted::<Rc<[u32]>>(std_slice, std_cost, &wires, &with_limit);
  #[cfg(target_has_atomic = "ptr")]
  check_counted::<Arc<[u32]>>(std_slice, std_cost, &wires, &with_limit);
  #[cfg(all(feature = "triomphe_0_1", target_has_atomic = "ptr"))]
  {
    let triomphe_slice =
      |k: usize| -> usize { crate::limits::header_and_items::<usize, u32>(k, 0).unwrap() };
    let triomphe_cost = |k: usize| -> usize {
      k * size_of::<u32>() + crate::limits::header_and_items::<usize, u32>(k, 0).unwrap()
    };
    check_counted::<triomphe_0_1::Arc<[u32]>>(triomphe_slice, triomphe_cost, &wires, &with_limit);
  }
}

#[cfg(feature = "bytes_1")]
#[test]
fn bytes_crate_stream_and_joins_charge_whole_room() {
  use bytes_1::Bytes;

  use crate::{
    codec::Whole,
    context::DuplicateFieldPolicy,
    marker::ListMarker,
    sheer::{
      Reader,
      field::{Head, list_form, read_fields},
      stream::{StreamIds, list_len, write_list},
    },
    testing::both_ways,
  };

  type U8List = ListMarker<<u8 as Encodable<Sheer>>::Element>;
  let ids = StreamIds::list::<Single<u8>>(2);
  let head = Head::field::<U8List>(2);
  let with_limit = |limit: usize| -> Context {
    Context::default().with_common(
      Common::default()
        .with_limits(Limits::DEFAULT.with_element_memory(limit))
        .with_duplicates(DuplicateFieldPolicy::ProtobufMerge),
    )
  };

  // Packed whole list unchanged (4 bytes).
  let whole_4 = written::<U8List, Vec<u8>>(&vec![1, 2, 3, 4]);
  assert_eq!(
    read_within::<U8List, Bytes>(&whole_4, 4).unwrap().as_ref(),
    &[1, 2, 3, 4]
  );
  assert_eq!(
    read_within::<U8List, Bytes>(&whole_4, 3).unwrap_err().0,
    DecodeErrorKind::MemoryLimit
  );

  // Streamed `Grow`: grows in `Vec<u8>` (4 -> 8 -> exact shrink 5 at close = 8 + 5 = 13 bytes;
  // under tight limit 5 the Vec caps at 5 so len == capacity and close copies nothing).
  let stream_5 = both_ways(
    |cx| list_len::<Single<u8>, u8, _, _>(&ids, &vec![10_u8, 20, 30, 40, 50], &Whole, cx),
    |out, cx| {
      write_list::<Single<u8>, u8, _, _>(&ids, &vec![10_u8, 20, 30, 40, 50], &Whole, out, cx)
    },
  );
  let run_stream = |limit: usize| -> Result<Option<Bytes>, DecodeErrorKind> {
    let context = with_limit(limit);
    let mut cx = DecodeCx::new(&context);
    let mut slot = crate::sheer::field::Filling::Empty;
    read_fields::<1, _, _>(
      &mut Reader::new(&stream_5),
      &mut cx,
      |key| {
        list_form::<Single<u8>>(key)
          .filter(|_| key.tag() == 2)
          .map(|form| (Field0, form))
      },
      |_, record| record.list::<U8List, Single<u8>, _, _>(&ids, &mut slot),
    )
    .map_err(|e| e.kind())?;
    crate::sheer::field::close_container::<Bytes, u8, _>(slot, 0, &mut cx).map_err(|e| e.kind())
  };
  assert_eq!(
    run_stream(5).unwrap().unwrap().as_ref(),
    &[10, 20, 30, 40, 50]
  );
  assert_eq!(run_stream(4).unwrap_err(), DecodeErrorKind::MemoryLimit);

  // Run of `Grow::join`: [1, 2] + [3, 4] + [5, 6]:
  // 3 packed decodes (2 + 2 + 2 = 6) + resume chunk 1 (2) + join chunk 2 (4 -> cap 6, +4 = 6) +
  // join chunk 3 (fits cap 6) + close (len == cap == 6, 0) = 12 bytes.
  let mut joined_3 = Vec::new();
  for chunk in [[1_u8, 2], [3, 4], [5, 6]] {
    joined_3.extend_from_slice(head.as_bytes());
    joined_3.extend_from_slice(&written::<U8List, Vec<u8>>(&chunk.to_vec()));
  }
  let run_join = |limit: usize| -> Result<Option<Bytes>, DecodeErrorKind> {
    let context = with_limit(limit);
    let mut cx = DecodeCx::new(&context);
    let mut slot = crate::sheer::field::Filling::Empty;
    read_fields::<1, _, _>(
      &mut Reader::new(&joined_3),
      &mut cx,
      |key| {
        list_form::<Single<u8>>(key)
          .filter(|_| key.tag() == 2)
          .map(|form| (Field0, form))
      },
      |_, record| record.list::<U8List, Single<u8>, _, _>(&ids, &mut slot),
    )
    .map_err(|e| e.kind())?;
    crate::sheer::field::close_container::<Bytes, u8, _>(slot, 0, &mut cx).map_err(|e| e.kind())
  };
  assert_eq!(run_join(12).unwrap().unwrap().as_ref(), &[1, 2, 3, 4, 5, 6]);
  assert_eq!(run_join(11).unwrap_err(), DecodeErrorKind::MemoryLimit);

  // `Decode::merge`: 2 + 2 + 4 = 8 bytes.
  let c1 = written::<U8List, Vec<u8>>(&vec![1, 2]);
  let c2 = written::<U8List, Vec<u8>>(&vec![3, 4]);
  let run_merge = |limit: usize| -> Result<Bytes, DecodeErrorKind> {
    let context = with_limit(limit);
    let mut cx = DecodeCx::new(&context);
    let first = <Bytes as Decode<'_, Sheer, U8List>>::decode(&mut Reader::new(&c1), &mut cx)
      .map_err(|e| e.kind())?;
    <Bytes as Decode<'_, Sheer, U8List>>::merge(first, &mut Reader::new(&c2), &mut cx)
      .map_err(|e| e.kind())
  };
  assert_eq!(run_merge(8).unwrap().as_ref(), &[1, 2, 3, 4]);
  assert_eq!(run_merge(7).unwrap_err(), DecodeErrorKind::MemoryLimit);
}

#[cfg(feature = "indexmap_2")]
#[test]
fn indexmap_repeated_merges_grow_geometrically() {
  use core::hash::{BuildHasherDefault, Hasher};

  use indexmap_2::{IndexMap, IndexSet};

  use crate::sheer::Reader;

  #[derive(Default)]
  struct CustomHasher(u64);
  impl Hasher for CustomHasher {
    fn finish(&self) -> u64 {
      self.0
    }
    fn write(&mut self, bytes: &[u8]) {
      for &b in bytes {
        self.0 = self.0.wrapping_mul(31).wrapping_add(u64::from(b));
      }
    }
  }
  type CustomBuild = BuildHasherDefault<CustomHasher>;

  let context = Context::default();
  let mut cx = DecodeCx::new(&context);

  let mut first_map: IndexMap<u32, u32, CustomBuild> = IndexMap::with_hasher(Default::default());
  first_map.insert(0, 0);
  let mut map = <IndexMap<u32, u32, CustomBuild> as Decode<
    '_,
    Sheer,
    Single<IndexMap<u32, u32, CustomBuild>>,
  >>::decode(&mut Reader::new(&bytes(&first_map)), &mut cx)
  .unwrap();
  for k in 1_u32..20 {
    let mut next: IndexMap<u32, u32, CustomBuild> = IndexMap::with_hasher(Default::default());
    next.insert(k, k * 10);
    map = <IndexMap<u32, u32, CustomBuild> as Decode<
      '_,
      Sheer,
      Single<IndexMap<u32, u32, CustomBuild>>,
    >>::merge(map, &mut Reader::new(&bytes(&next)), &mut cx)
    .unwrap();
  }
  assert_eq!(map.len(), 20);
  assert!(map.capacity() >= 28);

  let mut first_set: IndexSet<u32, CustomBuild> = IndexSet::with_hasher(Default::default());
  first_set.insert(0);
  let mut set = <IndexSet<u32, CustomBuild> as Decode<
    '_,
    Sheer,
    Single<IndexSet<u32, CustomBuild>>,
  >>::decode(&mut Reader::new(&bytes(&first_set)), &mut cx)
  .unwrap();
  for k in 1_u32..20 {
    let mut next: IndexSet<u32, CustomBuild> = IndexSet::with_hasher(Default::default());
    next.insert(k);
    set =
      <IndexSet<u32, CustomBuild> as Decode<'_, Sheer, Single<IndexSet<u32, CustomBuild>>>>::merge(
        set,
        &mut Reader::new(&bytes(&next)),
        &mut cx,
      )
      .unwrap();
  }
  assert_eq!(set.len(), 20);
  assert!(set.capacity() >= 28);
}

#[derive(Clone, Copy)]
enum TestField {
  F0,
  F1,
  F2,
}

impl From<TestField> for u32 {
  fn from(f: TestField) -> u32 {
    match f {
      TestField::F0 => 0,
      TestField::F1 => 1,
      TestField::F2 => 2,
    }
  }
}

impl crate::selector::Place for TestField {
  const PLACES: u32 = 3;
}

#[test]
fn streamed_array_exact_length_interleaved_and_policies() {
  use crate::{
    codec::Whole,
    context::DuplicateFieldPolicy::{self, LastWins, ProtobufMerge, Refuse},
    sheer::{
      Reader,
      field::{At, Filling, Head, close_container, leaf_form, list_form, read_fields},
      stream::{StreamIds, list_len, write_list},
    },
    testing::both_ways,
  };

  type U32Single = Single<u32>;
  type Arr3 = Single<[u32; 3]>;
  type Arr0 = Single<[u32; 0]>;

  let ids = StreamIds::list::<U32Single>(2);
  let head_arr3 = Head::field::<Arr3>(2);
  let head_tag1 = Head::field::<U32Single>(1);

  let encode_stream = |items: &[u32]| -> Vec<u8> {
    let list = items.to_vec();
    both_ways(
      |cx| list_len::<U32Single, u32, _, _>(&ids, &list, &Whole, cx),
      |out, cx| write_list::<U32Single, u32, _, _>(&ids, &list, &Whole, out, cx),
    )
  };
  let encode_packed = |items: &[u32]| -> Vec<u8> {
    let mut out = head_arr3.as_bytes().to_vec();
    out.extend_from_slice(&bytes(&items.to_vec()));
    out
  };

  type ArrDecoded = (Option<u32>, Option<[u32; 3]>);
  let decode_arr = |wire: &[u8],
                    policy: DuplicateFieldPolicy,
                    start_at: usize|
   -> Result<ArrDecoded, (DecodeErrorKind, usize)> {
    let ctx = Context::default().with_common(Common::default().with_duplicates(policy));
    let mut cx = DecodeCx::new(&ctx);
    let mut other = None::<u32>;
    let mut slot = Filling::Empty;
    let mut reader = Reader::new(wire);
    // Advance past a leading prefix so `start_at` tests non-zero message offsets.
    for _ in 0..start_at {
      let _ = reader.array::<1>().unwrap();
    }
    read_fields::<1, _, _>(
      &mut reader,
      &mut cx,
      |key| match key.tag() {
        1 => leaf_form::<U32Single>(key).map(|form| (TestField::F0, form)),
        2 => list_form::<U32Single>(key).map(|form| (TestField::F1, form)),
        _ => None,
      },
      |field, record| match field {
        TestField::F0 => record.value::<U32Single, _>(&mut other),
        TestField::F1 => record.list::<Arr3, U32Single, _, _>(&ids, &mut slot),
        TestField::F2 => unreachable!(),
      },
    )
    .map_err(|e| (e.kind(), e.offset()))?;
    let arr = close_container::<[u32; 3], u32, _>(slot, start_at, &mut cx)
      .map_err(|e| (e.kind(), e.offset()))?;
    Ok((other, arr))
  };

  let fewer = DecodeErrorKind::Rejected(Rejected::new("fewer elements than the array holds"));

  // Stream of 2 elements after a preceding field -> `Rejected` at the first element's offset.
  let mut prefixed_2 = vec![0_u8; 3];
  prefixed_2.extend_from_slice(head_tag1.as_bytes());
  prefixed_2.push(7);
  let first_elem_at = prefixed_2.len();
  prefixed_2.extend_from_slice(&encode_stream(&[10, 20]));
  assert_eq!(
    decode_arr(&prefixed_2, Refuse, 3),
    Err((fewer, first_elem_at))
  );

  // Stream of 3 elements -> `Ok([10, 20, 30])`.
  assert_eq!(
    decode_arr(&encode_stream(&[10, 20, 30]), Refuse, 0),
    Ok((None, Some([10, 20, 30])))
  );

  // Stream of 4 elements -> `CapacityExceeded` at the 4th element's offset.
  let stream_3 = encode_stream(&[10, 20, 30]);
  let mut stream_4 = stream_3.clone();
  stream_4.extend_from_slice(&encode_stream(&[40]));
  assert_eq!(
    decode_arr(&stream_4, Refuse, 0),
    Err((DecodeErrorKind::CapacityExceeded, stream_3.len()))
  );

  // 3 elements with another field interleaved between them.
  let mut interleaved = encode_stream(&[10]);
  interleaved.extend_from_slice(head_tag1.as_bytes());
  interleaved.push(99);
  interleaved.extend_from_slice(&encode_stream(&[20, 30]));
  assert_eq!(
    decode_arr(&interleaved, Refuse, 0),
    Ok((Some(99), Some([10, 20, 30])))
  );

  // `[u32; 0]` streamed 1 element -> `CapacityExceeded` at `begin` (offset 0).
  {
    let one_elem = encode_stream(&[1]);
    let ctx = Context::default();
    let mut cx = DecodeCx::new(&ctx);
    let mut slot: Filling<[u32; 0], _> = Filling::Empty;
    let err = read_fields::<1, _, _>(
      &mut Reader::new(&one_elem),
      &mut cx,
      |key| {
        list_form::<U32Single>(key)
          .filter(|_| key.tag() == 2)
          .map(|form| (At::<0>, form))
      },
      |_, record| record.list::<Arr0, U32Single, _, _>(&ids, &mut slot),
    )
    .unwrap_err();
    assert_eq!(
      (err.kind(), err.offset()),
      (DecodeErrorKind::CapacityExceeded, 0)
    );
  }

  // Short packed record (2 elements) followed by a 3rd streamed element is refused immediately at
  // the packed record under every policy and is never completed by later records.
  let mut short_then_elem = encode_packed(&[1, 2]);
  short_then_elem.extend_from_slice(&encode_stream(&[3]));
  for policy in [Refuse, LastWins, ProtobufMerge] {
    assert_eq!(
      decode_arr(&short_then_elem, policy, 0),
      Err((fewer, head_arr3.as_bytes().len() + 1))
    );
  }

  // Two empty packed records for `[u32; 0]` and `[u8; 0]` (`0b 01 00 0b 01 00`) succeed under
  // `ProtobufMerge`.
  {
    let empty_packed = encode_packed(&[]);
    let mut two_empty = empty_packed.clone();
    two_empty.extend_from_slice(&empty_packed);
    let ctx = Context::default().with_common(Common::default().with_duplicates(ProtobufMerge));
    let mut cx = DecodeCx::new(&ctx);
    let mut slot: Filling<[u32; 0], _> = Filling::Empty;
    read_fields::<1, _, _>(
      &mut Reader::new(&two_empty),
      &mut cx,
      |key| {
        list_form::<U32Single>(key)
          .filter(|_| key.tag() == 2)
          .map(|form| (At::<0>, form))
      },
      |_, record| record.list::<Arr0, U32Single, _, _>(&ids, &mut slot),
    )
    .unwrap();
    assert_eq!(
      close_container::<[u32; 0], u32, _>(slot, 0, &mut cx),
      Ok(Some([]))
    );

    type U8Single = Single<u8>;
    type ArrU8Zero = Single<[u8; 0]>;
    let u8_ids = StreamIds::list::<U8Single>(1);
    let two_empty_u8 = [0x0b, 0x01, 0x00, 0x0b, 0x01, 0x00];
    let mut cx = DecodeCx::new(&ctx);
    let mut slot: Filling<[u8; 0], _> = Filling::Empty;
    read_fields::<1, _, _>(
      &mut Reader::new(&two_empty_u8),
      &mut cx,
      |key| {
        list_form::<U8Single>(key)
          .filter(|_| key.tag() == 1)
          .map(|form| (At::<0>, form))
      },
      |_, record| record.list::<ArrU8Zero, U8Single, _, _>(&u8_ids, &mut slot),
    )
    .unwrap();
    assert_eq!(
      close_container::<[u8; 0], u8, _>(slot, 0, &mut cx),
      Ok(Some([]))
    );
  }

  // Whole packed `[1, 2, 3]` followed by an element `4`:
  // - `Refuse` -> `MixedDelivery`
  // - `ProtobufMerge` -> `CapacityExceeded` at the element
  // - `LastWins` -> starts again and is `Rejected` at close unless 3 elements arrive.
  let whole_3 = encode_packed(&[1, 2, 3]);
  let mut whole_then_1 = whole_3.clone();
  whole_then_1.extend_from_slice(&encode_stream(&[4]));
  assert_eq!(
    decode_arr(&whole_then_1, Refuse, 0),
    Err((DecodeErrorKind::MixedDelivery, whole_3.len()))
  );
  assert_eq!(
    decode_arr(&whole_then_1, ProtobufMerge, 0),
    Err((DecodeErrorKind::CapacityExceeded, whole_3.len()))
  );
  assert_eq!(
    decode_arr(&whole_then_1, LastWins, 0),
    Err((fewer, whole_3.len()))
  );

  let mut whole_then_3 = whole_3.clone();
  whole_then_3.extend_from_slice(&encode_stream(&[4, 5, 6]));
  assert_eq!(
    decode_arr(&whole_then_3, LastWins, 0),
    Ok((None, Some([4, 5, 6])))
  );

  // Streamed elements `[1, 2]` followed by whole packed `[4, 5, 6]`:
  // - `Refuse` -> `MixedDelivery`
  // - `ProtobufMerge` -> `CapacityExceeded` at the packed record
  // - `LastWins` -> `Ok([4, 5, 6])`.
  let stream_2 = encode_stream(&[1, 2]);
  let mut elem_then_whole = stream_2.clone();
  elem_then_whole.extend_from_slice(&encode_packed(&[4, 5, 6]));
  assert_eq!(
    decode_arr(&elem_then_whole, Refuse, 0),
    Err((DecodeErrorKind::MixedDelivery, stream_2.len()))
  );
  assert_eq!(
    decode_arr(&elem_then_whole, ProtobufMerge, 0),
    Err((DecodeErrorKind::CapacityExceeded, stream_2.len()))
  );
  assert_eq!(
    decode_arr(&elem_then_whole, LastWins, 0),
    Ok((None, Some([4, 5, 6])))
  );
}

#[test]
fn whole_and_stream_policies_match_vec_for_every_container() {
  use crate::{
    codec::{Grow, Whole},
    context::DuplicateFieldPolicy::{self, LastWins, ProtobufMerge, Refuse},
    marker::{MapMarker, SetMarker},
    sheer::{
      Reader,
      field::{At, Filling, Head, close_container, list_form, map_form, read_fields},
      stream::{StreamIds, list_len, map_len, write_list, write_map},
    },
    testing::both_ways,
  };

  type U32Single = Single<u32>;
  type U32List = Single<Vec<u32>>;
  type U32Set = SetMarker<<u32 as Encodable<Sheer>>::Element>;

  let list_ids = StreamIds::list::<U32Single>(2);
  let list_head = Head::field::<U32List>(2);
  let encode_stream_u32 = |items: &[u32]| -> Vec<u8> {
    let v = items.to_vec();
    both_ways(
      |cx| list_len::<U32Single, u32, _, _>(&list_ids, &v, &Whole, cx),
      |out, cx| write_list::<U32Single, u32, _, _>(&list_ids, &v, &Whole, out, cx),
    )
  };
  let encode_packed_u32 = |items: &[u32]| -> Vec<u8> {
    let mut out = list_head.as_bytes().to_vec();
    out.extend_from_slice(&bytes(&items.to_vec()));
    out
  };

  let mut whole_then_elem = encode_packed_u32(&[1, 2]);
  whole_then_elem.extend_from_slice(&encode_stream_u32(&[3]));
  let mut elem_then_whole = encode_stream_u32(&[1]);
  elem_then_whole.extend_from_slice(&encode_packed_u32(&[2, 3]));

  fn run_list<M, C>(
    wire: &[u8],
    ids: &StreamIds,
    policy: DuplicateFieldPolicy,
  ) -> Result<Vec<u32>, (DecodeErrorKind, usize)>
  where
    M: Wire<Sheer>,
    C: for<'de> Decode<'de, Sheer, M> + for<'a> Grow<'a, Sheer, u32> + IntoIterator<Item = u32>,
  {
    let ctx = Context::default().with_common(Common::default().with_duplicates(policy));
    let mut cx = DecodeCx::new(&ctx);
    let mut slot = Filling::Empty;
    read_fields::<1, _, _>(
      &mut Reader::new(wire),
      &mut cx,
      |key| {
        list_form::<U32Single>(key)
          .filter(|_| key.tag() == 2)
          .map(|form| (At::<0>, form))
      },
      |_, record| record.list::<M, U32Single, _, _>(ids, &mut slot),
    )
    .map_err(|e| (e.kind(), e.offset()))?;
    let got = close_container::<C, u32, _>(slot, 0, &mut cx)
      .map_err(|e| (e.kind(), e.offset()))?
      .expect("present");
    let mut items: Vec<u32> = got.into_iter().collect();
    items.sort_unstable();
    Ok(items)
  }

  fn run_slice_list<C>(
    wire: &[u8],
    ids: &StreamIds,
    policy: DuplicateFieldPolicy,
  ) -> Result<Vec<u32>, (DecodeErrorKind, usize)>
  where
    C: for<'de> Decode<'de, Sheer, U32List> + for<'a> Grow<'a, Sheer, u32> + AsRef<[u32]>,
  {
    let ctx = Context::default().with_common(Common::default().with_duplicates(policy));
    let mut cx = DecodeCx::new(&ctx);
    let mut slot = Filling::Empty;
    read_fields::<1, _, _>(
      &mut Reader::new(wire),
      &mut cx,
      |key| {
        list_form::<U32Single>(key)
          .filter(|_| key.tag() == 2)
          .map(|form| (At::<0>, form))
      },
      |_, record| record.list::<U32List, U32Single, _, _>(ids, &mut slot),
    )
    .map_err(|e| (e.kind(), e.offset()))?;
    let got = close_container::<C, u32, _>(slot, 0, &mut cx)
      .map_err(|e| (e.kind(), e.offset()))?
      .expect("present");
    Ok(got.as_ref().to_vec())
  }

  for wire in [&whole_then_elem, &elem_then_whole] {
    for policy in [Refuse, LastWins, ProtobufMerge] {
      let expected = run_list::<U32List, Vec<u32>>(wire, &list_ids, policy);
      assert_eq!(
        run_slice_list::<Box<[u32]>>(wire, &list_ids, policy),
        expected
      );
      assert_eq!(
        run_slice_list::<Rc<[u32]>>(wire, &list_ids, policy),
        expected
      );
      #[cfg(target_has_atomic = "ptr")]
      assert_eq!(
        run_slice_list::<Arc<[u32]>>(wire, &list_ids, policy),
        expected
      );
      #[cfg(all(feature = "triomphe_0_1", target_has_atomic = "ptr"))]
      assert_eq!(
        run_slice_list::<triomphe_0_1::Arc<[u32]>>(wire, &list_ids, policy),
        expected
      );
      assert_eq!(
        run_slice_list::<packvec::Vec<u32, packvec::DefaultSize>>(wire, &list_ids, policy),
        expected
      );
      assert_eq!(
        run_list::<U32Set, std::collections::BTreeSet<u32>>(wire, &list_ids, policy),
        expected
      );
      #[cfg(feature = "std")]
      assert_eq!(
        run_list::<U32Set, std::collections::HashSet<u32>>(wire, &list_ids, policy),
        expected
      );
      #[cfg(feature = "smallvec_1")]
      assert_eq!(
        run_slice_list::<smallvec_1::SmallVec<[u32; 2]>>(wire, &list_ids, policy),
        expected
      );
      #[cfg(feature = "arrayvec_0_7")]
      assert_eq!(
        run_slice_list::<arrayvec_0_7::ArrayVec<u32, 8>>(wire, &list_ids, policy),
        expected
      );
      #[cfg(all(feature = "indexmap_2", feature = "std"))]
      assert_eq!(
        run_list::<U32Set, indexmap_2::IndexSet<u32>>(wire, &list_ids, policy),
        expected
      );
    }
  }

  // `bytes::Bytes` under `u8` list matches `Vec<u8>`.
  #[cfg(feature = "bytes_1")]
  {
    type U8Single = Single<u8>;
    type U8List = ListMarker<<u8 as Encodable<Sheer>>::Element>;
    let u8_ids = StreamIds::list::<U8Single>(2);
    let u8_head = Head::field::<U8List>(2);
    let encode_stream_u8 = |items: &[u8]| -> Vec<u8> {
      let v = items.to_vec();
      both_ways(
        |cx| list_len::<U8Single, u8, _, _>(&u8_ids, &v, &Whole, cx),
        |out, cx| write_list::<U8Single, u8, _, _>(&u8_ids, &v, &Whole, out, cx),
      )
    };
    let encode_packed_u8 = |items: &[u8]| -> Vec<u8> {
      let mut out = u8_head.as_bytes().to_vec();
      out.extend_from_slice(&written::<U8List, Vec<u8>>(&items.to_vec()));
      out
    };
    let mut u8_wte = encode_packed_u8(&[1, 2]);
    u8_wte.extend_from_slice(&encode_stream_u8(&[3]));
    let mut u8_etw = encode_stream_u8(&[1]);
    u8_etw.extend_from_slice(&encode_packed_u8(&[2, 3]));

    for wire in [&u8_wte, &u8_etw] {
      for policy in [Refuse, LastWins, ProtobufMerge] {
        let run_u8 = |as_bytes: bool| -> Result<Vec<u8>, (DecodeErrorKind, usize)> {
          let ctx = Context::default().with_common(Common::default().with_duplicates(policy));
          let mut cx = DecodeCx::new(&ctx);
          if as_bytes {
            let mut slot = Filling::Empty;
            read_fields::<1, _, _>(
              &mut Reader::new(wire),
              &mut cx,
              |key| {
                list_form::<U8Single>(key)
                  .filter(|_| key.tag() == 2)
                  .map(|form| (At::<0>, form))
              },
              |_, record| record.list::<U8List, U8Single, _, _>(&u8_ids, &mut slot),
            )
            .map_err(|e| (e.kind(), e.offset()))?;
            Ok(
              close_container::<bytes_1::Bytes, u8, _>(slot, 0, &mut cx)
                .map_err(|e| (e.kind(), e.offset()))?
                .unwrap()
                .to_vec(),
            )
          } else {
            let mut slot = Filling::Empty;
            read_fields::<1, _, _>(
              &mut Reader::new(wire),
              &mut cx,
              |key| {
                list_form::<U8Single>(key)
                  .filter(|_| key.tag() == 2)
                  .map(|form| (At::<0>, form))
              },
              |_, record| record.list::<U8List, U8Single, _, _>(&u8_ids, &mut slot),
            )
            .map_err(|e| (e.kind(), e.offset()))?;
            Ok(
              close_container::<Vec<u8>, u8, _>(slot, 0, &mut cx)
                .map_err(|e| (e.kind(), e.offset()))?
                .unwrap(),
            )
          }
        };
        assert_eq!(run_u8(true), run_u8(false));
      }
    }
  }

  // Maps: whole map + streamed entry, and streamed entry + whole map, under all 3 policies.
  type U32Map = MapMarker<<u32 as Encodable<Sheer>>::Element, <u32 as Encodable<Sheer>>::Element>;
  let map_ids = StreamIds::map(2);
  let map_head = Head::field::<U32Map>(2);
  let encode_map_stream = |entries: &[(u32, u32)]| -> Vec<u8> {
    let map: std::collections::BTreeMap<u32, u32> = entries.iter().copied().collect();
    both_ways(
      |cx| map_len::<U32Single, U32Single, u32, u32, _, _>(&map_ids, &map, &Whole, cx),
      |out, cx| write_map::<U32Single, U32Single, u32, u32, _, _>(&map_ids, &map, &Whole, out, cx),
    )
  };
  let encode_map_packed = |entries: &[(u32, u32)]| -> Vec<u8> {
    let map: std::collections::BTreeMap<u32, u32> = entries.iter().copied().collect();
    let mut out = map_head.as_bytes().to_vec();
    out.extend_from_slice(&bytes(&map));
    out
  };
  let mut map_wte = encode_map_packed(&[(1, 10), (2, 20)]);
  map_wte.extend_from_slice(&encode_map_stream(&[(3, 30)]));
  let mut map_etw = encode_map_stream(&[(1, 10)]);
  map_etw.extend_from_slice(&encode_map_packed(&[(2, 20), (3, 30)]));

  fn run_map<C>(
    wire: &[u8],
    ids: &StreamIds,
    policy: DuplicateFieldPolicy,
  ) -> Result<Vec<(u32, u32)>, (DecodeErrorKind, usize)>
  where
    C: for<'de> Decode<'de, Sheer, U32Map>
      + for<'a> Grow<'a, Sheer, (u32, u32)>
      + IntoIterator<Item = (u32, u32)>,
  {
    let ctx = Context::default().with_common(Common::default().with_duplicates(policy));
    let mut cx = DecodeCx::new(&ctx);
    let mut slot = Filling::Empty;
    read_fields::<1, _, _>(
      &mut Reader::new(wire),
      &mut cx,
      |key| {
        map_form(key)
          .filter(|_| key.tag() == 2)
          .map(|form| (At::<0>, form))
      },
      |_, record| record.map::<U32Map, U32Single, U32Single, _, _, _>(ids, &mut slot),
    )
    .map_err(|e| (e.kind(), e.offset()))?;
    let mut got: Vec<(u32, u32)> = close_container::<C, (u32, u32), _>(slot, 0, &mut cx)
      .map_err(|e| (e.kind(), e.offset()))?
      .unwrap()
      .into_iter()
      .collect();
    got.sort_unstable();
    Ok(got)
  }

  for (wire, last_expected) in [
    (&map_wte, vec![(3, 30)]),
    (&map_etw, vec![(2, 20), (3, 30)]),
  ] {
    for (policy, want_ok) in [
      (Refuse, None),
      (LastWins, Some(last_expected.clone())),
      (ProtobufMerge, Some(vec![(1, 10), (2, 20), (3, 30)])),
    ] {
      let btree = run_map::<std::collections::BTreeMap<u32, u32>>(wire, &map_ids, policy);
      match &want_ok {
        Some(expected) => assert_eq!(btree.as_ref().unwrap(), expected),
        None => assert_eq!(
          btree.as_ref().unwrap_err().0,
          DecodeErrorKind::MixedDelivery
        ),
      }
      #[cfg(feature = "std")]
      assert_eq!(
        run_map::<std::collections::HashMap<u32, u32>>(wire, &map_ids, policy),
        btree
      );
      #[cfg(all(feature = "indexmap_2", feature = "std"))]
      assert_eq!(
        run_map::<indexmap_2::IndexMap<u32, u32>>(wire, &map_ids, policy),
        btree
      );
    }
  }
}

#[cfg(target_has_atomic = "ptr")]
#[test]
fn untouched_arc_close_ordering_presence_and_selectors() {
  use vitrina::Presence;

  use crate::{
    codec::Whole,
    context::DuplicateFieldPolicy::{LastWins, ProtobufMerge, Refuse},
    sheer::{
      Reader,
      field::{
        At, Filling, Head, close_container, close_list_partial_ref, close_presence_container,
        finish_container, finish_field, leaf_form, list_form, read_fields, require_container,
        require_field, with_null,
      },
      stream::{StreamIds, list_len, write_list},
    },
    testing::both_ways,
  };

  type U32Single = Single<u32>;
  type U32List = Single<Arc<[u32]>>;
  type Arr3 = Single<[u32; 3]>;

  let id_head = Head::field::<U32Single>(1);
  let items_ids = StreamIds::list::<U32Single>(2);
  let arr_ids = StreamIds::list::<U32Single>(3);
  let extra_head = Head::field::<U32Single>(4);

  let stream_u32 = |ids: &StreamIds, vals: &[u32]| -> Vec<u8> {
    let list = vals.to_vec();
    both_ways(
      |cx| list_len::<U32Single, u32, _, _>(ids, &list, &Whole, cx),
      |out, cx| write_list::<U32Single, u32, _, _>(ids, &list, &Whole, out, cx),
    )
  };

  // 1. Merging a body that touches only another field leaves `Arc<[u32]>` at the same address.
  {
    let initial = Arc::<[u32]>::from([10, 20, 30]);
    let saved = Arc::clone(&initial);
    let mut id_slot = Some(1_u32);
    let mut items_slot = Filling::Whole(initial);
    let mut body = id_head.as_bytes().to_vec();
    body.push(42);
    let ctx = Context::default().with_common(Common::default().with_duplicates(ProtobufMerge));
    let mut cx = DecodeCx::new(&ctx);
    read_fields::<1, _, _>(
      &mut Reader::new(&body),
      &mut cx,
      |key| match key.tag() {
        1 => leaf_form::<U32Single>(key).map(|form| (TestField::F0, form)),
        2 => list_form::<U32Single>(key).map(|form| (TestField::F1, form)),
        _ => None,
      },
      |field, record| match field {
        TestField::F0 => record.value::<U32Single, _>(&mut id_slot),
        TestField::F1 => record.list::<U32List, U32Single, _, _>(&items_ids, &mut items_slot),
        TestField::F2 => unreachable!(),
      },
    )
    .unwrap();
    let id = finish_field::<U32Single, _, _>(id_slot, "M.id", 0, &mut cx).unwrap();
    let items = finish_container::<U32List, _, _, _>(items_slot, "M.items", 0, &mut cx).unwrap();
    assert_eq!(id, 42);
    assert!(Arc::ptr_eq(&saved, &items));
  }

  // 2. Stream into `Arc<[u32]>` under a limit that fits the growing `Vec` (16 B) but not the
  // final `Arc<[u32]>` block: alone -> `MemoryLimit` at the first element's offset, with a
  // malformed record behind -> malformed record error wins, with a required field missing ->
  // `MissingField` wins at message start.
  {
    let vec_bytes = 4 * size_of::<u32>();
    let arc_block = crate::limits::header_and_items::<[usize; 2], u32>(4, 0).unwrap();
    let limit = vec_bytes + arc_block - 1;
    let ctx = Context::default()
      .with_common(Common::default().with_limits(Limits::DEFAULT.with_element_memory(limit)));

    let decode_msg = |wire: &[u8], start_at: usize| -> Result<(u32, Arc<[u32]>), DecodeError> {
      let mut cx = DecodeCx::new(&ctx);
      let mut reader = Reader::new(wire);
      for _ in 0..start_at {
        let _ = reader.array::<1>().unwrap();
      }
      let mut id = None::<u32>;
      let mut items = Filling::Empty;
      let mut extra = None::<u32>;
      read_fields::<1, _, _>(
        &mut reader,
        &mut cx,
        |key| match key.tag() {
          1 => leaf_form::<U32Single>(key).map(|form| (TestField::F0, form)),
          2 => list_form::<U32Single>(key).map(|form| (TestField::F1, form)),
          4 => leaf_form::<U32Single>(key).map(|form| (TestField::F2, form)),
          _ => None,
        },
        |field, record| match field {
          TestField::F0 => record.value::<U32Single, _>(&mut id),
          TestField::F1 => record.list::<U32List, U32Single, _, _>(&items_ids, &mut items),
          TestField::F2 => record.value::<U32Single, _>(&mut extra),
        },
      )?;
      require_field::<U32Single, _>(&id, "M.id", start_at)?;
      require_container::<U32List, _, _>(&items, "M.items", start_at)?;
      let id = finish_field::<U32Single, _, _>(id, "M.id", start_at, &mut cx)?;
      let items = finish_container::<U32List, _, _, _>(items, "M.items", start_at, &mut cx)?;
      Ok((id, items))
    };

    let start_at = 2;
    let stream_4 = stream_u32(&items_ids, &[1, 2, 3, 4]);

    // Alone (with required `id` present): `MemoryLimit` at the record where the slot began to grow.
    let mut alone = vec![0_u8; start_at];
    alone.extend_from_slice(id_head.as_bytes());
    alone.push(7);
    let stream_at = alone.len();
    alone.extend_from_slice(&stream_4);
    assert_eq!(
      decode_msg(&alone, start_at),
      Err(DecodeError::new(DecodeErrorKind::MemoryLimit, stream_at))
    );

    // With a malformed record behind the stream (overlong varint on tag 4): frame error wins.
    let mut malformed = alone.clone();
    malformed.extend_from_slice(extra_head.as_bytes());
    let bad_at = malformed.len();
    malformed.extend_from_slice(&[0x81, 0x00]);
    assert_eq!(
      decode_msg(&malformed, start_at),
      Err(DecodeError::new(DecodeErrorKind::OverlongVarint, bad_at))
    );

    // With required field `id` missing: `MissingField` wins over `MemoryLimit` at `start_at`.
    let mut missing_id = vec![0_u8; start_at];
    missing_id.extend_from_slice(&stream_4);
    assert_eq!(
      decode_msg(&missing_id, start_at),
      Err(DecodeError::new(
        DecodeErrorKind::MissingField("M.id"),
        start_at
      ))
    );
  }

  // 3. Three-state list (`Presence<Filling<...>>`): elements -> Null -> elements under all 3
  // policies, for both `Vec<u32>` and `Arc<[u32]>`.
  {
    let null_record = Head::null(2).as_bytes().to_vec();

    let elem_1 = stream_u32(&items_ids, &[1, 2]);
    let elem_2 = stream_u32(&items_ids, &[3, 4]);
    let mut e_n_e = elem_1.clone();
    let null_at = e_n_e.len();
    e_n_e.extend_from_slice(&null_record);
    e_n_e.extend_from_slice(&elem_2);

    let mut e_n = elem_1.clone();
    e_n.extend_from_slice(&null_record);

    fn read_presence<C>(
      wire: &[u8],
      ids: &StreamIds,
      policy: crate::context::DuplicateFieldPolicy,
    ) -> Result<Presence<Vec<u32>>, DecodeError>
    where
      C: for<'de> Decode<'de, Sheer, U32List> + for<'a> Grow<'a, Sheer, u32> + AsRef<[u32]>,
    {
      let ctx = Context::default().with_common(Common::default().with_duplicates(policy));
      let mut cx = DecodeCx::new(&ctx);
      let mut slot = Presence::Absent;
      read_fields::<1, _, _>(
        &mut Reader::new(wire),
        &mut cx,
        |key| {
          (key.tag() == 2)
            .then(|| with_null(key, list_form::<U32Single>(key)))
            .flatten()
            .map(|form| (At::<0>, form))
        },
        |_, record| record.presence_list::<U32List, U32Single, _, _>(ids, &mut slot),
      )?;
      let closed = close_presence_container::<C, u32, _>(slot, 0, &mut cx)?;
      Ok(match closed {
        Presence::Absent => Presence::Absent,
        Presence::Null => Presence::Null,
        Presence::Value(v) => Presence::Value(v.as_ref().to_vec()),
      })
    }

    for run in [read_presence::<Vec<u32>>, read_presence::<Arc<[u32]>>] {
      assert_eq!(
        run(&e_n_e, &items_ids, Refuse),
        Err(DecodeError::new(DecodeErrorKind::DuplicateField, null_at))
      );
      assert_eq!(
        run(&e_n_e, &items_ids, LastWins),
        Ok(Presence::Value(vec![3, 4]))
      );
      assert_eq!(
        run(&e_n_e, &items_ids, ProtobufMerge),
        Ok(Presence::Value(vec![3, 4]))
      );
      assert_eq!(run(&e_n, &items_ids, LastWins), Ok(Presence::Null));
      assert_eq!(run(&e_n, &items_ids, ProtobufMerge), Ok(Presence::Null));
    }
  }

  // 4. Through a selector: streamed `Arc<[u32]>` and `[u32; 3]` in a partial message, owned and
  // borrowed.
  {
    crate::message_selector! {
      /// Selector for a partial message with streamed `Arc<[u32]>` and `[u32; 3]`.
      Sel [] SelIndex 1 {
        items want_items set_items: () = Items 0,
        arr want_arr set_arr: () = Arr 1,
      }
    }

    let mut wire = stream_u32(&items_ids, &[10, 20]);
    wire.extend_from_slice(&stream_u32(&arr_ids, &[1, 2]));
    wire.extend_from_slice(&stream_u32(&items_ids, &[30]));
    wire.extend_from_slice(&stream_u32(&arr_ids, &[3]));

    type PartialOwned = (Option<Arc<[u32]>>, Option<[u32; 3]>);
    let decode_partial_owned = |sel: &Sel, wire: &[u8]| -> Result<PartialOwned, DecodeError> {
      let ctx = Context::default();
      let mut cx = DecodeCx::new(&ctx);
      let mut items = Filling::Empty;
      let mut arr = Filling::Empty;
      read_fields::<1, _, _>(
        &mut Reader::new(wire),
        &mut cx,
        |key| match key.tag() {
          2 => list_form::<U32Single>(key).map(|form| (SelIndex::Items, form)),
          3 => list_form::<U32Single>(key).map(|form| (SelIndex::Arr, form)),
          _ => None,
        },
        |field, record| match field {
          SelIndex::Items => record.list_through::<U32List, U32Single, _, _>(
            &items_ids,
            &mut items,
            sel.want_items(),
          ),
          SelIndex::Arr => {
            record.list_through::<Arr3, U32Single, _, _>(&arr_ids, &mut arr, sel.want_arr())
          }
        },
      )?;
      let items = close_container::<Arc<[u32]>, u32, _>(items, 0, &mut cx)?;
      let arr = close_container::<[u32; 3], u32, _>(arr, 0, &mut cx)?;
      Ok((items, arr))
    };

    type PartialBorrowed = (Option<Vec<u32>>, Option<Vec<u32>>);
    let decode_partial_borrowed =
      |sel: &Sel, wire: &[u8]| -> Result<PartialBorrowed, DecodeError> {
        let ctx = Context::default();
        let mut cx = DecodeCx::new(&ctx);
        let mut items = Filling::Empty;
        let mut arr = Filling::Empty;
        read_fields::<1, _, _>(
          &mut Reader::new(wire),
          &mut cx,
          |key| match key.tag() {
            2 => list_form::<U32Single>(key).map(|form| (SelIndex::Items, form)),
            3 => list_form::<U32Single>(key).map(|form| (SelIndex::Arr, form)),
            _ => None,
          },
          |field, record| match field {
            SelIndex::Items => {
              record.list_ref_through::<Arc<[u32]>, u32>(&items_ids, &mut items, sel.want_items())
            }
            SelIndex::Arr => {
              record.list_ref_through::<[u32; 3], u32>(&arr_ids, &mut arr, sel.want_arr())
            }
          },
        )?;
        let items = close_list_partial_ref::<Arc<[u32]>, u32, _>(items, 0, &mut cx)?;
        let arr = close_list_partial_ref::<[u32; 3], u32, _>(arr, 0, &mut cx)?;
        Ok((
          items.map(|v| v.to_vec().unwrap()),
          arr.map(|v| v.to_vec().unwrap()),
        ))
      };

    let all = Sel::ALL;
    let only_items = Sel::of(&[SelIndex::Items]);
    let only_arr = Sel::of(&[SelIndex::Arr]);

    assert_eq!(
      decode_partial_owned(&all, &wire).unwrap(),
      (Some(Arc::from([10, 20, 30])), Some([1, 2, 3]))
    );
    assert_eq!(
      decode_partial_borrowed(&all, &wire).unwrap(),
      (Some(vec![10, 20, 30]), Some(vec![1, 2, 3]))
    );

    assert_eq!(
      decode_partial_owned(&only_items, &wire).unwrap(),
      (Some(Arc::from([10, 20, 30])), None)
    );
    assert_eq!(
      decode_partial_borrowed(&only_items, &wire).unwrap(),
      (Some(vec![10, 20, 30]), None)
    );

    assert_eq!(
      decode_partial_owned(&only_arr, &wire).unwrap(),
      (None, Some([1, 2, 3]))
    );
    assert_eq!(
      decode_partial_borrowed(&only_arr, &wire).unwrap(),
      (None, Some(vec![1, 2, 3]))
    );

    // Unselected `[u32; 3]` with only 2 elements on the wire is skipped cleanly and not closed.
    let mut short_arr_wire = stream_u32(&items_ids, &[10, 20]);
    short_arr_wire.extend_from_slice(&stream_u32(&arr_ids, &[1, 2]));
    assert_eq!(
      decode_partial_owned(&only_items, &short_arr_wire).unwrap(),
      (Some(Arc::from([10, 20])), None)
    );
    assert_eq!(
      decode_partial_borrowed(&only_items, &short_arr_wire).unwrap(),
      (Some(vec![10, 20]), None)
    );
  }
}

#[cfg(target_has_atomic = "ptr")]
#[test]
fn packvec_join_and_stream_keep_header_room() {
  use packvec::DefaultSize;

  use crate::{
    codec::Whole,
    context::DuplicateFieldPolicy,
    marker::ListMarker,
    sheer::{
      Reader,
      field::{At, Filling, Head, close_container, list_form, read_fields},
      stream::{StreamIds, list_len, write_list},
    },
    testing::both_ways,
  };

  type U8Single = Single<u8>;
  type U8List = ListMarker<<u8 as Encodable<Sheer>>::Element>;
  type Pv = packvec::Vec<u8, DefaultSize>;

  let ids = StreamIds::list::<U8Single>(2);
  let head = Head::field::<U8List>(2);
  let with_limit = |limit: usize| -> Context {
    Context::default().with_common(
      Common::default()
        .with_limits(Limits::DEFAULT.with_element_memory(limit))
        .with_duplicates(DuplicateFieldPolicy::ProtobufMerge),
    )
  };

  // Header room for `u8` with `Global`: 4 pointer-sized fields plus alignment padding.
  let header_bytes = 4 * size_of::<usize>() + (align_of::<usize>() - 1);
  let one_packed_cost = 1 + header_bytes;

  // Two packed records of one `u8` under `ProtobufMerge` charge only the two packed decodes
  // (80 bytes on 64-bit) because `join` keeps header room and `close` neither charges nor moves.
  let mut two_packed = Vec::new();
  for byte in [7_u8, 9] {
    two_packed.extend_from_slice(head.as_bytes());
    two_packed.extend_from_slice(&written::<U8List, Vec<u8>>(&vec![byte]));
  }
  let run = |wire: &[u8], limit: usize| -> Result<Pv, DecodeError> {
    let ctx = with_limit(limit);
    let mut cx = DecodeCx::new(&ctx);
    let mut slot = Filling::Empty;
    read_fields::<1, _, _>(
      &mut Reader::new(wire),
      &mut cx,
      |key| {
        list_form::<U8Single>(key)
          .filter(|_| key.tag() == 2)
          .map(|form| (At::<0>, form))
      },
      |_, record| record.list::<U8List, U8Single, _, _>(&ids, &mut slot),
    )?;
    Ok(close_container::<Pv, u8, _>(slot, 0, &mut cx)?.expect("present"))
  };

  let two_cost = 2 * one_packed_cost;
  assert_eq!(run(&two_packed, two_cost).unwrap().as_slice(), &[7, 9]);
  assert_eq!(
    run(&two_packed, two_cost - 1).unwrap_err().kind(),
    DecodeErrorKind::MemoryLimit
  );

  // Streaming elements keeps header room during `begin` and `grow`, so `close` charges nothing.
  let stream_one = both_ways(
    |cx| list_len::<U8Single, u8, _, _>(&ids, &vec![7_u8], &Whole, cx),
    |out, cx| write_list::<U8Single, u8, _, _>(&ids, &vec![7_u8], &Whole, out, cx),
  );
  assert_eq!(run(&stream_one, one_packed_cost).unwrap().as_slice(), &[7]);
  assert_eq!(
    run(&stream_one, one_packed_cost - 1).unwrap_err().kind(),
    DecodeErrorKind::MemoryLimit
  );

  let stream_two = both_ways(
    |cx| list_len::<U8Single, u8, _, _>(&ids, &vec![7_u8, 9], &Whole, cx),
    |out, cx| write_list::<U8Single, u8, _, _>(&ids, &vec![7_u8, 9], &Whole, out, cx),
  );
  assert_eq!(
    run(&stream_two, one_packed_cost + 1).unwrap().as_slice(),
    &[7, 9]
  );
  assert_eq!(
    run(&stream_two, one_packed_cost).unwrap_err().kind(),
    DecodeErrorKind::MemoryLimit
  );
}

#[test]
fn close_error_offset_array() {
  use crate::{
    codec::Whole,
    context::DuplicateFieldPolicy::{self, LastWins, Refuse},
    sheer::{
      Reader,
      field::{Filling, Head, close_container, leaf_form, list_form, read_fields},
      stream::{StreamIds, list_len, write_list},
    },
    testing::both_ways,
  };

  type U32Single = Single<u32>;
  type Arr3 = Single<[u32; 3]>;

  let id_head = Head::field::<U32Single>(1);
  let ids = StreamIds::list::<U32Single>(2);
  let fewer = DecodeErrorKind::Rejected(Rejected::new("fewer elements than the array holds"));

  let encode_stream = |vals: &[u32]| -> Vec<u8> {
    let list = vals.to_vec();
    both_ways(
      |cx| list_len::<U32Single, u32, _, _>(&ids, &list, &Whole, cx),
      |out, cx| write_list::<U32Single, u32, _, _>(&ids, &list, &Whole, out, cx),
    )
  };
  let encode_packed = |vals: &[u32; 3]| -> Vec<u8> {
    let mut out = ids.packed().as_bytes().to_vec();
    out.extend_from_slice(&written::<Arr3, [u32; 3]>(vals));
    out
  };
  let decode = |wire: &[u8], policy: DuplicateFieldPolicy| -> Result<[u32; 3], DecodeError> {
    let ctx = Context::default().with_common(Common::default().with_duplicates(policy));
    let mut cx = DecodeCx::new(&ctx);
    let mut id = None::<u32>;
    let mut slot = Filling::Empty;
    read_fields::<1, _, _>(
      &mut Reader::new(wire),
      &mut cx,
      |key| match key.tag() {
        1 => leaf_form::<U32Single>(key).map(|form| (TestField::F0, form)),
        2 => list_form::<U32Single>(key).map(|form| (TestField::F1, form)),
        _ => None,
      },
      |field, record| match field {
        TestField::F0 => record.value::<U32Single, _>(&mut id),
        TestField::F1 => record.list::<Arr3, U32Single, _, _>(&ids, &mut slot),
        TestField::F2 => unreachable!(),
      },
    )?;
    Ok(close_container::<[u32; 3], u32, _>(slot, 0, &mut cx)?.expect("present"))
  };

  // Preceding field followed by 2 streamed elements: `Rejected` points to the first element.
  let mut wire = id_head.as_bytes().to_vec();
  wire.push(7);
  let first_at = wire.len();
  wire.extend_from_slice(&encode_stream(&[10, 20]));
  assert_eq!(
    decode(&wire, Refuse),
    Err(DecodeError::new(fewer, first_at))
  );

  // Preceding field + packed `[1, 2, 3]` replaced under `LastWins` by 2 streamed elements:
  // `Rejected` points to the first element of the replacement stream.
  let mut wire = id_head.as_bytes().to_vec();
  wire.push(7);
  wire.extend_from_slice(&encode_packed(&[1, 2, 3]));
  let restart_at = wire.len();
  wire.extend_from_slice(&encode_stream(&[4, 5]));
  assert_eq!(
    decode(&wire, LastWins),
    Err(DecodeError::new(fewer, restart_at))
  );
}

#[test]
fn close_error_offset_boxed_slice() {
  use crate::{
    codec::Whole,
    context::DuplicateFieldPolicy::{self, ProtobufMerge, Refuse},
    sheer::{
      Reader,
      field::{Filling, Head, close_container, leaf_form, list_form, read_fields},
      stream::{StreamIds, list_len, write_list},
    },
    testing::both_ways,
  };

  type U32Single = Single<u32>;
  type BoxList = Single<Box<[u32]>>;

  let id_head = Head::field::<U32Single>(1);
  let ids = StreamIds::list::<U32Single>(2);
  let encode_stream = |vals: &[u32]| -> Vec<u8> {
    let list = vals.to_vec();
    both_ways(
      |cx| list_len::<U32Single, u32, _, _>(&ids, &list, &Whole, cx),
      |out, cx| write_list::<U32Single, u32, _, _>(&ids, &list, &Whole, out, cx),
    )
  };
  let decode =
    |wire: &[u8], policy: DuplicateFieldPolicy, limit: usize| -> Result<Box<[u32]>, DecodeError> {
      let ctx = Context::default().with_common(
        Common::default()
          .with_duplicates(policy)
          .with_limits(Limits::DEFAULT.with_element_memory(limit)),
      );
      let mut cx = DecodeCx::new(&ctx);
      let mut id = None::<u32>;
      let mut slot = Filling::Empty;
      read_fields::<1, _, _>(
        &mut Reader::new(wire),
        &mut cx,
        |key| match key.tag() {
          1 => leaf_form::<U32Single>(key).map(|form| (TestField::F0, form)),
          2 => list_form::<U32Single>(key).map(|form| (TestField::F1, form)),
          _ => None,
        },
        |field, record| match field {
          TestField::F0 => record.value::<U32Single, _>(&mut id),
          TestField::F1 => record.list::<BoxList, U32Single, _, _>(&ids, &mut slot),
          TestField::F2 => unreachable!(),
        },
      )?;
      Ok(close_container::<Box<[u32]>, u32, _>(slot, 0, &mut cx)?.expect("present"))
    };

  // Streamed: `begin` allocates cap=4 (16 B), `grow` stays within cap=4, `close` charges 2*4=8 B
  // to shrink to exact length; refusal names the first element's offset.
  let mut wire = id_head.as_bytes().to_vec();
  wire.push(7);
  let first_at = wire.len();
  wire.extend_from_slice(&encode_stream(&[1, 2]));
  let exact = 4 * size_of::<u32>() + 2 * size_of::<u32>();
  assert_eq!(
    decode(&wire, Refuse, exact - 1),
    Err(DecodeError::new(DecodeErrorKind::MemoryLimit, first_at))
  );
  assert_eq!(&*decode(&wire, Refuse, exact).unwrap(), &[1, 2]);

  // Resumed: packed `[1]` (4 B) -> element `2` resumes & grows cap 1->4 (+16 B) -> element `3`
  // fits -> `close` charges 3*4=12 B; refusal names the `resume` record's offset, not the 3rd.
  let mut wire = id_head.as_bytes().to_vec();
  wire.push(7);
  wire.extend_from_slice(ids.packed().as_bytes());
  wire.extend_from_slice(&written::<BoxList, Box<[u32]>>(&Box::from([1_u32])));
  let resume_at = wire.len();
  wire.extend_from_slice(&encode_stream(&[2, 3]));
  let exact = (1 + 4 + 3) * size_of::<u32>();
  assert_eq!(
    decode(&wire, ProtobufMerge, exact - 1),
    Err(DecodeError::new(DecodeErrorKind::MemoryLimit, resume_at))
  );
  assert_eq!(&*decode(&wire, ProtobufMerge, exact).unwrap(), &[1, 2, 3]);
}

#[test]
fn close_error_offset_rc_slice() {
  use crate::{
    codec::Whole,
    context::DuplicateFieldPolicy::{self, ProtobufMerge, Refuse},
    sheer::{
      Reader,
      field::{Filling, Head, close_container, leaf_form, list_form, read_fields},
      stream::{StreamIds, list_len, write_list},
    },
    testing::both_ways,
  };

  type U32Single = Single<u32>;
  type RcList = Single<Rc<[u32]>>;

  let id_head = Head::field::<U32Single>(1);
  let ids = StreamIds::list::<U32Single>(2);
  let encode_stream = |vals: &[u32]| -> Vec<u8> {
    let list = vals.to_vec();
    both_ways(
      |cx| list_len::<U32Single, u32, _, _>(&ids, &list, &Whole, cx),
      |out, cx| write_list::<U32Single, u32, _, _>(&ids, &list, &Whole, out, cx),
    )
  };
  let decode =
    |wire: &[u8], policy: DuplicateFieldPolicy, limit: usize| -> Result<Rc<[u32]>, DecodeError> {
      let ctx = Context::default().with_common(
        Common::default()
          .with_duplicates(policy)
          .with_limits(Limits::DEFAULT.with_element_memory(limit)),
      );
      let mut cx = DecodeCx::new(&ctx);
      let mut id = None::<u32>;
      let mut slot = Filling::Empty;
      read_fields::<1, _, _>(
        &mut Reader::new(wire),
        &mut cx,
        |key| match key.tag() {
          1 => leaf_form::<U32Single>(key).map(|form| (TestField::F0, form)),
          2 => list_form::<U32Single>(key).map(|form| (TestField::F1, form)),
          _ => None,
        },
        |field, record| match field {
          TestField::F0 => record.value::<U32Single, _>(&mut id),
          TestField::F1 => record.list::<RcList, U32Single, _, _>(&ids, &mut slot),
          TestField::F2 => unreachable!(),
        },
      )?;
      Ok(close_container::<Rc<[u32]>, u32, _>(slot, 0, &mut cx)?.expect("present"))
    };

  // Streamed: `begin` + `grow` take 16 B (`Vec` cap=4); `close` charges the `Rc<[u32]>` block.
  let mut wire = id_head.as_bytes().to_vec();
  wire.push(7);
  let first_at = wire.len();
  wire.extend_from_slice(&encode_stream(&[1, 2]));
  let block_2 = crate::limits::header_and_items::<[usize; 2], u32>(2, 0).unwrap();
  let exact = 4 * size_of::<u32>() + block_2;
  assert_eq!(
    decode(&wire, Refuse, exact - 1),
    Err(DecodeError::new(DecodeErrorKind::MemoryLimit, first_at))
  );
  assert_eq!(&*decode(&wire, Refuse, exact).unwrap(), &[1, 2]);

  // Resumed: packed `[1]` + element `2` (resume 4 B + grow cap 1->4 16 B) + element `3` (0 B) +
  // `close` block; refusal at `close` names `resume_at`, not the 3rd element.
  let mut wire = id_head.as_bytes().to_vec();
  wire.push(7);
  wire.extend_from_slice(ids.packed().as_bytes());
  wire.extend_from_slice(&written::<RcList, Rc<[u32]>>(&Rc::from([1_u32])));
  let resume_at = wire.len();
  wire.extend_from_slice(&encode_stream(&[2, 3]));
  let packed_1 =
    size_of::<u32>() + crate::limits::header_and_items::<[usize; 2], u32>(1, 0).unwrap();
  let block_3 = crate::limits::header_and_items::<[usize; 2], u32>(3, 0).unwrap();
  let exact = packed_1 + 5 * size_of::<u32>() + block_3;
  assert_eq!(
    decode(&wire, ProtobufMerge, exact - 1),
    Err(DecodeError::new(DecodeErrorKind::MemoryLimit, resume_at))
  );
  assert_eq!(&*decode(&wire, ProtobufMerge, exact).unwrap(), &[1, 2, 3]);
}

#[cfg(target_has_atomic = "ptr")]
#[test]
fn close_error_offset_arc_slice() {
  use crate::{
    codec::Whole,
    context::DuplicateFieldPolicy::{self, ProtobufMerge, Refuse},
    sheer::{
      Reader,
      field::{Filling, Head, close_container, leaf_form, list_form, read_fields},
      stream::{StreamIds, list_len, write_list},
    },
    testing::both_ways,
  };

  type U32Single = Single<u32>;
  type ArcList = Single<Arc<[u32]>>;

  let id_head = Head::field::<U32Single>(1);
  let ids = StreamIds::list::<U32Single>(2);
  let encode_stream = |vals: &[u32]| -> Vec<u8> {
    let list = vals.to_vec();
    both_ways(
      |cx| list_len::<U32Single, u32, _, _>(&ids, &list, &Whole, cx),
      |out, cx| write_list::<U32Single, u32, _, _>(&ids, &list, &Whole, out, cx),
    )
  };
  let decode =
    |wire: &[u8], policy: DuplicateFieldPolicy, limit: usize| -> Result<Arc<[u32]>, DecodeError> {
      let ctx = Context::default().with_common(
        Common::default()
          .with_duplicates(policy)
          .with_limits(Limits::DEFAULT.with_element_memory(limit)),
      );
      let mut cx = DecodeCx::new(&ctx);
      let mut id = None::<u32>;
      let mut slot = Filling::Empty;
      read_fields::<1, _, _>(
        &mut Reader::new(wire),
        &mut cx,
        |key| match key.tag() {
          1 => leaf_form::<U32Single>(key).map(|form| (TestField::F0, form)),
          2 => list_form::<U32Single>(key).map(|form| (TestField::F1, form)),
          _ => None,
        },
        |field, record| match field {
          TestField::F0 => record.value::<U32Single, _>(&mut id),
          TestField::F1 => record.list::<ArcList, U32Single, _, _>(&ids, &mut slot),
          TestField::F2 => unreachable!(),
        },
      )?;
      Ok(close_container::<Arc<[u32]>, u32, _>(slot, 0, &mut cx)?.expect("present"))
    };

  // Streamed: refusal at `close` names the first element's offset.
  let mut wire = id_head.as_bytes().to_vec();
  wire.push(7);
  let first_at = wire.len();
  wire.extend_from_slice(&encode_stream(&[1, 2]));
  let block_2 = crate::limits::header_and_items::<[usize; 2], u32>(2, 0).unwrap();
  let exact = 4 * size_of::<u32>() + block_2;
  assert_eq!(
    decode(&wire, Refuse, exact - 1),
    Err(DecodeError::new(DecodeErrorKind::MemoryLimit, first_at))
  );
  assert_eq!(&*decode(&wire, Refuse, exact).unwrap(), &[1, 2]);

  // Resumed: refusal at `close` names the `resume` record's offset, not the subsequent element.
  let mut wire = id_head.as_bytes().to_vec();
  wire.push(7);
  wire.extend_from_slice(ids.packed().as_bytes());
  wire.extend_from_slice(&written::<ArcList, Arc<[u32]>>(&Arc::from([1_u32])));
  let resume_at = wire.len();
  wire.extend_from_slice(&encode_stream(&[2, 3]));
  let packed_1 =
    size_of::<u32>() + crate::limits::header_and_items::<[usize; 2], u32>(1, 0).unwrap();
  let block_3 = crate::limits::header_and_items::<[usize; 2], u32>(3, 0).unwrap();
  let exact = packed_1 + 5 * size_of::<u32>() + block_3;
  assert_eq!(
    decode(&wire, ProtobufMerge, exact - 1),
    Err(DecodeError::new(DecodeErrorKind::MemoryLimit, resume_at))
  );
  assert_eq!(&*decode(&wire, ProtobufMerge, exact).unwrap(), &[1, 2, 3]);
}

#[cfg(all(feature = "triomphe_0_1", target_has_atomic = "ptr"))]
#[test]
fn close_error_offset_triomphe_arc_slice() {
  use triomphe_0_1::Arc as TriArc;

  use crate::{
    codec::Whole,
    context::DuplicateFieldPolicy::{self, ProtobufMerge, Refuse},
    sheer::{
      Reader,
      field::{Filling, Head, close_container, leaf_form, list_form, read_fields},
      stream::{StreamIds, list_len, write_list},
    },
    testing::both_ways,
  };

  type U32Single = Single<u32>;
  type TriList = Single<TriArc<[u32]>>;

  let id_head = Head::field::<U32Single>(1);
  let ids = StreamIds::list::<U32Single>(2);
  let encode_stream = |vals: &[u32]| -> Vec<u8> {
    let list = vals.to_vec();
    both_ways(
      |cx| list_len::<U32Single, u32, _, _>(&ids, &list, &Whole, cx),
      |out, cx| write_list::<U32Single, u32, _, _>(&ids, &list, &Whole, out, cx),
    )
  };
  let decode = |wire: &[u8],
                policy: DuplicateFieldPolicy,
                limit: usize|
   -> Result<TriArc<[u32]>, DecodeError> {
    let ctx = Context::default().with_common(
      Common::default()
        .with_duplicates(policy)
        .with_limits(Limits::DEFAULT.with_element_memory(limit)),
    );
    let mut cx = DecodeCx::new(&ctx);
    let mut id = None::<u32>;
    let mut slot = Filling::Empty;
    read_fields::<1, _, _>(
      &mut Reader::new(wire),
      &mut cx,
      |key| match key.tag() {
        1 => leaf_form::<U32Single>(key).map(|form| (TestField::F0, form)),
        2 => list_form::<U32Single>(key).map(|form| (TestField::F1, form)),
        _ => None,
      },
      |field, record| match field {
        TestField::F0 => record.value::<U32Single, _>(&mut id),
        TestField::F1 => record.list::<TriList, U32Single, _, _>(&ids, &mut slot),
        TestField::F2 => unreachable!(),
      },
    )?;
    Ok(close_container::<TriArc<[u32]>, u32, _>(slot, 0, &mut cx)?.expect("present"))
  };

  // Streamed: refusal at `close` names the first element's offset.
  let mut wire = id_head.as_bytes().to_vec();
  wire.push(7);
  let first_at = wire.len();
  wire.extend_from_slice(&encode_stream(&[1, 2]));
  let block_2 = crate::limits::header_and_items::<usize, u32>(2, 0).unwrap();
  let exact = 4 * size_of::<u32>() + block_2;
  assert_eq!(
    decode(&wire, Refuse, exact - 1),
    Err(DecodeError::new(DecodeErrorKind::MemoryLimit, first_at))
  );
  assert_eq!(&*decode(&wire, Refuse, exact).unwrap(), &[1, 2]);

  // Resumed: refusal at `close` names the `resume` record's offset, not the subsequent element.
  let mut wire = id_head.as_bytes().to_vec();
  wire.push(7);
  wire.extend_from_slice(ids.packed().as_bytes());
  wire.extend_from_slice(&written::<TriList, TriArc<[u32]>>(&TriArc::from_iter([
    1_u32,
  ])));
  let resume_at = wire.len();
  wire.extend_from_slice(&encode_stream(&[2, 3]));
  let packed_1 = size_of::<u32>() + crate::limits::header_and_items::<usize, u32>(1, 0).unwrap();
  let block_3 = crate::limits::header_and_items::<usize, u32>(3, 0).unwrap();
  let exact = packed_1 + 5 * size_of::<u32>() + block_3;
  assert_eq!(
    decode(&wire, ProtobufMerge, exact - 1),
    Err(DecodeError::new(DecodeErrorKind::MemoryLimit, resume_at))
  );
  assert_eq!(&*decode(&wire, ProtobufMerge, exact).unwrap(), &[1, 2, 3]);
}

#[cfg(feature = "bytes_1")]
#[test]
fn close_error_offset_bytes() {
  use bytes_1::Bytes;

  use crate::{
    codec::Whole,
    context::DuplicateFieldPolicy::{self, ProtobufMerge, Refuse},
    marker::ListMarker,
    sheer::{
      Reader,
      field::{Filling, Head, close_container, leaf_form, list_form, read_fields},
      stream::{StreamIds, list_len, write_list},
    },
    testing::both_ways,
  };

  type U32Single = Single<u32>;
  type U8Single = Single<u8>;
  type U8List = ListMarker<<u8 as Encodable<Sheer>>::Element>;

  let id_head = Head::field::<U32Single>(1);
  let ids = StreamIds::list::<U8Single>(2);
  let encode_stream = |vals: &[u8]| -> Vec<u8> {
    let list = vals.to_vec();
    both_ways(
      |cx| list_len::<U8Single, u8, _, _>(&ids, &list, &Whole, cx),
      |out, cx| write_list::<U8Single, u8, _, _>(&ids, &list, &Whole, out, cx),
    )
  };
  let decode =
    |wire: &[u8], policy: DuplicateFieldPolicy, limit: usize| -> Result<Bytes, DecodeError> {
      let ctx = Context::default().with_common(
        Common::default()
          .with_duplicates(policy)
          .with_limits(Limits::DEFAULT.with_element_memory(limit)),
      );
      let mut cx = DecodeCx::new(&ctx);
      let mut id = None::<u32>;
      let mut slot = Filling::Empty;
      read_fields::<1, _, _>(
        &mut Reader::new(wire),
        &mut cx,
        |key| match key.tag() {
          1 => leaf_form::<U32Single>(key).map(|form| (TestField::F0, form)),
          2 => list_form::<U8Single>(key).map(|form| (TestField::F1, form)),
          _ => None,
        },
        |field, record| match field {
          TestField::F0 => record.value::<U32Single, _>(&mut id),
          TestField::F1 => record.list::<U8List, U8Single, _, _>(&ids, &mut slot),
          TestField::F2 => unreachable!(),
        },
      )?;
      Ok(close_container::<Bytes, u8, _>(slot, 0, &mut cx)?.expect("present"))
    };

  // Streamed: `begin` allocates cap=4 (4 B), `grow` stays within cap=4, `close` charges 2 B to
  // copy to an exact-capacity buffer; refusal names the first element's offset.
  let mut wire = id_head.as_bytes().to_vec();
  wire.push(7);
  let first_at = wire.len();
  wire.extend_from_slice(&encode_stream(&[1, 2]));
  let exact = 4 + 2;
  assert_eq!(
    decode(&wire, Refuse, exact - 1),
    Err(DecodeError::new(DecodeErrorKind::MemoryLimit, first_at))
  );
  assert_eq!(decode(&wire, Refuse, exact).unwrap().as_ref(), &[1, 2]);

  // Resumed: packed `[1]` (1 B) + `resume` (1 B) + `grow` cap 1->4 (+4 B) + 3rd element (0 B) +
  // `close` exact copy (3 B); refusal names `resume_at`, not the 3rd element.
  let mut wire = id_head.as_bytes().to_vec();
  wire.push(7);
  wire.extend_from_slice(ids.packed().as_bytes());
  wire.extend_from_slice(&written::<U8List, Vec<u8>>(&vec![1_u8]));
  let resume_at = wire.len();
  wire.extend_from_slice(&encode_stream(&[2, 3]));
  let exact = 1 + 1 + 4 + 3;
  assert_eq!(
    decode(&wire, ProtobufMerge, exact - 1),
    Err(DecodeError::new(DecodeErrorKind::MemoryLimit, resume_at))
  );
  assert_eq!(
    decode(&wire, ProtobufMerge, exact).unwrap().as_ref(),
    &[1, 2, 3]
  );
}

#[cfg(target_has_atomic = "ptr")]
#[test]
fn close_error_offset_packvec() {
  use packvec::DefaultSize;

  use crate::{
    codec::{Decode, Whole},
    context::DuplicateFieldPolicy::{self, ProtobufMerge, Refuse},
    marker::ListMarker,
    sheer::{
      Reader,
      field::{Filling, Head, close_container, leaf_form, list_form, read_fields},
      stream::{StreamIds, list_len, write_list},
    },
    testing::both_ways,
  };

  type U32Single = Single<u32>;
  type U8Single = Single<u8>;
  type UnitList = ListMarker<U8Single>;

  #[derive(Debug, Clone, Copy, PartialEq, Eq)]
  struct Unit;

  impl<'de, A> Decode<'de, Sheer, U8Single, A> for Unit {
    fn decode(r: &mut Reader<'de>, cx: &mut DecodeCx<'_, Sheer, A>) -> Result<Self, DecodeError> {
      let _ = <u8 as Decode<'de, Sheer, U8Single, A>>::decode(r, cx)?;
      Ok(Self)
    }
  }

  let id_head = Head::field::<U32Single>(1);
  let u8_ids = StreamIds::list::<U8Single>(2);
  let stream_u8 = |vals: &[u8]| -> Vec<u8> {
    let list = vals.to_vec();
    both_ways(
      |cx| list_len::<U8Single, u8, _, _>(&u8_ids, &list, &Whole, cx),
      |out, cx| write_list::<U8Single, u8, _, _>(&u8_ids, &list, &Whole, out, cx),
    )
  };

  // Streamed zero-sized items: `begin` and `grow` take 0 B, and `close` charges the shared header.
  type UnitPv = packvec::Vec<Unit, DefaultSize>;
  let decode_units =
    |wire: &[u8], policy: DuplicateFieldPolicy, limit: usize| -> Result<UnitPv, DecodeError> {
      let ctx = Context::default().with_common(
        Common::default()
          .with_duplicates(policy)
          .with_limits(Limits::DEFAULT.with_element_memory(limit)),
      );
      let mut cx = DecodeCx::new(&ctx);
      let mut id = None::<u32>;
      let mut slot = Filling::Empty;
      read_fields::<1, _, _>(
        &mut Reader::new(wire),
        &mut cx,
        |key| match key.tag() {
          1 => leaf_form::<U32Single>(key).map(|form| (TestField::F0, form)),
          2 => list_form::<U8Single>(key).map(|form| (TestField::F1, form)),
          _ => None,
        },
        |field, record| match field {
          TestField::F0 => record.value::<U32Single, _>(&mut id),
          TestField::F1 => record.list::<UnitList, U8Single, _, _>(&u8_ids, &mut slot),
          TestField::F2 => unreachable!(),
        },
      )?;
      Ok(close_container::<UnitPv, Unit, _>(slot, 0, &mut cx)?.expect("present"))
    };

  let mut packed_only = id_head.as_bytes().to_vec();
  packed_only.push(7);
  packed_only.extend_from_slice(u8_ids.packed().as_bytes());
  packed_only.extend_from_slice(&written::<UnitList, Vec<u8>>(&vec![1_u8]));
  let header_cost = (0..=128)
    .find(|&limit| decode_units(&packed_only, Refuse, limit).is_ok())
    .expect("packed zero-sized packvec fits within 128 B");
  assert!(header_cost > 0);

  let mut wire = id_head.as_bytes().to_vec();
  wire.push(7);
  let first_at = wire.len();
  wire.extend_from_slice(&stream_u8(&[1, 2]));
  assert_eq!(
    decode_units(&wire, Refuse, header_cost - 1),
    Err(DecodeError::new(DecodeErrorKind::MemoryLimit, first_at))
  );
  assert_eq!(decode_units(&wire, Refuse, header_cost).unwrap().len(), 2);

  // Resumed zero-sized items: packed `[Unit]` pays one header, then two streamed elements resume
  // and grow at 0 B, and `close` charges the final header at `resume_at`, not the 3rd record.
  let mut wire = packed_only;
  let resume_at = wire.len();
  wire.extend_from_slice(&stream_u8(&[2, 3]));
  assert_eq!(
    decode_units(&wire, ProtobufMerge, 2 * header_cost - 1),
    Err(DecodeError::new(DecodeErrorKind::MemoryLimit, resume_at))
  );
  assert_eq!(
    decode_units(&wire, ProtobufMerge, 2 * header_cost)
      .unwrap()
      .len(),
    3
  );
}
