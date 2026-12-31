use std::{
  borrow::Cow,
  cell::Cell,
  collections::{BTreeMap, BTreeSet, VecDeque},
  marker::PhantomData,
  num::NonZeroU32,
  rc::Rc,
  sync::Arc,
};

use brina_family::{fill::Fill, sheet::Sheet, trade::Trade, user::User};
use brina_proto::{
  brina::{self, Brina, Context, Pass, SingleOf, Whole, WriteFields, field::Head},
  codec::PartialEncode,
  error::EncodeError,
  marker::Wire,
  selector::Want,
  source::{Source, distinct, each, entries, joined, shown},
};
use packvec::{Bytes, Utf8Bytes};

type List = SingleOf<Vec<u32>>;
type Map = BTreeMap<Utf8Bytes, Option<u32>>;
type Set = BTreeSet<u32>;

struct Body<M, V> {
  value: V,
  marker: PhantomData<fn() -> M>,
}
impl<M: Wire<Brina>, V> Whole for Body<M, V> {
  type Selector = M::Selector;
}
impl<M: Wire<Brina>, V: PartialEncode<Brina, M>> WriteFields<M::Selector> for Body<M, V> {
  fn write_fields<P: Pass>(&self, _: &M::Selector, pass: &mut P) -> Result<(), P::Stop> {
    let head = Head::field::<M>(1);
    pass.field::<M, _>(&head, Some(&self.value), Want::All)
  }
}
fn whole<M: Wire<Brina>, V: PartialEncode<Brina, M>>(value: V, context: &Context) -> Vec<u8> {
  brina::to_vec(
    &Body::<M, V> {
      value,
      marker: PhantomData,
    },
    context,
  )
  .unwrap()
}
fn sheet_list<V: Source<Brina, List>>(value: V, context: &Context) -> Result<Vec<u8>, EncodeError> {
  let mut memory = [0_u8; 256];
  Ok(
    Sheet::<u32>::encoder(&mut memory[..], context)
      .encode_items(value)?
      .encode_maybe(3_u32)?
      .encode_first(4_u32)?
      .encode_feed(each([5_u32, 6]))?
      .finish()?
      .to_vec(),
  )
}

