//! Equivalent sources, including projections and both container deliveries.
use brina_family::user::{User, UserIndex, UserSelector};
use brina_proto::{
  brina::{
    Body, Brina, Context, Out, Reader, SingleOf, ValueOf,
    field::{self, Head},
    stream::{self, StreamIds},
    to_vec,
  },
  codec::{Decode, EachEntry, EachRef, Encode, PartialEncode, Select, Whole},
  context::{DecodeCx, SizeCx, WriteCx},
  error::{DecodeErrorKind, EncodeError},
  marker::Wire,
  source::{distinct, each, entries, joined, shown},
};
use std::{
  borrow::Cow,
  cell::Cell,
  collections::{BTreeMap, BTreeSet, VecDeque},
  num::NonZeroU32,
  rc::Rc,
  sync::Arc,
};

type List<T> = SingleOf<Vec<T>>;
type Text = SingleOf<String>;
type Bytes = SingleOf<packvec::Bytes>;
fn bytes<M: Wire<Brina>>(value: impl Encode<Brina, M>) -> Vec<u8> {
  let context = Context::default();
  let mut sizes = SizeCx::new(&context);
  let len = value.encoded_len(&mut sizes);
  let mut memory = vec![0; len];
  let mut write = WriteCx::after(sizes).unwrap();
  let actual = Out::fill(&mut memory[..], |out| {
    value.encode(out, &mut write)?;
    write.finish()
  })
  .unwrap()
  .len();
  assert_eq!(actual, len);
  memory
}
fn projected<M: Wire<Brina>>(value: impl PartialEncode<Brina, M>, sel: &M::Selector) -> Vec<u8> {
  let context = Context::default();
  let mut sizes = SizeCx::new(&context);
  let len = value.partial_encoded_len(sel, &mut sizes);
  let mut memory = vec![0; len];
  let mut write = WriteCx::after(sizes).unwrap();
  let actual = Out::fill(&mut memory[..], |out| {
    value.partial_encode(sel, out, &mut write)?;
    write.finish()
  })
  .unwrap()
  .len();
  assert_eq!(actual, len);
  memory
}
fn stream_list<M, E, L>(list: &L, sel: Option<&M::Selector>) -> Vec<u8>
where
  M: Wire<Brina>,
  E: PartialEncode<Brina, M>,
  L: EachRef<E>,
{
  let ids = StreamIds::list::<M>(7);
  let context = Context::default();
  let mut sizes = SizeCx::new(&context);
  let n = match sel {
    Some(sel) => stream::list_len::<M, E, _, _>(&ids, list, &Select(sel), &mut sizes),
    None => stream::list_len::<M, E, _, _>(&ids, list, &Whole, &mut sizes),
  };
  let mut memory = vec![0; n];
  let mut write = WriteCx::after(sizes).unwrap();
  let actual = Out::fill(&mut memory[..], |out| {
    match sel {
      Some(sel) => stream::write_list::<M, E, _, _>(&ids, list, &Select(sel), out, &mut write)?,
      None => stream::write_list::<M, E, _, _>(&ids, list, &Whole, out, &mut write)?,
    }
    write.finish()
  })
  .unwrap()
  .len();
  assert_eq!(n, actual);
  memory
}
fn stream_map<KM, VM, K, V, C>(map: &C, sel: Option<&VM::Selector>) -> Vec<u8>
where
  KM: Wire<Brina>,
  VM: Wire<Brina>,
  K: Encode<Brina, KM>,
  V: PartialEncode<Brina, VM>,
  C: EachEntry<K, V>,
{
  let ids = StreamIds::map(7);
  let context = Context::default();
  let mut sizes = SizeCx::new(&context);
  let n = match sel {
    Some(sel) => stream::map_len::<KM, VM, K, V, _, _>(&ids, map, &Select(sel), &mut sizes),
    None => stream::map_len::<KM, VM, K, V, _, _>(&ids, map, &Whole, &mut sizes),
  };
  let mut memory = vec![0; n];
  let mut write = WriteCx::after(sizes).unwrap();
  let actual = Out::fill(&mut memory[..], |out| {
    match sel {
      Some(sel) => {
        stream::write_map::<KM, VM, K, V, _, _>(&ids, map, &Select(sel), out, &mut write)?
      }
      None => stream::write_map::<KM, VM, K, V, _, _>(&ids, map, &Whole, out, &mut write)?,
    }
    write.finish()
  })
  .unwrap()
  .len();
  assert_eq!(n, actual);
  memory
}
struct Field<M, V> {
  value: V,
  marker: core::marker::PhantomData<M>,
}
impl<M: Wire<Brina>, V: Encode<Brina, M>> Body for Field<M, V> {
  fn body_len(&self, cx: &mut SizeCx<'_, Brina>) -> usize {
    field::len::<M, V, _>(&Head::field::<M>(1), Some(&self.value), &Whole, cx)
  }
  fn encode_body(&self, out: &mut Out<'_>, cx: &mut WriteCx<'_, Brina>) -> Result<(), EncodeError> {
    field::put::<M, V, _>(&Head::field::<M>(1), Some(&self.value), &Whole, out, cx)
  }
}
fn message<M: Wire<Brina>, V: Encode<Brina, M>>(value: V) -> Vec<u8> {
  to_vec(
    &Field::<M, V> {
      value,
      marker: core::marker::PhantomData,
    },
    &Context::default(),
  )
  .unwrap()
}
macro_rules! same { ($m:ty; $first:expr, $($more:expr),+ $(,)?) => {{ let want = bytes::<$m>($first); $(assert_eq!(bytes::<$m>($more), want, "{}", stringify!($more));)+ }}; }

