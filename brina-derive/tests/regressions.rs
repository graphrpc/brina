//! Regression coverage for macro-expanded types, path resolution, hygiene, and raw identifiers.

use brina_derive::Brina;
use brina_proto::{
  brina::{Context, decode, to_vec},
  enumeration::Enum,
  error::DecodeErrorKind,
  shape::IntoOwnedShape,
};

macro_rules! borrowed_bytes_message {
  ($ty:ty) => {
    #[derive(Debug, PartialEq, Eq, Brina)]
    struct MacroBytes<'a> {
      #[brina(tag = 1, bytes)]
      data: &'a $ty,
    }
  };
}

borrowed_bytes_message!([u8]);

#[allow(unused_parens)]
#[derive(Debug, PartialEq, Eq, Brina)]
struct ParenBytes<'a> {
  #[brina(tag = 1, bytes)]
  data: &'a ([u8]),
}

#[test]
fn macro_expanded_and_parenthesized_byte_slices_decode() {
  let cx = Context::default();

  let input = MacroBytes { data: b"hello" };
  let bytes = to_vec(&input, &cx).unwrap();
  let decoded: MacroBytes<'_> = decode(&bytes, &cx).unwrap();
  assert_eq!(decoded, input);

  let paren = ParenBytes { data: b"world" };
  let pbytes = to_vec(&paren, &cx).unwrap();
  let pdecoded: ParenBytes<'_> = decode(&pbytes, &cx).unwrap();
  assert_eq!(pdecoded, paren);
}

mod nested {
  use brina_derive::Brina;

  #[derive(Debug, Clone, PartialEq, Eq, Brina)]
  pub struct Option {
    #[brina(tag = 1)]
    pub value: u32,
  }
}

#[derive(Debug, Clone, PartialEq, Eq, Brina)]
#[brina(field_codecs)]
struct HoldsNestedOption {
  #[brina(tag = 1)]
  inner: nested::Option,
}

#[test]
fn message_named_option_remains_required_in_field_codecs() {
  let cx = Context::default();
  let inner = nested::Option { value: 42 };
  let mut out = Vec::new();
  HoldsNestedOption::encoder(&mut out, &cx)
    .encode_inner(&inner)
    .unwrap()
    .finish()
    .unwrap();
  let decoded: HoldsNestedOption = decode(&out, &cx).unwrap();
  assert_eq!(decoded, HoldsNestedOption { inner });
}

#[derive(Debug, Clone, PartialEq, Eq, Brina)]
struct RawPrimitiveField {
  #[brina(tag = 1)]
  id: r#u32,
}

#[test]
fn raw_primitive_spelling_encodes_as_scalar() {
  let cx = Context::default();
  let value = RawPrimitiveField { id: 300 };
  let bytes = to_vec(&value, &cx).unwrap();
  assert_eq!(bytes, [0x08, 0xac, 0x02]);
  let decoded: RawPrimitiveField = decode(&bytes, &cx).unwrap();
  assert_eq!(decoded, value);
}

#[derive(Debug, Clone, PartialEq, Eq, Brina)]
struct SelfDefault {
  #[brina(tag = 1, default = Self::initial)]
  id: u32,
}

impl SelfDefault {
  fn initial() -> u32 {
    7
  }
}

#[test]
fn self_path_in_default_resolves_in_all_generated_scopes() {
  let cx = Context::default();
  let decoded: SelfDefault = decode(&[], &cx).unwrap();
  assert_eq!(decoded, SelfDefault { id: 7 });

  let completed = PartialSelfDefault::default().complete().unwrap();
  assert_eq!(completed, SelfDefault { id: 7 });

  let loan: SelfDefaultRef<'_> = decode(&[], &cx).unwrap();
  let mut dcx = brina_proto::context::DecodeCx::new(&cx);
  assert_eq!(
    loan.to_owned_shape(&mut dcx).unwrap(),
    SelfDefault { id: 7 }
  );
}

#[allow(non_camel_case_types)]
mod helper_name_collisions {
  use brina_derive::Brina;