#[test]
fn sources_in_whole_and_field_encoders() -> Result<(), EncodeError> {
  let context = Context::default();
  let expected_field = brina::to_vec(
    &Sheet::<u32> {
      items: vec![1, 2],
      maybe: 3,
      first: 4,
      feed: vec![5, 6],
    },
    &context,
  )
  .unwrap();
  let expected_whole = whole::<List, _>(vec![1_u32, 2], &context);
  macro_rules! same_list {
    ($source:expr) => {{
      let source = $source;
      assert_eq!(
        sheet_list(source.clone(), &context)?,
        expected_field,
        "field: {}",
        stringify!($source)
      );
      assert_eq!(
        whole::<List, _>(source, &context),
        expected_whole,
        "whole: {}",
        stringify!($source)
      );
    }};
  }
  same_list!([1_u32, 2]);
  same_list!(&[1_u32, 2][..]);
  same_list!(VecDeque::from([1_u32, 2]));
  same_list!(Box::<[u32]>::from([1_u32, 2]));
  same_list!(Rc::<[u32]>::from([1_u32, 2]));
  same_list!(Arc::<[u32]>::from([1_u32, 2]));
  let one = 1_u32;
  let two = 2_u32;
  same_list!([&one, &two]);
  same_list!(each([[1_u32], [2]].into_iter().flatten()));
  same_list!(each([Some(1_u32), None, Some(2)].into_iter().flatten()));

  #[allow(
    clippy::mutable_key_type,
    reason = "Utf8Bytes keys compare by immutable UTF-8 bytes"
  )]
  let mut map = Map::new();
  map.insert("a".into(), Some(1));
  map.insert("b".into(), None);
  let map_source = || entries([("a", Some(1_u32)), ("b", None)]);
  assert_eq!(
    whole::<SingleOf<Map>, _>(&map, &context),
    whole::<SingleOf<Map>, _>(map_source(), &context)
  );
  let expected = Sheet::<Map> {
    items: vec![],
    maybe: map.clone(),
    first: map,
    feed: vec![],
  };
  let expected_bytes = brina::to_vec(&expected, &context).unwrap();
  let mut memory = [0_u8; 512];
  let actual = Sheet::<Map>::encoder(&mut memory[..], &context)
    .encode_items(Vec::<Map>::new())?
    .encode_maybe(map_source())?
    .encode_first(map_source())?
    .encode_feed(each([] as [Map; 0]))?
    .finish()?;
  assert_eq!(actual, expected_bytes, "entries in a field encoder");

  let set = Set::from([1_u32, 2]);
  assert_eq!(
    whole::<SingleOf<Set>, _>(&set, &context),
    whole::<SingleOf<Set>, _>(distinct([1_u32, 2]), &context)
  );
  let expected = Sheet::<Set> {
    items: vec![],
    maybe: set.clone(),
    first: set,
    feed: vec![],
  };
  let expected_bytes = brina::to_vec(&expected, &context).unwrap();
  let mut memory = [0_u8; 512];
  let actual = Sheet::<Set>::encoder(&mut memory[..], &context)
    .encode_items(Vec::<Set>::new())?
    .encode_maybe(distinct([1_u32, 2]))?
    .encode_first(distinct([1_u32, 2]))?
    .encode_feed(each([] as [Set; 0]))?
    .finish()?;
  assert_eq!(actual, expected_bytes, "distinct in a field encoder");

  type Text = SingleOf<Utf8Bytes>;
  assert_eq!(
    whole::<Text, _>("Ada", &context),
    whole::<Text, _>(joined(["A", "a"], "d"), &context)
  );
  assert_eq!(
    whole::<Text, _>("Ada", &context),
    whole::<Text, _>(shown(format_args!("{}{}", "A", "da")), &context)
  );
  let expected = User {
    id: 1,
    name: "Ada".into(),
    nick: None,
    admin: true,
  };
  let expected_bytes = brina::to_vec(&expected, &context).unwrap();
  let mut memory = [0_u8; 64];
  let actual = User::encoder(&mut memory[..], &context)
    .encode_id(1_u32)?
    .encode_name(joined(["A", "a"], "d"))?
    .encode_admin(true)?
    .finish()?;
  assert_eq!(actual, expected_bytes, "joined in a field encoder");
  let mut memory = [0_u8; 64];
  let actual = User::encoder(&mut memory[..], &context)
    .encode_id(1_u32)?
    .encode_name(shown(format_args!("{}{}", "A", "da")))?
    .encode_admin(true)?
    .finish()?;
  assert_eq!(actual, expected_bytes, "shown in a field encoder");
  assert_eq!(
    whole::<SingleOf<Bytes>, _>(&b"abc"[..], &context),
    whole::<SingleOf<Bytes>, _>(joined([&b"a"[..], &b"c"[..]], &b"b"[..]), &context)
  );
  Ok(())
}

#[derive(Debug)]
struct Changing {
  rounds: Rc<Cell<usize>>,
  index: usize,
  len: usize,
  started: bool,
}
impl Clone for Changing {
  fn clone(&self) -> Self {
    Self {
      rounds: self.rounds.clone(),
      index: 0,
      len: 0,
      started: false,
    }
  }
}
impl Iterator for Changing {
  type Item = u32;
  fn next(&mut self) -> Option<u32> {
    if !self.started {
      let n = self.rounds.get();
      self.rounds.set(n + 1);
      self.len = if n == 0 { 1 } else { 2 };
      self.started = true;
    }
    if self.index == self.len {
      None
    } else {
      self.index += 1;
      Some(self.index as u32)
    }
  }
}

#[test]
fn changed_count_between_passes() {
  let context = Context::default();
  let rounds = Rc::new(Cell::new(0));
  let changing = Changing {
    rounds: rounds.clone(),
    index: 0,
    len: 0,
    started: false,
  };
  let result = sheet_list(each(changing), &context);
  assert!(matches!(result, Err(EncodeError::SizeMismatch)));
  assert!(rounds.get() >= 2);
}

#[test]
fn stream_and_nullable_sheet() -> Result<(), EncodeError> {
  use std::alloc::System;
  let context = Context::default();
  let user = User {
    id: 7,
    name: "Ada".into(),
    nick: None,
    admin: true,
  };
  for count in [0, 2] {
    let mut items = Vec::new_in(System);
    items.push(user.clone());
    let mut feed = Vec::new_in(System);
    for _ in 0..count {
      feed.push(user.clone());
    }
    let value = Sheet {
      items,
      maybe: user.clone(),
      first: user.clone(),
      feed,
    };
    let expected = brina::to_vec(&value, &context).unwrap();
    let allocator = System;
    let mut memory = [0_u8; 512];
    let actual = Sheet::<User>::encoder_in(&mut memory[..], &context, &allocator)
      .encode_items(each(value.items.iter()))?
      .encode_maybe(&value.maybe)?
      .encode_first(&value.first)?
      .encode_feed(each(value.feed.iter()))?
      .finish()?;
    assert_eq!(actual, expected, "empty and nonempty stream");
  }

  let value = Sheet::<Option<u32>> {
    items: vec![Some(1), None],
    maybe: None,
    first: 5,
    feed: vec![Some(2), None],
  };
  let expected = brina::to_vec(&value, &context).unwrap();
  let mut memory = [0_u8; 256];
  let actual = Sheet::<Option<u32>>::encoder(&mut memory[..], &context)
    .encode_items(each(value.items.iter().copied()))?
    .encode_first(value.first)?
    .encode_feed(each(value.feed.iter().copied()))?
    .finish()?;
  assert_eq!(actual, expected, "nullable maybe omitted");
  Ok(())
}

