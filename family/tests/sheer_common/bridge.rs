//! Bridge converting between the clean-room reference model and `swan-family` types, and running
//! differential encode/decode/projection/selector/refusal checks against `swan-proto`.

use std::collections::{BTreeMap, BTreeSet};

use packvec::{Bytes, Utf8Bytes};
use swan_family::{
  closed_media::{ClosedMedia, ClosedMediaRef, PartialClosedMedia, PartialClosedMediaRef},
  comment::{Comment, CommentRef, CommentSelector, PartialComment, PartialCommentRef},
  event::{Event, EventSelector},
  media::{Media, MediaRef, MediaSelector, PartialMedia, PartialMediaRef},
  node::{NodeDispatch, NodeDispatchRef, PartialNodeDispatch, PartialNodeDispatchRef},
  node_selector::NodeSelector,
  numeric::{Alpha, Beta},
  orders_args::{
    OrdersArgs, OrdersArgsRef, OrdersArgsSelector, PartialOrdersArgs, PartialOrdersArgsRef,
  },
  page::{Page, PageRef, PageSelector, PartialPage, PartialPageRef},
  patch::{PartialPatch, PartialPatchRef, Patch, PatchRef, PatchSelector},
  price::Price,
  sample::{PartialSample, PartialSampleRef, Sample, SampleRef, SampleSelector},
  scalars::{
    Color, PartialScalars, PartialScalarsRef, Scalars, ScalarsRef, ScalarsSelector, Shade,
  },
  thread::{PartialThread, PartialThreadRef, Thread, ThreadRef, ThreadSelector},
  tree::{PartialTree, PartialTreeRef, Tree, TreeRef, TreeSelector},
  user::{PartialUser, PartialUserRef, User, UserRef, UserSelector},
};
use swan_proto::{
  alloc::Global,
  context::{Common, DuplicateFieldPolicy},
  error::{DecodeError, DecodeErrorKind},
  limits::Limits,
  sheer::{
    Body, Context, DecodeBody, Flags, PartialBody, PartialDecodeBody, Projection, decode,
    partial_decode,
    selector::{self, ReadSelector},
    to_vec,
  },
};
use vitrina::Presence;

use super::{
  model::{
    DecodeOpts, EncodeOpts, FieldVal, InterfaceBody, ModelErrorKind, ModelMsg, ModelPolicy,
    ModelSel, ModelVal, ScalarVal, UnionBody, decode_interface, decode_msg,
    decode_partial_interface, decode_partial_msg, decode_partial_union, decode_sel, decode_union,
    encode_interface_body, encode_msg, encode_msg_with_opts, encode_union_body, project_interface,
    project_msg, project_union,
  },
  schemas::{FamilyKind, FamilySchemas, NODE_ALPHA_ID, NODE_BETA_ID},
};

pub fn to_swan_policy(policy: ModelPolicy) -> DuplicateFieldPolicy {
  match policy {
    ModelPolicy::Refuse => DuplicateFieldPolicy::Refuse,
    ModelPolicy::LastWins => DuplicateFieldPolicy::LastWins,
    ModelPolicy::ProtobufMerge => DuplicateFieldPolicy::ProtobufMerge,
  }
}

pub fn to_swan_context(opts: DecodeOpts) -> Context {
  let mut cx = Context::default().with_common(
    Common::default()
      .with_duplicates(to_swan_policy(opts.policy))
      .with_limits(Limits::DEFAULT.with_depth(u32::try_from(opts.max_depth).unwrap())),
  );
  if opts.err_on_unknown {
    cx = cx.with_flag(Flags::ERR_ON_UNKNOWN);
  }
  cx
}

pub fn map_swan_error(kind: DecodeErrorKind) -> Option<ModelErrorKind> {
  match kind {
    DecodeErrorKind::UnexpectedEnd => Some(ModelErrorKind::UnexpectedEnd),
    DecodeErrorKind::OverlongVarint => Some(ModelErrorKind::OverlongVarint),
    DecodeErrorKind::IntegerOverflow => Some(ModelErrorKind::IntegerOverflow),
    DecodeErrorKind::InvalidTag => Some(ModelErrorKind::InvalidTag),
    DecodeErrorKind::InvalidExtension => Some(ModelErrorKind::InvalidExtension),
    DecodeErrorKind::LengthMismatch => Some(ModelErrorKind::LengthMismatch),
    DecodeErrorKind::NullsInEmptyContainer => Some(ModelErrorKind::NullsInEmptyContainer),
    DecodeErrorKind::NoNullInBitmap => Some(ModelErrorKind::NoNullInBitmap),
    DecodeErrorKind::NonZeroBitmapPadding => Some(ModelErrorKind::NonZeroBitmapPadding),
    DecodeErrorKind::NonZeroNullSlot => Some(ModelErrorKind::NonZeroNullSlot),
    DecodeErrorKind::UnexpectedNullElement => Some(ModelErrorKind::UnexpectedNullElement),
    DecodeErrorKind::UnexpectedElement => Some(ModelErrorKind::UnexpectedElement),
    DecodeErrorKind::UnexpectedNull => Some(ModelErrorKind::UnexpectedNull),
    DecodeErrorKind::InvalidBool => Some(ModelErrorKind::InvalidBool),
    DecodeErrorKind::InvalidChar => Some(ModelErrorKind::InvalidChar),
    DecodeErrorKind::InvalidUtf8 => Some(ModelErrorKind::InvalidUtf8),
    DecodeErrorKind::UnknownEnumValue => Some(ModelErrorKind::UnknownEnumValue),
    DecodeErrorKind::UnknownMember => Some(ModelErrorKind::UnknownMember),
    DecodeErrorKind::InvalidEntry => Some(ModelErrorKind::InvalidEntry),
    DecodeErrorKind::DuplicateField => Some(ModelErrorKind::DuplicateField),
    DecodeErrorKind::MixedDelivery => Some(ModelErrorKind::MixedDelivery),
    DecodeErrorKind::DuplicateKey => Some(ModelErrorKind::DuplicateKey),
    DecodeErrorKind::DuplicateElement => Some(ModelErrorKind::DuplicateElement),
    DecodeErrorKind::InvalidSelector => Some(ModelErrorKind::InvalidSelector),
    DecodeErrorKind::MissingField(_) => Some(ModelErrorKind::MissingField),
    DecodeErrorKind::DepthLimit => Some(ModelErrorKind::DepthLimit),
    DecodeErrorKind::UnknownField => Some(ModelErrorKind::UnknownField),
    _ => None,
  }
}

// ---------------------------------------------------------------------------
// Extraction helpers: ModelMsg -> swan-family types
// ---------------------------------------------------------------------------

fn req_val(msg: &ModelMsg, tag: u32) -> &ModelVal {
  match msg.get(&tag) {
    Some(FieldVal::Value(v)) => v,
    other => panic!("expected required value at tag {tag}, got {other:?}"),
  }
}

fn opt_val(msg: &ModelMsg, tag: u32) -> Option<&ModelVal> {
  match msg.get(&tag) {
    Some(FieldVal::Value(v)) => Some(v),
    Some(FieldVal::Absent) | Some(FieldVal::Null) | None => None,
  }
}

fn pres_val(msg: &ModelMsg, tag: u32) -> Presence<&ModelVal> {
  match msg.get(&tag) {
    Some(FieldVal::Value(v)) => Presence::Value(v),
    Some(FieldVal::Null) => Presence::Null,
    Some(FieldVal::Absent) | None => Presence::Absent,
  }
}

fn as_u8(v: &ModelVal) -> u8 {
  let ModelVal::Scalar(ScalarVal::U8(x)) = v else {
    panic!("u8")
  };
  *x
}
fn as_u32(v: &ModelVal) -> u32 {
  let ModelVal::Scalar(ScalarVal::U32(x)) = v else {
    panic!("u32")
  };
  *x
}
fn as_i32(v: &ModelVal) -> i32 {
  let ModelVal::Scalar(ScalarVal::I32(x)) = v else {
    panic!("i32")
  };
  *x
}
fn as_i64(v: &ModelVal) -> i64 {
  let ModelVal::Scalar(ScalarVal::I64(x)) = v else {
    panic!("i64")
  };
  *x
}
fn as_u128(v: &ModelVal) -> u128 {
  let ModelVal::Scalar(ScalarVal::U128(x)) = v else {
    panic!("u128")
  };
  *x
}
fn as_f32(v: &ModelVal) -> f32 {
  let ModelVal::Scalar(ScalarVal::F32(b)) = v else {
    panic!("f32")
  };
  f32::from_bits(*b)
}
fn as_f64(v: &ModelVal) -> f64 {
  let ModelVal::Scalar(ScalarVal::F64(b)) = v else {
    panic!("f64")
  };
  f64::from_bits(*b)
}
fn as_bool(v: &ModelVal) -> bool {
  let ModelVal::Scalar(ScalarVal::Bool(x)) = v else {
    panic!("bool")
  };
  *x
}
fn as_char(v: &ModelVal) -> char {
  let ModelVal::Scalar(ScalarVal::Char(x)) = v else {
    panic!("char")
  };
  *x
}
fn as_str(v: &ModelVal) -> &str {
  let ModelVal::Scalar(ScalarVal::String(s)) = v else {
    panic!("string")
  };
  s.as_str()
}
fn as_bytes(v: &ModelVal) -> &[u8] {
  let ModelVal::Scalar(ScalarVal::Bytes(b)) = v else {
    panic!("bytes")
  };
  b.as_slice()
}
fn as_fixed128(v: &ModelVal) -> [u8; 16] {
  let ModelVal::Scalar(ScalarVal::Fixed128(b)) = v else {
    panic!("fixed128")
  };
  *b
}
fn as_fixed256(v: &ModelVal) -> [u8; 32] {
  let ModelVal::Scalar(ScalarVal::Fixed256(b)) = v else {
    panic!("fixed256")
  };
  *b
}
fn as_fixed_u64(v: &ModelVal) -> u64 {
  let ModelVal::Scalar(ScalarVal::FixedU64(x)) = v else {
    panic!("fixed64")
  };
  *x
}
fn as_color(v: &ModelVal) -> Color {
  let ModelVal::Scalar(ScalarVal::EnumU32(n)) = v else {
    panic!("Color")
  };
  match *n {
    0 => Color::Red,
    1 => Color::Green,
    2 => Color::Blue,
    3 => Color::Black,
    300 => Color::Far,
    _ => panic!("unknown Color {n}"),
  }
}
fn as_shade(v: &ModelVal) -> Shade {
  let ModelVal::Scalar(ScalarVal::EnumI8(n)) = v else {
    panic!("Shade")
  };
  match *n {
    0 => Shade::A,
    1 => Shade::B,
    other => Shade::Unknown(other),
  }
}
fn as_msg(v: &ModelVal) -> &ModelMsg {
  let ModelVal::Message(m) = v else {
    panic!("msg")
  };
  m
}

fn to_utf8(s: &str) -> Utf8Bytes {
  Utf8Bytes::from(s.to_owned())
}

pub fn model_to_user(m: &ModelMsg) -> User {
  User {
    id: as_u32(req_val(m, 1)),
    name: to_utf8(as_str(req_val(m, 2))),
    nick: opt_val(m, 3).map(|v| to_utf8(as_str(v))),
    admin: as_bool(req_val(m, 4)),
  }
}

pub fn user_to_model(u: &User) -> ModelMsg {
  let mut m = ModelMsg::new();
  m.insert(1, FieldVal::Value(ModelVal::Scalar(ScalarVal::U32(u.id))));
  m.insert(
    2,
    FieldVal::Value(ModelVal::Scalar(ScalarVal::String(
      u.name.as_str().to_owned(),
    ))),
  );
  m.insert(
    3,
    match &u.nick {
      Some(s) => FieldVal::Value(ModelVal::Scalar(ScalarVal::String(s.as_str().to_owned()))),
      None => FieldVal::Absent,
    },
  );
  m.insert(
    4,
    FieldVal::Value(ModelVal::Scalar(ScalarVal::Bool(u.admin))),
  );
  m
}