  #[derive(Debug, Clone, PartialEq, Eq, Brina)]
  #[brina(shapes(owned))]
  pub struct BrinaPrivateIndex {
    #[brina(tag = 1)]
    pub id: u32,
  }

  #[derive(Debug, Clone, PartialEq, Eq, Brina)]
  pub struct __P {
    #[brina(tag = 1)]
    pub id: u32,
  }

  #[derive(Debug, Clone, Copy, PartialEq, Eq, Brina)]
  #[brina(repr = u8)]
  pub enum __A {
    #[brina(number = 1)]
    One,
  }
}

#[test]
fn user_types_do_not_collide_with_generated_helpers() {
  use helper_name_collisions::{__A, __P, BrinaPrivateIndex};
  let cx = Context::default();

  let private_idx = BrinaPrivateIndex { id: 1 };
  let bytes = to_vec(&private_idx, &cx).unwrap();
  assert_eq!(
    decode::<BrinaPrivateIndex>(&bytes, &cx).unwrap(),
    private_idx
  );

  let pass_name = __P { id: 2 };
  let pbytes = to_vec(&pass_name, &cx).unwrap();
  assert_eq!(decode::<__P>(&pbytes, &cx).unwrap(), pass_name);

  assert_eq!(__A::from_number(1), Some(__A::One));
}

#[allow(dead_code, non_camel_case_types)]
mod shadowed_primitives {
  pub struct bool;
  pub struct u8;
  pub struct u32;
  pub struct i64;
  pub struct usize;
  pub struct str;

  use brina_derive::Brina;

  #[derive(Debug, Clone, PartialEq, Eq, Brina)]
  #[brina(field_codecs)]
  pub struct ShadowedScalar {
    #[brina(tag = 1)]
    pub id: ::core::primitive::u32,
    #[brina(tag = 2)]
    pub flag: ::core::primitive::bool,
  }

  #[derive(Debug, Clone, Copy, PartialEq, Eq, Brina)]
  #[brina(repr = u8)]
  pub enum ShadowedEnum {
    #[brina(number = 1)]
    One,
  }
}

#[test]
fn derive_compiles_with_shadowed_primitives() {
  let cx = Context::default();
  let value = shadowed_primitives::ShadowedScalar { id: 5, flag: true };
  let bytes = to_vec(&value, &cx).unwrap();
  assert_eq!(
    decode::<shadowed_primitives::ShadowedScalar>(&bytes, &cx).unwrap(),
    value
  );
  assert_eq!(
    shadowed_primitives::ShadowedEnum::from_number(1),
    Some(shadowed_primitives::ShadowedEnum::One)
  );
}

#[derive(Debug, Clone, PartialEq, Eq, Brina)]
struct r#Packet {
  #[brina(tag = 1)]
  id: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Brina)]
#[brina(equivalent = r#Packet)]
struct AltPacket {
  #[brina(tag = 1)]
  id: u32,
}

#[test]
fn raw_target_and_equivalent_report_same_missing_field_name() {
  let cx = Context::default();
  let owned_err = decode::<r#Packet>(&[], &cx).unwrap_err();
  let equiv_err = decode::<AltPacket>(&[], &cx).unwrap_err();
  assert_eq!(owned_err.kind(), DecodeErrorKind::MissingField("Packet.id"));
  assert_eq!(equiv_err.kind(), owned_err.kind());
}

#[derive(Debug, Clone, PartialEq, Eq, Brina)]
struct HijackedDefault {
  #[brina(tag = 1)]
  id: u32,
}

impl PartialHijackedDefault {
  #[allow(dead_code)]
  fn default() -> Self {
    Self { id: Some(42) }
  }
}

#[test]
fn inherent_default_on_partial_does_not_hijack_partial_decode() {
  let cx = Context::default();
  let empty: PartialHijackedDefault =
    brina_proto::brina::partial_decode(&[], &HijackedDefaultSelector::NONE, &cx).unwrap();
  assert_eq!(empty, PartialHijackedDefault { id: None });

  let bytes = to_vec(&HijackedDefault { id: 7 }, &cx).unwrap();
  let decoded: PartialHijackedDefault =
    brina_proto::brina::partial_decode(&bytes, &HijackedDefaultSelector::ALL, &cx).unwrap();
  assert_eq!(decoded, PartialHijackedDefault { id: Some(7) });
}

