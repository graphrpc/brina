//! Differential tests comparing `swan-proto` and `swan-family` against an independent clean-room
//! reference model of the sheer wire format (encoder, decoder, projection, selectors, and refusal
//! agreement) using deterministic fixed seeds.

mod sheer_common;

use sheer_common::{
  bridge::{
    map_swan_error, model_decode_family, model_encode_family, to_swan_context,
    verify_roundtrip_and_projection, verify_selector_agreement, verify_wire_agreement,
  },
  model::{
    DecodeOpts, EncodeOpts, FieldVal, InterfaceBody, ModelErrorKind, ModelMsg, ModelPolicy,
    ModelSel, ModelVal, ScalarVal, UnionBody, decode_sel,
  },
  schemas::{FamilyKind, FamilySchemas, NODE_ALPHA_ID},
  synth::{Rng, gen_family_val, gen_sel, mutate_selector, mutate_wire},
};
use swan_family::{
  closed_media::ClosedMedia,
  comment::CommentSelector,
  media::MediaSelector,
  node::NodeDispatch,
  node_selector::NodeSelector,
  orders_args::OrdersArgs,
  page::{Page, PageSelector},
  patch::Patch,
  sample::Sample,
  scalars::Scalars,
  thread::ThreadSelector,
  user::{User, UserSelector},
};
use swan_proto::{
  error::DecodeErrorKind,
  sheer::{Context, decode, selector},
};

