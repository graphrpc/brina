//! Conditions that narrow a sheet selection.
use super::{SheetIndex, SheetSelector};
use brina_proto::{
  alloc::Allocator,
  brina::fetch::{self, More, Nil, RetainJoin, Retains, Runs},
  selector::Selector,
};
use core::future::Future;

impl<S: Selector, A: Allocator + Clone> fetch::RetainField<SheetSelector<S, A>> for SheetIndex {
  fn remove(&self, selector: &mut SheetSelector<S, A>) {
    selector.remove(*self);
  }
}

/// A selection and the conditions that may remove its fields.
#[must_use]
pub struct SheetRetain<S: Selector, A: Allocator + Clone, P = Nil> {
  selector: SheetSelector<S, A>,
  pending: P,
}

macro_rules! condition {
  ($name:ident, $index:ident) => {
    impl<S: Selector, A: Allocator + Clone> SheetSelector<S, A> {
      #[doc = "Queues a condition for this field if it was requested."]
      pub fn $name<E, F: Future<Output = Result<bool, E>>>(
        self,
        future: F,
      ) -> SheetRetain<S, A, More<Nil, F, bool, SheetIndex>> {
        SheetRetain {
          selector: self,
          pending: Nil,
        }
        .$name(future)
      }
    }
    impl<S: Selector, A: Allocator + Clone, P> SheetRetain<S, A, P> {
      #[doc = "Queues a condition for this field if it was requested."]
      pub fn $name<E, F: Future<Output = Result<bool, E>>>(
        self,
        future: F,
      ) -> SheetRetain<S, A, More<P, F, bool, SheetIndex>> {
        let index = SheetIndex::$index;
        let enabled = self.selector.contains(index);
        SheetRetain {
          selector: self.selector,
          pending: fetch::more_if(self.pending, future, index, enabled),
        }
      }
    }
  };
}
condition!(retain_items, Items);
condition!(retain_maybe, Maybe);
condition!(retain_first, First);
condition!(retain_feed, Feed);

impl<S: Selector, A: Allocator + Clone, P> SheetRetain<S, A, P> {
  /// Runs the requested conditions together and returns a narrower selection.
  /// An error drops the other conditions before it is returned.
  pub fn join<E>(self) -> RetainJoin<SheetSelector<S, A>, P, E>
  where
    P: Runs<E> + Retains<SheetSelector<S, A>>,
  {
    fetch::retain_join(self.selector, self.pending)
  }
}
