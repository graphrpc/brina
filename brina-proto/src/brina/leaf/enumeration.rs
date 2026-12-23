//! Enums, as the varint of their number.
//!
//! No blanket impl over every [`Enum`] can give them their codecs: it would overlap with the impls
//! for `&T` and `Box<T>`. So a macro writes them for each enum, and what it needs of the library is
//! here.

use crate::{
  codec::{Decode, PartialEncode},
  context::DecodeCx,
  enumeration::{Enum, EnumRepr},
  error::{DecodeError, DecodeErrorKind, EncodeError},
  brina::{Brina, Out, Reader, WireType, flavor::varint_len},
  marker::{EnumMarker, Leaf, Wire},
};

impl<E: Enum> Wire<Brina> for EnumMarker<E> {
  const WIRE_TYPE: Option<WireType> = Some(WireType::Varint);
  const ZIGZAG: bool = <E::Repr as EnumRepr>::SIGNED;
}

impl<E> Leaf<Brina> for EnumMarker<E>
where
  E: Enum + PartialEncode<Brina, Self> + for<'de> Decode<'de, Brina, Self>,
{
  type Ref<'a>
    = E
  where
    Self: 'a;

  #[inline]
  fn decode_ref<'a>(r: &mut Reader<'a>, cx: &mut DecodeCx<'_, Brina>) -> Result<E, DecodeError>
  where
    Self: 'a,
  {
    <E as Decode<'a, Brina, Self>>::decode(r, cx)
  }
}

/// How many bytes [`enum_encode`] writes.
#[inline]
pub fn enum_encoded_len<E: Enum>(value: E) -> usize {
  varint_len(value.number().to_varint())
}

/// Writes the number of `value`.
///
/// # Errors
///
/// Those of the writer.
#[inline]
pub fn enum_encode<E: Enum>(value: E, out: &mut Out<'_>) -> Result<(), EncodeError> {
  out.varint32(value.number().to_varint())
}

/// Reads the number of an `E`. The type of the numbers is asked first, and then the enum.
///
/// # Errors
///
/// [`IntegerOverflow`](DecodeErrorKind::IntegerOverflow) for a number that the type of the numbers
/// does not hold, [`UnknownEnumValue`](DecodeErrorKind::UnknownEnumValue) for one that a closed enum
/// does not list, and those of the varint.
#[inline]
pub fn enum_decode<E: Enum>(r: &mut Reader<'_>) -> Result<E, DecodeError> {
  let at = r.offset();
  let varint = r.varint32()?;
  let number = <E::Repr as EnumRepr>::from_varint(varint)
    .ok_or(DecodeError::new(DecodeErrorKind::IntegerOverflow, at))?;
  E::from_number(number).ok_or(DecodeError::new(DecodeErrorKind::UnknownEnumValue, at))
}

/// Writes all that the enum `$ty` needs to be a leaf, under the flavor that is named:
/// `enum_leaf!(Color: Brina)`. `$ty` implements [`Enum`](crate::enumeration::Enum).
///
/// It gives the enum the shapes of a leaf, [`Number`](crate::numbers::Number) for its lists, and the
/// codecs under [`EnumMarker<$ty>`](crate::marker::EnumMarker). Its three markers are all that one.
///
/// A schema compiler calls it, from a file that somebody commits. So its grammar changes with a
/// breaking release alone.
#[doc(hidden)]
#[macro_export]
macro_rules! enum_leaf {
  ($ty:ty: Brina) => {
    $crate::__whole_leaf!($ty);
    $crate::__copied_leaf!($ty);

    impl $crate::numbers::Number for $ty {
      type Raw = <<$ty as $crate::enumeration::Enum>::Repr as $crate::numbers::Number>::Raw;

      #[inline]
      fn from_raw(raw: Self::Raw) -> ::core::option::Option<Self> {
        <<$ty as $crate::enumeration::Enum>::Repr as $crate::numbers::Number>::from_raw(raw)
          .and_then(<$ty as $crate::enumeration::Enum>::from_number)
      }
    }

    impl $crate::codec::Encode<$crate::brina::Brina, $crate::marker::EnumMarker<$ty>> for $ty {
      #[inline]
      fn encoded_len(
        &self,
        _: &mut $crate::context::SizeCx<'_, $crate::brina::Brina>,
      ) -> ::core::primitive::usize {
        $crate::brina::__private::enum_encoded_len(*self)
      }

      #[inline]
      fn encode(
        &self,
        out: &mut $crate::brina::Out<'_>,
        _: &mut $crate::context::WriteCx<'_, $crate::brina::Brina>,
      ) -> ::core::result::Result<(), $crate::error::EncodeError> {
        $crate::brina::__private::enum_encode(*self, out)
      }
    }

    impl<'de> $crate::codec::Decode<'de, $crate::brina::Brina, $crate::marker::EnumMarker<$ty>>
      for $ty
    {
      #[inline]
      fn decode(
        r: &mut $crate::brina::Reader<'de>,
        _: &mut $crate::context::DecodeCx<'_, $crate::brina::Brina>,
      ) -> ::core::result::Result<Self, $crate::error::DecodeError> {
        $crate::brina::__private::enum_decode(r)
      }

      #[inline]
      fn merge(
        self,
        r: &mut $crate::brina::Reader<'de>,
        cx: &mut $crate::context::DecodeCx<'_, $crate::brina::Brina>,
      ) -> ::core::result::Result<Self, $crate::error::DecodeError> {
        <Self as $crate::codec::Decode<
              'de,
              $crate::brina::Brina,
              $crate::marker::EnumMarker<$ty>,
            >>::decode(r, cx)
      }
    }

    $crate::__leaf_partial_encode!($crate::brina::Brina, $crate::marker::EnumMarker<$ty>, $ty);
    $crate::__leaf_partial_decode!($crate::brina::Brina, $crate::marker::EnumMarker<$ty>, $ty);
    $crate::__number_shape!(
      $crate::brina::Brina,
      $ty,
      $crate::marker::EnumMarker<$ty>,
      $crate::marker::EnumMarker<$ty>,
      $crate::marker::EnumMarker<$ty>
    );
  };
}
