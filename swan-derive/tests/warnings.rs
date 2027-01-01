#![deny(warnings)]

use core::{
  future::Future,
  pin::pin,
  task::{Context as TaskContext, Poll, Waker},
};
use swan_derive::Swan;
use swan_proto::{
  codec::{Decode, Encode},
  context::{DecodeCx, SizeCx, WriteCx},
  marker::ObjectMarker,
  selector::Want,
  sheer::{self, Context},
};

fn block_on<F: Future>(future: F) -> F::Output {
  let mut future = pin!(future);
  let mut cx = TaskContext::from_waker(Waker::noop());
  match future.as_mut().poll(&mut cx) {
    Poll::Ready(out) => out,
    Poll::Pending => panic!("ready future unexpectedly returned Pending"),
  }
}

fn default_u32() -> u32 {
  7
}

mod non_snake_case_fields {
  use super::*;

  #[derive(Debug, Clone, PartialEq, Swan)]
  pub struct LeadingUnderscoreAll {
    #[swan(tag = 1)]
    pub _id: u32,
    #[swan(tag = 2)]
    pub _name: String,
    #[swan(tag = 3)]
    pub _opt: Option<String>,
    #[swan(tag = 4, default = default_u32)]
    pub _count: u32,
  }

  #[derive(Debug, Clone, PartialEq, Swan)]
  #[swan(field_codecs)]
  pub struct LeadingUnderscoreAllCodecs {
    #[swan(tag = 1)]
    pub _id: u32,
    #[swan(tag = 2)]
    pub _name: String,
    #[swan(tag = 3)]
    pub _opt: Option<String>,
  }

  #[derive(Debug, Clone, PartialEq, Swan)]
  #[swan(shapes(owned))]
  pub struct LeadingUnderscoreOwned {
    #[swan(tag = 1)]
    pub _id: u32,
    #[swan(tag = 2)]
    pub _flag: bool,
  }

  #[derive(Debug, Clone, PartialEq, Swan)]
  #[swan(shapes(owned), field_codecs)]
  pub struct LeadingUnderscoreOwnedCodecs {
    #[swan(tag = 1)]
    pub _id: u32,
    #[swan(tag = 2)]
    pub _flag: bool,
  }

  #[derive(Debug, Clone, PartialEq, Swan)]
  #[swan(shapes(owned, borrowed))]
  pub struct LeadingUnderscoreBorrowed {
    #[swan(tag = 1)]
    pub _id: u32,
    #[swan(tag = 2)]
    pub _name: String,
  }

  #[derive(Debug, Clone, PartialEq, Swan)]
  #[swan(shapes(owned, borrowed), field_codecs)]
  pub struct LeadingUnderscoreBorrowedCodecs {
    #[swan(tag = 1)]
    pub _id: u32,
    #[swan(tag = 2)]
    pub _name: String,
  }

  #[derive(Debug, Clone, PartialEq, Swan)]
  #[swan(shapes(owned, partial))]
  pub struct LeadingUnderscorePartial {
    #[swan(tag = 1)]
    pub _id: u32,
    #[swan(tag = 2)]
    pub _name: String,
  }

  #[derive(Debug, Clone, PartialEq, Swan)]
  #[swan(shapes(owned, partial), field_codecs)]
  pub struct LeadingUnderscorePartialCodecs {
    #[swan(tag = 1)]
    pub _id: u32,
    #[swan(tag = 2)]
    pub _name: String,
  }

  #[allow(non_snake_case)]
  #[derive(Debug, Clone, PartialEq, Swan)]
  pub struct MixedCaseAll {
    #[swan(tag = 1)]
    pub userId: u32,
    #[swan(tag = 2)]
    pub displayName: String,
    #[swan(tag = 3)]
    pub optTag_: Option<u32>,
    #[swan(tag = 4, default = default_u32)]
    pub retryCount: u32,
  }

  #[allow(non_snake_case)]
  #[derive(Debug, Clone, PartialEq, Swan)]
  #[swan(field_codecs)]
  pub struct MixedCaseAllCodecs {
    #[swan(tag = 1)]
    pub userId: u32,
    #[swan(tag = 2)]
    pub displayName: String,
    #[swan(tag = 3)]
    pub _inner: LeadingUnderscoreAll,
  }

  #[allow(non_snake_case)]
  #[derive(Debug, Clone, PartialEq, Swan)]
  #[swan(shapes(owned))]
  pub struct MixedCaseOwned {
    #[swan(tag = 1)]
    pub userId: u32,
  }

  #[allow(non_snake_case)]
  #[derive(Debug, Clone, PartialEq, Swan)]
  #[swan(shapes(owned), field_codecs)]
  pub struct MixedCaseOwnedCodecs {
    #[swan(tag = 1)]
    pub userId: u32,
  }

