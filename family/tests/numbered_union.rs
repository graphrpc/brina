mod numbered_common;
use brina_family::{
  media::{Media, MediaRef, MediaSelector, PartialMedia, PartialMediaRef},
  numeric::{Alpha, Beta},
};
use brina_proto::{
  codec::Decode,
  context::{Common, DecodeCx, SizeCx, WriteCx},
  error::{CompleteError, DecodeErrorKind, EncodeError},
  limits::{Budget, Limits},
  marker::UnionMarker,
  shape::{Complete, IntoOwnedShape, Shape},
  sheer::{Context, Out, Pass, Projection, Reader, Sheer, Whole, WriteFields, field::Head, to_vec},
};
use numbered_common::*;
use packvec::Bytes;
type MediaMarker = UnionMarker<Media>;

brina_proto::message_selector! {
  tagged pub ParentSelector [] ParentIndex 1 {
    media want_media set_media: MediaSelector = Media 0,
  }
}
struct Parent {
  media: Media,
}
impl Whole for Parent {
  type Selector = ParentSelector;
}
impl WriteFields<ParentSelector> for Parent {
  fn write_fields<P: Pass>(&self, sel: &ParentSelector, to: &mut P) -> Result<(), P::Stop> {
    to.field::<MediaMarker, _>(
      &Head::field::<MediaMarker>(6),
      Some(&self.media),
      sel.want_media(),
    )
  }
}
#[test]
fn projection_of_everything_does_not_select_unknown_members() {
  let cx = Context::default();
  let parent = Parent {
    media: Media::unknown(7, Bytes::copy_from_slice(&[8, 1])).unwrap(),
  };
  assert_eq!(to_vec(&parent, &cx).unwrap(), [0x32, 3, 7, 8, 1]);
  assert_eq!(
    to_vec(&Projection::new(&parent, &ParentSelector::ALL), &cx).unwrap(),
    [0x32, 1, 7]
  );
}

#[test]
fn selected_map_matches_projection_for_unknown_union_member_values() {
  use brina_proto::{
    selector::Want,
    sheer::{
      SingleOf,
      field_encoder::{FieldWriter, Unnamed},
      stream::StreamIds,
    },
  };
  use std::collections::BTreeMap;

  const MAP_IDS: StreamIds = StreamIds::map(6);
  brina_proto::message_selector! {
    tagged pub MapParentSelector [] MapParentIndex 1 {
      media want_media set_media: MediaSelector = Media 0,
    }
  }
  struct MapParent {
    media: BTreeMap<u32, Media>,
  }
  impl Whole for MapParent {
    type Selector = MapParentSelector;
  }
  impl WriteFields<MapParentSelector> for MapParent {
    fn write_fields<P: Pass>(&self, sel: &MapParentSelector, to: &mut P) -> Result<(), P::Stop> {
      to.map::<SingleOf<u32>, MediaMarker, u32, Media, _>(
        &MAP_IDS,
        Some(&self.media),
        sel.want_media(),
      )
    }
  }

  let cx = Context::default();
  let mut entries = BTreeMap::new();
  entries.insert(
    1_u32,
    Media::unknown(7, Bytes::copy_from_slice(&[8, 1])).unwrap(),
  );
  let parent = MapParent { media: entries };

  let whole = to_vec(&parent, &cx).unwrap();
  let projected = to_vec(&Projection::new(&parent, &MapParentSelector::ALL), &cx).unwrap();
  assert_ne!(whole, projected);

  let mut fw_all = FieldWriter::new(Vec::new(), &cx, Unnamed);
  fw_all
    .selected_map::<SingleOf<u32>, MediaMarker, u32, Media, _>(&MAP_IDS, &parent.media, Want::All)
    .unwrap();
  assert_eq!(fw_all.finish().unwrap(), projected);

  let mut fw_part = FieldWriter::new(Vec::new(), &cx, Unnamed);
  fw_part
    .selected_map::<SingleOf<u32>, MediaMarker, u32, Media, _>(
      &MAP_IDS,
      &parent.media,
      Want::Part(&MediaSelector::ALL),
    )
    .unwrap();
  assert_eq!(fw_part.finish().unwrap(), projected);
}

#[test]
fn union_known_members_and_shapes_agree() {
  let cx = Context::default();
  for value in [
    Media::<brina_proto::alloc::Global>::Alpha(Alpha {
      id: 5,
      extra: 6,
      code: 7,
    }),
    Media::Beta(Beta {
      id: 5,
      code: 7,
      extra: 6,
    }),
  ] {
    let bytes = write::<MediaMarker, _>(&value, &cx).unwrap();
    let decoded: Media = read::<MediaMarker, _>(&bytes, &cx).unwrap();
    assert_eq!(decoded, value);
    let selected: PartialMedia = part::<MediaMarker, _>(&bytes, &MediaSelector::ALL, &cx).unwrap();
    assert_eq!(write::<MediaMarker, _>(&selected, &cx).unwrap(), bytes);
    let mut r = Reader::new(&bytes);
    let lent = <Media as Shape<Sheer>>::decode_ref(&mut r, &mut DecodeCx::new(&cx)).unwrap();
    assert_eq!(write::<MediaMarker, _>(&lent, &cx).unwrap(), bytes);
    let mut r = Reader::new(&bytes);
    let lent_part = <Media as Shape<Sheer>>::decode_partial_ref(
      &mut r,
      &MediaSelector::ALL,
      &mut DecodeCx::new(&cx),
    )
    .unwrap();
    assert_eq!(write::<MediaMarker, _>(&lent_part, &cx).unwrap(), bytes);
    let complete = <Media as Complete>::complete(selected, &mut Budget::default()).unwrap();
    assert_eq!(complete, value);
  }
}

#[test]
fn unknown_union_capture_projection_and_completion() {
  let cx = Context::default();
  let bytes = [3, 7, 8, 1];
  let whole: Media = read::<MediaMarker, _>(&bytes, &cx).unwrap();
  assert_eq!(write::<MediaMarker, _>(&whole, &cx).unwrap(), bytes);
  assert_eq!(
    project::<MediaMarker, _>(&whole, &MediaSelector::ALL, &cx),
    [1, 7]
  );
  let partial: PartialMedia = part::<MediaMarker, _>(&bytes, &MediaSelector::ALL, &cx).unwrap();
  assert!(matches!(&partial, PartialMedia::Unknown(7, None)));
  assert!(matches!(
    <Media as Complete>::complete(partial, &mut Budget::default()),
    Err(CompleteError::Incomplete(_))
  ));
  let captured: PartialMedia =
    part::<MediaMarker, _>(&bytes, &MediaSelector::ALL, &captures()).unwrap();
  assert!(matches!(&captured, PartialMedia::Unknown(7, Some(bytes)) if bytes.as_ref() == [8, 1]));
  assert_eq!(write::<MediaMarker, _>(&captured, &cx).unwrap(), [1, 7]);
  assert_eq!(
    write::<MediaMarker, _>(
      &<Media as Complete>::complete(captured, &mut Budget::default()).unwrap(),
      &cx
    )
    .unwrap(),
    bytes
  );
  let mut r = Reader::new(&bytes);
  let borrowed: MediaRef<'_> =
    <Media as Shape<Sheer>>::decode_ref(&mut r, &mut DecodeCx::new(&cx)).unwrap();
  assert!(matches!(borrowed, MediaRef::Unknown(7, [8, 1])));
  let mut r = Reader::new(&bytes);
  let borrowed: PartialMediaRef<'_> = <Media as Shape<Sheer>>::decode_partial_ref(
    &mut r,
    &MediaSelector::ALL,
    &mut DecodeCx::new(&cx),
  )
  .unwrap();
  assert!(matches!(borrowed, PartialMediaRef::Unknown(7, [8, 1])));
  let copied: PartialMedia = borrowed.to_owned_shape(&mut DecodeCx::new(&cx)).unwrap();
  assert!(matches!(copied, PartialMedia::Unknown(7, None)));
}

#[test]
fn invalid_union_numbers_are_refused_on_both_sides() {
  let cx = Context::default();
  for id in [0, 1, 2] {
    assert_eq!(
      Media::unknown(id, Bytes::new()).unwrap_err(),
      EncodeError::InvalidMember
    );
    assert_eq!(
      write::<MediaMarker, _>(&Media::Unknown(id, Bytes::new()), &cx).unwrap_err(),
      EncodeError::InvalidMember
    );
  }
  assert_eq!(
    read::<MediaMarker, Media>(&[1, 0], &cx).unwrap_err().kind(),
    DecodeErrorKind::InvalidTag
  );
}

#[test]
fn unknown_body_depth_and_memory_limits() {
  let cx =
    Context::default().with_common(Common::default().with_limits(Limits::default().with_depth(0)));
  assert_eq!(
    read::<MediaMarker, Media>(&[3, 7, 8, 1], &cx)
      .unwrap_err()
      .kind(),
    DecodeErrorKind::DepthLimit
  );
  let cx = Context::default()
    .with_common(Common::default().with_limits(Limits::default().with_element_memory(0)));
  let inline: Media = read::<MediaMarker, _>(&[3, 7, 8, 1], &cx).unwrap();
  assert!(matches!(inline, Media::Unknown(7, _)));
  let mut long = vec![65, 7];
  long.extend_from_slice(&[0; 64]);
  assert_eq!(
    read::<MediaMarker, Media>(&long, &cx).unwrap_err().kind(),
    DecodeErrorKind::MemoryLimit
  );
}

#[test]
fn closed_union_refuses_unknown_and_keeps_known_member() {
  use brina_family::closed_media::{ClosedMedia, PartialClosedMedia};
  type Marker = UnionMarker<ClosedMedia>;
  let cx = Context::default();
  let known = ClosedMedia::Alpha(Alpha {
    id: 5,
    extra: 6,
    code: 7,
  });
  let bytes = write::<Marker, _>(&known, &cx).unwrap();
  assert_eq!(read::<Marker, ClosedMedia>(&bytes, &cx).unwrap(), known);
  let partial: PartialClosedMedia = part::<Marker, _>(&bytes, &MediaSelector::NONE, &cx).unwrap();
  assert!(matches!(partial, PartialClosedMedia::Alpha(_)));
  assert_eq!(write::<Marker, _>(&partial, &cx).unwrap(), [1, 1]);
  assert_eq!(
    read::<Marker, ClosedMedia>(&[1, 7], &cx)
      .unwrap_err()
      .kind(),
    DecodeErrorKind::UnknownMember
  );
  assert_eq!(
    part::<Marker, PartialClosedMedia>(&[1, 7], &MediaSelector::NONE, &cx)
      .unwrap_err()
      .kind(),
    DecodeErrorKind::UnknownMember
  );
}