pub fn model_to_scalars(m: &ModelMsg) -> Scalars {
  Scalars {
    small: opt_val(m, 1).map(as_u8),
    signed: as_i32(req_val(m, 2)),
    long: opt_val(m, 3).map(as_i64),
    wide: opt_val(m, 4).map(as_u128),
    half: opt_val(m, 5).map(as_f32),
    real: as_f64(req_val(m, 6)),
    letter: opt_val(m, 7).map(as_char),
    color: as_color(req_val(m, 8)),
    shade: opt_val(m, 9).map(as_shade),
    blob: Bytes::copy_from_slice(as_bytes(req_val(m, 10))),
    id: as_fixed128(req_val(m, 11)),
    digest: opt_val(m, 12).map(as_fixed256),
    stamp: as_fixed_u64(req_val(m, 16)),
    steps: opt_val(m, 17).map(|v| {
      let ModelVal::List(items) = v else {
        panic!("steps")
      };
      items
        .iter()
        .map(|it| as_i32(it.as_ref().unwrap()))
        .collect()
    }),
  }
}

pub fn scalars_to_model(s: &Scalars) -> ModelMsg {
  let mut m = ModelMsg::new();
  m.insert(
    1,
    s.small.map_or(FieldVal::Absent, |v| {
      FieldVal::Value(ModelVal::Scalar(ScalarVal::U8(v)))
    }),
  );
  m.insert(
    2,
    FieldVal::Value(ModelVal::Scalar(ScalarVal::I32(s.signed))),
  );
  m.insert(
    3,
    s.long.map_or(FieldVal::Absent, |v| {
      FieldVal::Value(ModelVal::Scalar(ScalarVal::I64(v)))
    }),
  );
  m.insert(
    4,
    s.wide.map_or(FieldVal::Absent, |v| {
      FieldVal::Value(ModelVal::Scalar(ScalarVal::U128(v)))
    }),
  );
  m.insert(
    5,
    s.half.map_or(FieldVal::Absent, |v| {
      FieldVal::Value(ModelVal::Scalar(ScalarVal::F32(v.to_bits())))
    }),
  );
  m.insert(
    6,
    FieldVal::Value(ModelVal::Scalar(ScalarVal::F64(s.real.to_bits()))),
  );
  m.insert(
    7,
    s.letter.map_or(FieldVal::Absent, |v| {
      FieldVal::Value(ModelVal::Scalar(ScalarVal::Char(v)))
    }),
  );
  let color_n = match s.color {
    Color::Red => 0,
    Color::Green => 1,
    Color::Blue => 2,
    Color::Black => 3,
    Color::Far => 300,
  };
  m.insert(
    8,
    FieldVal::Value(ModelVal::Scalar(ScalarVal::EnumU32(color_n))),
  );
  m.insert(
    9,
    s.shade.map_or(FieldVal::Absent, |sh| {
      let n = match sh {
        Shade::A => 0,
        Shade::B => 1,
        Shade::Unknown(x) => x,
      };
      FieldVal::Value(ModelVal::Scalar(ScalarVal::EnumI8(n)))
    }),
  );
  m.insert(
    10,
    FieldVal::Value(ModelVal::Scalar(ScalarVal::Bytes(s.blob.to_vec()))),
  );
  m.insert(
    11,
    FieldVal::Value(ModelVal::Scalar(ScalarVal::Fixed128(s.id))),
  );
  m.insert(
    12,
    s.digest.map_or(FieldVal::Absent, |v| {
      FieldVal::Value(ModelVal::Scalar(ScalarVal::Fixed256(v)))
    }),
  );
  m.insert(
    16,
    FieldVal::Value(ModelVal::Scalar(ScalarVal::FixedU64(s.stamp))),
  );
  m.insert(
    17,
    match &s.steps {
      Some(vs) => FieldVal::Value(ModelVal::List(
        vs.iter()
          .map(|&v| Some(ModelVal::Scalar(ScalarVal::I32(v))))
          .collect(),
      )),
      None => FieldVal::Absent,
    },
  );
  m
}

pub fn model_to_sample(m: &ModelMsg) -> Sample {
  let ModelVal::List(sizes) = req_val(m, 3) else {
    panic!("sizes")
  };
  let notes = opt_val(m, 4).map(|v| {
    let ModelVal::List(items) = v else {
      panic!("notes")
    };
    items
      .iter()
      .map(|it| it.as_ref().map(|x| to_utf8(as_str(x))))
      .collect()
  });
  let ModelVal::Map(counts_raw) = req_val(m, 5) else {
    panic!("counts")
  };
  #[allow(
    clippy::mutable_key_type,
    reason = "Utf8Bytes compares by immutable UTF-8 text"
  )]
  let mut counts = BTreeMap::new();
  for (k, v) in counts_raw {
    let ScalarVal::String(ks) = k else {
      panic!("key str")
    };
    counts.insert(to_utf8(ks.as_str()), v.as_ref().map(as_u32));
  }
  let ModelVal::Set(marks_raw) = req_val(m, 6) else {
    panic!("marks")
  };
  let mut marks = BTreeSet::new();
  for k in marks_raw {
    let ScalarVal::U32(x) = k else {
      panic!("mark u32")
    };
    marks.insert(*x);
  }
  let ModelVal::List(rows_raw) = req_val(m, 7) else {
    panic!("rows")
  };
  let rows = rows_raw
    .iter()
    .map(|row| {
      let ModelVal::List(inner) = row.as_ref().unwrap() else {
        panic!("row")
      };
      inner
        .iter()
        .map(|it| as_u32(it.as_ref().unwrap()))
        .collect()
    })
    .collect();
  Sample {
    id: as_u32(req_val(m, 1)),
    name: opt_val(m, 2).map(|v| to_utf8(as_str(v))),
    sizes: sizes
      .iter()
      .map(|it| as_u32(it.as_ref().unwrap()))
      .collect(),
    notes,
    counts,
    marks,
    rows,
    on: as_bool(req_val(m, 8)),
  }
}

pub fn sample_to_model(s: &Sample) -> ModelMsg {
  let mut m = ModelMsg::new();
  m.insert(1, FieldVal::Value(ModelVal::Scalar(ScalarVal::U32(s.id))));
  m.insert(
    2,
    s.name.as_ref().map_or(FieldVal::Absent, |x| {
      FieldVal::Value(ModelVal::Scalar(ScalarVal::String(x.as_str().to_owned())))
    }),
  );
  m.insert(
    3,
    FieldVal::Value(ModelVal::List(
      s.sizes
        .iter()
        .map(|&v| Some(ModelVal::Scalar(ScalarVal::U32(v))))
        .collect(),
    )),
  );
  m.insert(
    4,
    s.notes.as_ref().map_or(FieldVal::Absent, |items| {
      FieldVal::Value(ModelVal::List(
        items
          .iter()
          .map(|it| {
            it.as_ref()
              .map(|x| ModelVal::Scalar(ScalarVal::String(x.as_str().to_owned())))
          })
          .collect(),
      ))
    }),
  );
  m.insert(
    5,
    FieldVal::Value(ModelVal::Map(
      s.counts
        .iter()
        .map(|(k, v)| {
          (
            ScalarVal::String(k.as_str().to_owned()),
            v.map(|x| ModelVal::Scalar(ScalarVal::U32(x))),
          )
        })
        .collect(),
    )),
  );
  m.insert(
    6,
    FieldVal::Value(ModelVal::Set(
      s.marks.iter().map(|&v| ScalarVal::U32(v)).collect(),
    )),
  );
  m.insert(
    7,
    FieldVal::Value(ModelVal::List(
      s.rows
        .iter()
        .map(|row| {
          Some(ModelVal::List(
            row
              .iter()
              .map(|&v| Some(ModelVal::Scalar(ScalarVal::U32(v))))
              .collect(),
          ))
        })
        .collect(),
    )),
  );
  m.insert(8, FieldVal::Value(ModelVal::Scalar(ScalarVal::Bool(s.on))));
  m
}

pub fn model_to_comment(m: &ModelMsg) -> Comment {
  let ModelVal::List(marks) = req_val(m, 3) else {
    panic!("marks")
  };
  let ModelVal::List(replies) = req_val(m, 4) else {
    panic!("replies")
  };
  Comment {
    id: as_u32(req_val(m, 1)),
    text: to_utf8(as_str(req_val(m, 2))),
    marks: marks
      .iter()
      .map(|it| as_u32(it.as_ref().unwrap()))
      .collect(),
    replies: replies
      .iter()
      .map(|it| model_to_comment(as_msg(it.as_ref().unwrap())))
      .collect(),
    quoted: opt_val(m, 5).map(|v| Box::new(model_to_comment(as_msg(v)))),
  }
}

pub fn comment_to_model(c: &Comment) -> ModelMsg {
  let mut m = ModelMsg::new();
  m.insert(1, FieldVal::Value(ModelVal::Scalar(ScalarVal::U32(c.id))));
  m.insert(
    2,
    FieldVal::Value(ModelVal::Scalar(ScalarVal::String(
      c.text.as_str().to_owned(),
    ))),
  );
  m.insert(
    3,
    FieldVal::Value(ModelVal::List(
      c.marks
        .iter()
        .map(|&v| Some(ModelVal::Scalar(ScalarVal::U32(v))))
        .collect(),
    )),
  );
  m.insert(
    4,
    FieldVal::Value(ModelVal::List(
      c.replies
        .iter()
        .map(|r| Some(ModelVal::Message(comment_to_model(r))))
        .collect(),
    )),
  );
  m.insert(
    5,
    c.quoted.as_ref().map_or(FieldVal::Absent, |q| {
      FieldVal::Value(ModelVal::Message(comment_to_model(q)))
    }),
  );
  m
}

pub fn model_to_thread(m: &ModelMsg) -> Thread {
  let ModelVal::List(users) = req_val(m, 3) else {
    panic!("users")
  };
  let ModelVal::List(comments) = req_val(m, 4) else {
    panic!("comments")
  };
  let ModelVal::Map(by_name_raw) = req_val(m, 5) else {
    panic!("by_name")
  };
  #[allow(
    clippy::mutable_key_type,
    reason = "Utf8Bytes compares by immutable UTF-8 text"
  )]
  let mut by_name = BTreeMap::new();
  for (k, v) in by_name_raw {
    let ScalarVal::String(ks) = k else {
      panic!("k")
    };
    by_name.insert(
      to_utf8(ks.as_str()),
      model_to_user(as_msg(v.as_ref().unwrap())),
    );
  }
  let maybe = opt_val(m, 6).map(|v| {
    let ModelVal::List(items) = v else {
      panic!("maybe")
    };
    items
      .iter()
      .map(|it| it.as_ref().map(|u| model_to_user(as_msg(u))))
      .collect()
  });
  let by_nick = opt_val(m, 7).map(|v| {
    let ModelVal::Map(entries) = v else {
      panic!("by_nick")
    };
    #[allow(
      clippy::mutable_key_type,
      reason = "Utf8Bytes compares by immutable UTF-8 text"
    )]
    let mut map = BTreeMap::new();
    for (k, val) in entries {
      let ScalarVal::String(ks) = k else {
        panic!("k")
      };
      map.insert(
        to_utf8(ks.as_str()),
        model_to_user(as_msg(val.as_ref().unwrap())),
      );
    }
    map
  });
  Thread {
    id: as_u32(req_val(m, 1)),
    owner: model_to_user(as_msg(req_val(m, 2))),
    users: users
      .iter()
      .map(|it| model_to_user(as_msg(it.as_ref().unwrap())))
      .collect(),
    comments: comments
      .iter()
      .map(|it| model_to_comment(as_msg(it.as_ref().unwrap())))
      .collect(),
    by_name,
    maybe,
    by_nick,
  }
}

