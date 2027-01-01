#![deny(unsafe_code)]

mod standard_shadows {
  #![allow(non_camel_case_types, unused_macros, dead_code)]
  macro_rules! stringify {
    ($($tt:tt)*) => {
      "shadowed"
    };
  }
  macro_rules! assert {
    ($($tt:tt)*) => {};
  }
  macro_rules! panic {
    ($($tt:tt)*) => {};
  }
  type str = u32;

  fn default_value() -> u32 {
    3
  }

  #[derive(Debug, Clone, PartialEq, brina_derive::Brina)]
  struct S {
    #[brina(tag = 1, default = default_value)]
    value: u32,
  }

  #[derive(Debug, Clone, Copy, PartialEq, Eq, brina_derive::Brina)]
  #[brina(repr = i8)]
  enum E {
    #[brina(number = 1)]
    One,
  }

  #[test]
  fn standard_names_are_hygienic() {
    use brina_proto::{
      brina::{self, Context},
      enumeration::Enum,
      shape::Message,
    };
    assert_eq!(<S as Message>::NAME, "S");
    assert_eq!(<E as Enum>::NAME, "E");
    let value = brina::decode::<S>(&[], &Context::default()).unwrap();
    assert_eq!(value.value, 3);
    let body = [8, 7];
    let loan = brina::decode::<SRef<'_>>(&body, &Context::default()).unwrap();
    assert_eq!(format!("{loan:?}"), "SRef { value: Some(7) }");
  }
}

mod param_consts_and_u8_shadow {
  #![allow(
    non_camel_case_types,
    non_upper_case_globals,
    dead_code,
    unused_variables
  )]

  type u8 = u16;
  const value: ::core::primitive::u32 = 0;
  const context: ::core::primitive::u32 = 0;
  const sel: ::core::primitive::u32 = 0;
  const key: ::core::primitive::u32 = 0;
  const tags: ::core::primitive::u32 = 0;
  const r: ::core::primitive::u32 = 0;
  const cx: ::core::primitive::u32 = 0;
  const future: ::core::primitive::u32 = 0;
  const slot: ::core::primitive::u32 = 0;
  const at: ::core::primitive::u32 = 0;
  const field: ::core::primitive::u32 = 0;
  const record: ::core::primitive::u32 = 0;

  #[derive(Debug, Clone, PartialEq, brina_derive::Brina)]
  #[brina(field_codecs)]
  struct Owned {
    #[brina(tag = 1)]
    id: ::core::primitive::u32,
    #[brina(tag = 2)]
    name: packvec::Utf8Bytes,
  }

  #[derive(Debug, Clone, PartialEq, brina_derive::Brina)]
  #[brina(allocator, field_codecs)]
  struct AllocMsg {
    #[brina(tag = 1)]
    count: ::core::primitive::u32,
  }

  #[derive(Debug, Clone, PartialEq, brina_derive::Brina)]
  struct Borrowed<'a> {
    #[brina(tag = 1)]
    text: &'a str,
  }

  #[derive(Debug, Clone, PartialEq, brina_derive::Brina)]
  #[brina(equivalent = Owned)]
  struct View<'a> {
    #[brina(tag = 1)]
    id: ::core::primitive::u32,
    #[brina(tag = 2)]
    name: &'a str,
  }

  #[test]
  fn shadowed_u8_and_generated_param_consts_do_not_break_derive() {
    use brina_proto::brina::{self, Context};

    let ctx = Context::default();
    let msg = Owned {
      id: 9,
      name: "ok".into(),
    };
    let bytes = brina::to_vec(&msg, &ctx).unwrap();
    assert_eq!(brina::decode::<Owned>(&bytes, &ctx).unwrap(), msg);
    let view: View<'_> = brina::decode(&bytes, &ctx).unwrap();
    assert_eq!((view.id, view.name), (9, "ok"));

    let mut dec = Owned::decoder(&bytes, &ctx);
    assert!(matches!(dec.next().unwrap(), Some(OwnedField::Id(_))));

    let alloc_bytes = brina::to_vec(&AllocMsg { count: 4 }, &ctx).unwrap();
    assert_eq!(AllocMsg::decode(&alloc_bytes, &ctx).unwrap().count, 4);

    let b = Borrowed { text: "hi" };
    let b_bytes = brina::to_vec(&b, &ctx).unwrap();
    assert_eq!(brina::decode::<Borrowed<'_>>(&b_bytes, &ctx).unwrap(), b);
  }
}
