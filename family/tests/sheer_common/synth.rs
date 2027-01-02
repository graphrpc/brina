//! Deterministic PRNG and structured value, selector, and fault generators usable both from
//! fixed-seed tests and from libFuzzer byte inputs.

use std::collections::{BTreeMap, BTreeSet};

use super::{
  model::{
    EXT_NULL, EXT_NULL_ELEMENT, FieldMode, FieldVal, InterfaceBody, InterfaceId, ModelMsg,
    ModelSel, ModelVal, ScalarKind, ScalarVal, SchemaId, SchemaRegistry, SelTarget, TypeSpec,
    UnionBody, UnionId, WireType, encode_msg, encode_varint32, encode_varint64,
  },
  schemas::{FamilyKind, FamilySchemas, NODE_ALPHA_ID, NODE_BETA_ID},
};

/// Source of entropy: either a deterministic SplitMix64 PRNG or a fuzzer byte slice.
pub struct Rng<'a> {
  state: u64,
  bytes: &'a [u8],
  pos: usize,
}

impl<'a> Rng<'a> {
  pub fn seeded(seed: u64) -> Self {
    Self {
      state: seed.wrapping_add(0x9e37_79b9_7f4a_7c15),
      bytes: &[],
      pos: 0,
    }
  }

  pub fn from_bytes(bytes: &'a [u8]) -> Self {
    let mut seed = 0x243f_6a88_85a3_08d3u64;
    for &b in bytes.iter().take(16) {
      seed = seed.rotate_left(7) ^ u64::from(b);
      seed = seed.wrapping_mul(0x9e37_79b9_7f4a_7c15);
    }
    Self {
      state: seed,
      bytes,
      pos: 0,
    }
  }

  pub fn next_u64(&mut self) -> u64 {
    if self.pos < self.bytes.len() {
      let mut out = 0u64;
      for i in 0..8 {
        let b = if self.pos < self.bytes.len() {
          let v = self.bytes[self.pos];
          self.pos += 1;
          v
        } else {
          0
        };
        out |= u64::from(b) << (8 * i);
      }
      return out;
    }
    self.state = self.state.wrapping_add(0x9e37_79b9_7f4a_7c15);
    let mut z = self.state;
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
  }

  pub fn next_u8(&mut self) -> u8 {
    if self.pos < self.bytes.len() {
      let b = self.bytes[self.pos];
      self.pos += 1;
      return b;
    }
    (self.next_u64() & 0xff) as u8
  }

  pub fn next_usize(&mut self, upper: usize) -> usize {
    if upper == 0 {
      return 0;
    }
    (self.next_u64() as usize) % upper
  }

  pub fn chance(&mut self, num: usize, den: usize) -> bool {
    self.next_usize(den) < num
  }

  pub fn next_bytes(&mut self, len: usize) -> Vec<u8> {
    (0..len).map(|_| self.next_u8()).collect()
  }
}

