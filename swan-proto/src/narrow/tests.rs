#[cfg(not(feature = "std"))]
extern crate std;

use std::string::ToString;

use super::*;
use crate::{error::Edited, limits::Limits};

crate::message_selector! {
  /// Of a message with two numbers.
  InnerSelector [] InnerIndex 1 {
    x want_x set_x: () = X 0,
    y want_y set_y: () = Y 1,
  }
}

crate::message_selector! {
  /// Of a message with a number, and a message.
  OuterSelector [] OuterIndex 1 {
    id want_id set_id: () = Id 0,
    inner want_inner set_inner: InnerSelector = Inner 1,
  }
}

#[derive(Debug, Clone, PartialEq)]
struct PartialInner {
  x: Option<u32>,
  y: Option<u32>,
}

#[derive(Debug, Clone, PartialEq)]
struct PartialOuter {
  id: Option<u32>,
  inner: Option<PartialInner>,
  /// Set by a setter, which this message does not have.
  edited: bool,
}

impl Keep<InnerSelector> for PartialInner {
  fn keep(&mut self, sel: &InnerSelector, budget: &mut Budget) -> Result<(), KeepError> {
    keep_field(&mut self.x, sel.want_x(), budget)?;
    keep_field(&mut self.y, sel.want_y(), budget)
  }
}

impl Keep<OuterSelector> for PartialOuter {
  fn keep(&mut self, sel: &OuterSelector, budget: &mut Budget) -> Result<(), KeepError> {
    if self.edited {
      return Err(Edited.into());
    }
    keep_field(&mut self.id, sel.want_id(), budget)?;
    keep_field(&mut self.inner, sel.want_inner(), budget)
  }
}

const OUTER: PartialOuter = PartialOuter {
  id: Some(1),
  inner: Some(PartialInner {
    x: Some(2),
    y: Some(3),
  }),
  edited: false,
};

fn inner(part: InnerSelector) -> OuterSelector {
  let mut sel = OuterSelector::NONE;
  sel.set_inner(part).unwrap();
  sel
}

#[test]
fn narrowed() {
  let x = inner(InnerSelector::of(&[InnerIndex::X]));
  let y = inner(InnerSelector::of(&[InnerIndex::Y]));
  let only_x = PartialOuter {
    id: None,
    inner: Some(PartialInner {
      x: Some(2),
      y: None,
    }),
    edited: false,
  };
  let all = &OuterSelector::ALL;
  assert_eq!(narrow(OUTER, all, all, &mut Budget::default()), Ok(OUTER));
  assert_eq!(
    narrow(OUTER, all, &x, &mut Budget::default()),
    Ok(only_x.clone())
  );

  let id = OuterSelector::of(&[OuterIndex::Id]);
  let part = narrow(OUTER, all, &id, &mut Budget::default()).unwrap();
  assert_eq!((part.id, part.inner), (Some(1), None));

  // More than there was: another part, a whole field, or what a later version adds.
  let every = OuterSelector::of(&[OuterIndex::Id, OuterIndex::Inner]);
  for (had, want) in [(&x, &y), (&x, &id), (&x, &every), (&every, all)] {
    let refused = narrow(only_x.clone(), had, want, &mut Budget::default()).unwrap_err();
    assert_eq!(refused.kind(), NotNarrowedKind::MoreWanted);
    assert_eq!(
      refused.to_string(),
      "more is wanted than the shape was read through"
    );
    assert_eq!(refused.into_shape(), only_x);
  }
}

#[test]
fn a_shape_that_was_changed() {
  let mut outer = OUTER;
  outer.edited = true;
  let id = OuterSelector::of(&[OuterIndex::Id]);
  let refused = narrow(
    outer.clone(),
    &OuterSelector::ALL,
    &id,
    &mut Budget::default(),
  )
  .unwrap_err();
  assert_eq!(refused.kind(), NotNarrowedKind::Edited(Edited));
  assert_eq!(refused.to_string(), Edited.to_string());
  assert_eq!(refused.into_shape(), outer);
}

#[test]
fn a_field_that_is_completed() {
  let budget = &mut Budget::new(Limits::DEFAULT.with_element_memory(0));
  assert_eq!(complete_field::<u32, _>(Some(7), "Outer.id", budget), Ok(7));
  assert_eq!(
    complete_field::<u32, _>(None, "Outer.id", budget),
    Err(Incomplete::new("Outer.id").into())
  );
  assert_eq!(
    complete_field::<Option<u32>, _>(None, "Outer.id", budget),
    Ok(None)
  );
  assert_eq!(
    complete_field::<Option<u32>, _>(Some(7), "Outer.id", budget),
    Ok(Some(7))
  );
}