#[test]
fn worked_examples_match_model_and_swan() {
  let schemas = FamilySchemas::build();
  let cx = Context::default();

  // User { id: 300, name: "Ada", nick: null, admin: true }
  let mut user = ModelMsg::new();
  user.insert(1, FieldVal::Value(ModelVal::Scalar(ScalarVal::U32(300))));
  user.insert(
    2,
    FieldVal::Value(ModelVal::Scalar(ScalarVal::String("Ada".into()))),
  );
  user.insert(3, FieldVal::Absent);
  user.insert(4, FieldVal::Value(ModelVal::Scalar(ScalarVal::Bool(true))));
  let expected_user: &[u8] = &[0x08, 0xac, 0x02, 0x12, 0x03, b'A', b'd', b'a', 0x20, 0x01];
  let user_val = ModelVal::Message(user);
  assert_eq!(
    model_encode_family(&schemas, FamilyKind::User, &user_val, EncodeOpts::default()),
    expected_user
  );
  verify_roundtrip_and_projection(&schemas, FamilyKind::User, &user_val, &ModelSel::All);

  // OrdersArgs defaults and explicit Null record
  let mut args = ModelMsg::new();
  args.insert(1, FieldVal::Value(ModelVal::Scalar(ScalarVal::I32(10))));
  args.insert(2, FieldVal::Null);
  let args_val = ModelVal::Message(args);
  let expected_args: &[u8] = &[0x08, 0x14, 0x17, 0x01, 0x00];
  assert_eq!(
    model_encode_family(
      &schemas,
      FamilyKind::OrdersArgs,
      &args_val,
      EncodeOpts::default()
    ),
    expected_args
  );
  verify_roundtrip_and_projection(&schemas, FamilyKind::OrdersArgs, &args_val, &ModelSel::All);

  // Empty body for OrdersArgs yields { first: 10, size: Some(20) } on both sides.
  let empty_model =
    model_decode_family(&schemas, FamilyKind::OrdersArgs, &[], DecodeOpts::default()).unwrap();
  let empty_swan: OrdersArgs = decode(&[], &cx).unwrap();
  assert_eq!(empty_swan.first, 10);
  assert_eq!(empty_swan.size, Some(20));
  assert_eq!(
    model_encode_family(
      &schemas,
      FamilyKind::OrdersArgs,
      &empty_model,
      EncodeOpts::default()
    ),
    swan_proto::sheer::to_vec(&empty_swan, &cx).unwrap()
  );

  // Patch cleared list (`3f 01 00`) and `[null]` stream (`3f 02 00`)
  let cleared_patch: &[u8] = &[0x3f, 0x01, 0x00];
  verify_wire_agreement(
    &schemas,
    FamilyKind::Patch,
    cleared_patch,
    &ModelSel::All,
    DecodeOpts::default(),
  );
  let null_elem_patch: &[u8] = &[0x3f, 0x02, 0x00];
  verify_wire_agreement(
    &schemas,
    FamilyKind::Patch,
    null_elem_patch,
    &ModelSel::All,
    DecodeOpts::default(),
  );
  let p_cleared: Patch = decode(cleared_patch, &cx).unwrap();
  assert_eq!(p_cleared.marks, vitrina::Presence::Null);
  let p_null_elem: Patch = decode(null_elem_patch, &cx).unwrap();
  assert_eq!(p_null_elem.marks, vitrina::Presence::Value(vec![None]));

  // Packed and streamed containers on Sample
  // Sample: id=1 (08 01), sizes=[1,2,3] (1b 0d 03 ...), notes=["", null, "hi"] packed,
  // counts={"a": 1, "b": null} packed (1b ... -> tag 5 is 0x2b), marks=[], rows=[[1], []] packed, on=true
  let sample_packed: &[u8] = &[
    0x08, 0x01, // id = 1
    0x1b, 0x0d, 0x03, 1, 0, 0, 0, 2, 0, 0, 0, 3, 0, 0, 0, // sizes = [1,2,3]
    0x23, 0x07, 0x07, 0x05, 0x00, 0x00, 0x02, b'h', b'i', // notes = ["", null, "hi"]
    0x2b, 0x0e, 0x05, 0x01, b'a', 0x01, b'b', 0x01, 1, 0, 0, 0, 0, 0, 0, 0, // counts packed
    0x33, 0x01, 0x00, // marks = []
    0x3b, 0x09, 0x02, 0x05, 0x01, 1, 0, 0, 0, 0x01, 0x00, // rows = [[1], []]
    0x40, 0x01, // on = true
  ];
  verify_wire_agreement(
    &schemas,
    FamilyKind::Sample,
    sample_packed,
    &ModelSel::All,
    DecodeOpts::default(),
  );

  // Interleaved stream with field 8 (`on = true`) standing between stream elements of `notes`.
  let sample_interleaved: &[u8] = &[
    0x08, 0x01, // id = 1
    0x1b, 0x01, 0x00, // sizes = []
    0x22, 0x01, b'a', // notes[0] = "a"
    0x40, 0x01, // on = true (interleaved!)
    0x27, 0x02, 0x00, // notes[1] = null
    0x22, 0x02, b'b', b'c', // notes[2] = "bc"
    0x2a, 0x05, 0x0a, 0x01, b'a', 0x10, 0x01, // counts["a"] = 1
    0x2a, 0x03, 0x0a, 0x01, b'b', // counts["b"] = null
    0x33, 0x01, 0x00, // marks = []
    0x3a, 0x05, 0x01, 1, 0, 0, 0, // rows[0] = [1]
    0x3a, 0x01, 0x00, // rows[1] = []
  ];
  verify_wire_agreement(
    &schemas,
    FamilyKind::Sample,
    sample_interleaved,
    &ModelSel::All,
    DecodeOpts::default(),
  );

  // Media union member 1 (Alpha) and projection selecting nothing of member 1
  let mut alpha = ModelMsg::new();
  alpha.insert(1, FieldVal::Value(ModelVal::Scalar(ScalarVal::U32(10))));
  alpha.insert(2, FieldVal::Value(ModelVal::Scalar(ScalarVal::U32(20))));
  alpha.insert(3, FieldVal::Value(ModelVal::Scalar(ScalarVal::U32(30))));
  let media_val = ModelVal::Union {
    member: 1,
    body: UnionBody::Known(alpha.clone()),
  };
  verify_roundtrip_and_projection(&schemas, FamilyKind::Media, &media_val, &ModelSel::None);

  // Node interface holding Alpha (type id 300 = ac 02)
  let node_val = ModelVal::Interface {
    type_id: NODE_ALPHA_ID,
    body: InterfaceBody::Known(alpha),
  };
  verify_roundtrip_and_projection(&schemas, FamilyKind::Node, &node_val, &ModelSel::All);
}

