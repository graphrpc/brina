#![no_std]
#![deny(missing_docs)]

//! Verifies that `#[derive(Brina)]` compiles and runs every heap-free form when `brina-proto` is
//! built with neither `std` nor `alloc`.

use brina_derive::Brina;

/// Scalar message with all four eager shapes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Brina)]
pub struct Scalar {
  /// Identifier.
  #[brina(tag = 1)]
  pub id: u32,
  /// Signed delta.
  #[brina(tag = 2)]
  pub delta: i64,
  /// Active flag.
  #[brina(tag = 3)]
  pub flag: bool,
}

/// Owned-only atomic scalar message.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Brina)]
#[brina(shapes(owned))]
pub struct AtomicScalar {
  /// Identifier.
  #[brina(tag = 1)]
  pub id: u32,
}

/// Owned and partial shapes with an optional scalar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Brina)]
#[brina(shapes(owned, partial))]
pub struct PartialOnly {
  /// Identifier.
  #[brina(tag = 1)]
  pub id: u32,
  /// Optional counter.
  #[brina(tag = 2)]
  pub count: Option<u32>,
}

/// Owned and partial shapes with field codecs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Brina)]
#[brina(shapes(owned, partial), field_codecs)]
pub struct FieldCodecPartial {
  /// Identifier.
  #[brina(tag = 1)]
  pub id: u32,
  /// Optional counter.
  #[brina(tag = 2)]
  pub count: Option<u32>,
}

/// Default four shapes with field codecs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Brina)]
#[brina(field_codecs)]
pub struct FieldCodecFull {
  /// Identifier.
  #[brina(tag = 1)]
  pub id: u32,
  /// Active flag.
  #[brina(tag = 2)]
  pub flag: bool,
}

/// Any-allocator scalar message with all four shapes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Brina)]
#[brina(allocator)]
pub struct AnyAllocFull {
  /// Identifier.
  #[brina(tag = 1)]
  pub id: u32,
  /// Signed delta.
  #[brina(tag = 2)]
  pub delta: i64,
}

/// Any-allocator scalar message with owned and partial shapes and an optional scalar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Brina)]
#[brina(allocator, shapes(owned, partial))]
pub struct AnyAllocPartial {
  /// Identifier.
  #[brina(tag = 1)]
  pub id: u32,
  /// Optional counter.
  #[brina(tag = 2)]
  pub count: Option<u32>,
}

/// Message with defaults, reservations, and `deny_unknown_fields`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Brina)]
#[brina(deny_unknown_fields, reserved(2, 5))]
pub struct Configured {
  /// Identifier with a default.
  #[brina(tag = 1, default = Self::initial_id)]
  pub id: u32,
  /// Flag with a free-function default.
  #[brina(tag = 3, default = default_flag)]
  pub flag: bool,
}

impl Configured {
  fn initial_id() -> u32 {
    7
  }
}

fn default_flag() -> bool {
  true
}

/// Optional scalar message with all four default shapes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Brina)]
pub struct OptionalScalarDefault {
  /// Optional counter.
  #[brina(tag = 1)]
  pub count: Option<u32>,
}

/// Nested default-shape scalar message with all four default shapes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Brina)]
pub struct NestedDefault {
  /// Nested child.
  #[brina(tag = 1)]
  pub child: Scalar,
  /// Optional scalar beside the nested child.
  #[brina(tag = 2)]
  pub count: Option<u32>,
}

/// Nested owned-only scalar message.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Brina)]
#[brina(shapes(owned))]
pub struct NestedOwned {
  /// Nested child.
  #[brina(tag = 1)]
  pub child: AtomicScalar,
}

/// Nested owned and partial scalar message.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Brina)]
#[brina(shapes(owned, partial))]
pub struct NestedPartial {
  /// Nested child.
  #[brina(tag = 1)]
  pub child: PartialOnly,
}

/// Equivalent owned representation of [`Scalar`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Brina)]
#[brina(equivalent = Scalar)]
pub struct ScalarAlt {
  /// Identifier.
  #[brina(tag = 1)]
  pub id: u32,
  /// Signed delta.
  #[brina(tag = 2)]
  pub delta: i64,
  /// Active flag.
  #[brina(tag = 3)]
  pub flag: bool,
}

/// Borrowing declaration with lendable references.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Brina)]
pub struct Borrowed<'a> {
  /// Identifier.
  #[brina(tag = 1)]
  pub id: u32,
  /// Borrowed UTF-8 text.
  #[brina(tag = 2)]
  pub text: &'a str,
  /// Borrowed bytes.
  #[brina(tag = 3, bytes)]
  pub raw: &'a [u8],
  /// Optional borrowed UTF-8 text.
  #[brina(tag = 4)]
  pub opt_text: Option<&'a str>,
  /// Optional borrowed bytes.
  #[brina(tag = 5, nullable(bytes))]
  pub opt_raw: Option<&'a [u8]>,
}

/// Write-only borrowing declaration with an unlendable reference.
#[derive(Debug, PartialEq, Eq, Brina)]
pub struct WriteOnly<'a> {
  /// Mutable text reference.
  #[brina(tag = 1)]
  pub text: &'a mut str,
}

