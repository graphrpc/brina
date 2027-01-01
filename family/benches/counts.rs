//! What a read and a write of the family's messages cost, to be counted in instructions.
//!
//! `counts CASE TIMES` does one thing so many times, and CI runs it under callgrind: the count for a
//! number of times, less the count for none. `counts` without a case prints the cases.
//!
//! Two cases stand beside the family's own, to say what its form costs:
//! - `read-..-one-match` reads through a loop with one `match`, on the identifier of a record. The
//!   family asks first which field a record belongs to, and then matches the field.
//! - `write-..-plain` writes each field without asking a selector about it.

use std::{hint::black_box, mem::MaybeUninit};

use brina_family::{
  comment::{Comment, CommentSelector},
  sample::Sample,
  scalars::{Color, PartialScalars, Scalars, ScalarsSelector, Shade},
  thread::{PartialThread, Thread, ThreadSelector},
  user::{PartialUser, User, UserField, UserRef, UserSelector},
};
use brina_proto::{
  brina::{
    Body, Brina, Context, Out, Projection, Reader, SingleOf, decode, encode,
    encoding::{Fixed64, Fixed128, Fixed256, Varint},
    field::{self, Form, Head, finish_field, read_fields},
    partial_decode, selector,
    stream::{self, StreamIds},
    to_vec,
  },
  codec::Whole,
  context::{DecodeCx, SizeCx, WriteCx},
  error::{DecodeError, EncodeError},
  marker::{BytesMarker, ListMarker, NullMarker, ScalarMarker},
  selector::Place,
};
use packvec::{Bytes, Utf8Bytes};

type Id = ScalarMarker<[u8; 16], Fixed128>;
type Digest = NullMarker<ScalarMarker<[u8; 32], Fixed256>>;
type Stamp = ScalarMarker<u64, Fixed64>;
type Step = ScalarMarker<i32, Varint>;

const USER_ID: Head = Head::field::<SingleOf<u32>>(1);
const NAME: Head = Head::field::<SingleOf<Utf8Bytes>>(2);
const NICK: Head = Head::field::<SingleOf<Option<Utf8Bytes>>>(3);
const ADMIN: Head = Head::field::<SingleOf<bool>>(4);

const SMALL: Head = Head::field::<SingleOf<Option<u8>>>(1);
const SIGNED: Head = Head::field::<SingleOf<i32>>(2);
const LONG: Head = Head::field::<SingleOf<Option<i64>>>(3);
const WIDE: Head = Head::field::<SingleOf<Option<u128>>>(4);
const HALF: Head = Head::field::<SingleOf<Option<f32>>>(5);
const REAL: Head = Head::field::<SingleOf<f64>>(6);
const LETTER: Head = Head::field::<SingleOf<Option<char>>>(7);
const COLOR: Head = Head::field::<SingleOf<Color>>(8);
const SHADE: Head = Head::field::<SingleOf<Option<Shade>>>(9);
const BLOB: Head = Head::field::<BytesMarker>(10);
const ID: Head = Head::field::<Id>(11);
const DIGEST: Head = Head::field::<Digest>(12);
const STAMP: Head = Head::field::<Stamp>(16);
const STEPS: StreamIds = StreamIds::list::<Step>(17);
const SAMPLE_ID: Head = Head::field::<SingleOf<u32>>(1);
const SAMPLE_SIZES: StreamIds = StreamIds::list::<SingleOf<u32>>(3);
const SAMPLE_COUNTS: StreamIds = StreamIds::map(5);
const SAMPLE_MARKS: StreamIds = StreamIds::list::<SingleOf<u32>>(6);
const SAMPLE_ROWS: StreamIds = StreamIds::list::<SingleOf<Vec<u32>>>(7);
const SAMPLE_ON: Head = Head::field::<SingleOf<bool>>(8);

/// The identifier of a record, where the loop takes it for the field. No field of the bodies here is
/// a container, so none of them asks for its place.
#[derive(Clone, Copy)]
struct Identifier(u32);

impl From<Identifier> for u32 {
  fn from(_: Identifier) -> Self {
    0
  }
}

impl Place for Identifier {
  const PLACES: u32 = 1;
}

fn user_one_match(body: &[u8], context: &Context) -> Result<User, DecodeError> {
  const ID_VALUE: u32 = USER_ID.identifier();
  const NAME_VALUE: u32 = NAME.identifier();
  const NICK_VALUE: u32 = NICK.identifier();
  const ADMIN_VALUE: u32 = ADMIN.identifier();
  let r = &mut Reader::new(body);
  let cx = &mut DecodeCx::<Brina>::new(context);
  let at = r.offset();
  let (mut id, mut name, mut nick, mut admin) = (None, None, None, None);
  let every = |key: brina_proto::brina::Key| Some((Identifier(key.identifier()), Form::Value));
  read_fields::<1, _, _>(r, cx, every, |field, record| match field.0 {
    ID_VALUE => record.value::<SingleOf<u32>, _>(&mut id),
    NAME_VALUE => record.value::<SingleOf<Utf8Bytes>, _>(&mut name),
    NICK_VALUE => record.value::<SingleOf<Option<Utf8Bytes>>, _>(&mut nick),
    ADMIN_VALUE => record.value::<SingleOf<bool>, _>(&mut admin),
    _ => unreachable!("the body has no other record"),
  })?;
  Ok(User {
    id: finish_field::<SingleOf<u32>, _, _>(id, "User.id", at, cx)?,
    name: finish_field::<SingleOf<Utf8Bytes>, _, _>(name, "User.name", at, cx)?,
    nick: finish_field::<SingleOf<Option<Utf8Bytes>>, _, _>(nick, "User.nick", at, cx)?,
    admin: finish_field::<SingleOf<bool>, _, _>(admin, "User.admin", at, cx)?,
  })
}

/// `steps` is a container, and the body here has none.
fn scalars_one_match(body: &[u8], context: &Context) -> Result<Scalars, DecodeError> {
  const SMALL_VALUE: u32 = SMALL.identifier();
  const SIGNED_VALUE: u32 = SIGNED.identifier();
  const LONG_VALUE: u32 = LONG.identifier();
  const WIDE_VALUE: u32 = WIDE.identifier();
  const HALF_VALUE: u32 = HALF.identifier();
  const REAL_VALUE: u32 = REAL.identifier();
  const LETTER_VALUE: u32 = LETTER.identifier();
  const COLOR_VALUE: u32 = COLOR.identifier();
  const SHADE_VALUE: u32 = SHADE.identifier();
  const BLOB_VALUE: u32 = BLOB.identifier();
  const ID_VALUE: u32 = ID.identifier();
  const DIGEST_VALUE: u32 = DIGEST.identifier();
  const STAMP_VALUE: u32 = STAMP.identifier();
  let r = &mut Reader::new(body);
  let cx = &mut DecodeCx::<Brina>::new(context);
  let at = r.offset();
  let (mut small, mut signed, mut long, mut wide, mut half) = (None, None, None, None, None);
  let (mut real, mut letter, mut color, mut shade, mut blob) = (None, None, None, None, None);
  let (mut id, mut digest, mut stamp) = (None, None, None);
  let every = |key: brina_proto::brina::Key| Some((Identifier(key.identifier()), Form::Value));
  read_fields::<1, _, _>(r, cx, every, |field, record| match field.0 {
    SMALL_VALUE => record.value::<SingleOf<Option<u8>>, _>(&mut small),
    SIGNED_VALUE => record.value::<SingleOf<i32>, _>(&mut signed),
    LONG_VALUE => record.value::<SingleOf<Option<i64>>, _>(&mut long),
    WIDE_VALUE => record.value::<SingleOf<Option<u128>>, _>(&mut wide),
    HALF_VALUE => record.value::<SingleOf<Option<f32>>, _>(&mut half),
    REAL_VALUE => record.value::<SingleOf<f64>, _>(&mut real),
    LETTER_VALUE => record.value::<SingleOf<Option<char>>, _>(&mut letter),
    COLOR_VALUE => record.value::<SingleOf<Color>, _>(&mut color),
    SHADE_VALUE => record.value::<SingleOf<Option<Shade>>, _>(&mut shade),
    BLOB_VALUE => record.value::<BytesMarker, _>(&mut blob),
    ID_VALUE => record.value::<Id, _>(&mut id),
    DIGEST_VALUE => record.value::<Digest, _>(&mut digest),
    STAMP_VALUE => record.value::<Stamp, _>(&mut stamp),
    _ => unreachable!("the body has no other record"),
  })?;
  Ok(Scalars {
    small: finish_field::<SingleOf<Option<u8>>, _, _>(small, "Scalars.small", at, cx)?,
    signed: finish_field::<SingleOf<i32>, _, _>(signed, "Scalars.signed", at, cx)?,
    long: finish_field::<SingleOf<Option<i64>>, _, _>(long, "Scalars.long", at, cx)?,
    wide: finish_field::<SingleOf<Option<u128>>, _, _>(wide, "Scalars.wide", at, cx)?,
    half: finish_field::<SingleOf<Option<f32>>, _, _>(half, "Scalars.half", at, cx)?,
    real: finish_field::<SingleOf<f64>, _, _>(real, "Scalars.real", at, cx)?,
    letter: finish_field::<SingleOf<Option<char>>, _, _>(letter, "Scalars.letter", at, cx)?,
    color: finish_field::<SingleOf<Color>, _, _>(color, "Scalars.color", at, cx)?,
    shade: finish_field::<SingleOf<Option<Shade>>, _, _>(shade, "Scalars.shade", at, cx)?,
    blob: finish_field::<BytesMarker, _, _>(blob, "Scalars.blob", at, cx)?,
    id: finish_field::<Id, _, _>(id, "Scalars.id", at, cx)?,
    digest: finish_field::<Digest, _, _>(digest, "Scalars.digest", at, cx)?,
    stamp: finish_field::<Stamp, _, _>(stamp, "Scalars.stamp", at, cx)?,
    steps: None,
  })
}