#[test]
fn selector_examples_and_newer_caller_reports() {
  let schemas = FamilySchemas::build();

  // Message selectors on User, Scalars (with reserved gap at place 12), Thread, Comment, Media, Node.
  let cases: &[(FamilyKind, &[u8])] = &[
    (FamilyKind::User, &[0x00]),
    (FamilyKind::User, &[0x01]),
    (FamilyKind::User, &[0x06]),
    (FamilyKind::User, &[0x1e]),
    // Newer caller asking for place 10 (unknown) alongside place 0 (id)
    (FamilyKind::User, &[0x82, 0x10]),
    (FamilyKind::User, &[0x85, 0x20, 0x02, 0x45, 0x01, 0x02]),
    (
      FamilyKind::User,
      &[0x85, 0x20, 0x02, 0x07, 0x05, 0x02, 0x04],
    ),
    // Scalars: reserved gap at place 12 (tag 13)
    (FamilyKind::Scalars, &[0x80, 0x10]),
    (FamilyKind::Scalars, &[0x80, 0x90, 0x01]),
    // Thread: nested User at place 1, nested Comment at place 3
    (FamilyKind::Thread, &[0x0d, 0x02, 0x04]),
    (FamilyKind::Thread, &[0x0d, 0x02, 0x14]), // known + unknown inside User
    (FamilyKind::Thread, &[0x09, 0x01, 0x20]), // only unknown inside User -> known 00, report unchanged
    // Comment: recursive place 4 (quoted)
    (FamilyKind::Comment, &[0x45, 0x02, 0x04]),
    (FamilyKind::Comment, &[0x41, 0x01, 0x04]),
    // Media union: member 2 whole + field 3 of member 1
    (FamilyKind::Media, &[0x0d, 0x01, 0x08]),
    // Node interface: common and by-type including newer-caller rows
    (FamilyKind::Node, &[0x00]),
    (FamilyKind::Node, &[0x01]),
    (FamilyKind::Node, &[0x02]),
    (FamilyKind::Node, &[0x07, 0xac, 0x02, 0x02, 0x0a]),
    (FamilyKind::Node, &[0x07, 0xac, 0x02, 0x00, 0x01]),
    (
      FamilyKind::Node,
      &[0x0b, 0xac, 0x02, 0x01, 0x02, 0x04, 0x04],
    ),
    (FamilyKind::Node, &[0x07, 0x05, 0x02, 0x04]),
    (FamilyKind::Node, &[0x07, 0x05, 0x02, 0x01]),
    (FamilyKind::Node, &[0x07, 0x05, 0x02, 0x00]),
    (FamilyKind::Node, &[0x07, 0xad, 0x02, 0x0a, 0x02]),
    (FamilyKind::Node, &[0x07, 0xad, 0x02, 0x10, 0x10]),
  ];

  for &(kind, bytes) in cases {
    verify_selector_agreement(&schemas, kind, bytes);
  }
}

#[test]
fn unknown_interface_type_everything_selector_report() {
  let wire = [0x07, 0x05, 0x02, 0x01];
  let (sel, report) = selector::decode::<NodeSelector>(&wire, &Context::default()).unwrap();
  assert_eq!(selector::to_vec(&sel).unwrap(), [0x07, 0x05, 0x02, 0x01]);
  assert!(report.is_none());
  assert_eq!(report.as_bytes(), [0x00]);
}