#[derive(Debug, Clone, PartialEq, Eq, Brina)]
#[r#brina(deny_unknown_fields)]
struct RawAttrDeny {
  #[brina(tag = 1)]
  x: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Brina)]
struct RawLifetimeText<'a> {
  #[brina(tag = 1)]
  value: &'r#a str,
}

#[derive(Debug, Clone, PartialEq, Eq, Brina)]
struct PlainLifetimeText<'a> {
  #[brina(tag = 1)]
  value: &'a str,
}

#[derive(Debug, Clone, PartialEq, Eq, Brina)]
struct RawDeCollision<'r#__brina_de> {
  #[brina(tag = 1)]
  value: &'r#__brina_de str,
}

#[derive(Debug, Clone, PartialEq, Eq, Brina)]
struct EquivTargetText {
  #[brina(tag = 1)]
  value: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Brina)]
#[brina(equivalent = EquivTargetText)]
struct RawDeEquiv<'r#__brina_de> {
  #[brina(tag = 1)]
  value: &'r#__brina_de str,
}

#[test]
fn raw_attributes_and_raw_lifetimes_behave_like_plain_spellings() {
  let cx = Context::default();
  let err = decode::<RawAttrDeny>(&[0x08, 1, 0x10, 2], &cx).unwrap_err();
  assert_eq!(err.kind(), DecodeErrorKind::UnknownField);
  assert_eq!(err.offset(), 2);

  let plain = PlainLifetimeText { value: "hello" };
  let bytes = to_vec(&plain, &cx).unwrap();
  let decoded: RawLifetimeText<'_> = decode(&bytes, &cx).unwrap();
  assert_eq!(decoded.value, "hello");
  assert_eq!(to_vec(&decoded, &cx).unwrap(), bytes);

  let collided: RawDeCollision<'_> = decode(&bytes, &cx).unwrap();
  assert_eq!(collided.value, "hello");

  let equiv: RawDeEquiv<'_> = decode(&bytes, &cx).unwrap();
  assert_eq!(equiv.value, "hello");
}

#[derive(Debug, Clone, PartialEq, Eq, Brina)]
#[brina(shapes(owned))]
struct CollidingWithoutSelector {
  #[brina(tag = 1)]
  id: u32,
  #[brina(tag = 2)]
  _id: u32,
}

#[test]
fn owned_only_message_allows_colliding_pascal_field_names() {
  let cx = Context::default();
  let msg = CollidingWithoutSelector { id: 1, _id: 2 };
  let bytes = to_vec(&msg, &cx).unwrap();
  let back: CollidingWithoutSelector = decode(&bytes, &cx).unwrap();
  assert_eq!(back, msg);
}

#[derive(Debug, Clone, PartialEq, Eq, Brina)]
struct IntoFieldPrecedence {
  #[brina(tag = 1)]
  id: u32,
  #[brina(tag = 2)]
  into_id: u32,
}

#[test]
fn borrowed_into_field_getter_keeps_the_field_own_getter() {
  let cx = Context::default();
  let msg = IntoFieldPrecedence {
    id: 10,
    into_id: 20,
  };
  let bytes = to_vec(&msg, &cx).unwrap();
  let loan: IntoFieldPrecedenceRef<'_> = decode(&bytes, &cx).unwrap();
  assert_eq!(loan.id(), 10);
  assert_eq!(loan.into_id(), 20);
}

#[derive(Debug, Clone, PartialEq, Eq, Brina)]
struct TraitMethodFieldNames {
  #[brina(tag = 1)]
  clone: u32,
  #[brina(tag = 2)]
  to_owned_shape: u32,
}