struct PlainUser<'a>(&'a User);

impl Body for PlainUser<'_> {
  fn body_len(&self, cx: &mut SizeCx<'_, Brina>) -> usize {
    let user = self.0;
    field::len::<SingleOf<u32>, _, _>(&USER_ID, Some(&user.id), &Whole, cx)
      + field::len::<SingleOf<Utf8Bytes>, _, _>(&NAME, Some(&user.name), &Whole, cx)
      + field::len::<SingleOf<Option<Utf8Bytes>>, _, _>(&NICK, Some(&user.nick), &Whole, cx)
      + field::len::<SingleOf<bool>, _, _>(&ADMIN, Some(&user.admin), &Whole, cx)
  }

  fn encode_body(&self, out: &mut Out<'_>, cx: &mut WriteCx<'_, Brina>) -> Result<(), EncodeError> {
    let user = self.0;
    field::put::<SingleOf<u32>, _, _>(&USER_ID, Some(&user.id), &Whole, out, cx)?;
    field::put::<SingleOf<Utf8Bytes>, _, _>(&NAME, Some(&user.name), &Whole, out, cx)?;
    field::put::<SingleOf<Option<Utf8Bytes>>, _, _>(&NICK, Some(&user.nick), &Whole, out, cx)?;
    field::put::<SingleOf<bool>, _, _>(&ADMIN, Some(&user.admin), &Whole, out, cx)
  }
}

struct PlainScalars<'a>(&'a Scalars);

impl Body for PlainScalars<'_> {
  fn body_len(&self, cx: &mut SizeCx<'_, Brina>) -> usize {
    let s = self.0;
    let mut len = field::len::<SingleOf<Option<u8>>, _, _>(&SMALL, Some(&s.small), &Whole, cx);
    len += field::len::<SingleOf<i32>, _, _>(&SIGNED, Some(&s.signed), &Whole, cx);
    len += field::len::<SingleOf<Option<i64>>, _, _>(&LONG, Some(&s.long), &Whole, cx);
    len += field::len::<SingleOf<Option<u128>>, _, _>(&WIDE, Some(&s.wide), &Whole, cx);
    len += field::len::<SingleOf<Option<f32>>, _, _>(&HALF, Some(&s.half), &Whole, cx);
    len += field::len::<SingleOf<f64>, _, _>(&REAL, Some(&s.real), &Whole, cx);
    len += field::len::<SingleOf<Option<char>>, _, _>(&LETTER, Some(&s.letter), &Whole, cx);
    len += field::len::<SingleOf<Color>, _, _>(&COLOR, Some(&s.color), &Whole, cx);
    len += field::len::<SingleOf<Option<Shade>>, _, _>(&SHADE, Some(&s.shade), &Whole, cx);
    len += field::len::<BytesMarker, _, _>(&BLOB, Some(&s.blob), &Whole, cx);
    len += field::len::<Id, _, _>(&ID, Some(&s.id), &Whole, cx);
    len += field::len::<Digest, _, _>(&DIGEST, Some(&s.digest), &Whole, cx);
    len += field::len::<Stamp, _, _>(&STAMP, Some(&s.stamp), &Whole, cx);
    len + field::len::<ListMarker<Step>, _, _>(STEPS.packed(), s.steps.as_ref(), &Whole, cx)
  }

  fn encode_body(&self, out: &mut Out<'_>, cx: &mut WriteCx<'_, Brina>) -> Result<(), EncodeError> {
    let s = self.0;
    field::put::<SingleOf<Option<u8>>, _, _>(&SMALL, Some(&s.small), &Whole, out, cx)?;
    field::put::<SingleOf<i32>, _, _>(&SIGNED, Some(&s.signed), &Whole, out, cx)?;
    field::put::<SingleOf<Option<i64>>, _, _>(&LONG, Some(&s.long), &Whole, out, cx)?;
    field::put::<SingleOf<Option<u128>>, _, _>(&WIDE, Some(&s.wide), &Whole, out, cx)?;
    field::put::<SingleOf<Option<f32>>, _, _>(&HALF, Some(&s.half), &Whole, out, cx)?;
    field::put::<SingleOf<f64>, _, _>(&REAL, Some(&s.real), &Whole, out, cx)?;
    field::put::<SingleOf<Option<char>>, _, _>(&LETTER, Some(&s.letter), &Whole, out, cx)?;
    field::put::<SingleOf<Color>, _, _>(&COLOR, Some(&s.color), &Whole, out, cx)?;
    field::put::<SingleOf<Option<Shade>>, _, _>(&SHADE, Some(&s.shade), &Whole, out, cx)?;
    field::put::<BytesMarker, _, _>(&BLOB, Some(&s.blob), &Whole, out, cx)?;
    field::put::<Id, _, _>(&ID, Some(&s.id), &Whole, out, cx)?;
    field::put::<Digest, _, _>(&DIGEST, Some(&s.digest), &Whole, out, cx)?;
    field::put::<Stamp, _, _>(&STAMP, Some(&s.stamp), &Whole, out, cx)?;
    field::put::<ListMarker<Step>, _, _>(STEPS.packed(), s.steps.as_ref(), &Whole, out, cx)
  }
}

struct StreamedSampleSizes<'a>(&'a Sample);

impl Body for StreamedSampleSizes<'_> {
  fn body_len(&self, cx: &mut SizeCx<'_, Brina>) -> usize {
    let s = self.0;
    field::len::<SingleOf<u32>, _, _>(&SAMPLE_ID, Some(&s.id), &Whole, cx)
      + stream::list_len::<SingleOf<u32>, _, _, _>(&SAMPLE_SIZES, &s.sizes, &Whole, cx)
      + field::len::<SingleOf<std::collections::BTreeMap<Utf8Bytes, Option<u32>>>, _, _>(
        SAMPLE_COUNTS.packed(),
        Some(&s.counts),
        &Whole,
        cx,
      )
      + field::len::<SingleOf<std::collections::BTreeSet<u32>>, _, _>(
        SAMPLE_MARKS.packed(),
        Some(&s.marks),
        &Whole,
        cx,
      )
      + field::len::<SingleOf<Vec<Vec<u32>>>, _, _>(SAMPLE_ROWS.packed(), Some(&s.rows), &Whole, cx)
      + field::len::<SingleOf<bool>, _, _>(&SAMPLE_ON, Some(&s.on), &Whole, cx)
  }

  fn encode_body(&self, out: &mut Out<'_>, cx: &mut WriteCx<'_, Brina>) -> Result<(), EncodeError> {
    let s = self.0;
    field::put::<SingleOf<u32>, _, _>(&SAMPLE_ID, Some(&s.id), &Whole, out, cx)?;
    stream::write_list::<SingleOf<u32>, _, _, _>(&SAMPLE_SIZES, &s.sizes, &Whole, out, cx)?;
    field::put::<SingleOf<std::collections::BTreeMap<Utf8Bytes, Option<u32>>>, _, _>(
      SAMPLE_COUNTS.packed(),
      Some(&s.counts),
      &Whole,
      out,
      cx,
    )?;
    field::put::<SingleOf<std::collections::BTreeSet<u32>>, _, _>(
      SAMPLE_MARKS.packed(),
      Some(&s.marks),
      &Whole,
      out,
      cx,
    )?;
    field::put::<SingleOf<Vec<Vec<u32>>>, _, _>(
      SAMPLE_ROWS.packed(),
      Some(&s.rows),
      &Whole,
      out,
      cx,
    )?;
    field::put::<SingleOf<bool>, _, _>(&SAMPLE_ON, Some(&s.on), &Whole, out, cx)
  }
}

