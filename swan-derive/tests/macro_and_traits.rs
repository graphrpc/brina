#![deny(unsafe_code)]

use packvec::Utf8Bytes;
use swan_derive::Swan;
use swan_proto::{
  enumeration::Enum,
  sheer::{self, Context},
};

fn default_code() -> u32 {
  7
}

// One macro using `$field:ident` and `$ty:ty` declaring every supported form,
// including parenthesized types.
macro_rules! declare_all_forms {
  (
    child: $child:ident { $c_id:ident: $c_id_ty:ty, $c_label:ident: $c_label_ty:ty },
    full: $full:ident {
      $f_id:ident: $f_id_ty:ty,
      $f_code:ident: $f_code_ty:ty,
      $f_nick:ident: $f_nick_ty:ty,
      $f_child:ident: $f_child_ty:ty,
    },
    owned_only: $owned_only:ident { $o_a:ident: $o_a_ty:ty },
    whole_loan: $whole_loan:ident { $w_a:ident: $w_a_ty:ty, $w_b:ident: $w_b_ty:ty },
    owned_partial: $owned_partial:ident { $p_a:ident: $p_a_ty:ty },
    alloc_msg: $alloc_msg:ident { $a_a:ident: $a_a_ty:ty, $a_b:ident: $a_b_ty:ty },
    borrowed: $borrowed:ident { $b_text:ident: $b_text_ty:ty, $b_opt:ident: $b_opt_ty:ty },
    equiv_target: $equiv_target:ident { $et_id:ident: $et_id_ty:ty, $et_name:ident: $et_name_ty:ty },
    equiv_view: $equiv_view:ident { $ev_id:ident: $ev_id_ty:ty, $ev_name:ident: $ev_name_ty:ty },
    closed_enum: $closed:ident { $cv1:ident, $cv2:ident },
    open_enum: $open:ident { $ov1:ident, $ov_unknown:ident },
  ) => {
    #[derive(Debug, Clone, PartialEq, Swan)]
    pub struct $child {
      #[swan(tag = 1)]
      pub $c_id: $c_id_ty,
      #[swan(tag = 2)]
      pub $c_label: $c_label_ty,
    }

    #[derive(Debug, Clone, PartialEq, Swan)]
    #[swan(reserved(99), field_codecs)]
    pub struct $full {
      #[swan(tag = 1)]
      pub $f_id: $f_id_ty,
      #[swan(tag = 2, default = default_code)]
      pub $f_code: $f_code_ty,
      #[swan(tag = 3)]
      pub $f_nick: $f_nick_ty,
      #[swan(tag = 4)]
      pub $f_child: $f_child_ty,
    }

    #[derive(Debug, Clone, PartialEq, Swan)]
    #[swan(shapes(owned))]
    pub struct $owned_only {
      #[swan(tag = 1)]
      pub $o_a: $o_a_ty,
    }

    #[derive(Debug, Clone, PartialEq, Swan)]
    #[swan(shapes(owned, borrowed))]
    pub struct $whole_loan {
      #[swan(tag = 1)]
      pub $w_a: $w_a_ty,
      #[swan(tag = 2)]
      pub $w_b: $w_b_ty,
    }

    #[derive(Debug, Clone, PartialEq, Swan)]
    #[swan(shapes(owned, partial))]
    pub struct $owned_partial {
      #[swan(tag = 1)]
      pub $p_a: $p_a_ty,
    }

    #[derive(Debug, Clone, PartialEq, Swan)]
    #[swan(allocator)]
    pub struct $alloc_msg {
      #[swan(tag = 1)]
      pub $a_a: $a_a_ty,
      #[swan(tag = 2)]
      pub $a_b: $a_b_ty,
    }

    #[derive(Debug, Clone, PartialEq, Swan)]
    pub struct $borrowed<'a> {
      #[swan(tag = 1)]
      pub $b_text: $b_text_ty,
      #[swan(tag = 2, nullable(bytes))]
      pub $b_opt: $b_opt_ty,
    }

    #[derive(Debug, Clone, PartialEq, Swan)]
    pub struct $equiv_target {
      #[swan(tag = 1)]
      pub $et_id: $et_id_ty,
      #[swan(tag = 2)]
      pub $et_name: $et_name_ty,
    }

    #[derive(Debug, Clone, PartialEq, Swan)]
    #[swan(equivalent = $equiv_target)]
    pub struct $equiv_view<'a> {
      #[swan(tag = 1)]
      pub $ev_id: $ev_id_ty,
      #[swan(tag = 2)]
      pub $ev_name: $ev_name_ty,
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq, Swan)]
    #[swan(repr = u8)]
    pub enum $closed {
      #[swan(number = 1)]
      $cv1,
      #[swan(number = 2)]
      $cv2,
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq, Swan)]
    #[non_exhaustive]
    #[swan(repr = i32)]
    pub enum $open {
      #[swan(number = -1)]
      $ov1,
      #[swan(unknown)]
      $ov_unknown(i32),
    }
  };
}