#[test]
fn refused_messages_and_selectors_agree() {
  let schemas = FamilySchemas::build();
  let cx = Context::default();
  let opts = DecodeOpts::default();

  // Helper verifying both model and swan refuse with the exact expected error kind.
  let assert_msg_refusal = |kind: FamilyKind, bytes: &[u8], expected: ModelErrorKind| {
    let m_err = model_decode_family(&schemas, kind, bytes, opts).expect_err(&format!(
      "model should refuse {} on {bytes:02x?}",
      kind.name()
    ));
    assert_eq!(
      m_err.kind,
      expected,
      "model error kind mismatch for {} on {bytes:02x?}",
      kind.name()
    );

    let s_kind: DecodeErrorKind = match kind {
      FamilyKind::User => decode::<User>(bytes, &cx).unwrap_err().kind(),
      FamilyKind::Scalars => decode::<Scalars>(bytes, &cx).unwrap_err().kind(),
      FamilyKind::Sample => decode::<Sample>(bytes, &cx).unwrap_err().kind(),
      FamilyKind::PageU32 => decode::<Page<Option<u32>>>(bytes, &cx).unwrap_err().kind(),
      FamilyKind::PageListStr => {
        decode::<Page<Option<Vec<Option<packvec::Utf8Bytes>>>>>(bytes, &cx)
          .unwrap_err()
          .kind()
      }
      FamilyKind::OrdersArgs => decode::<OrdersArgs>(bytes, &cx).unwrap_err().kind(),
      FamilyKind::Patch => decode::<Patch>(bytes, &cx).unwrap_err().kind(),
      FamilyKind::ClosedMedia => decode::<ClosedMedia>(bytes, &cx).unwrap_err().kind(),
      FamilyKind::Node => decode::<NodeDispatch>(bytes, &cx).unwrap_err().kind(),
      other => panic!("unexpected kind {other:?}"),
    };
    assert_eq!(
      map_swan_error(s_kind),
      Some(expected),
      "swan error kind mismatch for {} on {bytes:02x?}: got {s_kind:?}",
      kind.name()
    );
  };

  // NonZeroNullSlot on Page<Option<u32>>.items (tag 1)
  assert_msg_refusal(
    FamilyKind::PageU32,
    &[
      0x0b, 0x0e, 0x07, 0x05, 10, 0, 0, 0, 0xde, 0xad, 0xbe, 0xef, 30, 0, 0, 0,
    ],
    ModelErrorKind::NonZeroNullSlot,
  );
  // NoNullInBitmap
  assert_msg_refusal(
    FamilyKind::PageU32,
    &[0x0b, 0x06, 0x03, 0x01, 1, 0, 0, 0],
    ModelErrorKind::NoNullInBitmap,
  );
  // NonZeroBitmapPadding
  assert_msg_refusal(
    FamilyKind::PageU32,
    &[0x0b, 0x06, 0x03, 0x02, 0, 0, 0, 0],
    ModelErrorKind::NonZeroBitmapPadding,
  );
  // NullsInEmptyContainer
  assert_msg_refusal(
    FamilyKind::PageU32,
    &[0x0b, 0x01, 0x01],
    ModelErrorKind::NullsInEmptyContainer,
  );
  // LengthMismatch: 2 elements in room for 1 (Sample.sizes tag 3)
  assert_msg_refusal(
    FamilyKind::Sample,
    &[0x1b, 0x05, 0x02, 1, 0, 0, 0],
    ModelErrorKind::LengthMismatch,
  );
  // LengthMismatch: lying count u32::MAX in 6 bytes
  assert_msg_refusal(
    FamilyKind::Sample,
    &[0x1b, 0x05, 0xff, 0xff, 0xff, 0xff, 0x0f],
    ModelErrorKind::LengthMismatch,
  );
  // DuplicateField: two packed records
  assert_msg_refusal(
    FamilyKind::Sample,
    &[0x1b, 0x01, 0x00, 0x1b, 0x01, 0x00],
    ModelErrorKind::DuplicateField,
  );
  // MixedDelivery: packed then element
  assert_msg_refusal(
    FamilyKind::Sample,
    &[0x1b, 0x01, 0x00, 0x18, 0x01],
    ModelErrorKind::MixedDelivery,
  );
  // UnexpectedNullElement on non-null list (Sample.sizes tag 3)
  assert_msg_refusal(
    FamilyKind::Sample,
    &[0x18, 0x01, 0x1f, 0x02, 0x00],
    ModelErrorKind::UnexpectedNullElement,
  );
  // DuplicateElement in Set<u32> (Sample.marks tag 6)
  assert_msg_refusal(
    FamilyKind::Sample,
    &[0x33, 0x09, 0x02, 1, 0, 0, 0, 1, 0, 0, 0],
    ModelErrorKind::DuplicateElement,
  );
  // InvalidEntry: map value before key (Sample.counts tag 5)
  assert_msg_refusal(
    FamilyKind::Sample,
    &[0x2a, 0x05, 0x10, 0x01, 0x0a, 0x01, b'a'],
    ModelErrorKind::InvalidEntry,
  );
  // InvalidExtension: Null with non-zero length (Patch.count tag 1)
  assert_msg_refusal(
    FamilyKind::Patch,
    &[0x0f, 0x01, 0x01, 0x00],
    ModelErrorKind::InvalidExtension,
  );
  // DuplicateField: cleared then set (Patch.count tag 1)
  assert_msg_refusal(
    FamilyKind::Patch,
    &[0x0f, 0x01, 0x00, 0x08, 0x01],
    ModelErrorKind::DuplicateField,
  );
  // UnexpectedNull on default non-null field (OrdersArgs.first tag 1)
  assert_msg_refusal(
    FamilyKind::OrdersArgs,
    &[0x0f, 0x01, 0x00],
    ModelErrorKind::UnexpectedNull,
  );
  // UnknownEnumValue on closed enum Color (Scalars.color tag 8)
  assert_msg_refusal(
    FamilyKind::Scalars,
    &[0x40, 0x04],
    ModelErrorKind::UnknownEnumValue,
  );
  // IntegerOverflow on open enum Shade i8 (Scalars.shade tag 9; zigzag 300 -> 150 > i8::MAX)
  assert_msg_refusal(
    FamilyKind::Scalars,
    &[0x48, 0xac, 0x02],
    ModelErrorKind::IntegerOverflow,
  );
  // UnknownMember on closed union ClosedMedia
  assert_msg_refusal(
    FamilyKind::ClosedMedia,
    &[0x07],
    ModelErrorKind::UnknownMember,
  );
  // InvalidTag on member number 0 / interface type id 0 / tag 0
  assert_msg_refusal(FamilyKind::ClosedMedia, &[0x00], ModelErrorKind::InvalidTag);
  assert_msg_refusal(FamilyKind::Node, &[0x00], ModelErrorKind::InvalidTag);
  assert_msg_refusal(FamilyKind::User, &[0x02, 0x00], ModelErrorKind::InvalidTag);
  // InvalidExtension: code 0
  assert_msg_refusal(
    FamilyKind::User,
    &[0x1f, 0x00, 0x00],
    ModelErrorKind::InvalidExtension,
  );
  // OverlongVarint in unknown field 9
  assert_msg_refusal(
    FamilyKind::User,
    &[0x48, 0x80, 0x00],
    ModelErrorKind::OverlongVarint,
  );
  // IntegerOverflow in unknown field 9 (varint > 64 bits)
  assert_msg_refusal(
    FamilyKind::User,
    &[
      0x48, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x03,
    ],
    ModelErrorKind::IntegerOverflow,
  );
  // UnexpectedNullElement on scalar / map / set / type-param container
  assert_msg_refusal(
    FamilyKind::User,
    &[0x17, 0x02, 0x00],
    ModelErrorKind::UnexpectedNullElement,
  );
  assert_msg_refusal(
    FamilyKind::Sample,
    &[0x2f, 0x02, 0x00],
    ModelErrorKind::UnexpectedNullElement,
  );
  assert_msg_refusal(
    FamilyKind::Sample,
    &[0x37, 0x02, 0x00],
    ModelErrorKind::UnexpectedNullElement,
  );
  assert_msg_refusal(
    FamilyKind::PageListStr,
    &[0x17, 0x02, 0x00],
    ModelErrorKind::UnexpectedNullElement,
  );
  // InvalidExtension: NullElement with non-zero length in unknown field 9
  assert_msg_refusal(
    FamilyKind::User,
    &[0x4f, 0x02, 0x01, 0x00],
    ModelErrorKind::InvalidExtension,
  );
  // UnexpectedElement on type-parameter container field (`PageListStr.maybe` tag 2)
  assert_msg_refusal(
    FamilyKind::PageListStr,
    &[0x12, 0x01, b'a'],
    ModelErrorKind::UnexpectedElement,
  );
  // InvalidBool / InvalidUtf8 / InvalidChar / MissingField
  assert_msg_refusal(
    FamilyKind::User,
    &[0x08, 0x01, 0x12, 0x00, 0x20, 0x02],
    ModelErrorKind::InvalidBool,
  );
  assert_msg_refusal(
    FamilyKind::User,
    &[0x08, 0x01, 0x12, 0x02, 0xff, 0xfe, 0x20, 0x01],
    ModelErrorKind::InvalidUtf8,
  );
  assert_msg_refusal(
    FamilyKind::Scalars,
    &[0x38, 0x80, 0xb0, 0x03], // 0xD800 surrogate char on tag 7
    ModelErrorKind::InvalidChar,
  );
  assert_msg_refusal(
    FamilyKind::User,
    &[0x08, 0x01],
    ModelErrorKind::MissingField,
  );

  // Refused selectors (exact error kind agreement)
  let sel_cases: &[(FamilyKind, &[u8], ModelErrorKind)] = &[
    (
      FamilyKind::User,
      &[0x05, 0x00],
      ModelErrorKind::InvalidSelector,
    ),
    (
      FamilyKind::User,
      &[0x05, 0x02],
      ModelErrorKind::InvalidSelector,
    ),
    (
      FamilyKind::Comment,
      &[0x41, 0x01, 0x00],
      ModelErrorKind::InvalidSelector,
    ),
    (
      FamilyKind::Comment,
      &[0x41, 0x01, 0x01],
      ModelErrorKind::InvalidSelector,
    ),
    (
      FamilyKind::User,
      &[0x05, 0x01, 0x02],
      ModelErrorKind::InvalidSelector,
    ),
    (
      FamilyKind::User,
      &[0x07, 0x05, 0x02, 0x04],
      ModelErrorKind::InvalidSelector,
    ),
    (
      FamilyKind::User,
      &[0x06, 0x00],
      ModelErrorKind::InvalidSelector,
    ),
    (
      FamilyKind::User,
      &[0x86, 0x00],
      ModelErrorKind::OverlongVarint,
    ),
    (
      FamilyKind::Comment,
      &[0x45, 0x82, 0x00, 0x04],
      ModelErrorKind::OverlongVarint,
    ),
    (
      FamilyKind::Comment,
      &[0x45, 0x02],
      ModelErrorKind::UnexpectedEnd,
    ),
    (FamilyKind::User, &[], ModelErrorKind::UnexpectedEnd),
    (
      FamilyKind::User,
      &[0x85, 0x20, 0x02, 0x41, 0x01, 0x01],
      ModelErrorKind::InvalidSelector,
    ),
    (
      FamilyKind::Node,
      &[0x07, 0x00, 0x02, 0x04],
      ModelErrorKind::InvalidSelector,
    ),
    (
      FamilyKind::Node,
      &[0x0b, 0x05, 0x00, 0x02, 0x04, 0x06],
      ModelErrorKind::InvalidSelector,
    ),
    (
      FamilyKind::Node,
      &[0x03, 0x02],
      ModelErrorKind::InvalidSelector,
    ),
    (
      FamilyKind::Node,
      &[0x07, 0x05, 0x07, 0x06, 0x02, 0x04, 0x02],
      ModelErrorKind::InvalidSelector,
    ),
    (
      FamilyKind::Node,
      &[0x07, 0x05, 0x02, 0x07, 0x06, 0x02, 0x04],
      ModelErrorKind::InvalidSelector,
    ),
    (
      FamilyKind::Node,
      &[0x07, 0x05, 0x01, 0x01],
      ModelErrorKind::InvalidSelector,
    ),
    (
      FamilyKind::Node,
      &[0x07, 0x05, 0x00, 0x00],
      ModelErrorKind::InvalidSelector,
    ),
    (
      FamilyKind::Node,
      &[0x0b, 0x01, 0xff, 0xff, 0xff, 0xff, 0x0f, 0x02, 0x04, 0x06],
      ModelErrorKind::IntegerOverflow,
    ),
  ];

  for &(kind, bytes, expected) in sel_cases {
    let m_err = decode_sel(&schemas.reg, kind.sel_target(&schemas), bytes, 100)
      .expect_err(&format!("model should refuse selector {bytes:02x?}"));
    assert_eq!(m_err.kind, expected, "model selector kind on {bytes:02x?}");

    let s_kind = match kind {
      FamilyKind::User => selector::decode::<UserSelector>(bytes, &cx)
        .unwrap_err()
        .kind(),
      FamilyKind::Comment => selector::decode::<CommentSelector>(bytes, &cx)
        .unwrap_err()
        .kind(),
      FamilyKind::Thread => selector::decode::<ThreadSelector>(bytes, &cx)
        .unwrap_err()
        .kind(),
      FamilyKind::Media => selector::decode::<MediaSelector>(bytes, &cx)
        .unwrap_err()
        .kind(),
      FamilyKind::PageUser => selector::decode::<PageSelector<UserSelector>>(bytes, &cx)
        .unwrap_err()
        .kind(),
      FamilyKind::Node => selector::decode::<NodeSelector>(bytes, &cx)
        .unwrap_err()
        .kind(),
      other => panic!("unexpected selector kind {other:?}"),
    };
    assert_eq!(
      map_swan_error(s_kind),
      Some(expected),
      "swan selector kind on {bytes:02x?}: got {s_kind:?}"
    );
  }
}

