//! A `Global`-only leaf type representing an external type whose memory cannot be directed to a
//! caller's allocator.

use brina_proto::{
  brina::{Brina, Out, Reader, WireType},
  codec::{Decode, Encode, PartialDecode, PartialEncode},
  context::{DecodeCx, SizeCx, WriteCx},
  error::{CompleteError, DecodeError, EncodeError, KeepError},
  limits::Budget,
  marker::StringMarker,
  shape::{Complete, Encodable, IntoOwnedShape, Keep, Never, OwnedShape, Selectable, Shape},
};

/// A URL backed by a [`String`], read under [`Global`](brina_proto::alloc::Global) alone.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Url(String);

impl Url {
  /// Creates a URL from its text.
  #[inline]
  pub fn new(raw: impl Into<String>) -> Self {
    Self(raw.into())
  }

  /// The text of this URL.
  #[inline]
  pub fn as_str(&self) -> &str {
    &self.0
  }
}

impl Selectable for Url {
  type Selector = ();
  type Null = Never;
}

impl OwnedShape for Url {
  type Partial = Self;
  type PartialValue = Self;
}

impl Keep<()> for Url {
  #[inline]
  fn keep(&mut self, _: &(), _: &mut Budget) -> Result<(), KeepError> {
    Ok(())
  }
}

impl Complete for Url {
  #[inline]
  fn into_partial(self, _: &mut Budget) -> Result<Self::Partial, CompleteError> {
    Ok(self)
  }

  #[inline]
  fn into_partial_value(self, _: &mut Budget) -> Result<Option<Self::PartialValue>, CompleteError> {
    Ok(Some(self))
  }

  #[inline]
  fn complete(partial: Self::Partial, _: &mut Budget) -> Result<Self, CompleteError> {
    Ok(partial)
  }

  #[inline]
  fn complete_value(partial: Self::PartialValue, _: &mut Budget) -> Result<Self, CompleteError> {
    Ok(partial)
  }

  #[inline]
  fn list_into_partial(
    list: Vec<Self>,
    _: &mut Budget,
  ) -> Result<Vec<Self::Partial>, CompleteError> {
    Ok(list)
  }

  #[inline]
  fn complete_list(list: Vec<Self::Partial>, _: &mut Budget) -> Result<Vec<Self>, CompleteError> {
    Ok(list)
  }
}

impl Encodable<Brina> for Url {
  type Value = StringMarker;
  type Single = StringMarker;
  type Element = StringMarker;
  const STREAM_ELEMENT: Option<WireType> = None;
}

impl Encode<Brina, StringMarker> for Url {
  #[inline]
  fn encoded_len(&self, cx: &mut SizeCx<'_, Brina>) -> usize {
    <str as Encode<Brina, StringMarker>>::encoded_len(&self.0, cx)
  }

  #[inline]
  fn encode(&self, out: &mut Out<'_>, cx: &mut WriteCx<'_, Brina>) -> Result<(), EncodeError> {
    <str as Encode<Brina, StringMarker>>::encode(&self.0, out, cx)
  }
}

impl PartialEncode<Brina, StringMarker> for Url {
  #[inline]
  fn partial_encoded_len(&self, _: &(), cx: &mut SizeCx<'_, Brina>) -> usize {
    self.encoded_len(cx)
  }

  #[inline]
  fn partial_encode(
    &self,
    _: &(),
    out: &mut Out<'_>,
    cx: &mut WriteCx<'_, Brina>,
  ) -> Result<(), EncodeError> {
    self.encode(out, cx)
  }
}

impl<'de> Decode<'de, Brina, StringMarker> for Url {
  #[inline]
  fn decode(r: &mut Reader<'de>, cx: &mut DecodeCx<'_, Brina>) -> Result<Self, DecodeError> {
    <String as Decode<'de, Brina, StringMarker>>::decode(r, cx).map(Self)
  }
}

impl<'de> PartialDecode<'de, Brina, StringMarker> for Url {
  #[inline]
  fn partial_decode(
    r: &mut Reader<'de>,
    _: &(),
    cx: &mut DecodeCx<'_, Brina>,
  ) -> Result<Self, DecodeError> {
    <Self as Decode<'de, Brina, StringMarker>>::decode(r, cx)
  }

  #[inline]
  fn partial_merge(
    self,
    r: &mut Reader<'de>,
    _: &(),
    cx: &mut DecodeCx<'_, Brina>,
  ) -> Result<Self, DecodeError> {
    <Self as Decode<'de, Brina, StringMarker>>::merge(self, r, cx)
  }
}

impl IntoOwnedShape<Brina, Url> for &str {
  #[inline]
  fn to_owned_shape(&self, cx: &mut DecodeCx<'_, Brina>) -> Result<Url, DecodeError> {
    <&str as IntoOwnedShape<Brina, String>>::to_owned_shape(self, cx).map(Url)
  }
}

impl Shape<Brina> for Url {
  type Ref<'a>
    = &'a str
  where
    Self: 'a;
  type PartialRef<'a>
    = &'a str
  where
    Self: 'a;
  type PartialRefValue<'a>
    = &'a str
  where
    Self: 'a;
  type ListRef<'a>
    = Vec<&'a str>
  where
    Self: 'a;
  type NullListRef<'a>
    = Vec<Option<&'a str>>
  where
    Self: 'a;
  type PartialListRef<'a>
    = Vec<&'a str>
  where
    Self: 'a;
  type NullPartialListRef<'a>
    = Vec<Option<&'a str>>
  where
    Self: 'a;

  #[inline]
  fn decode_ref<'a>(
    r: &mut Reader<'a>,
    cx: &mut DecodeCx<'_, Brina>,
  ) -> Result<&'a str, DecodeError>
  where
    Self: 'a,
  {
    <String as Shape<Brina>>::decode_ref(r, cx)
  }

  #[inline]
  fn decode_ref_element<'a>(
    r: &mut Reader<'a>,
    cx: &mut DecodeCx<'_, Brina>,
  ) -> Result<&'a str, DecodeError>
  where
    Self: 'a,
  {
    <String as Shape<Brina>>::decode_ref_element(r, cx)
  }

  #[inline]
  fn decode_partial_ref<'a>(
    r: &mut Reader<'a>,
    sel: &(),
    cx: &mut DecodeCx<'_, Brina>,
  ) -> Result<&'a str, DecodeError>
  where
    Self: 'a,
  {
    <String as Shape<Brina>>::decode_partial_ref(r, sel, cx)
  }

  #[inline]
  fn decode_partial_ref_single<'a>(
    r: &mut Reader<'a>,
    sel: &(),
    cx: &mut DecodeCx<'_, Brina>,
  ) -> Result<&'a str, DecodeError>
  where
    Self: 'a,
  {
    <String as Shape<Brina>>::decode_partial_ref_single(r, sel, cx)
  }

  #[inline]
  fn decode_partial_ref_element<'a>(
    r: &mut Reader<'a>,
    sel: &(),
    cx: &mut DecodeCx<'_, Brina>,
  ) -> Result<&'a str, DecodeError>
  where
    Self: 'a,
  {
    <String as Shape<Brina>>::decode_partial_ref_element(r, sel, cx)
  }
}