pub fn gen_scalar(kind: ScalarKind, rng: &mut Rng<'_>) -> ScalarVal {
  match kind {
    ScalarKind::Bool => ScalarVal::Bool(rng.chance(1, 2)),
    ScalarKind::U8 => {
      const EDGE: &[u8] = &[0, 1, 127, 128, 255];
      if rng.chance(1, 3) {
        ScalarVal::U8(EDGE[rng.next_usize(EDGE.len())])
      } else {
        ScalarVal::U8(rng.next_u8())
      }
    }
    ScalarKind::U16 => {
      const EDGE: &[u16] = &[0, 1, 127, 128, 300, 16383, 16384, u16::MAX];
      if rng.chance(1, 3) {
        ScalarVal::U16(EDGE[rng.next_usize(EDGE.len())])
      } else {
        ScalarVal::U16(rng.next_u64() as u16)
      }
    }
    ScalarKind::U32 => {
      const EDGE: &[u32] = &[
        0,
        1,
        127,
        128,
        300,
        16383,
        16384,
        (1 << 21) - 1,
        1 << 21,
        (1 << 28) - 1,
        1 << 28,
        u32::MAX,
      ];
      if rng.chance(1, 2) {
        ScalarVal::U32(EDGE[rng.next_usize(EDGE.len())])
      } else {
        ScalarVal::U32(rng.next_u64() as u32)
      }
    }
    ScalarKind::U64 => {
      const EDGE: &[u64] = &[
        0,
        1,
        127,
        128,
        u32::MAX as u64,
        (1u64 << 63) - 1,
        1u64 << 63,
        u64::MAX,
      ];
      if rng.chance(1, 2) {
        ScalarVal::U64(EDGE[rng.next_usize(EDGE.len())])
      } else {
        ScalarVal::U64(rng.next_u64())
      }
    }
    ScalarKind::I8 => {
      const EDGE: &[i8] = &[i8::MIN, -65, -64, -1, 0, 1, 63, 64, i8::MAX];
      if rng.chance(1, 2) {
        ScalarVal::I8(EDGE[rng.next_usize(EDGE.len())])
      } else {
        ScalarVal::I8(rng.next_u8() as i8)
      }
    }
    ScalarKind::I16 => {
      const EDGE: &[i16] = &[i16::MIN, -129, -1, 0, 1, 128, i16::MAX];
      if rng.chance(1, 2) {
        ScalarVal::I16(EDGE[rng.next_usize(EDGE.len())])
      } else {
        ScalarVal::I16(rng.next_u64() as i16)
      }
    }
    ScalarKind::I32 => {
      const EDGE: &[i32] = &[i32::MIN, -300, -64, -5, -1, 0, 1, 10, 63, 64, 300, i32::MAX];
      if rng.chance(1, 2) {
        ScalarVal::I32(EDGE[rng.next_usize(EDGE.len())])
      } else {
        ScalarVal::I32(rng.next_u64() as i32)
      }
    }
    ScalarKind::I64 => {
      const EDGE: &[i64] = &[i64::MIN, -1_000_000, -1, 0, 1, 1_000_000, i64::MAX];
      if rng.chance(1, 2) {
        ScalarVal::I64(EDGE[rng.next_usize(EDGE.len())])
      } else {
        ScalarVal::I64(rng.next_u64() as i64)
      }
    }
    ScalarKind::U128 => {
      let lo = rng.next_u64();
      let hi = if rng.chance(1, 2) { 0 } else { rng.next_u64() };
      ScalarVal::U128((u128::from(hi) << 64) | u128::from(lo))
    }
    ScalarKind::F32 => {
      const EDGE: &[u32] = &[
        0.0f32.to_bits(),
        (-0.0f32).to_bits(),
        1.5f32.to_bits(),
        f32::INFINITY.to_bits(),
        f32::NEG_INFINITY.to_bits(),
        f32::MIN_POSITIVE.to_bits(),
        0x7fc0_0001, // quiet NaN with payload
      ];
      if rng.chance(1, 2) {
        ScalarVal::F32(EDGE[rng.next_usize(EDGE.len())])
      } else {
        // Avoid signaling NaN which could be quieted on some FP moves; test quiet NaNs explicitly.
        let mut bits = rng.next_u64() as u32;
        if (bits & 0x7f80_0000) == 0x7f80_0000 && (bits & 0x007f_ffff) != 0 {
          bits |= 0x0040_0000;
        }
        ScalarVal::F32(bits)
      }
    }
    ScalarKind::F64 => {
      const EDGE: &[u64] = &[
        0.0f64.to_bits(),
        (-0.0f64).to_bits(),
        1.5f64.to_bits(),
        f64::INFINITY.to_bits(),
        f64::NEG_INFINITY.to_bits(),
        f64::MIN_POSITIVE.to_bits(),
        0x7ff8_0000_0000_0005, // quiet NaN with payload
      ];
      if rng.chance(1, 2) {
        ScalarVal::F64(EDGE[rng.next_usize(EDGE.len())])
      } else {
        let mut bits = rng.next_u64();
        if (bits & 0x7ff0_0000_0000_0000) == 0x7ff0_0000_0000_0000
          && (bits & 0x000f_ffff_ffff_ffff) != 0
        {
          bits |= 0x0008_0000_0000_0000;
        }
        ScalarVal::F64(bits)
      }
    }
    ScalarKind::Char => {
      const CHARS: &[char] = &[
        '\0',
        'a',
        'Z',
        'é',
        '中',
        '🦀',
        '\u{d7ff}',
        '\u{e000}',
        '\u{10ffff}',
      ];
      ScalarVal::Char(CHARS[rng.next_usize(CHARS.len())])
    }
    ScalarKind::String => {
      const SAMPLES: &[&str] = &[
        "",
        "a",
        "Ada",
        "hi",
        "hello world",
        "café",
        "日本語",
        "🦀✨",
        "\0\0",
      ];
      if rng.chance(2, 3) {
        ScalarVal::String(SAMPLES[rng.next_usize(SAMPLES.len())].to_owned())
      } else {
        let len = rng.next_usize(12);
        let mut s = String::with_capacity(len);
        for _ in 0..len {
          let ch = match rng.next_usize(5) {
            0 => 'a',
            1 => '0',
            2 => 'é',
            3 => '中',
            _ => (b'a' + (rng.next_u8() % 26)) as char,
          };
          s.push(ch);
        }
        ScalarVal::String(s)
      }
    }
    ScalarKind::Bytes => {
      let len = if rng.chance(1, 4) {
        0
      } else {
        rng.next_usize(16)
      };
      ScalarVal::Bytes(rng.next_bytes(len))
    }
    ScalarKind::Fixed128 => {
      let mut arr = [0u8; 16];
      for b in &mut arr {
        *b = rng.next_u8();
      }
      ScalarVal::Fixed128(arr)
    }
    ScalarKind::Fixed256 => {
      let mut arr = [0u8; 32];
      for b in &mut arr {
        *b = rng.next_u8();
      }
      ScalarVal::Fixed256(arr)
    }
    ScalarKind::FixedU64 => ScalarVal::FixedU64(rng.next_u64()),
    ScalarKind::ClosedEnumU32(allowed) => {
      ScalarVal::EnumU32(allowed[rng.next_usize(allowed.len())])
    }
    ScalarKind::OpenEnumI8 => {
      const EDGE: &[i8] = &[i8::MIN, -1, 0, 1, 2, 42, i8::MAX];
      if rng.chance(1, 2) {
        ScalarVal::EnumI8(EDGE[rng.next_usize(EDGE.len())])
      } else {
        ScalarVal::EnumI8(rng.next_u8() as i8)
      }
    }
  }
}