#[test]
fn borrowed_clone_and_to_owned_shape_fields_keep_inherent_getters() {
  let cx = Context::default();
  let msg = TraitMethodFieldNames {
    clone: 11,
    to_owned_shape: 22,
  };
  let bytes = to_vec(&msg, &cx).unwrap();
  let loan: TraitMethodFieldNamesRef<'_> = decode(&bytes, &cx).unwrap();
  assert_eq!(loan.clone(), 11);
  assert_eq!(loan.to_owned_shape(), 22);

  let cloned = Clone::clone(&loan);
  assert_eq!(cloned.clone(), 11);
  assert_eq!(cloned.to_owned_shape(), 22);

  let mut dcx = brina_proto::context::DecodeCx::new(&cx);
  let owned = IntoOwnedShape::to_owned_shape(&loan, &mut dcx).unwrap();
  assert_eq!(owned, msg);
}

#[derive(Debug, Clone, PartialEq, Eq, Brina)]
struct StrictEquivTarget {
  #[brina(tag = 1)]
  id: u32,
  #[brina(tag = 2)]
  nick: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Brina)]
#[brina(equivalent = StrictEquivTarget)]
struct StrictEquivIdOnly {
  #[brina(tag = 1)]
  id: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Brina)]
struct EquivMatrixTarget {
  #[brina(tag = 1)]
  id: u32,
  #[brina(tag = 2)]
  name: String,
  #[brina(tag = 3)]
  nick: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Brina)]
#[brina(equivalent = EquivMatrixTarget)]
struct EquivOwnedWhole {
  #[brina(tag = 1)]
  id: u32,
  #[brina(tag = 2)]
  name: String,
  #[brina(tag = 3)]
  nick: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Brina)]
#[brina(equivalent = EquivMatrixTarget)]
struct EquivOwnedSubset {
  #[brina(tag = 1)]
  id: u32,
  #[brina(tag = 2)]
  name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Brina)]
#[brina(equivalent = EquivMatrixTarget)]
struct EquivLentWhole<'a> {
  #[brina(tag = 1)]
  id: u32,
  #[brina(tag = 2)]
  name: &'a str,
  #[brina(tag = 3)]
  nick: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Brina)]
#[brina(equivalent = EquivMatrixTarget)]
struct EquivLentSubset<'a> {
  #[brina(tag = 1)]
  id: u32,
  #[brina(tag = 2)]
  name: &'a str,
}