pub fn thread_to_model(t: &Thread) -> ModelMsg {
  let mut m = ModelMsg::new();
  m.insert(1, FieldVal::Value(ModelVal::Scalar(ScalarVal::U32(t.id))));
  m.insert(
    2,
    FieldVal::Value(ModelVal::Message(user_to_model(&t.owner))),
  );
  m.insert(
    3,
    FieldVal::Value(ModelVal::List(
      t.users
        .iter()
        .map(|u| Some(ModelVal::Message(user_to_model(u))))
        .collect(),
    )),
  );
  m.insert(
    4,
    FieldVal::Value(ModelVal::List(
      t.comments
        .iter()
        .map(|c| Some(ModelVal::Message(comment_to_model(c))))
        .collect(),
    )),
  );
  m.insert(
    5,
    FieldVal::Value(ModelVal::Map(
      t.by_name
        .iter()
        .map(|(k, u)| {
          (
            ScalarVal::String(k.as_str().to_owned()),
            Some(ModelVal::Message(user_to_model(u))),
          )
        })
        .collect(),
    )),
  );
  m.insert(
    6,
    t.maybe.as_ref().map_or(FieldVal::Absent, |items| {
      FieldVal::Value(ModelVal::List(
        items
          .iter()
          .map(|it| it.as_ref().map(|u| ModelVal::Message(user_to_model(u))))
          .collect(),
      ))
    }),
  );
  m.insert(
    7,
    t.by_nick.as_ref().map_or(FieldVal::Absent, |map| {
      FieldVal::Value(ModelVal::Map(
        map
          .iter()
          .map(|(k, u)| {
            (
              ScalarVal::String(k.as_str().to_owned()),
              Some(ModelVal::Message(user_to_model(u))),
            )
          })
          .collect(),
      ))
    }),
  );
  m
}

pub fn model_to_page_u32(m: &ModelMsg) -> Page<Option<u32>> {
  let ModelVal::List(items) = req_val(m, 1) else {
    panic!("items")
  };
  let ModelVal::List(feed) = req_val(m, 4) else {
    panic!("feed")
  };
  Page {
    items: items.iter().map(|it| it.as_ref().map(as_u32)).collect(),
    maybe: opt_val(m, 2).map(as_u32),
    first: as_u32(req_val(m, 3)),
    feed: feed.iter().map(|it| it.as_ref().map(as_u32)).collect(),
  }
}

pub fn page_u32_to_model(p: &Page<Option<u32>>) -> ModelMsg {
  let mut m = ModelMsg::new();
  m.insert(
    1,
    FieldVal::Value(ModelVal::List(
      p.items
        .iter()
        .map(|it| it.map(|v| ModelVal::Scalar(ScalarVal::U32(v))))
        .collect(),
    )),
  );
  m.insert(
    2,
    p.maybe.map_or(FieldVal::Absent, |v| {
      FieldVal::Value(ModelVal::Scalar(ScalarVal::U32(v)))
    }),
  );
  m.insert(
    3,
    FieldVal::Value(ModelVal::Scalar(ScalarVal::U32(p.first))),
  );
  m.insert(
    4,
    FieldVal::Value(ModelVal::List(
      p.feed
        .iter()
        .map(|it| it.map(|v| ModelVal::Scalar(ScalarVal::U32(v))))
        .collect(),
    )),
  );
  m
}

pub fn model_to_page_str(m: &ModelMsg) -> Page<Option<Utf8Bytes>> {
  let ModelVal::List(items) = req_val(m, 1) else {
    panic!("items")
  };
  let ModelVal::List(feed) = req_val(m, 4) else {
    panic!("feed")
  };
  Page {
    items: items
      .iter()
      .map(|it| it.as_ref().map(|x| to_utf8(as_str(x))))
      .collect(),
    maybe: opt_val(m, 2).map(|x| to_utf8(as_str(x))),
    first: to_utf8(as_str(req_val(m, 3))),
    feed: feed
      .iter()
      .map(|it| it.as_ref().map(|x| to_utf8(as_str(x))))
      .collect(),
  }
}

pub fn page_str_to_model(p: &Page<Option<Utf8Bytes>>) -> ModelMsg {
  let mut m = ModelMsg::new();
  m.insert(
    1,
    FieldVal::Value(ModelVal::List(
      p.items
        .iter()
        .map(|it| {
          it.as_ref()
            .map(|x| ModelVal::Scalar(ScalarVal::String(x.as_str().to_owned())))
        })
        .collect(),
    )),
  );
  m.insert(
    2,
    p.maybe.as_ref().map_or(FieldVal::Absent, |x| {
      FieldVal::Value(ModelVal::Scalar(ScalarVal::String(x.as_str().to_owned())))
    }),
  );
  m.insert(
    3,
    FieldVal::Value(ModelVal::Scalar(ScalarVal::String(
      p.first.as_str().to_owned(),
    ))),
  );
  m.insert(
    4,
    FieldVal::Value(ModelVal::List(
      p.feed
        .iter()
        .map(|it| {
          it.as_ref()
            .map(|x| ModelVal::Scalar(ScalarVal::String(x.as_str().to_owned())))
        })
        .collect(),
    )),
  );
  m
}

fn to_opt_str_vec(v: &ModelVal) -> Vec<Option<Utf8Bytes>> {
  let ModelVal::List(items) = v else {
    panic!("str vec")
  };
  items
    .iter()
    .map(|it| it.as_ref().map(|x| to_utf8(as_str(x))))
    .collect()
}

fn from_opt_str_vec(v: &[Option<Utf8Bytes>]) -> ModelVal {
  ModelVal::List(
    v.iter()
      .map(|it| {
        it.as_ref()
          .map(|x| ModelVal::Scalar(ScalarVal::String(x.as_str().to_owned())))
      })
      .collect(),
  )
}

pub fn model_to_page_list_str(m: &ModelMsg) -> Page<Option<Vec<Option<Utf8Bytes>>>> {
  let ModelVal::List(items) = req_val(m, 1) else {
    panic!("items")
  };
  let ModelVal::List(feed) = req_val(m, 4) else {
    panic!("feed")
  };
  Page {
    items: items
      .iter()
      .map(|it| it.as_ref().map(to_opt_str_vec))
      .collect(),
    maybe: opt_val(m, 2).map(to_opt_str_vec),
    first: to_opt_str_vec(req_val(m, 3)),
    feed: feed
      .iter()
      .map(|it| it.as_ref().map(to_opt_str_vec))
      .collect(),
  }
}

pub fn page_list_str_to_model(p: &Page<Option<Vec<Option<Utf8Bytes>>>>) -> ModelMsg {
  let mut m = ModelMsg::new();
  m.insert(
    1,
    FieldVal::Value(ModelVal::List(
      p.items
        .iter()
        .map(|it| it.as_ref().map(|v| from_opt_str_vec(v)))
        .collect(),
    )),
  );
  m.insert(
    2,
    p.maybe
      .as_ref()
      .map_or(FieldVal::Absent, |v| FieldVal::Value(from_opt_str_vec(v))),
  );
  m.insert(3, FieldVal::Value(from_opt_str_vec(&p.first)));
  m.insert(
    4,
    FieldVal::Value(ModelVal::List(
      p.feed
        .iter()
        .map(|it| it.as_ref().map(|v| from_opt_str_vec(v)))
        .collect(),
    )),
  );
  m
}

pub fn model_to_page_user(m: &ModelMsg) -> Page<User> {
  let ModelVal::List(items) = req_val(m, 1) else {
    panic!("items")
  };
  let ModelVal::List(feed) = req_val(m, 4) else {
    panic!("feed")
  };
  Page {
    items: items
      .iter()
      .map(|it| model_to_user(as_msg(it.as_ref().unwrap())))
      .collect(),
    maybe: model_to_user(as_msg(req_val(m, 2))),
    first: model_to_user(as_msg(req_val(m, 3))),
    feed: feed
      .iter()
      .map(|it| model_to_user(as_msg(it.as_ref().unwrap())))
      .collect(),
  }
}

pub fn page_user_to_model(p: &Page<User>) -> ModelMsg {
  let mut m = ModelMsg::new();
  m.insert(
    1,
    FieldVal::Value(ModelVal::List(
      p.items
        .iter()
        .map(|u| Some(ModelVal::Message(user_to_model(u))))
        .collect(),
    )),
  );
  m.insert(
    2,
    FieldVal::Value(ModelVal::Message(user_to_model(&p.maybe))),
  );
  m.insert(
    3,
    FieldVal::Value(ModelVal::Message(user_to_model(&p.first))),
  );
  m.insert(
    4,
    FieldVal::Value(ModelVal::List(
      p.feed
        .iter()
        .map(|u| Some(ModelVal::Message(user_to_model(u))))
        .collect(),
    )),
  );
  m
}

pub fn model_to_tree_u32(m: &ModelMsg) -> Tree<Option<u32>> {
  let ModelVal::List(kids) = req_val(m, 2) else {
    panic!("kids")
  };
  Tree {
    value: Box::new(opt_val(m, 1).map(as_u32)),
    kids: kids
      .iter()
      .map(|it| model_to_tree_u32(as_msg(it.as_ref().unwrap())))
      .collect(),
    next: opt_val(m, 3).map(|v| Box::new(model_to_tree_u32(as_msg(v)))),
  }
}

pub fn tree_u32_to_model(t: &Tree<Option<u32>>) -> ModelMsg {
  let mut m = ModelMsg::new();
  m.insert(
    1,
    (*t.value).map_or(FieldVal::Absent, |v| {
      FieldVal::Value(ModelVal::Scalar(ScalarVal::U32(v)))
    }),
  );
  m.insert(
    2,
    FieldVal::Value(ModelVal::List(
      t.kids
        .iter()
        .map(|k| Some(ModelVal::Message(tree_u32_to_model(k))))
        .collect(),
    )),
  );
  m.insert(
    3,
    t.next.as_ref().map_or(FieldVal::Absent, |n| {
      FieldVal::Value(ModelVal::Message(tree_u32_to_model(n)))
    }),
  );
  m
}

pub fn event_to_model(e: &Event<'_, '_>) -> ModelMsg {
  let mut m = ModelMsg::new();
  m.insert(1, FieldVal::Value(ModelVal::Scalar(ScalarVal::U32(e.id))));
  m.insert(
    2,
    FieldVal::Value(ModelVal::Scalar(ScalarVal::String(e.topic.to_owned()))),
  );
  m.insert(
    3,
    FieldVal::Value(ModelVal::Scalar(ScalarVal::Bytes(e.data.to_vec()))),
  );
  m.insert(
    4,
    FieldVal::Value(ModelVal::List(
      e.labels
        .iter()
        .map(|&s| Some(ModelVal::Scalar(ScalarVal::String(s.to_owned()))))
        .collect(),
    )),
  );
  m.insert(
    5,
    e.note.map_or(FieldVal::Absent, |s| {
      FieldVal::Value(ModelVal::Scalar(ScalarVal::String(s.to_owned())))
    }),
  );
  m
}

pub fn model_to_orders_args(m: &ModelMsg) -> OrdersArgs {
  OrdersArgs {
    first: as_i32(req_val(m, 1)),
    size: opt_val(m, 2).map(as_u32),
  }
}

pub fn orders_args_to_model(o: &OrdersArgs) -> ModelMsg {
  let mut m = ModelMsg::new();
  m.insert(
    1,
    FieldVal::Value(ModelVal::Scalar(ScalarVal::I32(o.first))),
  );
  m.insert(
    2,
    match o.size {
      Some(v) => FieldVal::Value(ModelVal::Scalar(ScalarVal::U32(v))),
      None => FieldVal::Null,
    },
  );
  m
}

pub fn model_to_price(m: &ModelMsg) -> Price {
  Price {
    mantissa: as_i64(req_val(m, 1)),
    exponent: opt_val(m, 2).map(as_u32),
  }
}

