//! Somebody else's allocator can be named from the outside, through everything that reads. No trait
//! asks for an `Allocator`, so this one needs no impl of it.
#![cfg(any(feature = "std", feature = "alloc"))]

use std::{boxed::Box, vec, vec::Vec};

use brina_proto::{
  brina::{
    Brina, Context, DecodeBody, Key, Reader, Record,
    encoding::Varint,
    field::{
      Filling, Form, finish_container, finish_field, leaf_form, list_form, map_form, read_fields,
      require_container, require_field,
    },
    stream::StreamIds,
  },
  codec::{Decode, Elements, Entries, Grow},
  context::DecodeCx,
  error::{DecodeError, DecodeErrorKind},
  flavor::Flavor,
  marker::{BytesMarker, ListMarker, MapMarker, NullMarker, ScalarMarker, Wire},
};

/// The allocator, with a number.
struct Mine(u32);

/// A value, and the number of the allocator that it was read under.
#[derive(Debug, PartialEq)]
struct Seen(u32, u32);

impl<'de, M: Wire<Brina>> Decode<'de, Brina, M, Mine> for Seen
where
  u32: Decode<'de, Brina, M>,
{
  fn null(_: usize, cx: &mut DecodeCx<'_, Brina, Mine>) -> Result<Option<Self>, DecodeError> {
    Ok(Some(Seen(0, cx.budget().allocator().0)))
  }

  fn decode(r: &mut Reader<'de>, cx: &mut DecodeCx<'_, Brina, Mine>) -> Result<Self, DecodeError> {
    let value = <u32 as Decode<'de, Brina, M>>::decode(r, &mut DecodeCx::new(cx.context()))?;
    Ok(Seen(value, cx.budget().allocator().0))
  }
}

/// An element that is a number behind an identifier, and inside a packed list.
type Number = ScalarMarker<u32, Varint>;

/// A list, read by a sink of its own.
#[derive(Debug, PartialEq)]
struct Many(Vec<Seen>);

impl<'de> Elements<'de, Brina, Mine> for Many {
  fn begin(
    &mut self,
    _: Option<usize>,
    _: usize,
    _: &mut DecodeCx<'_, Brina, Mine>,
  ) -> Result<(), DecodeError> {
    Ok(())
  }

  fn value(
    &mut self,
    r: &mut Reader<'de>,
    cx: &mut DecodeCx<'_, Brina, Mine>,
  ) -> Result<(), DecodeError> {
    let item = <Seen as Decode<'de, Brina, Number, Mine>>::decode(r, cx)?;
    self.0.push(item);
    Ok(())
  }

  fn null(&mut self, at: usize, cx: &mut DecodeCx<'_, Brina, Mine>) -> Result<(), DecodeError> {
    let item = <Seen as Decode<'de, Brina, Number, Mine>>::null(at, cx)?
      .ok_or(DecodeError::new(DecodeErrorKind::UnexpectedNullElement, at))?;
    self.0.push(item);
    Ok(())
  }
}

impl<'de> Decode<'de, Brina, ListMarker<Number>, Mine> for Many {
  fn decode(r: &mut Reader<'de>, cx: &mut DecodeCx<'_, Brina, Mine>) -> Result<Self, DecodeError> {
    let mut many = Many(Vec::new());
    Brina::read_list::<Number, _, _>(r, &mut many, cx)?;
    Ok(many)
  }

  fn merge(
    mut self,
    r: &mut Reader<'de>,
    cx: &mut DecodeCx<'_, Brina, Mine>,
  ) -> Result<Self, DecodeError> {
    let more = <Self as Decode<'de, Brina, ListMarker<Number>, Mine>>::decode(r, cx)?;
    self.0.extend(more.0);
    Ok(self)
  }
}

impl<'a> Grow<'a, Brina, Seen, Mine> for Many {
  type Growing = Self;

  fn begin(
    item: Seen,
    _: usize,
    _: Record<'a>,
    _: &mut DecodeCx<'_, Brina, Mine>,
  ) -> Result<Self, DecodeError> {
    Ok(Many(vec![item]))
  }

  fn resume(self, _: usize, _: &mut DecodeCx<'_, Brina, Mine>) -> Result<Self, DecodeError> {
    Ok(self)
  }