  #[allow(non_snake_case)]
  #[derive(Debug, Clone, PartialEq, Swan)]
  #[swan(shapes(owned, borrowed))]
  pub struct MixedCaseBorrowed {
    #[swan(tag = 1)]
    pub userId: u32,
    #[swan(tag = 2)]
    pub displayName: String,
  }

  #[allow(non_snake_case)]
  #[derive(Debug, Clone, PartialEq, Swan)]
  #[swan(shapes(owned, borrowed), field_codecs)]
  pub struct MixedCaseBorrowedCodecs {
    #[swan(tag = 1)]
    pub userId: u32,
    #[swan(tag = 2)]
    pub displayName: String,
  }

  #[allow(non_snake_case)]
  #[derive(Debug, Clone, PartialEq, Swan)]
  #[swan(shapes(owned, partial))]
  pub struct MixedCasePartial {
    #[swan(tag = 1)]
    pub userId: u32,
    #[swan(tag = 2)]
    pub displayName: String,
  }

  #[allow(non_snake_case)]
  #[derive(Debug, Clone, PartialEq, Swan)]
  #[swan(shapes(owned, partial), field_codecs)]
  pub struct MixedCasePartialCodecs {
    #[swan(tag = 1)]
    pub userId: u32,
    #[swan(tag = 2)]
    pub displayName: String,
  }

  #[allow(non_snake_case)]
  #[derive(Debug, Clone, PartialEq, Swan)]
  #[swan(allocator)]
  pub struct MixedCaseAlloc {
    #[swan(tag = 1)]
    pub _id: u32,
    #[swan(tag = 2)]
    pub isActive: bool,
  }