pub fn gen_val(reg: &SchemaRegistry, ty: &TypeSpec, depth: usize, rng: &mut Rng<'_>) -> ModelVal {
  match ty {
    TypeSpec::Scalar(k) => ModelVal::Scalar(gen_scalar(*k, rng)),
    TypeSpec::List {
      elem,
      elem_nullable,
      ..
    } => {
      let max_len = if depth >= 2 {
        2
      } else if rng.chance(1, 6) {
        // Exercise 8/9+ element bitmap boundary!
        10
      } else {
        4
      };
      let len = if depth >= 3 {
        0
      } else {
        rng.next_usize(max_len + 1)
      };
      let mut items = Vec::with_capacity(len);
      for _ in 0..len {
        if *elem_nullable && rng.chance(1, 3) {
          items.push(None);
        } else {
          items.push(Some(gen_val(reg, elem, depth + 1, rng)));
        }
      }
      ModelVal::List(items)
    }
    TypeSpec::Set { elem, .. } => {
      let len = rng.next_usize(6);
      let mut set = BTreeSet::new();
      for _ in 0..len {
        set.insert(gen_scalar(*elem, rng));
      }
      ModelVal::Set(set.into_iter().collect())
    }
    TypeSpec::Map {
      key,
      val,
      val_nullable,
    } => {
      let len = if depth >= 2 { 0 } else { rng.next_usize(5) };
      let mut map = BTreeMap::new();
      for _ in 0..len {
        let k = gen_scalar(*key, rng);
        let v = if *val_nullable && rng.chance(1, 3) {
          None
        } else {
          Some(gen_val(reg, val, depth + 1, rng))
        };
        map.insert(k, v);
      }
      ModelVal::Map(map.into_iter().collect())
    }
    TypeSpec::Message(sid) => ModelVal::Message(gen_msg(reg, *sid, depth + 1, rng)),
    TypeSpec::Union(uid) => {
      let (member, body) = gen_union(reg, *uid, depth + 1, rng);
      ModelVal::Union { member, body }
    }
    TypeSpec::Interface(iid) => {
      let (type_id, body) = gen_interface(reg, *iid, depth + 1, rng);
      ModelVal::Interface { type_id, body }
    }
  }
}

pub fn gen_msg(reg: &SchemaRegistry, sid: SchemaId, depth: usize, rng: &mut Rng<'_>) -> ModelMsg {
  let schema = reg.message(sid);
  let mut msg = ModelMsg::new();
  for f in &schema.fields {
    let val = match &f.mode {
      FieldMode::Required | FieldMode::DefaultRequired(_) => {
        FieldVal::Value(gen_val(reg, &f.ty, depth, rng))
      }
      FieldMode::Nullable => {
        let force_none = depth >= 3 && matches!(f.ty, TypeSpec::Message(_));
        if force_none || rng.chance(1, 3) {
          FieldVal::Absent
        } else {
          FieldVal::Value(gen_val(reg, &f.ty, depth, rng))
        }
      }
      FieldMode::DefaultNullable(_) => {
        // On whole value encode, None writes explicit Null record (`FieldVal::Null`).
        if rng.chance(1, 3) {
          FieldVal::Null
        } else {
          FieldVal::Value(gen_val(reg, &f.ty, depth, rng))
        }
      }
      FieldMode::Presence => match rng.next_usize(3) {
        0 => FieldVal::Absent,
        1 => FieldVal::Null,
        _ => FieldVal::Value(gen_val(reg, &f.ty, depth, rng)),
      },
    };
    msg.insert(f.tag, val);
  }
  msg
}