#[test]
fn random_messages_roundtrip_and_projection() {
  let schemas = FamilySchemas::build();
  let mut rng = Rng::seeded(0x5348_4545_5201);

  let values_per_kind = if cfg!(miri) { 2 } else { 48 };
  let sels_per_value = if cfg!(miri) { 2 } else { 4 };

  for &kind in FamilyKind::ALL {
    for _ in 0..values_per_kind {
      let val = gen_family_val(&schemas, kind, &mut rng);
      for _ in 0..sels_per_value {
        let sel = gen_sel(&schemas.reg, kind.sel_target(&schemas), 0, false, &mut rng);
        verify_roundtrip_and_projection(&schemas, kind, &val, &sel);
      }
    }
  }
}

#[test]
fn random_selectors_and_unknown_reports_agree() {
  let schemas = FamilySchemas::build();
  let mut rng = Rng::seeded(0x5348_4545_5202);

  let rounds = if cfg!(miri) { 4 } else { 96 };

  for &kind in FamilyKind::ALL {
    for _ in 0..rounds {
      // Valid selectors including unknown places, reserved gaps, and unknown interface types.
      let sel = gen_sel(&schemas.reg, kind.sel_target(&schemas), 0, true, &mut rng);
      let bytes = sel.encode();
      verify_selector_agreement(&schemas, kind, &bytes);

      // Mutated / invalid selectors: both sides must agree on accept vs refuse.
      let bad = mutate_selector(&bytes, kind, &mut rng);
      verify_selector_agreement(&schemas, kind, &bad);
    }
  }
}

