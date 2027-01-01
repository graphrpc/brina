//! Small numeric messages used as members of a union and an interface.

use brina_proto::{
  alloc::Allocator,
  brina::{
    Brina, DecodeBody, Key, Meta, PartialDecodeBody, Pass, Reader, SingleOf, ValueOf, Whole,
    WriteFields,
    field::{
      Form, Head, finish_field, finish_field_ref, null_element, read_fields, read_selected_fields,
    },
  },
  context::DecodeCx,
  error::{CompleteError, DecodeError, KeepError},
  limits::Budget,
  narrow::{complete_field, keep_field},
  shape::{Complete, IntoOwnedShape, Keep, Message, Never, OwnedShape, Selectable, ascending},
};

macro_rules! numeric_message {
  (
    $name:ident, $partial:ident, $lent:ident, $lent_partial:ident, $lent_name:literal, $lent_partial_name:literal,
    $selector:ident, $index:ident {
      $( $field:ident, $want:ident, $set:ident, $variant:ident, $tag:literal, $place:literal; )+
    }
  ) => {
    /// A complete numeric message.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct $name { $(pub $field: u32,)+ }

    /// A partial numeric message.
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct $partial { $(pub $field: Option<u32>,)+ }

    /// A complete numeric message borrowed from an input.
    pub struct $lent<'a> { $($field: u32,)+ __meta: Meta<'a> }

    /// A partial numeric message borrowed from an input.
    pub struct $lent_partial<'a> { $($field: Option<u32>,)+ __meta: Meta<'a> }

    brina_proto::borrowed_shape! {
      ['a] $lent<'a> as $lent_name {
        $( $field -> u32 = copy, )+
      }
    }
    brina_proto::borrowed_shape! {
      ['a] $lent_partial<'a> as $lent_partial_name {
        $( $field -> Option<u32> = copy, )+
      }
    }
    brina_proto::message_selector! {
      /// A selector over this message's declared tags.
      tagged inside pub $selector [] $index 1 {
        $( $field $want $set: () = $variant $place, )+
      }
    }

    impl Selectable for $name {
      type Selector = $selector;
      type Null = Never;
    }
    impl Message for $name {
      type Index = $index;
      const NAME: &'static str = stringify!($name);
      const TAGS: &'static [u32] = ascending(&[$($tag),+]);
      fn selects(sel: &Self::Selector, field: Self::Index) -> bool { sel.contains(field) }
    }
    impl OwnedShape for $name {
      type Partial = $partial;
      type PartialValue = $partial;
    }
    impl<A: Allocator + Clone> Complete<A> for $name {
      fn into_partial(self, budget: &mut Budget<A>) -> Result<Self::Partial, CompleteError> {
        Ok($partial { $($field: Complete::into_partial_value(self.$field, budget)?,)+ })
      }
      fn into_partial_value(self, budget: &mut Budget<A>) -> Result<Option<Self::PartialValue>, CompleteError> {
        Complete::into_partial(self, budget).map(Some)
      }
      fn complete(partial: Self::Partial, budget: &mut Budget<A>) -> Result<Self, CompleteError> {
        Ok(Self { $($field: complete_field::<u32, _>(partial.$field, concat!(stringify!($name), ".", stringify!($field)), budget)?,)+ })
      }
      fn complete_value(partial: Self::PartialValue, budget: &mut Budget<A>) -> Result<Self, CompleteError> {
        Self::complete(partial, budget)
      }
    }
    brina_proto::message_parts! {
      [] $name, $partial;
      for [A: Allocator + Clone] in A { $($field,)+ }
    }
    impl Keep<$selector> for $partial {
      fn keep(&mut self, sel: &$selector, budget: &mut Budget) -> Result<(), KeepError> {
        $(keep_field(&mut self.$field, sel.$want(), budget)?;)+
        Ok(())
      }
    }
    impl Keep<$selector> for $lent_partial<'_> {
      fn keep(&mut self, sel: &$selector, budget: &mut Budget) -> Result<(), KeepError> {
        $(keep_field(&mut self.$field, sel.$want(), budget)?;)+
        Ok(())
      }
    }
    impl Whole for $name { type Selector = $selector; }
    impl Whole for $partial { type Selector = $selector; }
    impl Whole for $lent<'_> { type Selector = $selector; }
    impl Whole for $lent_partial<'_> { type Selector = $selector; }
    impl WriteFields<$selector> for $name {
      fn write_fields<P: Pass>(&self, sel: &$selector, to: &mut P) -> Result<(), P::Stop> {
        $(to.field::<SingleOf<u32>, _>(&Head::field::<SingleOf<u32>>($tag), Some(&self.$field), sel.$want())?;)+
        Ok(())
      }
    }
    impl WriteFields<$selector> for $partial {
      fn write_fields<P: Pass>(&self, sel: &$selector, to: &mut P) -> Result<(), P::Stop> {
        $(to.field::<ValueOf<u32>, _>(&Head::field::<SingleOf<u32>>($tag), self.$field.as_ref(), sel.$want())?;)+
        Ok(())
      }
    }
    impl WriteFields<$selector> for $lent<'_> {
      fn write_fields<P: Pass>(&self, sel: &$selector, to: &mut P) -> Result<(), P::Stop> {
        $(to.field::<SingleOf<u32>, _>(&Head::field::<SingleOf<u32>>($tag), Some(&self.$field), sel.$want())?;)+
        Ok(())
      }
    }
    impl WriteFields<$selector> for $lent_partial<'_> {
      fn write_fields<P: Pass>(&self, sel: &$selector, to: &mut P) -> Result<(), P::Stop> {
        $(to.field::<ValueOf<u32>, _>(&Head::field::<SingleOf<u32>>($tag), self.$field.as_ref(), sel.$want())?;)+
        Ok(())
      }
    }
    impl $name {
      fn field_of(key: Key) -> Option<($index, Form)> {
        $(if key.identifier() == Head::field::<SingleOf<u32>>($tag).identifier() {
          return Some(($index::$variant, Form::Value));
        })+
        null_element(key, Self::TAGS, $index::at)
      }
    }
    impl $name {
      fn read_with<A: Allocator + Clone>(old: Option<Self>, r: &mut Reader<'_>, cx: &mut DecodeCx<'_, Brina, A>) -> Result<Self, DecodeError> {
        let at = r.offset();
        $(let mut $field = old.as_ref().map(|old| old.$field);)+
        read_fields::<1, _, _>(r, cx, |key| Self::field_of(key), |field, record| match field {
          $($index::$variant => record.value::<SingleOf<u32>, _>(&mut $field),)+
        })?;
        Ok(Self { $($field: finish_field::<SingleOf<u32>, _, _>($field, concat!(stringify!($name), ".", stringify!($field)), at, cx)?,)+ })
      }
    }
    impl<'de, A: Allocator + Clone> DecodeBody<'de, A> for $name {
      fn decode_body(r: &mut Reader<'de>, cx: &mut DecodeCx<'_, Brina, A>) -> Result<Self, DecodeError> {
        Self::read_with(None, r, cx)
      }
      fn merge_body(self, r: &mut Reader<'de>, cx: &mut DecodeCx<'_, Brina, A>) -> Result<Self, DecodeError> {
        Self::read_with(Some(self), r, cx)
      }
    }
    impl<'de, A: Allocator + Clone> PartialDecodeBody<'de, $selector, A> for $partial {
      fn partial_decode_body(r: &mut Reader<'de>, sel: &$selector, cx: &mut DecodeCx<'_, Brina, A>) -> Result<Self, DecodeError> {
        Self::default().partial_merge_body(r, sel, cx)
      }
      fn partial_merge_body(mut self, r: &mut Reader<'de>, sel: &$selector, cx: &mut DecodeCx<'_, Brina, A>) -> Result<Self, DecodeError> {
        read_selected_fields::<1, _, _>(r, cx, |key| $name::field_of(key), |field| sel.contains(field), |field, record| match field {
          $($index::$variant => record.value_through::<ValueOf<u32>, _>(&mut self.$field, sel.$want()),)+
        })?;
        Ok(self)
      }
    }
    impl<'a, A: Allocator + Clone> DecodeBody<'a, A> for $lent<'a> {
      const SINGLE_BODY: bool = true;

      fn decode_body(r: &mut Reader<'a>, cx: &mut DecodeCx<'_, Brina, A>) -> Result<Self, DecodeError> {
        let at = r.offset();
        $(let mut $field = None;)+
        read_fields::<1, _, _>(r, cx, |key| $name::field_of(key), |field, record| match field {
          $($index::$variant => record.value_ref::<u32>(&mut $field),)+
        })?;
        Ok(Self { $($field: finish_field_ref::<u32, _>($field, concat!(stringify!($name), ".", stringify!($field)), at, cx)?,)+ __meta: Meta::new() })
      }
    }
    impl<'a, A: Allocator + Clone> PartialDecodeBody<'a, $selector, A> for $lent_partial<'a> {
      const SINGLE_BODY: bool = true;

      fn partial_decode_body(r: &mut Reader<'a>, sel: &$selector, cx: &mut DecodeCx<'_, Brina, A>) -> Result<Self, DecodeError> {
        let mut result = Self { $($field: None,)+ __meta: Meta::new() };
        read_selected_fields::<1, _, _>(r, cx, |key| $name::field_of(key), |field| sel.contains(field), |field, record| match field {
          $($index::$variant => record.value_ref_through::<u32>(&mut result.$field, sel.$want()),)+
        })?;
        Ok(result)
      }
    }
    brina_proto::brina_codec! {
      message [] $name;
      shapes [] for [A: Allocator + Clone] in A: 'a $name = $partial, $lent<'a>, $lent_partial<'a>;
      read ['a,] for [A: Allocator + Clone] in A: 'a $lent<'a> as $name;
      read_part ['a,] for [A: Allocator + Clone] in A: 'a $lent_partial<'a> as $name;
    }
    impl<A> IntoOwnedShape<Brina, $name, A> for $lent<'_> {
      fn to_owned_shape(&self, _: &mut DecodeCx<'_, Brina, A>) -> Result<$name, DecodeError> {
        Ok($name { $($field: self.$field,)+ })
      }
    }
    impl<A> IntoOwnedShape<Brina, $partial, A> for $lent_partial<'_> {
      fn to_owned_shape(&self, _: &mut DecodeCx<'_, Brina, A>) -> Result<$partial, DecodeError> {
        Ok($partial { $($field: self.$field,)+ })
      }
    }
  };
}

numeric_message!(Alpha, PartialAlpha, AlphaRef, PartialAlphaRef, "AlphaRef", "PartialAlphaRef", AlphaSelector, AlphaIndex {
  id, want_id, set_id, Id, 1, 0;
  extra, want_extra, set_extra, Extra, 2, 1;
  code, want_code, set_code, Code, 3, 2;
});

numeric_message!(Beta, PartialBeta, BetaRef, PartialBetaRef, "BetaRef", "PartialBetaRef", BetaSelector, BetaIndex {
  id, want_id, set_id, Id, 1, 0;
  code, want_code, set_code, Code, 3, 1;
  extra, want_extra, set_extra, Extra, 5, 2;
});

numeric_message!(NodeFields, PartialNodeFields, NodeFieldsRef, PartialNodeFieldsRef, "NodeFieldsRef", "PartialNodeFieldsRef", NodeFieldsSelector, NodeFieldsIndex {
  id, want_id, set_id, Id, 1, 0;
  code, want_code, set_code, Code, 3, 1;
});
