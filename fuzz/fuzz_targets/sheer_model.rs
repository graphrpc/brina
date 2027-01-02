//! Differential fuzz target comparing `swan-proto` and `swan-family` against the clean-room
//! reference model on structured random messages/selectors, raw wire bodies, and raw selectors.

#![no_main]

#[path = "../../family/tests/sheer_common/mod.rs"]
mod sheer_common;

use libfuzzer_sys::fuzz_target;
use sheer_common::{
  bridge::{verify_roundtrip_and_projection, verify_selector_agreement, verify_wire_agreement},
  model::{DecodeOpts, ModelPolicy},
  schemas::{FamilyKind, FamilySchemas},
  synth::{Rng, gen_family_val, gen_sel},
};
use std::sync::OnceLock;

static SCHEMAS: OnceLock<FamilySchemas> = OnceLock::new();

fuzz_target!(|data: &[u8]| {
  let [mode, kind_byte, flags, rest @ ..] = data else {
    return;
  };
  let schemas = SCHEMAS.get_or_init(FamilySchemas::build);
  let kind = FamilyKind::from_index(usize::from(*kind_byte));

  match mode % 3 {
    0 => {
      // Structured generation: valid random value + valid random selector -> exact octet, decode,
      // and projection agreement across canonical and alternate deliveries.
      let mut rng = Rng::from_bytes(rest);
      let val = gen_family_val(schemas, kind, &mut rng);
      let sel = gen_sel(&schemas.reg, kind.sel_target(schemas), 0, false, &mut rng);
      verify_roundtrip_and_projection(schemas, kind, &val, &sel);
    }
    1 => {
      // Arbitrary wire bytes under selected policy and unknown-field mode -> accept/refuse and
      // canonical re-encode agreement on whole and partial shapes.
      let policy = match flags % 3 {
        0 => ModelPolicy::Refuse,
        1 => ModelPolicy::LastWins,
        _ => ModelPolicy::ProtobufMerge,
      };
      let err_on_unknown = (*flags & 0x08) != 0;
      let seed = [*flags, *kind_byte];
      let mut rng = Rng::from_bytes(&seed);
      let sel = gen_sel(&schemas.reg, kind.sel_target(schemas), 0, false, &mut rng);
      let opts = DecodeOpts {
        policy,
        err_on_unknown,
        ..DecodeOpts::default()
      };
      verify_wire_agreement(schemas, kind, rest, &sel, opts);
    }
    _ => {
      // Arbitrary selector bytes -> exact accept/refuse, known selector, and unknown report match.
      verify_selector_agreement(schemas, kind, rest);
    }
  }
});