  fn grow(
    growing: &mut Self,
    item: Seen,
    _: usize,
    _: Record<'a>,
    _: &mut DecodeCx<'_, Brina, Mine>,
  ) -> Result<(), DecodeError> {
    growing.0.push(item);
    Ok(())
  }

  fn join(
    growing: &mut Self,
    more: Self,
    _: usize,
    _: Record<'a>,
    _: &mut DecodeCx<'_, Brina, Mine>,
  ) -> Result<(), DecodeError> {
    growing.0.extend(more.0);
    Ok(())
  }

  fn close(
    growing: Self,
    _: usize,
    _: &mut DecodeCx<'_, Brina, Mine>,
  ) -> Result<Self, DecodeError> {
    Ok(growing)
  }
}

/// A map, read by a sink of its own.
#[derive(Debug, PartialEq)]
struct Named(Vec<(Seen, Seen)>);

/// The sink of a [`Named`]: the key whose value did not come yet, and the entries.
struct Gather {
  key: Option<Seen>,
  entries: Vec<(Seen, Seen)>,
}

impl Gather {
  fn put(&mut self, value: Seen, at: usize) -> Result<(), DecodeError> {
    let key = self
      .key
      .take()
      .ok_or(DecodeError::new(DecodeErrorKind::InvalidEntry, at))?;
    self.entries.push((key, value));
    Ok(())
  }
}

impl<'de> Entries<'de, Brina, Mine> for Gather {
  fn begin(
    &mut self,
    _: Option<usize>,
    _: usize,
    _: &mut DecodeCx<'_, Brina, Mine>,
  ) -> Result<(), DecodeError> {
    Ok(())
  }

  fn key(
    &mut self,
    r: &mut Reader<'de>,
    cx: &mut DecodeCx<'_, Brina, Mine>,
  ) -> Result<(), DecodeError> {
    self.key = Some(<Seen as Decode<'de, Brina, Number, Mine>>::decode(r, cx)?);
    Ok(())
  }

  fn value(
    &mut self,
    r: &mut Reader<'de>,
    cx: &mut DecodeCx<'_, Brina, Mine>,
  ) -> Result<(), DecodeError> {
    let at = r.offset();
    let value = <Seen as Decode<'de, Brina, Number, Mine>>::decode(r, cx)?;
    self.put(value, at)
  }

  fn null(&mut self, at: usize, _: &mut DecodeCx<'_, Brina, Mine>) -> Result<(), DecodeError> {
    Err(DecodeError::new(DecodeErrorKind::UnexpectedNullElement, at))
  }
}

impl<'de> Decode<'de, Brina, MapMarker<Number, Number>, Mine> for Named {
  fn decode(r: &mut Reader<'de>, cx: &mut DecodeCx<'_, Brina, Mine>) -> Result<Self, DecodeError> {
    let mut gather = Gather {
      key: None,
      entries: Vec::new(),
    };
    Brina::read_map::<Number, Number, _, _>(r, &mut gather, cx)?;
    Ok(Named(gather.entries))
  }

  fn merge(
    mut self,
    r: &mut Reader<'de>,
    cx: &mut DecodeCx<'_, Brina, Mine>,
  ) -> Result<Self, DecodeError> {
    let more = <Self as Decode<'de, Brina, MapMarker<Number, Number>, Mine>>::decode(r, cx)?;
    self.0.extend(more.0);
    Ok(self)
  }
}

impl<'a> Grow<'a, Brina, (Seen, Seen), Mine> for Named {
  type Growing = Self;

  fn begin(
    entry: (Seen, Seen),
    _: usize,
    _: Record<'a>,
    _: &mut DecodeCx<'_, Brina, Mine>,
  ) -> Result<Self, DecodeError> {
    Ok(Named(vec![entry]))
  }

  fn resume(self, _: usize, _: &mut DecodeCx<'_, Brina, Mine>) -> Result<Self, DecodeError> {
    Ok(self)
  }

  fn grow(
    growing: &mut Self,
    entry: (Seen, Seen),
    _: usize,
    _: Record<'a>,
    _: &mut DecodeCx<'_, Brina, Mine>,
  ) -> Result<(), DecodeError> {
    growing.0.push(entry);
    Ok(())
  }

  fn join(
    growing: &mut Self,
    more: Self,
    _: usize,
    _: Record<'a>,
    _: &mut DecodeCx<'_, Brina, Mine>,
  ) -> Result<(), DecodeError> {
    growing.0.extend(more.0);
    Ok(())
  }