pub fn gen_union(
  reg: &SchemaRegistry,
  uid: UnionId,
  depth: usize,
  rng: &mut Rng<'_>,
) -> (u32, UnionBody) {
  let union = reg.union(uid);
  let pick = if union.closed {
    rng.next_usize(union.members.len())
  } else {
    rng.next_usize(union.members.len() + 1)
  };
  if pick < union.members.len() {
    let (member, _, sid) = union.members[pick];
    (member, UnionBody::Known(gen_msg(reg, sid, depth, rng)))
  } else {
    // Unknown open union member (valid wire body, number > max known).
    let member = 3 + (rng.next_u8() as u32 % 50);
    // Build a valid simple wire body (tag 1 varint, tag 2 bytes).
    let mut raw = Vec::new();
    if rng.chance(2, 3) {
      raw.push(0x08);
      encode_varint32(rng.next_u8() as u32, &mut raw);
    }
    (member, UnionBody::Unknown(raw))
  }
}

pub fn gen_interface(
  reg: &SchemaRegistry,
  iid: InterfaceId,
  depth: usize,
  rng: &mut Rng<'_>,
) -> (u32, InterfaceBody) {
  let iface = reg.interface(iid);
  let pick = rng.next_usize(iface.types.len() + 1);
  if pick < iface.types.len() {
    let (tid, sid) = iface.types[pick];
    (tid, InterfaceBody::Known(gen_msg(reg, sid, depth, rng)))
  } else {
    // Unknown concrete type carrying required common fields (id=1, code=3) plus an extra tag 7.
    let tid = 400 + (rng.next_u8() as u32 % 100);
    let common = gen_msg(reg, iface.common, depth, rng);
    let mut raw = encode_msg(reg, iface.common, &common);
    if rng.chance(1, 2) {
      // Tag 7 varint: (7 << 3) | 0 = 56
      raw.push(56);
      encode_varint32(rng.next_u8() as u32, &mut raw);
    }
    (
      tid,
      InterfaceBody::Unknown {
        common,
        raw_body: raw,
      },
    )
  }
}

/// Generates a valid selector for `target` (optionally including unknown places/types).
pub fn gen_sel(
  reg: &SchemaRegistry,
  target: SelTarget,
  depth: usize,
  allow_unknown: bool,
  rng: &mut Rng<'_>,
) -> ModelSel {
  if depth >= 3 {
    return if rng.chance(1, 2) {
      ModelSel::All
    } else {
      ModelSel::None
    };
  }
  match target {
    SelTarget::Leaf => {
      if rng.chance(1, 2) {
        ModelSel::All
      } else {
        ModelSel::None
      }
    }
    SelTarget::Message(sid) => {
      match rng.next_usize(5) {
        0 => return ModelSel::None,
        1 => return ModelSel::All,
        _ => {}
      }
      let schema = reg.message(sid);
      let mut map = BTreeMap::new();
      for f in &schema.fields {
        if !rng.chance(1, 2) {
          continue;
        }
        let child = SelTarget::from_type(&f.ty);
        if f.ty.has_sub_selector() && depth < 2 && rng.chance(1, 2) {
          let sub = gen_sub_sel(reg, child, depth + 1, allow_unknown, rng);
          map.insert(f.place, sub);
        } else {
          map.insert(f.place, ModelSel::All);
        }
      }
      if allow_unknown {
        for &rp in &schema.reserved_places {
          if rng.chance(1, 3) {
            map.insert(rp, ModelSel::All);
          }
        }
        let max_place = schema
          .fields
          .iter()
          .map(|f| f.place)
          .chain(schema.reserved_places.iter().copied())
          .max()
          .unwrap_or(0);
        if rng.chance(1, 3) {
          let extra = max_place + 1 + rng.next_usize(5);
          if rng.chance(1, 2) && depth < 2 {
            let mut sub = BTreeMap::new();
            sub.insert(rng.next_usize(3), ModelSel::All);
            map.insert(extra, ModelSel::Places(sub));
          } else {
            map.insert(extra, ModelSel::All);
          }
        }
      }
      if map.is_empty() {
        ModelSel::None
      } else {
        ModelSel::Places(map)
      }
    }
    SelTarget::Union(uid) => {
      match rng.next_usize(4) {
        0 => return ModelSel::None,
        1 => return ModelSel::All,
        _ => {}
      }
      let union = reg.union(uid);
      let mut map = BTreeMap::new();
      for &(_, place, sid) in &union.members {
        if !rng.chance(1, 2) {
          continue;
        }
        if rng.chance(1, 2) {
          let sub = gen_sub_sel(reg, SelTarget::Message(sid), depth + 1, allow_unknown, rng);
          map.insert(place, sub);
        } else {
          map.insert(place, ModelSel::All);
        }
      }
      if allow_unknown && rng.chance(1, 3) {
        map.insert(union.members.len() + rng.next_usize(3), ModelSel::All);
      }
      if map.is_empty() {
        ModelSel::None
      } else {
        ModelSel::Places(map)
      }
    }
    SelTarget::Interface(iid) => {
      let iface = reg.interface(iid);
      match rng.next_usize(5) {
        0 => ModelSel::None,
        1 => ModelSel::All,
        2 => gen_sel(
          reg,
          SelTarget::Message(iface.common),
          depth,
          allow_unknown,
          rng,
        ),
        _ => {
          // ByType selector
          let default = gen_sel(
            reg,
            SelTarget::Message(iface.common),
            depth + 1,
            allow_unknown,
            rng,
          );
          let mut overrides = BTreeMap::new();
          let mut candidates: Vec<(u32, Option<SchemaId>)> =
            iface.types.iter().map(|&(t, s)| (t, Some(s))).collect();
          if allow_unknown {
            candidates.push((5, None));
            candidates.push((500, None));
          }
          for (tid, sid) in candidates {
            if !rng.chance(1, 2) {
              continue;
            }
            let ov = match sid {
              Some(s) => gen_sel(reg, SelTarget::Message(s), depth + 1, allow_unknown, rng),
              None => {
                // Unknown concrete type selector.
                match rng.next_usize(3) {
                  0 => ModelSel::None,
                  1 => ModelSel::All,
                  _ => {
                    let mut m = BTreeMap::new();
                    m.insert(rng.next_usize(4), ModelSel::All);
                    ModelSel::Places(m)
                  }
                }
              }
            };
            // A by-type override cannot repeat `None` or `All` when the default is the same.
            if (default.is_none() && ov.is_none()) || (default.is_all() && ov.is_all()) {
              continue;
            }
            overrides.insert(tid, ov);
          }
          if overrides.is_empty() {
            default
          } else {
            ModelSel::ByType {
              default: Box::new(default),
              overrides,
            }
          }
        }
      }
    }
    SelTarget::Unknown => ModelSel::All,
  }
}

