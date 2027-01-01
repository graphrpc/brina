#![cfg(not(any(feature = "std", feature = "alloc")))]

use core::mem::MaybeUninit;

use brina_proto::{
  alloc::{Allocator, Global},
  codec::{Decode, Encode, PartialDecode, PartialEncode},
  context::{DecodeCx, SizeCx, WriteCx},
  error::{CompleteError, DecodeError, DecodeErrorKind, EncodeError, Incomplete, KeepError},
  limits::Budget,
  marker::{ObjectMarker, UnionMarker},
  selector::Selector,
  shape::{Complete, IntoOwnedShape, Keep, Message, Never, OwnedShape, Selectable, ascending},
  sheer::{
    Body, Context, DecodeBody, Meta, Out, PartialBody, PartialDecodeBody, Reader, Sheer, SingleOf,
    decode_in, encode, partial_decode_in,
  },
};

brina_proto::message_selector! {
  tagged inside ScalarSelector [] ScalarIndex 1 {
    id want_id set_id: () = Id 0,
  }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Scalar {
  id: u32,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct PartialScalar {
  id: Option<u32>,
}

#[derive(Debug, Clone)]
struct ScalarRef<'a> {
  id: u32,
  __meta: Meta<'a>,
}

#[derive(Debug, Clone)]
struct PartialScalarRef<'a> {
  id: Option<u32>,
  __meta: Meta<'a>,
}

impl Selectable for Scalar {
  type Selector = ScalarSelector;
  type Null = Never;
}

impl Message for Scalar {
  type Index = ScalarIndex;
  const NAME: &'static str = "Scalar";
  const TAGS: &'static [u32] = ascending(&[1]);
  fn selects(sel: &Self::Selector, field: Self::Index) -> bool {
    sel.contains(field)
  }
}

impl OwnedShape for Scalar {
  type Partial = PartialScalar;
  type PartialValue = PartialScalar;
}

impl<A> Complete<A> for Scalar {
  fn into_partial(self, _: &mut Budget<A>) -> Result<Self::Partial, CompleteError> {
    Ok(PartialScalar { id: Some(self.id) })
  }
  fn into_partial_value(
    self,
    _: &mut Budget<A>,
  ) -> Result<Option<Self::PartialValue>, CompleteError> {
    Ok(Some(PartialScalar { id: Some(self.id) }))
  }
  fn complete(part: Self::Partial, _: &mut Budget<A>) -> Result<Self, CompleteError> {
    Ok(Self {
      id: part.id.ok_or_else(|| Incomplete::new("Scalar.id"))?,
    })
  }
  fn complete_value(
    part: Self::PartialValue,
    budget: &mut Budget<A>,
  ) -> Result<Self, CompleteError> {
    Self::complete(part, budget)
  }
}

impl Keep<ScalarSelector> for PartialScalar {
  fn keep(&mut self, sel: &ScalarSelector, _: &mut Budget) -> Result<(), KeepError> {
    if !sel.contains(ScalarIndex::Id) {
      self.id = None;
    }
    Ok(())
  }
}

impl Keep<ScalarSelector> for PartialScalarRef<'_> {
  fn keep(&mut self, sel: &ScalarSelector, _: &mut Budget) -> Result<(), KeepError> {
    if !sel.contains(ScalarIndex::Id) {
      self.id = None;
    }
    Ok(())
  }
}

impl Body for Scalar {
  fn body_len(&self, cx: &mut SizeCx<'_, Sheer>) -> usize {
    1 + <u32 as Encode<Sheer, SingleOf<u32>>>::encoded_len(&self.id, cx)
  }
  fn encode_body(&self, out: &mut Out<'_>, cx: &mut WriteCx<'_, Sheer>) -> Result<(), EncodeError> {
    out.varint32(1 << 3)?;
    <u32 as Encode<Sheer, SingleOf<u32>>>::encode(&self.id, out, cx)
  }
}

