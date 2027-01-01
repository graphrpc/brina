//! Reads any bytes as the selectors of `User`, `Thread`, `Comment` and `Node`.
//!
//! What is taken holds to four things. The report of what is not known is never longer than the input.
//! Read by the same type, the report is nothing that is known, and its report is itself. For a message
//! selector where the report is none, what is written is the input, byte for byte; for a by-type
//! interface selector, writing and reading back yields the same selector with no report and identical
//! bytes. Where the report is not none, what is written differs from the input and reads back cleanly.

#![no_main]

use core::fmt::Debug;

use brina_family::{
  comment::CommentSelector, node_selector::NodeSelector, thread::ThreadSelector, user::UserSelector,
};
use brina_proto::sheer::{
  Context,
  selector::{self, ReadSelector},
};
use libfuzzer_sys::fuzz_target;

fn read<S: ReadSelector + PartialEq + Debug>(input: &[u8], exact_when_none: bool) {
  let context = Context::default();
  let Ok((sel, unknown)) = selector::decode::<S>(input, &context) else {
    return;
  };
  let report = unknown.as_bytes();
  assert!(report.len() <= input.len());
  let written = selector::to_vec(&sel).unwrap();

  let (of_the_report, again) = selector::decode::<S>(report, &context).unwrap();
  assert_eq!(selector::to_vec(&of_the_report).unwrap(), [0]);
  assert_eq!(again.as_bytes(), report);

  if unknown.is_none() && exact_when_none {
    assert_eq!(written, input);
  } else {
    if !unknown.is_none() {
      assert_ne!(written, input);
    }
    let (read, rest) = selector::decode::<S>(&written, &context).unwrap();
    assert!(rest.is_none());
    if unknown.is_none() {
      assert_eq!(read, sel);
    }
    assert_eq!(selector::to_vec(&read).unwrap(), written);
  }
}

fuzz_target!(|input: &[u8]| {
  read::<UserSelector>(input, true);
  read::<ThreadSelector>(input, true);
  read::<CommentSelector>(input, true);
  read::<NodeSelector>(input, false);
});
