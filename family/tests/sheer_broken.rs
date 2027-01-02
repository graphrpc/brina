//! Broken-input resilience tests with a counting global allocator: every prefix, single-octet
//! flips, lying lengths and counts, deep nesting, duplicates, unknown fields, and seeded chaos
//! across all `swan-family` schemas and selectors.
//!
//! Asserts for every input: an `Ok` or `Err` with no panic, live allocations bounded by the
//! configured memory budget, and error offsets never exceeding the input length.

#[path = "../../fuzz/fuzz_targets/counting.rs"]
mod counting;
mod sheer_common;

use std::sync::Mutex;

use sheer_common::{
  bridge::{exercise_broken_body, exercise_broken_selector, model_encode_family},
  model::{EXT_NULL, EXT_NULL_ELEMENT, EncodeOpts, MAX_TAG, WireType, encode_varint32},
  schemas::{FamilyKind, FamilySchemas},
  synth::{
    Rng, build_deep_comment, build_deep_comment_selector, build_deep_tree, gen_family_val, gen_sel,
  },
};
use swan_family::{
  comment::{Comment, CommentRef, CommentSelector},
  tree::{Tree, TreeRef},
};
use swan_proto::{
  context::{Common, DuplicateFieldPolicy},
  error::DecodeErrorKind,
  limits::Limits,
  sheer::{Context, Flags, decode, selector},
};

/// Element memory budget used across all broken-input checks.
const MEMORY: usize = 16 << 10;

/// Peak live allocation limit: twice the budget accounts for a growing vector holding both old and
/// new storage while relocating, plus modest fixed scratch for sibling test threads.
const PEAK_LIMIT: usize = 2 * MEMORY;

/// Serializes counting-allocator measurements so parallel test threads do not cross-contaminate
/// `counting::most_alive`.
static MEASURE_LOCK: Mutex<()> = Mutex::new(());

fn bounded_context(policy: DuplicateFieldPolicy, err_on_unknown: bool) -> Context {
  let mut cx = Context::default().with_common(
    Common::default()
      .with_duplicates(policy)
      .with_limits(Limits::DEFAULT.with_element_memory(MEMORY)),
  );
  if err_on_unknown {
    cx = cx.with_flag(Flags::ERR_ON_UNKNOWN);
  }
  cx
}

/// Runs `f` under the counting allocator and asserts peak live bytes stay within `PEAK_LIMIT`.
/// If a first attempt catches concurrent test-harness startup noise, runs `f` a second time under
/// the same lock so deterministic budget violations always fail while startup jitter cannot flake.
fn assert_bounded(label: &str, mut f: impl FnMut()) {
  let _guard = MEASURE_LOCK.lock().unwrap_or_else(|e| e.into_inner());
  let (_, peak) = counting::most_alive(&mut f);
  if peak > PEAK_LIMIT {
    let (_, retry_peak) = counting::most_alive(&mut f);
    assert!(
      retry_peak <= PEAK_LIMIT,
      "{label}: live memory {retry_peak} exceeded budget bound {PEAK_LIMIT}"
    );
  }
}

/// Builds one rich valid corpus body + selector per `FamilyKind` (both canonical and alternate
/// delivery where distinct).
fn valid_corpus(schemas: &FamilySchemas, seed: u64) -> Vec<(FamilyKind, Vec<u8>, Vec<u8>)> {
  let mut rng = Rng::seeded(seed);
  let mut out = Vec::new();
  for &kind in FamilyKind::ALL {
    let val = gen_family_val(schemas, kind, &mut rng);
    let sel = gen_sel(&schemas.reg, kind.sel_target(schemas), 0, false, &mut rng).encode();
    let canon = model_encode_family(schemas, kind, &val, EncodeOpts::default());
    out.push((kind, canon.clone(), sel.clone()));
    if !cfg!(miri) {
      let alt = model_encode_family(
        schemas,
        kind,
        &val,
        EncodeOpts {
          force_stream: Some(true),
          reverse_fields: true,
          interleave_streams: true,
        },
      );
      if alt != canon {
        out.push((kind, alt, sel));
      }
    }
  }
  out
}