pub fn price_to_model(p: &Price) -> ModelMsg {
  let mut m = ModelMsg::new();
  m.insert(
    1,
    FieldVal::Value(ModelVal::Scalar(ScalarVal::I64(p.mantissa))),
  );
  m.insert(
    2,
    p.exponent.map_or(FieldVal::Absent, |v| {
      FieldVal::Value(ModelVal::Scalar(ScalarVal::U32(v)))
    }),
  );
  m
}

pub fn model_to_patch(m: &ModelMsg) -> Patch {
  Patch {
    count: match pres_val(m, 1) {
      Presence::Absent => Presence::Absent,
      Presence::Null => Presence::Null,
      Presence::Value(v) => Presence::Value(as_u32(v)),
    },
    bio: match pres_val(m, 2) {
      Presence::Absent => Presence::Absent,
      Presence::Null => Presence::Null,
      Presence::Value(v) => Presence::Value(to_utf8(as_str(v))),
    },
    plain: opt_val(m, 3).map(as_u32),
    price: match pres_val(m, 4) {
      Presence::Absent => Presence::Absent,
      Presence::Null => Presence::Null,
      Presence::Value(v) => Presence::Value(model_to_price(as_msg(v))),
    },
    marks: match pres_val(m, 7) {
      Presence::Absent => Presence::Absent,
      Presence::Null => Presence::Null,
      Presence::Value(v) => {
        let ModelVal::List(items) = v else {
          panic!("marks")
        };
        Presence::Value(items.iter().map(|it| it.as_ref().map(as_u32)).collect())
      }
    },
  }
}

pub fn patch_to_model(p: &Patch) -> ModelMsg {
  let mut m = ModelMsg::new();
  m.insert(
    1,
    match p.count {
      Presence::Absent => FieldVal::Absent,
      Presence::Null => FieldVal::Null,
      Presence::Value(v) => FieldVal::Value(ModelVal::Scalar(ScalarVal::U32(v))),
    },
  );
  m.insert(
    2,
    match &p.bio {
      Presence::Absent => FieldVal::Absent,
      Presence::Null => FieldVal::Null,
      Presence::Value(v) => {
        FieldVal::Value(ModelVal::Scalar(ScalarVal::String(v.as_str().to_owned())))
      }
    },
  );
  m.insert(
    3,
    p.plain.map_or(FieldVal::Absent, |v| {
      FieldVal::Value(ModelVal::Scalar(ScalarVal::U32(v)))
    }),
  );
  m.insert(
    4,
    match &p.price {
      Presence::Absent => FieldVal::Absent,
      Presence::Null => FieldVal::Null,
      Presence::Value(v) => FieldVal::Value(ModelVal::Message(price_to_model(v))),
    },
  );
  m.insert(
    7,
    match &p.marks {
      Presence::Absent => FieldVal::Absent,
      Presence::Null => FieldVal::Null,
      Presence::Value(items) => FieldVal::Value(ModelVal::List(
        items
          .iter()
          .map(|it| it.map(|v| ModelVal::Scalar(ScalarVal::U32(v))))
          .collect(),
      )),
    },
  );
  m
}

pub fn model_to_alpha(m: &ModelMsg) -> Alpha {
  Alpha {
    id: as_u32(req_val(m, 1)),
    extra: as_u32(req_val(m, 2)),
    code: as_u32(req_val(m, 3)),
  }
}

pub fn alpha_to_model(a: &Alpha) -> ModelMsg {
  let mut m = ModelMsg::new();
  m.insert(1, FieldVal::Value(ModelVal::Scalar(ScalarVal::U32(a.id))));
  m.insert(
    2,
    FieldVal::Value(ModelVal::Scalar(ScalarVal::U32(a.extra))),
  );
  m.insert(3, FieldVal::Value(ModelVal::Scalar(ScalarVal::U32(a.code))));
  m
}

pub fn model_to_beta(m: &ModelMsg) -> Beta {
  Beta {
    id: as_u32(req_val(m, 1)),
    code: as_u32(req_val(m, 3)),
    extra: as_u32(req_val(m, 5)),
  }
}

pub fn beta_to_model(b: &Beta) -> ModelMsg {
  let mut m = ModelMsg::new();
  m.insert(1, FieldVal::Value(ModelVal::Scalar(ScalarVal::U32(b.id))));
  m.insert(3, FieldVal::Value(ModelVal::Scalar(ScalarVal::U32(b.code))));
  m.insert(
    5,
    FieldVal::Value(ModelVal::Scalar(ScalarVal::U32(b.extra))),
  );
  m
}

pub fn model_to_media(member: u32, body: &UnionBody) -> Media<Global> {
  match (member, body) {
    (1, UnionBody::Known(m)) => Media::Alpha(model_to_alpha(m)),
    (2, UnionBody::Known(m)) => Media::Beta(model_to_beta(m)),
    (n, UnionBody::Unknown(raw)) => Media::unknown(n, Bytes::copy_from_slice(raw)).unwrap(),
    _ => panic!("invalid Media {member} {body:?}"),
  }
}

pub fn media_to_model(m: &Media<Global>) -> (u32, UnionBody) {
  match m {
    Media::Alpha(a) => (1, UnionBody::Known(alpha_to_model(a))),
    Media::Beta(b) => (2, UnionBody::Known(beta_to_model(b))),
    Media::Unknown(n, b) => (*n, UnionBody::Unknown(b.to_vec())),
    _ => unreachable!(),
  }
}

pub fn model_to_closed_media(member: u32, body: &UnionBody) -> ClosedMedia {
  match (member, body) {
    (1, UnionBody::Known(m)) => ClosedMedia::Alpha(model_to_alpha(m)),
    (2, UnionBody::Known(m)) => ClosedMedia::Beta(model_to_beta(m)),
    _ => panic!("invalid ClosedMedia {member} {body:?}"),
  }
}

pub fn closed_media_to_model(m: &ClosedMedia) -> (u32, UnionBody) {
  match m {
    ClosedMedia::Alpha(a) => (1, UnionBody::Known(alpha_to_model(a))),
    ClosedMedia::Beta(b) => (2, UnionBody::Known(beta_to_model(b))),
  }
}

pub fn node_to_model(n: &NodeDispatch<Global>) -> (u32, InterfaceBody) {
  match n {
    NodeDispatch::Alpha(a) => (NODE_ALPHA_ID, InterfaceBody::Known(alpha_to_model(a))),
    NodeDispatch::Beta(b) => (NODE_BETA_ID, InterfaceBody::Known(beta_to_model(b))),
    NodeDispatch::Unknown(v) => {
      let mut common = ModelMsg::new();
      common.insert(
        1,
        FieldVal::Value(ModelVal::Scalar(ScalarVal::U32(v.fields().id))),
      );
      common.insert(
        3,
        FieldVal::Value(ModelVal::Scalar(ScalarVal::U32(v.fields().code))),
      );
      (
        v.number(),
        InterfaceBody::Unknown {
          common,
          raw_body: v.body().to_vec(),
        },
      )
    }
    _ => unreachable!(),
  }
}

// ---------------------------------------------------------------------------
// Unified Model Encode / Decode / Project for FamilyKind
// ---------------------------------------------------------------------------

pub fn model_encode_family(
  schemas: &FamilySchemas,
  kind: FamilyKind,
  val: &ModelVal,
  opts: EncodeOpts,
) -> Vec<u8> {
  match (kind, val) {
    (FamilyKind::User, ModelVal::Message(m)) => {
      encode_msg_with_opts(&schemas.reg, schemas.user, m, opts)
    }
    (FamilyKind::Scalars, ModelVal::Message(m)) => {
      encode_msg_with_opts(&schemas.reg, schemas.scalars, m, opts)
    }
    (FamilyKind::Sample, ModelVal::Message(m)) => {
      encode_msg_with_opts(&schemas.reg, schemas.sample, m, opts)
    }
    (FamilyKind::Comment, ModelVal::Message(m)) => {
      encode_msg_with_opts(&schemas.reg, schemas.comment, m, opts)
    }
    (FamilyKind::Thread, ModelVal::Message(m)) => {
      encode_msg_with_opts(&schemas.reg, schemas.thread, m, opts)
    }
    (FamilyKind::PageU32, ModelVal::Message(m)) => {
      encode_msg_with_opts(&schemas.reg, schemas.page_u32, m, opts)
    }
    (FamilyKind::PageStr, ModelVal::Message(m)) => {
      encode_msg_with_opts(&schemas.reg, schemas.page_str, m, opts)
    }
    (FamilyKind::PageListStr, ModelVal::Message(m)) => {
      encode_msg_with_opts(&schemas.reg, schemas.page_list_str, m, opts)
    }
    (FamilyKind::PageUser, ModelVal::Message(m)) => {
      encode_msg_with_opts(&schemas.reg, schemas.page_user, m, opts)
    }
    (FamilyKind::TreeU32, ModelVal::Message(m)) => {
      encode_msg_with_opts(&schemas.reg, schemas.tree_u32, m, opts)
    }
    (FamilyKind::Event, ModelVal::Message(m)) => {
      encode_msg_with_opts(&schemas.reg, schemas.event, m, opts)
    }
    (FamilyKind::OrdersArgs, ModelVal::Message(m)) => {
      encode_msg_with_opts(&schemas.reg, schemas.orders_args, m, opts)
    }
    (FamilyKind::Patch, ModelVal::Message(m)) => {
      encode_msg_with_opts(&schemas.reg, schemas.patch, m, opts)
    }
    (FamilyKind::Media, ModelVal::Union { member, body }) => {
      encode_union_body(&schemas.reg, schemas.media, *member, body, opts)
    }
    (FamilyKind::ClosedMedia, ModelVal::Union { member, body }) => {
      encode_union_body(&schemas.reg, schemas.closed_media, *member, body, opts)
    }
    (FamilyKind::Node, ModelVal::Interface { type_id, body }) => {
      encode_interface_body(&schemas.reg, schemas.node, *type_id, body, opts)
    }
    _ => panic!("family kind/val mismatch: {kind:?}"),
  }
}

pub fn model_project_encode(
  schemas: &FamilySchemas,
  kind: FamilyKind,
  val: &ModelVal,
  sel: &ModelSel,
) -> Vec<u8> {
  let proj = match (kind, val) {
    (FamilyKind::User, ModelVal::Message(m)) => {
      ModelVal::Message(project_msg(&schemas.reg, schemas.user, m, sel))
    }
    (FamilyKind::Scalars, ModelVal::Message(m)) => {
      ModelVal::Message(project_msg(&schemas.reg, schemas.scalars, m, sel))
    }
    (FamilyKind::Sample, ModelVal::Message(m)) => {
      ModelVal::Message(project_msg(&schemas.reg, schemas.sample, m, sel))
    }
    (FamilyKind::Comment, ModelVal::Message(m)) => {
      ModelVal::Message(project_msg(&schemas.reg, schemas.comment, m, sel))
    }
    (FamilyKind::Thread, ModelVal::Message(m)) => {
      ModelVal::Message(project_msg(&schemas.reg, schemas.thread, m, sel))
    }
    (FamilyKind::PageU32, ModelVal::Message(m)) => {
      ModelVal::Message(project_msg(&schemas.reg, schemas.page_u32, m, sel))
    }
    (FamilyKind::PageStr, ModelVal::Message(m)) => {
      ModelVal::Message(project_msg(&schemas.reg, schemas.page_str, m, sel))
    }
    (FamilyKind::PageListStr, ModelVal::Message(m)) => {
      ModelVal::Message(project_msg(&schemas.reg, schemas.page_list_str, m, sel))
    }
    (FamilyKind::PageUser, ModelVal::Message(m)) => {
      ModelVal::Message(project_msg(&schemas.reg, schemas.page_user, m, sel))
    }
    (FamilyKind::TreeU32, ModelVal::Message(m)) => {
      ModelVal::Message(project_msg(&schemas.reg, schemas.tree_u32, m, sel))
    }
    (FamilyKind::Event, ModelVal::Message(m)) => {
      ModelVal::Message(project_msg(&schemas.reg, schemas.event, m, sel))
    }
    (FamilyKind::OrdersArgs, ModelVal::Message(m)) => {
      ModelVal::Message(project_msg(&schemas.reg, schemas.orders_args, m, sel))
    }
    (FamilyKind::Patch, ModelVal::Message(m)) => {
      ModelVal::Message(project_msg(&schemas.reg, schemas.patch, m, sel))
    }
    (FamilyKind::Media, ModelVal::Union { member, body }) => {
      let (m, b) = project_union(&schemas.reg, schemas.media, *member, body, sel);
      ModelVal::Union { member: m, body: b }
    }
    (FamilyKind::ClosedMedia, ModelVal::Union { member, body }) => {
      let (m, b) = project_union(&schemas.reg, schemas.closed_media, *member, body, sel);
      ModelVal::Union { member: m, body: b }
    }
    (FamilyKind::Node, ModelVal::Interface { type_id, body }) => {
      let (t, b) = project_interface(&schemas.reg, schemas.node, *type_id, body, sel);
      ModelVal::Interface {
        type_id: t,
        body: b,
      }
    }
    _ => panic!("family project mismatch: {kind:?}"),
  };
  model_encode_family(schemas, kind, &proj, EncodeOpts::default())
}