  #[allow(non_snake_case)]
  #[derive(Debug, Clone, PartialEq, Swan)]
  pub struct MixedCaseBorrowing<'a> {
    #[swan(tag = 1)]
    pub _id: u32,
    #[swan(tag = 2)]
    pub userName: &'a str,
    #[swan(tag = 3, nullable(bytes))]
    pub _rawBytes: Option<&'a [u8]>,
  }

  #[allow(non_snake_case)]
  #[derive(Debug, Clone, PartialEq, Swan)]
  #[swan(equivalent = MixedCaseAllCodecs)]
  pub struct MixedCaseEquiv<'a> {
    #[swan(tag = 1)]
    pub userId: u32,
    #[swan(tag = 2)]
    pub displayName: &'a str,
    #[swan(tag = 3)]
    pub _inner: LeadingUnderscoreAll,
  }

  #[test]
  fn non_snake_case_methods_and_round_trips() {
    let cx = Context::default();

    let value = LeadingUnderscoreAll {
      _id: 11,
      _name: "ada".to_owned(),
      _opt: Some("ok".to_owned()),
      _count: 9,
    };
    let bytes = sheer::to_vec(&value, &cx).unwrap();
    let decoded: LeadingUnderscoreAll = sheer::decode(&bytes, &cx).unwrap();
    assert_eq!(decoded, value);

    let loan: LeadingUnderscoreAllRef<'_> = sheer::decode(&bytes, &cx).unwrap();
    assert_eq!(loan._id(), 11);
    assert_eq!(loan._name(), "ada");
    assert_eq!(loan._opt(), Some("ok"));
    assert_eq!(loan._count(), Some(9));
    assert_eq!(loan.clone().into__id(), 11);
    assert_eq!(loan.into__name(), "ada");

    let mut sel = LeadingUnderscoreAllSelector::NONE;
    sel.set__id(()).unwrap();
    sel.set__name(()).unwrap();
    assert!(matches!(sel.want__id(), Want::All));
    assert!(matches!(sel.want__name(), Want::All));
    let retained = block_on(
      sel
        .retain__id(async { Ok::<_, ()>(true) })
        .retain__name(async { Ok::<_, ()>(false) })
        .join(),
    )
    .unwrap();
    assert!(matches!(retained.want__id(), Want::All));
    assert!(matches!(retained.want__name(), Want::None));

    let part: PartialLeadingUnderscoreAll = sheer::partial_decode(&bytes, &retained, &cx).unwrap();
    assert_eq!(part._id, Some(11));
    assert_eq!(part._name, None);
    let part_ref: PartialLeadingUnderscoreAllRef<'_> =
      sheer::partial_decode(&bytes, &retained, &cx).unwrap();
    assert_eq!(part_ref._id(), Some(11));
    assert_eq!(part_ref.into__id(), Some(11));

    let encoded = LeadingUnderscoreAllCodecs::encoder(Vec::new(), &cx)
      .encode__id(11u32)
      .unwrap()
      .fetch__name(async { Ok::<_, swan_proto::error::EncodeError>("ada") })
      .encode__opt(Some("ok"))
      .unwrap();
    let encoded = block_on(encoded.join()).unwrap().finish().unwrap();
    let decoded_codecs: LeadingUnderscoreAllCodecs = sheer::decode(&encoded, &cx).unwrap();
    assert_eq!(decoded_codecs._id, 11);
    assert_eq!(decoded_codecs._name, "ada");
    assert_eq!(decoded_codecs._opt.as_deref(), Some("ok"));

    let mixed = MixedCaseAllCodecs {
      userId: 42,
      displayName: "grace".to_owned(),
      _inner: value.clone(),
    };
    let mbytes = sheer::to_vec(&mixed, &cx).unwrap();
    let mloan: MixedCaseAllCodecsRef<'_> = sheer::decode(&mbytes, &cx).unwrap();
    assert_eq!(mloan.userId(), 42);
    assert_eq!(mloan.displayName(), "grace");
    assert_eq!(mloan._inner()._id(), 11);
    assert_eq!(mloan.clone().into_userId(), 42);
    assert_eq!(mloan.into_displayName(), "grace");

    let mut msel = MixedCaseAllCodecsSelector::NONE;
    msel.set_userId(()).unwrap();
    msel.set__inner(LeadingUnderscoreAllSelector::ALL).unwrap();
    assert!(matches!(msel.want_userId(), Want::All));
    assert!(matches!(msel.want__inner(), Want::All));

    let mut part_bytes = Vec::new();
    let p_enc = MixedCaseAllCodecs::partial_encoder(&mut part_bytes, &msel, &cx)
      .encode_userId(42u32)
      .unwrap()
      .encode_displayName("grace")
      .unwrap()
      .encode__inner(&value)
      .unwrap();
    p_enc.finish().unwrap();
    let mpart: PartialMixedCaseAllCodecs = sheer::partial_decode(&part_bytes, &msel, &cx).unwrap();
    assert_eq!(mpart.userId, Some(42));
    assert_eq!(mpart.displayName, None);

    let equiv = MixedCaseEquiv {
      userId: 42,
      displayName: "grace",
      _inner: value.clone(),
    };
    let len =
      <MixedCaseEquiv<'_> as Encode<sheer::Sheer, ObjectMarker<MixedCaseAllCodecs>>>::encoded_len(
        &equiv,
        &mut SizeCx::new(&cx),
      );
    let mut ebuf = vec![0u8; len];
    let mut wcx = WriteCx::new(&cx);
    <MixedCaseEquiv<'_> as Encode<sheer::Sheer, ObjectMarker<MixedCaseAllCodecs>>>::encode(
      &equiv,
      &mut sheer::Out::new(&mut ebuf),
      &mut wcx,
    )
    .unwrap();
    let mut reader = sheer::Reader::new(&ebuf);
    let decoded_equiv = <MixedCaseEquiv<'_> as Decode<
      '_,
      sheer::Sheer,
      ObjectMarker<MixedCaseAllCodecs>,
    >>::decode(&mut reader, &mut DecodeCx::new(&cx))
    .unwrap();
    assert_eq!(decoded_equiv, equiv);

    let borrowed = MixedCaseBorrowing {
      _id: 3,
      userName: "lin",
      _rawBytes: Some(b"xy"),
    };
    let bbytes = sheer::to_vec(&borrowed, &cx).unwrap();
    let bdec: MixedCaseBorrowing<'_> = sheer::decode(&bbytes, &cx).unwrap();
    assert_eq!(bdec, borrowed);

    let alloc_msg = MixedCaseAlloc {
      _id: 8,
      isActive: true,
    };
    let abytes = sheer::to_vec(&alloc_msg, &cx).unwrap();
    let adec = MixedCaseAlloc::decode(&abytes, &cx).unwrap();
    assert_eq!(adec, alloc_msg);

    let _owned = LeadingUnderscoreOwned {
      _id: 1,
      _flag: true,
    };
    let _owned_c = LeadingUnderscoreOwnedCodecs {
      _id: 1,
      _flag: false,
    };
    let _b = LeadingUnderscoreBorrowed {
      _id: 1,
      _name: String::new(),
    };
    let _bc = LeadingUnderscoreBorrowedCodecs {
      _id: 1,
      _name: String::new(),
    };
    let _p = LeadingUnderscorePartial {
      _id: 1,
      _name: String::new(),
    };
    let _pc = LeadingUnderscorePartialCodecs {
      _id: 1,
      _name: String::new(),
    };
    let _ma = MixedCaseAll {
      userId: 1,
      displayName: String::new(),
      optTag_: None,
      retryCount: 2,
    };
    let _mo = MixedCaseOwned { userId: 1 };
    let _moc = MixedCaseOwnedCodecs { userId: 1 };
    let _mb = MixedCaseBorrowed {
      userId: 1,
      displayName: String::new(),
    };
    let _mbc = MixedCaseBorrowedCodecs {
      userId: 1,
      displayName: String::new(),
    };
    let _mp = MixedCasePartial {
      userId: 1,
      displayName: String::new(),
    };
    let _mpc = MixedCasePartialCodecs {
      userId: 1,
      displayName: String::new(),
    };
  }
}