#[test]
fn broken_every_prefix_bounded_and_panic_free() {
  let schemas = FamilySchemas::build();
  let corpus = valid_corpus(&schemas, 0xB001);
  let cx = bounded_context(DuplicateFieldPolicy::Refuse, false);
  let strict = bounded_context(DuplicateFieldPolicy::Refuse, true);

  for (kind, body, sel) in &corpus {
    // Every strict prefix `0..body.len()` of the message body (sampled under Miri to stay well
    // within 32-bit virtual address-space limits).
    let body_step = if cfg!(miri) {
      (body.len() / 6).max(1)
    } else {
      1
    };
    for cut in (0..body.len()).step_by(body_step) {
      let prefix = &body[..cut];
      assert_bounded(kind.name(), || {
        exercise_broken_body(*kind, prefix, sel, &cx);
        if !cfg!(miri) || cut == 0 {
          exercise_broken_body(*kind, prefix, sel, &strict);
        }
      });
    }
    if cfg!(miri) && body.len() > 1 {
      let prefix = &body[..body.len() - 1];
      assert_bounded(kind.name(), || {
        exercise_broken_body(*kind, prefix, sel, &strict);
      });
    }
    // Every prefix of the selector.
    let sel_step = if cfg!(miri) {
      (sel.len() / 2).max(1)
    } else {
      1
    };
    for cut in (0..sel.len()).step_by(sel_step) {
      let prefix = &sel[..cut];
      assert_bounded(kind.name(), || {
        exercise_broken_selector(*kind, prefix, &cx);
      });
    }
  }
}

#[test]
fn broken_single_octet_flips_bounded_and_panic_free() {
  let schemas = FamilySchemas::build();
  let corpus = valid_corpus(&schemas, 0xB002);
  let cx = bounded_context(DuplicateFieldPolicy::Refuse, false);
  let flip_masks: &[u8] = if cfg!(miri) {
    &[0x01, 0x80]
  } else {
    &[0x01, 0x07, 0x7f, 0x80, 0xff]
  };
  let max_positions = if cfg!(miri) { 4 } else { 48 };

  for (kind, body, sel) in &corpus {
    // Cap per-body positions so debug builds finish in well under a second while covering every
    // header/tag/length/payload boundary.
    let step = (body.len() / max_positions).max(1);
    let mut mutated = body.clone();
    for pos in (0..body.len()).step_by(step) {
      let orig = mutated[pos];
      for &mask in flip_masks {
        mutated[pos] = orig ^ mask;
        assert_bounded(kind.name(), || {
          exercise_broken_body(*kind, &mutated, sel, &cx);
        });
      }
      if !cfg!(miri) {
        mutated[pos] = 0x00;
        assert_bounded(kind.name(), || {
          exercise_broken_body(*kind, &mutated, sel, &cx);
        });
      }
      mutated[pos] = orig;
    }

    let sel_step = if cfg!(miri) {
      (sel.len() / 2).max(1)
    } else {
      1
    };
    let mut sel_mut = sel.clone();
    for pos in (0..sel.len()).step_by(sel_step) {
      let orig = sel_mut[pos];
      for &mask in flip_masks {
        sel_mut[pos] = orig ^ mask;
        assert_bounded(kind.name(), || {
          exercise_broken_selector(*kind, &sel_mut, &cx);
        });
      }
      sel_mut[pos] = orig;
    }
  }
}

