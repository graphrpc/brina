use std::alloc::System;

use brina_family::{
  fill::{Fill, FillIndex, FillRef, FillSelector, PartialFill, PartialFillRef},
  price::Price,
  trade::{PartialTrade, PartialTradeRef, Trade, TradeIndex, TradeRef, TradeSelector},
  user::{PartialUser, PartialUserRef, User, UserIndex, UserRef, UserSelector},
};
use brina_proto::{
  alloc::Allocator,
  brina::{Brina, Context, Out, Reader, SingleOf, ValueOf},
  codec::{Decode, Encode, PartialDecode, PartialEncode},
  context::{DecodeCx, SizeCx, WriteCx},
  marker::Wire,
};
use packvec::{Bytes, Utf8Bytes};

fn bytes<M: Wire<Brina>, V: Encode<Brina, M> + ?Sized>(value: &V, context: &Context) -> Vec<u8> {
  let mut sizes = SizeCx::new(context);
  let len = value.encoded_len(&mut sizes);
  let mut memory = vec![0; len];
  let mut write = WriteCx::after(sizes).unwrap();
  Out::fill(&mut memory[..], |out| {
    value.encode(out, &mut write)?;
    write.finish()
  })
  .unwrap();
  memory
}

fn selected<M: Wire<Brina>, V: PartialEncode<Brina, M> + ?Sized>(
  value: &V,
  selector: &M::Selector,
  context: &Context,
) -> Vec<u8> {
  let mut sizes = SizeCx::new(context);
  let len = value.partial_encoded_len(selector, &mut sizes);
  let mut memory = vec![0; len];
  let mut write = WriteCx::after(sizes).unwrap();
  Out::fill(&mut memory[..], |out| {
    value.partial_encode(selector, out, &mut write)?;
    write.finish()
  })
  .unwrap();
  memory
}

fn read<'de, M: Wire<Brina>, T: Decode<'de, Brina, M, A>, A: Allocator>(
  input: &'de [u8],
  context: &Context,
  alloc: A,
) -> T {
  T::decode(
    &mut Reader::new(input),
    &mut DecodeCx::new_in(context, alloc),
  )
  .unwrap()
}

fn read_part<'de, M: Wire<Brina>, T: PartialDecode<'de, Brina, M, A>, A: Allocator>(
  input: &'de [u8],
  selector: &M::Selector,
  context: &Context,
  alloc: A,
) -> T {
  T::partial_decode(
    &mut Reader::new(input),
    selector,
    &mut DecodeCx::new_in(context, alloc),
  )
  .unwrap()
}

#[test]
fn unmarked_loan_values() {
  let context = Context::default();
  let value = User {
    id: 300,
    name: "Ada".into(),
    nick: Some("bee".into()),
    admin: true,
  };
  let input = bytes::<SingleOf<User>, _>(&value, &context);
  let loan: UserRef<'_> = read::<SingleOf<User>, _, _>(&input, &context, std::alloc::Global);
  let part: PartialUser =
    read_part::<ValueOf<User>, _, _>(&input, &UserSelector::ALL, &context, std::alloc::Global);
  let part_loan: PartialUserRef<'_> =
    read_part::<ValueOf<User>, _, _>(&input, &UserSelector::ALL, &context, std::alloc::Global);
  assert_eq!(bytes::<SingleOf<User>, _>(&loan, &context), input);
  assert_eq!(bytes::<ValueOf<User>, _>(&part, &context), input);
  assert_eq!(bytes::<ValueOf<User>, _>(&part_loan, &context), input);
  let selector = UserSelector::of(&[UserIndex::Name, UserIndex::Nick]);
  let expected = selected::<ValueOf<User>, _>(&value, &selector, &context);
  assert_eq!(
    selected::<ValueOf<User>, _>(&loan, &selector, &context),
    expected
  );
  assert_eq!(
    selected::<ValueOf<User>, _>(&part, &selector, &context),
    expected
  );
  assert_eq!(
    selected::<ValueOf<User>, _>(&part_loan, &selector, &context),
    expected
  );
  let reduced: PartialUserRef<'_> =
    read_part::<ValueOf<User>, _, _>(&input, &selector, &context, std::alloc::Global);
  assert_eq!(
    (
      reduced.id(),
      reduced.name(),
      reduced.nick(),
      reduced.admin()
    ),
    (None, Some("Ada"), Some("bee"), None)
  );
  assert_eq!(bytes::<ValueOf<User>, _>(&reduced, &context), expected);

  let list = bytes::<SingleOf<Vec<User>>, _>(&[value], &context);
  let items: Vec<PartialUserRef<'_>> =
    read_part::<ValueOf<Vec<User>>, _, _>(&list, &selector, &context, std::alloc::Global);
  assert_eq!(items.len(), 1);
  assert_eq!((items[0].id(), items[0].name()), (None, Some("Ada")));
}