#[test]
fn random_mutated_wire_refusal_agreement() {
  let schemas = FamilySchemas::build();
  let mut rng = Rng::seeded(0x5348_4545_5203);
  let policies = [
    ModelPolicy::Refuse,
    ModelPolicy::LastWins,
    ModelPolicy::ProtobufMerge,
  ];

  let rounds = if cfg!(miri) { 4 } else { 80 };

  for &kind in FamilyKind::ALL {
    for i in 0..rounds {
      let val = gen_family_val(&schemas, kind, &mut rng);
      let valid = model_encode_family(&schemas, kind, &val, EncodeOpts::default());
      let mutated = mutate_wire(&valid, kind, &mut rng);
      let sel = gen_sel(&schemas.reg, kind.sel_target(&schemas), 0, false, &mut rng);
      let opts = DecodeOpts {
        policy: policies[i % policies.len()],
        err_on_unknown: (i / 3) % 2 == 1,
        ..DecodeOpts::default()
      };
      verify_wire_agreement(&schemas, kind, &mutated, &sel, opts);
    }
  }
  let _ = to_swan_context(DecodeOpts::default());
}

#[test]
fn policy_transitions_and_container_edge_cases() {
  let schemas = FamilySchemas::build();
  let policies = [
    ModelPolicy::Refuse,
    ModelPolicy::LastWins,
    ModelPolicy::ProtobufMerge,
  ];

  // Multi-byte bitmap boundaries (8, 9, 17 nullable elements with sparse/trailing nulls) on PageU32.
  for count in [8usize, 9, 16, 17] {
    let mut items = Vec::with_capacity(count);
    for i in 0..count {
      if i == count - 1 || i % 5 == 0 {
        items.push(None);
      } else {
        items.push(Some(ModelVal::Scalar(ScalarVal::U32(i as u32 * 100))));
      }
    }
    let mut msg = ModelMsg::new();
    msg.insert(1, FieldVal::Value(ModelVal::List(items.clone())));
    msg.insert(2, FieldVal::Absent);
    msg.insert(3, FieldVal::Value(ModelVal::Scalar(ScalarVal::U32(7))));
    msg.insert(4, FieldVal::Value(ModelVal::List(items)));
    verify_roundtrip_and_projection(
      &schemas,
      FamilyKind::PageU32,
      &ModelVal::Message(msg),
      &ModelSel::All,
    );
  }

  // Packed + stream and Null + value transitions across all 3 duplicate policies on Patch.
  let patch_transitions: &[&[u8]] = &[
    // Null then value on count (tag 1)
    &[0x0f, 0x01, 0x00, 0x08, 0x05],
    // Value then Null on count (tag 1)
    &[0x08, 0x05, 0x0f, 0x01, 0x00],
    // Packed then stream elements on marks (tag 7)
    &[0x3b, 0x05, 0x02, 1, 0, 0, 0, 0x38, 0x02, 0x3f, 0x02, 0x00],
    // Stream elements then packed on marks (tag 7)
    &[0x38, 0x02, 0x3f, 0x02, 0x00, 0x3b, 0x05, 0x02, 9, 0, 0, 0],
    // Null then stream then Null then packed on marks (tag 7)
    &[
      0x3f, 0x01, 0x00, 0x38, 0x03, 0x3f, 0x01, 0x00, 0x3b, 0x01, 0x00,
    ],
    // Two nested Price messages on tag 4 (tests owned ProtobufMerge vs borrowed refusal)
    &[0x22, 0x02, 0x08, 0x02, 0x22, 0x04, 0x08, 0x04, 0x10, 0x03],
    // Plain nullable tag 3 receiving Null (unknown field!)
    &[0x1f, 0x01, 0x00],
  ];
  for &body in patch_transitions {
    for &policy in &policies {
      for err_on_unknown in [false, true] {
        let opts = DecodeOpts {
          policy,
          err_on_unknown,
          ..DecodeOpts::default()
        };
        verify_wire_agreement(&schemas, FamilyKind::Patch, body, &ModelSel::All, opts);
      }
    }
  }

  // OrdersArgs Null / value / absent transitions across all 3 policies.
  let args_transitions: &[&[u8]] = &[
    &[],
    &[0x08, 0x02, 0x08, 0x04],
    &[0x17, 0x01, 0x00, 0x10, 0x09],
    &[0x10, 0x09, 0x17, 0x01, 0x00],
    &[0x08, 0x02, 0x0f, 0x01, 0x00], // UnexpectedNull on required default field
  ];
  for &body in args_transitions {
    for &policy in &policies {
      let opts = DecodeOpts {
        policy,
        ..DecodeOpts::default()
      };
      verify_wire_agreement(&schemas, FamilyKind::OrdersArgs, body, &ModelSel::All, opts);
    }
  }

  // Duplicate map keys and duplicate set elements on Sample: owned refuses, borrowed accepts.
  let dup_key_and_set: &[&[u8]] = &[
    // Duplicate map key "a" in streamed counts (tag 5)
    &[
      0x08, 0x01, 0x1b, 0x01, 0x00, 0x2a, 0x05, 0x0a, 0x01, b'a', 0x10, 0x01, 0x2a, 0x05, 0x0a,
      0x01, b'a', 0x10, 0x02, 0x33, 0x01, 0x00, 0x3b, 0x01, 0x00, 0x40, 0x01,
    ],
    // Duplicate set element 7 in packed marks (tag 6)
    &[
      0x08, 0x01, 0x1b, 0x01, 0x00, 0x2b, 0x01, 0x00, 0x33, 0x09, 0x02, 7, 0, 0, 0, 7, 0, 0, 0,
      0x3b, 0x01, 0x00, 0x40, 0x01,
    ],
  ];
  for &body in dup_key_and_set {
    for &policy in &policies {
      let opts = DecodeOpts {
        policy,
        ..DecodeOpts::default()
      };
      verify_wire_agreement(&schemas, FamilyKind::Sample, body, &ModelSel::All, opts);
    }
  }

  // Exact IEEE-754 bit preservation for -0.0 and quiet NaN payloads in Scalars.
  let mut sc = ModelMsg::new();
  sc.insert(1, FieldVal::Absent);
  sc.insert(
    2,
    FieldVal::Value(ModelVal::Scalar(ScalarVal::I32(i32::MIN))),
  );
  sc.insert(
    3,
    FieldVal::Value(ModelVal::Scalar(ScalarVal::I64(i64::MIN))),
  );
  sc.insert(
    4,
    FieldVal::Value(ModelVal::Scalar(ScalarVal::U128(u128::MAX))),
  );
  sc.insert(
    5,
    FieldVal::Value(ModelVal::Scalar(ScalarVal::F32(0x7fc0_1234))),
  );
  sc.insert(
    6,
    FieldVal::Value(ModelVal::Scalar(ScalarVal::F64((-0.0f64).to_bits()))),
  );
  sc.insert(
    7,
    FieldVal::Value(ModelVal::Scalar(ScalarVal::Char('\u{10ffff}'))),
  );
  sc.insert(
    8,
    FieldVal::Value(ModelVal::Scalar(ScalarVal::EnumU32(300))),
  );
  sc.insert(
    9,
    FieldVal::Value(ModelVal::Scalar(ScalarVal::EnumI8(i8::MIN))),
  );
  sc.insert(
    10,
    FieldVal::Value(ModelVal::Scalar(ScalarVal::Bytes(vec![0, 255]))),
  );
  sc.insert(
    11,
    FieldVal::Value(ModelVal::Scalar(ScalarVal::Fixed128([0xaa; 16]))),
  );
  sc.insert(
    12,
    FieldVal::Value(ModelVal::Scalar(ScalarVal::Fixed256([0x55; 32]))),
  );
  sc.insert(
    16,
    FieldVal::Value(ModelVal::Scalar(ScalarVal::FixedU64(u64::MAX))),
  );
  sc.insert(
    17,
    FieldVal::Value(ModelVal::List(vec![
      Some(ModelVal::Scalar(ScalarVal::I32(i32::MIN))),
      Some(ModelVal::Scalar(ScalarVal::I32(-1))),
      Some(ModelVal::Scalar(ScalarVal::I32(0))),
      Some(ModelVal::Scalar(ScalarVal::I32(i32::MAX))),
    ])),
  );
  verify_roundtrip_and_projection(
    &schemas,
    FamilyKind::Scalars,
    &ModelVal::Message(sc),
    &ModelSel::All,
  );
}