#[derive(Debug)]
struct SameLengthCount {
  rounds: Rc<Cell<usize>>,
  index: usize,
  second: bool,
  started: bool,
}
impl Clone for SameLengthCount {
  fn clone(&self) -> Self {
    Self {
      rounds: self.rounds.clone(),
      index: 0,
      second: false,
      started: false,
    }
  }
}
impl Iterator for SameLengthCount {
  type Item = u32;
  fn next(&mut self) -> Option<u32> {
    if !self.started {
      self.second = self.rounds.get() > 0;
      self.rounds.set(self.rounds.get() + 1);
      self.started = true;
    }
    let values: &[u32] = if self.second { &[1, 128] } else { &[1 << 21] };
    let value = values.get(self.index).copied();
    if value.is_some() {
      self.index += 1;
    }
    value
  }
}

#[test]
fn stream_count_changes_with_same_byte_length() {
  let context = Context::default();
  let rounds = Rc::new(Cell::new(0));
  let changing = SameLengthCount {
    rounds: rounds.clone(),
    index: 0,
    second: false,
    started: false,
  };
  let mut memory = [0_u8; 256];
  let result = (|| {
    Sheet::<u32>::encoder(&mut memory[..], &context)
      .encode_items([] as [u32; 0])?
      .encode_maybe(3_u32)?
      .encode_first(4_u32)?
      .encode_feed(each(changing))?
      .finish()
      .map(|_| ())
  })();
  assert!(
    matches!(result, Err(EncodeError::SizeMismatch)),
    "one long record and two short records have the same length"
  );
  assert_eq!(rounds.get(), 2, "one walk in each pass");
}

fn user_name<V: Source<Brina, SingleOf<Utf8Bytes>>>(
  value: V,
  context: &Context,
) -> Result<Vec<u8>, EncodeError> {
  let mut memory = [0_u8; 128];
  Ok(
    User::encoder(&mut memory[..], context)
      .encode_id(NonZeroU32::new(1).unwrap())?
      .encode_name(value)?
      .encode_admin(true)?
      .finish()?
      .to_vec(),
  )
}
fn trade_raw<V: Source<Brina, SingleOf<Bytes>>>(
  value: V,
  context: &Context,
) -> Result<Vec<u8>, EncodeError> {
  let mut memory = [0_u8; 256];
  Ok(
    Trade::encoder(&mut memory[..], context)
      .encode_id(1_u32)?
      .encode_fills([] as [Fill; 0])?
      .encode_marks([] as [u32; 0])?
      .encode_tags([] as [Option<Utf8Bytes>; 0])?
      .encode_raw(value)?
      .encode_next(None::<&Trade>)?
      .finish()?
      .to_vec(),
  )
}