#[allow(unused_parens)]
mod macro_forms {
  use super::*;

  declare_all_forms! {
    child: MacroChild { id: (u32), label: ((Utf8Bytes)) },
    full: MacroFull {
      id: (u32),
      code: u32,
      nick: (Option<(Utf8Bytes)>),
      child: (MacroChild),
    },
    owned_only: MacroOwnedOnly { value: (u32) },
    whole_loan: MacroWholeLoan { a: (u32), b: (Utf8Bytes) },
    owned_partial: MacroOwnedPartial { flag: (bool) },
    alloc_msg: MacroAlloc { count: (u32), signed: (Option<(u32)>) },
    borrowed: MacroBorrowed { text: (&'a str), data: (Option<(&'a [u8])>) },
    equiv_target: MacroTarget { id: (u32), name: (Utf8Bytes) },
    equiv_view: MacroView { id: (u32), name: (&'a str) },
    closed_enum: MacroClosed { First, Second },
    open_enum: MacroOpen { Known, Other },
  }
}

use macro_forms::*;

#[test]
fn macro_and_parenthesized_forms_round_trip() {
  let cx = Context::default();

  let full = MacroFull {
    id: 10,
    code: 20,
    nick: Some("hi".into()),
    child: MacroChild {
      id: 3,
      label: "child".into(),
    },
  };
  let bytes = sheer::to_vec(&full, &cx).unwrap();
  assert_eq!(sheer::decode::<MacroFull>(&bytes, &cx).unwrap(), full);
  let loan: MacroFullRef<'_> = sheer::decode(&bytes, &cx).unwrap();
  assert_eq!(
    (loan.id(), loan.code(), loan.nick()),
    (10, Some(20), Some("hi"))
  );
  assert_eq!((loan.child().id(), loan.child().label()), (3, "child"));

  let owned_only = MacroOwnedOnly { value: 99 };
  let owned_bytes = sheer::to_vec(&owned_only, &cx).unwrap();
  assert_eq!(
    sheer::decode::<MacroOwnedOnly>(&owned_bytes, &cx).unwrap(),
    owned_only
  );

  let whole_loan = MacroWholeLoan {
    a: 5,
    b: "loan".into(),
  };
  let wl_bytes = sheer::to_vec(&whole_loan, &cx).unwrap();
  let wl_ref: MacroWholeLoanRef<'_> = sheer::decode(&wl_bytes, &cx).unwrap();
  assert_eq!((wl_ref.a(), wl_ref.b()), (5, "loan"));

  let owned_partial = MacroOwnedPartial { flag: true };
  let op_bytes = sheer::to_vec(&owned_partial, &cx).unwrap();
  let op_part: PartialMacroOwnedPartial =
    sheer::partial_decode(&op_bytes, &MacroOwnedPartialSelector::ALL, &cx).unwrap();
  assert_eq!(op_part.flag, Some(true));

  let alloc_msg = MacroAlloc {
    count: 11,
    signed: Some(12),
  };
  let alloc_bytes = sheer::to_vec(&alloc_msg, &cx).unwrap();
  assert_eq!(MacroAlloc::decode(&alloc_bytes, &cx).unwrap(), alloc_msg);

  let borrowed = MacroBorrowed {
    text: "borrowed",
    data: Some(b"raw"),
  };
  let borrowed_bytes = sheer::to_vec(&borrowed, &cx).unwrap();
  assert_eq!(
    sheer::decode::<MacroBorrowed<'_>>(&borrowed_bytes, &cx).unwrap(),
    borrowed
  );

  let view = MacroView {
    id: 7,
    name: "equiv",
  };
  let target = MacroTarget {
    id: 7,
    name: "equiv".into(),
  };
  let target_bytes = sheer::to_vec(&target, &cx).unwrap();
  assert_eq!(
    sheer::decode::<MacroView<'_>>(&target_bytes, &cx).unwrap(),
    view
  );

  assert_eq!(MacroClosed::from_number(2), Some(MacroClosed::Second));
  assert_eq!(MacroOpen::from_number(-1), Some(MacroOpen::Known));
  assert_eq!(MacroOpen::from_number(99), Some(MacroOpen::Other(99)));
}

// A partial message with a nested message inherits Clone, PartialEq, and Debug conditionally when
// the child implements them, and compiles without them when the child implements none.
#[derive(Debug, Clone, PartialEq, Swan)]
struct RichChild {
  #[swan(tag = 1)]
  id: u32,
}

#[derive(Debug, Clone, PartialEq, Swan)]
struct RichParent {
  #[swan(tag = 1)]
  child: RichChild,
  #[swan(tag = 2)]
  flag: bool,
}

#[derive(Swan)]
struct BareChild {
  #[swan(tag = 1)]
  id: u32,
}

#[derive(Swan)]
struct BareParent {
  #[swan(tag = 1)]
  child: BareChild,
  #[swan(tag = 2)]
  flag: bool,
}

#[test]
fn partial_inherits_optional_traits_conditionally_from_nested_messages() {
  let cx = Context::default();

  let rich = RichParent {
    child: RichChild { id: 7 },
    flag: true,
  };
  let bytes = sheer::to_vec(&rich, &cx).unwrap();
  let partial: PartialRichParent =
    sheer::partial_decode(&bytes, &RichParentSelector::ALL, &cx).unwrap();
  let cloned = partial.clone();
  assert_eq!(partial, cloned);
  assert!(format!("{partial:?}").contains("PartialRichParent"));

  let bare = BareParent {
    child: BareChild { id: 9 },
    flag: false,
  };
  let bare_bytes = sheer::to_vec(&bare, &cx).unwrap();
  let bare_part: PartialBareParent =
    sheer::partial_decode(&bare_bytes, &BareParentSelector::ALL, &cx).unwrap();
  assert_eq!(bare_part.child.unwrap().id, Some(9));
  assert_eq!(bare_part.flag, Some(false));
  let bare_ref: BareParentRef<'_> = sheer::decode(&bare_bytes, &cx).unwrap();
  assert_eq!((bare_ref.child().id(), bare_ref.flag()), (9, false));
}

// A public message with a private nested message compiles under deny(private_bounds, private_interfaces).
mod private_nested {
  #![deny(private_bounds, private_interfaces)]

