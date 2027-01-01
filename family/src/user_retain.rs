//! Conditions that narrow a user selection.
use super::{UserIndex, UserSelector};
use brina_proto::sheer::fetch::{self, More, Nil, RetainJoin, Retains, Runs};
use core::future::Future;

impl fetch::RetainField<UserSelector> for UserIndex {
  fn remove(&self, selector: &mut UserSelector) {
    selector.remove(*self);
  }
}

/// A selection and the conditions that may remove its fields.
#[must_use]
pub struct UserRetain<P = Nil> {
  selector: UserSelector,
  pending: P,
}

macro_rules! condition {
  ($name:ident, $index:ident) => {
    impl UserSelector {
      #[doc = "Queues a condition for this field if it was requested."]
      pub fn $name<E, F: Future<Output = Result<bool, E>>>(
        self,
        future: F,
      ) -> UserRetain<More<Nil, F, bool, UserIndex>> {
        UserRetain {
          selector: self,
          pending: Nil,
        }
        .$name(future)
      }
    }
    impl<P> UserRetain<P> {
      #[doc = "Queues a condition for this field if it was requested."]
      pub fn $name<E, F: Future<Output = Result<bool, E>>>(
        self,
        future: F,
      ) -> UserRetain<More<P, F, bool, UserIndex>> {
        let index = UserIndex::$index;
        let enabled = self.selector.contains(index);
        UserRetain {
          selector: self.selector,
          pending: fetch::more_if(self.pending, future, index, enabled),
        }
      }
    }
  };
}
condition!(retain_id, Id);
condition!(retain_name, Name);
condition!(retain_nick, Nick);
condition!(retain_admin, Admin);

impl<P> UserRetain<P> {
  /// Runs the requested conditions together and returns a narrower selection.
  /// An error drops the other conditions before it is returned.
  pub fn join<E>(self) -> RetainJoin<UserSelector, P, E>
  where
    P: Runs<E> + Retains<UserSelector>,
  {
    fetch::retain_join(self.selector, self.pending)
  }
}