pub fn model_decode_family(
  schemas: &FamilySchemas,
  kind: FamilyKind,
  input: &[u8],
  opts: DecodeOpts,
) -> Result<ModelVal, super::model::ModelError> {
  match kind {
    FamilyKind::User => decode_msg(&schemas.reg, schemas.user, input, opts).map(ModelVal::Message),
    FamilyKind::Scalars => {
      decode_msg(&schemas.reg, schemas.scalars, input, opts).map(ModelVal::Message)
    }
    FamilyKind::Sample => {
      decode_msg(&schemas.reg, schemas.sample, input, opts).map(ModelVal::Message)
    }
    FamilyKind::Comment => {
      decode_msg(&schemas.reg, schemas.comment, input, opts).map(ModelVal::Message)
    }
    FamilyKind::Thread => {
      decode_msg(&schemas.reg, schemas.thread, input, opts).map(ModelVal::Message)
    }
    FamilyKind::PageU32 => {
      decode_msg(&schemas.reg, schemas.page_u32, input, opts).map(ModelVal::Message)
    }
    FamilyKind::PageStr => {
      decode_msg(&schemas.reg, schemas.page_str, input, opts).map(ModelVal::Message)
    }
    FamilyKind::PageListStr => {
      decode_msg(&schemas.reg, schemas.page_list_str, input, opts).map(ModelVal::Message)
    }
    FamilyKind::PageUser => {
      decode_msg(&schemas.reg, schemas.page_user, input, opts).map(ModelVal::Message)
    }
    FamilyKind::TreeU32 => {
      decode_msg(&schemas.reg, schemas.tree_u32, input, opts).map(ModelVal::Message)
    }
    FamilyKind::Event => {
      let mut o = opts;
      o.allows_message_merge = true;
      decode_msg(&schemas.reg, schemas.event, input, o).map(ModelVal::Message)
    }
    FamilyKind::OrdersArgs => {
      decode_msg(&schemas.reg, schemas.orders_args, input, opts).map(ModelVal::Message)
    }
    FamilyKind::Patch => {
      decode_msg(&schemas.reg, schemas.patch, input, opts).map(ModelVal::Message)
    }
    FamilyKind::Media => decode_union(&schemas.reg, schemas.media, input, opts)
      .map(|(member, body)| ModelVal::Union { member, body }),
    FamilyKind::ClosedMedia => decode_union(&schemas.reg, schemas.closed_media, input, opts)
      .map(|(member, body)| ModelVal::Union { member, body }),
    FamilyKind::Node => decode_interface(&schemas.reg, schemas.node, input, opts)
      .map(|(type_id, body)| ModelVal::Interface { type_id, body }),
  }
}

pub fn model_partial_decode_family(
  schemas: &FamilySchemas,
  kind: FamilyKind,
  sel: &ModelSel,
  input: &[u8],
  opts: DecodeOpts,
) -> Result<ModelVal, super::model::ModelError> {
  match kind {
    FamilyKind::User => {
      decode_partial_msg(&schemas.reg, schemas.user, sel, input, opts).map(ModelVal::Message)
    }
    FamilyKind::Scalars => {
      decode_partial_msg(&schemas.reg, schemas.scalars, sel, input, opts).map(ModelVal::Message)
    }
    FamilyKind::Sample => {
      decode_partial_msg(&schemas.reg, schemas.sample, sel, input, opts).map(ModelVal::Message)
    }
    FamilyKind::Comment => {
      decode_partial_msg(&schemas.reg, schemas.comment, sel, input, opts).map(ModelVal::Message)
    }
    FamilyKind::Thread => {
      decode_partial_msg(&schemas.reg, schemas.thread, sel, input, opts).map(ModelVal::Message)
    }
    FamilyKind::PageU32 => {
      decode_partial_msg(&schemas.reg, schemas.page_u32, sel, input, opts).map(ModelVal::Message)
    }
    FamilyKind::PageStr => {
      decode_partial_msg(&schemas.reg, schemas.page_str, sel, input, opts).map(ModelVal::Message)
    }
    FamilyKind::PageListStr => {
      decode_partial_msg(&schemas.reg, schemas.page_list_str, sel, input, opts)
        .map(ModelVal::Message)
    }
    FamilyKind::PageUser => {
      decode_partial_msg(&schemas.reg, schemas.page_user, sel, input, opts).map(ModelVal::Message)
    }
    FamilyKind::TreeU32 => {
      decode_partial_msg(&schemas.reg, schemas.tree_u32, sel, input, opts).map(ModelVal::Message)
    }
    FamilyKind::Event => {
      decode_partial_msg(&schemas.reg, schemas.event, sel, input, opts).map(ModelVal::Message)
    }
    FamilyKind::OrdersArgs => {
      decode_partial_msg(&schemas.reg, schemas.orders_args, sel, input, opts).map(ModelVal::Message)
    }
    FamilyKind::Patch => {
      decode_partial_msg(&schemas.reg, schemas.patch, sel, input, opts).map(ModelVal::Message)
    }
    FamilyKind::Media => decode_partial_union(&schemas.reg, schemas.media, sel, input, opts)
      .map(|(member, body)| ModelVal::Union { member, body }),
    FamilyKind::ClosedMedia => {
      decode_partial_union(&schemas.reg, schemas.closed_media, sel, input, opts)
        .map(|(member, body)| ModelVal::Union { member, body })
    }
    FamilyKind::Node => decode_partial_interface(&schemas.reg, schemas.node, sel, input, opts)
      .map(|(type_id, body)| ModelVal::Interface { type_id, body }),
  }
}

/// Encodes a `ModelVal` by constructing the corresponding `swan-family` Rust value and calling
/// `swan_proto::sheer::to_vec`. Returns `None` only for `NodeDispatch::Unknown` which has private
/// fields and is tested via decode -> re-encode instead.
pub fn swan_encode_from_model(kind: FamilyKind, val: &ModelVal, cx: &Context) -> Option<Vec<u8>> {
  match (kind, val) {
    (FamilyKind::User, ModelVal::Message(m)) => Some(to_vec(&model_to_user(m), cx).unwrap()),
    (FamilyKind::Scalars, ModelVal::Message(m)) => Some(to_vec(&model_to_scalars(m), cx).unwrap()),
    (FamilyKind::Sample, ModelVal::Message(m)) => Some(to_vec(&model_to_sample(m), cx).unwrap()),
    (FamilyKind::Comment, ModelVal::Message(m)) => Some(to_vec(&model_to_comment(m), cx).unwrap()),
    (FamilyKind::Thread, ModelVal::Message(m)) => Some(to_vec(&model_to_thread(m), cx).unwrap()),
    (FamilyKind::PageU32, ModelVal::Message(m)) => Some(to_vec(&model_to_page_u32(m), cx).unwrap()),
    (FamilyKind::PageStr, ModelVal::Message(m)) => Some(to_vec(&model_to_page_str(m), cx).unwrap()),
    (FamilyKind::PageListStr, ModelVal::Message(m)) => {
      Some(to_vec(&model_to_page_list_str(m), cx).unwrap())
    }
    (FamilyKind::PageUser, ModelVal::Message(m)) => {
      Some(to_vec(&model_to_page_user(m), cx).unwrap())
    }
    (FamilyKind::TreeU32, ModelVal::Message(m)) => Some(to_vec(&model_to_tree_u32(m), cx).unwrap()),
    (FamilyKind::Event, ModelVal::Message(m)) => {
      let topic = as_str(req_val(m, 2));
      let data = as_bytes(req_val(m, 3));
      let ModelVal::List(labels_v) = req_val(m, 4) else {
        panic!("labels")
      };
      let labels: Vec<&str> = labels_v
        .iter()
        .map(|it| as_str(it.as_ref().unwrap()))
        .collect();
      let note = opt_val(m, 5).map(as_str);
      let ev = Event {
        id: as_u32(req_val(m, 1)),
        topic,
        data,
        labels,
        note,
      };
      Some(to_vec(&ev, cx).unwrap())
    }
    (FamilyKind::OrdersArgs, ModelVal::Message(m)) => {
      Some(to_vec(&model_to_orders_args(m), cx).unwrap())
    }
    (FamilyKind::Patch, ModelVal::Message(m)) => Some(to_vec(&model_to_patch(m), cx).unwrap()),
    (FamilyKind::Media, ModelVal::Union { member, body }) => {
      Some(to_vec(&model_to_media(*member, body), cx).unwrap())
    }
    (FamilyKind::ClosedMedia, ModelVal::Union { member, body }) => {
      Some(to_vec(&model_to_closed_media(*member, body), cx).unwrap())
    }
    (FamilyKind::Node, ModelVal::Interface { type_id, body }) => match (*type_id, body) {
      (NODE_ALPHA_ID, InterfaceBody::Known(m)) => {
        Some(to_vec(&NodeDispatch::<Global>::Alpha(model_to_alpha(m)), cx).unwrap())
      }
      (NODE_BETA_ID, InterfaceBody::Known(m)) => {
        Some(to_vec(&NodeDispatch::<Global>::Beta(model_to_beta(m)), cx).unwrap())
      }
      _ => None,
    },
    _ => panic!("family swan encode mismatch: {kind:?}"),
  }
}

/// Checks full round-trip, alternate deliveries, borrowed shapes, and selector projections between
/// our clean-room model and `swan`.
pub fn verify_roundtrip_and_projection(
  schemas: &FamilySchemas,
  kind: FamilyKind,
  val: &ModelVal,
  sel: &ModelSel,
) {
  let cx = Context::default();
  let model_canonical = model_encode_family(schemas, kind, val, EncodeOpts::default());
  if let Some(swan_bytes) = swan_encode_from_model(kind, val, &cx) {
    assert_eq!(
      swan_bytes,
      model_canonical,
      "canonical encode mismatch for {}",
      kind.name()
    );
  }

  // Verify selector bytes round-trip through swan and have no unknown report (known-only sel).
  let sel_bytes = sel.encode();
  verify_selector_agreement(schemas, kind, &sel_bytes);

  // Test canonical + alternate valid encodings (stream <-> packed, reversed fields, interleaved).
  let mut variants = vec![model_canonical.clone()];
  for opts in [
    EncodeOpts {
      force_stream: Some(false),
      reverse_fields: false,
      interleave_streams: false,
    },
    EncodeOpts {
      force_stream: Some(true),
      reverse_fields: true,
      interleave_streams: true,
    },
  ] {
    let alt = model_encode_family(schemas, kind, val, opts);
    if alt != model_canonical {
      variants.push(alt);
    }
  }

  let expected_proj = model_project_encode(schemas, kind, val, sel);
  let opts = DecodeOpts::default();

  for wire in &variants {
    // Model decodes alternate wire back to the exact same value.
    let model_dec = model_decode_family(schemas, kind, wire, opts)
      .unwrap_or_else(|e| panic!("model failed to decode own wire for {}: {e:?}", kind.name()));
    assert_eq!(
      model_dec,
      *val,
      "model round-trip mismatch for {}",
      kind.name()
    );

    // Swan decodes the wire in whole, borrowed, partial, and borrowed-partial shapes, and matches
    // model both in decoded value and in projected/re-encoded bytes.
    verify_swan_decodes_to(
      kind,
      wire,
      &sel_bytes,
      val,
      &model_canonical,
      &expected_proj,
      &cx,
    );
  }
}