#[test]
fn presence_keep_and_complete() {
  let budget = &mut Budget::new(Limits::DEFAULT.with_element_memory(0));
  assert_eq!(
    into_partial_presence::<u32, _>(Presence::Absent, budget),
    Ok(Presence::Absent)
  );
  assert_eq!(
    into_partial_presence::<u32, _>(Presence::Null, budget),
    Ok(Presence::Null)
  );
  assert_eq!(
    into_partial_presence::<u32, _>(Presence::Value(7), budget),
    Ok(Presence::Value(7))
  );
  assert_eq!(
    complete_presence::<u32, _>(Presence::Absent, budget),
    Ok(Presence::Absent)
  );
  assert_eq!(
    complete_presence::<u32, _>(Presence::Null, budget),
    Ok(Presence::Null)
  );
  assert_eq!(
    complete_presence::<u32, _>(Presence::Value(7), budget),
    Ok(Presence::Value(7))
  );

  // `Want::None` clears `Presence::Null` and `Presence::Value` alike to `Presence::Absent`.
  let mut cleared = Presence::<PartialInner>::Null;
  keep_presence(&mut cleared, Want::None, budget).unwrap();
  assert_eq!(cleared, Presence::Absent);

  let mut kept_null = Presence::<PartialInner>::Null;
  let only_x = InnerSelector::of(&[InnerIndex::X]);
  keep_presence(&mut kept_null, Want::Part(&only_x), budget).unwrap();
  assert_eq!(kept_null, Presence::Null);

  let mut value = Presence::Value(PartialInner {
    x: Some(2),
    y: Some(3),
  });
  keep_presence(&mut value, Want::Part(&only_x), budget).unwrap();
  assert_eq!(
    value,
    Presence::Value(PartialInner {
      x: Some(2),
      y: None,
    })
  );
  keep_presence(&mut value, Want::None, budget).unwrap();
  assert_eq!(value, Presence::Absent);

  let mut leaf = Presence::Null;
  keep_presence_leaf::<u32>(&mut leaf, Want::All);
  assert_eq!(leaf, Presence::Null);
  keep_presence_leaf::<u32>(&mut leaf, Want::None);
  assert_eq!(leaf, Presence::Absent);
}