impl PartialBody<ScalarSelector> for Scalar {
  fn partial_body_len(&self, sel: &ScalarSelector, cx: &mut SizeCx<'_, Sheer>) -> usize {
    if sel.contains(ScalarIndex::Id) {
      self.body_len(cx)
    } else {
      0
    }
  }
  fn partial_encode_body(
    &self,
    sel: &ScalarSelector,
    out: &mut Out<'_>,
    cx: &mut WriteCx<'_, Sheer>,
  ) -> Result<(), EncodeError> {
    if sel.contains(ScalarIndex::Id) {
      self.encode_body(out, cx)?;
    }
    Ok(())
  }
}

impl Body for PartialScalar {
  fn body_len(&self, cx: &mut SizeCx<'_, Sheer>) -> usize {
    self.partial_body_len(&ScalarSelector::ALL, cx)
  }
  fn encode_body(&self, out: &mut Out<'_>, cx: &mut WriteCx<'_, Sheer>) -> Result<(), EncodeError> {
    self.partial_encode_body(&ScalarSelector::ALL, out, cx)
  }
}

impl PartialBody<ScalarSelector> for PartialScalar {
  fn partial_body_len(&self, sel: &ScalarSelector, cx: &mut SizeCx<'_, Sheer>) -> usize {
    match self.id {
      Some(id) if sel.contains(ScalarIndex::Id) => {
        1 + <u32 as Encode<Sheer, SingleOf<u32>>>::encoded_len(&id, cx)
      }
      _ => 0,
    }
  }
  fn partial_encode_body(
    &self,
    sel: &ScalarSelector,
    out: &mut Out<'_>,
    cx: &mut WriteCx<'_, Sheer>,
  ) -> Result<(), EncodeError> {
    if let Some(id) = self.id
      && sel.contains(ScalarIndex::Id)
    {
      out.varint32(1 << 3)?;
      <u32 as Encode<Sheer, SingleOf<u32>>>::encode(&id, out, cx)?;
    }
    Ok(())
  }
}

impl Body for ScalarRef<'_> {
  fn body_len(&self, cx: &mut SizeCx<'_, Sheer>) -> usize {
    Scalar { id: self.id }.body_len(cx)
  }
  fn encode_body(&self, out: &mut Out<'_>, cx: &mut WriteCx<'_, Sheer>) -> Result<(), EncodeError> {
    Scalar { id: self.id }.encode_body(out, cx)
  }
}

impl PartialBody<ScalarSelector> for ScalarRef<'_> {
  fn partial_body_len(&self, sel: &ScalarSelector, cx: &mut SizeCx<'_, Sheer>) -> usize {
    Scalar { id: self.id }.partial_body_len(sel, cx)
  }
  fn partial_encode_body(
    &self,
    sel: &ScalarSelector,
    out: &mut Out<'_>,
    cx: &mut WriteCx<'_, Sheer>,
  ) -> Result<(), EncodeError> {
    Scalar { id: self.id }.partial_encode_body(sel, out, cx)
  }
}

impl Body for PartialScalarRef<'_> {
  fn body_len(&self, cx: &mut SizeCx<'_, Sheer>) -> usize {
    PartialScalar { id: self.id }.body_len(cx)
  }
  fn encode_body(&self, out: &mut Out<'_>, cx: &mut WriteCx<'_, Sheer>) -> Result<(), EncodeError> {
    PartialScalar { id: self.id }.encode_body(out, cx)
  }
}

impl PartialBody<ScalarSelector> for PartialScalarRef<'_> {
  fn partial_body_len(&self, sel: &ScalarSelector, cx: &mut SizeCx<'_, Sheer>) -> usize {
    PartialScalar { id: self.id }.partial_body_len(sel, cx)
  }
  fn partial_encode_body(
    &self,
    sel: &ScalarSelector,
    out: &mut Out<'_>,
    cx: &mut WriteCx<'_, Sheer>,
  ) -> Result<(), EncodeError> {
    PartialScalar { id: self.id }.partial_encode_body(sel, out, cx)
  }
}