#[test]
fn capture_of_an_empty_unknown_body_is_distinct() {
  let input = [1, 7];
  let off: PartialMedia =
    part::<MediaMarker, _>(&input, &MediaSelector::ALL, &Context::default()).unwrap();
  let on: PartialMedia = part::<MediaMarker, _>(&input, &MediaSelector::ALL, &captures()).unwrap();
  assert!(matches!(&off, PartialMedia::Unknown(7, None)));
  assert!(matches!(&on, PartialMedia::Unknown(7, Some(b)) if b.is_empty()));
  assert!(matches!(
    <Media as Complete>::complete(off, &mut Budget::default()),
    Err(CompleteError::Incomplete(_))
  ));
  let full = <Media as Complete>::complete(on, &mut Budget::default()).unwrap();
  assert_eq!(
    write::<MediaMarker, _>(&full, &Context::default()).unwrap(),
    input
  );
}

#[test]
fn duplicated_union_values_replace_under_merge() {
  use brina_proto::{
    context::DuplicateFieldPolicy,
    sheer::field::{Form, read_fields},
  };
  let cx = Context::default()
    .with_common(Common::default().with_duplicates(DuplicateFieldPolicy::ProtobufMerge));
  let alpha1: Media = Media::Alpha(Alpha {
    id: 1,
    extra: 2,
    code: 3,
  });
  let alpha2: Media = Media::Alpha(Alpha {
    id: 7,
    extra: 8,
    code: 9,
  });
  let beta: Media = Media::Beta(Beta {
    id: 7,
    code: 8,
    extra: 9,
  });
  let first = write::<MediaMarker, _>(&alpha1, &cx).unwrap();
  for value in [&alpha2, &beta] {
    let second = write::<MediaMarker, _>(value, &cx).unwrap();
    let mut input = vec![0x32];
    input.extend_from_slice(&first);
    input.push(0x32);
    input.extend_from_slice(&second);
    let classify = |key: brina_proto::sheer::Key| {
      (key.identifier() == 0x32).then_some((ParentIndex::Media, Form::Value))
    };
    let mut reader = Reader::new(&input);
    let mut owned = None;
    read_fields::<1, _, _>(
      &mut reader,
      &mut DecodeCx::new(&cx),
      classify,
      |_, record| record.value::<MediaMarker, _>(&mut owned),
    )
    .unwrap();
    assert_eq!(owned.as_ref(), Some(value));
    let mut reader = Reader::new(&input);
    let mut lent = None;
    read_fields::<1, _, _>(
      &mut reader,
      &mut DecodeCx::new(&cx),
      classify,
      |_, record| record.value_ref::<Media>(&mut lent),
    )
    .unwrap();
    let copied: Media = lent
      .unwrap()
      .to_owned_shape(&mut DecodeCx::new(&cx))
      .unwrap();
    assert_eq!(&copied, value);
  }
}

#[test]
fn discriminator_refusals_have_distinct_kinds_and_offsets() {
  use brina_family::closed_media::{ClosedMedia, PartialClosedMediaRef};
  use brina_proto::sheer::field::{Form, read_fields};
  let cx = Context::default();
  for (input, kind, offset) in [
    (&[1_u8, 0][..], DecodeErrorKind::InvalidTag, 1),
    (&[0_u8][..], DecodeErrorKind::UnexpectedEnd, 1),
    (&[1_u8, 0x80][..], DecodeErrorKind::UnexpectedEnd, 1),
    (&[2_u8, 0x81, 0][..], DecodeErrorKind::OverlongVarint, 1),
    (
      &[5_u8, 0xff, 0xff, 0xff, 0xff, 0x1f][..],
      DecodeErrorKind::IntegerOverflow,
      1,
    ),
    (&[2_u8, 7][..], DecodeErrorKind::UnexpectedEnd, 1),
  ] {
    let error = read::<MediaMarker, Media>(input, &cx).unwrap_err();
    assert_eq!((error.kind(), error.offset()), (kind, offset), "{input:x?}");
    let error =
      part::<MediaMarker, PartialMediaRef<'_>>(input, &MediaSelector::ALL, &cx).unwrap_err();
    assert_eq!(
      (error.kind(), error.offset()),
      (kind, offset),
      "partial {input:x?}"
    );
    let mut field = vec![0x32];
    field.extend_from_slice(input);
    let mut reader = Reader::new(&field);
    let mut value: Option<Media> = None;
    let classify = |key: brina_proto::sheer::Key| {
      (key.identifier() == 0x32).then_some((ParentIndex::Media, Form::Value))
    };
    let error = read_fields::<1, _, _>(
      &mut reader,
      &mut DecodeCx::new(&cx),
      classify,
      |_, record| record.value::<MediaMarker, _>(&mut value),
    )
    .unwrap_err();
    assert_eq!(
      (error.kind(), error.offset()),
      (kind, offset + 1),
      "field {field:x?}"
    );
  }
  let error = read::<UnionMarker<ClosedMedia>, ClosedMedia>(&[1, 7], &cx).unwrap_err();
  assert_eq!(
    (error.kind(), error.offset()),
    (DecodeErrorKind::UnknownMember, 1)
  );
  let error =
    part::<UnionMarker<ClosedMedia>, PartialClosedMediaRef<'_>>(&[1, 7], &MediaSelector::ALL, &cx)
      .unwrap_err();
  assert_eq!(
    (error.kind(), error.offset()),
    (DecodeErrorKind::UnknownMember, 1)
  );
}

#[test]
fn unknown_body_budget_exact_and_precedes_allocation() {
  use std::{alloc::System, sync::atomic::AtomicUsize};
  #[repr(C)]
  struct SharedProbe<A> {
    strong: AtomicUsize,
    base: *const u8,
    len: usize,
    capacity: usize,
    alloc: A,
  }
  type Union = UnionMarker<Media<System>>;
  let needed =
    64 + size_of::<SharedProbe<&heap::Arena>>() + align_of::<SharedProbe<&heap::Arena>>() - 1;
  #[cfg(target_pointer_width = "64")]
  assert_eq!(needed, 111);
  let mut input = [7_u8; 66];
  input[0] = 65;
  input[1] = 7;
  let denied = heap::Arena::granting(0);
  let short = Context::default()
    .with_common(Common::default().with_limits(Limits::default().with_element_memory(needed - 1)));
  let error = heap::without_heap(|| {
    read_in::<Union, _, Media<&heap::Arena>>(&input, &short, &denied).unwrap_err()
  });
  assert_eq!(
    (error.kind(), error.offset()),
    (DecodeErrorKind::MemoryLimit, 2)
  );
  assert_eq!(
    denied.asked(),
    0,
    "budget is checked before asking the allocator"
  );
  let arena = heap::Arena::new();
  let exact = Context::default()
    .with_common(Common::default().with_limits(Limits::default().with_element_memory(needed)));
  let value: Media<&heap::Arena> =
    heap::without_heap(|| read_in::<Union, _, _>(&input, &exact, &arena).unwrap());
  assert!(matches!(&value, Media::Unknown(7, body) if body.as_ref() == &input[2..]));
  assert_eq!(arena.asked(), 1);
  drop(value);
  assert!(arena.is_even());
}

#[test]
fn union_allocator_refusal_does_not_use_global_heap() {
  let cx = Context::default();
  let denied = heap::Arena::granting(0);
  let body = [7_u8; 64];
  let mut input = vec![65, 7];
  input.extend_from_slice(&body);
  let err = heap::without_heap(|| {
    let mut reader = Reader::new(&input);
    let mut context = DecodeCx::new_in(&cx, &denied);
    <Media<&heap::Arena> as Decode<Sheer, UnionMarker<Media<&heap::Arena>>, _>>::decode(
      &mut reader,
      &mut context,
    )
    .unwrap_err()
  });
  assert_eq!(err.kind(), DecodeErrorKind::OutOfMemory);
  assert!(denied.is_even());
}

struct UserUnion(brina_family::user::User);
impl brina_proto::shape::Selectable for UserUnion {
  type Selector = brina_family::user::UserSelector;
  type Null = brina_proto::shape::Never;
}
impl brina_proto::sheer::Body for UserUnion {
  fn body_len(&self, cx: &mut SizeCx<'_, Sheer>) -> usize {
    1 + brina_proto::sheer::Body::body_len(&self.0, cx)
  }
  fn encode_body(&self, out: &mut Out<'_>, cx: &mut WriteCx<'_, Sheer>) -> Result<(), EncodeError> {
    out.varint32(2)?;
    brina_proto::sheer::Body::encode_body(&self.0, out, cx)
  }
}
impl brina_proto::sheer::PartialBody<brina_family::user::UserSelector> for UserUnion {
  fn partial_body_len(
    &self,
    sel: &brina_family::user::UserSelector,
    cx: &mut SizeCx<'_, Sheer>,
  ) -> usize {
    1 + brina_proto::sheer::PartialBody::partial_body_len(&self.0, sel, cx)
  }
  fn partial_encode_body(
    &self,
    sel: &brina_family::user::UserSelector,
    out: &mut Out<'_>,
    cx: &mut WriteCx<'_, Sheer>,
  ) -> Result<(), EncodeError> {
    out.varint32(2)?;
    brina_proto::sheer::PartialBody::partial_encode_body(&self.0, sel, out, cx)
  }
}
brina_proto::sheer_codec! {
  numbered message [] UserUnion as [] UserUnion, UnionMarker;
}
#[test]
fn worked_union_writer_bytes() {
  let cx = Context::default();
  let value = UserUnion(brina_family::user::User {
    id: 300,
    name: packvec::Utf8Bytes::copy_from_str("Ada"),
    nick: None,
    admin: true,
  });
  let mut record = vec![0x32];
  record.extend_from_slice(&write::<UnionMarker<UserUnion>, _>(&value, &cx).unwrap());
  assert_eq!(
    record,
    [
      0x32, 0x0b, 0x02, 0x08, 0xac, 0x02, 0x12, 0x03, 0x41, 0x64, 0x61, 0x20, 0x01
    ]
  );
}