/// Generates a non-None, non-All sub-selector (falls back to `All` when no proper subset exists).
fn gen_sub_sel(
  reg: &SchemaRegistry,
  target: SelTarget,
  depth: usize,
  allow_unknown: bool,
  rng: &mut Rng<'_>,
) -> ModelSel {
  let candidate = gen_sel(reg, target, depth, allow_unknown, rng);
  if candidate.is_none() || candidate.is_all() {
    // Try constructing a 1-place selector if target is a message/union.
    match target {
      SelTarget::Message(sid) => {
        let fields = &reg.message(sid).fields;
        if let Some(f) = fields.get(rng.next_usize(fields.len())) {
          let mut m = BTreeMap::new();
          m.insert(f.place, ModelSel::All);
          return ModelSel::Places(m);
        }
      }
      SelTarget::Union(uid) => {
        let members = &reg.union(uid).members;
        if let Some(&(_, place, _)) = members.get(rng.next_usize(members.len())) {
          let mut m = BTreeMap::new();
          m.insert(place, ModelSel::All);
          return ModelSel::Places(m);
        }
      }
      SelTarget::Interface(iid) => {
        let common = reg.message(reg.interface(iid).common);
        if let Some(f) = common.fields.first() {
          let mut m = BTreeMap::new();
          m.insert(f.place, ModelSel::All);
          return ModelSel::Places(m);
        }
      }
      _ => {}
    }
    ModelSel::All
  } else {
    candidate
  }
}