fn sample_with_sizes(sizes: Vec<u32>) -> Sample {
  Sample {
    id: 1,
    name: None,
    sizes,
    notes: None,
    counts: Default::default(),
    marks: Default::default(),
    rows: vec![],
    on: true,
  }
}

fn user() -> User {
  User {
    id: 300,
    name: "Ada".into(),
    nick: Some("countess".into()),
    admin: true,
  }
}

/// Every field but `steps`.
fn scalars() -> Scalars {
  Scalars {
    small: Some(7),
    signed: -5,
    long: Some(i64::MIN),
    wide: Some(1),
    half: Some(1.5),
    real: 1.5,
    letter: Some('A'),
    color: Color::Blue,
    shade: Some(Shade::Unknown(-2)),
    blob: Bytes::copy_from_slice(&[0xde, 0xad]),
    id: [1; 16],
    digest: Some([2; 32]),
    stamp: 1000,
    steps: None,
  }
}

fn thread() -> Thread {
  Thread {
    id: 1,
    owner: user(),
    users: vec![user(), user()],
    comments: vec![],
    by_name: [("ada".into(), user())].into(),
    maybe: Some(vec![Some(user()), None]),
    by_nick: None,
  }
}

fn comment() -> Comment {
  let leaf = Comment {
    id: 3,
    text: "quoted".into(),
    marks: vec![1, 2],
    replies: vec![],
    quoted: None,
  };
  let reply = Comment {
    id: 2,
    text: "reply".into(),
    marks: vec![3, 4, 5],
    replies: vec![leaf.clone()],
    quoted: Some(Box::new(leaf.clone())),
  };
  Comment {
    id: 1,
    text: "root".into(),
    marks: vec![10, 20, 30],
    replies: vec![reply.clone(), leaf],
    quoted: Some(Box::new(reply)),
  }
}

/// Does `what` `times` times.
fn times<T>(times: u32, mut what: impl FnMut() -> T) {
  for _ in 0..times {
    black_box(what());
  }
}

const CASES: [&str; 34] = [
  "read-user",
  "read-user-one-match",
  "read-user-walk",
  "read-user-ref",
  "read-user-ref-walk",
  "read-twelve",
  "read-twelve-walk",
  "read-twelve-ref",
  "read-twelve-ref-walk",
  "read-derived-user",
  "read-scalars",
  "read-scalars-one-match",
  "read-thread",
  "read-vec-packed",
  "read-vec-streamed",
  "read-derived-ten",
  "read-ten-one-match",
  "read-derived-ten-ref",
  "read-derived-twentyfour",
  "read-twentyfour-one-match",
  "read-derived-twentyfour-ref",
  "part-user",
  "part-scalars",
  "part-thread",
  "write-user",
  "write-user-plain",
  "write-scalars",
  "write-scalars-plain",
  "write-thread",
  "write-thread-all",
  "write-thread-part",
  "write-comment",
  "write-comment-all",
  "write-comment-part",
];

fn user_walk(body: &[u8], context: &Context) -> Result<User, DecodeError> {
  let (mut id, mut name, mut nick, mut admin) = (None, None, None, None);
  let mut decoder = User::decoder(body, context);
  while let Some(field) = decoder.next()? {
    match field {
      UserField::Id(h) => h.decode_into(&mut id)?,
      UserField::Name(h) => h.decode_into(&mut name)?,
      UserField::Nick(h) => h.decode_into(&mut nick)?,
      UserField::Admin(h) => h.decode_into(&mut admin)?,
    }
  }
  Ok(User {
    id: id.expect("id"),
    name: name.expect("name"),
    nick: nick.unwrap_or(None),
    admin: admin.expect("admin"),
  })
}

fn user_ref_walk<'de>(
  body: &'de [u8],
  context: &Context,
) -> Result<(u32, &'de str, Option<&'de str>, bool), DecodeError> {
  let (mut id, mut name, mut nick, mut admin) = (None, None, None, None);
  let mut decoder = User::decoder(body, context);
  while let Some(field) = decoder.next()? {
    match field {
      UserField::Id(h) => h.decode_into::<u32>(&mut id)?,
      UserField::Name(h) => h.decode_into::<&'de str>(&mut name)?,
      UserField::Nick(h) => h.decode_into::<Option<&'de str>>(&mut nick)?,
      UserField::Admin(h) => h.decode_into::<bool>(&mut admin)?,
    }
  }
  Ok((
    id.expect("id"),
    name.expect("name"),
    nick.unwrap_or(None),
    admin.expect("admin"),
  ))
}

#[allow(
  clippy::redundant_closure,
  reason = "`|key| field_of(key)` is inlined into its loop, and `field_of` is not"
)]
mod walk_twelve {
  use brina_proto::{
    alloc::Global,
    brina::{
      Body, Brina, Context, DecodeBody, Key, Out, Reader, SingleOf,
      field::{
        self, Form, Head, cursor::Cursor, finish_field, finish_field_ref, null_element, read_fields,
      },
      field_decoder::Value,
    },
    codec::Whole,
    context::{DecodeCx, SizeCx, WriteCx},
    error::{DecodeError, EncodeError},
    selector::Place,
    shape::ascending,
  };
  use packvec::Utf8Bytes;

  #[derive(Debug, Clone, PartialEq)]
  pub struct Twelve {
    pub f01: u32,
    pub f02: bool,
    pub f03: i64,
    pub f04: Utf8Bytes,
    pub f05: Option<u32>,
    pub f06: u32,
    pub f07: bool,
    pub f08: i64,
    pub f09: Utf8Bytes,
    pub f10: Option<u32>,
    pub f11: u32,
    pub f12: Utf8Bytes,
  }