#[test]
fn source_equivalences() {
  let (x, y) = (1_u32, 300_u32);
  same!(List<u32>; vec![x,y], &vec![x,y], &&[x,y][..], [x,y], [&x,&y], &[&x,&y][..], vec![&x,&y], Box::<[u32]>::from([x,y]), VecDeque::from([x,y]), Rc::<[u32]>::from([x,y]), Arc::new(vec![x,y]), each([x,y]), each(&[x,y]));
  same!(List<u32>; vec![x,y], each([[x],[y]].iter().flatten()), each([&[x][..], &[y]].into_iter().flatten()), each(vec![vec![x],vec![y]].into_iter().flatten()), each([Some(x),None,Some(y)].into_iter().flatten()), each([[Some([x])],[Some([y])]].iter().flatten().flatten().flatten()));
  same!(List<Vec<u32>>; vec![vec![x,y]], each([each([[x],[y]].into_iter().flatten())]));
  same!(List<Option<String>>; vec![Some("a".to_string()), None], [Some("a"), None], each([Some(Cow::Borrowed("a")), None]));
  same!(SingleOf<Option<u32>>; Some(x), &Some(x), Some(&x));
  same!(SingleOf<u32>; x, &x, u32::from(1_u8), NonZeroU32::new(1).unwrap(), Box::new(x), Rc::new(x));
  same!(Text; "a, b", String::from("a, b"), &String::from("a, b"), Box::<str>::from("a, b"), Arc::<str>::from("a, b"), Cow::Borrowed("a, b"), packvec::Utf8Bytes::copy_from_str("a, b"), joined(["a","b"], ", "), joined(vec![String::from("a"), "b".into()], ", "), shown(format_args!("{}, {}", 'a','b')));
  same!(Text; "", joined([] as [&str;0], "x"));
  same!(Text; "α/β", joined(["α","β"], "/"));
  same!(Bytes; [1_u8,2,3], &[1_u8,2,3][..], vec![1_u8,2,3], Box::<[u8]>::from([1,2,3]), Rc::<[u8]>::from([1,2,3]), joined([&[1_u8][..], &[2,3]], b""), packvec::Bytes::copy_from_slice(&[1,2,3]));
  same!(Bytes; [1_u8,9,2], joined([&[1_u8][..], &[2]], &[9][..]));
  same!(SingleOf<BTreeSet<u32>>; BTreeSet::from([x,y]), distinct([x,y]), distinct(&[x,y]), distinct(BTreeMap::from([(x,"a"),(y,"b")]).keys()));
  assert_eq!(
    message::<List<u32>, _>(each([x, y])),
    message::<List<u32>, _>(vec![x, y])
  );
  assert_eq!(
    message::<SingleOf<BTreeSet<u32>>, _>(distinct([x, y])),
    message::<SingleOf<BTreeSet<u32>>, _>(BTreeSet::from([x, y]))
  );
  assert_eq!(
    message::<Text, _>(joined(["a", "b"], ", ")),
    message::<Text, _>("a, b")
  );
  assert_eq!(
    message::<Text, _>(shown(format_args!("{}", 42))),
    message::<Text, _>("42")
  );
  assert_eq!(
    message::<Bytes, _>(joined([&[1_u8][..], &[2]], b"")),
    message::<Bytes, _>([1_u8, 2])
  );
  let pairs = [(x, "a"), (y, "b")];
  same!(SingleOf<BTreeMap<u32,String>>; BTreeMap::from([(x,"a"),(y,"b")]), vec![(x,"a"),(y,"b")], entries(pairs), entries(&pairs), entries(pairs.iter().map(|(k,v)| (k,*v))), entries([x,y].into_iter().zip(["a","b"])));
  assert_eq!(
    message::<SingleOf<BTreeMap<u32, String>>, _>(entries(&pairs)),
    message::<SingleOf<BTreeMap<u32, String>>, _>(pairs.to_vec())
  );
  same!(SingleOf<BTreeMap<u32,Option<u32>>>; BTreeMap::from([(x,Some(y)),(y,None)]), entries([(x,Some(y)),(y,None)]));
  let list_wire = bytes::<List<u32>>([x, y]);
  let mut reader = Reader::new(&list_wire);
  let decoded: Vec<u32> = <Vec<u32> as Decode<Brina, List<u32>>>::decode(
    &mut reader,
    &mut DecodeCx::new(&Context::default()),
  )
  .unwrap();
  assert_eq!(decoded, [x, y]);
  let duplicated_set = bytes::<SingleOf<BTreeSet<u32>>>(distinct([x, x]));
  let mut reader = Reader::new(&duplicated_set);
  let error = <BTreeSet<u32> as Decode<Brina, SingleOf<BTreeSet<u32>>>>::decode(
    &mut reader,
    &mut DecodeCx::new(&Context::default()),
  )
  .unwrap_err();
  assert_eq!(error.kind(), DecodeErrorKind::DuplicateElement);
  let duplicated_map = bytes::<SingleOf<BTreeMap<u32, String>>>(entries([(x, "a"), (x, "b")]));
  let mut reader = Reader::new(&duplicated_map);
  let error = <BTreeMap<u32, String> as Decode<Brina, SingleOf<BTreeMap<u32, String>>>>::decode(
    &mut reader,
    &mut DecodeCx::new(&Context::default()),
  )
  .unwrap_err();
  assert_eq!(error.kind(), DecodeErrorKind::DuplicateKey);
  let set_wire = bytes::<SingleOf<BTreeSet<u32>>>(BTreeSet::from([x, y]));
  let mut reader = Reader::new(&set_wire);
  let decoded: Vec<u32> = <Vec<u32> as Decode<Brina, SingleOf<BTreeSet<u32>>>>::decode(
    &mut reader,
    &mut DecodeCx::new(&Context::default()),
  )
  .unwrap();
  assert_eq!(decoded, [x, y]);
  let once: Vec<_> = BTreeMap::from([(x, "a"), (y, "b")]).into_keys().collect();
  same!(List<u32>; vec![x,y], each(once));
  let u = |id| User {
    id,
    name: "Ada".into(),
    nick: None,
    admin: true,
  };
  let users = vec![u(1), u(300)];
  same!(SingleOf<User>; users[0].clone(), &users[0], Box::new(users[0].clone()), Rc::new(users[0].clone()));
  same!(List<User>; users.clone(), [&users[0], &users[1]], each(users.iter()));
  let sel = UserSelector::of(&[UserIndex::Id]);
  assert_eq!(
    projected::<ValueOf<Vec<User>>>(each(users.iter()), &sel),
    projected::<ValueOf<Vec<User>>>(&users, &sel)
  );
  assert_ne!(
    projected::<ValueOf<Vec<User>>>(&users, &sel),
    bytes::<List<User>>(&users)
  );
  let user_pairs = [(1_u32, users[0].clone()), (2, users[1].clone())];
  type UserMap = SingleOf<BTreeMap<u32, User>>;
  assert_eq!(
    projected::<UserMap>(entries(&user_pairs), &sel),
    projected::<UserMap>(user_pairs.to_vec(), &sel)
  );
  assert_eq!(
    stream_list::<SingleOf<u32>, u32, _>(
      &each([vec![1_u32], vec![2, 3]].into_iter().flatten()),
      None
    ),
    stream_list::<SingleOf<u32>, u32, _>(&vec![1, 2, 3], None)
  );
  assert_eq!(
    stream_list::<SingleOf<User>, &User, _>(&each(users.iter()), Some(&sel)),
    stream_list::<SingleOf<User>, User, _>(&users, Some(&sel))
  );
  assert_eq!(
    stream_map::<SingleOf<u32>, SingleOf<User>, u32, User, _>(&entries(&user_pairs), Some(&sel)),
    stream_map::<SingleOf<u32>, SingleOf<User>, u32, User, _>(&user_pairs.to_vec(), Some(&sel))
  );
}