#[test]
fn union_shapes_are_sources_and_targets_across_allocators() {
  use brina_family::closed_media::{
    ClosedMedia, ClosedMediaRef, PartialClosedMedia, PartialClosedMediaRef,
  };
  use brina_family::numeric::{AlphaIndex, AlphaSelector, BetaIndex, BetaSelector};
  use std::alloc::System;
  let cx = Context::default();
  let arena = heap::Arena::new();
  type Union = UnionMarker<Media<System>>;
  type Closed = UnionMarker<ClosedMedia>;

  for value in [
    Media::<brina_proto::alloc::Global>::Alpha(Alpha {
      id: 5,
      extra: 6,
      code: 7,
    }),
    Media::Beta(Beta {
      id: 5,
      code: 7,
      extra: 6,
    }),
  ] {
    let bytes = write::<Union, _>(&value, &cx).unwrap();
    let owned: Media<&heap::Arena> = read_in::<Union, _, _>(&bytes, &cx, &arena).unwrap();
    let loan: MediaRef<'_> = read_in::<Union, _, _>(&bytes, &cx, &arena).unwrap();
    let part: PartialMedia<&heap::Arena> =
      part_in::<Union, _, _>(&bytes, &MediaSelector::ALL, &cx, &arena).unwrap();
    let loan_part: PartialMediaRef<'_> =
      part_in::<Union, _, _>(&bytes, &MediaSelector::ALL, &cx, &arena).unwrap();
    assert_eq!(write::<Union, _>(&owned, &cx).unwrap(), bytes);
    assert_eq!(write::<Union, _>(&loan, &cx).unwrap(), bytes);
    assert_eq!(write::<Union, _>(&part, &cx).unwrap(), bytes);
    assert_eq!(write::<Union, _>(&loan_part, &cx).unwrap(), bytes);
    let mut selected = MediaSelector::NONE;
    let id: u8 = match &value {
      Media::Alpha(_) => {
        selected
          .set_alpha(AlphaSelector::of(&[AlphaIndex::Id]))
          .unwrap();
        1
      }
      Media::Beta(_) => {
        selected
          .set_beta(BetaSelector::of(&[BetaIndex::Id]))
          .unwrap();
        2
      }
      _ => unreachable!(),
    };
    let expected = [3, id, 8, 5];
    assert_eq!(project::<Union, _>(&owned, &selected, &cx), expected);
    assert_eq!(project::<Union, _>(&loan, &selected, &cx), expected);
    assert_eq!(project::<Union, _>(&part, &selected, &cx), expected);
    assert_eq!(project::<Union, _>(&loan_part, &selected, &cx), expected);
  }

  for value in [
    ClosedMedia::Alpha(Alpha {
      id: 5,
      extra: 6,
      code: 7,
    }),
    ClosedMedia::Beta(Beta {
      id: 5,
      code: 7,
      extra: 6,
    }),
  ] {
    let bytes = write::<Closed, _>(&value, &cx).unwrap();
    let owned: ClosedMedia = read_in::<Closed, _, _>(&bytes, &cx, &arena).unwrap();
    let loan: ClosedMediaRef<'_> = read_in::<Closed, _, _>(&bytes, &cx, &arena).unwrap();
    let part: PartialClosedMedia =
      part_in::<Closed, _, _>(&bytes, &MediaSelector::ALL, &cx, &arena).unwrap();
    let loan_part: PartialClosedMediaRef<'_> =
      part_in::<Closed, _, _>(&bytes, &MediaSelector::ALL, &cx, &arena).unwrap();
    assert_eq!(write::<Closed, _>(&owned, &cx).unwrap(), bytes);
    assert_eq!(write::<Closed, _>(&loan, &cx).unwrap(), bytes);
    assert_eq!(write::<Closed, _>(&part, &cx).unwrap(), bytes);
    assert_eq!(write::<Closed, _>(&loan_part, &cx).unwrap(), bytes);
    let mut selected = MediaSelector::NONE;
    let id: u8 = match value {
      ClosedMedia::Alpha(_) => {
        selected
          .set_alpha(AlphaSelector::of(&[AlphaIndex::Id]))
          .unwrap();
        1
      }
      ClosedMedia::Beta(_) => {
        selected
          .set_beta(BetaSelector::of(&[BetaIndex::Id]))
          .unwrap();
        2
      }
    };
    for actual in [
      project::<Closed, _>(&owned, &selected, &cx),
      project::<Closed, _>(&loan, &selected, &cx),
      project::<Closed, _>(&part, &selected, &cx),
      project::<Closed, _>(&loan_part, &selected, &cx),
    ] {
      assert_eq!(actual, [3, id, 8, 5]);
    }
  }

  assert!(arena.is_even());
}

#[test]
fn unknown_union_shapes_preserve_sources_and_project_safely() {
  use std::alloc::System;
  type Union = UnionMarker<Media<System>>;
  let cx = Context::default();
  let capture = captures();
  let arena = heap::Arena::new();
  let union = [3_u8, 7, 8, 1];
  let whole: Media<&heap::Arena> = read_in::<Union, _, _>(&union, &cx, &arena).unwrap();
  let loan: MediaRef<'_> = read_in::<Union, _, _>(&union, &cx, &arena).unwrap();
  let part: PartialMedia<&heap::Arena> =
    part_in::<Union, _, _>(&union, &MediaSelector::ALL, &capture, &arena).unwrap();
  let loan_part: PartialMediaRef<'_> =
    part_in::<Union, _, _>(&union, &MediaSelector::ALL, &cx, &arena).unwrap();
  assert_eq!(write::<Union, _>(&whole, &cx).unwrap(), union);
  assert_eq!(write::<Union, _>(&loan, &cx).unwrap(), union);
  assert_eq!(write::<Union, _>(&part, &cx).unwrap(), [1, 7]);
  assert_eq!(write::<Union, _>(&loan_part, &cx).unwrap(), [1, 7]);
  if let MediaRef::Unknown(7, bytes) = loan {
    assert_eq!(bytes.as_ptr(), union[2..].as_ptr());
  } else {
    panic!("unknown loan");
  }
  if let PartialMediaRef::Unknown(7, bytes) = loan_part {
    assert_eq!(bytes.as_ptr(), union[2..].as_ptr());
  } else {
    panic!("unknown partial loan");
  }
  let completed = <Media<&heap::Arena> as Complete<&heap::Arena>>::complete(
    part,
    &mut Budget::new_in(Limits::default(), &arena),
  )
  .unwrap();
  assert_eq!(write::<Union, _>(&completed, &cx).unwrap(), union);
  drop(completed);
  drop(whole);

  assert!(arena.is_even());
}

#[derive(Clone, Copy, Debug)]
enum ProjectionKind {
  PackedList,
  StreamList,
  PackedMap,
  StreamMap,
  PresenceField,
  PresenceList,
  PresenceMap,
}
struct ChoiceContainer {
  kind: ProjectionKind,
  value: Media,
}
impl Whole for ChoiceContainer {
  type Selector = ();
}
impl WriteFields<()> for ChoiceContainer {
  fn write_fields<P: Pass>(&self, _: &(), to: &mut P) -> Result<(), P::Stop> {
    use brina_proto::{
      selector::Want,
      sheer::{SingleOf, stream::StreamIds},
    };
    use std::collections::BTreeMap;
    use vitrina::Presence;
    type List = SingleOf<Vec<Media>>;
    type Map = SingleOf<BTreeMap<u32, Media>>;
    let items = [self.value.clone()];
    let entries = BTreeMap::from([(1_u32, self.value.clone())]);
    match self.kind {
      ProjectionKind::PackedList => {
        to.field::<List, _>(&Head::field::<List>(6), Some(&items), Want::All)
      }
      ProjectionKind::StreamList => to.list::<MediaMarker, Media, _>(
        &StreamIds::list::<MediaMarker>(6),
        Some(&items),
        Want::All,
      ),
      ProjectionKind::PackedMap => {
        to.field::<Map, _>(&Head::field::<Map>(6), Some(&entries), Want::All)
      }
      ProjectionKind::StreamMap => to.map::<SingleOf<u32>, MediaMarker, u32, Media, _>(
        &StreamIds::map(6),
        Some(&entries),
        Want::All,
      ),
      ProjectionKind::PresenceField => to.presence_field::<MediaMarker, _>(
        &Head::field::<MediaMarker>(6),
        &Head::null(6),
        Presence::Value(&self.value),
        Want::All,
      ),
      ProjectionKind::PresenceList => to.presence_list::<MediaMarker, Media, _>(
        &StreamIds::list::<MediaMarker>(6),
        &Head::null(6),
        Presence::Value(&items),
        Want::All,
      ),
      ProjectionKind::PresenceMap => to.presence_map::<SingleOf<u32>, MediaMarker, u32, Media, _>(
        &StreamIds::map(6),
        &Head::null(6),
        Presence::Value(&entries),
        Want::All,
      ),
    }
  }
}
fn check_container_projection(kind: ProjectionKind) {
  let cx = Context::default();
  let unknown = ChoiceContainer {
    kind,
    value: Media::unknown(7, Bytes::copy_from_slice(&[8, 1])).unwrap(),
  };
  let empty = ChoiceContainer {
    kind,
    value: Media::unknown(7, Bytes::new()).unwrap(),
  };
  let whole = to_vec(&unknown, &cx).unwrap();
  let projected = to_vec(&Projection::new(&unknown, &()), &cx).unwrap();
  let expected = to_vec(&empty, &cx).unwrap();
  assert_ne!(
    whole, expected,
    "{kind:?}: full unknown body must be retained"
  );
  assert_eq!(
    projected, expected,
    "{kind:?}: projection must omit the unknown body"
  );
}
macro_rules! projection_case {
  ($name:ident, $kind:ident) => {
    #[test]
    fn $name() {
      check_container_projection(ProjectionKind::$kind);
    }
  };
}
projection_case!(projection_all_through_packed_list, PackedList);
projection_case!(projection_all_through_stream_list, StreamList);
projection_case!(projection_all_through_packed_map, PackedMap);
projection_case!(projection_all_through_stream_map, StreamMap);
projection_case!(projection_all_through_presence_field, PresenceField);
projection_case!(projection_all_through_presence_list, PresenceList);
projection_case!(projection_all_through_presence_map, PresenceMap);

#[test]
fn union_partial_loans_in_lists() {
  use brina_proto::marker::ListMarker;
  use std::alloc::System;
  type List = ListMarker<UnionMarker<Media<System>>>;
  let context = Context::default();
  let arena = heap::Arena::new();
  let values = [
    Media::<brina_proto::alloc::Global>::Alpha(Alpha {
      id: 5,
      extra: 6,
      code: 7,
    }),
    Media::Beta(Beta {
      id: 8,
      code: 9,
      extra: 10,
    }),
  ];
  let bytes = write::<List, _>(&values, &context).unwrap();
  let parts: Vec<PartialMediaRef<'_>, &heap::Arena> =
    part_in::<List, _, _>(&bytes, &MediaSelector::ALL, &context, &arena).unwrap();
  assert_eq!(parts.len(), 2);
  assert_eq!(write::<List, _>(&parts, &context).unwrap(), bytes);
  drop(parts);
  assert!(arena.is_even());
}

mod allocated_borrowed_union {
  use super::*;
  use brina_family::trade::{
    PartialTrade, PartialTradeRef, Trade, TradeIndex, TradeRef, TradeSelector,
  };
  use brina_proto::{
    alloc::{Allocator, Global},
    error::{CompleteError, DecodeError, KeepError},
    limits::Budget,
    selector::{Selector, Want},
    shape::{Complete, IntoOwnedShape, Keep, Never, OwnedShape, Selectable},
    sheer::{Body, DecodeBody, PartialBody, PartialDecodeBody},
  };
  use packvec::Bytes;