#[cfg(any(feature = "std", feature = "alloc"))]
#[test]
fn narrow_shared_and_unshared_slices_under_budget() {
  use std::rc::Rc;
  #[cfg(target_has_atomic = "ptr")]
  use std::sync::Arc;
  use std::vec;

  let only_x = InnerSelector::of(&[InnerIndex::X]);
  let item = || PartialInner {
    x: Some(2),
    y: Some(3),
  };
  let narrowed_item = PartialInner {
    x: Some(2),
    y: None,
  };

  // Unshared `Rc<[R]>` (and `Arc<[R]>`, `Rc<R>`) narrows in place with a zero memory budget.
  let mut zero = Budget::new(Limits::DEFAULT.with_element_memory(0));
  let unshared_rc = Rc::<[PartialInner]>::from([item(), item()]);
  let got = narrow(unshared_rc, &InnerSelector::ALL, &only_x, &mut zero).unwrap();
  assert_eq!(&*got, &[narrowed_item.clone(), narrowed_item.clone()]);

  let unshared_single = Rc::new(item());
  let got = narrow(unshared_single, &InnerSelector::ALL, &only_x, &mut zero).unwrap();
  assert_eq!(*got, narrowed_item);

  #[cfg(target_has_atomic = "ptr")]
  {
    let unshared_arc = Arc::<[PartialInner]>::from([item(), item()]);
    let got = narrow(unshared_arc, &InnerSelector::ALL, &only_x, &mut zero).unwrap();
    assert_eq!(&*got, &[narrowed_item.clone(), narrowed_item.clone()]);
  }

  // Shared `Rc<[R]>` whose copy the budget refuses returns `MemoryLimit`, and retrying the
  // returned shape with enough budget succeeds without losing anything wanted.
  let shared = Rc::<[PartialInner]>::from([item(), item()]);
  let alias = Rc::clone(&shared);
  let slice_cost = 2 * size_of::<PartialInner>()
    + crate::limits::header_and_items::<[usize; 2], PartialInner>(2, 0).unwrap();
  let mut too_small = Budget::new(Limits::DEFAULT.with_element_memory(slice_cost - 1));
  let refused = narrow(shared, &InnerSelector::ALL, &only_x, &mut too_small).unwrap_err();
  assert_eq!(refused.kind(), NotNarrowedKind::MemoryLimit);
  assert_eq!(
    refused.to_string(),
    "the new value takes more memory than the limit allows"
  );
  let returned = refused.into_shape();
  let mut exact = Budget::new(Limits::DEFAULT.with_element_memory(slice_cost));
  let got = narrow(returned, &InnerSelector::ALL, &only_x, &mut exact).unwrap();
  assert_eq!(&*got, &[narrowed_item.clone(), narrowed_item.clone()]);
  assert_eq!(&*alias, &[item(), item()]);

  // Two shared slices in a `Vec`: budget fits the first copy but not the second. The first slice
  // has dropped `y` while nothing wanted is lost, and retrying with a larger budget finishes.
  let first = Rc::<[PartialInner]>::from([item()]);
  let first_alias = Rc::clone(&first);
  let second = Rc::<[PartialInner]>::from([item()]);
  let second_alias = Rc::clone(&second);
  let one_cost = size_of::<PartialInner>()
    + crate::limits::header_and_items::<[usize; 2], PartialInner>(1, 0).unwrap();
  let mut enough_for_one = Budget::new(Limits::DEFAULT.with_element_memory(one_cost));
  let refused = narrow(
    vec![first, second],
    &InnerSelector::ALL,
    &only_x,
    &mut enough_for_one,
  )
  .unwrap_err();
  assert_eq!(refused.kind(), NotNarrowedKind::MemoryLimit);
  let partial = refused.into_shape();
  assert_eq!(&*partial[0], core::slice::from_ref(&narrowed_item));
  assert_eq!(&*partial[1], core::slice::from_ref(&item()));
  assert_eq!(&*first_alias, core::slice::from_ref(&item()));
  assert_eq!(&*second_alias, core::slice::from_ref(&item()));
  // Retrying needs room only for the second slice because the first is now unique!
  let mut for_second = Budget::new(Limits::DEFAULT.with_element_memory(one_cost));
  let done = narrow(partial, &InnerSelector::ALL, &only_x, &mut for_second).unwrap();
  assert_eq!(&*done[0], core::slice::from_ref(&narrowed_item));
  assert_eq!(&*done[1], core::slice::from_ref(&narrowed_item));

  // Shared single `Rc<R>` and `Arc<R>` also charge before copying and succeed on retry.
  let shared_rc = Rc::new(item());
  let alias_rc = Rc::clone(&shared_rc);
  let single_cost = size_of::<([usize; 2], PartialInner)>();
  let refused = narrow(
    shared_rc,
    &InnerSelector::ALL,
    &only_x,
    &mut Budget::new(Limits::DEFAULT.with_element_memory(single_cost - 1)),
  )
  .unwrap_err();
  assert_eq!(refused.kind(), NotNarrowedKind::MemoryLimit);
  let done = narrow(
    refused.into_shape(),
    &InnerSelector::ALL,
    &only_x,
    &mut Budget::new(Limits::DEFAULT.with_element_memory(single_cost)),
  )
  .unwrap();
  assert_eq!(*done, narrowed_item);
  assert_eq!(*alias_rc, item());

  #[cfg(all(feature = "triomphe_0_1", target_has_atomic = "ptr"))]
  {
    use triomphe_0_1::Arc as TriompheArc;
    let unshared = TriompheArc::<[PartialInner]>::from(vec![item()]);
    let got = narrow(unshared, &InnerSelector::ALL, &only_x, &mut zero).unwrap();
    assert_eq!(&*got, core::slice::from_ref(&narrowed_item));

    let shared = TriompheArc::<[PartialInner]>::from(vec![item(), item()]);
    let alias = TriompheArc::clone(&shared);
    let t_cost = 2 * size_of::<PartialInner>()
      + crate::limits::header_and_items::<usize, PartialInner>(2, 0).unwrap();
    let refused = narrow(
      shared,
      &InnerSelector::ALL,
      &only_x,
      &mut Budget::new(Limits::DEFAULT.with_element_memory(t_cost - 1)),
    )
    .unwrap_err();
    assert_eq!(refused.kind(), NotNarrowedKind::MemoryLimit);
    let done = narrow(
      refused.into_shape(),
      &InnerSelector::ALL,
      &only_x,
      &mut Budget::new(Limits::DEFAULT.with_element_memory(t_cost)),
    )
    .unwrap();
    assert_eq!(&*done, &[narrowed_item.clone(), narrowed_item]);
    assert_eq!(&*alias, &[item(), item()]);
  }
}