/// Generates a targeted single-fault or multi-fault mutation of a valid message body for a given
/// schema, exercising all refusal classes.
pub fn mutate_wire(valid: &[u8], kind: FamilyKind, rng: &mut Rng<'_>) -> Vec<u8> {
  match rng.next_usize(18) {
    0 => {
      // Prefix truncation
      if valid.is_empty() {
        vec![0x08]
      } else {
        let cut = rng.next_usize(valid.len());
        valid[..cut].to_vec()
      }
    }
    1 => {
      // Single byte flip
      let mut out = valid.to_vec();
      if out.is_empty() {
        out.push(0x80);
      } else {
        let i = rng.next_usize(out.len());
        out[i] ^= 1u8 << rng.next_usize(8);
      }
      out
    }
    2 => {
      // Tag 0 (InvalidTag)
      let mut out = vec![0x00, 0x01];
      out.extend_from_slice(valid);
      out
    }
    3 => {
      // Overlong varint on unknown tag 99
      let mut out = valid.to_vec();
      encode_varint32((99 << 3) | (WireType::Varint as u32), &mut out);
      out.extend_from_slice(&[0x80, 0x00]);
      out
    }
    4 => {
      // Overflow 64-bit varint on unknown tag 99
      let mut out = valid.to_vec();
      encode_varint32((99 << 3) | (WireType::Varint as u32), &mut out);
      out.extend_from_slice(&[0xff; 9]);
      out.push(0x02);
      out
    }
    5 => {
      // Extended code 0 (InvalidExtension)
      let mut out = valid.to_vec();
      encode_varint32((1 << 3) | (WireType::Extended as u32), &mut out);
      out.extend_from_slice(&[0x00, 0x00]);
      out
    }
    6 => {
      // Null with non-zero length (InvalidExtension)
      let mut out = valid.to_vec();
      encode_varint32((2 << 3) | (WireType::Extended as u32), &mut out);
      encode_varint32(EXT_NULL, &mut out);
      out.extend_from_slice(&[0x01, 0xaa]);
      out
    }
    7 => {
      // NullElement with non-zero length (InvalidExtension)
      let mut out = valid.to_vec();
      encode_varint32((3 << 3) | (WireType::Extended as u32), &mut out);
      encode_varint32(EXT_NULL_ELEMENT, &mut out);
      out.extend_from_slice(&[0x01, 0x00]);
      out
    }
    8 => {
      // NullElement on tag 1 (often scalar or non-null list -> UnexpectedNullElement)
      let mut out = valid.to_vec();
      encode_varint32((1 << 3) | (WireType::Extended as u32), &mut out);
      encode_varint32(EXT_NULL_ELEMENT, &mut out);
      out.push(0x00);
      out
    }
    9 => {
      // Duplicate valid body concatenated (DuplicateField / MixedDelivery / merge)
      let mut out = valid.to_vec();
      out.extend_from_slice(valid);
      out
    }
    10 => {
      // Unknown tag with valid payload (tests lenient skip vs ERR_ON_UNKNOWN)
      let mut out = valid.to_vec();
      let wt = WireType::from_bits(rng.next_u8());
      encode_varint32((500 << 3) | (wt as u32), &mut out);
      match wt {
        WireType::Varint => encode_varint64(42, &mut out),
        WireType::Fixed32 => out.extend_from_slice(&[1, 2, 3, 4]),
        WireType::Fixed64 => out.extend_from_slice(&[1; 8]),
        WireType::Fixed128 => out.extend_from_slice(&[2; 16]),
        WireType::Fixed256 => out.extend_from_slice(&[3; 32]),
        WireType::LengthDelimited | WireType::Packed => out.extend_from_slice(&[2, 0xaa, 0xbb]),
        WireType::Extended => out.extend_from_slice(&[3, 2, 0xde, 0xad]),
      }
      out
    }
    11 => {
      // Lying length on unknown tag 77
      let mut out = valid.to_vec();
      encode_varint32((77 << 3) | (WireType::LengthDelimited as u32), &mut out);
      encode_varint32(u32::MAX, &mut out);
      out
    }
    12 => {
      // Null record on tag 1 (unknown on User, UnexpectedNull on OrdersArgs, Null on Patch!)
      let mut out = valid.to_vec();
      encode_varint32((1 << 3) | (WireType::Extended as u32), &mut out);
      encode_varint32(EXT_NULL, &mut out);
      out.push(0x00);
      out
    }
    13 => {
      // Corrupt bool / UTF-8 / enum / packed header depending on schema
      match kind {
        FamilyKind::User => vec![0x08, 0x01, 0x12, 0x02, 0xff, 0xfe, 0x20, 0x01],
        FamilyKind::Scalars => vec![
          0x10, 0x00, 0x31, 0, 0, 0, 0, 0, 0, 0, 0, 0x40, 0x09, // unknown closed enum 9
          0x52, 0x00, 0x5c, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0x81, 0x01, 0, 0, 0, 0,
          0, 0, 0, 0,
        ],
        FamilyKind::Sample => {
          // Packed list with lying count u32::MAX on tag 3
          vec![
            0x08, 0x01, 0x1b, 0x05, 0xff, 0xff, 0xff, 0xff, 0x0f, 0x2b, 0x01, 0x00, 0x33, 0x01,
            0x00, 0x3b, 0x01, 0x00, 0x40, 0x00,
          ]
        }
        FamilyKind::Media | FamilyKind::ClosedMedia | FamilyKind::Node => {
          // Member/type id 0 -> InvalidTag
          vec![0x00, 0x08, 0x01]
        }
        _ => {
          let mut out = valid.to_vec();
          out.push(0x00);
          out
        }
      }
    }
    14 => {
      // Packed null-bitmap corruption on nullable list fields
      match kind {
        FamilyKind::Sample => {
          // tag 4 ([string]), header=1 (NullsInEmptyContainer) or NoNullInBitmap
          let mut out = valid.to_vec();
          out.extend_from_slice(&[0x23, 0x01, 0x01]);
          out
        }
        FamilyKind::PageU32 => {
          // tag 1 ([u32]), header=3 (count=1, nulls), bitmap=0x02 (NonZeroBitmapPadding)
          vec![
            0x0b, 0x06, 0x03, 0x02, 0, 0, 0, 0, 0x18, 0x01, 0x23, 0x01, 0x00,
          ]
        }
        FamilyKind::PageListStr => {
          // Stream element on PackedOnly type-param field tag 2 -> UnexpectedElement!
          vec![
            0x0b, 0x01, 0x00, 0x12, 0x01, b'a', 0x1b, 0x01, 0x00, 0x23, 0x01, 0x00,
          ]
        }
        _ => {
          let mut out = valid.to_vec();
          if !out.is_empty() {
            let idx = rng.next_usize(out.len());
            out[idx] = 0xff;
          }
          out
        }
      }
    }
    15 => {
      // Streamed map invalid entry (missing key, reversed order, extra field)
      match kind {
        FamilyKind::Sample => {
          // tag 5 (counts map): value before key
          vec![
            0x08, 0x01, 0x1b, 0x01, 0x00, 0x2a, 0x05, 0x10, 0x01, 0x0a, 0x01, b'a', 0x33, 0x01,
            0x00, 0x3b, 0x01, 0x00, 0x40, 0x01,
          ]
        }
        FamilyKind::Thread => {
          // tag 7 (by_nick map): missing value when non-null
          let mut out = valid.to_vec();
          out.extend_from_slice(&[0x3a, 0x03, 0x0a, 0x01, b'k']);
          out
        }
        _ => {
          let len = rng.next_usize(24);
          rng.next_bytes(len)
        }
      }
    }
    16 => {
      // Duplicate set element or duplicate map key
      match kind {
        FamilyKind::Sample => {
          // tag 6 (Set<u32>): [1, 1]
          vec![
            0x08, 0x01, 0x1b, 0x01, 0x00, 0x2b, 0x01, 0x00, 0x33, 0x09, 0x02, 1, 0, 0, 0, 1, 0, 0,
            0, 0x3b, 0x01, 0x00, 0x40, 0x00,
          ]
        }
        FamilyKind::ClosedMedia => {
          // Closed union unknown member 7
          vec![0x07, 0x08, 0x01]
        }
        FamilyKind::Node => {
          // Node with type_id = 300 (Alpha) missing required field `extra`
          let mut out = Vec::new();
          encode_varint32(NODE_ALPHA_ID, &mut out);
          out.extend_from_slice(&[0x08, 0x01, 0x18, 0x02]);
          out
        }
        _ => {
          let len = rng.next_usize(20);
          rng.next_bytes(len)
        }
      }
    }
    _ => {
      // Pure random bytes
      let len = rng.next_usize(32);
      rng.next_bytes(len)
    }
  }
}