  brina_proto::message_selector! {
    tagged pub ChoiceSelector [; A] ChoiceIndex 1 {
      trade want_trade set_trade set_trade_in: TradeSelector<A> = Trade 0,
    }
  }

  #[derive(Debug, Clone, PartialEq)]
  pub enum Choice<A: Allocator = Global> {
    Trade(Trade<A>),
  }

  #[derive(Debug, Clone, PartialEq)]
  pub enum PartialChoice<A: Allocator = Global> {
    Trade(PartialTrade<A>),
  }

  pub enum ChoiceRef<'a, A: Allocator = Global> {
    Trade(TradeRef<'a, A>),
  }

  impl<A: Allocator + Clone> core::fmt::Debug for ChoiceRef<'_, A> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
      let Self::Trade(v) = self;
      f.debug_tuple("Trade").field(v).finish()
    }
  }

  impl<A: Allocator + Clone> Clone for ChoiceRef<'_, A> {
    fn clone(&self) -> Self {
      let Self::Trade(v) = self;
      Self::Trade(v.clone())
    }
  }

  pub enum PartialChoiceRef<'a, A: Allocator = Global> {
    Trade(PartialTradeRef<'a, A>),
  }

  impl<A: Allocator + Clone> core::fmt::Debug for PartialChoiceRef<'_, A> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
      let Self::Trade(v) = self;
      f.debug_tuple("Trade").field(v).finish()
    }
  }

  impl<A: Allocator + Clone> Clone for PartialChoiceRef<'_, A> {
    fn clone(&self) -> Self {
      let Self::Trade(v) = self;
      Self::Trade(v.clone())
    }
  }

  impl<A: Allocator + Clone> Selectable for Choice<A> {
    type Selector = ChoiceSelector<A>;
    type Null = Never;
  }

  impl<A: Allocator + Clone> OwnedShape for Choice<A> {
    type Partial = PartialChoice<A>;
    type PartialValue = PartialChoice<A>;
  }

  impl<A: Allocator + Clone> Complete<A> for Choice<A> {
    fn into_partial(self, budget: &mut Budget<A>) -> Result<Self::Partial, CompleteError> {
      let Self::Trade(v) = self;
      Ok(PartialChoice::Trade(Complete::into_partial(v, budget)?))
    }
    fn into_partial_value(
      self,
      budget: &mut Budget<A>,
    ) -> Result<Option<Self::PartialValue>, CompleteError> {
      Complete::into_partial(self, budget).map(Some)
    }
    fn complete(part: Self::Partial, budget: &mut Budget<A>) -> Result<Self, CompleteError> {
      let PartialChoice::Trade(v) = part;
      Ok(Self::Trade(Complete::complete(v, budget)?))
    }
    fn complete_value(
      part: Self::PartialValue,
      budget: &mut Budget<A>,
    ) -> Result<Self, CompleteError> {
      Self::complete(part, budget)
    }
  }

  impl<A: Allocator + Clone> Keep<ChoiceSelector<A>> for PartialChoice<A> {
    fn keep(&mut self, sel: &ChoiceSelector<A>, budget: &mut Budget) -> Result<(), KeepError> {
      let Self::Trade(v) = self;
      match sel.want_trade() {
        Want::All => Ok(()),
        Want::None => v.keep(&TradeSelector::<A>::none(), budget),
        Want::Part(inner) => v.keep(inner, budget),
      }
    }
  }

  impl<A: Allocator + Clone> Keep<ChoiceSelector<A>> for PartialChoiceRef<'_, A> {
    fn keep(&mut self, sel: &ChoiceSelector<A>, budget: &mut Budget) -> Result<(), KeepError> {
      let Self::Trade(v) = self;
      match sel.want_trade() {
        Want::All => Ok(()),
        Want::None => v.keep(&TradeSelector::<A>::none(), budget),
        Want::Part(inner) => v.keep(inner, budget),
      }
    }
  }

  macro_rules! choice_body {
    ([$($g:tt)*] $shape:ty) => {
      impl<$($g)*> Body for $shape {
        fn body_len(&self, cx: &mut SizeCx<'_, Sheer>) -> usize {
          let Self::Trade(v) = self;
          1 + v.body_len(cx)
        }
        fn encode_body(&self, out: &mut Out<'_>, cx: &mut WriteCx<'_, Sheer>) -> Result<(), EncodeError> {
          let Self::Trade(v) = self;
          out.varint32(1)?;
          v.encode_body(out, cx)
        }
      }
      impl<$($g)*, B: Allocator + Clone> PartialBody<ChoiceSelector<B>> for $shape {
        fn partial_body_len(&self, sel: &ChoiceSelector<B>, cx: &mut SizeCx<'_, Sheer>) -> usize {
          let Self::Trade(v) = self;
          1 + match sel.want_trade() {
            Want::All => v.body_len(cx),
            Want::None => v.partial_body_len(&TradeSelector::<B>::none(), cx),
            Want::Part(inner) => v.partial_body_len(inner, cx),
          }
        }
        fn partial_encode_body(
          &self,
          sel: &ChoiceSelector<B>,
          out: &mut Out<'_>,
          cx: &mut WriteCx<'_, Sheer>,
        ) -> Result<(), EncodeError> {
          let Self::Trade(v) = self;
          out.varint32(1)?;
          match sel.want_trade() {
            Want::All => v.encode_body(out, cx),
            Want::None => v.partial_encode_body(&TradeSelector::<B>::none(), out, cx),
            Want::Part(inner) => v.partial_encode_body(inner, out, cx),
          }
        }
      }
    };
  }
  choice_body!([A: Allocator + Clone] Choice<A>);
  choice_body!([A: Allocator + Clone] PartialChoice<A>);
  choice_body!([A: Allocator + Clone] ChoiceRef<'_, A>);
  choice_body!([A: Allocator + Clone] PartialChoiceRef<'_, A>);

  impl<'de, A: Allocator + Clone> DecodeBody<'de, A> for Choice<A> {
    fn decode_body(
      r: &mut Reader<'de>,
      cx: &mut DecodeCx<'_, Sheer, A>,
    ) -> Result<Self, DecodeError> {
      let at = r.offset();
      match r.varint32()? {
        1 => Ok(Self::Trade(Trade::decode_body(r, cx)?)),
        _ => Err(DecodeError::new(DecodeErrorKind::UnknownMember, at)),
      }
    }
  }

  impl<'de, A: Allocator + Clone, B: Allocator + Clone> PartialDecodeBody<'de, ChoiceSelector<B>, A>
    for PartialChoice<A>
  {
    fn partial_decode_body(
      r: &mut Reader<'de>,
      sel: &ChoiceSelector<B>,
      cx: &mut DecodeCx<'_, Sheer, A>,
    ) -> Result<Self, DecodeError> {
      let at = r.offset();
      match r.varint32()? {
        1 => Ok(Self::Trade(match sel.want_trade() {
          Want::All => {
            PartialTrade::partial_decode_body(r, &<TradeSelector<B> as Selector>::ALL, cx)?
          }
          Want::None => PartialTrade::partial_decode_body(r, &TradeSelector::<B>::none(), cx)?,
          Want::Part(inner) => PartialTrade::partial_decode_body(r, inner, cx)?,
        })),
        _ => Err(DecodeError::new(DecodeErrorKind::UnknownMember, at)),
      }
    }
  }

  impl<'de, A: Allocator + Clone + 'de> DecodeBody<'de, A> for ChoiceRef<'de, A> {
    fn decode_body(
      r: &mut Reader<'de>,
      cx: &mut DecodeCx<'_, Sheer, A>,
    ) -> Result<Self, DecodeError> {
      let at = r.offset();
      match r.varint32()? {
        1 => Ok(Self::Trade(TradeRef::decode_body(r, cx)?)),
        _ => Err(DecodeError::new(DecodeErrorKind::UnknownMember, at)),
      }
    }
  }

  impl<'de, A: Allocator + Clone + 'de, B: Allocator + Clone>
    PartialDecodeBody<'de, ChoiceSelector<B>, A> for PartialChoiceRef<'de, A>
  {
    fn partial_decode_body(
      r: &mut Reader<'de>,
      sel: &ChoiceSelector<B>,
      cx: &mut DecodeCx<'_, Sheer, A>,
    ) -> Result<Self, DecodeError> {
      let at = r.offset();
      match r.varint32()? {
        1 => Ok(Self::Trade(match sel.want_trade() {
          Want::All => {
            PartialTradeRef::partial_decode_body(r, &<TradeSelector<B> as Selector>::ALL, cx)?
          }
          Want::None => PartialTradeRef::partial_decode_body(r, &TradeSelector::<B>::none(), cx)?,
          Want::Part(inner) => PartialTradeRef::partial_decode_body(r, inner, cx)?,
        })),
        _ => Err(DecodeError::new(DecodeErrorKind::UnknownMember, at)),
      }
    }
  }

  impl<A: Allocator + Clone> IntoOwnedShape<Sheer, Choice<A>, A> for ChoiceRef<'_, A> {
    fn to_owned_shape(&self, cx: &mut DecodeCx<'_, Sheer, A>) -> Result<Choice<A>, DecodeError> {
      let Self::Trade(v) = self;
      Ok(Choice::Trade(v.to_owned_shape(cx)?))
    }
  }

  impl<A: Allocator + Clone> IntoOwnedShape<Sheer, PartialChoice<A>, A> for PartialChoiceRef<'_, A> {
    fn to_owned_shape(
      &self,
      cx: &mut DecodeCx<'_, Sheer, A>,
    ) -> Result<PartialChoice<A>, DecodeError> {
      let Self::Trade(v) = self;
      Ok(PartialChoice::Trade(v.to_owned_shape(cx)?))
    }
  }

  brina_proto::sheer_codec! {
    numbered message [A: Allocator + Clone,] Choice<A> as [B: Allocator + Clone,] Choice<B>, UnionMarker;
    numbered shapes [A: Allocator + Clone,] borrowed [A: Allocator + Clone,] in A: 'a
      Choice<A> = PartialChoice<A>, ChoiceRef<'a, A>, PartialChoiceRef<'a, A>
      as [B: Allocator + Clone,] Choice<B>, UnionMarker;
  }

  #[test]
  fn union_borrowed_member_with_allocator() {
    use std::alloc::System;
    type Marker = UnionMarker<Choice<System>>;
    let context = Context::default();
    let arena = heap::Arena::new();
    let trade = Trade::<Global> {
      id: 77,
      fills: Vec::new(),
      marks: vec![1, 2, 3],
      tags: Vec::new(),
      raw: Bytes::copy_from_slice(&[9, 8]),
      next: None,
    };
    let value = Choice::Trade(trade);
    let bytes = write::<Marker, _>(&value, &context).unwrap();

    let loan: ChoiceRef<'_, &heap::Arena> =
      read_in::<Marker, _, _>(&bytes, &context, &arena).unwrap();
    assert_eq!(write::<Marker, _>(&loan, &context).unwrap(), bytes);

    let mut sel = ChoiceSelector::<Global>::NONE;
    sel.set_trade(TradeSelector::of(&[TradeIndex::Id])).unwrap();
    let part_loan: PartialChoiceRef<'_, &heap::Arena> =
      part_in::<UnionMarker<Choice<Global>>, _, _>(&bytes, &sel, &context, &arena).unwrap();
    let expected = project::<UnionMarker<Choice<Global>>, _>(&value, &sel, &context);
    assert_eq!(
      project::<UnionMarker<Choice<Global>>, _>(&loan, &sel, &context),
      expected
    );
    assert_eq!(
      project::<UnionMarker<Choice<Global>>, _>(&part_loan, &sel, &context),
      expected
    );

    drop(part_loan);
    drop(loan);
    assert!(arena.is_even());
  }
}

