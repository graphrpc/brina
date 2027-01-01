//! An open interface and its common fields.
use crate::{
  media::{capture, copy_at, id, number_len},
  node_selector::{ALPHA, BETA, NodeSelector},
  numeric::{
    Alpha, AlphaRef, Beta, BetaRef, NodeFields, NodeFieldsRef, NodeFieldsSelector, PartialAlpha,
    PartialAlphaRef, PartialBeta, PartialBetaRef, PartialNodeFields, PartialNodeFieldsRef,
  },
};
use brina_proto::{
  alloc::{Allocator, Global},
  context::{DecodeCx, SizeCx, WriteCx},
  error::{CompleteError, DecodeError, EncodeError, Incomplete, KeepError},
  limits::Budget,
  selector::Selector,
  shape::{Complete, IntoOwnedShape, Keep, Never, OwnedShape, Selectable},
  sheer::{Body, DecodeBody, Out, PartialBody, PartialDecodeBody, Reader, Sheer},
};
use core::fmt;
use packvec::Bytes;

/// The interface's common fields.
pub type Node = NodeFields;
/// Object-safe access to an interface's known common fields.
pub trait NodeInterface {
  /// The id, or none where a partial value does not have it.
  fn id(&self) -> Option<u32>;
  /// The code, or none where a partial value does not have it.
  fn code(&self) -> Option<u32>;
}
macro_rules! common_access {
  ($t:ty, $id:expr, $code:expr) => {
    impl NodeInterface for $t {
      fn id(&self) -> Option<u32> {
        ($id)(self)
      }
      fn code(&self) -> Option<u32> {
        ($code)(self)
      }
    }
  };
}
common_access!(Alpha, |v: &Alpha| Some(v.id), |v: &Alpha| Some(v.code));
common_access!(Beta, |v: &Beta| Some(v.id), |v: &Beta| Some(v.code));
common_access!(NodeFields, |v: &NodeFields| Some(v.id), |v: &NodeFields| {
  Some(v.code)
});
common_access!(PartialAlpha, |v: &PartialAlpha| v.id, |v: &PartialAlpha| v
  .code);
common_access!(PartialBeta, |v: &PartialBeta| v.id, |v: &PartialBeta| v
  .code);
common_access!(
  PartialNodeFields,
  |v: &PartialNodeFields| v.id,
  |v: &PartialNodeFields| v.code
);
common_access!(
  AlphaRef<'_>,
  |v: &AlphaRef<'_>| Some(v.id()),
  |v: &AlphaRef<'_>| Some(v.code())
);
common_access!(
  BetaRef<'_>,
  |v: &BetaRef<'_>| Some(v.id()),
  |v: &BetaRef<'_>| Some(v.code())
);
common_access!(
  NodeFieldsRef<'_>,
  |v: &NodeFieldsRef<'_>| Some(v.id()),
  |v: &NodeFieldsRef<'_>| Some(v.code())
);
common_access!(
  PartialAlphaRef<'_>,
  |v: &PartialAlphaRef<'_>| v.id(),
  |v: &PartialAlphaRef<'_>| v.code()
);
common_access!(
  PartialBetaRef<'_>,
  |v: &PartialBetaRef<'_>| v.id(),
  |v: &PartialBetaRef<'_>| v.code()
);
common_access!(
  PartialNodeFieldsRef<'_>,
  |v: &PartialNodeFieldsRef<'_>| v.id(),
  |v: &PartialNodeFieldsRef<'_>| v.code()
);