/// Closed numbered enum.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Brina)]
#[brina(repr = u8)]
pub enum ClosedEnum {
  /// First variant.
  #[brina(number = 1)]
  One,
  /// Second variant.
  #[brina(number = 2)]
  Two,
}

/// Open numbered enum.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Brina)]
#[non_exhaustive]
#[brina(repr = i32)]
pub enum OpenEnum {
  /// Zero variant.
  #[brina(number = 0)]
  Zero,
  /// Unknown value.
  #[brina(unknown)]
  Other(i32),
}

/// Borrowed numeric list shape available without heap features.
pub type Values<'a> = <u32 as brina_proto::shape::Shape<brina_proto::sheer::Sheer>>::ListRef<'a>;

/// Borrowed nullable numeric list shape available without heap features.
pub type NullableValues<'a> =
  <u32 as brina_proto::shape::Shape<brina_proto::sheer::Sheer>>::NullListRef<'a>;

/// Borrowed `Option<u32>` list shape available without heap features.
pub type OptionValues<'a> =
  <Option<u32> as brina_proto::shape::Shape<brina_proto::sheer::Sheer>>::ListRef<'a>;

/// Borrowed enum list shape available without heap features.
pub type EnumValues<'a> =
  <ClosedEnum as brina_proto::shape::Shape<brina_proto::sheer::Sheer>>::ListRef<'a>;

/// Resolved heap-free borrowed list views.
pub struct HeaplessNumberLists<'a> {
  /// Plain `u32` values.
  pub values: brina_proto::numbers::Numbers<'a, u32>,
  /// Nullable `u32` values.
  pub nullable: brina_proto::numbers::Numbers<'a, Option<u32>>,
  /// `Option<u32>` values.
  pub optional: brina_proto::numbers::Numbers<'a, Option<u32>>,
  /// Enum values.
  pub enums: brina_proto::numbers::Numbers<'a, ClosedEnum>,
}

/// Confirms numeric and enum `Shape` list views resolve to `Numbers` without heap features.
pub fn assert_heapless_number_list_types<'a>(
  values: Values<'a>,
  nullable: NullableValues<'a>,
  optional: OptionValues<'a>,
  enums: EnumValues<'a>,
) -> HeaplessNumberLists<'a> {
  let _: <u32 as brina_proto::shape::Shape<brina_proto::sheer::Sheer>>::PartialListRef<'a> = values;
  let _: <u32 as brina_proto::shape::Shape<brina_proto::sheer::Sheer>>::NullPartialListRef<'a> =
    nullable;
  HeaplessNumberLists {
    values,
    nullable,
    optional,
    enums,
  }
}

#[cfg(test)]
mod tests {
  use core::mem::MaybeUninit;

  use brina_proto::{
    enumeration::Enum,
    shape::IntoOwnedShape,
    sheer::{Context, decode, encode, partial_decode},
  };

  use super::*;