impl<'de, A> DecodeBody<'de, A> for Scalar {
  fn decode_body(
    r: &mut Reader<'de>,
    cx: &mut DecodeCx<'_, Sheer, A>,
  ) -> Result<Self, DecodeError> {
    let at = r.offset();
    let mut id = None;
    while let Some(key) = r.key()? {
      if key.tag() == 1 && key.code() == 0 {
        id = Some(<u32 as Decode<'de, Sheer, SingleOf<u32>, A>>::decode(
          r, cx,
        )?);
      } else {
        r.skip(key)?;
      }
    }
    Ok(Self {
      id: id.ok_or_else(|| DecodeError::new(DecodeErrorKind::MissingField("Scalar.id"), at))?,
    })
  }
}

impl<'de, A> PartialDecodeBody<'de, ScalarSelector, A> for PartialScalar {
  fn partial_decode_body(
    r: &mut Reader<'de>,
    sel: &ScalarSelector,
    cx: &mut DecodeCx<'_, Sheer, A>,
  ) -> Result<Self, DecodeError> {
    let mut id = None;
    while let Some(key) = r.key()? {
      if key.tag() == 1 && key.code() == 0 && sel.contains(ScalarIndex::Id) {
        id = Some(<u32 as Decode<'de, Sheer, SingleOf<u32>, A>>::decode(
          r, cx,
        )?);
      } else {
        r.skip(key)?;
      }
    }
    Ok(Self { id })
  }
}

impl<'de, A> DecodeBody<'de, A> for ScalarRef<'de> {
  fn decode_body(
    r: &mut Reader<'de>,
    cx: &mut DecodeCx<'_, Sheer, A>,
  ) -> Result<Self, DecodeError> {
    let value = Scalar::decode_body(r, cx)?;
    Ok(Self {
      id: value.id,
      __meta: Meta::new(),
    })
  }
}

impl<'de, A> PartialDecodeBody<'de, ScalarSelector, A> for PartialScalarRef<'de> {
  fn partial_decode_body(
    r: &mut Reader<'de>,
    sel: &ScalarSelector,
    cx: &mut DecodeCx<'_, Sheer, A>,
  ) -> Result<Self, DecodeError> {
    let value = PartialScalar::partial_decode_body(r, sel, cx)?;
    Ok(Self {
      id: value.id,
      __meta: Meta::new(),
    })
  }
}

impl<A> IntoOwnedShape<Sheer, Scalar, A> for ScalarRef<'_> {
  fn to_owned_shape(&self, _: &mut DecodeCx<'_, Sheer, A>) -> Result<Scalar, DecodeError> {
    Ok(Scalar { id: self.id })
  }
}

impl<A> IntoOwnedShape<Sheer, PartialScalar, A> for PartialScalarRef<'_> {
  fn to_owned_shape(&self, _: &mut DecodeCx<'_, Sheer, A>) -> Result<PartialScalar, DecodeError> {
    Ok(PartialScalar { id: self.id })
  }
}

brina_proto::sheer_codec! {
  message [] Scalar;
  shapes [] for [A: Allocator + Clone] in A: 'a Scalar = PartialScalar, ScalarRef<'a>, PartialScalarRef<'a>;
}