fn check_four_shapes<'de, W, R, P, PR, S>(
  name: &str,
  wire: &'de [u8],
  sel_bytes: &[u8],
  expected_canonical: &[u8],
  expected_proj: &[u8],
  cx: &Context,
  check_whole_value: impl FnOnce(&W),
) where
  W: Body + PartialBody<S> + for<'a> DecodeBody<'a>,
  R: Body + PartialBody<S> + DecodeBody<'de>,
  P: Body + for<'a> PartialDecodeBody<'a, S>,
  PR: Body + PartialDecodeBody<'de, S>,
  S: ReadSelector,
{
  let (sel, unknown) = selector::decode::<S>(sel_bytes, cx).expect("valid selector");
  assert!(unknown.is_none(), "{name}: unexpected unknown selector");

  let whole: W = decode(wire, cx).unwrap_or_else(|e| panic!("{name} whole decode: {e:?}"));
  check_whole_value(&whole);
  assert_eq!(
    to_vec(&whole, cx).unwrap(),
    expected_canonical,
    "{name} whole re-encode"
  );
  assert_eq!(
    to_vec(&Projection::new(&whole, &sel), cx).unwrap(),
    expected_proj,
    "{name} whole projection"
  );

  let lent: R = decode(wire, cx).unwrap_or_else(|e| panic!("{name} borrowed decode: {e:?}"));
  let lent_reenc = to_vec(&lent, cx).unwrap();
  // Borrowed shape keeps wire order for maps/sets, so re-decode as owned to compare canonically.
  let lent_owned: W = decode(&lent_reenc, cx).unwrap();
  assert_eq!(
    to_vec(&lent_owned, cx).unwrap(),
    expected_canonical,
    "{name} borrowed re-encode canonical"
  );

  let part: P =
    partial_decode(wire, &sel, cx).unwrap_or_else(|e| panic!("{name} partial decode: {e:?}"));
  assert_eq!(
    to_vec(&part, cx).unwrap(),
    expected_proj,
    "{name} partial decode encode"
  );

  let lent_part: PR = partial_decode(wire, &sel, cx)
    .unwrap_or_else(|e| panic!("{name} borrowed partial decode: {e:?}"));
  let lent_part_bytes = to_vec(&lent_part, cx).unwrap();
  let lent_part_owned: P = partial_decode(&lent_part_bytes, &sel, cx).unwrap();
  assert_eq!(
    to_vec(&lent_part_owned, cx).unwrap(),
    expected_proj,
    "{name} borrowed partial canonical"
  );
}

fn verify_swan_decodes_to(
  kind: FamilyKind,
  wire: &[u8],
  sel_bytes: &[u8],
  expected_val: &ModelVal,
  expected_canonical: &[u8],
  expected_proj: &[u8],
  cx: &Context,
) {
  let name = kind.name();
  match kind {
    FamilyKind::User => {
      check_four_shapes::<User, UserRef<'_>, PartialUser, PartialUserRef<'_>, UserSelector>(
        name,
        wire,
        sel_bytes,
        expected_canonical,
        expected_proj,
        cx,
        |w| {
          assert_eq!(
            &ModelVal::Message(user_to_model(w)),
            expected_val,
            "{name} value"
          )
        },
      )
    }
    FamilyKind::Scalars => check_four_shapes::<
      Scalars,
      ScalarsRef<'_>,
      PartialScalars,
      PartialScalarsRef<'_>,
      ScalarsSelector,
    >(
      name,
      wire,
      sel_bytes,
      expected_canonical,
      expected_proj,
      cx,
      |w| {
        assert_eq!(
          &ModelVal::Message(scalars_to_model(w)),
          expected_val,
          "{name} value"
        )
      },
    ),
    FamilyKind::Sample => {
      check_four_shapes::<Sample, SampleRef<'_>, PartialSample, PartialSampleRef<'_>, SampleSelector>(
        name,
        wire,
        sel_bytes,
        expected_canonical,
        expected_proj,
        cx,
        |w| {
          assert_eq!(
            &ModelVal::Message(sample_to_model(w)),
            expected_val,
            "{name} value"
          )
        },
      )
    }
    FamilyKind::Comment => check_four_shapes::<
      Comment,
      CommentRef<'_>,
      PartialComment,
      PartialCommentRef<'_>,
      CommentSelector,
    >(
      name,
      wire,
      sel_bytes,
      expected_canonical,
      expected_proj,
      cx,
      |w| {
        assert_eq!(
          &ModelVal::Message(comment_to_model(w)),
          expected_val,
          "{name} value"
        )
      },
    ),
    FamilyKind::Thread => {
      check_four_shapes::<Thread, ThreadRef<'_>, PartialThread, PartialThreadRef<'_>, ThreadSelector>(
        name,
        wire,
        sel_bytes,
        expected_canonical,
        expected_proj,
        cx,
        |w| {
          assert_eq!(
            &ModelVal::Message(thread_to_model(w)),
            expected_val,
            "{name} value"
          )
        },
      )
    }
    FamilyKind::PageU32 => check_four_shapes::<
      Page<Option<u32>>,
      PageRef<'_, Option<u32>>,
      PartialPage<Option<u32>>,
      PartialPageRef<'_, Option<u32>>,
      PageSelector<()>,
    >(
      name,
      wire,
      sel_bytes,
      expected_canonical,
      expected_proj,
      cx,
      |w| {
        assert_eq!(
          &ModelVal::Message(page_u32_to_model(w)),
          expected_val,
          "{name} value"
        )
      },
    ),
    FamilyKind::PageStr => check_four_shapes::<
      Page<Option<Utf8Bytes>>,
      PageRef<'_, Option<Utf8Bytes>>,
      PartialPage<Option<Utf8Bytes>>,
      PartialPageRef<'_, Option<Utf8Bytes>>,
      PageSelector<()>,
    >(
      name,
      wire,
      sel_bytes,
      expected_canonical,
      expected_proj,
      cx,
      |w| {
        assert_eq!(
          &ModelVal::Message(page_str_to_model(w)),
          expected_val,
          "{name} value"
        )
      },
    ),
    FamilyKind::PageListStr => check_four_shapes::<
      Page<Option<Vec<Option<Utf8Bytes>>>>,
      PageRef<'_, Option<Vec<Option<Utf8Bytes>>>>,
      PartialPage<Option<Vec<Option<Utf8Bytes>>>>,
      PartialPageRef<'_, Option<Vec<Option<Utf8Bytes>>>>,
      PageSelector<()>,
    >(
      name,
      wire,
      sel_bytes,
      expected_canonical,
      expected_proj,
      cx,
      |w| {
        assert_eq!(
          &ModelVal::Message(page_list_str_to_model(w)),
          expected_val,
          "{name} value"
        )
      },
    ),
    FamilyKind::PageUser => check_four_shapes::<
      Page<User>,
      PageRef<'_, User>,
      PartialPage<User>,
      PartialPageRef<'_, User>,
      PageSelector<UserSelector>,
    >(
      name,
      wire,
      sel_bytes,
      expected_canonical,
      expected_proj,
      cx,
      |w| {
        assert_eq!(
          &ModelVal::Message(page_user_to_model(w)),
          expected_val,
          "{name} value"
        )
      },
    ),
    FamilyKind::TreeU32 => check_four_shapes::<
      Tree<Option<u32>>,
      TreeRef<'_, Option<u32>>,
      PartialTree<Option<u32>>,
      PartialTreeRef<'_, Option<u32>>,
      TreeSelector<()>,
    >(
      name,
      wire,
      sel_bytes,
      expected_canonical,
      expected_proj,
      cx,
      |w| {
        assert_eq!(
          &ModelVal::Message(tree_u32_to_model(w)),
          expected_val,
          "{name} value"
        )
      },
    ),
    FamilyKind::Event => {
      let (sel, unknown) = selector::decode::<EventSelector>(sel_bytes, cx).unwrap();
      assert!(unknown.is_none());
      let whole: Event<'_, '_> = decode(wire, cx).unwrap();
      assert_eq!(
        &ModelVal::Message(event_to_model(&whole)),
        expected_val,
        "{name} value"
      );
      assert_eq!(
        to_vec(&whole, cx).unwrap(),
        expected_canonical,
        "{name} re-encode"
      );
      assert_eq!(
        to_vec(&Projection::new(&whole, &sel), cx).unwrap(),
        expected_proj,
        "{name} projection"
      );
    }
    FamilyKind::OrdersArgs => {
      let (sel, unknown) = selector::decode::<OrdersArgsSelector>(sel_bytes, cx).unwrap();
      assert!(unknown.is_none());
      let whole: OrdersArgs = decode(wire, cx).unwrap();
      assert_eq!(
        &ModelVal::Message(orders_args_to_model(&whole)),
        expected_val,
        "{name} value"
      );
      assert_eq!(
        to_vec(&whole, cx).unwrap(),
        expected_canonical,
        "{name} re-encode"
      );
      assert_eq!(
        to_vec(&Projection::new(&whole, &sel), cx).unwrap(),
        expected_proj,
        "{name} projection"
      );
      let lent: OrdersArgsRef<'_> = decode(wire, cx).unwrap();
      assert_eq!(
        to_vec(&lent, cx).unwrap(),
        expected_canonical,
        "{name} ref re-encode"
      );
      let part: PartialOrdersArgs = partial_decode(wire, &sel, cx).unwrap();
      assert_eq!(to_vec(&part, cx).unwrap(), expected_proj, "{name} partial");
      let lent_part: PartialOrdersArgsRef<'_> = partial_decode(wire, &sel, cx).unwrap();
      assert_eq!(
        to_vec(&lent_part, cx).unwrap(),
        expected_proj,
        "{name} partial ref"
      );
    }
    FamilyKind::Patch => {
      check_four_shapes::<Patch, PatchRef<'_>, PartialPatch, PartialPatchRef<'_>, PatchSelector>(
        name,
        wire,
        sel_bytes,
        expected_canonical,
        expected_proj,
        cx,
        |w| {
          assert_eq!(
            &ModelVal::Message(patch_to_model(w)),
            expected_val,
            "{name} value"
          )
        },
      )
    }
    FamilyKind::Media => {
      check_four_shapes::<Media, MediaRef<'_>, PartialMedia, PartialMediaRef<'_>, MediaSelector>(
        name,
        wire,
        sel_bytes,
        expected_canonical,
        expected_proj,
        cx,
        |w| {
          let (member, body) = media_to_model(w);
          assert_eq!(
            &ModelVal::Union { member, body },
            expected_val,
            "{name} value"
          );
        },
      )
    }
    FamilyKind::ClosedMedia => check_four_shapes::<
      ClosedMedia,
      ClosedMediaRef<'_>,
      PartialClosedMedia,
      PartialClosedMediaRef<'_>,
      MediaSelector,
    >(
      name,
      wire,
      sel_bytes,
      expected_canonical,
      expected_proj,
      cx,
      |w| {
        let (member, body) = closed_media_to_model(w);
        assert_eq!(
          &ModelVal::Union { member, body },
          expected_val,
          "{name} value"
        );
      },
    ),
    FamilyKind::Node => {
      let (sel, unknown) = selector::decode::<NodeSelector>(sel_bytes, cx).unwrap();
      assert!(unknown.is_none());
      let whole: NodeDispatch = decode(wire, cx).unwrap();
      let (type_id, body) = node_to_model(&whole);
      assert_eq!(
        &ModelVal::Interface { type_id, body },
        expected_val,
        "{name} value"
      );
      assert_eq!(
        to_vec(&whole, cx).unwrap(),
        expected_canonical,
        "{name} re-encode"
      );
      assert_eq!(
        to_vec(&Projection::new(&whole, &sel), cx).unwrap(),
        expected_proj,
        "{name} projection"
      );
      let lent: NodeDispatchRef<'_> = decode(wire, cx).unwrap();
      assert_eq!(to_vec(&lent, cx).unwrap(), expected_canonical, "{name} ref");
      let part: PartialNodeDispatch = partial_decode(wire, &sel, cx).unwrap();
      assert_eq!(to_vec(&part, cx).unwrap(), expected_proj, "{name} partial");
      let lent_part: PartialNodeDispatchRef<'_> = partial_decode(wire, &sel, cx).unwrap();
      // Note: borrowed partial unknown interface keeps raw body slice; re-projecting checks semantics.
      if matches!(whole, NodeDispatch::Alpha(_) | NodeDispatch::Beta(_)) {
        assert_eq!(
          to_vec(&lent_part, cx).unwrap(),
          expected_proj,
          "{name} partial ref"
        );
      }
    }
  }
}