  fn close(
    growing: Self,
    _: usize,
    _: &mut DecodeCx<'_, Brina, Mine>,
  ) -> Result<Self, DecodeError> {
    Ok(growing)
  }
}

#[derive(Debug, PartialEq)]
struct Node {
  id: Seen,
  items: Many,
  named: Named,
  next: Option<Box<Node>>,
}

brina_proto::message_selector! {
  /// Of a [`Node`].
  NodeSelector [] NodeIndex 1 {
    id want_id set_id: () = Id 0,
    items want_items set_items: () = Items 1,
    named want_named set_named: () = Named 2,
    next want_next set_next: () = Next 3,
  }
}

const ITEMS: StreamIds = StreamIds::list::<NullMarker<Number>>(2);
const NAMED: StreamIds = StreamIds::map(3);

fn field_of(key: Key) -> Option<(NodeIndex, Form)> {
  match key.tag() {
    1 => leaf_form::<Number>(key).map(|form| (NodeIndex::Id, form)),
    2 => list_form::<Number>(key).map(|form| (NodeIndex::Items, form)),
    3 => map_form(key).map(|form| (NodeIndex::Named, form)),
    4 => leaf_form::<BytesMarker>(key).map(|form| (NodeIndex::Next, form)),
    _ => None,
  }
}

impl<'de> DecodeBody<'de, Mine> for Node {
  fn decode_body(
    r: &mut Reader<'de>,
    cx: &mut DecodeCx<'_, Brina, Mine>,
  ) -> Result<Self, DecodeError> {
    let at = r.offset();
    let (mut id, mut items, mut named, mut next) = (None, Filling::Empty, Filling::Empty, None);
    read_fields::<1, _, _>(r, cx, field_of, |field, record| match field {
      NodeIndex::Id => record.value::<Number, _>(&mut id),
      NodeIndex::Items => record.list::<ListMarker<Number>, Number, _, _>(&ITEMS, &mut items),
      NodeIndex::Named => {
        record.map::<MapMarker<Number, Number>, Number, Number, _, _, _>(&NAMED, &mut named)
      }
      NodeIndex::Next => record.value::<BytesMarker, Box<Node>>(&mut next),
    })?;
    require_field::<Number, _>(&id, "Node.id", at)?;
    require_container::<ListMarker<Number>, _, _>(&items, "Node.items", at)?;
    require_container::<MapMarker<Number, Number>, _, _>(&named, "Node.named", at)?;
    Ok(Self {
      id: finish_field::<Number, _, _>(id, "Node.id", at, cx)?,
      items: finish_container::<ListMarker<Number>, _, _, _>(items, "Node.items", at, cx)?,
      named: finish_container::<MapMarker<Number, Number>, _, _, _>(named, "Node.named", at, cx)?,
      next,
    })
  }
}

/// A node inside another one.
impl<'de> Decode<'de, Brina, BytesMarker, Mine> for Box<Node> {
  fn decode(r: &mut Reader<'de>, cx: &mut DecodeCx<'_, Brina, Mine>) -> Result<Self, DecodeError> {
    cx.nested(r, Node::decode_body).map(Box::new)
  }
}

#[test]
fn an_allocator_goes_through() {
  // The list in one record, the map in one record, and the node inside.
  let outer: &[u8] = &[0x08, 1, 0x13, 3, 2, 1, 2, 0x1b, 3, 1, 5, 6, 0x22, 15];
  // The list by single elements with a null among them, and the map by entries.
  let inner: &[u8] = &[
    0x08, 9, 0x10, 5, 0x17, 2, 0, 0x10, 6, 0x1a, 4, 0x08, 3, 0x10, 4,
  ];
  let bytes = [outer, inner].concat();

  let context = Context::default();
  let read = Node::decode_body(
    &mut Reader::new(&bytes),
    &mut DecodeCx::new_in(&context, Mine(7)),
  );
  let seen = |value| Seen(value, 7);
  assert_eq!(
    read,
    Ok(Node {
      id: seen(1),
      items: Many(vec![seen(1), seen(2)]),
      named: Named(vec![(seen(5), seen(6))]),
      next: Some(Box::new(Node {
        id: seen(9),
        items: Many(vec![seen(5), seen(0), seen(6)]),
        named: Named(vec![(seen(3), seen(4))]),
        next: None,
      })),
    })
  );
}