brina_proto::message_selector! {
  tagged inside ChoiceSelector [] ChoiceIndex 1 {
    first want_first set_first: ScalarSelector = First 0,
  }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ClosedChoice {
  First(Scalar),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PartialClosedChoice {
  First(PartialScalar),
}

#[derive(Debug, Clone)]
enum ClosedChoiceRef<'a> {
  First(ScalarRef<'a>),
}

#[derive(Debug, Clone)]
enum PartialClosedChoiceRef<'a> {
  First(PartialScalarRef<'a>),
}

impl Selectable for ClosedChoice {
  type Selector = ChoiceSelector;
  type Null = Never;
}

impl Selectable for ClosedChoiceRef<'_> {
  type Selector = ChoiceSelector;
  type Null = Never;
}

impl OwnedShape for ClosedChoice {
  type Partial = PartialClosedChoice;
  type PartialValue = PartialClosedChoice;
}

impl<A> Complete<A> for ClosedChoice {
  fn into_partial(self, budget: &mut Budget<A>) -> Result<Self::Partial, CompleteError> {
    let Self::First(v) = self;
    Ok(PartialClosedChoice::First(Complete::into_partial(
      v, budget,
    )?))
  }
  fn into_partial_value(
    self,
    budget: &mut Budget<A>,
  ) -> Result<Option<Self::PartialValue>, CompleteError> {
    Complete::into_partial(self, budget).map(Some)
  }
  fn complete(part: Self::Partial, budget: &mut Budget<A>) -> Result<Self, CompleteError> {
    let PartialClosedChoice::First(v) = part;
    Ok(Self::First(Complete::complete(v, budget)?))
  }
  fn complete_value(
    part: Self::PartialValue,
    budget: &mut Budget<A>,
  ) -> Result<Self, CompleteError> {
    Self::complete(part, budget)
  }
}

impl Keep<ChoiceSelector> for PartialClosedChoice {
  fn keep(&mut self, sel: &ChoiceSelector, budget: &mut Budget) -> Result<(), KeepError> {
    let Self::First(v) = self;
    if sel.is_none() {
      v.keep(&ScalarSelector::NONE, budget)?;
    }
    Ok(())
  }
}

impl Keep<ChoiceSelector> for PartialClosedChoiceRef<'_> {
  fn keep(&mut self, sel: &ChoiceSelector, budget: &mut Budget) -> Result<(), KeepError> {
    let Self::First(v) = self;
    if sel.is_none() {
      v.keep(&ScalarSelector::NONE, budget)?;
    }
    Ok(())
  }
}

impl Body for ClosedChoice {
  fn body_len(&self, cx: &mut SizeCx<'_, Sheer>) -> usize {
    let Self::First(v) = self;
    1 + v.body_len(cx)
  }
  fn encode_body(&self, out: &mut Out<'_>, cx: &mut WriteCx<'_, Sheer>) -> Result<(), EncodeError> {
    let Self::First(v) = self;
    out.varint32(1)?;
    v.encode_body(out, cx)
  }
}

impl PartialBody<ChoiceSelector> for ClosedChoice {
  fn partial_body_len(&self, sel: &ChoiceSelector, cx: &mut SizeCx<'_, Sheer>) -> usize {
    let Self::First(v) = self;
    let inner = if sel.contains(ChoiceIndex::First) {
      &ScalarSelector::ALL
    } else {
      &ScalarSelector::NONE
    };
    1 + v.partial_body_len(inner, cx)
  }
  fn partial_encode_body(
    &self,
    sel: &ChoiceSelector,
    out: &mut Out<'_>,
    cx: &mut WriteCx<'_, Sheer>,
  ) -> Result<(), EncodeError> {
    let Self::First(v) = self;
    let inner = if sel.contains(ChoiceIndex::First) {
      &ScalarSelector::ALL
    } else {
      &ScalarSelector::NONE
    };
    out.varint32(1)?;
    v.partial_encode_body(inner, out, cx)
  }
}

impl Body for PartialClosedChoice {
  fn body_len(&self, cx: &mut SizeCx<'_, Sheer>) -> usize {
    self.partial_body_len(&ChoiceSelector::ALL, cx)
  }
  fn encode_body(&self, out: &mut Out<'_>, cx: &mut WriteCx<'_, Sheer>) -> Result<(), EncodeError> {
    self.partial_encode_body(&ChoiceSelector::ALL, out, cx)
  }
}

impl PartialBody<ChoiceSelector> for PartialClosedChoice {
  fn partial_body_len(&self, sel: &ChoiceSelector, cx: &mut SizeCx<'_, Sheer>) -> usize {
    let Self::First(v) = self;
    let inner = if sel.contains(ChoiceIndex::First) {
      &ScalarSelector::ALL
    } else {
      &ScalarSelector::NONE
    };
    1 + v.partial_body_len(inner, cx)
  }
  fn partial_encode_body(
    &self,
    sel: &ChoiceSelector,
    out: &mut Out<'_>,
    cx: &mut WriteCx<'_, Sheer>,
  ) -> Result<(), EncodeError> {
    let Self::First(v) = self;
    let inner = if sel.contains(ChoiceIndex::First) {
      &ScalarSelector::ALL
    } else {
      &ScalarSelector::NONE
    };
    out.varint32(1)?;
    v.partial_encode_body(inner, out, cx)
  }
}