// ---------------------------------------------------------------------------
// Selector Differential Comparison
// ---------------------------------------------------------------------------

fn check_sel_pair<S: ReadSelector>(schemas: &FamilySchemas, kind: FamilyKind, input: &[u8]) {
  let cx = Context::default();
  let model_res = decode_sel(&schemas.reg, kind.sel_target(schemas), input, 100);
  let swan_res = selector::decode::<S>(input, &cx);

  match (model_res, swan_res) {
    (Ok((mk, mr)), Ok((sk, sr))) => {
      let swan_known_bytes = selector::to_vec(&sk).unwrap();
      let swan_report_bytes = sr.as_bytes();
      assert_eq!(
        swan_known_bytes,
        mk.encode(),
        "selector known mismatch for {} on {input:02x?}",
        kind.name()
      );
      assert_eq!(
        swan_report_bytes,
        mr.encode().as_slice(),
        "selector unknown report mismatch for {} on {input:02x?}",
        kind.name()
      );
    }
    (Err(_), Err(se)) => {
      assert!(
        se.offset() <= input.len(),
        "selector error offset {} > len {} on {input:02x?}",
        se.offset(),
        input.len()
      );
    }
    (Ok((mk, mr)), Err(se)) => {
      panic!(
        "selector divergence for {} on {input:02x?}: model accepted (known={:02x?}, report={:02x?}), swan refused with {se:?}",
        kind.name(),
        mk.encode(),
        mr.encode()
      );
    }
    (Err(me), Ok((sk, sr))) => {
      panic!(
        "selector divergence for {} on {input:02x?}: model refused with {me:?}, swan accepted (known={:02x?}, report={:02x?})",
        kind.name(),
        selector::to_vec(&sk).unwrap(),
        sr.as_bytes()
      );
    }
  }
}

pub fn verify_selector_agreement(schemas: &FamilySchemas, kind: FamilyKind, input: &[u8]) {
  match kind {
    FamilyKind::User => check_sel_pair::<UserSelector>(schemas, kind, input),
    FamilyKind::Scalars => check_sel_pair::<ScalarsSelector>(schemas, kind, input),
    FamilyKind::Sample => check_sel_pair::<SampleSelector>(schemas, kind, input),
    FamilyKind::Comment => check_sel_pair::<CommentSelector>(schemas, kind, input),
    FamilyKind::Thread => check_sel_pair::<ThreadSelector>(schemas, kind, input),
    FamilyKind::PageU32 | FamilyKind::PageStr | FamilyKind::PageListStr => {
      check_sel_pair::<PageSelector<()>>(schemas, kind, input)
    }
    FamilyKind::PageUser => check_sel_pair::<PageSelector<UserSelector>>(schemas, kind, input),
    FamilyKind::TreeU32 => check_sel_pair::<TreeSelector<()>>(schemas, kind, input),
    FamilyKind::Event => check_sel_pair::<EventSelector>(schemas, kind, input),
    FamilyKind::OrdersArgs => check_sel_pair::<OrdersArgsSelector>(schemas, kind, input),
    FamilyKind::Patch => check_sel_pair::<PatchSelector>(schemas, kind, input),
    FamilyKind::Media | FamilyKind::ClosedMedia => {
      check_sel_pair::<MediaSelector>(schemas, kind, input)
    }
    FamilyKind::Node => check_sel_pair::<NodeSelector>(schemas, kind, input),
  }
}

// ---------------------------------------------------------------------------
// Arbitrary / Invalid Wire Refusal Agreement (Model vs Swan)
// ---------------------------------------------------------------------------

fn compare_whole_and_partial<'de, W, R, P, PR, S>(
  schemas: &FamilySchemas,
  kind: FamilyKind,
  body: &'de [u8],
  sel: &ModelSel,
  opts: DecodeOpts,
) where
  W: Body + for<'a> DecodeBody<'a>,
  R: Body + DecodeBody<'de>,
  P: Body + for<'a> PartialDecodeBody<'a, S>,
  PR: Body + PartialDecodeBody<'de, S>,
  S: ReadSelector,
{
  let cx = to_swan_context(opts);
  let def_cx = Context::default();

  // Whole owned comparison
  let m_whole = model_decode_family(schemas, kind, body, opts);
  let s_whole: Result<W, DecodeError> = decode(body, &cx);
  match (&m_whole, &s_whole) {
    (Ok(mv), Ok(sv)) => {
      let m_bytes = model_encode_family(schemas, kind, mv, EncodeOpts::default());
      let s_bytes = to_vec(sv, &def_cx).unwrap();
      assert_eq!(
        s_bytes,
        m_bytes,
        "whole canonical bytes diverged for {} (opts={opts:?}) on {body:02x?}",
        kind.name()
      );
    }
    (Err(_), Err(se)) => {
      assert!(
        se.offset() <= body.len(),
        "{}: error offset {} > len {}",
        kind.name(),
        se.offset(),
        body.len()
      );
    }
    (Ok(mv), Err(se)) => {
      panic!(
        "whole divergence for {} (opts={opts:?}) on {body:02x?}: model accepted ({mv:?}), swan refused ({se:?})",
        kind.name()
      );
    }
    (Err(me), Ok(sv)) => {
      panic!(
        "whole divergence for {} (opts={opts:?}) on {body:02x?}: model refused ({me:?}), swan accepted ({:02x?})",
        kind.name(),
        to_vec(sv, &def_cx).unwrap()
      );
    }
  }

  // Whole borrowed comparison (models borrowed semantics: keeps duplicate set/map keys, refuses
  // nested message merge under ProtobufMerge, leaves OrdersArgs defaults as wire-level presence).
  let borrowed_opts = DecodeOpts {
    borrowed: true,
    allows_message_merge: false,
    ..opts
  };
  let m_ref = model_decode_family(schemas, kind, body, borrowed_opts);
  let s_ref: Result<R, DecodeError> = decode(body, &cx);
  match (&m_ref, &s_ref) {
    (Ok(_), Ok(_)) => {}
    (Err(_), Err(se)) => {
      assert!(
        se.offset() <= body.len(),
        "{}: borrowed error offset {} > len {}",
        kind.name(),
        se.offset(),
        body.len()
      );
    }
    (Ok(mv), Err(se)) => {
      panic!(
        "borrowed whole divergence for {} (opts={borrowed_opts:?}) on {body:02x?}: model accepted ({mv:?}), swan refused ({se:?})",
        kind.name()
      );
    }
    (Err(me), Ok(sv)) => {
      panic!(
        "borrowed whole divergence for {} (opts={borrowed_opts:?}) on {body:02x?}: model refused ({me:?}), swan accepted ({:02x?})",
        kind.name(),
        to_vec(sv, &def_cx).unwrap()
      );
    }
  }

  // Partial owned comparison
  let sel_bytes = sel.encode();
  let (swan_sel, unknown) = selector::decode::<S>(&sel_bytes, &def_cx).expect("valid sel");
  assert!(unknown.is_none());
  let m_part = model_partial_decode_family(schemas, kind, sel, body, opts);
  let s_part: Result<P, DecodeError> = partial_decode(body, &swan_sel, &cx);
  match (&m_part, &s_part) {
    (Ok(mv), Ok(sv)) => {
      let m_bytes = model_encode_family(schemas, kind, mv, EncodeOpts::default());
      let s_bytes = to_vec(sv, &def_cx).unwrap();
      assert_eq!(
        s_bytes,
        m_bytes,
        "partial canonical bytes diverged for {} (sel={sel_bytes:02x?}, opts={opts:?}) on {body:02x?}",
        kind.name()
      );
    }
    (Err(_), Err(se)) => {
      assert!(
        se.offset() <= body.len(),
        "{}: partial error offset {} > len {}",
        kind.name(),
        se.offset(),
        body.len()
      );
    }
    (Ok(mv), Err(se)) => {
      panic!(
        "partial divergence for {} (sel={sel_bytes:02x?}, opts={opts:?}) on {body:02x?}: model accepted ({mv:?}), swan refused ({se:?})",
        kind.name()
      );
    }
    (Err(me), Ok(sv)) => {
      panic!(
        "partial divergence for {} (sel={sel_bytes:02x?}, opts={opts:?}) on {body:02x?}: model refused ({me:?}), swan accepted ({:02x?})",
        kind.name(),
        to_vec(sv, &def_cx).unwrap()
      );
    }
  }

  // Partial borrowed comparison
  let m_part_ref = model_partial_decode_family(schemas, kind, sel, body, borrowed_opts);
  let s_part_ref: Result<PR, DecodeError> = partial_decode(body, &swan_sel, &cx);
  match (&m_part_ref, &s_part_ref) {
    (Ok(_), Ok(_)) => {}
    (Err(_), Err(se)) => {
      assert!(
        se.offset() <= body.len(),
        "{}: borrowed partial error offset {} > len {}",
        kind.name(),
        se.offset(),
        body.len()
      );
    }
    (Ok(mv), Err(se)) => {
      panic!(
        "borrowed partial divergence for {} (sel={sel_bytes:02x?}, opts={borrowed_opts:?}) on {body:02x?}: model accepted ({mv:?}), swan refused ({se:?})",
        kind.name()
      );
    }
    (Err(me), Ok(sv)) => {
      panic!(
        "borrowed partial divergence for {} (sel={sel_bytes:02x?}, opts={borrowed_opts:?}) on {body:02x?}: model refused ({me:?}), swan accepted ({:02x?})",
        kind.name(),
        to_vec(sv, &def_cx).unwrap()
      );
    }
  }
}