mod deprecated_items {
  use super::*;
  use swan_proto::enumeration::Enum;

  #[deprecated(note = "use a newer message")]
  #[derive(Debug, Clone, PartialEq, Swan)]
  pub struct DeprecatedAll {
    #[swan(tag = 1)]
    pub id: u32,
    #[swan(tag = 2)]
    pub name: String,
    #[swan(tag = 3, default = default_u32)]
    pub count: u32,
  }

  #[deprecated(note = "use a newer message")]
  #[derive(Debug, Clone, PartialEq, Swan)]
  #[swan(field_codecs)]
  pub struct DeprecatedAllCodecs {
    #[swan(tag = 1)]
    pub id: u32,
    #[swan(tag = 2)]
    pub name: String,
  }

  #[deprecated]
  #[derive(Debug, Clone, PartialEq, Swan)]
  #[swan(shapes(owned))]
  pub struct DeprecatedOwned {
    #[swan(tag = 1)]
    pub id: u32,
  }

  #[deprecated]
  #[derive(Debug, Clone, PartialEq, Swan)]
  #[swan(shapes(owned), field_codecs)]
  pub struct DeprecatedOwnedCodecs {
    #[swan(tag = 1)]
    pub id: u32,
  }

  #[deprecated]
  #[derive(Debug, Clone, PartialEq, Swan)]
  #[swan(shapes(owned, borrowed))]
  pub struct DeprecatedBorrowed {
    #[swan(tag = 1)]
    pub id: u32,
    #[swan(tag = 2)]
    pub name: String,
  }

  #[deprecated]
  #[derive(Debug, Clone, PartialEq, Swan)]
  #[swan(shapes(owned, borrowed), field_codecs)]
  pub struct DeprecatedBorrowedCodecs {
    #[swan(tag = 1)]
    pub id: u32,
    #[swan(tag = 2)]
    pub name: String,
  }

  #[deprecated]
  #[derive(Debug, Clone, PartialEq, Swan)]
  #[swan(shapes(owned, partial))]
  pub struct DeprecatedPartial {
    #[swan(tag = 1)]
    pub id: u32,
    #[swan(tag = 2)]
    pub name: String,
  }

  #[deprecated]
  #[derive(Debug, Clone, PartialEq, Swan)]
  #[swan(shapes(owned, partial), field_codecs)]
  pub struct DeprecatedPartialCodecs {
    #[swan(tag = 1)]
    pub id: u32,
    #[swan(tag = 2)]
    pub name: String,
  }

  #[deprecated]
  #[derive(Debug, Clone, PartialEq, Swan)]
  #[swan(allocator)]
  pub struct DeprecatedAlloc {
    #[swan(tag = 1)]
    pub id: u32,
    #[swan(tag = 2)]
    pub ok: bool,
  }