impl Body for ClosedChoiceRef<'_> {
  fn body_len(&self, cx: &mut SizeCx<'_, Sheer>) -> usize {
    let Self::First(v) = self;
    1 + v.body_len(cx)
  }
  fn encode_body(&self, out: &mut Out<'_>, cx: &mut WriteCx<'_, Sheer>) -> Result<(), EncodeError> {
    let Self::First(v) = self;
    out.varint32(1)?;
    v.encode_body(out, cx)
  }
}

impl PartialBody<ChoiceSelector> for ClosedChoiceRef<'_> {
  fn partial_body_len(&self, sel: &ChoiceSelector, cx: &mut SizeCx<'_, Sheer>) -> usize {
    let Self::First(v) = self;
    let inner = if sel.contains(ChoiceIndex::First) {
      &ScalarSelector::ALL
    } else {
      &ScalarSelector::NONE
    };
    1 + v.partial_body_len(inner, cx)
  }
  fn partial_encode_body(
    &self,
    sel: &ChoiceSelector,
    out: &mut Out<'_>,
    cx: &mut WriteCx<'_, Sheer>,
  ) -> Result<(), EncodeError> {
    let Self::First(v) = self;
    let inner = if sel.contains(ChoiceIndex::First) {
      &ScalarSelector::ALL
    } else {
      &ScalarSelector::NONE
    };
    out.varint32(1)?;
    v.partial_encode_body(inner, out, cx)
  }
}

impl Body for PartialClosedChoiceRef<'_> {
  fn body_len(&self, cx: &mut SizeCx<'_, Sheer>) -> usize {
    self.partial_body_len(&ChoiceSelector::ALL, cx)
  }
  fn encode_body(&self, out: &mut Out<'_>, cx: &mut WriteCx<'_, Sheer>) -> Result<(), EncodeError> {
    self.partial_encode_body(&ChoiceSelector::ALL, out, cx)
  }
}

impl PartialBody<ChoiceSelector> for PartialClosedChoiceRef<'_> {
  fn partial_body_len(&self, sel: &ChoiceSelector, cx: &mut SizeCx<'_, Sheer>) -> usize {
    let Self::First(v) = self;
    let inner = if sel.contains(ChoiceIndex::First) {
      &ScalarSelector::ALL
    } else {
      &ScalarSelector::NONE
    };
    1 + v.partial_body_len(inner, cx)
  }
  fn partial_encode_body(
    &self,
    sel: &ChoiceSelector,
    out: &mut Out<'_>,
    cx: &mut WriteCx<'_, Sheer>,
  ) -> Result<(), EncodeError> {
    let Self::First(v) = self;
    let inner = if sel.contains(ChoiceIndex::First) {
      &ScalarSelector::ALL
    } else {
      &ScalarSelector::NONE
    };
    out.varint32(1)?;
    v.partial_encode_body(inner, out, cx)
  }
}

impl<'de, A> DecodeBody<'de, A> for ClosedChoice {
  fn decode_body(
    r: &mut Reader<'de>,
    cx: &mut DecodeCx<'_, Sheer, A>,
  ) -> Result<Self, DecodeError> {
    let at = r.offset();
    match r.varint32()? {
      1 => Ok(Self::First(Scalar::decode_body(r, cx)?)),
      _ => Err(DecodeError::new(DecodeErrorKind::UnknownMember, at)),
    }
  }
}

