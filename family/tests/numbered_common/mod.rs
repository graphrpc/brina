#![allow(dead_code)]
use brina_proto::{
  alloc::Allocator,
  codec::{Decode, Encode, PartialDecode, PartialEncode},
  context::{DecodeCx, SizeCx, WriteCx},
  error::{DecodeError, EncodeError},
  marker::Wire,
  sheer::{Context, Flags, Out, Reader, Sheer},
};

#[path = "../../../brina-proto/tests/allocators/heap.rs"]
pub mod heap;

pub fn write<M: Wire<Sheer>, T: Encode<Sheer, M>>(
  value: &T,
  cx: &Context,
) -> Result<Vec<u8>, EncodeError> {
  let mut sizes = SizeCx::<Sheer>::new(cx);
  let n = value.encoded_len(&mut sizes);
  let mut bytes = vec![0; n];
  let mut out = Out::new(&mut bytes);
  let mut write = WriteCx::after(sizes)?;
  value.encode(&mut out, &mut write)?;
  assert_eq!(out.finish().len(), n);
  write.finish()?;
  Ok(bytes)
}
pub fn project<M: Wire<Sheer>, T: PartialEncode<Sheer, M>>(
  value: &T,
  sel: &M::Selector,
  cx: &Context,
) -> Vec<u8> {
  let mut sizes = SizeCx::<Sheer>::new(cx);
  let n = value.partial_encoded_len(sel, &mut sizes);
  let mut bytes = vec![0; n];
  let mut out = Out::new(&mut bytes);
  let mut write = WriteCx::after(sizes).unwrap();
  value.partial_encode(sel, &mut out, &mut write).unwrap();
  assert_eq!(out.finish().len(), n);
  write.finish().unwrap();
  bytes
}
pub fn read<'de, M: Wire<Sheer>, T: Decode<'de, Sheer, M>>(
  input: &'de [u8],
  cx: &Context,
) -> Result<T, DecodeError> {
  read_in::<M, _, _>(input, cx, brina_proto::alloc::Global)
}
pub fn part<'de, M: Wire<Sheer>, T: PartialDecode<'de, Sheer, M>>(
  input: &'de [u8],
  sel: &M::Selector,
  cx: &Context,
) -> Result<T, DecodeError> {
  part_in::<M, _, _>(input, sel, cx, brina_proto::alloc::Global)
}
pub fn read_in<'de, M: Wire<Sheer>, A: Allocator, T: Decode<'de, Sheer, M, A>>(
  input: &'de [u8],
  cx: &Context,
  alloc: A,
) -> Result<T, DecodeError> {
  let mut reader = Reader::new(input);
  let value = T::decode(&mut reader, &mut DecodeCx::new_in(cx, alloc))?;
  assert!(reader.is_empty());
  Ok(value)
}
pub fn part_in<'de, M: Wire<Sheer>, A: Allocator, T: PartialDecode<'de, Sheer, M, A>>(
  input: &'de [u8],
  selector: &M::Selector,
  cx: &Context,
  alloc: A,
) -> Result<T, DecodeError> {
  let mut reader = Reader::new(input);
  let value = T::partial_decode(&mut reader, selector, &mut DecodeCx::new_in(cx, alloc))?;
  assert!(reader.is_empty());
  Ok(value)
}
pub fn captures() -> Context {
  Context::default().with_flag(Flags::CAPTURE_UNSELECTED)
}