  #[deprecated]
  #[derive(Debug, Clone, PartialEq, Swan)]
  pub struct DeprecatedBorrowing<'a> {
    #[swan(tag = 1)]
    pub id: u32,
    #[swan(tag = 2)]
    pub text: &'a str,
  }

  #[deprecated]
  #[derive(Debug, Clone, PartialEq, Swan)]
  #[swan(equivalent = DeprecatedAllCodecs)]
  pub struct DeprecatedEquiv<'a> {
    #[swan(tag = 1)]
    pub id: u32,
    #[swan(tag = 2)]
    pub name: &'a str,
  }

  #[derive(Debug, Clone, PartialEq, Swan)]
  #[swan(equivalent = DeprecatedAllCodecs)]
  pub struct CurrentEquivForDeprecated<'a> {
    #[swan(tag = 1)]
    pub id: u32,
    #[swan(tag = 2)]
    pub name: &'a str,
  }

  #[derive(Debug, Clone, PartialEq, Swan)]
  pub struct HoldsDeprecatedField {
    #[swan(tag = 1)]
    pub id: u32,
    #[deprecated(note = "use `id`")]
    #[swan(tag = 2)]
    pub old_id: u32,
  }

  #[derive(Debug, Clone, PartialEq, Swan)]
  #[swan(field_codecs)]
  pub struct HoldsDeprecatedNestedAll {
    #[swan(tag = 1)]
    pub id: u32,
    #[allow(deprecated)]
    #[swan(tag = 2)]
    pub old: DeprecatedAll,
  }

  #[derive(Debug, Clone, PartialEq, Swan)]
  #[swan(shapes(owned))]
  pub struct HoldsDeprecatedNestedOwned {
    #[allow(deprecated)]
    #[swan(tag = 1)]
    pub old: DeprecatedOwned,
  }

  #[deprecated(note = "use `CurrentColor`")]
  #[derive(Debug, Clone, Copy, PartialEq, Eq, Swan)]
  #[swan(repr = u8)]
  pub enum DeprecatedClosedEnum {
    #[swan(number = 1)]
    Red,
    #[swan(number = 2)]
    Green,
  }

  #[deprecated(note = "use `CurrentOpenColor`")]
  #[derive(Debug, Clone, Copy, PartialEq, Eq, Swan)]
  #[swan(repr = u16)]
  #[non_exhaustive]
  pub enum DeprecatedOpenEnum {
    #[swan(number = 1)]
    Red,
    #[swan(unknown)]
    Other(u16),
  }

  #[derive(Debug, Clone, Copy, PartialEq, Eq, Swan)]
  #[swan(repr = u8)]
  pub enum ColorWithDeprecatedVariant {
    #[swan(number = 1)]
    Red,
    #[deprecated(note = "use `Red`")]
    #[swan(number = 2)]
    Blue,
  }

  #[derive(Debug, Clone, Copy, PartialEq, Eq, Swan)]
  #[swan(repr = u8)]
  #[non_exhaustive]
  pub enum OpenColorWithDeprecatedVariant {
    #[swan(number = 1)]
    Red,
    #[deprecated(note = "use `Red`")]
    #[swan(number = 2)]
    Blue,
    #[deprecated(note = "legacy catch-all")]
    #[swan(unknown)]
    Other(u8),
  }

  #[test]
  #[allow(deprecated)]
  fn deprecated_items_round_trip() {
    let cx = Context::default();

    let msg = DeprecatedAll {
      id: 7,
      name: "legacy".to_owned(),
      count: 3,
    };
    let bytes = sheer::to_vec(&msg, &cx).unwrap();
    let decoded: DeprecatedAll = sheer::decode(&bytes, &cx).unwrap();
    assert_eq!(decoded, msg);
    let loan: DeprecatedAllRef<'_> = sheer::decode(&bytes, &cx).unwrap();
    assert_eq!(
      (loan.id(), loan.name(), loan.count()),
      (7, "legacy", Some(3))
    );

    let cbytes = DeprecatedAllCodecs::encoder(Vec::new(), &cx)
      .encode_id(7u32)
      .unwrap()
      .encode_name("legacy")
      .unwrap()
      .finish()
      .unwrap();
    let cdec: DeprecatedAllCodecs = sheer::decode(&cbytes, &cx).unwrap();
    assert_eq!((cdec.id, cdec.name.as_str()), (7, "legacy"));

    let holder = HoldsDeprecatedNestedAll {
      id: 1,
      old: msg.clone(),
    };
    let hbytes = sheer::to_vec(&holder, &cx).unwrap();
    let hdec: HoldsDeprecatedNestedAll = sheer::decode(&hbytes, &cx).unwrap();
    assert_eq!(hdec, holder);

    let field_dep = HoldsDeprecatedField { id: 1, old_id: 2 };
    let fbytes = sheer::to_vec(&field_dep, &cx).unwrap();
    let fdec: HoldsDeprecatedField = sheer::decode(&fbytes, &cx).unwrap();
    assert_eq!(fdec, field_dep);

    let borrowed = DeprecatedBorrowing { id: 5, text: "hi" };
    let bbytes = sheer::to_vec(&borrowed, &cx).unwrap();
    let bdec: DeprecatedBorrowing<'_> = sheer::decode(&bbytes, &cx).unwrap();
    assert_eq!(bdec, borrowed);

    let alloc_msg = DeprecatedAlloc { id: 9, ok: true };
    let abytes = sheer::to_vec(&alloc_msg, &cx).unwrap();
    assert_eq!(DeprecatedAlloc::decode(&abytes, &cx).unwrap(), alloc_msg);

    let equiv = DeprecatedEquiv {
      id: 7,
      name: "legacy",
    };
    let elen =
      <DeprecatedEquiv<'_> as Encode<sheer::Sheer, ObjectMarker<DeprecatedAllCodecs>>>::encoded_len(
        &equiv,
        &mut SizeCx::new(&cx),
      );
    let mut ebuf = vec![0u8; elen];
    <DeprecatedEquiv<'_> as Encode<sheer::Sheer, ObjectMarker<DeprecatedAllCodecs>>>::encode(
      &equiv,
      &mut sheer::Out::new(&mut ebuf),
      &mut WriteCx::new(&cx),
    )
    .unwrap();
    let mut reader = sheer::Reader::new(&ebuf);
    let current_equiv = <CurrentEquivForDeprecated<'_> as Decode<
      '_,
      sheer::Sheer,
      ObjectMarker<DeprecatedAllCodecs>,
    >>::decode(&mut reader, &mut DecodeCx::new(&cx))
    .unwrap();
    assert_eq!(
      current_equiv,
      CurrentEquivForDeprecated {
        id: 7,
        name: "legacy",
      }
    );

    assert_eq!(
      DeprecatedClosedEnum::from_number(1),
      Some(DeprecatedClosedEnum::Red)
    );
    assert_eq!(DeprecatedClosedEnum::Green.number(), 2);
    assert_eq!(
      DeprecatedOpenEnum::from_number(99),
      Some(DeprecatedOpenEnum::Other(99))
    );
    assert_eq!(
      ColorWithDeprecatedVariant::from_number(2),
      Some(ColorWithDeprecatedVariant::Blue)
    );
    assert_eq!(ColorWithDeprecatedVariant::Blue.number(), 2);
    assert_eq!(
      OpenColorWithDeprecatedVariant::from_number(2),
      Some(OpenColorWithDeprecatedVariant::Blue)
    );
    assert_eq!(
      OpenColorWithDeprecatedVariant::from_number(77),
      Some(OpenColorWithDeprecatedVariant::Other(77))
    );

    let _o = DeprecatedOwned { id: 1 };
    let _oc = DeprecatedOwnedCodecs { id: 1 };
    let _b = DeprecatedBorrowed {
      id: 1,
      name: String::new(),
    };
    let _bc = DeprecatedBorrowedCodecs {
      id: 1,
      name: String::new(),
    };
    let _p = DeprecatedPartial {
      id: 1,
      name: String::new(),
    };
    let _pc = DeprecatedPartialCodecs {
      id: 1,
      name: String::new(),
    };
    let _ho = HoldsDeprecatedNestedOwned {
      old: DeprecatedOwned { id: 1 },
    };
  }
}

