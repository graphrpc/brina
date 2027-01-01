#![cfg(not(any(feature = "std", feature = "alloc")))]

use brina_proto::{
  alloc::Global,
  brina::{
    Brina, Context, Out, Reader,
    selector::{self, UnknownPart, WireSelector, by_type::ReadInterface},
  },
  context::DecodeCx,
  error::{DecodeError, DecodeErrorKind},
  selector::Selector,
};

brina_proto::message_selector! {
  tagged pub CommonSelector [] CommonIndex 1 {
    id want_id set_id: () = Id 0,
  }
}

struct Interface {
  common: CommonSelector,
  ids: [u32; 3],
  count: usize,
}

impl ReadInterface<Global> for Interface {
  type Common = CommonSelector;
  fn clear_types(&mut self) {
    self.count = 0;
  }
  fn common_mut(&mut self) -> &mut Self::Common {
    &mut self.common
  }
  fn knows(&self, _id: u32) -> bool {
    false
  }
  fn read_known(
    &mut self,
    _id: u32,
    _r: &mut Reader<'_>,
    _report: &mut UnknownPart<Global>,
    _cx: &mut DecodeCx<'_, Brina, Global>,
  ) -> Result<(), DecodeError> {
    unreachable!()
  }
  fn exclude_unknown(
    &mut self,
    id: u32,
    _all: bool,
    _at: usize,
    _cx: &mut DecodeCx<'_, Brina, Global>,
  ) -> Result<(), DecodeError> {
    self.ids[self.count] = id;
    self.count += 1;
    Ok(())
  }
  fn finish_read(&mut self) {}
  fn mark_reported(&mut self, _id: u32, _reported: bool) {}
  fn reported_ids(&self) -> impl Iterator<Item = u32> {
    core::iter::empty()
  }
  fn normalize(&mut self) {}
}

#[test]
fn failed_interface_read_clears_types_without_alloc() {
  let context = Context::default();
  let allocator = brina_proto::alloc::global();
  let (_, mut report) = selector::decode_in::<(), _>(&[1], &context, allocator).unwrap();
  let mut cx = DecodeCx::new_in(&context, allocator);
  let mut interface = Interface {
    common: CommonSelector::ALL,
    ids: [0; 3],
    count: 0,
  };
  let mut reader = Reader::new(&[0x0f, 5, 1, 1, 2, 0, 0]);
  let error = selector::by_type::read_interface(&mut interface, &mut reader, &mut report, &mut cx)
    .unwrap_err();
  assert_eq!(
    (error.kind(), error.offset()),
    (DecodeErrorKind::UnexpectedEnd, 7)
  );
  assert_eq!(interface.count, 0);
  assert!(interface.common.is_none());
  let mut bytes = [0; 4];
  let written = Out::fill(&mut bytes[..], |out| interface.common.write(out)).unwrap();
  assert_eq!(written, [0]);
}
