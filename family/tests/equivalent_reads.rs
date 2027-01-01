use std::{
  borrow::Cow,
  collections::{BTreeMap, BTreeSet, HashMap},
  rc::Rc,
  sync::Arc,
};

#[path = "../../brina-proto/tests/allocators/heap.rs"]
#[allow(dead_code)]
mod heap;

use brina_family::{
  fill::Fill,
  price::Price,
  trade::{Trade, TradeRef},
  user::{User, UserRef},
};
use brina_proto::{
  alloc::Allocator,
  codec::{Decode, Encode},
  context::{Common, DecodeCx, SizeCx, WriteCx},
  error::{DecodeError, DecodeErrorKind},
  limits::Limits,
  marker::Wire,
  sheer::{Context, Out, Reader, Sheer, SingleOf},
};
use packvec::{Bytes, Utf8Bytes};

fn bytes<M: Wire<Sheer>, V: Encode<Sheer, M> + ?Sized>(value: &V, context: &Context) -> Vec<u8> {
  let mut size = SizeCx::new(context);
  let len = value.encoded_len(&mut size);
  let mut memory = vec![0; len];
  let mut write = WriteCx::after(size).unwrap();
  Out::fill(&mut memory[..], |out| {
    value.encode(out, &mut write)?;
    write.finish()
  })
  .unwrap();
  memory
}
fn read<'de, M: Wire<Sheer>, T: Decode<'de, Sheer, M, A>, A: Allocator>(
  input: &'de [u8],
  context: &Context,
  alloc: A,
) -> Result<T, DecodeError> {
  T::decode(
    &mut Reader::new(input),
    &mut DecodeCx::new_in(context, alloc),
  )
}

#[test]
fn equivalent_read_targets() {
  let context = Context::default();
  type Text = SingleOf<String>;
  let input = bytes::<Text, _>("Ada", &context);
  let borrowed: &str = read::<Text, _, _>(&input, &context, std::alloc::Global).unwrap();
  let owned: String = read::<Text, _, _>(&input, &context, std::alloc::Global).unwrap();
  let boxed: Box<str> = read::<Text, _, _>(&input, &context, std::alloc::Global).unwrap();
  let rc: Rc<str> = read::<Text, _, _>(&input, &context, std::alloc::Global).unwrap();
  let arc: Arc<str> = read::<Text, _, _>(&input, &context, std::alloc::Global).unwrap();
  let cow: Cow<'_, str> = read::<Text, _, _>(&input, &context, std::alloc::Global).unwrap();
  let packed: Utf8Bytes = read::<Text, _, _>(&input, &context, std::alloc::Global).unwrap();
  assert_eq!(
    (
      borrowed,
      owned.as_str(),
      &*boxed,
      &*rc,
      &*arc,
      &*cow,
      packed.as_str()
    ),
    ("Ada", "Ada", "Ada", "Ada", "Ada", "Ada", "Ada")
  );
  assert_eq!(
    borrowed.as_ptr(),
    input[1..].as_ptr(),
    "text is lent from its input"
  );

  type Texts = SingleOf<Vec<String>>;
  let input = bytes::<Texts, _>(&["a", "b"], &context);
  let strings: Vec<&str> = read::<Texts, _, _>(&input, &context, std::alloc::Global).unwrap();
  let cows: Vec<Cow<'_, str>> = read::<Texts, _, _>(&input, &context, std::alloc::Global).unwrap();
  let boxed: Box<[Cow<'_, str>]> =
    read::<Texts, _, _>(&input, &context, std::alloc::Global).unwrap();
  let array: [&str; 2] = read::<Texts, _, _>(&input, &context, std::alloc::Global).unwrap();
  assert_eq!(strings, ["a", "b"]);
  assert_eq!(&*boxed, &cows[..]);
  assert_eq!(array, ["a", "b"]);

  type Map = SingleOf<BTreeMap<u32, String>>;
  let input = bytes::<Map, _>(&vec![(1_u32, "a"), (2, "b")], &context);
  let pairs: Vec<(u32, &str)> = read::<Map, _, _>(&input, &context, std::alloc::Global).unwrap();
  let map: HashMap<u32, String> = read::<Map, _, _>(&input, &context, std::alloc::Global).unwrap();
  assert_eq!(pairs, [(1, "a"), (2, "b")]);
  assert_eq!(map.get(&2).map(String::as_str), Some("b"));

  type Set = SingleOf<BTreeSet<u32>>;
  let input = bytes::<Set, _>(&BTreeSet::from([1_u32, 2]), &context);
  let values: Vec<u32> = read::<Set, _, _>(&input, &context, std::alloc::Global).unwrap();
  assert_eq!(values, [1, 2]);

  let value = User {
    id: 7,
    name: "Ada".into(),
    nick: None,
    admin: true,
  };
  let input = bytes::<SingleOf<User>, _>(&value, &context);
  let owned: User = read::<SingleOf<User>, _, _>(&input, &context, std::alloc::Global).unwrap();
  let boxed: Box<User> =
    read::<SingleOf<User>, _, _>(&input, &context, std::alloc::Global).unwrap();
  let shared: Rc<User> =
    read::<SingleOf<User>, _, _>(&input, &context, std::alloc::Global).unwrap();
  let loan: UserRef<'_> =
    read::<SingleOf<User>, _, _>(&input, &context, std::alloc::Global).unwrap();
  assert_eq!(
    (owned, *boxed, &*shared),
    (value.clone(), value.clone(), &value)
  );
  assert_eq!((loan.id(), loan.name(), loan.admin()), (7, "Ada", true));
  assert!(loan.name().as_ptr().addr() >= input.as_ptr().addr());
  assert!(loan.name().as_ptr().addr() + loan.name().len() <= input.as_ptr().addr() + input.len());
}

#[test]
fn marked_loan_allocator_and_budget() {
  let context = Context::default();
  let value = Trade {
    id: 1,
    fills: vec![Fill {
      price: Price {
        mantissa: 7,
        exponent: None,
      },
      note: "a".into(),
      tag: None,
    }],
    marks: vec![],
    tags: vec![],
    raw: Bytes::new(),
    next: None,
  };
  let input = bytes::<SingleOf<Trade>, _>(&value, &context);
  let arena = heap::Arena::granting(0);
  let error = heap::without_heap(|| {
    read::<SingleOf<Trade>, TradeRef<'_, &heap::Arena>, _>(&input, &context, &arena)
  })
  .err()
  .unwrap();
  assert_eq!(error.kind(), DecodeErrorKind::OutOfMemory);
  assert!(arena.asked() > 0, "the supplied allocator was asked");

  let arena = heap::Arena::granting(0);
  let limited = Context::default()
    .with_common(Common::default().with_limits(Limits::DEFAULT.with_element_memory(0)));
  let error = heap::without_heap(|| {
    read::<SingleOf<Trade>, TradeRef<'_, &heap::Arena>, _>(&input, &limited, &arena)
  })
  .err()
  .unwrap();
  assert_eq!(error.kind(), DecodeErrorKind::MemoryLimit);
  assert_eq!(arena.asked(), 0, "the limit is checked before allocation");
}