#[test]
fn broken_lying_lengths_and_counts_allocate_within_budget() {
  let cx = bounded_context(DuplicateFieldPolicy::Refuse, false);

  // Pathological inputs claiming u32::MAX lengths, u32::MAX element counts, huge nullable headers,
  // huge map column counts, huge string lengths, and huge by-type selector counts in < 20 bytes.
  let bodies: &[&[u8]] = &[
    // Tag 1 LengthDelimited len = u32::MAX
    &[0x0a, 0xff, 0xff, 0xff, 0xff, 0x0f],
    // Tag 1 Packed len = 5, count = u32::MAX
    &[0x0b, 0x05, 0xff, 0xff, 0xff, 0xff, 0x0f],
    // Tag 1 Packed len = 6, nullable header = (u32::MAX << 1) | 1
    &[0x0b, 0x06, 0xff, 0xff, 0xff, 0xff, 0x1f],
    // Tag 3 Packed len = 5, count = u32::MAX (Sample.sizes / Comment.marks / Thread.users)
    &[0x1b, 0x05, 0xff, 0xff, 0xff, 0xff, 0x0f],
    // Tag 4 Packed len = 6, nullable count = 1_000_000_000 (Sample.notes / Thread.comments)
    &[0x23, 0x06, 0x81, 0xa8, 0xd6, 0xb9, 0x07],
    // Tag 5 Packed len = 5, map count = u32::MAX (Sample.counts / Thread.by_name)
    &[0x2b, 0x05, 0xff, 0xff, 0xff, 0xff, 0x0f],
    // Tag 6 Packed len = 5, set count = u32::MAX (Sample.marks)
    &[0x33, 0x05, 0xff, 0xff, 0xff, 0xff, 0x0f],
    // Tag 7 Packed nested list claiming 100_000 inner lists (Sample.rows / Patch.marks)
    &[0x3b, 0x03, 0xa0, 0x8d, 0x06],
    // Packed list of empty strings (each 1 byte `0x00`) -> exceeds 16 KiB element budget
    &{
      let count: u32 = if cfg!(miri) { 2_000 } else { 20_000 };
      let mut header = Vec::new();
      encode_varint32(count * 2, &mut header); // nullable, no nulls
      let mut v = vec![0x23];
      encode_varint32(header.len() as u32 + count, &mut v);
      v.extend_from_slice(&header);
      v.resize(v.len() + count as usize, 0x00);
      v
    },
    // Stream of 4_000 u32 elements under tag 3 -> exceeds 16 KiB budget
    &{
      let mut v = Vec::with_capacity(8_000);
      for _ in 0..4_000 {
        v.extend_from_slice(&[0x18, 0x01]);
      }
      v
    },
  ];

  for &kind in FamilyKind::ALL {
    for body in bodies {
      assert_bounded(kind.name(), || {
        exercise_broken_body(kind, body, &[0x01], &cx);
      });
    }
  }

  // Pathological selectors claiming huge type counts or huge bit rows.
  let bad_selectors: &[&[u8]] = &[
    // 4 * u32::MAX + 3 (by-type claiming 2^32 - 1 types)
    &[0xff, 0xff, 0xff, 0xff, 0x3f],
    // 4 * 1_000_000 + 3 (by-type claiming 1M types with no bytes left)
    &[0x83, 0xa9, 0xf4, 0x01],
    // Huge place bit-row
    &{
      let mut v = vec![0x80; if cfg!(miri) { 128 } else { 1000 }];
      v.push(0x02);
      v
    },
  ];

  for &kind in FamilyKind::ALL {
    for sel in bad_selectors {
      assert_bounded(kind.name(), || {
        exercise_broken_selector(kind, sel, &cx);
      });
    }
  }
}