mod shared_affix_fields {
  use super::*;

  #[derive(Debug, Clone, PartialEq, Swan)]
  pub(crate) struct SharedPrefixAll {
    #[swan(tag = 1)]
    pub(crate) user_id: u32,
    #[swan(tag = 2)]
    pub(crate) user_name: String,
    #[swan(tag = 3)]
    pub(crate) user_email: Option<String>,
  }

  #[derive(Debug, Clone, PartialEq, Swan)]
  #[swan(field_codecs)]
  pub(crate) struct SharedPrefixAllCodecs {
    #[swan(tag = 1)]
    pub(crate) user_id: u32,
    #[swan(tag = 2)]
    pub(crate) user_name: String,
    #[swan(tag = 3)]
    pub(crate) user_email: Option<String>,
  }

  #[derive(Debug, Clone, PartialEq, Swan)]
  #[swan(shapes(owned))]
  struct SharedPrefixOwned {
    #[swan(tag = 1)]
    user_id: u32,
    #[swan(tag = 2)]
    user_name: String,
    #[swan(tag = 3)]
    user_email: Option<String>,
  }

  #[derive(Debug, Clone, PartialEq, Swan)]
  #[swan(shapes(owned), field_codecs)]
  struct SharedPrefixOwnedCodecs {
    #[swan(tag = 1)]
    user_id: u32,
    #[swan(tag = 2)]
    user_name: String,
    #[swan(tag = 3)]
    user_email: Option<String>,
  }

  #[derive(Debug, Clone, PartialEq, Swan)]
  #[swan(shapes(owned, borrowed))]
  pub struct SharedPrefixBorrowed {
    #[swan(tag = 1)]
    pub user_id: u32,
    #[swan(tag = 2)]
    pub user_name: String,
    #[swan(tag = 3)]
    pub user_email: Option<String>,
  }

  #[derive(Debug, Clone, PartialEq, Swan)]
  #[swan(shapes(owned, borrowed), field_codecs)]
  pub struct SharedPrefixBorrowedCodecs {
    #[swan(tag = 1)]
    pub user_id: u32,
    #[swan(tag = 2)]
    pub user_name: String,
    #[swan(tag = 3)]
    pub user_email: Option<String>,
  }