#[test]
fn equivalent_views_skip_target_known_unheld_fields_under_strict_decoding() {
  use brina_proto::{
    brina::{
      DecodeBody, Flags, Key, Reader, SingleOf,
      field::{Form, Head, finish_field, read_selected_fields},
      partial_decode,
    },
    context::DecodeCx,
    error::DecodeError,
    marker::{NullMarker, StringMarker},
  };

  let lenient = Context::default();
  let strict = Context::default().with_flag(Flags::ERR_ON_UNKNOWN);

  // Target knows tag 1 (`id: u32`) and tag 2 (`nick: Option<u32>`).
  let with_known_unheld = [8, 1, 16, 2];
  assert_eq!(
    decode::<StrictEquivIdOnly>(&with_known_unheld, &strict).unwrap(),
    StrictEquivIdOnly { id: 1 }
  );
  // Unknown tag 3 is still refused at offset 4 under `ERR_ON_UNKNOWN`.
  let with_unknown = [8, 1, 16, 2, 24, 3];
  assert_eq!(
    decode::<StrictEquivIdOnly>(&with_unknown, &strict).unwrap_err(),
    DecodeError::new(DecodeErrorKind::UnknownField, 4)
  );
  assert_eq!(
    decode::<StrictEquivIdOnly>(&with_unknown, &lenient).unwrap(),
    StrictEquivIdOnly { id: 1 }
  );
  // Wrong wire type on tag 2 is unknown to the target and refused at offset 2.
  let wrong_wire = [8, 1, 18, 1, b'x'];
  assert_eq!(
    decode::<StrictEquivIdOnly>(&wrong_wire, &strict).unwrap_err(),
    DecodeError::new(DecodeErrorKind::UnknownField, 2)
  );

  // Compare whole & subset, owned & lent equivalent views against `PartialEquivMatrixTarget`,
  // `PartialEquivMatrixTargetRef`, and hand-written `field::read_selected_fields`.
  let full_value = EquivMatrixTarget {
    id: 7,
    name: "ada".to_owned(),
    nick: Some(99),
  };
  let known_body = to_vec(&full_value, &lenient).unwrap();
  let mut body_with_unknown = known_body.clone();
  let unknown_at = body_with_unknown.len();
  body_with_unknown.extend_from_slice(&[32, 1]); // tag 4 varint (unknown to target)

  let mut body_with_wrong_wire = to_vec(
    &EquivMatrixTarget {
      id: 7,
      name: "ada".to_owned(),
      nick: None,
    },
    &lenient,
  )
  .unwrap();
  let wrong_wire_at = body_with_wrong_wire.len();
  body_with_wrong_wire.extend_from_slice(&[26, 1, b'z']); // tag 3 length-delimited (nick is u32)

  // Hand-written `read_selected_fields` reference reader matching `EquivMatrixTarget`.
  fn hand_read<'a>(
    bytes: &'a [u8],
    keep_nick: bool,
    cx: &Context,
  ) -> Result<(u32, &'a str, Option<u32>), DecodeError> {
    const ID_HEAD: Head = Head::field::<SingleOf<u32>>(1);
    const NAME_HEAD: Head = Head::field::<StringMarker>(2);
    const NICK_HEAD: Head = Head::field::<NullMarker<SingleOf<u32>>>(3);
    let hand_classify = |key: Key| -> Option<(EquivMatrixTargetIndex, Form)> {
      const ID_ID: u32 = ID_HEAD.identifier();
      const NAME_ID: u32 = NAME_HEAD.identifier();
      const NICK_ID: u32 = NICK_HEAD.identifier();
      match key.identifier() {
        ID_ID => Some((EquivMatrixTargetIndex::Id, Form::Value)),
        NAME_ID => Some((EquivMatrixTargetIndex::Name, Form::Value)),
        NICK_ID => Some((EquivMatrixTargetIndex::Nick, Form::Value)),
        _ => None,
      }
    };
    let mut r = Reader::new(bytes);
    let mut dcx = DecodeCx::new(cx);
    let at = r.offset();
    let mut id: Option<u32> = None;
    let mut name: Option<&'a str> = None;
    let mut nick: Option<Option<u32>> = None;
    read_selected_fields::<1, EquivMatrixTargetIndex, _>(
      &mut r,
      &mut dcx,
      hand_classify,
      |field| keep_nick || field != EquivMatrixTargetIndex::Nick,
      |field, record| match field {
        EquivMatrixTargetIndex::Id => record.value::<SingleOf<u32>, _>(&mut id),
        EquivMatrixTargetIndex::Name => record.value::<StringMarker, _>(&mut name),
        EquivMatrixTargetIndex::Nick => record.value::<NullMarker<SingleOf<u32>>, _>(&mut nick),
      },
    )?;
    let id = finish_field::<SingleOf<u32>, _, _>(id, "EquivMatrixTarget.id", at, &mut dcx)?;
    let name = finish_field::<StringMarker, _, _>(name, "EquivMatrixTarget.name", at, &mut dcx)?;
    let nick = if keep_nick {
      finish_field::<NullMarker<SingleOf<u32>>, _, _>(nick, "EquivMatrixTarget.nick", at, &mut dcx)?
    } else {
      None
    };
    Ok((id, name, nick))
  }

  let subset_sel =
    EquivMatrixTargetSelector::of(&[EquivMatrixTargetIndex::Id, EquivMatrixTargetIndex::Name]);
  let whole_sel = EquivMatrixTargetSelector::ALL;

  for (cx_name, cx) in [("lenient", &lenient), ("strict", &strict)] {
    // 1. Known body (all target fields present): all 4 views + partial shapes + hand-written agree.
    let expected_whole = hand_read(&known_body, true, cx).unwrap();
    let expected_subset = hand_read(&known_body, false, cx).unwrap();

    let owned_whole: EquivOwnedWhole = decode(&known_body, cx).unwrap();
    assert_eq!(
      (owned_whole.id, owned_whole.name.as_str(), owned_whole.nick),
      expected_whole,
      "{cx_name} owned whole"
    );
    let lent_whole: EquivLentWhole<'_> = decode(&known_body, cx).unwrap();
    assert_eq!(
      (lent_whole.id, lent_whole.name, lent_whole.nick),
      expected_whole,
      "{cx_name} lent whole"
    );
    let owned_sub: EquivOwnedSubset = decode(&known_body, cx).unwrap();
    assert_eq!(
      (owned_sub.id, owned_sub.name.as_str(), None),
      expected_subset,
      "{cx_name} owned subset"
    );
    let lent_sub: EquivLentSubset<'_> = decode(&known_body, cx).unwrap();
    assert_eq!(
      (lent_sub.id, lent_sub.name, None),
      expected_subset,
      "{cx_name} lent subset"
    );

    let part_owned: PartialEquivMatrixTarget =
      partial_decode(&known_body, &subset_sel, cx).unwrap();
    assert_eq!(
      (part_owned.id, part_owned.name.as_deref(), part_owned.nick),
      (Some(7), Some("ada"), None),
      "{cx_name} partial owned"
    );
    let part_lent: PartialEquivMatrixTargetRef<'_> =
      partial_decode(&known_body, &subset_sel, cx).unwrap();
    assert_eq!(
      (part_lent.id(), part_lent.name(), part_lent.nick()),
      (Some(7), Some("ada"), None),
      "{cx_name} partial lent"
    );

    // Merge path also skips unheld target fields under `ERR_ON_UNKNOWN`.
    let merge_cx = (*cx).with_common(
      brina_proto::context::Common::default()
        .with_duplicates(brina_proto::context::DuplicateFieldPolicy::ProtobufMerge),
    );
    let merged_sub = EquivOwnedSubset {
      id: 1,
      name: "old".to_owned(),
    }
    .merge_body(&mut Reader::new(&known_body), &mut DecodeCx::new(&merge_cx))
    .unwrap();
    assert_eq!(merged_sub, owned_sub, "{cx_name} merge subset");

    // 2. Body with unknown tag 4 and body with wrong wire type on tag 3.
    for (label, bytes, err_at) in [
      ("unknown tag", body_with_unknown.as_slice(), unknown_at),
      ("wrong wire", body_with_wrong_wire.as_slice(), wrong_wire_at),
    ] {
      let hand_w = hand_read(bytes, true, cx);
      let hand_s = hand_read(bytes, false, cx);
      let ow = decode::<EquivOwnedWhole>(bytes, cx);
      let lw = decode::<EquivLentWhole<'_>>(bytes, cx);
      let os = decode::<EquivOwnedSubset>(bytes, cx);
      let ls = decode::<EquivLentSubset<'_>>(bytes, cx);
      let pw = partial_decode::<PartialEquivMatrixTarget, _>(bytes, &whole_sel, cx);
      let ps = partial_decode::<PartialEquivMatrixTarget, _>(bytes, &subset_sel, cx);
      let pwl = partial_decode::<PartialEquivMatrixTargetRef<'_>, _>(bytes, &whole_sel, cx);
      let psl = partial_decode::<PartialEquivMatrixTargetRef<'_>, _>(bytes, &subset_sel, cx);

      if cx_name == "strict" {
        let expected_err = DecodeError::new(DecodeErrorKind::UnknownField, err_at);
        assert_eq!(hand_w.unwrap_err(), expected_err, "{label} hand whole");
        assert_eq!(hand_s.unwrap_err(), expected_err, "{label} hand subset");
        assert_eq!(ow.unwrap_err(), expected_err, "{label} owned whole");
        assert_eq!(lw.unwrap_err(), expected_err, "{label} lent whole");
        assert_eq!(os.unwrap_err(), expected_err, "{label} owned subset");
        assert_eq!(ls.unwrap_err(), expected_err, "{label} lent subset");
        assert_eq!(pw.unwrap_err(), expected_err, "{label} partial owned whole");
        assert_eq!(
          ps.unwrap_err(),
          expected_err,
          "{label} partial owned subset"
        );
        assert_eq!(pwl.unwrap_err(), expected_err, "{label} partial lent whole");
        assert_eq!(
          psl.unwrap_err(),
          expected_err,
          "{label} partial lent subset"
        );
      } else {
        assert!(hand_w.is_ok(), "{label} hand whole lenient");
        assert!(hand_s.is_ok(), "{label} hand subset lenient");
        assert!(ow.is_ok(), "{label} owned whole lenient");
        assert!(lw.is_ok(), "{label} lent whole lenient");
        assert!(os.is_ok(), "{label} owned subset lenient");
        assert!(ls.is_ok(), "{label} lent subset lenient");
        assert!(pw.is_ok(), "{label} partial owned whole lenient");
        assert!(ps.is_ok(), "{label} partial owned subset lenient");
        assert!(pwl.is_ok(), "{label} partial lent whole lenient");
        assert!(psl.is_ok(), "{label} partial lent subset lenient");
      }
    }
  }
}