mod saved_bookmark_union {
  use super::*;
  use brina_family::{
    Url,
    bookmark::{
      Bookmark, BookmarkIndex, BookmarkRef, BookmarkSelector, PartialBookmark, PartialBookmarkRef,
    },
  };
  use brina_proto::{
    alloc::{Allocator, Global},
    error::{CompleteError, DecodeError, KeepError},
    limits::Budget,
    selector::Want,
    shape::{Complete, IntoOwnedShape, Keep, Never, OwnedShape, Selectable, Shape},
    sheer::{Body, DecodeBody, PartialBody, PartialDecodeBody},
  };
  use packvec::Utf8Bytes;

  brina_proto::message_selector! {
    tagged pub SavedSelector [] SavedIndex 1 {
      bookmark want_bookmark set_bookmark: BookmarkSelector = Bookmark 0,
    }
  }

  #[derive(Debug, PartialEq)]
  pub enum Saved<A: Allocator = Global> {
    Bookmark(Bookmark<A>),
  }

  #[derive(Debug, PartialEq)]
  pub enum PartialSaved<A: Allocator = Global> {
    Bookmark(PartialBookmark<A>),
  }

  pub enum SavedRef<'a, A: Allocator = Global>
  where
    Url: Shape<Sheer, A>,
  {
    Bookmark(BookmarkRef<'a, A>),
  }

  impl<A: Allocator + Clone> core::fmt::Debug for SavedRef<'_, A>
  where
    Url: Shape<Sheer, A>,
  {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
      let Self::Bookmark(v) = self;
      f.debug_tuple("Bookmark").field(v).finish()
    }
  }

  impl<A: Allocator + Clone> Clone for SavedRef<'_, A>
  where
    Url: Shape<Sheer, A>,
  {
    fn clone(&self) -> Self {
      let Self::Bookmark(v) = self;
      Self::Bookmark(v.clone())
    }
  }

  pub enum PartialSavedRef<'a, A: Allocator = Global>
  where
    Url: Shape<Sheer, A>,
  {
    Bookmark(PartialBookmarkRef<'a, A>),
  }

  impl<A: Allocator + Clone> core::fmt::Debug for PartialSavedRef<'_, A>
  where
    Url: Shape<Sheer, A>,
  {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
      let Self::Bookmark(v) = self;
      f.debug_tuple("Bookmark").field(v).finish()
    }
  }

  impl<A: Allocator + Clone> Clone for PartialSavedRef<'_, A>
  where
    Url: Shape<Sheer, A>,
  {
    fn clone(&self) -> Self {
      let Self::Bookmark(v) = self;
      Self::Bookmark(v.clone())
    }
  }

  impl<A: Allocator> Selectable for Saved<A> {
    type Selector = SavedSelector;
    type Null = Never;
  }

  impl<A: Allocator> OwnedShape for Saved<A> {
    type Partial = PartialSaved<A>;
    type PartialValue = PartialSaved<A>;
  }

  impl<A: Allocator + Clone> Complete<A> for Saved<A>
  where
    Url: Complete<A>,
  {
    fn into_partial(self, budget: &mut Budget<A>) -> Result<Self::Partial, CompleteError> {
      let Self::Bookmark(v) = self;
      Ok(PartialSaved::Bookmark(Complete::into_partial(v, budget)?))
    }
    fn into_partial_value(
      self,
      budget: &mut Budget<A>,
    ) -> Result<Option<Self::PartialValue>, CompleteError> {
      Complete::into_partial(self, budget).map(Some)
    }
    fn complete(partial: Self::Partial, budget: &mut Budget<A>) -> Result<Self, CompleteError> {
      let PartialSaved::Bookmark(v) = partial;
      Ok(Self::Bookmark(Complete::complete(v, budget)?))
    }
    fn complete_value(
      partial: Self::PartialValue,
      budget: &mut Budget<A>,
    ) -> Result<Self, CompleteError> {
      Self::complete(partial, budget)
    }
  }

  impl<A: Allocator> Keep<SavedSelector> for PartialSaved<A> {
    fn keep(&mut self, sel: &SavedSelector, budget: &mut Budget) -> Result<(), KeepError> {
      let Self::Bookmark(v) = self;
      match sel.want_bookmark() {
        Want::All => Ok(()),
        Want::None => v.keep(&BookmarkSelector::NONE, budget),
        Want::Part(inner) => v.keep(inner, budget),
      }
    }
  }

  impl<A: Allocator + Clone> Keep<SavedSelector> for PartialSavedRef<'_, A>
  where
    Url: Shape<Sheer, A>,
  {
    fn keep(&mut self, sel: &SavedSelector, budget: &mut Budget) -> Result<(), KeepError> {
      let Self::Bookmark(v) = self;
      match sel.want_bookmark() {
        Want::All => Ok(()),
        Want::None => v.keep(&BookmarkSelector::NONE, budget),
        Want::Part(inner) => v.keep(inner, budget),
      }
    }
  }