/// An unknown concrete type, its immutable common fields and its original body.
#[derive(Clone)]
pub struct NodeValue<A: Allocator = Global> {
  number: u32,
  fields: NodeFields,
  body: Bytes<A>,
}
/// A partial unknown type, with an optional copy of its body.
#[derive(Clone)]
pub struct PartialNodeValue<A: Allocator = Global> {
  number: u32,
  fields: PartialNodeFields,
  body: Option<Bytes<A>>,
}
/// An unknown type borrowed from its input.
#[derive(Debug, Clone)]
pub struct NodeValueRef<'a> {
  number: u32,
  fields: NodeFieldsRef<'a>,
  body: &'a [u8],
}
/// A partial unknown type borrowed from its input.
#[derive(Debug, Clone)]
pub struct PartialNodeValueRef<'a> {
  number: u32,
  fields: PartialNodeFieldsRef<'a>,
  body: &'a [u8],
}
macro_rules! fmt_value {
  ($t:ident) => {
    impl<A: Allocator> fmt::Debug for $t<A> {
      fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct(stringify!($t))
          .field("number", &self.number)
          .field("fields", &self.fields)
          .field("body", &self.body)
          .finish()
      }
    }
  };
}
fmt_value!(NodeValue);
fmt_value!(PartialNodeValue);
impl<A: Allocator> PartialEq for NodeValue<A> {
  fn eq(&self, other: &Self) -> bool {
    self.number == other.number && self.fields == other.fields && self.body == other.body
  }
}
impl<A: Allocator> Eq for NodeValue<A> {}
impl<A: Allocator> PartialEq for PartialNodeValue<A> {
  fn eq(&self, other: &Self) -> bool {
    self.number == other.number && self.fields == other.fields && self.body == other.body
  }
}
impl<A: Allocator> Eq for PartialNodeValue<A> {}
impl<A: Allocator> NodeValue<A> {
  /// The concrete type id.
  pub fn number(&self) -> u32 {
    self.number
  }
  /// The parsed common fields.
  pub fn fields(&self) -> &NodeFields {
    &self.fields
  }
  /// The exact body received.
  pub fn body(&self) -> &[u8] {
    &self.body
  }
}
impl<A: Allocator> PartialNodeValue<A> {
  /// The concrete type id.
  pub fn number(&self) -> u32 {
    self.number
  }
  /// The selected common fields.
  pub fn fields(&self) -> &PartialNodeFields {
    &self.fields
  }
  /// The original body, if captured.
  pub fn body(&self) -> Option<&[u8]> {
    self.body.as_deref()
  }
}
impl<'a> NodeValueRef<'a> {
  /// The concrete type id.
  pub fn number(&self) -> u32 {
    self.number
  }
  /// The parsed common fields.
  pub fn fields(&self) -> &NodeFieldsRef<'a> {
    &self.fields
  }
  /// The original body.
  pub fn body(&self) -> &'a [u8] {
    self.body
  }
}
impl<'a> PartialNodeValueRef<'a> {
  /// The concrete type id.
  pub fn number(&self) -> u32 {
    self.number
  }
  /// The selected common fields.
  pub fn fields(&self) -> &PartialNodeFieldsRef<'a> {
    &self.fields
  }
  /// The original body.
  pub fn body(&self) -> &'a [u8] {
    self.body
  }
}
macro_rules! value_access {
  ([$($generics:tt)*] $t:ty) => { impl<$($generics)*> NodeInterface for $t {
    fn id(&self) -> Option<u32> { NodeInterface::id(&self.fields) }
    fn code(&self) -> Option<u32> { NodeInterface::code(&self.fields) }
  } };
}
value_access!([A: Allocator] NodeValue<A>);
value_access!([A: Allocator] PartialNodeValue<A>);
value_access!([] NodeValueRef<'_>);
value_access!([] PartialNodeValueRef<'_>);

/// A concrete node, or a type that this program does not know.
#[derive(Clone)]
#[non_exhaustive]
pub enum NodeDispatch<A: Allocator = Global> {
  /// An alpha node.
  Alpha(Alpha),
  /// A beta node.
  Beta(Beta),
  /// An unknown type.
  Unknown(NodeValue<A>),
}
/// A partial node.
#[derive(Clone)]
#[non_exhaustive]
pub enum PartialNodeDispatch<A: Allocator = Global> {
  /// An alpha node.
  Alpha(PartialAlpha),
  /// A beta node.
  Beta(PartialBeta),
  /// An unknown type.
  Unknown(PartialNodeValue<A>),
}
/// A node borrowing from its input.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub enum NodeDispatchRef<'a> {
  /// An alpha node.
  Alpha(AlphaRef<'a>),
  /// A beta node.
  Beta(BetaRef<'a>),
  /// An unknown type.
  Unknown(NodeValueRef<'a>),
}
/// A partial node borrowing from its input.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub enum PartialNodeDispatchRef<'a> {
  /// An alpha node.
  Alpha(PartialAlphaRef<'a>),
  /// A beta node.
  Beta(PartialBetaRef<'a>),
  /// An unknown type.
  Unknown(PartialNodeValueRef<'a>),
}
macro_rules! fmt_dispatch {
  ($t:ident) => {
    impl<A: Allocator> fmt::Debug for $t<A> {
      fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
          Self::Alpha(v) => f.debug_tuple("Alpha").field(v).finish(),
          Self::Beta(v) => f.debug_tuple("Beta").field(v).finish(),
          Self::Unknown(v) => f.debug_tuple("Unknown").field(v).finish(),
        }
      }
    }
    impl<A: Allocator> PartialEq for $t<A> {
      fn eq(&self, other: &Self) -> bool {
        match (self, other) {
          (Self::Alpha(a), Self::Alpha(b)) => a == b,
          (Self::Beta(a), Self::Beta(b)) => a == b,
          (Self::Unknown(a), Self::Unknown(b)) => a == b,
          _ => false,
        }
      }
    }
    impl<A: Allocator> Eq for $t<A> {}
  };
}
fmt_dispatch!(NodeDispatch);
fmt_dispatch!(PartialNodeDispatch);
macro_rules! dispatch_access {
  ([$($generics:tt)*] $t:ty) => { impl<$($generics)*> NodeInterface for $t {
    fn id(&self) -> Option<u32> { match self { Self::Alpha(v) => NodeInterface::id(v), Self::Beta(v) => NodeInterface::id(v), Self::Unknown(v) => NodeInterface::id(v) } }
    fn code(&self) -> Option<u32> { match self { Self::Alpha(v) => NodeInterface::code(v), Self::Beta(v) => NodeInterface::code(v), Self::Unknown(v) => NodeInterface::code(v) } }
  } };
}
dispatch_access!([A: Allocator] NodeDispatch<A>);
dispatch_access!([A: Allocator] PartialNodeDispatch<A>);
dispatch_access!([] NodeDispatchRef<'_>);
dispatch_access!([] PartialNodeDispatchRef<'_>);

impl<A: Allocator + Clone> Selectable for NodeDispatch<A> {
  type Selector = NodeSelector<A>;
  type Null = Never;
}
impl Selectable for NodeDispatchRef<'_> {
  type Selector = NodeSelector;
  type Null = Never;
}
impl<A: Allocator + Clone> OwnedShape for NodeDispatch<A> {
  type Partial = PartialNodeDispatch<A>;
  type PartialValue = PartialNodeDispatch<A>;
}
impl<A: Allocator + Clone> Complete<A> for NodeDispatch<A> {
  fn into_partial(self, budget: &mut Budget<A>) -> Result<Self::Partial, CompleteError> {
    Ok(match self {
      Self::Alpha(v) => PartialNodeDispatch::Alpha(Complete::into_partial(v, budget)?),
      Self::Beta(v) => PartialNodeDispatch::Beta(Complete::into_partial(v, budget)?),
      Self::Unknown(v) => PartialNodeDispatch::Unknown(PartialNodeValue {
        number: v.number,
        fields: Complete::into_partial(v.fields, budget)?,
        body: Some(v.body),
      }),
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
      PartialNodeDispatch::Alpha(v) => Self::Alpha(Complete::complete(v, budget)?),
      PartialNodeDispatch::Beta(v) => Self::Beta(Complete::complete(v, budget)?),
      PartialNodeDispatch::Unknown(v) => Self::Unknown(NodeValue {
        number: v.number,
        fields: Complete::complete(v.fields, budget)?,
        body: v.body.ok_or(Incomplete::new("Node.unknown"))?,
      }),
    })
  }
  fn complete_value(
    part: Self::PartialValue,
    budget: &mut Budget<A>,
  ) -> Result<Self, CompleteError> {
    Self::complete(part, budget)
  }
}
impl<A: Allocator, B: Allocator + Clone> Keep<NodeSelector<B>> for PartialNodeDispatch<A> {
  fn keep(&mut self, sel: &NodeSelector<B>, budget: &mut Budget) -> Result<(), KeepError> {
    match self {
      Self::Alpha(v) => v.keep(&sel.alpha(), budget),
      Self::Beta(v) => v.keep(&sel.beta(), budget),
      Self::Unknown(v) => v.fields.keep(
        sel
          .common_for_unknown(v.number)
          .unwrap_or(&NodeFieldsSelector::NONE),
        budget,
      ),
    }
  }
}
impl<B: Allocator + Clone> Keep<NodeSelector<B>> for PartialNodeDispatchRef<'_> {
  fn keep(&mut self, sel: &NodeSelector<B>, budget: &mut Budget) -> Result<(), KeepError> {
    match self {
      Self::Alpha(v) => v.keep(&sel.alpha(), budget),
      Self::Beta(v) => v.keep(&sel.beta(), budget),
      Self::Unknown(v) => v.fields.keep(
        sel
          .common_for_unknown(v.number)
          .unwrap_or(&NodeFieldsSelector::NONE),
        budget,
      ),
    }
  }
}
fn check_unknown(n: u32) -> Result<(), EncodeError> {
  if n == 0 || n == ALPHA || n == BETA {
    Err(EncodeError::InvalidMember)
  } else {
    Ok(())
  }
}
macro_rules! node_partial_body {
  ([$($generics:tt)*] $shape:ty) => {
    impl<$($generics)* B: Allocator + Clone> PartialBody<NodeSelector<B>> for $shape {
      fn partial_body_len(&self, sel: &NodeSelector<B>, cx: &mut SizeCx<'_, Sheer>) -> usize {
        match self {
          Self::Alpha(v) => number_len(ALPHA).saturating_add(v.partial_body_len(&sel.alpha(), cx)),
          Self::Beta(v) => number_len(BETA).saturating_add(v.partial_body_len(&sel.beta(), cx)),
          Self::Unknown(v) => number_len(v.number).saturating_add(v.fields.partial_body_len(sel.common_for_unknown(v.number).unwrap_or(&NodeFieldsSelector::NONE), cx)),
        }
      }
      fn partial_encode_body(&self, sel: &NodeSelector<B>, out: &mut Out<'_>, cx: &mut WriteCx<'_, Sheer>) -> Result<(), EncodeError> {
        match self {
          Self::Alpha(v) => { out.varint32(ALPHA)?; v.partial_encode_body(&sel.alpha(), out, cx) }
          Self::Beta(v) => { out.varint32(BETA)?; v.partial_encode_body(&sel.beta(), out, cx) }
          Self::Unknown(v) => { check_unknown(v.number)?; out.varint32(v.number)?; v.fields.partial_encode_body(sel.common_for_unknown(v.number).unwrap_or(&NodeFieldsSelector::NONE), out, cx) }
        }
      }
    }
  };
}
node_partial_body!([A: Allocator,] NodeDispatch<A>);
node_partial_body!([A: Allocator,] PartialNodeDispatch<A>);
node_partial_body!([] NodeDispatchRef<'_>);
node_partial_body!([] PartialNodeDispatchRef<'_>);
macro_rules! node_full_body {
  ([$($generics:tt)*] $shape:ty) => {
    impl<$($generics)*> Body for $shape {
      fn body_len(&self, cx: &mut SizeCx<'_, Sheer>) -> usize {
        match self {
          Self::Alpha(v) => number_len(ALPHA).saturating_add(v.body_len(cx)),
          Self::Beta(v) => number_len(BETA).saturating_add(v.body_len(cx)),
          Self::Unknown(v) => number_len(v.number).saturating_add(if cx.projects() { v.fields.body_len(cx) } else { v.body.len() }),
        }
      }
      fn encode_body(&self, out: &mut Out<'_>, cx: &mut WriteCx<'_, Sheer>) -> Result<(), EncodeError> {
        match self {
          Self::Alpha(v) => { out.varint32(ALPHA)?; v.encode_body(out, cx) }
          Self::Beta(v) => { out.varint32(BETA)?; v.encode_body(out, cx) }
          Self::Unknown(v) => {
            check_unknown(v.number)?;
            out.varint32(v.number)?;
            if cx.projects() { v.fields.encode_body(out, cx) } else { out.put(&v.body) }
          }
        }
      }
    }
  };
}
node_full_body!([A: Allocator] NodeDispatch<A>);
node_full_body!([] NodeDispatchRef<'_>);
macro_rules! node_part_body {
  ([$($generics:tt)*] $shape:ty) => {
    impl<$($generics)*> Body for $shape {
      fn body_len(&self, cx: &mut SizeCx<'_, Sheer>) -> usize { self.partial_body_len(&NodeSelector::<Global>::ALL, cx) }
      fn encode_body(&self, out: &mut Out<'_>, cx: &mut WriteCx<'_, Sheer>) -> Result<(), EncodeError> { self.partial_encode_body(&NodeSelector::<Global>::ALL, out, cx) }
    }
  };
}
node_part_body!([A: Allocator] PartialNodeDispatch<A>);
node_part_body!([] PartialNodeDispatchRef<'_>);

impl<'de, A: Allocator + Clone> DecodeBody<'de, A> for NodeDispatch<A> {
  fn decode_body(
    r: &mut Reader<'de>,
    cx: &mut DecodeCx<'_, Sheer, A>,
  ) -> Result<Self, DecodeError> {
    Ok(match id(r)? {
      ALPHA => Self::Alpha(Alpha::decode_body(r, cx)?),
      BETA => Self::Beta(Beta::decode_body(r, cx)?),
      number => {
        let at = r.offset();
        let body = r.rest();
        let fields = NodeFields::decode_body(r, cx)?;
        Self::Unknown(NodeValue {
          number,
          fields,
          body: copy_at(body, at, cx)?,
        })
      }
    })
  }
}
impl<'de, A: Allocator + Clone, B: Allocator + Clone> PartialDecodeBody<'de, NodeSelector<B>, A>
  for PartialNodeDispatch<A>
{
  fn partial_decode_body(
    r: &mut Reader<'de>,
    sel: &NodeSelector<B>,
    cx: &mut DecodeCx<'_, Sheer, A>,
  ) -> Result<Self, DecodeError> {
    Ok(match id(r)? {
      ALPHA => Self::Alpha(PartialAlpha::partial_decode_body(r, &sel.alpha(), cx)?),
      BETA => Self::Beta(PartialBeta::partial_decode_body(r, &sel.beta(), cx)?),
      number => {
        let at = r.offset();
        let body = r.rest();
        let fields = PartialNodeFields::partial_decode_body(
          r,
          sel
            .common_for_unknown(number)
            .unwrap_or(&NodeFieldsSelector::NONE),
          cx,
        )?;
        Self::Unknown(PartialNodeValue {
          number,
          fields,
          body: if capture(cx) {
            Some(copy_at(body, at, cx)?)
          } else {
            None
          },
        })
      }
    })
  }
}
impl<'de, A: Allocator + Clone> DecodeBody<'de, A> for NodeDispatchRef<'de> {
  fn decode_body(
    r: &mut Reader<'de>,
    cx: &mut DecodeCx<'_, Sheer, A>,
  ) -> Result<Self, DecodeError> {
    Ok(match id(r)? {
      ALPHA => Self::Alpha(AlphaRef::decode_body(r, cx)?),
      BETA => Self::Beta(BetaRef::decode_body(r, cx)?),
      number => {
        let body = r.rest();
        let fields = NodeFieldsRef::decode_body(r, cx)?;
        Self::Unknown(NodeValueRef {
          number,
          fields,
          body,
        })
      }
    })
  }
}
impl<'de, A: Allocator + Clone, B: Allocator + Clone> PartialDecodeBody<'de, NodeSelector<B>, A>
  for PartialNodeDispatchRef<'de>
{
  fn partial_decode_body(
    r: &mut Reader<'de>,
    sel: &NodeSelector<B>,
    cx: &mut DecodeCx<'_, Sheer, A>,
  ) -> Result<Self, DecodeError> {
    Ok(match id(r)? {
      ALPHA => Self::Alpha(PartialAlphaRef::partial_decode_body(r, &sel.alpha(), cx)?),
      BETA => Self::Beta(PartialBetaRef::partial_decode_body(r, &sel.beta(), cx)?),
      number => {
        let body = r.rest();
        let fields = PartialNodeFieldsRef::partial_decode_body(
          r,
          sel
            .common_for_unknown(number)
            .unwrap_or(&NodeFieldsSelector::NONE),
          cx,
        )?;
        Self::Unknown(PartialNodeValueRef {
          number,
          fields,
          body,
        })
      }
    })
  }
}
impl<A: Allocator + Clone> IntoOwnedShape<Sheer, NodeDispatch<A>, A> for NodeDispatchRef<'_> {
  fn to_owned_shape(
    &self,
    cx: &mut DecodeCx<'_, Sheer, A>,
  ) -> Result<NodeDispatch<A>, DecodeError> {
    Ok(match self {
      Self::Alpha(v) => NodeDispatch::Alpha(v.to_owned_shape(cx)?),
      Self::Beta(v) => NodeDispatch::Beta(v.to_owned_shape(cx)?),
      Self::Unknown(v) => NodeDispatch::Unknown(NodeValue {
        number: v.number,
        fields: v.fields.to_owned_shape(cx)?,
        body: copy_at(v.body, 0, cx)?,
      }),
    })
  }
}
impl<A: Allocator + Clone> IntoOwnedShape<Sheer, PartialNodeDispatch<A>, A>
  for PartialNodeDispatchRef<'_>
{
  fn to_owned_shape(
    &self,
    cx: &mut DecodeCx<'_, Sheer, A>,
  ) -> Result<PartialNodeDispatch<A>, DecodeError> {
    Ok(match self {
      Self::Alpha(v) => PartialNodeDispatch::Alpha(v.to_owned_shape(cx)?),
      Self::Beta(v) => PartialNodeDispatch::Beta(v.to_owned_shape(cx)?),
      Self::Unknown(v) => PartialNodeDispatch::Unknown(PartialNodeValue {
        number: v.number,
        fields: v.fields.to_owned_shape(cx)?,
        body: if capture(cx) {
          Some(copy_at(v.body, 0, cx)?)
        } else {
          None
        },
      }),
    })
  }
}

brina_proto::sheer_codec! {
  numbered message [A: Allocator + Clone,] NodeDispatch<A> as [B: Allocator + Clone,] NodeDispatch<B>, InterfaceMarker;
  numbered shapes [A: Allocator + Clone,] in A: 'a NodeDispatch<A> = PartialNodeDispatch<A>, NodeDispatchRef<'a>, PartialNodeDispatchRef<'a> as [B: Allocator + Clone,] NodeDispatch<B>, InterfaceMarker;
}