#[deny(warnings)]
mod non_camel_case_companions {
  use brina_derive::Brina;

  #[derive(Debug, Clone, PartialEq, Eq, Brina)]
  pub struct _Packet {
    #[brina(tag = 1)]
    pub id: u32,
  }

  #[derive(Debug, Clone, PartialEq, Eq, Brina)]
  #[brina(field_codecs)]
  pub struct _PacketCodecs {
    #[brina(tag = 1)]
    pub id: u32,
  }

  #[allow(non_camel_case_types)]
  #[derive(Debug, Clone, PartialEq, Eq, Brina)]
  #[brina(field_codecs)]
  pub struct snake_packet {
    #[brina(tag = 1)]
    pub id: u32,
  }
}

#[test]
fn non_camel_case_companions_compile_under_deny_warnings() {
  let cx = Context::default();
  let pkt = non_camel_case_companions::_Packet { id: 42 };
  let bytes = to_vec(&pkt, &cx).unwrap();
  let decoded: non_camel_case_companions::_Packet = decode(&bytes, &cx).unwrap();
  assert_eq!(decoded, pkt);
  let loan: non_camel_case_companions::_PacketRef<'_> = decode(&bytes, &cx).unwrap();
  assert_eq!(loan.id(), 42);

  let encoded = non_camel_case_companions::_PacketCodecs::encoder(Vec::new(), &cx)
    .encode_id(9u32)
    .unwrap()
    .finish()
    .unwrap();
  assert_eq!(
    decode::<non_camel_case_companions::_PacketCodecs>(&encoded, &cx).unwrap(),
    non_camel_case_companions::_PacketCodecs { id: 9 }
  );

  let snake = non_camel_case_companions::snake_packet { id: 5 };
  let sbytes = to_vec(&snake, &cx).unwrap();
  assert_eq!(
    decode::<non_camel_case_companions::snake_packet>(&sbytes, &cx).unwrap(),
    snake
  );
}