  use swan_derive::Swan;
  use swan_proto::sheer::{self, Context};

  #[derive(Debug, Clone, PartialEq, Swan)]
  struct PrivateInner {
    #[swan(tag = 1)]
    value: u32,
  }

  #[derive(Debug, Clone, PartialEq, Swan)]
  pub struct PublicOuter {
    #[swan(tag = 1)]
    inner: PrivateInner,
    #[swan(tag = 2)]
    pub count: u32,
  }

  pub fn round_trip() {
    let cx = Context::default();
    let outer = PublicOuter {
      inner: PrivateInner { value: 42 },
      count: 3,
    };
    let bytes = sheer::to_vec(&outer, &cx).unwrap();
    assert_eq!(sheer::decode::<PublicOuter>(&bytes, &cx).unwrap(), outer);
  }
}

#[test]
fn public_message_with_private_child_passes_private_bounds_lint() {
  private_nested::round_trip();
}

#[derive(Debug, Clone, PartialEq, Swan)]
struct BorrowedBytesPastNull<'a> {
  #[swan(tag = 1)]
  label: &'a str,
  #[swan(tag = 4, bytes)]
  data: Option<&'a [u8]>,
}

#[test]
fn borrowing_option_bytes_with_bare_bytes_word_round_trips() {
  let cx = Context::default();
  let some = BorrowedBytesPastNull {
    label: "bin",
    data: Some(b"\x01\x02\x03"),
  };
  let bytes = sheer::to_vec(&some, &cx).unwrap();
  assert_eq!(
    sheer::decode::<BorrowedBytesPastNull<'_>>(&bytes, &cx).unwrap(),
    some
  );
  let none = BorrowedBytesPastNull {
    label: "empty",
    data: None,
  };
  let none_bytes = sheer::to_vec(&none, &cx).unwrap();
  assert_eq!(
    sheer::decode::<BorrowedBytesPastNull<'_>>(&none_bytes, &cx).unwrap(),
    none
  );
}