  macro_rules! saved_body {
    ([$($g:tt)*] $ty:ty $(where $($w:tt)*)?) => {
      impl<$($g)*> Body for $ty $(where $($w)*)? {
        fn body_len(&self, cx: &mut SizeCx<'_, Sheer>) -> usize {
          let Self::Bookmark(v) = self;
          1usize.saturating_add(v.body_len(cx))
        }
        fn encode_body(&self, out: &mut Out<'_>, cx: &mut WriteCx<'_, Sheer>) -> Result<(), EncodeError> {
          let Self::Bookmark(v) = self;
          out.varint32(1)?;
          v.encode_body(out, cx)
        }
      }
      impl<$($g)*> PartialBody<SavedSelector> for $ty $(where $($w)*)? {
        fn partial_body_len(&self, sel: &SavedSelector, cx: &mut SizeCx<'_, Sheer>) -> usize {
          let Self::Bookmark(v) = self;
          1usize.saturating_add(match sel.want_bookmark() {
            Want::All => v.body_len(cx),
            Want::None => 0,
            Want::Part(inner) => v.partial_body_len(inner, cx),
          })
        }
        fn partial_encode_body(
          &self,
          sel: &SavedSelector,
          out: &mut Out<'_>,
          cx: &mut WriteCx<'_, Sheer>,
        ) -> Result<(), EncodeError> {
          let Self::Bookmark(v) = self;
          out.varint32(1)?;
          match sel.want_bookmark() {
            Want::All => v.encode_body(out, cx),
            Want::None => Ok(()),
            Want::Part(inner) => v.partial_encode_body(inner, out, cx),
          }
        }
      }
    };
  }
  saved_body!([A: Allocator] Saved<A>);
  saved_body!([A: Allocator] PartialSaved<A>);
  saved_body!([A: Allocator + Clone] SavedRef<'_, A> where Url: Shape<Sheer, A>);
  saved_body!([A: Allocator + Clone] PartialSavedRef<'_, A> where Url: Shape<Sheer, A>);

  impl<'de, A: Allocator + Clone> DecodeBody<'de, A> for Saved<A>
  where
    Url: Shape<Sheer, A>,
  {
    fn decode_body(
      r: &mut Reader<'de>,
      cx: &mut DecodeCx<'_, Sheer, A>,
    ) -> Result<Self, DecodeError> {
      let at = r.offset();
      match r.varint32()? {
        1 => Ok(Self::Bookmark(Bookmark::decode_body(r, cx)?)),
        _ => Err(DecodeError::new(DecodeErrorKind::UnknownMember, at)),
      }
    }
  }

  impl<'de, A: Allocator + Clone> PartialDecodeBody<'de, SavedSelector, A> for PartialSaved<A>
  where
    Url: Shape<Sheer, A>,
  {
    fn partial_decode_body(
      r: &mut Reader<'de>,
      sel: &SavedSelector,
      cx: &mut DecodeCx<'_, Sheer, A>,
    ) -> Result<Self, DecodeError> {
      let at = r.offset();
      match r.varint32()? {
        1 => Ok(Self::Bookmark(match sel.want_bookmark() {
          Want::All => PartialBookmark::partial_decode_body(r, &BookmarkSelector::ALL, cx)?,
          Want::None => PartialBookmark::partial_decode_body(r, &BookmarkSelector::NONE, cx)?,
          Want::Part(inner) => PartialBookmark::partial_decode_body(r, inner, cx)?,
        })),
        _ => Err(DecodeError::new(DecodeErrorKind::UnknownMember, at)),
      }
    }
  }

  impl<'de, A: Allocator + Clone + 'de> DecodeBody<'de, A> for SavedRef<'de, A>
  where
    Url: Shape<Sheer, A>,
  {
    fn decode_body(
      r: &mut Reader<'de>,
      cx: &mut DecodeCx<'_, Sheer, A>,
    ) -> Result<Self, DecodeError> {
      let at = r.offset();
      match r.varint32()? {
        1 => Ok(Self::Bookmark(BookmarkRef::decode_body(r, cx)?)),
        _ => Err(DecodeError::new(DecodeErrorKind::UnknownMember, at)),
      }
    }
  }

  impl<'de, A: Allocator + Clone + 'de> PartialDecodeBody<'de, SavedSelector, A>
    for PartialSavedRef<'de, A>
  where
    Url: Shape<Sheer, A>,
  {
    fn partial_decode_body(
      r: &mut Reader<'de>,
      sel: &SavedSelector,
      cx: &mut DecodeCx<'_, Sheer, A>,
    ) -> Result<Self, DecodeError> {
      let at = r.offset();
      match r.varint32()? {
        1 => Ok(Self::Bookmark(match sel.want_bookmark() {
          Want::All => PartialBookmarkRef::partial_decode_body(r, &BookmarkSelector::ALL, cx)?,
          Want::None => PartialBookmarkRef::partial_decode_body(r, &BookmarkSelector::NONE, cx)?,
          Want::Part(inner) => PartialBookmarkRef::partial_decode_body(r, inner, cx)?,
        })),
        _ => Err(DecodeError::new(DecodeErrorKind::UnknownMember, at)),
      }
    }
  }

  impl<A: Allocator + Clone> IntoOwnedShape<Sheer, Saved<A>, A> for SavedRef<'_, A>
  where
    Url: Shape<Sheer, A>,
  {
    fn to_owned_shape(&self, cx: &mut DecodeCx<'_, Sheer, A>) -> Result<Saved<A>, DecodeError> {
      let Self::Bookmark(v) = self;
      Ok(Saved::Bookmark(v.to_owned_shape(cx)?))
    }
  }

  impl<A: Allocator + Clone> IntoOwnedShape<Sheer, PartialSaved<A>, A> for PartialSavedRef<'_, A>
  where
    Url: Shape<Sheer, A>,
  {
    fn to_owned_shape(
      &self,
      cx: &mut DecodeCx<'_, Sheer, A>,
    ) -> Result<PartialSaved<A>, DecodeError> {
      let Self::Bookmark(v) = self;
      Ok(PartialSaved::Bookmark(v.to_owned_shape(cx)?))
    }
  }

  brina_proto::sheer_codec! {
    numbered message [A: Allocator + Clone,] Saved<A> as [B: Allocator + Clone,] Saved<B>, UnionMarker;
    numbered shapes [A: Allocator + Clone,] borrowed [A: Allocator + Clone + 'a,] in A: 'a
      Saved<A> = PartialSaved<A>, SavedRef<'a, A>, PartialSavedRef<'a, A>
      as [B: Allocator + Clone,] Saved<B>, UnionMarker where [Url: Shape<Sheer, A>];
  }

  fn round_trip_in<A: Allocator + Clone>(
    bytes: &[u8],
    sel: &SavedSelector,
    cx: &Context,
    alloc: A,
  ) -> (Vec<u8>, Vec<u8>)
  where
    Url: Shape<Sheer, A>,
  {
    type Marker = UnionMarker<Saved<Global>>;
    let whole: Saved<A> = read_in::<Marker, _, _>(bytes, cx, alloc.clone()).unwrap();
    let loan: SavedRef<'_, A> = read_in::<Marker, _, _>(bytes, cx, alloc.clone()).unwrap();
    let part: PartialSaved<A> = part_in::<Marker, _, _>(bytes, sel, cx, alloc.clone()).unwrap();
    let part_loan: PartialSavedRef<'_, A> = part_in::<Marker, _, _>(bytes, sel, cx, alloc).unwrap();
    let whole_bytes = write::<Marker, _>(&whole, cx).unwrap();
    assert_eq!(write::<Marker, _>(&loan, cx).unwrap(), whole_bytes);
    let projected = project::<Marker, _>(&whole, sel, cx);
    assert_eq!(project::<Marker, _>(&loan, sel, cx), projected);
    assert_eq!(write::<Marker, _>(&part, cx).unwrap(), projected);
    assert_eq!(write::<Marker, _>(&part_loan, cx).unwrap(), projected);
    (whole_bytes, projected)
  }

  #[test]
  fn union_over_bookmark_with_where_clause_for_caller_allocator() {
    let cx = Context::default();
    let saved = Saved::Bookmark(Bookmark {
      id: 9,
      label: Utf8Bytes::copy_from_str("home"),
      url: Url::new("https://example.invalid"),
      tags: vec![Utf8Bytes::copy_from_str("a")],
    });
    let bytes = write::<UnionMarker<Saved<Global>>, _>(&saved, &cx).unwrap();
    let mut sel = SavedSelector::NONE;
    sel
      .set_bookmark(BookmarkSelector::of(&[
        BookmarkIndex::Id,
        BookmarkIndex::Label,
      ]))
      .unwrap();
    let (whole_bytes, projected) = round_trip_in(&bytes, &sel, &cx, Global);
    assert_eq!(whole_bytes, bytes);
    assert_eq!(
      projected,
      project::<UnionMarker<Saved<Global>>, _>(&saved, &sel, &cx)
    );
  }
}

#[deny(single_use_lifetimes)]
mod single_shape_and_mixed_macro_lines {
  use super::*;
  use brina_proto::{
    alloc::Allocator,
    error::DecodeError,
    selector::Want,
    shape::{Never, Selectable},
    sheer::{Body, DecodeBody, PartialBody, PartialDecodeBody, SingleOf},
  };

  brina_proto::message_selector! {
    tagged pub LoanSelector [] LoanIndex 1 {
      text want_text set_text: () = Text 0,
    }
  }

  #[derive(Debug, PartialEq)]
  pub enum Loan<'a> {
    Text(Option<&'a str>),
  }

  impl Selectable for Loan<'_> {
    type Selector = LoanSelector;
    type Null = Never;
  }

  impl Body for Loan<'_> {
    fn body_len(&self, cx: &mut SizeCx<'_, Sheer>) -> usize {
      let Self::Text(text) = self;
      1usize.saturating_add(match text {
        Some(s) => brina_proto::codec::Encode::<Sheer, SingleOf<&str>>::encoded_len(s, cx),
        None => 0,
      })
    }
    fn encode_body(
      &self,
      out: &mut Out<'_>,
      cx: &mut WriteCx<'_, Sheer>,
    ) -> Result<(), EncodeError> {
      let Self::Text(text) = self;
      out.varint32(1)?;
      match text {
        Some(s) => brina_proto::codec::Encode::<Sheer, SingleOf<&str>>::encode(s, out, cx),
        None => Ok(()),
      }
    }
  }

  impl PartialBody<LoanSelector> for Loan<'_> {
    fn partial_body_len(&self, sel: &LoanSelector, cx: &mut SizeCx<'_, Sheer>) -> usize {
      match sel.want_text() {
        Want::None => 1,
        Want::All | Want::Part(()) => self.body_len(cx),
      }
    }
    fn partial_encode_body(
      &self,
      sel: &LoanSelector,
      out: &mut Out<'_>,
      cx: &mut WriteCx<'_, Sheer>,
    ) -> Result<(), EncodeError> {
      match sel.want_text() {
        Want::None => out.varint32(1),
        Want::All | Want::Part(()) => self.encode_body(out, cx),
      }
    }
  }