  #[test]
  fn heap_free_derive_forms_round_trip() {
    let cx = Context::default();

    let scalar = Scalar {
      id: 42,
      delta: -9,
      flag: true,
    };
    let mut buf = [MaybeUninit::<u8>::uninit(); 64];
    let bytes = encode(&scalar, &mut buf, &cx).unwrap();
    let decoded: Scalar = decode(bytes, &cx).unwrap();
    assert_eq!(decoded, scalar);
    let borrowed: ScalarRef<'_> = decode(bytes, &cx).unwrap();
    assert_eq!(borrowed.id(), 42);
    assert_eq!(borrowed.delta(), -9);
    assert!(borrowed.flag());
    let mut dcx = brina_proto::context::DecodeCx::new(&cx);
    assert_eq!(borrowed.to_owned_shape(&mut dcx).unwrap(), scalar);

    let alt: ScalarAlt = decode(bytes, &cx).unwrap();
    assert_eq!(
      alt,
      ScalarAlt {
        id: 42,
        delta: -9,
        flag: true
      }
    );

    let configured: Configured = decode(&[], &cx).unwrap();
    assert_eq!(configured, Configured { id: 7, flag: true });

    let any = AnyAllocFull { id: 3, delta: 11 };
    let mut any_buf = [MaybeUninit::<u8>::uninit(); 64];
    let any_bytes = encode(&any, &mut any_buf, &cx).unwrap();
    assert_eq!(AnyAllocFull::decode(any_bytes, &cx).unwrap(), any);

    let mut fc_buf = [MaybeUninit::<u8>::uninit(); 64];
    let fc_written = FieldCodecPartial::encoder(&mut fc_buf[..], &cx)
      .encode_id(55)
      .unwrap()
      .encode_count(Some(99))
      .unwrap()
      .finish()
      .unwrap();
    let mut dec = FieldCodecPartial::decoder(fc_written, &cx);
    let mut saw_id = None;
    let mut saw_count = None;
    while let Some(field) = dec.next().unwrap() {
      match field {
        FieldCodecPartialField::Id(v) => saw_id = Some(v.decode().unwrap()),
        FieldCodecPartialField::Count(v) => saw_count = Some(v.decode().unwrap()),
      }
    }
    assert_eq!(saw_id, Some(55));
    assert_eq!(saw_count, Some(Some(99)));

    let sel = FieldCodecPartialSelector::of(&[FieldCodecPartialIndex::Id]);
    let mut pfc_buf = [MaybeUninit::<u8>::uninit(); 64];
    let pfc_written = FieldCodecPartial::partial_encoder(&mut pfc_buf[..], &sel, &cx)
      .encode_id(55)
      .unwrap()
      .finish()
      .unwrap();
    let mut pdec = FieldCodecPartial::partial_decoder(pfc_written, &sel, &cx);
    let mut partial_id = None;
    while let Some(field) = pdec.next().unwrap() {
      match field {
        PartialFieldCodecPartialField::Id(v) => partial_id = Some(v.decode().unwrap()),
        PartialFieldCodecPartialField::Count(v) => {
          let _: u32 = v.decode().unwrap();
        }
      }
    }
    assert_eq!(partial_id, Some(55));

    let nested = NestedPartial {
      child: PartialOnly {
        id: 10,
        count: Some(20),
      },
    };
    let mut nested_buf = [MaybeUninit::<u8>::uninit(); 64];
    let nested_bytes = encode(&nested, &mut nested_buf, &cx).unwrap();
    let nested_part: PartialNestedPartial =
      partial_decode(nested_bytes, &NestedPartialSelector::ALL, &cx).unwrap();
    assert_eq!(nested_part.complete().unwrap(), nested);

    let opt_default = OptionalScalarDefault { count: Some(77) };
    let mut opt_buf = [MaybeUninit::<u8>::uninit(); 32];
    let opt_bytes = encode(&opt_default, &mut opt_buf, &cx).unwrap();
    let opt_ref: OptionalScalarDefaultRef<'_> = decode(opt_bytes, &cx).unwrap();
    assert_eq!(opt_ref.count(), Some(77));
    assert_eq!(opt_ref.to_owned_shape(&mut dcx).unwrap(), opt_default);
    let opt_part_ref: PartialOptionalScalarDefaultRef<'_> =
      partial_decode(opt_bytes, &OptionalScalarDefaultSelector::ALL, &cx).unwrap();
    assert_eq!(opt_part_ref.count(), Some(77));

    let nested_default = NestedDefault {
      child: scalar,
      count: Some(5),
    };
    let mut nd_buf = [MaybeUninit::<u8>::uninit(); 64];
    let nd_bytes = encode(&nested_default, &mut nd_buf, &cx).unwrap();
    let nd_ref: NestedDefaultRef<'_> = decode(nd_bytes, &cx).unwrap();
    assert_eq!(nd_ref.child().id(), 42);
    assert_eq!(nd_ref.count(), Some(5));
    assert_eq!(nd_ref.to_owned_shape(&mut dcx).unwrap(), nested_default);
    let nd_part_ref: PartialNestedDefaultRef<'_> =
      partial_decode(nd_bytes, &NestedDefaultSelector::ALL, &cx).unwrap();
    assert_eq!(nd_part_ref.child().unwrap().id(), Some(42));
    assert_eq!(nd_part_ref.count(), Some(5));

    let borrowed_val = Borrowed {
      id: 1,
      text: "hello",
      raw: b"abc",
      opt_text: Some("world"),
      opt_raw: Some(b"xyz"),
    };
    let mut bbuf = [MaybeUninit::<u8>::uninit(); 64];
    let bbytes = encode(&borrowed_val, &mut bbuf, &cx).unwrap();
    let bdec: Borrowed<'_> = decode(bbytes, &cx).unwrap();
    assert_eq!(bdec, borrowed_val);

    let mut text = *b"hi";
    let wo = WriteOnly {
      text: core::str::from_utf8_mut(&mut text).unwrap(),
    };
    let mut wbuf = [MaybeUninit::<u8>::uninit(); 32];
    let wbytes = encode(&wo, &mut wbuf, &cx).unwrap();
    assert!(!wbytes.is_empty());

    assert_eq!(ClosedEnum::from_number(1), Some(ClosedEnum::One));
    assert_eq!(OpenEnum::from_number(99), Some(OpenEnum::Other(99)));

    let nums: Values<'_> = brina_proto::numbers::Numbers::from_slice(&[10, 20, 30]);
    let opt_nums: OptionValues<'_> =
      brina_proto::numbers::Numbers::from_slice(&[Some(1), None, Some(3)]);
    let enum_nums: EnumValues<'_> =
      brina_proto::numbers::Numbers::from_slice(&[ClosedEnum::One, ClosedEnum::Two]);
    let resolved = assert_heapless_number_list_types(nums, opt_nums.clone(), opt_nums, enum_nums);
    assert_eq!(resolved.values.len(), 3);
    assert_eq!(resolved.values.get(1), Some(20));
    assert_eq!(resolved.optional.get(1), Some(None));
    assert_eq!(resolved.enums.get(0), Some(ClosedEnum::One));
  }
}