struct Changing<'a> {
  clones: &'a Cell<usize>,
  phase: usize,
  at: usize,
  same_width: bool,
  change_count: bool,
}
impl Clone for Changing<'_> {
  fn clone(&self) -> Self {
    let phase = self.clones.get();
    self.clones.set(phase + 1);
    Self {
      clones: self.clones,
      phase,
      at: 0,
      same_width: self.same_width,
      change_count: self.change_count,
    }
  }
}
impl Iterator for Changing<'_> {
  type Item = &'static str;
  fn next(&mut self) -> Option<Self::Item> {
    let count = if self.change_count && self.phase != 0 {
      2
    } else {
      1
    };
    if self.at >= count {
      return None;
    }
    self.at += 1;
    Some(if self.phase == 0 {
      "a"
    } else if self.same_width {
      "b"
    } else {
      "longer"
    })
  }
}
fn changing(same_width: bool, change_count: bool) -> Result<Vec<u8>, EncodeError> {
  let clones = Cell::new(0);
  let source = each(Changing {
    clones: &clones,
    phase: 0,
    at: 0,
    same_width,
    change_count,
  });
  let context = Context::default();
  let mut sizes = SizeCx::new(&context);
  <_ as Encode<Brina, List<String>>>::encoded_len(&source, &mut sizes);
  let mut write = WriteCx::after(sizes)?;
  let mut memory = [0_u8; 256];
  Out::fill(&mut memory[..], |out| {
    <_ as Encode<Brina, List<String>>>::encode(&source, out, &mut write)?;
    write.finish()
  })
  .map(|written| written.to_vec())
}
struct IgnoresFormatterError;
impl std::fmt::Display for IgnoresFormatterError {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    let _ = f.write_str("does not fit");
    Ok(())
  }
}
#[test]
fn changed_lengths_counts_and_display_errors_are_reported() {
  assert_eq!(changing(false, false), Err(EncodeError::SizeMismatch));
  assert_eq!(changing(true, true), Err(EncodeError::SizeMismatch));
  // Equal-length replacement has the same measured form and cannot be detected by a size check.
  assert_eq!(changing(true, false).unwrap(), bytes::<List<String>>(["b"]));
  let context = Context::default();
  let mut memory = [0_u8; 1];
  let error = Out::fill(&mut memory[..], |out| {
    <_ as Encode<Brina, Text>>::encode(
      &shown(IgnoresFormatterError),
      out,
      &mut WriteCx::new(&context),
    )
  })
  .unwrap_err();
  assert!(matches!(error, EncodeError::NoRoom(_)));
}