  #[derive(Debug, Clone, PartialEq, Swan)]
  #[swan(shapes(owned, partial))]
  pub(crate) struct SharedPrefixPartial {
    #[swan(tag = 1)]
    pub(crate) user_id: u32,
    #[swan(tag = 2)]
    pub(crate) user_name: String,
    #[swan(tag = 3)]
    pub(crate) user_email: Option<String>,
  }

  #[derive(Debug, Clone, PartialEq, Swan)]
  #[swan(shapes(owned, partial), field_codecs)]
  pub(crate) struct SharedPrefixPartialCodecs {
    #[swan(tag = 1)]
    pub(crate) user_id: u32,
    #[swan(tag = 2)]
    pub(crate) user_name: String,
    #[swan(tag = 3)]
    pub(crate) user_email: Option<String>,
  }

  #[derive(Debug, Clone, PartialEq, Swan)]
  #[swan(allocator)]
  struct SharedPrefixAlloc {
    #[swan(tag = 1)]
    user_id: u32,
    #[swan(tag = 2)]
    user_code: i64,
    #[swan(tag = 3)]
    user_active: bool,
  }

  #[derive(Debug, Clone, PartialEq, Swan)]
  struct SharedPrefixBorrowing<'a> {
    #[swan(tag = 1)]
    user_id: u32,
    #[swan(tag = 2)]
    user_name: &'a str,
    #[swan(tag = 3)]
    user_email: Option<&'a str>,
  }

  #[derive(Debug, Clone, PartialEq, Swan)]
  #[swan(equivalent = SharedPrefixAllCodecs)]
  struct SharedPrefixEquiv<'a> {
    #[swan(tag = 1)]
    user_id: u32,
    #[swan(tag = 2)]
    user_name: &'a str,
    #[swan(tag = 3)]
    user_email: Option<&'a str>,
  }

  #[derive(Debug, Clone, PartialEq, Swan)]
  pub(crate) struct SharedSuffixAll {
    #[swan(tag = 1)]
    pub(crate) id_order: u32,
    #[swan(tag = 2)]
    pub(crate) at_order: i64,
    #[swan(tag = 3)]
    pub(crate) user_order: String,
  }

  #[derive(Debug, Clone, PartialEq, Swan)]
  #[swan(field_codecs)]
  pub(crate) struct SharedSuffixAllCodecs {
    #[swan(tag = 1)]
    pub(crate) id_order: u32,
    #[swan(tag = 2)]
    pub(crate) at_order: i64,
    #[swan(tag = 3)]
    pub(crate) user_order: String,
  }

  #[derive(Debug, Clone, PartialEq, Swan)]
  #[swan(shapes(owned), field_codecs)]
  struct SharedSuffixOwnedCodecs {
    #[swan(tag = 1)]
    id_order: u32,
    #[swan(tag = 2)]
    at_order: i64,
    #[swan(tag = 3)]
    user_order: String,
  }

  #[derive(Debug, Clone, PartialEq, Swan)]
  #[swan(shapes(owned, borrowed), field_codecs)]
  struct SharedSuffixBorrowedCodecs {
    #[swan(tag = 1)]
    id_order: u32,
    #[swan(tag = 2)]
    at_order: i64,
    #[swan(tag = 3)]
    user_order: String,
  }

  #[derive(Debug, Clone, PartialEq, Swan)]
  #[swan(shapes(owned, partial), field_codecs)]
  struct SharedSuffixPartialCodecs {
    #[swan(tag = 1)]
    id_order: u32,
    #[swan(tag = 2)]
    at_order: i64,
    #[swan(tag = 3)]
    user_order: String,
  }

  #[derive(Debug, Clone, PartialEq, Swan)]
  struct SharedSuffixBorrowing<'a> {
    #[swan(tag = 1)]
    id_order: u32,
    #[swan(tag = 2)]
    at_order: i64,
    #[swan(tag = 3)]
    user_order: &'a str,
  }

  #[test]
  fn shared_affix_fields_round_trip() {
    let cx = Context::default();

    let prefix = SharedPrefixAllCodecs {
      user_id: 1,
      user_name: "ada".to_owned(),
      user_email: Some("ada@example.test".to_owned()),
    };
    let bytes = sheer::to_vec(&prefix, &cx).unwrap();
    let decoded: SharedPrefixAllCodecs = sheer::decode(&bytes, &cx).unwrap();
    assert_eq!(decoded, prefix);
    let mut dec = SharedPrefixAllCodecs::decoder(&bytes, &cx);
    let mut seen = 0usize;
    while let Some(field) = dec.next().unwrap() {
      match field {
        SharedPrefixAllCodecsField::UserId(v) => assert_eq!(v.decode::<u32>().unwrap(), 1),
        SharedPrefixAllCodecsField::UserName(v) => assert_eq!(v.decode::<&str>().unwrap(), "ada"),
        SharedPrefixAllCodecsField::UserEmail(v) => {
          assert_eq!(
            v.decode::<Option<&str>>().unwrap(),
            Some("ada@example.test")
          )
        }
      }
      seen += 1;
    }
    assert_eq!(seen, 3);

    let suffix = SharedSuffixAllCodecs {
      id_order: 2,
      at_order: 99,
      user_order: "grace".to_owned(),
    };
    let sbytes = sheer::to_vec(&suffix, &cx).unwrap();
    let sdec: SharedSuffixAllCodecs = sheer::decode(&sbytes, &cx).unwrap();
    assert_eq!(sdec, suffix);

    let owned_c = SharedPrefixOwnedCodecs {
      user_id: 3,
      user_name: "lin".to_owned(),
      user_email: None,
    };
    let obytes = sheer::to_vec(&owned_c, &cx).unwrap();
    let odec: SharedPrefixOwnedCodecs = sheer::decode(&obytes, &cx).unwrap();
    assert_eq!(odec, owned_c);

    let equiv = SharedPrefixEquiv {
      user_id: 1,
      user_name: "ada",
      user_email: Some("ada@example.test"),
    };
    let elen = <SharedPrefixEquiv<'_> as Encode<
      sheer::Sheer,
      ObjectMarker<SharedPrefixAllCodecs>,
    >>::encoded_len(&equiv, &mut SizeCx::new(&cx));
    let mut ebuf = vec![0u8; elen];
    <SharedPrefixEquiv<'_> as Encode<sheer::Sheer, ObjectMarker<SharedPrefixAllCodecs>>>::encode(
      &equiv,
      &mut sheer::Out::new(&mut ebuf),
      &mut WriteCx::new(&cx),
    )
    .unwrap();
    let mut reader = sheer::Reader::new(&ebuf);
    let equiv_dec = <SharedPrefixEquiv<'_> as Decode<
      '_,
      sheer::Sheer,
      ObjectMarker<SharedPrefixAllCodecs>,
    >>::decode(&mut reader, &mut DecodeCx::new(&cx))
    .unwrap();
    assert_eq!(equiv_dec, equiv);

    let borrowed = SharedPrefixBorrowing {
      user_id: 1,
      user_name: "ada",
      user_email: None,
    };
    let bbytes = sheer::to_vec(&borrowed, &cx).unwrap();
    assert_eq!(
      sheer::decode::<SharedPrefixBorrowing<'_>>(&bbytes, &cx).unwrap(),
      borrowed
    );

    let sborrowed = SharedSuffixBorrowing {
      id_order: 1,
      at_order: 2,
      user_order: "z",
    };
    let sbbytes = sheer::to_vec(&sborrowed, &cx).unwrap();
    assert_eq!(
      sheer::decode::<SharedSuffixBorrowing<'_>>(&sbbytes, &cx).unwrap(),
      sborrowed
    );

    let alloc_msg = SharedPrefixAlloc {
      user_id: 1,
      user_code: -2,
      user_active: true,
    };
    let abytes = sheer::to_vec(&alloc_msg, &cx).unwrap();
    assert_eq!(SharedPrefixAlloc::decode(&abytes, &cx).unwrap(), alloc_msg);

    let _a = SharedPrefixAll {
      user_id: 1,
      user_name: String::new(),
      user_email: None,
    };
    let _o = SharedPrefixOwned {
      user_id: 1,
      user_name: String::new(),
      user_email: None,
    };
    let _b = SharedPrefixBorrowed {
      user_id: 1,
      user_name: String::new(),
      user_email: None,
    };
    let _bc = SharedPrefixBorrowedCodecs {
      user_id: 1,
      user_name: String::new(),
      user_email: None,
    };
    let _p = SharedPrefixPartial {
      user_id: 1,
      user_name: String::new(),
      user_email: None,
    };
    let _pc = SharedPrefixPartialCodecs {
      user_id: 1,
      user_name: String::new(),
      user_email: None,
    };
    let _sa = SharedSuffixAll {
      id_order: 1,
      at_order: 2,
      user_order: String::new(),
    };
    let _so = SharedSuffixOwnedCodecs {
      id_order: 1,
      at_order: 2,
      user_order: String::new(),
    };
    let _sb = SharedSuffixBorrowedCodecs {
      id_order: 1,
      at_order: 2,
      user_order: String::new(),
    };
    let _sp = SharedSuffixPartialCodecs {
      id_order: 1,
      at_order: 2,
      user_order: String::new(),
    };
  }
}