  impl<'de: 'a, 'a, A> DecodeBody<'de, A> for Loan<'a> {
    fn decode_body(
      r: &mut Reader<'de>,
      cx: &mut DecodeCx<'_, Sheer, A>,
    ) -> Result<Self, DecodeError> {
      let at = r.offset();
      match r.varint32()? {
        1 => Ok(Self::Text(Some(brina_proto::codec::Decode::<
          Sheer,
          SingleOf<&'a str>,
          A,
        >::decode(r, cx)?))),
        _ => Err(DecodeError::new(DecodeErrorKind::UnknownMember, at)),
      }
    }
  }

  impl<'de: 'a, 'a, A> PartialDecodeBody<'de, LoanSelector, A> for Loan<'a> {
    fn partial_decode_body(
      r: &mut Reader<'de>,
      sel: &LoanSelector,
      cx: &mut DecodeCx<'_, Sheer, A>,
    ) -> Result<Self, DecodeError> {
      let at = r.offset();
      match r.varint32()? {
        1 => match sel.want_text() {
          Want::None => {
            let _: &'de str =
              brina_proto::codec::Decode::<Sheer, SingleOf<&'de str>, A>::decode(r, cx)?;
            Ok(Self::Text(None))
          }
          Want::All | Want::Part(()) => Ok(Self::Text(Some(brina_proto::codec::Decode::<
            Sheer,
            SingleOf<&'a str>,
            A,
          >::decode(r, cx)?))),
        },
        _ => Err(DecodeError::new(DecodeErrorKind::UnknownMember, at)),
      }
    }
  }

  pub struct Wrap;

  impl Selectable for Wrap {
    type Selector = ();
    type Null = Never;
  }

  impl brina_proto::shape::Message for Wrap {
    type Index = LoanIndex;
    const NAME: &'static str = "Wrap";
    const TAGS: &'static [u32] = &[];
    fn selects(_: &Self::Selector, _: Self::Index) -> bool {
      false
    }
  }

  impl Body for Wrap {
    fn body_len(&self, _: &mut SizeCx<'_, Sheer>) -> usize {
      0
    }
    fn encode_body(&self, _: &mut Out<'_>, _: &mut WriteCx<'_, Sheer>) -> Result<(), EncodeError> {
      Ok(())
    }
  }

  impl PartialBody<()> for Wrap {
    fn partial_body_len(&self, _: &(), _: &mut SizeCx<'_, Sheer>) -> usize {
      0
    }
    fn partial_encode_body(
      &self,
      _: &(),
      _: &mut Out<'_>,
      _: &mut WriteCx<'_, Sheer>,
    ) -> Result<(), EncodeError> {
      Ok(())
    }
  }

  // Ordinary `message` line stands behind `numbered` lines, and `Loan<'a>` gets `Encode`,
  // `Decode`, and `PartialDecode` without `single_use_lifetimes` warnings.
  brina_proto::sheer_codec! {
    numbered message ['a] Loan<'a> as [] Loan<'a>, UnionMarker;
    numbered read ['de: 'a, 'a] 'de Loan<'a> as Loan<'a>, UnionMarker;
    numbered read_part ['de: 'a, 'a] 'de Loan<'a> as Loan<'a>, UnionMarker;
    message [] Wrap;
  }

  // Also test `for [..] where [..]` on `numbered read` and `numbered read_part`.
  pub struct AnyAllocLoan<'a>(&'a str);
  impl Selectable for AnyAllocLoan<'_> {
    type Selector = ();
    type Null = Never;
  }
  impl<'de: 'a, 'a, A: Allocator> DecodeBody<'de, A> for AnyAllocLoan<'a> {
    fn decode_body(
      r: &mut Reader<'de>,
      cx: &mut DecodeCx<'_, Sheer, A>,
    ) -> Result<Self, DecodeError> {
      let at = r.offset();
      match r.varint32()? {
        1 => Ok(Self(brina_proto::codec::Decode::<
          Sheer,
          SingleOf<&'a str>,
          A,
        >::decode(r, cx)?)),
        _ => Err(DecodeError::new(DecodeErrorKind::UnknownMember, at)),
      }
    }
  }
  impl<'de: 'a, 'a, A: Allocator> PartialDecodeBody<'de, (), A> for AnyAllocLoan<'a> {
    fn partial_decode_body(
      r: &mut Reader<'de>,
      _: &(),
      cx: &mut DecodeCx<'_, Sheer, A>,
    ) -> Result<Self, DecodeError> {
      Self::decode_body(r, cx)
    }
  }
  brina_proto::sheer_codec! {
    numbered read ['de: 'a, 'a,] for [A] where [A: Allocator] in A: 'de AnyAllocLoan<'a> as AnyAllocLoan<'a>, UnionMarker;
    numbered read_part ['de: 'a, 'a,] for [A] where [A: Allocator] in A: 'de AnyAllocLoan<'a> as AnyAllocLoan<'a>, UnionMarker;
  }

  #[test]
  fn borrowing_single_shape_union_and_trailing_message_line() {
    let cx = Context::default();
    let value = Loan::Text(Some("hello"));
    let bytes = write::<UnionMarker<Loan<'_>>, _>(&value, &cx).unwrap();
    let whole: Loan<'_> = read::<UnionMarker<Loan<'_>>, _>(&bytes, &cx).unwrap();
    assert_eq!(whole, Loan::Text(Some("hello")));

    let all: Loan<'_> = part::<UnionMarker<Loan<'_>>, _>(&bytes, &LoanSelector::ALL, &cx).unwrap();
    assert_eq!(all, Loan::Text(Some("hello")));

    let none: Loan<'_> =
      part::<UnionMarker<Loan<'_>>, _>(&bytes, &LoanSelector::NONE, &cx).unwrap();
    assert_eq!(none, Loan::Text(None));
    assert_eq!(
      project::<UnionMarker<Loan<'_>>, _>(&value, &LoanSelector::NONE, &cx),
      [1, 1]
    );

    let arena = heap::Arena::new();
    let arena_loan: AnyAllocLoan<'_> =
      read_in::<UnionMarker<AnyAllocLoan<'_>>, _, _>(&bytes, &cx, &arena).unwrap();
    assert_eq!(arena_loan.0, "hello");
    let arena_part: AnyAllocLoan<'_> =
      part_in::<UnionMarker<AnyAllocLoan<'_>>, _, _>(&bytes, &(), &cx, &arena).unwrap();
    assert_eq!(arena_part.0, "hello");
    assert!(arena.is_even());

    assert_eq!(
      write::<brina_proto::marker::ObjectMarker<Wrap>, _>(&Wrap, &cx).unwrap(),
      [0]
    );
  }
}

mod open_media_with_url_plain_shapes_where {
  use super::*;
  use brina_family::Url;
  use brina_proto::{
    alloc::{Allocator, Global},
    codec::{Decode, Encode},
    error::{CompleteError, DecodeError, Incomplete, KeepError},
    limits::Budget,
    selector::Want,
    shape::{Complete, IntoOwnedShape, Keep, Never, OwnedShape, Selectable, Shape},
    sheer::{Body, DecodeBody, PartialBody, PartialDecodeBody, SingleOf},
  };

  brina_proto::message_selector! {
    tagged inside pub LinkSelector [] LinkIndex 1 {
      url want_url set_url: () = Url 0,
    }
  }

  #[derive(Debug, Clone, PartialEq, Eq)]
  pub struct Link {
    pub url: Url,
  }

  #[derive(Debug, Clone, PartialEq, Eq)]
  pub struct PartialLink {
    pub url: Option<Url>,
  }

  #[derive(Debug, Clone, Copy, PartialEq, Eq)]
  pub struct LinkRef<'a> {
    pub url: &'a str,
  }

  #[derive(Debug, Clone, Copy, PartialEq, Eq)]
  pub struct PartialLinkRef<'a> {
    pub url: Option<&'a str>,
  }

  #[derive(Debug)]
  pub enum Media<A: Allocator = Global> {
    Link(Link),
    Unknown(u32, Bytes<A>),
  }

  impl<A: Allocator> PartialEq for Media<A> {
    fn eq(&self, other: &Self) -> bool {
      match (self, other) {
        (Self::Link(a), Self::Link(b)) => a == b,
        (Self::Unknown(a, x), Self::Unknown(b, y)) => a == b && x == y,
        _ => false,
      }
    }
  }

  #[derive(Debug)]
  pub enum PartialMedia<A: Allocator = Global> {
    Link(PartialLink),
    Unknown(u32, Option<Bytes<A>>),
  }

  impl<A: Allocator> PartialEq for PartialMedia<A> {
    fn eq(&self, other: &Self) -> bool {
      match (self, other) {
        (Self::Link(a), Self::Link(b)) => a == b,
        (Self::Unknown(a, x), Self::Unknown(b, y)) => a == b && x == y,
        _ => false,
      }
    }
  }

  #[derive(Debug, Clone, Copy, PartialEq, Eq)]
  pub enum MediaRef<'a> {
    Link(LinkRef<'a>),
    Unknown(u32, &'a [u8]),
  }

  #[derive(Debug, Clone, Copy, PartialEq, Eq)]
  pub enum PartialMediaRef<'a> {
    Link(PartialLinkRef<'a>),
    Unknown(u32, &'a [u8]),
  }

  impl<A: Allocator> Selectable for Media<A> {
    type Selector = LinkSelector;
    type Null = Never;
  }

  impl<A: Allocator> OwnedShape for Media<A> {
    type Partial = PartialMedia<A>;
    type PartialValue = PartialMedia<A>;
  }

  impl<A: Allocator + Clone> Complete<A> for Media<A> {
    fn into_partial(self, _: &mut Budget<A>) -> Result<Self::Partial, CompleteError> {
      Ok(match self {
        Self::Link(l) => PartialMedia::Link(PartialLink { url: Some(l.url) }),
        Self::Unknown(n, b) => PartialMedia::Unknown(n, Some(b)),
      })
    }
    fn into_partial_value(
      self,
      budget: &mut Budget<A>,
    ) -> Result<Option<Self::PartialValue>, CompleteError> {
      Complete::into_partial(self, budget).map(Some)
    }
    fn complete(part: Self::Partial, _: &mut Budget<A>) -> Result<Self, CompleteError> {
      Ok(match part {
        PartialMedia::Link(l) => Self::Link(Link {
          url: l.url.ok_or(Incomplete::new("Link.url"))?,
        }),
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

  impl<A: Allocator> Keep<LinkSelector> for PartialMedia<A> {
    fn keep(&mut self, sel: &LinkSelector, _: &mut Budget) -> Result<(), KeepError> {
      if let Self::Link(l) = self
        && matches!(sel.want_url(), Want::None)
      {
        l.url = None;
      }
      Ok(())
    }
  }

  impl Keep<LinkSelector> for PartialMediaRef<'_> {
    fn keep(&mut self, sel: &LinkSelector, _: &mut Budget) -> Result<(), KeepError> {
      if let Self::Link(l) = self
        && matches!(sel.want_url(), Want::None)
      {
        l.url = None;
      }
      Ok(())
    }
  }

  fn valid_unknown(id: u32) -> Result<(), EncodeError> {
    if id == 0 || id == 1 {
      Err(EncodeError::InvalidMember)
    } else {
      Ok(())
    }
  }

  fn varint_len(mut n: u32) -> usize {
    let mut len = 1;
    while n >= 128 {
      n >>= 7;
      len += 1;
    }
    len
  }

  impl<A: Allocator> Body for Media<A> {
    fn body_len(&self, cx: &mut SizeCx<'_, Sheer>) -> usize {
      match self {
        Self::Link(l) => {
          1usize.saturating_add(Encode::<Sheer, SingleOf<Url>>::encoded_len(&l.url, cx))
        }
        Self::Unknown(n, b) => {
          varint_len(*n).saturating_add(if cx.projects() { 0 } else { b.len() })
        }
      }
    }
    fn encode_body(
      &self,
      out: &mut Out<'_>,
      cx: &mut WriteCx<'_, Sheer>,
    ) -> Result<(), EncodeError> {
      match self {
        Self::Link(l) => {
          out.varint32(1)?;
          Encode::<Sheer, SingleOf<Url>>::encode(&l.url, out, cx)
        }
        Self::Unknown(n, b) => {
          valid_unknown(*n)?;
          out.varint32(*n)?;
          if cx.projects() { Ok(()) } else { out.put(b) }
        }
      }
    }
  }

  impl<A: Allocator> PartialBody<LinkSelector> for Media<A> {
    fn partial_body_len(&self, sel: &LinkSelector, cx: &mut SizeCx<'_, Sheer>) -> usize {
      match self {
        Self::Link(l) => 1usize.saturating_add(match sel.want_url() {
          Want::None => 0,
          Want::All | Want::Part(()) => Encode::<Sheer, SingleOf<Url>>::encoded_len(&l.url, cx),
        }),
        Self::Unknown(n, _) => varint_len(*n),
      }
    }
    fn partial_encode_body(
      &self,
      sel: &LinkSelector,
      out: &mut Out<'_>,
      cx: &mut WriteCx<'_, Sheer>,
    ) -> Result<(), EncodeError> {
      match self {
        Self::Link(l) => {
          out.varint32(1)?;
          match sel.want_url() {
            Want::None => Ok(()),
            Want::All | Want::Part(()) => Encode::<Sheer, SingleOf<Url>>::encode(&l.url, out, cx),
          }
        }
        Self::Unknown(n, _) => {
          valid_unknown(*n)?;
          out.varint32(*n)
        }
      }
    }
  }

  impl<A: Allocator> Body for PartialMedia<A> {
    fn body_len(&self, cx: &mut SizeCx<'_, Sheer>) -> usize {
      self.partial_body_len(&LinkSelector::ALL, cx)
    }
    fn encode_body(
      &self,
      out: &mut Out<'_>,
      cx: &mut WriteCx<'_, Sheer>,
    ) -> Result<(), EncodeError> {
      self.partial_encode_body(&LinkSelector::ALL, out, cx)
    }
  }

  impl<A: Allocator> PartialBody<LinkSelector> for PartialMedia<A> {
    fn partial_body_len(&self, sel: &LinkSelector, cx: &mut SizeCx<'_, Sheer>) -> usize {
      match self {
        Self::Link(l) => 1usize.saturating_add(match (sel.want_url(), &l.url) {
          (Want::All | Want::Part(()), Some(u)) => {
            Encode::<Sheer, SingleOf<Url>>::encoded_len(u, cx)
          }
          _ => 0,
        }),
        Self::Unknown(n, _) => varint_len(*n),
      }
    }
    fn partial_encode_body(
      &self,
      sel: &LinkSelector,
      out: &mut Out<'_>,
      cx: &mut WriteCx<'_, Sheer>,
    ) -> Result<(), EncodeError> {
      match self {
        Self::Link(l) => {
          out.varint32(1)?;
          match (sel.want_url(), &l.url) {
            (Want::All | Want::Part(()), Some(u)) => {
              Encode::<Sheer, SingleOf<Url>>::encode(u, out, cx)
            }
            _ => Ok(()),
          }
        }
        Self::Unknown(n, _) => {
          valid_unknown(*n)?;
          out.varint32(*n)
        }
      }
    }
  }

  impl Body for MediaRef<'_> {
    fn body_len(&self, cx: &mut SizeCx<'_, Sheer>) -> usize {
      match self {
        Self::Link(l) => {
          1usize.saturating_add(Encode::<Sheer, SingleOf<&str>>::encoded_len(&l.url, cx))
        }
        Self::Unknown(n, b) => {
          varint_len(*n).saturating_add(if cx.projects() { 0 } else { b.len() })
        }
      }
    }
    fn encode_body(
      &self,
      out: &mut Out<'_>,
      cx: &mut WriteCx<'_, Sheer>,
    ) -> Result<(), EncodeError> {
      match self {
        Self::Link(l) => {
          out.varint32(1)?;
          Encode::<Sheer, SingleOf<&str>>::encode(&l.url, out, cx)
        }
        Self::Unknown(n, b) => {
          valid_unknown(*n)?;
          out.varint32(*n)?;
          if cx.projects() { Ok(()) } else { out.put(b) }
        }
      }
    }
  }

  impl PartialBody<LinkSelector> for MediaRef<'_> {
    fn partial_body_len(&self, sel: &LinkSelector, cx: &mut SizeCx<'_, Sheer>) -> usize {
      match self {
        Self::Link(l) => 1usize.saturating_add(match sel.want_url() {
          Want::None => 0,
          Want::All | Want::Part(()) => Encode::<Sheer, SingleOf<&str>>::encoded_len(&l.url, cx),
        }),
        Self::Unknown(n, _) => varint_len(*n),
      }
    }
    fn partial_encode_body(
      &self,
      sel: &LinkSelector,
      out: &mut Out<'_>,
      cx: &mut WriteCx<'_, Sheer>,
    ) -> Result<(), EncodeError> {
      match self {
        Self::Link(l) => {
          out.varint32(1)?;
          match sel.want_url() {
            Want::None => Ok(()),
            Want::All | Want::Part(()) => Encode::<Sheer, SingleOf<&str>>::encode(&l.url, out, cx),
          }
        }
        Self::Unknown(n, _) => {
          valid_unknown(*n)?;
          out.varint32(*n)
        }
      }
    }
  }

  impl Body for PartialMediaRef<'_> {
    fn body_len(&self, cx: &mut SizeCx<'_, Sheer>) -> usize {
      self.partial_body_len(&LinkSelector::ALL, cx)
    }
    fn encode_body(
      &self,
      out: &mut Out<'_>,
      cx: &mut WriteCx<'_, Sheer>,
    ) -> Result<(), EncodeError> {
      self.partial_encode_body(&LinkSelector::ALL, out, cx)
    }
  }

  impl PartialBody<LinkSelector> for PartialMediaRef<'_> {
    fn partial_body_len(&self, sel: &LinkSelector, cx: &mut SizeCx<'_, Sheer>) -> usize {
      match self {
        Self::Link(l) => 1usize.saturating_add(match (sel.want_url(), l.url) {
          (Want::All | Want::Part(()), Some(u)) => {
            Encode::<Sheer, SingleOf<&str>>::encoded_len(&u, cx)
          }
          _ => 0,
        }),
        Self::Unknown(n, _) => varint_len(*n),
      }
    }
    fn partial_encode_body(
      &self,
      sel: &LinkSelector,
      out: &mut Out<'_>,
      cx: &mut WriteCx<'_, Sheer>,
    ) -> Result<(), EncodeError> {
      match self {
        Self::Link(l) => {
          out.varint32(1)?;
          match (sel.want_url(), l.url) {
            (Want::All | Want::Part(()), Some(u)) => {
              Encode::<Sheer, SingleOf<&str>>::encode(&u, out, cx)
            }
            _ => Ok(()),
          }
        }
        Self::Unknown(n, _) => {
          valid_unknown(*n)?;
          out.varint32(*n)
        }
      }
    }
  }

  impl<'de, A: Allocator + Clone> DecodeBody<'de, A> for Media<A>
  where
    Url: Shape<Sheer, A>,
  {
    fn decode_body(
      r: &mut Reader<'de>,
      cx: &mut DecodeCx<'_, Sheer, A>,
    ) -> Result<Self, DecodeError> {
      let at = r.offset();
      match r.varint32()? {
        0 => Err(DecodeError::new(DecodeErrorKind::InvalidTag, at)),
        1 => Ok(Self::Link(Link {
          url: Decode::<Sheer, SingleOf<Url>, A>::decode(r, cx)?,
        })),
        n => {
          let at = r.offset();
          let raw = r.take(r.rest().len())?;
          let body: Bytes<A> = IntoOwnedShape::to_owned_shape(&raw, cx)
            .map_err(|e: DecodeError| DecodeError::new(e.kind(), at))?;
          Ok(Self::Unknown(n, body))
        }
      }
    }
  }

  impl<'de, A: Allocator + Clone> PartialDecodeBody<'de, LinkSelector, A> for PartialMedia<A>
  where
    Url: Shape<Sheer, A>,
  {
    fn partial_decode_body(
      r: &mut Reader<'de>,
      sel: &LinkSelector,
      cx: &mut DecodeCx<'_, Sheer, A>,
    ) -> Result<Self, DecodeError> {
      let at = r.offset();
      match r.varint32()? {
        0 => Err(DecodeError::new(DecodeErrorKind::InvalidTag, at)),
        1 => {
          let url = match sel.want_url() {
            Want::None => {
              let _: &str = Decode::<Sheer, SingleOf<&str>, A>::decode(r, cx)?;
              None
            }
            Want::All | Want::Part(()) => Some(Decode::<Sheer, SingleOf<Url>, A>::decode(r, cx)?),
          };
          Ok(Self::Link(PartialLink { url }))
        }
        n => {
          let raw = r.take(r.rest().len())?;
          let body = if cx
            .context()
            .flags()
            .contains(brina_proto::sheer::Flags::CAPTURE_UNSELECTED)
          {
            Some(IntoOwnedShape::to_owned_shape(&raw, cx)?)
          } else {
            None
          };
          Ok(Self::Unknown(n, body))
        }
      }
    }
  }

  impl<'de, A: Allocator + Clone> DecodeBody<'de, A> for MediaRef<'de>
  where
    Url: Shape<Sheer, A>,
  {
    fn decode_body(
      r: &mut Reader<'de>,
      cx: &mut DecodeCx<'_, Sheer, A>,
    ) -> Result<Self, DecodeError> {
      let at = r.offset();
      match r.varint32()? {
        0 => Err(DecodeError::new(DecodeErrorKind::InvalidTag, at)),
        1 => Ok(Self::Link(LinkRef {
          url: Decode::<Sheer, SingleOf<&'de str>, A>::decode(r, cx)?,
        })),
        n => Ok(Self::Unknown(n, r.take(r.rest().len())?)),
      }
    }
  }

  impl<'de, A: Allocator + Clone> PartialDecodeBody<'de, LinkSelector, A> for PartialMediaRef<'de>
  where
    Url: Shape<Sheer, A>,
  {
    fn partial_decode_body(
      r: &mut Reader<'de>,
      sel: &LinkSelector,
      cx: &mut DecodeCx<'_, Sheer, A>,
    ) -> Result<Self, DecodeError> {
      let at = r.offset();
      match r.varint32()? {
        0 => Err(DecodeError::new(DecodeErrorKind::InvalidTag, at)),
        1 => {
          let url = match sel.want_url() {
            Want::None => {
              let _: &str = Decode::<Sheer, SingleOf<&str>, A>::decode(r, cx)?;
              None
            }
            Want::All | Want::Part(()) => {
              Some(Decode::<Sheer, SingleOf<&'de str>, A>::decode(r, cx)?)
            }
          };
          Ok(Self::Link(PartialLinkRef { url }))
        }
        n => Ok(Self::Unknown(n, r.take(r.rest().len())?)),
      }
    }
  }

  impl<A: Allocator + Clone> IntoOwnedShape<Sheer, Media<A>, A> for MediaRef<'_> {
    fn to_owned_shape(&self, cx: &mut DecodeCx<'_, Sheer, A>) -> Result<Media<A>, DecodeError> {
      Ok(match self {
        Self::Link(l) => Media::Link(Link {
          url: Url::new(l.url),
        }),
        Self::Unknown(n, b) => Media::Unknown(*n, IntoOwnedShape::to_owned_shape(b, cx)?),
      })
    }
  }

  impl<A: Allocator + Clone> IntoOwnedShape<Sheer, PartialMedia<A>, A> for PartialMediaRef<'_> {
    fn to_owned_shape(
      &self,
      cx: &mut DecodeCx<'_, Sheer, A>,
    ) -> Result<PartialMedia<A>, DecodeError> {
      Ok(match self {
        Self::Link(l) => PartialMedia::Link(PartialLink {
          url: l.url.map(Url::new),
        }),
        Self::Unknown(n, b) => PartialMedia::Unknown(
          *n,
          if cx
            .context()
            .flags()
            .contains(brina_proto::sheer::Flags::CAPTURE_UNSELECTED)
          {
            Some(IntoOwnedShape::to_owned_shape(b, cx)?)
          } else {
            None
          },
        ),
      })
    }
  }

  brina_proto::sheer_codec! {
    numbered message [A: Allocator + Clone,] Media<A> as [B: Allocator + Clone,] Media<B>, UnionMarker;
    numbered shapes [A: Allocator + Clone,] in A: 'a
      Media<A> = PartialMedia<A>, MediaRef<'a>, PartialMediaRef<'a>
      as [B: Allocator + Clone,] Media<B>, UnionMarker where [Url: Shape<Sheer, A>];
  }

  #[test]
  fn open_union_with_url_plain_numbered_shapes_where_clause() {
    type Marker = UnionMarker<Media<Global>>;
    let cx = Context::default();
    let known: Media<Global> = Media::Link(Link {
      url: Url::new("https://example.invalid/item"),
    });
    let bytes = write::<Marker, _>(&known, &cx).unwrap();
    let decoded: Media<Global> = read::<Marker, _>(&bytes, &cx).unwrap();
    assert_eq!(decoded, known);
    let loan: MediaRef<'_> = read::<Marker, _>(&bytes, &cx).unwrap();
    assert_eq!(write::<Marker, _>(&loan, &cx).unwrap(), bytes);
    let part_loan: PartialMediaRef<'_> =
      part::<Marker, _>(&bytes, &LinkSelector::ALL, &cx).unwrap();
    assert_eq!(write::<Marker, _>(&part_loan, &cx).unwrap(), bytes);
    assert_eq!(
      project::<Marker, _>(&loan, &LinkSelector::NONE, &cx),
      [1, 1]
    );
    let unknown: Media<Global> = read::<Marker, _>(&[3, 7, 8, 1], &cx).unwrap();
    assert_eq!(write::<Marker, _>(&unknown, &cx).unwrap(), [3, 7, 8, 1]);
    let unknown_ref: MediaRef<'_> = read::<Marker, _>(&[3, 7, 8, 1], &cx).unwrap();
    assert_eq!(write::<Marker, _>(&unknown_ref, &cx).unwrap(), [3, 7, 8, 1]);
    assert_eq!(
      project::<Marker, _>(&unknown_ref, &LinkSelector::ALL, &cx),
      [1, 7]
    );
  }
}