struct EqualAggregate<'a> {
  clones: &'a Cell<usize>,
  phase: usize,
  at: usize,
  count_mismatch: bool,
}
impl Clone for EqualAggregate<'_> {
  fn clone(&self) -> Self {
    let phase = self.clones.get();
    self.clones.set(phase + 1);
    Self {
      clones: self.clones,
      phase,
      at: 0,
      count_mismatch: self.count_mismatch,
    }
  }
}
impl Iterator for EqualAggregate<'_> {
  type Item = &'static str;
  fn next(&mut self) -> Option<Self::Item> {
    let items: &[&str] = if self.phase == 0 {
      &["a"]
    } else if self.count_mismatch && self.phase >= 2 {
      &[""]
    } else {
      &["", ""]
    };
    let result = items.get(self.at).copied();
    self.at += usize::from(result.is_some());
    result
  }
}
fn equal_aggregate(count_mismatch: bool) -> Result<Vec<u8>, EncodeError> {
  let clones = Cell::new(0);
  let source = each(EqualAggregate {
    clones: &clones,
    phase: 0,
    at: 0,
    count_mismatch,
  });
  let context = Context::default();
  let mut sizes = SizeCx::new(&context);
  <_ as Encode<Brina, List<String>>>::encoded_len(&source, &mut sizes);
  let mut write = WriteCx::after(sizes)?;
  let mut memory = [0_u8; 32];
  Out::fill(&mut memory[..], |out| {
    <_ as Encode<Brina, List<String>>>::encode(&source, out, &mut write)?;
    write.finish()
  })
  .map(|written| written.to_vec())
}
#[test]
fn equal_aggregate_and_write_pass_count() {
  let one = bytes::<List<String>>(["a"]);
  let two = bytes::<List<String>>(["", ""]);
  assert_eq!(one, [3, 1, 1, b'a']);
  assert_eq!(two, [3, 2, 0, 0]);
  assert_eq!(equal_aggregate(false).unwrap(), two);
  assert_eq!(equal_aggregate(true), Err(EncodeError::SizeMismatch));
}