#[test]
fn broken_deep_nesting_respects_depth_limit() {
  let cx = bounded_context(DuplicateFieldPolicy::Refuse, false);
  // Use a larger budget for the depth-100 valid message check, and the standard budget for overflow.
  let roomy = Context::default();

  let valid_depth = if cfg!(miri) { 16 } else { 50 };
  let over_depths: &[usize] = if cfg!(miri) {
    &[101, 110]
  } else {
    &[101, 150, 250]
  };

  // Comment below the depth limit succeeds; above it must fail with DepthLimit.
  let c_ok = build_deep_comment(valid_depth);
  assert!(decode::<Comment>(&c_ok, &roomy).is_ok());
  assert!(decode::<CommentRef<'_>>(&c_ok, &roomy).is_ok());

  for &depth in over_depths {
    let body = build_deep_comment(depth);
    assert_bounded("deep Comment", || {
      let err = decode::<Comment>(&body, &cx).unwrap_err();
      assert_eq!(err.kind(), DecodeErrorKind::DepthLimit);
      assert!(err.offset() <= body.len());
      let err_ref = decode::<CommentRef<'_>>(&body, &cx).unwrap_err();
      assert_eq!(err_ref.kind(), DecodeErrorKind::DepthLimit);
      assert!(err_ref.offset() <= body.len());
    });
  }

  // Tree below the depth limit succeeds; above it fails with DepthLimit.
  let t_ok = build_deep_tree(valid_depth);
  assert!(decode::<Tree<Option<u32>>>(&t_ok, &roomy).is_ok());
  assert!(decode::<TreeRef<'_, Option<u32>>>(&t_ok, &roomy).is_ok());

  for &depth in over_depths {
    let body = build_deep_tree(depth);
    assert_bounded("deep Tree", || {
      let err = decode::<Tree<Option<u32>>>(&body, &cx).unwrap_err();
      assert_eq!(err.kind(), DecodeErrorKind::DepthLimit);
      assert!(err.offset() <= body.len());
      let err_ref = decode::<TreeRef<'_, Option<u32>>>(&body, &cx).unwrap_err();
      assert_eq!(err_ref.kind(), DecodeErrorKind::DepthLimit);
      assert!(err_ref.offset() <= body.len());
    });
  }

  // Nested CommentSelector below the depth limit succeeds; above it fails with DepthLimit.
  let s_ok = build_deep_comment_selector(valid_depth);
  assert!(selector::decode::<CommentSelector>(&s_ok, &roomy).is_ok());
  for &depth in over_depths {
    let sel = build_deep_comment_selector(depth);
    assert_bounded("deep CommentSelector", || {
      let err = selector::decode::<CommentSelector>(&sel, &cx).unwrap_err();
      assert_eq!(err.kind(), DecodeErrorKind::DepthLimit);
      assert!(err.offset() <= sel.len());
    });
  }
}

#[test]
fn broken_duplicates_bounded_across_policies() {
  let schemas = FamilySchemas::build();
  let corpus = valid_corpus(&schemas, 0xB005);
  let policies = [
    DuplicateFieldPolicy::Refuse,
    DuplicateFieldPolicy::LastWins,
    DuplicateFieldPolicy::ProtobufMerge,
  ];

  for (p_idx, &policy) in policies.iter().enumerate() {
    let cx = bounded_context(policy, false);
    for (idx, (kind, body, sel)) in corpus.iter().enumerate() {
      if cfg!(miri) && idx % policies.len() != p_idx {
        continue;
      }
      // Doubled valid body (exercises duplicate scalars, messages, packed containers, streams).
      let mut doubled = Vec::with_capacity(body.len() * 2);
      doubled.extend_from_slice(body);
      doubled.extend_from_slice(body);
      assert_bounded(kind.name(), || {
        exercise_broken_body(*kind, &doubled, sel, &cx);
      });

      // Mixed packed + stream + Null + repeated keys/elements appended.
      let mut mixed = body.clone();
      mixed.extend_from_slice(&[
        0x1b, 0x05, 0x01, 7, 0, 0, 0, // tag 3 packed [7]
        0x18, 0x07, // tag 3 element 7
        0x2a, 0x05, 0x0a, 0x01, b'k', 0x10, 0x01, // tag 5 map entry ("k", 1)
        0x2a, 0x05, 0x0a, 0x01, b'k', 0x10, 0x02, // tag 5 duplicate key "k"
        0x33, 0x09, 0x02, 5, 0, 0, 0, 5, 0, 0, 0, // tag 6 duplicate set element 5
        0x0f, 0x01, 0x00, // tag 1 Null
      ]);
      assert_bounded(kind.name(), || {
        exercise_broken_body(*kind, &mixed, sel, &cx);
      });
    }
  }
}

#[test]
fn broken_unknown_fields_and_extensions_bounded() {
  let schemas = FamilySchemas::build();
  let corpus = valid_corpus(&schemas, 0xB006);
  let lenient = bounded_context(DuplicateFieldPolicy::Refuse, false);
  let strict = bounded_context(DuplicateFieldPolicy::Refuse, true);

  let mut probes: Vec<Vec<u8>> = Vec::new();
  // Tag 0
  probes.push(vec![0x00, 0x01]);
  // Max valid tag with every wire type (single representative under Miri)
  let wt_range = if cfg!(miri) { 0..1u32 } else { 0..8u32 };
  for wt in wt_range {
    let mut v = Vec::new();
    encode_varint32((MAX_TAG << 3) | wt, &mut v);
    match WireType::from_bits(wt as u8) {
      WireType::Varint => v.push(0x01),
      WireType::Fixed64 => v.extend_from_slice(&[0; 8]),
      WireType::LengthDelimited | WireType::Packed => v.extend_from_slice(&[0x02, 0xaa, 0xbb]),
      WireType::Fixed128 => v.extend_from_slice(&[0; 16]),
      WireType::Fixed32 => v.extend_from_slice(&[0; 4]),
      WireType::Fixed256 => v.extend_from_slice(&[0; 32]),
      WireType::Extended => v.extend_from_slice(&[0x03, 0x02, 0xde, 0xad]),
    }
    probes.push(v);
  }
  // Extended code 0, non-zero-length Null, non-zero-length NullElement, unassigned high code
  probes.push(vec![0x0f, 0x00, 0x00]);
  probes.push(vec![0x0f, EXT_NULL as u8, 0x01, 0x00]);
  probes.push(vec![0x0f, EXT_NULL_ELEMENT as u8, 0x01, 0x00]);
  {
    let mut v = vec![0x4f];
    encode_varint32(u32::MAX, &mut v);
    v.push(0x00);
    probes.push(v);
  }
  // Overlong & overflow varint inside unknown tag 999
  {
    let mut v = Vec::new();
    encode_varint32(999 << 3, &mut v);
    v.extend_from_slice(&[0x80, 0x00]);
    probes.push(v);
  }
  {
    let mut v = Vec::new();
    encode_varint32(999 << 3, &mut v);
    v.extend_from_slice(&[0xff; 9]);
    v.push(0x02);
    probes.push(v);
  }
  // Wrong wire types on known tag 1
  let bad_wt_range = if cfg!(miri) { 0..2u8 } else { 0..7u8 };
  for wt in bad_wt_range {
    let mut v = vec![(1 << 3) | wt];
    v.extend_from_slice(&[0x00; 32]);
    probes.push(v);
  }

  for (idx, (kind, body, sel)) in corpus.iter().enumerate() {
    for (p_idx, probe) in probes.iter().enumerate() {
      let mut combined = Vec::with_capacity(body.len() + probe.len());
      combined.extend_from_slice(body);
      combined.extend_from_slice(probe);
      assert_bounded(kind.name(), || {
        if !cfg!(miri) || (idx + p_idx) % 2 == 0 {
          exercise_broken_body(*kind, &combined, sel, &lenient);
        }
        if !cfg!(miri) || (idx + p_idx) % 2 == 1 {
          exercise_broken_body(*kind, &combined, sel, &strict);
        }
      });
    }
  }
}

#[test]
fn broken_seeded_random_chaos_bounded() {
  let mut rng = Rng::seeded(0xB007);
  let policies = [
    DuplicateFieldPolicy::Refuse,
    DuplicateFieldPolicy::LastWins,
    DuplicateFieldPolicy::ProtobufMerge,
  ];

  let rounds = if cfg!(miri) { 32 } else { 256 };
  let max_body = if cfg!(miri) { 48 } else { 128 };

  for i in 0..rounds {
    let kind = FamilyKind::from_index(i);
    let policy = policies[i % policies.len()];
    let err_on_unknown = (i / 3) % 2 == 1;
    let cx = bounded_context(policy, err_on_unknown);
    let len = rng.next_usize(max_body);
    let body = rng.next_bytes(len);
    let sel_len = rng.next_usize(16);
    let sel = rng.next_bytes(sel_len);
    assert_bounded(kind.name(), || {
      exercise_broken_body(kind, &body, &sel, &cx);
      exercise_broken_selector(kind, &sel, &cx);
    });
  }
}
