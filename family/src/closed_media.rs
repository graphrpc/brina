//! A closed union whose members need no allocator.
use crate::{
  media::{MediaSelector, id, keep_member, selected_len, write_selected},
  numeric::{
    Alpha, AlphaRef, AlphaSelector, Beta, BetaRef, BetaSelector, PartialAlpha, PartialAlphaRef,
    PartialBeta, PartialBetaRef,
  },
};
use brina_proto::{
  alloc::Allocator,
  brina::{Body, Brina, DecodeBody, Out, PartialBody, PartialDecodeBody, Reader},
  context::{DecodeCx, SizeCx, WriteCx},
  error::{CompleteError, DecodeError, DecodeErrorKind, EncodeError, KeepError},
  limits::Budget,
  selector::Want,
  shape::{Complete, IntoOwnedShape, Keep, Never, OwnedShape, Selectable},
};

/// A known member of a closed union.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ClosedMedia {
  /// An alpha member.
  Alpha(Alpha),
  /// A beta member.
  Beta(Beta),
}
/// A partial member of a closed union.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PartialClosedMedia {
  /// An alpha member.
  Alpha(PartialAlpha),
  /// A beta member.
  Beta(PartialBeta),
}
/// A closed union borrowing its member from the input.
#[derive(Debug, Clone)]
pub enum ClosedMediaRef<'a> {
  /// An alpha member.
  Alpha(AlphaRef<'a>),
  /// A beta member.
  Beta(BetaRef<'a>),
}
/// A partial closed union borrowing its member from the input.
#[derive(Debug, Clone)]
pub enum PartialClosedMediaRef<'a> {
  /// An alpha member.
  Alpha(PartialAlphaRef<'a>),
  /// A beta member.
  Beta(PartialBetaRef<'a>),
}
impl Selectable for ClosedMedia {
  type Selector = MediaSelector;
  type Null = Never;
}
impl Selectable for ClosedMediaRef<'_> {
  type Selector = MediaSelector;
  type Null = Never;
}
impl OwnedShape for ClosedMedia {
  type Partial = PartialClosedMedia;
  type PartialValue = PartialClosedMedia;
}
impl<A: Allocator + Clone> Complete<A> for ClosedMedia {
  fn into_partial(self, budget: &mut Budget<A>) -> Result<Self::Partial, CompleteError> {
    Ok(match self {
      Self::Alpha(v) => PartialClosedMedia::Alpha(Complete::into_partial(v, budget)?),
      Self::Beta(v) => PartialClosedMedia::Beta(Complete::into_partial(v, budget)?),
    })
  }
  fn into_partial_value(
    self,
    budget: &mut Budget<A>,
  ) -> Result<Option<Self::PartialValue>, CompleteError> {
    Complete::into_partial(self, budget).map(Some)
  }
  fn complete(part: Self::Partial, budget: &mut Budget<A>) -> Result<Self, CompleteError> {
    Ok(match part {
      PartialClosedMedia::Alpha(v) => Self::Alpha(Complete::complete(v, budget)?),
      PartialClosedMedia::Beta(v) => Self::Beta(Complete::complete(v, budget)?),
    })
  }
  fn complete_value(
    part: Self::PartialValue,
    budget: &mut Budget<A>,
  ) -> Result<Self, CompleteError> {
    Self::complete(part, budget)
  }
}
macro_rules! keep {
  ([$($generics:tt)*] $shape:ty) => { impl<$($generics)*> Keep<MediaSelector> for $shape {
    fn keep(&mut self, sel: &MediaSelector, budget: &mut Budget) -> Result<(), KeepError> {
      match self { Self::Alpha(v) => keep_member(v, sel.want_alpha(), &AlphaSelector::NONE, budget), Self::Beta(v) => keep_member(v, sel.want_beta(), &BetaSelector::NONE, budget) }
    }
  } };
}
keep!([] PartialClosedMedia);
keep!([] PartialClosedMediaRef<'_>);
macro_rules! partial_body {
  ([$($generics:tt)*] $shape:ty) => { impl<$($generics)*> PartialBody<MediaSelector> for $shape {
    fn partial_body_len(&self, sel: &MediaSelector, cx: &mut SizeCx<'_, Brina>) -> usize {
      match self {
        Self::Alpha(v) => 1usize.saturating_add(selected_len(v, sel.want_alpha(), &AlphaSelector::NONE, cx)),
        Self::Beta(v) => 1usize.saturating_add(selected_len(v, sel.want_beta(), &BetaSelector::NONE, cx)),
      }
    }
    fn partial_encode_body(&self, sel: &MediaSelector, out: &mut Out<'_>, cx: &mut WriteCx<'_, Brina>) -> Result<(), EncodeError> {
      match self { Self::Alpha(v) => { out.varint32(1)?; write_selected(v, sel.want_alpha(), &AlphaSelector::NONE, out, cx) }, Self::Beta(v) => { out.varint32(2)?; write_selected(v, sel.want_beta(), &BetaSelector::NONE, out, cx) } }
    }
  } };
}
partial_body!([] ClosedMedia);
partial_body!([] PartialClosedMedia);
partial_body!([] ClosedMediaRef<'_>);
partial_body!([] PartialClosedMediaRef<'_>);
macro_rules! full_body {
  ([$($generics:tt)*] $shape:ty) => { impl<$($generics)*> Body for $shape {
    fn body_len(&self, cx: &mut SizeCx<'_, Brina>) -> usize {
      match self {
        Self::Alpha(v) => 1usize.saturating_add(v.body_len(cx)),
        Self::Beta(v) => 1usize.saturating_add(v.body_len(cx)),
      }
    }
    fn encode_body(&self, out: &mut Out<'_>, cx: &mut WriteCx<'_, Brina>) -> Result<(), EncodeError> {
      match self { Self::Alpha(v) => { out.varint32(1)?; v.encode_body(out, cx) }, Self::Beta(v) => { out.varint32(2)?; v.encode_body(out, cx) } }
    }
  } };
}
full_body!([] ClosedMedia);
full_body!([] ClosedMediaRef<'_>);
macro_rules! part_body {
  ([$($generics:tt)*] $shape:ty) => { impl<$($generics)*> Body for $shape {
    fn body_len(&self, cx: &mut SizeCx<'_, Brina>) -> usize { self.partial_body_len(&MediaSelector::ALL, cx) }
    fn encode_body(&self, out: &mut Out<'_>, cx: &mut WriteCx<'_, Brina>) -> Result<(), EncodeError> { self.partial_encode_body(&MediaSelector::ALL, out, cx) }
  } };
}
part_body!([] PartialClosedMedia);
part_body!([] PartialClosedMediaRef<'_>);

macro_rules! read_whole {
  ([$($generics:tt)*] $lt:lifetime, $shape:ty, $a:ty, $left:ty, $right:ty) => { impl<$($generics)*> DecodeBody<$lt, $a> for $shape {
    fn decode_body(r: &mut Reader<$lt>, cx: &mut DecodeCx<'_, Brina, $a>) -> Result<Self, DecodeError> {
      let at = r.offset();
      match id(r)? { 1 => Ok(Self::Alpha(<$left>::decode_body(r, cx)?)), 2 => Ok(Self::Beta(<$right>::decode_body(r, cx)?)), _ => Err(DecodeError::new(DecodeErrorKind::UnknownMember, at)) }
    }
  } };
}
read_whole!(['de, A: Allocator + Clone] 'de, ClosedMedia, A, Alpha, Beta);
read_whole!(['de, A: Allocator + Clone] 'de, ClosedMediaRef<'de>, A, AlphaRef<'de>, BetaRef<'de>);
macro_rules! read_part {
  ([$($generics:tt)*] $lt:lifetime, $shape:ty, $a:ty, $left:ty, $right:ty) => { impl<$($generics)*> PartialDecodeBody<$lt, MediaSelector, $a> for $shape {
    fn partial_decode_body(r: &mut Reader<$lt>, sel: &MediaSelector, cx: &mut DecodeCx<'_, Brina, $a>) -> Result<Self, DecodeError> {
      let at = r.offset();
      match id(r)? {
        1 => Ok(Self::Alpha(<$left>::partial_decode_body(r, match sel.want_alpha() { Want::None => &AlphaSelector::NONE, Want::All => &AlphaSelector::ALL, Want::Part(s) => s }, cx)?)),
        2 => Ok(Self::Beta(<$right>::partial_decode_body(r, match sel.want_beta() { Want::None => &BetaSelector::NONE, Want::All => &BetaSelector::ALL, Want::Part(s) => s }, cx)?)),
        _ => Err(DecodeError::new(DecodeErrorKind::UnknownMember, at)),
      }
    }
  } };
}
read_part!(['de, A: Allocator + Clone] 'de, PartialClosedMedia, A, PartialAlpha, PartialBeta);
read_part!(['de, A: Allocator + Clone] 'de, PartialClosedMediaRef<'de>, A, PartialAlphaRef<'de>, PartialBetaRef<'de>);
impl<A> IntoOwnedShape<Brina, ClosedMedia, A> for ClosedMediaRef<'_> {
  fn to_owned_shape(&self, cx: &mut DecodeCx<'_, Brina, A>) -> Result<ClosedMedia, DecodeError> {
    Ok(match self {
      Self::Alpha(v) => ClosedMedia::Alpha(v.to_owned_shape(cx)?),
      Self::Beta(v) => ClosedMedia::Beta(v.to_owned_shape(cx)?),
    })
  }
}
impl<A> IntoOwnedShape<Brina, PartialClosedMedia, A> for PartialClosedMediaRef<'_> {
  fn to_owned_shape(
    &self,
    cx: &mut DecodeCx<'_, Brina, A>,
  ) -> Result<PartialClosedMedia, DecodeError> {
    Ok(match self {
      Self::Alpha(v) => PartialClosedMedia::Alpha(v.to_owned_shape(cx)?),
      Self::Beta(v) => PartialClosedMedia::Beta(v.to_owned_shape(cx)?),
    })
  }
}
brina_proto::brina_codec! {
  numbered message [] ClosedMedia as [] ClosedMedia, UnionMarker;
  numbered shapes [] for [A: Allocator + Clone,] in A: 'a ClosedMedia = PartialClosedMedia, ClosedMediaRef<'a>, PartialClosedMediaRef<'a> as [] ClosedMedia, UnionMarker;
}
