//! Exported macros must resolve prelude types, traits, and primitives by full path.

#[allow(dead_code, non_camel_case_types)]
mod shadowed_prelude {
  pub struct MyError;
  pub type Result<T> = ::core::result::Result<T, MyError>;
  pub struct Option;
  pub struct Some;
  pub struct None;
  pub struct Ok;
  pub struct Err;
  pub struct usize;
  pub struct bool;
  pub struct u32;
  pub trait Debug {}
  pub trait Clone {}
  pub trait Copy {}
  pub trait PartialEq {}
  pub trait Eq {}
  pub trait PartialOrd {}
  pub trait Ord {}
  pub trait Hash {}

  use brina_proto::{
    brina::{Body, Brina, DecodeBody, Meta, Out, PartialBody, PartialDecodeBody, Reader},
    context::{DecodeCx, SizeCx, WriteCx},
    enumeration::Enum,
    error::{CompleteError, DecodeError, EncodeError, Incomplete, KeepError},
    limits::Budget,
    proxy::Proxy,
    shape::{Complete, IntoOwnedShape, Keep, Message, Never, OwnedShape, Selectable, ascending},
  };

  brina_proto::message_selector! {
    tagged inside pub ItemSelector [] ItemIndex 1 {
      id want_id set_id: () = Id 0,
    }
  }