#[derive(Debug, Clone, PartialEq, Eq, Brina)]
#[brina(shapes(owned))]
struct r#AtomicPacket {
  #[brina(tag = 1)]
  r#type: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Brina)]
struct r#RawDebugPacket {
  #[brina(tag = 1)]
  r#type: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Brina)]
#[brina(repr = u8)]
enum r#Status {
  #[brina(number = 1)]
  Ready,
}

#[test]
fn raw_item_and_field_names_emit_without_raw_prefix_in_schema_and_debug() {
  use brina_proto::shape::Message;

  assert_eq!(<r#Packet as Message>::NAME, "Packet");
  assert_eq!(<r#AtomicPacket as Message>::NAME, "AtomicPacket");
  assert_eq!(<r#Status as Enum>::NAME, "Status");

  let cx = Context::default();
  let bytes = to_vec(&r#RawDebugPacket { r#type: 3 }, &cx).unwrap();
  let loan: RawDebugPacketRef<'_> = decode(&bytes, &cx).unwrap();
  let rendered = format!("{loan:?}");
  assert!(rendered.contains("RawDebugPacketRef"), "{rendered}");
  assert!(rendered.contains("type: 3"), "{rendered}");
  assert!(!rendered.contains("r#"), "{rendered}");
}

fn default_one() -> u32 {
  10
}

fn default_two() -> bool {
  true
}

#[derive(Debug, Clone, PartialEq, Eq, Brina)]
struct MultiDefaulted {
  #[brina(tag = 1, default = default_one)]
  first: u32,
  #[brina(tag = 2, default = default_two)]
  second: bool,
}

#[test]
fn multiple_defaulted_fields_classify_null_and_unknown_records() {
  use brina_proto::brina::{Flags, field::Head};

  let cx = Context::default();
  let strict = Context::default().with_flag(Flags::ERR_ON_UNKNOWN);

  // Unknown tag 9 is refused under strict decoding and skipped under lenient decoding.
  let unknown = [72, 1];
  assert_eq!(
    decode::<MultiDefaulted>(&unknown, &strict)
      .unwrap_err()
      .kind(),
    DecodeErrorKind::UnknownField
  );
  assert_eq!(
    decode::<MultiDefaulted>(&unknown, &cx).unwrap(),
    MultiDefaulted {
      first: 10,
      second: true,
    }
  );

  // Null records on defaulted tags are classified as known `Form::Null` (refused as
  // `UnexpectedNull`, not `UnknownField`), while a null record on an unknown tag is `UnknownField`.
  assert_eq!(
    decode::<MultiDefaulted>(Head::null(1).as_bytes(), &strict)
      .unwrap_err()
      .kind(),
    DecodeErrorKind::UnexpectedNull
  );
  assert_eq!(
    decode::<MultiDefaulted>(Head::null(2).as_bytes(), &strict)
      .unwrap_err()
      .kind(),
    DecodeErrorKind::UnexpectedNull
  );
  assert_eq!(
    decode::<MultiDefaulted>(Head::null(9).as_bytes(), &strict)
      .unwrap_err()
      .kind(),
    DecodeErrorKind::UnknownField
  );
}

#[deny(warnings)]
mod leading_underscore_selector_methods {
  use brina_derive::Brina;

  #[derive(Debug, Clone, PartialEq, Eq, Brina)]
  #[brina(shapes(owned, partial))]
  pub struct Packet {
    #[brina(tag = 1)]
    pub _id: u32,
  }

  brina_proto::message_selector! {
    tagged pub AllocPacketSelector [; A] AllocPacketIndex 1 {
      _id want__id set__id set__id_in: () = Id 0,
    }
  }
}

#[test]
fn leading_underscore_field_selector_methods_compile_under_deny_warnings() {
  use brina_proto::{alloc::Global, selector::Want};

  let cx = Context::default();
  let pkt = leading_underscore_selector_methods::Packet { _id: 7 };
  let bytes = to_vec(&pkt, &cx).unwrap();
  assert_eq!(
    decode::<leading_underscore_selector_methods::Packet>(&bytes, &cx).unwrap(),
    pkt
  );

  let mut sel = leading_underscore_selector_methods::PacketSelector::NONE;
  assert!(matches!(sel.want__id(), Want::None));
  sel.set__id(()).unwrap();
  assert!(matches!(sel.want__id(), Want::All));

  let mut alloc_sel: leading_underscore_selector_methods::AllocPacketSelector<Global> =
    leading_underscore_selector_methods::AllocPacketSelector::NONE;
  assert!(matches!(alloc_sel.want__id(), Want::None));
  alloc_sel.set__id(()).unwrap();
  assert!(matches!(alloc_sel.want__id(), Want::All));
  alloc_sel.set__id_in((), Global).unwrap();
  assert!(matches!(alloc_sel.want__id(), Want::All));
}