impl<'de, A> PartialDecodeBody<'de, ChoiceSelector, A> for PartialClosedChoice {
  fn partial_decode_body(
    r: &mut Reader<'de>,
    sel: &ChoiceSelector,
    cx: &mut DecodeCx<'_, Sheer, A>,
  ) -> Result<Self, DecodeError> {
    let at = r.offset();
    let inner = if sel.contains(ChoiceIndex::First) {
      &ScalarSelector::ALL
    } else {
      &ScalarSelector::NONE
    };
    match r.varint32()? {
      1 => Ok(Self::First(PartialScalar::partial_decode_body(
        r, inner, cx,
      )?)),
      _ => Err(DecodeError::new(DecodeErrorKind::UnknownMember, at)),
    }
  }
}

impl<'de, A> DecodeBody<'de, A> for ClosedChoiceRef<'de> {
  fn decode_body(
    r: &mut Reader<'de>,
    cx: &mut DecodeCx<'_, Sheer, A>,
  ) -> Result<Self, DecodeError> {
    let at = r.offset();
    match r.varint32()? {
      1 => Ok(Self::First(ScalarRef::decode_body(r, cx)?)),
      _ => Err(DecodeError::new(DecodeErrorKind::UnknownMember, at)),
    }
  }
}

impl<'de, A> PartialDecodeBody<'de, ChoiceSelector, A> for PartialClosedChoiceRef<'de> {
  fn partial_decode_body(
    r: &mut Reader<'de>,
    sel: &ChoiceSelector,
    cx: &mut DecodeCx<'_, Sheer, A>,
  ) -> Result<Self, DecodeError> {
    let at = r.offset();
    let inner = if sel.contains(ChoiceIndex::First) {
      &ScalarSelector::ALL
    } else {
      &ScalarSelector::NONE
    };
    match r.varint32()? {
      1 => Ok(Self::First(PartialScalarRef::partial_decode_body(
        r, inner, cx,
      )?)),
      _ => Err(DecodeError::new(DecodeErrorKind::UnknownMember, at)),
    }
  }
}

impl<A> IntoOwnedShape<Sheer, ClosedChoice, A> for ClosedChoiceRef<'_> {
  fn to_owned_shape(&self, cx: &mut DecodeCx<'_, Sheer, A>) -> Result<ClosedChoice, DecodeError> {
    let Self::First(v) = self;
    Ok(ClosedChoice::First(v.to_owned_shape(cx)?))
  }
}

impl<A> IntoOwnedShape<Sheer, PartialClosedChoice, A> for PartialClosedChoiceRef<'_> {
  fn to_owned_shape(
    &self,
    cx: &mut DecodeCx<'_, Sheer, A>,
  ) -> Result<PartialClosedChoice, DecodeError> {
    let Self::First(v) = self;
    Ok(PartialClosedChoice::First(v.to_owned_shape(cx)?))
  }
}

brina_proto::sheer_codec! {
  numbered message [] ClosedChoice as [] ClosedChoice, UnionMarker;
  numbered shapes [] for [A: Allocator + Clone,] in A: 'a ClosedChoice = PartialClosedChoice, ClosedChoiceRef<'a>, PartialClosedChoiceRef<'a> as [] ClosedChoice, UnionMarker;
}