/// Builds a deeply nested `Comment` (via `quoted` field tag 5) of exact nesting depth `depth`.
pub fn build_deep_comment(depth: usize) -> Vec<u8> {
  // Innermost comment: id=1, text="", marks=[], replies=[]
  let mut body = vec![0x08, 0x01, 0x12, 0x00, 0x1b, 0x01, 0x00, 0x23, 0x01, 0x00];
  for _ in 0..depth {
    let mut parent = vec![0x08, 0x01, 0x12, 0x00, 0x1b, 0x01, 0x00, 0x23, 0x01, 0x00];
    // tag 5, LengthDelimited = (5 << 3) | 2 = 42 = 0x2a
    parent.push(0x2a);
    encode_varint32(u32::try_from(body.len()).unwrap(), &mut parent);
    parent.extend_from_slice(&body);
    body = parent;
  }
  body
}

/// Builds a deeply nested `Tree<Option<u32>>` (via `next` field tag 3) of exact depth `depth`.
pub fn build_deep_tree(depth: usize) -> Vec<u8> {
  // Innermost tree: kids=[] (tag 2 packed = 0x13 0x01 0x00)
  let mut body = vec![0x13, 0x01, 0x00];
  for _ in 0..depth {
    let mut parent = vec![0x13, 0x01, 0x00];
    // tag 3, LengthDelimited = (3 << 3) | 2 = 26 = 0x1a
    parent.push(0x1a);
    encode_varint32(u32::try_from(body.len()).unwrap(), &mut parent);
    parent.extend_from_slice(&body);
    body = parent;
  }
  body
}