  #[derive(Debug, Clone, Copy, PartialEq)]
  pub struct TwelveRef<'a> {
    pub f01: u32,
    pub f02: bool,
    pub f03: i64,
    pub f04: &'a str,
    pub f05: Option<u32>,
    pub f06: u32,
    pub f07: bool,
    pub f08: i64,
    pub f09: &'a str,
    pub f10: Option<u32>,
    pub f11: u32,
    pub f12: &'a str,
  }

  #[derive(Clone, Copy)]
  enum TwelveIndex {
    F01 = 0,
    F02 = 1,
    F03 = 2,
    F04 = 3,
    F05 = 4,
    F06 = 5,
    F07 = 6,
    F08 = 7,
    F09 = 8,
    F10 = 9,
    F11 = 10,
    F12 = 11,
  }

  impl TwelveIndex {
    #[inline]
    const fn at(place: u32) -> Option<Self> {
      match place {
        0 => Some(Self::F01),
        1 => Some(Self::F02),
        2 => Some(Self::F03),
        3 => Some(Self::F04),
        4 => Some(Self::F05),
        5 => Some(Self::F06),
        6 => Some(Self::F07),
        7 => Some(Self::F08),
        8 => Some(Self::F09),
        9 => Some(Self::F10),
        10 => Some(Self::F11),
        11 => Some(Self::F12),
        _ => None,
      }
    }
  }

  impl From<TwelveIndex> for u32 {
    #[inline]
    fn from(field: TwelveIndex) -> Self {
      field as u32
    }
  }

  impl Place for TwelveIndex {
    const PLACES: u32 = 12;
  }

  const TAGS: &[u32] = ascending(&[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12]);
  const H01: Head = Head::field::<SingleOf<u32>>(1);
  const H02: Head = Head::field::<SingleOf<bool>>(2);
  const H03: Head = Head::field::<SingleOf<i64>>(3);
  const H04: Head = Head::field::<SingleOf<Utf8Bytes>>(4);
  const H05: Head = Head::field::<SingleOf<Option<u32>>>(5);
  const H06: Head = Head::field::<SingleOf<u32>>(6);
  const H07: Head = Head::field::<SingleOf<bool>>(7);
  const H08: Head = Head::field::<SingleOf<i64>>(8);
  const H09: Head = Head::field::<SingleOf<Utf8Bytes>>(9);
  const H10: Head = Head::field::<SingleOf<Option<u32>>>(10);
  const H11: Head = Head::field::<SingleOf<u32>>(11);
  const H12: Head = Head::field::<SingleOf<Utf8Bytes>>(12);

  #[inline(always)]
  fn field_of(key: Key) -> Option<(TwelveIndex, Form)> {
    const V01: u32 = H01.identifier();
    const V02: u32 = H02.identifier();
    const V03: u32 = H03.identifier();
    const V04: u32 = H04.identifier();
    const V05: u32 = H05.identifier();
    const V06: u32 = H06.identifier();
    const V07: u32 = H07.identifier();
    const V08: u32 = H08.identifier();
    const V09: u32 = H09.identifier();
    const V10: u32 = H10.identifier();
    const V11: u32 = H11.identifier();
    const V12: u32 = H12.identifier();
    match key.identifier() {
      V01 => Some((TwelveIndex::F01, Form::Value)),
      V02 => Some((TwelveIndex::F02, Form::Value)),
      V03 => Some((TwelveIndex::F03, Form::Value)),
      V04 => Some((TwelveIndex::F04, Form::Value)),
      V05 => Some((TwelveIndex::F05, Form::Value)),
      V06 => Some((TwelveIndex::F06, Form::Value)),
      V07 => Some((TwelveIndex::F07, Form::Value)),
      V08 => Some((TwelveIndex::F08, Form::Value)),
      V09 => Some((TwelveIndex::F09, Form::Value)),
      V10 => Some((TwelveIndex::F10, Form::Value)),
      V11 => Some((TwelveIndex::F11, Form::Value)),
      V12 => Some((TwelveIndex::F12, Form::Value)),
      _ => null_element(key, TAGS, TwelveIndex::at),
    }
  }

  impl Body for Twelve {
    fn body_len(&self, cx: &mut SizeCx<'_, Brina>) -> usize {
      field::len::<SingleOf<u32>, _, _>(&H01, Some(&self.f01), &Whole, cx)
        + field::len::<SingleOf<bool>, _, _>(&H02, Some(&self.f02), &Whole, cx)
        + field::len::<SingleOf<i64>, _, _>(&H03, Some(&self.f03), &Whole, cx)
        + field::len::<SingleOf<Utf8Bytes>, _, _>(&H04, Some(&self.f04), &Whole, cx)
        + field::len::<SingleOf<Option<u32>>, _, _>(&H05, Some(&self.f05), &Whole, cx)
        + field::len::<SingleOf<u32>, _, _>(&H06, Some(&self.f06), &Whole, cx)
        + field::len::<SingleOf<bool>, _, _>(&H07, Some(&self.f07), &Whole, cx)
        + field::len::<SingleOf<i64>, _, _>(&H08, Some(&self.f08), &Whole, cx)
        + field::len::<SingleOf<Utf8Bytes>, _, _>(&H09, Some(&self.f09), &Whole, cx)
        + field::len::<SingleOf<Option<u32>>, _, _>(&H10, Some(&self.f10), &Whole, cx)
        + field::len::<SingleOf<u32>, _, _>(&H11, Some(&self.f11), &Whole, cx)
        + field::len::<SingleOf<Utf8Bytes>, _, _>(&H12, Some(&self.f12), &Whole, cx)
    }

    fn encode_body(
      &self,
      out: &mut Out<'_>,
      cx: &mut WriteCx<'_, Brina>,
    ) -> Result<(), EncodeError> {
      field::put::<SingleOf<u32>, _, _>(&H01, Some(&self.f01), &Whole, out, cx)?;
      field::put::<SingleOf<bool>, _, _>(&H02, Some(&self.f02), &Whole, out, cx)?;
      field::put::<SingleOf<i64>, _, _>(&H03, Some(&self.f03), &Whole, out, cx)?;
      field::put::<SingleOf<Utf8Bytes>, _, _>(&H04, Some(&self.f04), &Whole, out, cx)?;
      field::put::<SingleOf<Option<u32>>, _, _>(&H05, Some(&self.f05), &Whole, out, cx)?;
      field::put::<SingleOf<u32>, _, _>(&H06, Some(&self.f06), &Whole, out, cx)?;
      field::put::<SingleOf<bool>, _, _>(&H07, Some(&self.f07), &Whole, out, cx)?;
      field::put::<SingleOf<i64>, _, _>(&H08, Some(&self.f08), &Whole, out, cx)?;
      field::put::<SingleOf<Utf8Bytes>, _, _>(&H09, Some(&self.f09), &Whole, out, cx)?;
      field::put::<SingleOf<Option<u32>>, _, _>(&H10, Some(&self.f10), &Whole, out, cx)?;
      field::put::<SingleOf<u32>, _, _>(&H11, Some(&self.f11), &Whole, out, cx)?;
      field::put::<SingleOf<Utf8Bytes>, _, _>(&H12, Some(&self.f12), &Whole, out, cx)
    }
  }

  impl<'de> DecodeBody<'de> for Twelve {
    fn decode_body(r: &mut Reader<'de>, cx: &mut DecodeCx<'_, Brina>) -> Result<Self, DecodeError> {
      let at = r.offset();
      let (mut f01, mut f02, mut f03, mut f04) = (None, None, None, None);
      let (mut f05, mut f06, mut f07, mut f08) = (None, None, None, None);
      let (mut f09, mut f10, mut f11, mut f12) = (None, None, None, None);
      read_fields::<1, _, _>(
        r,
        cx,
        |key| field_of(key),
        |field, record| match field {
          TwelveIndex::F01 => record.value::<SingleOf<u32>, _>(&mut f01),
          TwelveIndex::F02 => record.value::<SingleOf<bool>, _>(&mut f02),
          TwelveIndex::F03 => record.value::<SingleOf<i64>, _>(&mut f03),
          TwelveIndex::F04 => record.value::<SingleOf<Utf8Bytes>, _>(&mut f04),
          TwelveIndex::F05 => record.value::<SingleOf<Option<u32>>, _>(&mut f05),
          TwelveIndex::F06 => record.value::<SingleOf<u32>, _>(&mut f06),
          TwelveIndex::F07 => record.value::<SingleOf<bool>, _>(&mut f07),
          TwelveIndex::F08 => record.value::<SingleOf<i64>, _>(&mut f08),
          TwelveIndex::F09 => record.value::<SingleOf<Utf8Bytes>, _>(&mut f09),
          TwelveIndex::F10 => record.value::<SingleOf<Option<u32>>, _>(&mut f10),
          TwelveIndex::F11 => record.value::<SingleOf<u32>, _>(&mut f11),
          TwelveIndex::F12 => record.value::<SingleOf<Utf8Bytes>, _>(&mut f12),
        },
      )?;
      Ok(Self {
        f01: finish_field::<SingleOf<u32>, _, _>(f01, "Twelve.f01", at, cx)?,
        f02: finish_field::<SingleOf<bool>, _, _>(f02, "Twelve.f02", at, cx)?,
        f03: finish_field::<SingleOf<i64>, _, _>(f03, "Twelve.f03", at, cx)?,
        f04: finish_field::<SingleOf<Utf8Bytes>, _, _>(f04, "Twelve.f04", at, cx)?,
        f05: finish_field::<SingleOf<Option<u32>>, _, _>(f05, "Twelve.f05", at, cx)?,
        f06: finish_field::<SingleOf<u32>, _, _>(f06, "Twelve.f06", at, cx)?,
        f07: finish_field::<SingleOf<bool>, _, _>(f07, "Twelve.f07", at, cx)?,
        f08: finish_field::<SingleOf<i64>, _, _>(f08, "Twelve.f08", at, cx)?,
        f09: finish_field::<SingleOf<Utf8Bytes>, _, _>(f09, "Twelve.f09", at, cx)?,
        f10: finish_field::<SingleOf<Option<u32>>, _, _>(f10, "Twelve.f10", at, cx)?,
        f11: finish_field::<SingleOf<u32>, _, _>(f11, "Twelve.f11", at, cx)?,
        f12: finish_field::<SingleOf<Utf8Bytes>, _, _>(f12, "Twelve.f12", at, cx)?,
      })
    }
  }

  impl<'de> DecodeBody<'de> for TwelveRef<'de> {
    const SINGLE_BODY: bool = true;

    fn decode_body(r: &mut Reader<'de>, cx: &mut DecodeCx<'_, Brina>) -> Result<Self, DecodeError> {
      let at = r.offset();
      let (mut f01, mut f02, mut f03, mut f04) = (None, None, None, None);
      let (mut f05, mut f06, mut f07, mut f08) = (None, None, None, None);
      let (mut f09, mut f10, mut f11, mut f12) = (None, None, None, None);
      read_fields::<1, _, _>(
        r,
        cx,
        |key| field_of(key),
        |field, record| match field {
          TwelveIndex::F01 => record.value_ref::<u32>(&mut f01),
          TwelveIndex::F02 => record.value_ref::<bool>(&mut f02),
          TwelveIndex::F03 => record.value_ref::<i64>(&mut f03),
          TwelveIndex::F04 => record.value_ref::<Utf8Bytes>(&mut f04),
          TwelveIndex::F05 => record.value_ref::<Option<u32>>(&mut f05),
          TwelveIndex::F06 => record.value_ref::<u32>(&mut f06),
          TwelveIndex::F07 => record.value_ref::<bool>(&mut f07),
          TwelveIndex::F08 => record.value_ref::<i64>(&mut f08),
          TwelveIndex::F09 => record.value_ref::<Utf8Bytes>(&mut f09),
          TwelveIndex::F10 => record.value_ref::<Option<u32>>(&mut f10),
          TwelveIndex::F11 => record.value_ref::<u32>(&mut f11),
          TwelveIndex::F12 => record.value_ref::<Utf8Bytes>(&mut f12),
        },
      )?;
      Ok(Self {
        f01: finish_field_ref::<u32, _>(f01, "Twelve.f01", at, cx)?,
        f02: finish_field_ref::<bool, _>(f02, "Twelve.f02", at, cx)?,
        f03: finish_field_ref::<i64, _>(f03, "Twelve.f03", at, cx)?,
        f04: finish_field_ref::<Utf8Bytes, _>(f04, "Twelve.f04", at, cx)?,
        f05: finish_field_ref::<Option<u32>, _>(f05, "Twelve.f05", at, cx)?,
        f06: finish_field_ref::<u32, _>(f06, "Twelve.f06", at, cx)?,
        f07: finish_field_ref::<bool, _>(f07, "Twelve.f07", at, cx)?,
        f08: finish_field_ref::<i64, _>(f08, "Twelve.f08", at, cx)?,
        f09: finish_field_ref::<Utf8Bytes, _>(f09, "Twelve.f09", at, cx)?,
        f10: finish_field_ref::<Option<u32>, _>(f10, "Twelve.f10", at, cx)?,
        f11: finish_field_ref::<u32, _>(f11, "Twelve.f11", at, cx)?,
        f12: finish_field_ref::<Utf8Bytes, _>(f12, "Twelve.f12", at, cx)?,
      })
    }
  }

  type WholeVal<'f, 'de, 'c, M> = Value<'f, 'de, 'c, TwelveIndex, 1, Global, M>;

  enum TwelveField<'f, 'de, 'c> {
    F01(WholeVal<'f, 'de, 'c, SingleOf<u32>>),
    F02(WholeVal<'f, 'de, 'c, SingleOf<bool>>),
    F03(WholeVal<'f, 'de, 'c, SingleOf<i64>>),
    F04(WholeVal<'f, 'de, 'c, SingleOf<Utf8Bytes>>),
    F05(WholeVal<'f, 'de, 'c, SingleOf<Option<u32>>>),
    F06(WholeVal<'f, 'de, 'c, SingleOf<u32>>),
    F07(WholeVal<'f, 'de, 'c, SingleOf<bool>>),
    F08(WholeVal<'f, 'de, 'c, SingleOf<i64>>),
    F09(WholeVal<'f, 'de, 'c, SingleOf<Utf8Bytes>>),
    F10(WholeVal<'f, 'de, 'c, SingleOf<Option<u32>>>),
    F11(WholeVal<'f, 'de, 'c, SingleOf<u32>>),
    F12(WholeVal<'f, 'de, 'c, SingleOf<Utf8Bytes>>),
  }

  struct TwelveDecoder<'de, 'c> {
    cursor: Cursor<'de, 'c, TwelveIndex, 1, Global>,
  }

  impl<'de, 'c> TwelveDecoder<'de, 'c> {
    fn new(input: &'de [u8], context: &'c Context) -> Self {
      Self {
        cursor: Cursor::new_in(input, context, Global),
      }
    }

    #[inline]
    fn next(&mut self) -> Result<Option<TwelveField<'_, 'de, 'c>>, DecodeError> {
      let Some(field) = self.cursor.next(|key| field_of(key), |_| true)? else {
        return Ok(None);
      };
      Ok(Some(match field {
        TwelveIndex::F01 => TwelveField::F01(self.cursor.value()),
        TwelveIndex::F02 => TwelveField::F02(self.cursor.value()),
        TwelveIndex::F03 => TwelveField::F03(self.cursor.value()),
        TwelveIndex::F04 => TwelveField::F04(self.cursor.value()),
        TwelveIndex::F05 => TwelveField::F05(self.cursor.value()),
        TwelveIndex::F06 => TwelveField::F06(self.cursor.value()),
        TwelveIndex::F07 => TwelveField::F07(self.cursor.value()),
        TwelveIndex::F08 => TwelveField::F08(self.cursor.value()),
        TwelveIndex::F09 => TwelveField::F09(self.cursor.value()),
        TwelveIndex::F10 => TwelveField::F10(self.cursor.value()),
        TwelveIndex::F11 => TwelveField::F11(self.cursor.value()),
        TwelveIndex::F12 => TwelveField::F12(self.cursor.value()),
      }))
    }
  }

  pub fn sample() -> Twelve {
    Twelve {
      f01: 1,
      f02: true,
      f03: -3,
      f04: "four".into(),
      f05: Some(5),
      f06: 6,
      f07: false,
      f08: -8,
      f09: "nine".into(),
      f10: Some(10),
      f11: 11,
      f12: "twelve".into(),
    }
  }

  pub fn walk(body: &[u8], context: &Context) -> Result<Twelve, DecodeError> {
    let (mut f01, mut f02, mut f03, mut f04) = (None, None, None, None);
    let (mut f05, mut f06, mut f07, mut f08) = (None, None, None, None);
    let (mut f09, mut f10, mut f11, mut f12) = (None, None, None, None);
    let mut decoder = TwelveDecoder::new(body, context);
    while let Some(field) = decoder.next()? {
      match field {
        TwelveField::F01(h) => h.decode_into(&mut f01)?,
        TwelveField::F02(h) => h.decode_into(&mut f02)?,
        TwelveField::F03(h) => h.decode_into(&mut f03)?,
        TwelveField::F04(h) => h.decode_into(&mut f04)?,
        TwelveField::F05(h) => h.decode_into(&mut f05)?,
        TwelveField::F06(h) => h.decode_into(&mut f06)?,
        TwelveField::F07(h) => h.decode_into(&mut f07)?,
        TwelveField::F08(h) => h.decode_into(&mut f08)?,
        TwelveField::F09(h) => h.decode_into(&mut f09)?,
        TwelveField::F10(h) => h.decode_into(&mut f10)?,
        TwelveField::F11(h) => h.decode_into(&mut f11)?,
        TwelveField::F12(h) => h.decode_into(&mut f12)?,
      }
    }
    Ok(Twelve {
      f01: f01.expect("f01"),
      f02: f02.expect("f02"),
      f03: f03.expect("f03"),
      f04: f04.expect("f04"),
      f05: f05.unwrap_or(None),
      f06: f06.expect("f06"),
      f07: f07.expect("f07"),
      f08: f08.expect("f08"),
      f09: f09.expect("f09"),
      f10: f10.unwrap_or(None),
      f11: f11.expect("f11"),
      f12: f12.expect("f12"),
    })
  }

  pub fn ref_walk<'de>(body: &'de [u8], context: &Context) -> Result<TwelveRef<'de>, DecodeError> {
    let (mut f01, mut f02, mut f03, mut f04) = (None, None, None, None);
    let (mut f05, mut f06, mut f07, mut f08) = (None, None, None, None);
    let (mut f09, mut f10, mut f11, mut f12) = (None, None, None, None);
    let mut decoder = TwelveDecoder::new(body, context);
    while let Some(field) = decoder.next()? {
      match field {
        TwelveField::F01(h) => h.decode_into::<u32>(&mut f01)?,
        TwelveField::F02(h) => h.decode_into::<bool>(&mut f02)?,
        TwelveField::F03(h) => h.decode_into::<i64>(&mut f03)?,
        TwelveField::F04(h) => h.decode_into::<&'de str>(&mut f04)?,
        TwelveField::F05(h) => h.decode_into::<Option<u32>>(&mut f05)?,
        TwelveField::F06(h) => h.decode_into::<u32>(&mut f06)?,
        TwelveField::F07(h) => h.decode_into::<bool>(&mut f07)?,
        TwelveField::F08(h) => h.decode_into::<i64>(&mut f08)?,
        TwelveField::F09(h) => h.decode_into::<&'de str>(&mut f09)?,
        TwelveField::F10(h) => h.decode_into::<Option<u32>>(&mut f10)?,
        TwelveField::F11(h) => h.decode_into::<u32>(&mut f11)?,
        TwelveField::F12(h) => h.decode_into::<&'de str>(&mut f12)?,
      }
    }
    Ok(TwelveRef {
      f01: f01.expect("f01"),
      f02: f02.expect("f02"),
      f03: f03.expect("f03"),
      f04: f04.expect("f04"),
      f05: f05.unwrap_or(None),
      f06: f06.expect("f06"),
      f07: f07.expect("f07"),
      f08: f08.expect("f08"),
      f09: f09.expect("f09"),
      f10: f10.unwrap_or(None),
      f11: f11.expect("f11"),
      f12: f12.expect("f12"),
    })
  }
}

fn main() {
  let mut args = std::env::args().skip(1).filter(|arg| arg != "--bench");
  let Some(case) = args.next() else {
    for case in CASES {
      println!("{case}");
    }
    return;
  };
  let n: u32 = args.next().map_or(1, |n| n.parse().expect("a number"));

  let context = Context::default();
  let (user, scalars, thread, comment) = (user(), scalars(), thread(), comment());
  let twelve = walk_twelve::sample();
  let sample_vec = sample_with_sizes((0..100).collect());
  let user_body = to_vec(&user, &context).expect("written");
  let twelve_body = to_vec(&twelve, &context).expect("written");
  let scalars_body = to_vec(&scalars, &context).expect("written");
  let thread_body = to_vec(&thread, &context).expect("written");
  let comment_body = to_vec(&comment, &context).expect("written");
  let vec_packed_body = to_vec(&sample_vec, &context).expect("written");
  let vec_streamed_body = to_vec(&StreamedSampleSizes(&sample_vec), &context).expect("written");
  let derived_ten = derived_bench::ten();
  let derived_ten_body = to_vec(&derived_ten, &context).expect("written");
  let derived_twentyfour = derived_bench::twentyfour();
  let derived_twentyfour_body = to_vec(&derived_twentyfour, &context).expect("written");
  // What the second loop and the second writer do is what the family does.
  assert_eq!(user_one_match(&user_body, &context), Ok(user.clone()));
  assert_eq!(user_walk(&user_body, &context), Ok(user.clone()));
  let user_ref = decode::<UserRef<'_>>(&user_body, &context).expect("user ref");
  assert_eq!(
    user_ref_walk(&user_body, &context),
    Ok((
      user_ref.id(),
      user_ref.name(),
      user_ref.nick(),
      user_ref.admin()
    ))
  );
  assert_eq!(
    decode::<walk_twelve::Twelve>(&twelve_body, &context),
    Ok(twelve.clone())
  );
  assert_eq!(walk_twelve::walk(&twelve_body, &context), Ok(twelve));
  assert_eq!(
    walk_twelve::ref_walk(&twelve_body, &context),
    decode::<walk_twelve::TwelveRef<'_>>(&twelve_body, &context)
  );
  assert_eq!(
    decode::<derived_bench::DerivedUser>(&user_body, &context),
    Ok(derived_bench::user())
  );
  assert_eq!(
    derived_bench::ten_one_match(&derived_ten_body, &context),
    Ok(derived_ten.clone())
  );
  assert_eq!(
    decode::<derived_bench::DerivedTen>(&derived_ten_body, &context),
    Ok(derived_ten)
  );
  assert!(decode::<derived_bench::DerivedTenRef<'_>>(&derived_ten_body, &context).is_ok());
  assert_eq!(
    derived_bench::twentyfour_one_match(&derived_twentyfour_body, &context),
    Ok(derived_twentyfour.clone())
  );
  assert_eq!(
    decode::<derived_bench::DerivedTwentyFour>(&derived_twentyfour_body, &context),
    Ok(derived_twentyfour)
  );
  assert!(
    decode::<derived_bench::DerivedTwentyFourRef<'_>>(&derived_twentyfour_body, &context).is_ok()
  );
  assert_eq!(
    scalars_one_match(&scalars_body, &context),
    Ok(scalars.clone())
  );
  assert_eq!(to_vec(&PlainUser(&user), &context), Ok(user_body.clone()));
  assert_eq!(
    to_vec(&PlainScalars(&scalars), &context),
    Ok(scalars_body.clone())
  );
  assert_eq!(
    to_vec(&Projection::new(&thread, &ThreadSelector::ALL), &context),
    Ok(thread_body.clone())
  );
  assert_eq!(
    to_vec(&Projection::new(&comment, &CommentSelector::ALL), &context),
    Ok(comment_body)
  );
  assert_eq!(
    decode::<Sample>(&vec_packed_body, &context),
    Ok(sample_vec.clone())
  );
  assert_eq!(
    decode::<Sample>(&vec_streamed_body, &context),
    Ok(sample_vec)
  );

  // The name; `id` and `stamp`; of the owner the id, and of each in `maybe` the nick.
  let user_part: UserSelector = selector::decode(&[0x04], &context).expect("a selector").0;
  let scalars_part: ScalarsSelector = selector::decode(&[0x80, 0x90, 0x01], &context)
    .expect("a selector")
    .0;
  let thread_part: ThreadSelector = selector::decode(&[0x89, 0x01, 0x03, 0x02, 0x08], &context)
    .expect("a selector")
    .0;
  // Of a comment: `id`, `text`, of each reply `id` and `text`, and of `quoted` the `id`.
  let comment_part: CommentSelector = selector::decode(&[0x6d, 0x0c, 0x06, 0x02], &context)
    .expect("a selector")
    .0;
  let mut memory = [MaybeUninit::uninit(); 2048];

  match case.as_str() {
    "read-user" => times(n, || decode::<User>(black_box(&user_body), &context)),
    "read-user-one-match" => times(n, || user_one_match(black_box(&user_body), &context)),
    "read-user-walk" => times(n, || user_walk(black_box(&user_body), &context)),
    "read-user-ref" => times(n, || decode::<UserRef<'_>>(black_box(&user_body), &context)),
    "read-user-ref-walk" => times(n, || user_ref_walk(black_box(&user_body), &context)),
    "read-twelve" => times(n, || {
      decode::<walk_twelve::Twelve>(black_box(&twelve_body), &context)
    }),
    "read-twelve-walk" => times(n, || walk_twelve::walk(black_box(&twelve_body), &context)),
    "read-twelve-ref" => times(n, || {
      decode::<walk_twelve::TwelveRef<'_>>(black_box(&twelve_body), &context)
    }),
    "read-twelve-ref-walk" => times(n, || {
      walk_twelve::ref_walk(black_box(&twelve_body), &context)
    }),
    "read-derived-user" => times(n, || {
      decode::<derived_bench::DerivedUser>(black_box(&user_body), &context)
    }),
    "read-scalars" => times(n, || decode::<Scalars>(black_box(&scalars_body), &context)),
    "read-scalars-one-match" => times(n, || scalars_one_match(black_box(&scalars_body), &context)),
    "read-thread" => times(n, || decode::<Thread>(black_box(&thread_body), &context)),
    "read-vec-packed" => times(n, || {
      decode::<Sample>(black_box(&vec_packed_body), &context)
    }),
    "read-vec-streamed" => times(n, || {
      decode::<Sample>(black_box(&vec_streamed_body), &context)
    }),
    "read-derived-ten" => times(n, || {
      decode::<derived_bench::DerivedTen>(black_box(&derived_ten_body), &context)
    }),
    "read-ten-one-match" => times(n, || {
      derived_bench::ten_one_match(black_box(&derived_ten_body), &context)
    }),
    "read-derived-ten-ref" => times(n, || {
      decode::<derived_bench::DerivedTenRef<'_>>(black_box(&derived_ten_body), &context)
    }),
    "read-derived-twentyfour" => times(n, || {
      decode::<derived_bench::DerivedTwentyFour>(black_box(&derived_twentyfour_body), &context)
    }),
    "read-twentyfour-one-match" => times(n, || {
      derived_bench::twentyfour_one_match(black_box(&derived_twentyfour_body), &context)
    }),
    "read-derived-twentyfour-ref" => times(n, || {
      decode::<derived_bench::DerivedTwentyFourRef<'_>>(
        black_box(&derived_twentyfour_body),
        &context,
      )
    }),
    "part-user" => times(n, || {
      partial_decode::<PartialUser, _>(black_box(&user_body), &user_part, &context)
    }),
    "part-scalars" => times(n, || {
      partial_decode::<PartialScalars, _>(black_box(&scalars_body), &scalars_part, &context)
    }),
    "part-thread" => times(n, || {
      partial_decode::<PartialThread, _>(black_box(&thread_body), &thread_part, &context)
    }),
    "write-user" => times(n, || {
      encode(black_box(&user), &mut memory, &context).map(|bytes| bytes.len())
    }),
    "write-user-plain" => times(n, || {
      encode(&PlainUser(black_box(&user)), &mut memory, &context).map(|bytes| bytes.len())
    }),
    "write-scalars" => times(n, || {
      encode(black_box(&scalars), &mut memory, &context).map(|bytes| bytes.len())
    }),
    "write-scalars-plain" => times(n, || {
      encode(&PlainScalars(black_box(&scalars)), &mut memory, &context).map(|bytes| bytes.len())
    }),
    "write-thread" => times(n, || {
      encode(black_box(&thread), &mut memory, &context).map(|bytes| bytes.len())
    }),
    "write-thread-all" => times(n, || {
      encode(
        &Projection::new(black_box(&thread), &ThreadSelector::ALL),
        &mut memory,
        &context,
      )
      .map(|bytes| bytes.len())
    }),
    "write-thread-part" => times(n, || {
      encode(
        &Projection::new(black_box(&thread), &thread_part),
        &mut memory,
        &context,
      )
      .map(|bytes| bytes.len())
    }),
    "write-comment" => times(n, || {
      encode(black_box(&comment), &mut memory, &context).map(|bytes| bytes.len())
    }),
    "write-comment-all" => times(n, || {
      encode(
        &Projection::new(black_box(&comment), &CommentSelector::ALL),
        &mut memory,
        &context,
      )
      .map(|bytes| bytes.len())
    }),
    "write-comment-part" => times(n, || {
      encode(
        &Projection::new(black_box(&comment), &comment_part),
        &mut memory,
        &context,
      )
      .map(|bytes| bytes.len())
    }),
    other => panic!("no case {other}"),
  }
}

mod derived_bench {
  use super::Identifier;
  use brina_derive::Brina;
  use brina_proto::{
    brina::{
      Brina, Context, Key, Reader, SingleOf,
      field::{Form, Head, finish_field, read_fields},
    },
    context::DecodeCx,
    error::DecodeError,
  };
  use packvec::Utf8Bytes;

  #[derive(Debug, Clone, PartialEq, Brina)]
  pub struct DerivedUser {
    #[brina(tag = 1)]
    pub id: u32,
    #[brina(tag = 2)]
    pub name: Utf8Bytes,
    #[brina(tag = 3)]
    pub nick: Option<Utf8Bytes>,
    #[brina(tag = 4)]
    pub admin: bool,
  }

  pub fn user() -> DerivedUser {
    DerivedUser {
      id: 300,
      name: "Ada".into(),
      nick: Some("countess".into()),
      admin: true,
    }
  }

  #[derive(Debug, Clone, PartialEq, Brina)]
  pub struct DerivedTen {
    #[brina(tag = 1)]
    pub f01: u32,
    #[brina(tag = 2)]
    pub f02: bool,
    #[brina(tag = 3)]
    pub f03: i64,
    #[brina(tag = 4)]
    pub f04: Utf8Bytes,
    #[brina(tag = 5)]
    pub f05: Option<u32>,
    #[brina(tag = 6)]
    pub f06: u32,
    #[brina(tag = 7)]
    pub f07: bool,
    #[brina(tag = 8)]
    pub f08: i64,
    #[brina(tag = 9)]
    pub f09: Utf8Bytes,
    #[brina(tag = 10)]
    pub f10: Option<u32>,
  }

  pub fn ten() -> DerivedTen {
    DerivedTen {
      f01: 1,
      f02: true,
      f03: -3,
      f04: "four".into(),
      f05: Some(5),
      f06: 6,
      f07: false,
      f08: -8,
      f09: "nine".into(),
      f10: Some(10),
    }
  }

  pub fn ten_one_match(body: &[u8], context: &Context) -> Result<DerivedTen, DecodeError> {
    const H01: u32 = Head::field::<SingleOf<u32>>(1).identifier();
    const H02: u32 = Head::field::<SingleOf<bool>>(2).identifier();
    const H03: u32 = Head::field::<SingleOf<i64>>(3).identifier();
    const H04: u32 = Head::field::<SingleOf<Utf8Bytes>>(4).identifier();
    const H05: u32 = Head::field::<SingleOf<Option<u32>>>(5).identifier();
    const H06: u32 = Head::field::<SingleOf<u32>>(6).identifier();
    const H07: u32 = Head::field::<SingleOf<bool>>(7).identifier();
    const H08: u32 = Head::field::<SingleOf<i64>>(8).identifier();
    const H09: u32 = Head::field::<SingleOf<Utf8Bytes>>(9).identifier();
    const H10: u32 = Head::field::<SingleOf<Option<u32>>>(10).identifier();
    let r = &mut Reader::new(body);
    let cx = &mut DecodeCx::<Brina>::new(context);
    let at = r.offset();
    let (mut f01, mut f02, mut f03, mut f04, mut f05) = (None, None, None, None, None);
    let (mut f06, mut f07, mut f08, mut f09, mut f10) = (None, None, None, None, None);
    let every = |key: Key| Some((Identifier(key.identifier()), Form::Value));
    read_fields::<1, _, _>(r, cx, every, |field, record| match field.0 {
      H01 => record.value::<SingleOf<u32>, _>(&mut f01),
      H02 => record.value::<SingleOf<bool>, _>(&mut f02),
      H03 => record.value::<SingleOf<i64>, _>(&mut f03),
      H04 => record.value::<SingleOf<Utf8Bytes>, _>(&mut f04),
      H05 => record.value::<SingleOf<Option<u32>>, _>(&mut f05),
      H06 => record.value::<SingleOf<u32>, _>(&mut f06),
      H07 => record.value::<SingleOf<bool>, _>(&mut f07),
      H08 => record.value::<SingleOf<i64>, _>(&mut f08),
      H09 => record.value::<SingleOf<Utf8Bytes>, _>(&mut f09),
      H10 => record.value::<SingleOf<Option<u32>>, _>(&mut f10),
      _ => unreachable!("the body has no other record"),
    })?;
    Ok(DerivedTen {
      f01: finish_field::<SingleOf<u32>, _, _>(f01, "DerivedTen.f01", at, cx)?,
      f02: finish_field::<SingleOf<bool>, _, _>(f02, "DerivedTen.f02", at, cx)?,
      f03: finish_field::<SingleOf<i64>, _, _>(f03, "DerivedTen.f03", at, cx)?,
      f04: finish_field::<SingleOf<Utf8Bytes>, _, _>(f04, "DerivedTen.f04", at, cx)?,
      f05: finish_field::<SingleOf<Option<u32>>, _, _>(f05, "DerivedTen.f05", at, cx)?,
      f06: finish_field::<SingleOf<u32>, _, _>(f06, "DerivedTen.f06", at, cx)?,
      f07: finish_field::<SingleOf<bool>, _, _>(f07, "DerivedTen.f07", at, cx)?,
      f08: finish_field::<SingleOf<i64>, _, _>(f08, "DerivedTen.f08", at, cx)?,
      f09: finish_field::<SingleOf<Utf8Bytes>, _, _>(f09, "DerivedTen.f09", at, cx)?,
      f10: finish_field::<SingleOf<Option<u32>>, _, _>(f10, "DerivedTen.f10", at, cx)?,
    })
  }

  #[derive(Debug, Clone, PartialEq, Brina)]
  pub struct DerivedTwentyFour {
    #[brina(tag = 1)]
    pub f01: u32,
    #[brina(tag = 2)]
    pub f02: bool,
    #[brina(tag = 3)]
    pub f03: i64,
    #[brina(tag = 4)]
    pub f04: Utf8Bytes,
    #[brina(tag = 5)]
    pub f05: Option<u32>,
    #[brina(tag = 6)]
    pub f06: u32,
    #[brina(tag = 7)]
    pub f07: bool,
    #[brina(tag = 8)]
    pub f08: i64,
    #[brina(tag = 9)]
    pub f09: Utf8Bytes,
    #[brina(tag = 10)]
    pub f10: Option<u32>,
    #[brina(tag = 11)]
    pub f11: u32,
    #[brina(tag = 12)]
    pub f12: bool,
    #[brina(tag = 13)]
    pub f13: i64,
    #[brina(tag = 14)]
    pub f14: Utf8Bytes,
    #[brina(tag = 15)]
    pub f15: Option<u32>,
    #[brina(tag = 16)]
    pub f16: u32,
    #[brina(tag = 17)]
    pub f17: bool,
    #[brina(tag = 18)]
    pub f18: i64,
    #[brina(tag = 19)]
    pub f19: Utf8Bytes,
    #[brina(tag = 20)]
    pub f20: Option<u32>,
    #[brina(tag = 21)]
    pub f21: u32,
    #[brina(tag = 22)]
    pub f22: bool,
    #[brina(tag = 23)]
    pub f23: i64,
    #[brina(tag = 24)]
    pub f24: Utf8Bytes,
  }

  pub fn twentyfour() -> DerivedTwentyFour {
    DerivedTwentyFour {
      f01: 1,
      f02: true,
      f03: -3,
      f04: "f04".into(),
      f05: Some(5),
      f06: 6,
      f07: false,
      f08: -8,
      f09: "f09".into(),
      f10: Some(10),
      f11: 11,
      f12: true,
      f13: -13,
      f14: "f14".into(),
      f15: Some(15),
      f16: 16,
      f17: false,
      f18: -18,
      f19: "f19".into(),
      f20: Some(20),
      f21: 21,
      f22: true,
      f23: -23,
      f24: "f24".into(),
    }
  }

  pub fn twentyfour_one_match(
    body: &[u8],
    context: &Context,
  ) -> Result<DerivedTwentyFour, DecodeError> {
    const H01: u32 = Head::field::<SingleOf<u32>>(1).identifier();
    const H02: u32 = Head::field::<SingleOf<bool>>(2).identifier();
    const H03: u32 = Head::field::<SingleOf<i64>>(3).identifier();
    const H04: u32 = Head::field::<SingleOf<Utf8Bytes>>(4).identifier();
    const H05: u32 = Head::field::<SingleOf<Option<u32>>>(5).identifier();
    const H06: u32 = Head::field::<SingleOf<u32>>(6).identifier();
    const H07: u32 = Head::field::<SingleOf<bool>>(7).identifier();
    const H08: u32 = Head::field::<SingleOf<i64>>(8).identifier();
    const H09: u32 = Head::field::<SingleOf<Utf8Bytes>>(9).identifier();
    const H10: u32 = Head::field::<SingleOf<Option<u32>>>(10).identifier();
    const H11: u32 = Head::field::<SingleOf<u32>>(11).identifier();
    const H12: u32 = Head::field::<SingleOf<bool>>(12).identifier();
    const H13: u32 = Head::field::<SingleOf<i64>>(13).identifier();
    const H14: u32 = Head::field::<SingleOf<Utf8Bytes>>(14).identifier();
    const H15: u32 = Head::field::<SingleOf<Option<u32>>>(15).identifier();
    const H16: u32 = Head::field::<SingleOf<u32>>(16).identifier();
    const H17: u32 = Head::field::<SingleOf<bool>>(17).identifier();
    const H18: u32 = Head::field::<SingleOf<i64>>(18).identifier();
    const H19: u32 = Head::field::<SingleOf<Utf8Bytes>>(19).identifier();
    const H20: u32 = Head::field::<SingleOf<Option<u32>>>(20).identifier();
    const H21: u32 = Head::field::<SingleOf<u32>>(21).identifier();
    const H22: u32 = Head::field::<SingleOf<bool>>(22).identifier();
    const H23: u32 = Head::field::<SingleOf<i64>>(23).identifier();
    const H24: u32 = Head::field::<SingleOf<Utf8Bytes>>(24).identifier();
    let r = &mut Reader::new(body);
    let cx = &mut DecodeCx::<Brina>::new(context);
    let at = r.offset();
    let (mut f01, mut f02, mut f03, mut f04, mut f05) = (None, None, None, None, None);
    let (mut f06, mut f07, mut f08, mut f09, mut f10) = (None, None, None, None, None);
    let (mut f11, mut f12, mut f13, mut f14, mut f15) = (None, None, None, None, None);
    let (mut f16, mut f17, mut f18, mut f19, mut f20) = (None, None, None, None, None);
    let (mut f21, mut f22, mut f23, mut f24) = (None, None, None, None);
    let every = |key: Key| Some((Identifier(key.identifier()), Form::Value));
    read_fields::<1, _, _>(r, cx, every, |field, record| match field.0 {
      H01 => record.value::<SingleOf<u32>, _>(&mut f01),
      H02 => record.value::<SingleOf<bool>, _>(&mut f02),
      H03 => record.value::<SingleOf<i64>, _>(&mut f03),
      H04 => record.value::<SingleOf<Utf8Bytes>, _>(&mut f04),
      H05 => record.value::<SingleOf<Option<u32>>, _>(&mut f05),
      H06 => record.value::<SingleOf<u32>, _>(&mut f06),
      H07 => record.value::<SingleOf<bool>, _>(&mut f07),
      H08 => record.value::<SingleOf<i64>, _>(&mut f08),
      H09 => record.value::<SingleOf<Utf8Bytes>, _>(&mut f09),
      H10 => record.value::<SingleOf<Option<u32>>, _>(&mut f10),
      H11 => record.value::<SingleOf<u32>, _>(&mut f11),
      H12 => record.value::<SingleOf<bool>, _>(&mut f12),
      H13 => record.value::<SingleOf<i64>, _>(&mut f13),
      H14 => record.value::<SingleOf<Utf8Bytes>, _>(&mut f14),
      H15 => record.value::<SingleOf<Option<u32>>, _>(&mut f15),
      H16 => record.value::<SingleOf<u32>, _>(&mut f16),
      H17 => record.value::<SingleOf<bool>, _>(&mut f17),
      H18 => record.value::<SingleOf<i64>, _>(&mut f18),
      H19 => record.value::<SingleOf<Utf8Bytes>, _>(&mut f19),
      H20 => record.value::<SingleOf<Option<u32>>, _>(&mut f20),
      H21 => record.value::<SingleOf<u32>, _>(&mut f21),
      H22 => record.value::<SingleOf<bool>, _>(&mut f22),
      H23 => record.value::<SingleOf<i64>, _>(&mut f23),
      H24 => record.value::<SingleOf<Utf8Bytes>, _>(&mut f24),
      _ => unreachable!("the body has no other record"),
    })?;
    Ok(DerivedTwentyFour {
      f01: finish_field::<SingleOf<u32>, _, _>(f01, "DerivedTwentyFour.f01", at, cx)?,
      f02: finish_field::<SingleOf<bool>, _, _>(f02, "DerivedTwentyFour.f02", at, cx)?,
      f03: finish_field::<SingleOf<i64>, _, _>(f03, "DerivedTwentyFour.f03", at, cx)?,
      f04: finish_field::<SingleOf<Utf8Bytes>, _, _>(f04, "DerivedTwentyFour.f04", at, cx)?,
      f05: finish_field::<SingleOf<Option<u32>>, _, _>(f05, "DerivedTwentyFour.f05", at, cx)?,
      f06: finish_field::<SingleOf<u32>, _, _>(f06, "DerivedTwentyFour.f06", at, cx)?,
      f07: finish_field::<SingleOf<bool>, _, _>(f07, "DerivedTwentyFour.f07", at, cx)?,
      f08: finish_field::<SingleOf<i64>, _, _>(f08, "DerivedTwentyFour.f08", at, cx)?,
      f09: finish_field::<SingleOf<Utf8Bytes>, _, _>(f09, "DerivedTwentyFour.f09", at, cx)?,
      f10: finish_field::<SingleOf<Option<u32>>, _, _>(f10, "DerivedTwentyFour.f10", at, cx)?,
      f11: finish_field::<SingleOf<u32>, _, _>(f11, "DerivedTwentyFour.f11", at, cx)?,
      f12: finish_field::<SingleOf<bool>, _, _>(f12, "DerivedTwentyFour.f12", at, cx)?,
      f13: finish_field::<SingleOf<i64>, _, _>(f13, "DerivedTwentyFour.f13", at, cx)?,
      f14: finish_field::<SingleOf<Utf8Bytes>, _, _>(f14, "DerivedTwentyFour.f14", at, cx)?,
      f15: finish_field::<SingleOf<Option<u32>>, _, _>(f15, "DerivedTwentyFour.f15", at, cx)?,
      f16: finish_field::<SingleOf<u32>, _, _>(f16, "DerivedTwentyFour.f16", at, cx)?,
      f17: finish_field::<SingleOf<bool>, _, _>(f17, "DerivedTwentyFour.f17", at, cx)?,
      f18: finish_field::<SingleOf<i64>, _, _>(f18, "DerivedTwentyFour.f18", at, cx)?,
      f19: finish_field::<SingleOf<Utf8Bytes>, _, _>(f19, "DerivedTwentyFour.f19", at, cx)?,
      f20: finish_field::<SingleOf<Option<u32>>, _, _>(f20, "DerivedTwentyFour.f20", at, cx)?,
      f21: finish_field::<SingleOf<u32>, _, _>(f21, "DerivedTwentyFour.f21", at, cx)?,
      f22: finish_field::<SingleOf<bool>, _, _>(f22, "DerivedTwentyFour.f22", at, cx)?,
      f23: finish_field::<SingleOf<i64>, _, _>(f23, "DerivedTwentyFour.f23", at, cx)?,
      f24: finish_field::<SingleOf<Utf8Bytes>, _, _>(f24, "DerivedTwentyFour.f24", at, cx)?,
    })
  }
}