#[test]
fn scalar_and_closed_union_codecs_work_without_heap() {
  let context = Context::default();
  let alloc = brina_proto::alloc::global();

  let scalar = Scalar { id: 42 };
  let mut buf = [MaybeUninit::<u8>::uninit(); 32];
  let written = encode(&scalar, &mut buf, &context).unwrap();
  let decoded: Scalar = decode_in(written, &context, alloc).unwrap();
  assert_eq!(decoded, scalar);
  let part: PartialScalar =
    partial_decode_in(written, &ScalarSelector::ALL, &context, alloc).unwrap();
  assert_eq!(part, PartialScalar { id: Some(42) });

  let mut obj_buf = [MaybeUninit::<u8>::uninit(); 32];
  let mut sizes = SizeCx::new(&context);
  let obj_len = <Scalar as Encode<Sheer, ObjectMarker<Scalar>>>::encoded_len(&scalar, &mut sizes);
  let obj_written = Out::fill(&mut obj_buf[..obj_len], |out| {
    let mut cx = WriteCx::after(sizes)?;
    <Scalar as Encode<Sheer, ObjectMarker<Scalar>>>::encode(&scalar, out, &mut cx)?;
    cx.finish()
  })
  .unwrap();
  let mut reader = Reader::new(obj_written);
  let mut dcx = DecodeCx::new_in(&context, alloc);
  let obj_decoded =
    <Scalar as Decode<'_, Sheer, ObjectMarker<Scalar>, Global>>::decode(&mut reader, &mut dcx)
      .unwrap();
  assert_eq!(obj_decoded, scalar);

  let choice = ClosedChoice::First(scalar);
  let mut choice_buf = [MaybeUninit::<u8>::uninit(); 32];
  let mut sizes = SizeCx::new(&context);
  let len =
    <ClosedChoice as Encode<Sheer, UnionMarker<ClosedChoice>>>::encoded_len(&choice, &mut sizes);
  let bytes = Out::fill(&mut choice_buf[..len], |out| {
    let mut cx = WriteCx::after(sizes)?;
    <ClosedChoice as Encode<Sheer, UnionMarker<ClosedChoice>>>::encode(&choice, out, &mut cx)?;
    cx.finish()
  })
  .unwrap();

  let mut reader = Reader::new(bytes);
  let mut dcx = DecodeCx::new_in(&context, alloc);
  let owned = <ClosedChoice as Decode<'_, Sheer, UnionMarker<ClosedChoice>, Global>>::decode(
    &mut reader,
    &mut dcx,
  )
  .unwrap();
  assert_eq!(owned, choice);

  let mut reader = Reader::new(bytes);
  let mut dcx = DecodeCx::new_in(&context, alloc);
  let loan = <ClosedChoiceRef<'_> as Decode<'_, Sheer, UnionMarker<ClosedChoice>, Global>>::decode(
    &mut reader,
    &mut dcx,
  )
  .unwrap();
  assert_eq!(loan.to_owned_shape(&mut dcx).unwrap(), choice);

  let mut reader = Reader::new(bytes);
  let mut dcx = DecodeCx::new_in(&context, alloc);
  let part_loan = <PartialClosedChoiceRef<'_> as PartialDecode<
    '_,
    Sheer,
    UnionMarker<ClosedChoice>,
    Global,
  >>::partial_decode(&mut reader, &ChoiceSelector::NONE, &mut dcx)
  .unwrap();
  let mut part_buf = [MaybeUninit::<u8>::uninit(); 32];
  let mut sizes = SizeCx::new(&context);
  let part_len =
    <PartialClosedChoiceRef<'_> as PartialEncode<Sheer, UnionMarker<ClosedChoice>>>::partial_encoded_len(
      &part_loan,
      &ChoiceSelector::NONE,
      &mut sizes,
    );
  let part_bytes = Out::fill(&mut part_buf[..part_len], |out| {
    let mut cx = WriteCx::after(sizes)?;
    <PartialClosedChoiceRef<'_> as PartialEncode<Sheer, UnionMarker<ClosedChoice>>>::partial_encode(
      &part_loan,
      &ChoiceSelector::NONE,
      out,
      &mut cx,
    )?;
    cx.finish()
  })
  .unwrap();
  assert_eq!(part_bytes, [1, 1]);

  type Values<'a> = <u32 as brina_proto::shape::Shape<Sheer>>::ListRef<'a>;
  type NullValues<'a> = <u32 as brina_proto::shape::Shape<Sheer>>::NullListRef<'a>;
  type OptionValues<'a> = <Option<u32> as brina_proto::shape::Shape<Sheer>>::ListRef<'a>;
  let values: Values<'_> = brina_proto::numbers::Numbers::from_slice(&[7, 8]);
  let null_values: NullValues<'_> = brina_proto::numbers::Numbers::from_slice(&[Some(7), None]);
  let option_values: OptionValues<'_> = null_values;
  assert_eq!(values.get(0), Some(7));
  assert_eq!(option_values.get(1), Some(None));
}