fn system_fill() -> Fill<System> {
  Fill {
    price: Price {
      mantissa: -125,
      exponent: Some(2),
    },
    note: Utf8Bytes::copy_from_str_in("filled", System),
    tag: Some(Utf8Bytes::copy_from_str_in("tag", System)),
  }
}

#[test]
fn marked_loan_values() {
  let context = Context::default();
  let fill = system_fill();
  let input = bytes::<SingleOf<Fill<System>>, _>(&fill, &context);
  let loan: FillRef<'_, System> = read::<SingleOf<Fill<System>>, _, _>(&input, &context, System);
  let part: PartialFill<System> =
    read_part::<ValueOf<Fill<System>>, _, _>(&input, &FillSelector::ALL, &context, System);
  let part_loan: PartialFillRef<'_, System> =
    read_part::<ValueOf<Fill<System>>, _, _>(&input, &FillSelector::ALL, &context, System);
  assert_eq!(bytes::<SingleOf<Fill<System>>, _>(&loan, &context), input);
  assert_eq!(bytes::<ValueOf<Fill<System>>, _>(&part, &context), input);
  assert_eq!(
    bytes::<ValueOf<Fill<System>>, _>(&part_loan, &context),
    input
  );
  let selector = FillSelector::of(&[FillIndex::Note]);
  let expected = selected::<ValueOf<Fill<System>>, _>(&fill, &selector, &context);
  assert_eq!(
    selected::<ValueOf<Fill<System>>, _>(&loan, &selector, &context),
    expected
  );
  assert_eq!(
    selected::<ValueOf<Fill<System>>, _>(&part, &selector, &context),
    expected
  );
  assert_eq!(
    selected::<ValueOf<Fill<System>>, _>(&part_loan, &selector, &context),
    expected
  );
  let reduced: PartialFillRef<'_, System> =
    read_part::<ValueOf<Fill<System>>, _, _>(&input, &selector, &context, System);
  assert_eq!(reduced.note(), Some("filled"));
  assert!(reduced.price().is_none() && reduced.tag().is_none());

  let mut fills = Vec::new_in(System);
  fills.push(fill);
  let mut marks = Vec::new_in(System);
  marks.extend([1_u32, 300]);
  let mut tags = Vec::new_in(System);
  tags.push(Some(Utf8Bytes::copy_from_str_in("tag", System)));
  tags.push(None);
  let trade = Trade {
    id: 42,
    fills,
    marks,
    tags,
    raw: Bytes::copy_from_slice_in(b"abc", System),
    next: None,
  };
  type Marker = SingleOf<Trade>;
  let input = bytes::<Marker, _>(&trade, &context);
  let loan: TradeRef<'_, System> = read::<Marker, _, _>(&input, &context, System);
  let part: PartialTrade<System> =
    read_part::<Marker, _, _>(&input, &TradeSelector::ALL, &context, System);
  let part_loan: PartialTradeRef<'_, System> =
    read_part::<Marker, _, _>(&input, &TradeSelector::ALL, &context, System);
  assert_eq!(bytes::<Marker, _>(&loan, &context), input);
  assert_eq!(bytes::<Marker, _>(&part, &context), input);
  assert_eq!(bytes::<Marker, _>(&part_loan, &context), input);
  let selector = TradeSelector::of(&[TradeIndex::Id, TradeIndex::Raw]);
  let expected = selected::<Marker, _>(&trade, &selector, &context);
  assert_eq!(selected::<Marker, _>(&loan, &selector, &context), expected);
  assert_eq!(selected::<Marker, _>(&part, &selector, &context), expected);
  assert_eq!(
    selected::<Marker, _>(&part_loan, &selector, &context),
    expected
  );
  let reduced: PartialTradeRef<'_, System> =
    read_part::<Marker, _, _>(&input, &selector, &context, System);
  assert_eq!((reduced.id(), reduced.raw()), (Some(42), Some(&b"abc"[..])));
  assert!(reduced.fills().is_none() && reduced.marks().is_none() && reduced.tags().is_none());

  let mut values = Vec::new_in(System);
  values.push(system_fill());
  let list = bytes::<SingleOf<Vec<Fill<System>>>, _>(&values, &context);
  let items: Vec<PartialFillRef<'_, System>, System> = read_part::<ValueOf<Vec<Fill<System>>>, _, _>(
    &list,
    &FillSelector::of(&[FillIndex::Note]),
    &context,
    System,
  );
  assert_eq!(items.len(), 1);
  assert_eq!(items[0].note(), Some("filled"));
  assert!(items[0].price().is_none());
}
