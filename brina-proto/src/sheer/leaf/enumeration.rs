//! Enums, as the varint of their number.
//!
//! No blanket impl over every [`Enum`] can give them their codecs: it would overlap with the impls
//! for `&T` and `Box<T>`. So a macro writes them for each enum, and what it needs of the library is
//! here.

use crate::{
  codec::PartialEncode,
  context::DecodeCx,
  enumeration::{Enum, EnumRepr},
  error::{DecodeError, DecodeErrorKind, EncodeError},
  marker::{EnumMarker, Leaf, Wire},
  sheer::{Out, Reader, Sheer, WireType, flavor::varint_len},
};

impl<E: Enum> Wire<Sheer> for EnumMarker<E> {
  const WIRE_TYPE: Option<WireType> = Some(WireType::Varint);
  const ZIGZAG: bool = <E::Repr as EnumRepr>::SIGNED;
}

impl<E> Leaf<Sheer> for EnumMarker<E>
where
  E: Enum + PartialEncode<Sheer, Self>,
{
  type Ref<'a>
    = E
  where
    Self: 'a;

  // As the codec of each enum does. No bound can say that it is there under every allocator.
  #[inline]
  fn decode_ref<'a, A>(r: &mut Reader<'a>, _: &mut DecodeCx<'_, Sheer, A>) -> Result<E, DecodeError>
  where
    Self: 'a,
  {
    enum_decode(r)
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
/// `enum_leaf!(Color: Sheer)`. `$ty` implements [`Enum`](crate::enumeration::Enum).
///
/// It gives the enum the shapes of a leaf, [`Number`](crate::numbers::Number) for its lists, and the
/// codecs under [`EnumMarker<$ty>`](crate::marker::EnumMarker). Its three markers are all that one.
///
/// The derive calls it, and the two are released in one step. So it can change in any release.
#[doc(hidden)]
#[macro_export]
macro_rules! enum_leaf {
  ($ty:ty: Sheer) => {
    $crate::__whole_leaf!($ty);
    $crate::__copied_leaf!($ty);

    impl $crate::numbers::Number for $ty {
      type Raw = <<$ty as $crate::enumeration::Enum>::Repr as $crate::numbers::Number>::Raw;

      #[inline]
      fn from_raw(raw: <Self as $crate::numbers::Number>::Raw) -> ::core::option::Option<Self> {
        <<$ty as $crate::enumeration::Enum>::Repr as $crate::numbers::Number>::from_raw(raw)
          .and_then(<$ty as $crate::enumeration::Enum>::from_number)
      }
    }

    impl $crate::codec::Encode<$crate::sheer::Sheer, $crate::marker::EnumMarker<$ty>> for $ty {
      #[inline]
      fn encoded_len(
        &self,
        _: &mut $crate::context::SizeCx<'_, $crate::sheer::Sheer>,
      ) -> ::core::primitive::usize {
        $crate::sheer::__private::enum_encoded_len(*self)
      }

      #[inline]
      fn encode(
        &self,
        out: &mut $crate::sheer::Out<'_>,
        _: &mut $crate::context::WriteCx<'_, $crate::sheer::Sheer>,
      ) -> ::core::result::Result<(), $crate::error::EncodeError> {
        $crate::sheer::__private::enum_encode(*self, out)
      }
    }

    impl<'__brina_de, __BrinaA>
      $crate::codec::Decode<
        '__brina_de,
        $crate::sheer::Sheer,
        $crate::marker::EnumMarker<$ty>,
        __BrinaA,
      > for $ty
    {
      #[inline]
      fn decode(
        __brina_r: &mut $crate::sheer::Reader<'__brina_de>,
        _: &mut $crate::context::DecodeCx<'_, $crate::sheer::Sheer, __BrinaA>,
      ) -> ::core::result::Result<Self, $crate::error::DecodeError> {
        $crate::sheer::__private::enum_decode(__brina_r)
      }
    }

    $crate::__leaf_partial_encode!($crate::sheer::Sheer, $crate::marker::EnumMarker<$ty>, $ty);
    $crate::__leaf_partial_decode!($crate::sheer::Sheer, $crate::marker::EnumMarker<$ty>, $ty);
    $crate::__number_shape!(
      $crate::sheer::Sheer,
      $ty,
      $crate::marker::EnumMarker<$ty>,
      $crate::marker::EnumMarker<$ty>,
      $crate::marker::EnumMarker<$ty>
    );
  };
}
