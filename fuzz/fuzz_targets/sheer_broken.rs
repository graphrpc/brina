//! Broken-input fuzz target across all 16 `swan-family` schemas and selectors under a counting
//! allocator, asserting no panics, bounded live memory, and error offsets within the input.

#![no_main]

mod counting;
#[path = "../../family/tests/sheer_common/mod.rs"]
mod sheer_common;

use libfuzzer_sys::fuzz_target;
use sheer_common::{
  bridge::{exercise_broken_body, exercise_broken_selector},
  schemas::FamilyKind,
};
use swan_proto::{
  context::{Common, DuplicateFieldPolicy},
  limits::Limits,
  sheer::{Context, Flags},
};

const MEMORY: usize = 16 << 10;

fuzz_target!(|data: &[u8]| {
  let [kind_byte, flags, sel_len, rest @ ..] = data else {
    return;
  };
  let kind = FamilyKind::from_index(usize::from(*kind_byte));
  let policy = match flags % 3 {
    0 => DuplicateFieldPolicy::Refuse,
    1 => DuplicateFieldPolicy::LastWins,
    _ => DuplicateFieldPolicy::ProtobufMerge,
  };
  let mut cx = Context::default().with_common(
    Common::default()
      .with_duplicates(policy)
      .with_limits(Limits::DEFAULT.with_element_memory(MEMORY)),
  );
  if (*flags & 0x08) != 0 {
    cx = cx.with_flag(Flags::ERR_ON_UNKNOWN);
  }

  let split = usize::from(*sel_len).min(rest.len());
  let (sel, body) = rest.split_at(split);

  let ((), most_body) = counting::most_alive(|| {
    exercise_broken_body(kind, body, if sel.is_empty() { &[0x01] } else { sel }, &cx);
  });
  assert!(most_body <= 2 * MEMORY, "body live memory {most_body}");

  let ((), most_sel) = counting::most_alive(|| {
    exercise_broken_selector(kind, sel, &cx);
  });
  assert!(most_sel <= 2 * MEMORY, "selector live memory {most_sel}");

  // Also test one strict prefix cut derived from the flags byte.
  if !body.is_empty() {
    let cut = (usize::from(*flags) * 7) % body.len();
    let ((), most_prefix) = counting::most_alive(|| {
      exercise_broken_body(kind, &body[..cut], &[0x01], &cx);
    });
    assert!(
      most_prefix <= 2 * MEMORY,
      "prefix live memory {most_prefix}"
    );
  }
});