  #[derive(
    ::core::fmt::Debug,
    ::core::clone::Clone,
    ::core::marker::Copy,
    ::core::cmp::PartialEq,
    ::core::cmp::Eq,
  )]
  pub struct Item {
    pub id: ::core::primitive::u32,
  }

  #[derive(
    ::core::fmt::Debug,
    ::core::clone::Clone,
    ::core::marker::Copy,
    ::core::cmp::PartialEq,
    ::core::cmp::Eq,
  )]
  pub struct PartialItem {
    pub id: ::core::option::Option<::core::primitive::u32>,
  }

  pub struct ItemRef<'a> {
    pub id: ::core::primitive::u32,
    __meta: Meta<'a>,
  }

  pub struct PartialItemRef<'a> {
    pub id: ::core::option::Option<::core::primitive::u32>,
    __meta: Meta<'a>,
  }

  brina_proto::borrowed_shape! {
    ['a] ItemRef<'a> as "ItemRef" {
      id -> ::core::primitive::u32 = copy,
    }
  }

  brina_proto::borrowed_shape! {
    ['a] PartialItemRef<'a> as "PartialItemRef" {
      id -> ::core::option::Option<::core::primitive::u32> = copy,
    }
  }

  impl Selectable for Item {
    type Selector = ItemSelector;
    type Null = Never;
  }

  impl Message for Item {
    type Index = ItemIndex;
    const NAME: &'static ::core::primitive::str = "Item";
    const TAGS: &'static [::core::primitive::u32] = ascending(&[1]);
    fn selects(sel: &Self::Selector, field: Self::Index) -> ::core::primitive::bool {
      sel.contains(field)
    }
  }

  impl OwnedShape for Item {
    type Partial = PartialItem;
    type PartialValue = PartialItem;
  }

  impl<A> Complete<A> for Item {
    fn into_partial(
      self,
      _: &mut Budget<A>,
    ) -> ::core::result::Result<Self::Partial, CompleteError> {
      ::core::result::Result::Ok(PartialItem {
        id: ::core::option::Option::Some(self.id),
      })
    }
    fn into_partial_value(
      self,
      _: &mut Budget<A>,
    ) -> ::core::result::Result<::core::option::Option<Self::PartialValue>, CompleteError> {
      ::core::result::Result::Ok(::core::option::Option::Some(PartialItem {
        id: ::core::option::Option::Some(self.id),
      }))
    }
    fn complete(
      part: Self::Partial,
      _: &mut Budget<A>,
    ) -> ::core::result::Result<Self, CompleteError> {
      ::core::result::Result::Ok(Self {
        id: part.id.ok_or_else(|| Incomplete::new("Item.id"))?,
      })
    }
    fn complete_value(
      part: Self::PartialValue,
      budget: &mut Budget<A>,
    ) -> ::core::result::Result<Self, CompleteError> {
      Self::complete(part, budget)
    }
  }

  brina_proto::message_parts! {
    [] Item, PartialItem { id }
  }

  impl Keep<ItemSelector> for PartialItem {
    fn keep(&mut self, _: &ItemSelector, _: &mut Budget) -> ::core::result::Result<(), KeepError> {
      ::core::result::Result::Ok(())
    }
  }

  impl Keep<ItemSelector> for PartialItemRef<'_> {
    fn keep(&mut self, _: &ItemSelector, _: &mut Budget) -> ::core::result::Result<(), KeepError> {
      ::core::result::Result::Ok(())
    }
  }

  impl Body for Item {
    fn body_len(&self, _: &mut SizeCx<'_, Brina>) -> ::core::primitive::usize {
      0
    }
    fn encode_body(
      &self,
      _: &mut Out<'_>,
      _: &mut WriteCx<'_, Brina>,
    ) -> ::core::result::Result<(), EncodeError> {
      ::core::result::Result::Ok(())
    }
  }

  impl PartialBody<ItemSelector> for Item {
    fn partial_body_len(
      &self,
      _: &ItemSelector,
      _: &mut SizeCx<'_, Brina>,
    ) -> ::core::primitive::usize {
      0
    }
    fn partial_encode_body(
      &self,
      _: &ItemSelector,
      _: &mut Out<'_>,
      _: &mut WriteCx<'_, Brina>,
    ) -> ::core::result::Result<(), EncodeError> {
      ::core::result::Result::Ok(())
    }
  }

  impl Body for PartialItem {
    fn body_len(&self, _: &mut SizeCx<'_, Brina>) -> ::core::primitive::usize {
      0
    }
    fn encode_body(
      &self,
      _: &mut Out<'_>,
      _: &mut WriteCx<'_, Brina>,
    ) -> ::core::result::Result<(), EncodeError> {
      ::core::result::Result::Ok(())
    }
  }

  impl PartialBody<ItemSelector> for PartialItem {
    fn partial_body_len(
      &self,
      _: &ItemSelector,
      _: &mut SizeCx<'_, Brina>,
    ) -> ::core::primitive::usize {
      0
    }
    fn partial_encode_body(
      &self,
      _: &ItemSelector,
      _: &mut Out<'_>,
      _: &mut WriteCx<'_, Brina>,
    ) -> ::core::result::Result<(), EncodeError> {
      ::core::result::Result::Ok(())
    }
  }

  impl Body for ItemRef<'_> {
    fn body_len(&self, _: &mut SizeCx<'_, Brina>) -> ::core::primitive::usize {
      0
    }
    fn encode_body(
      &self,
      _: &mut Out<'_>,
      _: &mut WriteCx<'_, Brina>,
    ) -> ::core::result::Result<(), EncodeError> {
      ::core::result::Result::Ok(())
    }
  }

  impl PartialBody<ItemSelector> for ItemRef<'_> {
    fn partial_body_len(
      &self,
      _: &ItemSelector,
      _: &mut SizeCx<'_, Brina>,
    ) -> ::core::primitive::usize {
      0
    }
    fn partial_encode_body(
      &self,
      _: &ItemSelector,
      _: &mut Out<'_>,
      _: &mut WriteCx<'_, Brina>,
    ) -> ::core::result::Result<(), EncodeError> {
      ::core::result::Result::Ok(())
    }
  }

  impl Body for PartialItemRef<'_> {
    fn body_len(&self, _: &mut SizeCx<'_, Brina>) -> ::core::primitive::usize {
      0
    }
    fn encode_body(
      &self,
      _: &mut Out<'_>,
      _: &mut WriteCx<'_, Brina>,
    ) -> ::core::result::Result<(), EncodeError> {
      ::core::result::Result::Ok(())
    }
  }

  impl PartialBody<ItemSelector> for PartialItemRef<'_> {
    fn partial_body_len(
      &self,
      _: &ItemSelector,
      _: &mut SizeCx<'_, Brina>,
    ) -> ::core::primitive::usize {
      0
    }
    fn partial_encode_body(
      &self,
      _: &ItemSelector,
      _: &mut Out<'_>,
      _: &mut WriteCx<'_, Brina>,
    ) -> ::core::result::Result<(), EncodeError> {
      ::core::result::Result::Ok(())
    }
  }

  impl<'de, A> DecodeBody<'de, A> for Item {
    fn decode_body(
      _: &mut Reader<'de>,
      _: &mut DecodeCx<'_, Brina, A>,
    ) -> ::core::result::Result<Self, DecodeError> {
      ::core::result::Result::Ok(Self { id: 0 })
    }
  }

  impl<'de, A> PartialDecodeBody<'de, ItemSelector, A> for PartialItem {
    fn partial_decode_body(
      _: &mut Reader<'de>,
      _: &ItemSelector,
      _: &mut DecodeCx<'_, Brina, A>,
    ) -> ::core::result::Result<Self, DecodeError> {
      ::core::result::Result::Ok(Self {
        id: ::core::option::Option::None,
      })
    }
  }

  impl<'de, A> DecodeBody<'de, A> for ItemRef<'de> {
    fn decode_body(
      _: &mut Reader<'de>,
      _: &mut DecodeCx<'_, Brina, A>,
    ) -> ::core::result::Result<Self, DecodeError> {
      ::core::result::Result::Ok(Self {
        id: 0,
        __meta: Meta::new(),
      })
    }
  }

  impl<'de, A> PartialDecodeBody<'de, ItemSelector, A> for PartialItemRef<'de> {
    fn partial_decode_body(
      _: &mut Reader<'de>,
      _: &ItemSelector,
      _: &mut DecodeCx<'_, Brina, A>,
    ) -> ::core::result::Result<Self, DecodeError> {
      ::core::result::Result::Ok(Self {
        id: ::core::option::Option::None,
        __meta: Meta::new(),
      })
    }
  }

  impl<A> IntoOwnedShape<Brina, Item, A> for ItemRef<'_> {
    fn to_owned_shape(
      &self,
      _: &mut DecodeCx<'_, Brina, A>,
    ) -> ::core::result::Result<Item, DecodeError> {
      ::core::result::Result::Ok(Item { id: self.id })
    }
  }

  impl<A> IntoOwnedShape<Brina, PartialItem, A> for PartialItemRef<'_> {
    fn to_owned_shape(
      &self,
      _: &mut DecodeCx<'_, Brina, A>,
    ) -> ::core::result::Result<PartialItem, DecodeError> {
      ::core::result::Result::Ok(PartialItem { id: self.id })
    }
  }

  brina_proto::brina_codec! {
    message [] Item;
    shapes [] 'a Item = PartialItem, ItemRef<'a>, PartialItemRef<'a>;
  }

  #[derive(
    ::core::fmt::Debug,
    ::core::clone::Clone,
    ::core::marker::Copy,
    ::core::cmp::PartialEq,
    ::core::cmp::Eq,
  )]
  pub struct Choice;

  #[derive(
    ::core::fmt::Debug,
    ::core::clone::Clone,
    ::core::marker::Copy,
    ::core::cmp::PartialEq,
    ::core::cmp::Eq,
  )]
  pub struct PartialChoice;

  #[derive(::core::fmt::Debug, ::core::clone::Clone, ::core::marker::Copy)]
  pub struct ChoiceRef<'a>(::core::marker::PhantomData<&'a ()>);

  #[derive(::core::fmt::Debug, ::core::clone::Clone, ::core::marker::Copy)]
  pub struct PartialChoiceRef<'a>(::core::marker::PhantomData<&'a ()>);

  impl Selectable for Choice {
    type Selector = ItemSelector;
    type Null = Never;
  }

  impl OwnedShape for Choice {
    type Partial = PartialChoice;
    type PartialValue = PartialChoice;
  }

  impl<A> Complete<A> for Choice {
    fn into_partial(
      self,
      _: &mut Budget<A>,
    ) -> ::core::result::Result<Self::Partial, CompleteError> {
      ::core::result::Result::Ok(PartialChoice)
    }
    fn into_partial_value(
      self,
      _: &mut Budget<A>,
    ) -> ::core::result::Result<::core::option::Option<Self::PartialValue>, CompleteError> {
      ::core::result::Result::Ok(::core::option::Option::Some(PartialChoice))
    }
    fn complete(
      _: Self::Partial,
      _: &mut Budget<A>,
    ) -> ::core::result::Result<Self, CompleteError> {
      ::core::result::Result::Ok(Self)
    }
    fn complete_value(
      _: Self::PartialValue,
      _: &mut Budget<A>,
    ) -> ::core::result::Result<Self, CompleteError> {
      ::core::result::Result::Ok(Self)
    }
  }

  impl Keep<ItemSelector> for PartialChoice {
    fn keep(&mut self, _: &ItemSelector, _: &mut Budget) -> ::core::result::Result<(), KeepError> {
      ::core::result::Result::Ok(())
    }
  }

  impl Keep<ItemSelector> for PartialChoiceRef<'_> {
    fn keep(&mut self, _: &ItemSelector, _: &mut Budget) -> ::core::result::Result<(), KeepError> {
      ::core::result::Result::Ok(())
    }
  }

  macro_rules! trivial_body {
    ($shape:ty) => {
      impl Body for $shape {
        fn body_len(&self, _: &mut SizeCx<'_, Brina>) -> ::core::primitive::usize {
          0
        }
        fn encode_body(
          &self,
          _: &mut Out<'_>,
          _: &mut WriteCx<'_, Brina>,
        ) -> ::core::result::Result<(), EncodeError> {
          ::core::result::Result::Ok(())
        }
      }
      impl PartialBody<ItemSelector> for $shape {
        fn partial_body_len(
          &self,
          _: &ItemSelector,
          _: &mut SizeCx<'_, Brina>,
        ) -> ::core::primitive::usize {
          0
        }
        fn partial_encode_body(
          &self,
          _: &ItemSelector,
          _: &mut Out<'_>,
          _: &mut WriteCx<'_, Brina>,
        ) -> ::core::result::Result<(), EncodeError> {
          ::core::result::Result::Ok(())
        }
      }
    };
  }
  trivial_body!(Choice);
  trivial_body!(PartialChoice);
  trivial_body!(ChoiceRef<'_>);
  trivial_body!(PartialChoiceRef<'_>);

  impl<'de, A> DecodeBody<'de, A> for Choice {
    fn decode_body(
      _: &mut Reader<'de>,
      _: &mut DecodeCx<'_, Brina, A>,
    ) -> ::core::result::Result<Self, DecodeError> {
      ::core::result::Result::Ok(Self)
    }
  }

  impl<'de, A> PartialDecodeBody<'de, ItemSelector, A> for PartialChoice {
    fn partial_decode_body(
      _: &mut Reader<'de>,
      _: &ItemSelector,
      _: &mut DecodeCx<'_, Brina, A>,
    ) -> ::core::result::Result<Self, DecodeError> {
      ::core::result::Result::Ok(Self)
    }
  }

  impl<'de, A> DecodeBody<'de, A> for ChoiceRef<'de> {
    fn decode_body(
      _: &mut Reader<'de>,
      _: &mut DecodeCx<'_, Brina, A>,
    ) -> ::core::result::Result<Self, DecodeError> {
      ::core::result::Result::Ok(Self(::core::marker::PhantomData))
    }
  }

  impl<'de, A> PartialDecodeBody<'de, ItemSelector, A> for PartialChoiceRef<'de> {
    fn partial_decode_body(
      _: &mut Reader<'de>,
      _: &ItemSelector,
      _: &mut DecodeCx<'_, Brina, A>,
    ) -> ::core::result::Result<Self, DecodeError> {
      ::core::result::Result::Ok(Self(::core::marker::PhantomData))
    }
  }

  impl<A> IntoOwnedShape<Brina, Choice, A> for ChoiceRef<'_> {
    fn to_owned_shape(
      &self,
      _: &mut DecodeCx<'_, Brina, A>,
    ) -> ::core::result::Result<Choice, DecodeError> {
      ::core::result::Result::Ok(Choice)
    }
  }

  impl<A> IntoOwnedShape<Brina, PartialChoice, A> for PartialChoiceRef<'_> {
    fn to_owned_shape(
      &self,
      _: &mut DecodeCx<'_, Brina, A>,
    ) -> ::core::result::Result<PartialChoice, DecodeError> {
      ::core::result::Result::Ok(PartialChoice)
    }
  }

  brina_proto::brina_codec! {
    numbered message [] Choice as [] Choice, UnionMarker;
    numbered shapes [] for [A: brina_proto::alloc::Allocator,] where [A: ::core::clone::Clone] in A: 'a
      Choice = PartialChoice, ChoiceRef<'a>, PartialChoiceRef<'a>
      as [] Choice, UnionMarker where [Choice: ::core::marker::Copy];
  }

  pub struct OneShape<'a>(::core::marker::PhantomData<&'a ()>);
  impl Selectable for OneShape<'_> {
    type Selector = ItemSelector;
    type Null = Never;
  }
  impl Body for OneShape<'_> {
    fn body_len(&self, _: &mut SizeCx<'_, Brina>) -> ::core::primitive::usize {
      0
    }
    fn encode_body(
      &self,
      _: &mut Out<'_>,
      _: &mut WriteCx<'_, Brina>,
    ) -> ::core::result::Result<(), EncodeError> {
      ::core::result::Result::Ok(())
    }
  }
  impl PartialBody<ItemSelector> for OneShape<'_> {
    fn partial_body_len(
      &self,
      _: &ItemSelector,
      _: &mut SizeCx<'_, Brina>,
    ) -> ::core::primitive::usize {
      0
    }
    fn partial_encode_body(
      &self,
      _: &ItemSelector,
      _: &mut Out<'_>,
      _: &mut WriteCx<'_, Brina>,
    ) -> ::core::result::Result<(), EncodeError> {
      ::core::result::Result::Ok(())
    }
  }
  impl<'de: 'a, 'a, A> DecodeBody<'de, A> for OneShape<'a> {
    fn decode_body(
      _: &mut Reader<'de>,
      _: &mut DecodeCx<'_, Brina, A>,
    ) -> ::core::result::Result<Self, DecodeError> {
      ::core::result::Result::Ok(Self(::core::marker::PhantomData))
    }
  }
  impl<'de: 'a, 'a, A> PartialDecodeBody<'de, ItemSelector, A> for OneShape<'a> {
    fn partial_decode_body(
      _: &mut Reader<'de>,
      _: &ItemSelector,
      _: &mut DecodeCx<'_, Brina, A>,
    ) -> ::core::result::Result<Self, DecodeError> {
      ::core::result::Result::Ok(Self(::core::marker::PhantomData))
    }
  }

  pub struct TrailingWrap;
  impl Selectable for TrailingWrap {
    type Selector = ItemSelector;
    type Null = Never;
  }
  impl Message for TrailingWrap {
    type Index = ItemIndex;
    const NAME: &'static ::core::primitive::str = "TrailingWrap";
    const TAGS: &'static [::core::primitive::u32] = &[1];
    fn selects(sel: &Self::Selector, field: Self::Index) -> ::core::primitive::bool {
      sel.contains(field)
    }
  }
  impl Body for TrailingWrap {
    fn body_len(&self, _: &mut SizeCx<'_, Brina>) -> ::core::primitive::usize {
      0
    }
    fn encode_body(
      &self,
      _: &mut Out<'_>,
      _: &mut WriteCx<'_, Brina>,
    ) -> ::core::result::Result<(), EncodeError> {
      ::core::result::Result::Ok(())
    }
  }
  impl PartialBody<ItemSelector> for TrailingWrap {
    fn partial_body_len(
      &self,
      _: &ItemSelector,
      _: &mut SizeCx<'_, Brina>,
    ) -> ::core::primitive::usize {
      0
    }
    fn partial_encode_body(
      &self,
      _: &ItemSelector,
      _: &mut Out<'_>,
      _: &mut WriteCx<'_, Brina>,
    ) -> ::core::result::Result<(), EncodeError> {
      ::core::result::Result::Ok(())
    }
  }

  brina_proto::brina_codec! {
    numbered message ['a] OneShape<'a> as [] OneShape<'a>, UnionMarker;
    numbered read ['de: 'a, 'a] 'de OneShape<'a> as OneShape<'a>, UnionMarker;
    numbered read_part ['de: 'a, 'a] 'de OneShape<'a> as OneShape<'a>, UnionMarker;
    message [] TrailingWrap;
  }

  #[derive(
    ::core::fmt::Debug,
    ::core::clone::Clone,
    ::core::marker::Copy,
    ::core::cmp::PartialEq,
    ::core::cmp::Eq,
  )]
  pub enum Code {
    One,
  }

  impl Enum for Code {
    type Repr = ::core::primitive::u8;
    const NAME: &'static ::core::primitive::str = "Code";
    fn number(self) -> ::core::primitive::u8 {
      1
    }
    fn from_number(n: ::core::primitive::u8) -> ::core::option::Option<Self> {
      if n == 1 {
        ::core::option::Option::Some(Self::One)
      } else {
        ::core::option::Option::None
      }
    }
  }

  brina_proto::enum_leaf!(Code: Brina);

  #[derive(
    ::core::fmt::Debug,
    ::core::clone::Clone,
    ::core::marker::Copy,
    ::core::cmp::PartialEq,
    ::core::cmp::Eq,
  )]
  pub struct UserId(::core::primitive::u32);

  impl Proxy for UserId {
    type For = Self;
    type Repr = ::core::primitive::u32;
    const EVERY_PATTERN: ::core::primitive::bool = true;
    fn to_repr(value: &Self::For) -> Self::Repr {
      value.0
    }
    fn from_repr(
      repr: Self::Repr,
    ) -> ::core::result::Result<Self::For, brina_proto::error::Rejected> {
      ::core::result::Result::Ok(Self(repr))
    }
  }

  brina_proto::leaf!(UserId: Brina);
}

#[test]
fn exported_macros_compile_with_shadowed_prelude() {
  let item = shadowed_prelude::Item { id: 9 };
  let part = item.into_partial().unwrap();
  assert_eq!(part.complete().unwrap(), item);
  assert_eq!(shadowed_prelude::ItemIndex::Id.place(), 0);
}