#[test]
fn scalar_text_and_bytes_sources() -> Result<(), EncodeError> {
  let context = Context::default();
  type Text = SingleOf<Utf8Bytes>;
  type Raw = SingleOf<Bytes>;
  let expected_name = brina::to_vec(
    &User {
      id: 1,
      name: "Ada".into(),
      nick: None,
      admin: true,
    },
    &context,
  )
  .unwrap();
  let expected_text = whole::<Text, _>("Ada", &context);
  macro_rules! same_text {
    ($source:expr) => {{
      let value = $source;
      assert_eq!(
        user_name(value.clone(), &context)?,
        expected_name,
        "field: {}",
        stringify!($source)
      );
      assert_eq!(
        whole::<Text, _>(value, &context),
        expected_text,
        "whole: {}",
        stringify!($source)
      );
    }};
  }
  same_text!(String::from("Ada"));
  same_text!(Box::<str>::from("Ada"));
  same_text!(Rc::<str>::from("Ada"));
  same_text!(Arc::<str>::from("Ada"));
  same_text!(Cow::<str>::Borrowed("Ada"));
  same_text!(Utf8Bytes::copy_from_str("Ada"));
  same_text!(joined(["A", "a"], "d"));

  let expected_raw = brina::to_vec(
    &Trade {
      id: 1,
      fills: vec![],
      marks: vec![],
      tags: vec![],
      raw: Bytes::copy_from_slice(b"abc"),
      next: None,
    },
    &context,
  )
  .unwrap();
  let expected_bytes = whole::<Raw, _>(&b"abc"[..], &context);
  macro_rules! same_raw {
    ($source:expr) => {{
      let value = $source;
      assert_eq!(
        trade_raw(value.clone(), &context)?,
        expected_raw,
        "field: {}",
        stringify!($source)
      );
      assert_eq!(
        whole::<Raw, _>(value, &context),
        expected_bytes,
        "whole: {}",
        stringify!($source)
      );
    }};
  }
  same_raw!(*b"abc");
  same_raw!(vec![b'a', b'b', b'c']);
  same_raw!(Box::<[u8]>::from(*b"abc"));
  same_raw!(Rc::<[u8]>::from(*b"abc"));
  same_raw!(Bytes::copy_from_slice(b"abc"));
  same_raw!(joined([&b"a"[..], &b"c"[..]], &b"b"[..]));
  Ok(())
}

#[test]
fn nested_each_as_message_value() -> Result<(), EncodeError> {
  let context = Context::default();
  let inner = vec![1_u32, 2];
  let expected = Sheet::<Vec<u32>> {
    items: vec![],
    maybe: inner.clone(),
    first: inner,
    feed: vec![],
  };
  let expected_bytes = brina::to_vec(&expected, &context).unwrap();
  let mut memory = [0_u8; 256];
  let actual = Sheet::<Vec<u32>>::encoder(&mut memory[..], &context)
    .encode_items(each([] as [Vec<u32>; 0]))?
    .encode_maybe(each([[1_u32], [2]].into_iter().flatten()))?
    .encode_first(each([Some(1_u32), Some(2)].into_iter().flatten()))?
    .encode_feed(each([] as [Vec<u32>; 0]))?
    .finish()?;
  assert_eq!(actual, expected_bytes);
  let nested = each([each([[1_u32], [2]].into_iter().flatten())]);
  assert_eq!(
    whole::<SingleOf<Vec<Vec<u32>>>, _>(vec![vec![1, 2]], &context),
    whole::<SingleOf<Vec<Vec<u32>>>, _>(nested, &context)
  );
  Ok(())
}

#[test]
fn all_eager_shapes_at_a_message_field() -> Result<(), EncodeError> {
  use brina_family::user::{PartialUser, PartialUserRef, UserRef, UserSelector};
  let context = Context::default();
  let user = User {
    id: 7,
    name: "Ada".into(),
    nick: None,
    admin: true,
  };
  let body = brina::to_vec(&user, &context).unwrap();
  let loan: UserRef<'_> = brina::decode(&body, &context).unwrap();
  let part: PartialUser = brina::partial_decode(&body, &UserSelector::ALL, &context).unwrap();
  let part_loan: PartialUserRef<'_> =
    brina::partial_decode(&body, &UserSelector::ALL, &context).unwrap();
  let expected = Sheet::<User> {
    items: vec![],
    maybe: user.clone(),
    first: user.clone(),
    feed: vec![],
  };
  let expected_bytes = brina::to_vec(&expected, &context).unwrap();
  assert_eq!(expected_bytes, b"\x0b\x01\x00\x12\x09\x08\x07\x12\x03Ada\x20\x01\x1a\x09\x08\x07\x12\x03Ada\x20\x01\x23\x01\x00");
  macro_rules! check {
    ($source:expr) => {{
      let mut memory = [0_u8; 256];
      let bytes = Sheet::<User>::encoder(&mut memory[..], &context)
        .encode_items(each([] as [&User; 0]))?
        .encode_maybe($source)?
        .encode_first(&user)?
        .encode_feed(each([] as [&User; 0]))?
        .finish()?;
      assert_eq!(bytes, expected_bytes, "{}", stringify!($source));
    }};
  }
  check!(&user);
  check!(&loan);
  check!(user.clone());
  check!(loan);
  // A part is written by itself, and the encoder of a whole sheet takes none.
  assert_eq!(brina::to_vec(&part, &context).unwrap(), body);
  assert_eq!(brina::to_vec(&part_loan, &context).unwrap(), body);
  Ok(())
}