pub fn verify_wire_agreement(
  schemas: &FamilySchemas,
  kind: FamilyKind,
  body: &[u8],
  sel: &ModelSel,
  opts: DecodeOpts,
) {
  match kind {
    FamilyKind::User => {
      compare_whole_and_partial::<User, UserRef<'_>, PartialUser, PartialUserRef<'_>, UserSelector>(
        schemas, kind, body, sel, opts,
      )
    }
    FamilyKind::Scalars => compare_whole_and_partial::<
      Scalars,
      ScalarsRef<'_>,
      PartialScalars,
      PartialScalarsRef<'_>,
      ScalarsSelector,
    >(schemas, kind, body, sel, opts),
    FamilyKind::Sample => compare_whole_and_partial::<
      Sample,
      SampleRef<'_>,
      PartialSample,
      PartialSampleRef<'_>,
      SampleSelector,
    >(schemas, kind, body, sel, opts),
    FamilyKind::Comment => compare_whole_and_partial::<
      Comment,
      CommentRef<'_>,
      PartialComment,
      PartialCommentRef<'_>,
      CommentSelector,
    >(schemas, kind, body, sel, opts),
    FamilyKind::Thread => compare_whole_and_partial::<
      Thread,
      ThreadRef<'_>,
      PartialThread,
      PartialThreadRef<'_>,
      ThreadSelector,
    >(schemas, kind, body, sel, opts),
    FamilyKind::PageU32 => compare_whole_and_partial::<
      Page<Option<u32>>,
      PageRef<'_, Option<u32>>,
      PartialPage<Option<u32>>,
      PartialPageRef<'_, Option<u32>>,
      PageSelector<()>,
    >(schemas, kind, body, sel, opts),
    FamilyKind::PageStr => compare_whole_and_partial::<
      Page<Option<Utf8Bytes>>,
      PageRef<'_, Option<Utf8Bytes>>,
      PartialPage<Option<Utf8Bytes>>,
      PartialPageRef<'_, Option<Utf8Bytes>>,
      PageSelector<()>,
    >(schemas, kind, body, sel, opts),
    FamilyKind::PageListStr => compare_whole_and_partial::<
      Page<Option<Vec<Option<Utf8Bytes>>>>,
      PageRef<'_, Option<Vec<Option<Utf8Bytes>>>>,
      PartialPage<Option<Vec<Option<Utf8Bytes>>>>,
      PartialPageRef<'_, Option<Vec<Option<Utf8Bytes>>>>,
      PageSelector<()>,
    >(schemas, kind, body, sel, opts),
    FamilyKind::PageUser => compare_whole_and_partial::<
      Page<User>,
      PageRef<'_, User>,
      PartialPage<User>,
      PartialPageRef<'_, User>,
      PageSelector<UserSelector>,
    >(schemas, kind, body, sel, opts),
    FamilyKind::TreeU32 => compare_whole_and_partial::<
      Tree<Option<u32>>,
      TreeRef<'_, Option<u32>>,
      PartialTree<Option<u32>>,
      PartialTreeRef<'_, Option<u32>>,
      TreeSelector<()>,
    >(schemas, kind, body, sel, opts),
    FamilyKind::Event => {
      let cx = to_swan_context(opts);
      let def_cx = Context::default();
      let m_whole = model_decode_family(schemas, kind, body, opts);
      let s_whole: Result<Event<'_, '_>, DecodeError> = decode(body, &cx);
      match (&m_whole, &s_whole) {
        (Ok(mv), Ok(sv)) => {
          let m_bytes = model_encode_family(schemas, kind, mv, EncodeOpts::default());
          assert_eq!(
            to_vec(sv, &def_cx).unwrap(),
            m_bytes,
            "Event whole mismatch"
          );
        }
        (Err(_), Err(se)) => assert!(se.offset() <= body.len()),
        (Ok(mv), Err(se)) => {
          panic!("Event divergence on {body:02x?}: model accepted ({mv:?}), swan refused ({se:?})")
        }
        (Err(me), Ok(sv)) => {
          panic!(
            "Event divergence on {body:02x?}: model refused ({me:?}), swan accepted ({:02x?})",
            to_vec(sv, &def_cx).unwrap()
          )
        }
      }
    }
    FamilyKind::OrdersArgs => compare_whole_and_partial::<
      OrdersArgs,
      OrdersArgsRef<'_>,
      PartialOrdersArgs,
      PartialOrdersArgsRef<'_>,
      OrdersArgsSelector,
    >(schemas, kind, body, sel, opts),
    FamilyKind::Patch => compare_whole_and_partial::<
      Patch,
      PatchRef<'_>,
      PartialPatch,
      PartialPatchRef<'_>,
      PatchSelector,
    >(schemas, kind, body, sel, opts),
    FamilyKind::Media => compare_whole_and_partial::<
      Media,
      MediaRef<'_>,
      PartialMedia,
      PartialMediaRef<'_>,
      MediaSelector,
    >(schemas, kind, body, sel, opts),
    FamilyKind::ClosedMedia => compare_whole_and_partial::<
      ClosedMedia,
      ClosedMediaRef<'_>,
      PartialClosedMedia,
      PartialClosedMediaRef<'_>,
      MediaSelector,
    >(schemas, kind, body, sel, opts),
    FamilyKind::Node => compare_whole_and_partial::<
      NodeDispatch,
      NodeDispatchRef<'_>,
      PartialNodeDispatch,
      PartialNodeDispatchRef<'_>,
      NodeSelector,
    >(schemas, kind, body, sel, opts),
  }
}

// ---------------------------------------------------------------------------
// Broken-input bounded-memory runner (used by sheer_broken test & fuzz target)
// ---------------------------------------------------------------------------

fn check_offset<T>(res: &Result<T, DecodeError>, len: usize) {
  if let Err(e) = res {
    assert!(
      e.offset() <= len,
      "error offset {} exceeds input length {len} ({e:?})",
      e.offset()
    );
  }
}

fn run_broken_shapes<'de, W, R, P, PR, S>(body: &'de [u8], sel_bytes: &[u8], cx: &Context)
where
  W: DecodeBody<'de>,
  R: DecodeBody<'de>,
  P: PartialDecodeBody<'de, S>,
  PR: PartialDecodeBody<'de, S>,
  S: ReadSelector,
{
  check_offset(&decode::<W>(body, cx), body.len());
  check_offset(&decode::<R>(body, cx), body.len());
  if let Ok((sel, _)) = selector::decode::<S>(sel_bytes, cx) {
    check_offset(&partial_decode::<P, _>(body, &sel, cx), body.len());
    check_offset(&partial_decode::<PR, _>(body, &sel, cx), body.len());
  }
}

/// Runs `swan`'s decoders on `body` for `kind` under `cx` (which carries a memory budget),
/// asserting no panic and that every error offset lies within `0..=body.len()`.
pub fn exercise_broken_body(kind: FamilyKind, body: &[u8], sel_bytes: &[u8], cx: &Context) {
  match kind {
    FamilyKind::User => {
      run_broken_shapes::<User, UserRef<'_>, PartialUser, PartialUserRef<'_>, UserSelector>(
        body, sel_bytes, cx,
      )
    }
    FamilyKind::Scalars => run_broken_shapes::<
      Scalars,
      ScalarsRef<'_>,
      PartialScalars,
      PartialScalarsRef<'_>,
      ScalarsSelector,
    >(body, sel_bytes, cx),
    FamilyKind::Sample => {
      run_broken_shapes::<Sample, SampleRef<'_>, PartialSample, PartialSampleRef<'_>, SampleSelector>(
        body, sel_bytes, cx,
      )
    }
    FamilyKind::Comment => run_broken_shapes::<
      Comment,
      CommentRef<'_>,
      PartialComment,
      PartialCommentRef<'_>,
      CommentSelector,
    >(body, sel_bytes, cx),
    FamilyKind::Thread => {
      run_broken_shapes::<Thread, ThreadRef<'_>, PartialThread, PartialThreadRef<'_>, ThreadSelector>(
        body, sel_bytes, cx,
      )
    }
    FamilyKind::PageU32 => run_broken_shapes::<
      Page<Option<u32>>,
      PageRef<'_, Option<u32>>,
      PartialPage<Option<u32>>,
      PartialPageRef<'_, Option<u32>>,
      PageSelector<()>,
    >(body, sel_bytes, cx),
    FamilyKind::PageStr => run_broken_shapes::<
      Page<Option<Utf8Bytes>>,
      PageRef<'_, Option<Utf8Bytes>>,
      PartialPage<Option<Utf8Bytes>>,
      PartialPageRef<'_, Option<Utf8Bytes>>,
      PageSelector<()>,
    >(body, sel_bytes, cx),
    FamilyKind::PageListStr => run_broken_shapes::<
      Page<Option<Vec<Option<Utf8Bytes>>>>,
      PageRef<'_, Option<Vec<Option<Utf8Bytes>>>>,
      PartialPage<Option<Vec<Option<Utf8Bytes>>>>,
      PartialPageRef<'_, Option<Vec<Option<Utf8Bytes>>>>,
      PageSelector<()>,
    >(body, sel_bytes, cx),
    FamilyKind::PageUser => run_broken_shapes::<
      Page<User>,
      PageRef<'_, User>,
      PartialPage<User>,
      PartialPageRef<'_, User>,
      PageSelector<UserSelector>,
    >(body, sel_bytes, cx),
    FamilyKind::TreeU32 => run_broken_shapes::<
      Tree<Option<u32>>,
      TreeRef<'_, Option<u32>>,
      PartialTree<Option<u32>>,
      PartialTreeRef<'_, Option<u32>>,
      TreeSelector<()>,
    >(body, sel_bytes, cx),
    FamilyKind::Event => {
      check_offset(&decode::<Event<'_, '_>>(body, cx), body.len());
    }
    FamilyKind::OrdersArgs => run_broken_shapes::<
      OrdersArgs,
      OrdersArgsRef<'_>,
      PartialOrdersArgs,
      PartialOrdersArgsRef<'_>,
      OrdersArgsSelector,
    >(body, sel_bytes, cx),
    FamilyKind::Patch => {
      run_broken_shapes::<Patch, PatchRef<'_>, PartialPatch, PartialPatchRef<'_>, PatchSelector>(
        body, sel_bytes, cx,
      )
    }
    FamilyKind::Media => {
      run_broken_shapes::<Media, MediaRef<'_>, PartialMedia, PartialMediaRef<'_>, MediaSelector>(
        body, sel_bytes, cx,
      )
    }
    FamilyKind::ClosedMedia => run_broken_shapes::<
      ClosedMedia,
      ClosedMediaRef<'_>,
      PartialClosedMedia,
      PartialClosedMediaRef<'_>,
      MediaSelector,
    >(body, sel_bytes, cx),
    FamilyKind::Node => run_broken_shapes::<
      NodeDispatch,
      NodeDispatchRef<'_>,
      PartialNodeDispatch,
      PartialNodeDispatchRef<'_>,
      NodeSelector,
    >(body, sel_bytes, cx),
  }
}

/// Runs `swan`'s selector decoder on `input` for `kind` under `cx`, checking offset bounds.
pub fn exercise_broken_selector(kind: FamilyKind, input: &[u8], cx: &Context) {
  match kind {
    FamilyKind::User => check_offset(&selector::decode::<UserSelector>(input, cx), input.len()),
    FamilyKind::Scalars => {
      check_offset(&selector::decode::<ScalarsSelector>(input, cx), input.len())
    }
    FamilyKind::Sample => check_offset(&selector::decode::<SampleSelector>(input, cx), input.len()),
    FamilyKind::Comment => {
      check_offset(&selector::decode::<CommentSelector>(input, cx), input.len())
    }
    FamilyKind::Thread => check_offset(&selector::decode::<ThreadSelector>(input, cx), input.len()),
    FamilyKind::PageU32 | FamilyKind::PageStr | FamilyKind::PageListStr => check_offset(
      &selector::decode::<PageSelector<()>>(input, cx),
      input.len(),
    ),
    FamilyKind::PageUser => check_offset(
      &selector::decode::<PageSelector<UserSelector>>(input, cx),
      input.len(),
    ),
    FamilyKind::TreeU32 => check_offset(
      &selector::decode::<TreeSelector<()>>(input, cx),
      input.len(),
    ),
    FamilyKind::Event => check_offset(&selector::decode::<EventSelector>(input, cx), input.len()),
    FamilyKind::OrdersArgs => check_offset(
      &selector::decode::<OrdersArgsSelector>(input, cx),
      input.len(),
    ),
    FamilyKind::Patch => check_offset(&selector::decode::<PatchSelector>(input, cx), input.len()),
    FamilyKind::Media | FamilyKind::ClosedMedia => {
      check_offset(&selector::decode::<MediaSelector>(input, cx), input.len())
    }
    FamilyKind::Node => check_offset(&selector::decode::<NodeSelector>(input, cx), input.len()),
  }
}

/// Encodes a `ModelMsg` with `encode_msg` (helper re-export).
pub fn model_encode_msg_simple(
  schemas: &FamilySchemas,
  sid: super::model::SchemaId,
  m: &ModelMsg,
) -> Vec<u8> {
  encode_msg(&schemas.reg, sid, m)
}
