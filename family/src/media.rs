//! A union of two numeric messages, with an unknown member.

use crate::numeric::{
  Alpha, AlphaRef, AlphaSelector, Beta, BetaRef, BetaSelector, PartialAlpha, PartialAlphaRef,
  PartialBeta, PartialBetaRef,
};
use brina_proto::{
  alloc::{Allocator, Global},
  brina::{Body, Brina, DecodeBody, Flags, Out, PartialBody, PartialDecodeBody, Reader},
  context::{DecodeCx, SizeCx, WriteCx},
  error::{CompleteError, DecodeError, DecodeErrorKind, EncodeError, Incomplete, KeepError},
  limits::Budget,
  selector::{Selector, Want},
  shape::{Complete, IntoOwnedShape, Keep, Never, OwnedShape, Selectable},
};
use core::fmt;
use packvec::Bytes;

brina_proto::message_selector! {
  /// What is wanted of each member of a media value.
  tagged inside pub MediaSelector [] MediaIndex 1 {
    alpha want_alpha set_alpha: AlphaSelector = Alpha 0,
    beta want_beta set_beta: BetaSelector = Beta 1,
  }
}

/// A media value, including a member this program does not know.
#[derive(Clone)]
#[non_exhaustive]
pub enum Media<A: Allocator = Global> {
  /// An alpha value.
  Alpha(Alpha),
  /// A beta value.
  Beta(Beta),
  /// An unrecognized number and the bytes following it.
  Unknown(u32, Bytes<A>),
}
/// A partial media value.
#[derive(Clone)]
#[non_exhaustive]
pub enum PartialMedia<A: Allocator = Global> {
  /// An alpha value.
  Alpha(PartialAlpha),
  /// A beta value.
  Beta(PartialBeta),
  /// An unrecognized number and, when requested, the bytes following it.
  Unknown(u32, Option<Bytes<A>>),
}
/// A media value borrowing from its input.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub enum MediaRef<'a> {
  /// An alpha value.
  Alpha(AlphaRef<'a>),
  /// A beta value.
  Beta(BetaRef<'a>),
  /// An unrecognized number and the bytes following it.
  Unknown(u32, &'a [u8]),
}
/// A partial media value borrowing from its input.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub enum PartialMediaRef<'a> {
  /// An alpha value.
  Alpha(PartialAlphaRef<'a>),
  /// A beta value.
  Beta(PartialBetaRef<'a>),
  /// An unrecognized number and the bytes following it.
  Unknown(u32, &'a [u8]),
}

impl<A: Allocator> fmt::Debug for Media<A> {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self {
      Self::Alpha(v) => f.debug_tuple("Alpha").field(v).finish(),
      Self::Beta(v) => f.debug_tuple("Beta").field(v).finish(),
      Self::Unknown(n, b) => f.debug_tuple("Unknown").field(n).field(b).finish(),
    }
  }
}
impl<A: Allocator> fmt::Debug for PartialMedia<A> {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self {
      Self::Alpha(v) => f.debug_tuple("Alpha").field(v).finish(),
      Self::Beta(v) => f.debug_tuple("Beta").field(v).finish(),
      Self::Unknown(n, b) => f.debug_tuple("Unknown").field(n).field(b).finish(),
    }
  }
}
impl<A: Allocator> PartialEq for Media<A> {
  fn eq(&self, other: &Self) -> bool {
    match (self, other) {
      (Self::Alpha(a), Self::Alpha(b)) => a == b,
      (Self::Beta(a), Self::Beta(b)) => a == b,
      (Self::Unknown(a, x), Self::Unknown(b, y)) => a == b && x == y,
      _ => false,
    }
  }
}
impl<A: Allocator> PartialEq for PartialMedia<A> {
  fn eq(&self, other: &Self) -> bool {
    match (self, other) {
      (Self::Alpha(a), Self::Alpha(b)) => a == b,
      (Self::Beta(a), Self::Beta(b)) => a == b,
      (Self::Unknown(a, x), Self::Unknown(b, y)) => a == b && x == y,
      _ => false,
    }
  }
}

fn valid_unknown(id: u32) -> Result<(), EncodeError> {
  if id == 0 || id == 1 || id == 2 {
    Err(EncodeError::InvalidMember)
  } else {
    Ok(())
  }
}
impl<A: Allocator> Media<A> {
  /// Makes an unknown member, refusing zero and the members known here.
  pub fn unknown(id: u32, body: Bytes<A>) -> Result<Self, EncodeError> {
    valid_unknown(id)?;
    Ok(Self::Unknown(id, body))
  }
}
impl<A: Allocator> Selectable for Media<A> {
  type Selector = MediaSelector;
  type Null = Never;
}
impl Selectable for MediaRef<'_> {
  type Selector = MediaSelector;
  type Null = Never;
}
impl<A: Allocator> OwnedShape for Media<A> {
  type Partial = PartialMedia<A>;
  type PartialValue = PartialMedia<A>;
}
impl<A: Allocator + Clone> Complete<A> for Media<A> {
  fn into_partial(self, budget: &mut Budget<A>) -> Result<Self::Partial, CompleteError> {
    Ok(match self {
      Self::Alpha(v) => PartialMedia::Alpha(Complete::into_partial(v, budget)?),
      Self::Beta(v) => PartialMedia::Beta(Complete::into_partial(v, budget)?),
      Self::Unknown(n, b) => PartialMedia::Unknown(n, Some(b)),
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
      PartialMedia::Alpha(v) => Self::Alpha(Complete::complete(v, budget)?),
      PartialMedia::Beta(v) => Self::Beta(Complete::complete(v, budget)?),
      PartialMedia::Unknown(n, b) => Self::Unknown(n, b.ok_or(Incomplete::new("Media.unknown"))?),
    })
  }
  fn complete_value(
    part: Self::PartialValue,
    budget: &mut Budget<A>,
  ) -> Result<Self, CompleteError> {
    Self::complete(part, budget)
  }
}

pub(crate) fn keep_member<T: Keep<S>, S: Selector>(
  value: &mut T,
  want: Want<'_, S>,
  none: &S,
  budget: &mut Budget,
) -> Result<(), KeepError> {
  match want {
    Want::None => value.keep(none, budget),
    Want::All => Ok(()),
    Want::Part(part) => value.keep(part, budget),
  }
}
impl<A: Allocator> Keep<MediaSelector> for PartialMedia<A> {
  fn keep(&mut self, sel: &MediaSelector, budget: &mut Budget) -> Result<(), KeepError> {
    match self {
      Self::Alpha(v) => keep_member(v, sel.want_alpha(), &AlphaSelector::NONE, budget),
      Self::Beta(v) => keep_member(v, sel.want_beta(), &BetaSelector::NONE, budget),
      Self::Unknown(..) => Ok(()),
    }
  }
}
impl Keep<MediaSelector> for PartialMediaRef<'_> {
  fn keep(&mut self, sel: &MediaSelector, budget: &mut Budget) -> Result<(), KeepError> {
    match self {
      Self::Alpha(v) => keep_member(v, sel.want_alpha(), &AlphaSelector::NONE, budget),
      Self::Beta(v) => keep_member(v, sel.want_beta(), &BetaSelector::NONE, budget),
      Self::Unknown(..) => Ok(()),
    }
  }
}