/// Builds a deeply nested `CommentSelector` (through place 4 `quoted`) of exact depth `depth`.
pub fn build_deep_comment_selector(depth: usize) -> Vec<u8> {
  // Place 4 with sub-selector: 4 * (1 << 4) + 1 = 65 = 0x41, sub_mask = 0x01
  let mut out = Vec::with_capacity(depth * 2 + 1);
  for _ in 0..depth {
    out.push(0x41);
    out.push(0x01);
  }
  // Leaf selector: place 0 whole = 0x02
  out.push(0x02);
  out
}

/// Generates a valid `ModelVal` for the given [`FamilyKind`].
pub fn gen_family_val(schemas: &FamilySchemas, kind: FamilyKind, rng: &mut Rng<'_>) -> ModelVal {
  match kind {
    FamilyKind::User => ModelVal::Message(gen_msg(&schemas.reg, schemas.user, 0, rng)),
    FamilyKind::Scalars => ModelVal::Message(gen_msg(&schemas.reg, schemas.scalars, 0, rng)),
    FamilyKind::Sample => ModelVal::Message(gen_msg(&schemas.reg, schemas.sample, 0, rng)),
    FamilyKind::Comment => ModelVal::Message(gen_msg(&schemas.reg, schemas.comment, 0, rng)),
    FamilyKind::Thread => ModelVal::Message(gen_msg(&schemas.reg, schemas.thread, 0, rng)),
    FamilyKind::PageU32 => ModelVal::Message(gen_msg(&schemas.reg, schemas.page_u32, 0, rng)),
    FamilyKind::PageStr => ModelVal::Message(gen_msg(&schemas.reg, schemas.page_str, 0, rng)),
    FamilyKind::PageListStr => {
      ModelVal::Message(gen_msg(&schemas.reg, schemas.page_list_str, 0, rng))
    }
    FamilyKind::PageUser => ModelVal::Message(gen_msg(&schemas.reg, schemas.page_user, 0, rng)),
    FamilyKind::TreeU32 => ModelVal::Message(gen_msg(&schemas.reg, schemas.tree_u32, 0, rng)),
    FamilyKind::Event => ModelVal::Message(gen_msg(&schemas.reg, schemas.event, 0, rng)),
    FamilyKind::OrdersArgs => ModelVal::Message(gen_msg(&schemas.reg, schemas.orders_args, 0, rng)),
    FamilyKind::Patch => ModelVal::Message(gen_msg(&schemas.reg, schemas.patch, 0, rng)),
    FamilyKind::Media => {
      let (member, body) = gen_union(&schemas.reg, schemas.media, 0, rng);
      ModelVal::Union { member, body }
    }
    FamilyKind::ClosedMedia => {
      let (member, body) = gen_union(&schemas.reg, schemas.closed_media, 0, rng);
      ModelVal::Union { member, body }
    }
    FamilyKind::Node => {
      let (type_id, body) = gen_interface(&schemas.reg, schemas.node, 0, rng);
      ModelVal::Interface { type_id, body }
    }
  }
}

/// Generates a random selector (valid or mutated invalid) for selector refusal tests.
pub fn mutate_selector(valid: &[u8], kind: FamilyKind, rng: &mut Rng<'_>) -> Vec<u8> {
  match rng.next_usize(12) {
    0 => Vec::new(),
    1 => {
      if valid.is_empty() {
        vec![0x80]
      } else {
        valid[..rng.next_usize(valid.len())].to_vec()
      }
    }
    2 => {
      let mut out = valid.to_vec();
      out.push(0x00); // trailing byte
      out
    }
    3 => vec![0x86, 0x00],       // overlong row
    4 => vec![0x05, 0x00],       // zero second row
    5 => vec![0x05, 0x02],       // second row past selected count
    6 => vec![0x05, 0x01, 0x00], // sub-selector Nothing or on leaf
    7 => vec![0x05, 0x01, 0x01], // sub-selector Everything
    8 => vec![0x03, 0x02],       // by-type with 0 types
    9 => {
      // Interface by-type with id=0 or duplicate or redundant all/none
      if kind == FamilyKind::Node {
        match rng.next_usize(4) {
          0 => vec![0x07, 0x00, 0x02, 0x04],
          1 => vec![0x0b, 0x05, 0x00, 0x02, 0x04, 0x06],
          2 => vec![0x07, 0x05, 0x01, 0x01],
          _ => {
            let mut v = vec![0x07];
            encode_varint32(NODE_BETA_ID, &mut v);
            v.extend_from_slice(&[0x00, 0x00]);
            v
          }
        }
      } else {
        vec![0x07, 0x05, 0x02, 0x04] // by-type on non-interface
      }
    }
    10 => {
      let mut out = valid.to_vec();
      if !out.is_empty() {
        let i = rng.next_usize(out.len());
        out[i] ^= 1u8 << rng.next_usize(8);
      }
      out
    }
    _ => {
      let len = rng.next_usize(16);
      rng.next_bytes(len)
    }
  }
}