pub(crate) fn number_len(mut n: u32) -> usize {
  let mut len = 1;
  while n >= 128 {
    n >>= 7;
    len += 1;
  }
  len
}
pub(crate) fn selected_len<T: PartialBody<S>, S: Selector>(
  value: &T,
  want: Want<'_, S>,
  none: &S,
  cx: &mut SizeCx<'_, Brina>,
) -> usize {
  match want {
    Want::None => value.partial_body_len(none, cx),
    Want::All => value.partial_body_len(&S::ALL, cx),
    Want::Part(part) => value.partial_body_len(part, cx),
  }
}
pub(crate) fn write_selected<T: PartialBody<S>, S: Selector>(
  value: &T,
  want: Want<'_, S>,
  none: &S,
  out: &mut Out<'_>,
  cx: &mut WriteCx<'_, Brina>,
) -> Result<(), EncodeError> {
  match want {
    Want::None => value.partial_encode_body(none, out, cx),
    Want::All => value.partial_encode_body(&S::ALL, out, cx),
    Want::Part(part) => value.partial_encode_body(part, out, cx),
  }
}
macro_rules! media_partial_body {
  ([$($generics:tt)*] $shape:ty) => {
    impl<$($generics)*> PartialBody<MediaSelector> for $shape {
      fn partial_body_len(&self, sel: &MediaSelector, cx: &mut SizeCx<'_, Brina>) -> usize {
        match self {
          Self::Alpha(v) => 1usize.saturating_add(selected_len(v, sel.want_alpha(), &AlphaSelector::NONE, cx)),
          Self::Beta(v) => 1usize.saturating_add(selected_len(v, sel.want_beta(), &BetaSelector::NONE, cx)),
          Self::Unknown(n, _) => number_len(*n),
        }
      }
      fn partial_encode_body(&self, sel: &MediaSelector, out: &mut Out<'_>, cx: &mut WriteCx<'_, Brina>) -> Result<(), EncodeError> {
        match self {
          Self::Alpha(v) => { out.varint32(1)?; write_selected(v, sel.want_alpha(), &AlphaSelector::NONE, out, cx) }
          Self::Beta(v) => { out.varint32(2)?; write_selected(v, sel.want_beta(), &BetaSelector::NONE, out, cx) }
          Self::Unknown(n, _) => { valid_unknown(*n)?; out.varint32(*n) }
        }
      }
    }
  };
}
media_partial_body!([A: Allocator] Media<A>);
media_partial_body!([A: Allocator] PartialMedia<A>);
media_partial_body!([] MediaRef<'_>);
media_partial_body!([] PartialMediaRef<'_>);

macro_rules! media_whole_body {
  ([$($generics:tt)*] $shape:ty) => {
    impl<$($generics)*> Body for $shape {
      fn body_len(&self, cx: &mut SizeCx<'_, Brina>) -> usize {
        match self {
          Self::Alpha(v) => 1usize.saturating_add(v.body_len(cx)),
          Self::Beta(v) => 1usize.saturating_add(v.body_len(cx)),
          Self::Unknown(n, b) => number_len(*n).saturating_add(if cx.projects() { 0 } else { b.len() }),
        }
      }
      fn encode_body(&self, out: &mut Out<'_>, cx: &mut WriteCx<'_, Brina>) -> Result<(), EncodeError> {
        match self {
          Self::Alpha(v) => { out.varint32(1)?; v.encode_body(out, cx) }
          Self::Beta(v) => { out.varint32(2)?; v.encode_body(out, cx) }
          Self::Unknown(n, b) => {
            valid_unknown(*n)?;
            out.varint32(*n)?;
            if cx.projects() { Ok(()) } else { out.put(b) }
          }
        }
      }
    }
  };
}
media_whole_body!([A: Allocator] Media<A>);
media_whole_body!([] MediaRef<'_>);
macro_rules! media_part_body {
  ([$($generics:tt)*] $shape:ty) => {
    impl<$($generics)*> Body for $shape {
      fn body_len(&self, cx: &mut SizeCx<'_, Brina>) -> usize { self.partial_body_len(&MediaSelector::ALL, cx) }
      fn encode_body(&self, out: &mut Out<'_>, cx: &mut WriteCx<'_, Brina>) -> Result<(), EncodeError> { self.partial_encode_body(&MediaSelector::ALL, out, cx) }
    }
  };
}
media_part_body!([A: Allocator] PartialMedia<A>);
media_part_body!([] PartialMediaRef<'_>);

pub(crate) fn id(r: &mut Reader<'_>) -> Result<u32, DecodeError> {
  let at = r.offset();
  let id = r.varint32()?;
  if id == 0 {
    Err(DecodeError::new(DecodeErrorKind::InvalidTag, at))
  } else {
    Ok(id)
  }
}
pub(crate) fn rest<'de>(r: &mut Reader<'de>) -> Result<&'de [u8], DecodeError> {
  r.take(r.rest().len())
}
pub(crate) fn capture<A: Allocator + Clone>(cx: &DecodeCx<'_, Brina, A>) -> bool {
  cx.context().flags().contains(Flags::CAPTURE_UNSELECTED)
}
pub(crate) fn copy_at<A: Allocator + Clone>(
  body: &[u8],
  at: usize,
  cx: &mut DecodeCx<'_, Brina, A>,
) -> Result<Bytes<A>, DecodeError> {
  IntoOwnedShape::to_owned_shape(&body, cx).map_err(|e: DecodeError| DecodeError::new(e.kind(), at))
}
impl<'de, A: Allocator + Clone> DecodeBody<'de, A> for Media<A> {
  fn decode_body(
    r: &mut Reader<'de>,
    cx: &mut DecodeCx<'_, Brina, A>,
  ) -> Result<Self, DecodeError> {
    Ok(match id(r)? {
      1 => Self::Alpha(Alpha::decode_body(r, cx)?),
      2 => Self::Beta(Beta::decode_body(r, cx)?),
      n => {
        let at = r.offset();
        Self::Unknown(n, copy_at(rest(r)?, at, cx)?)
      }
    })
  }
}
impl<'de, A: Allocator + Clone> PartialDecodeBody<'de, MediaSelector, A> for PartialMedia<A> {
  fn partial_decode_body(
    r: &mut Reader<'de>,
    sel: &MediaSelector,
    cx: &mut DecodeCx<'_, Brina, A>,
  ) -> Result<Self, DecodeError> {
    Ok(match id(r)? {
      1 => Self::Alpha(PartialAlpha::partial_decode_body(
        r,
        match sel.want_alpha() {
          Want::None => &AlphaSelector::NONE,
          Want::All => &AlphaSelector::ALL,
          Want::Part(s) => s,
        },
        cx,
      )?),
      2 => Self::Beta(PartialBeta::partial_decode_body(
        r,
        match sel.want_beta() {
          Want::None => &BetaSelector::NONE,
          Want::All => &BetaSelector::ALL,
          Want::Part(s) => s,
        },
        cx,
      )?),
      n => {
        let at = r.offset();
        let body = rest(r)?;
        Self::Unknown(
          n,
          if capture(cx) {
            Some(copy_at(body, at, cx)?)
          } else {
            None
          },
        )
      }
    })
  }
}
impl<'de, A: Allocator + Clone> DecodeBody<'de, A> for MediaRef<'de> {
  fn decode_body(
    r: &mut Reader<'de>,
    cx: &mut DecodeCx<'_, Brina, A>,
  ) -> Result<Self, DecodeError> {
    Ok(match id(r)? {
      1 => Self::Alpha(AlphaRef::decode_body(r, cx)?),
      2 => Self::Beta(BetaRef::decode_body(r, cx)?),
      n => Self::Unknown(n, rest(r)?),
    })
  }
}
impl<'de, A: Allocator + Clone> PartialDecodeBody<'de, MediaSelector, A> for PartialMediaRef<'de> {
  fn partial_decode_body(
    r: &mut Reader<'de>,
    sel: &MediaSelector,
    cx: &mut DecodeCx<'_, Brina, A>,
  ) -> Result<Self, DecodeError> {
    Ok(match id(r)? {
      1 => Self::Alpha(PartialAlphaRef::partial_decode_body(
        r,
        match sel.want_alpha() {
          Want::None => &AlphaSelector::NONE,
          Want::All => &AlphaSelector::ALL,
          Want::Part(s) => s,
        },
        cx,
      )?),
      2 => Self::Beta(PartialBetaRef::partial_decode_body(
        r,
        match sel.want_beta() {
          Want::None => &BetaSelector::NONE,
          Want::All => &BetaSelector::ALL,
          Want::Part(s) => s,
        },
        cx,
      )?),
      n => Self::Unknown(n, rest(r)?),
    })
  }
}
impl<A: Allocator + Clone> IntoOwnedShape<Brina, Media<A>, A> for MediaRef<'_> {
  fn to_owned_shape(&self, cx: &mut DecodeCx<'_, Brina, A>) -> Result<Media<A>, DecodeError> {
    Ok(match self {
      Self::Alpha(v) => Media::Alpha(v.to_owned_shape(cx)?),
      Self::Beta(v) => Media::Beta(v.to_owned_shape(cx)?),
      Self::Unknown(n, b) => Media::Unknown(*n, copy_at(b, 0, cx)?),
    })
  }
}
impl<A: Allocator + Clone> IntoOwnedShape<Brina, PartialMedia<A>, A> for PartialMediaRef<'_> {
  fn to_owned_shape(
    &self,
    cx: &mut DecodeCx<'_, Brina, A>,
  ) -> Result<PartialMedia<A>, DecodeError> {
    Ok(match self {
      Self::Alpha(v) => PartialMedia::Alpha(v.to_owned_shape(cx)?),
      Self::Beta(v) => PartialMedia::Beta(v.to_owned_shape(cx)?),
      Self::Unknown(n, b) => PartialMedia::Unknown(
        *n,
        if capture(cx) {
          Some(copy_at(b, 0, cx)?)
        } else {
          None
        },
      ),
    })
  }
}

brina_proto::brina_codec! {
  numbered message [A: Allocator + Clone,] Media<A> as [B: Allocator + Clone,] Media<B>, UnionMarker;
  numbered shapes [A: Allocator + Clone,] in A: 'a Media<A> = PartialMedia<A>, MediaRef<'a>, PartialMediaRef<'a> as [B: Allocator + Clone,] Media<B>, UnionMarker;
}
