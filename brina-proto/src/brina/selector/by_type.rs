//! Reading the by-type form of an interface selector.

use super::{Head, ReadSelector, UnknownPart, count_types, head, invalid, pass_over};
use crate::{
  alloc::Allocator,
  brina::{Brina, Reader},
  context::DecodeCx,
  error::{DecodeError, DecodeErrorKind, MergeError},
  limits::Budget,
  selector::{Merge, Selector},
};

/// Merges the rows of an unknown type. An absent row inherits common fields.
///
/// Takes `left` by value: if `left.merge(right, budget)` is refused, `left` is dropped rather than
/// preserved in place, so callers whose row merges can fail must not rely on retaining `left` after
/// an error.
#[doc(hidden)]
pub fn merge_unknown<S: Merge<A>, C: Selector, A>(
  left: Option<S>,
  left_common: &C,
  right: Option<S>,
  right_common: &C,
  budget: &mut Budget<A>,
) -> Result<Option<S>, MergeError> {
  Ok(match (left, right) {
    (None, None) => None,
    (Some(mut left), Some(right)) => {
      left.merge(right, budget)?;
      Some(left)
    }
    (Some(left), None) => Some(if right_common.is_none() { left } else { S::ALL }),
    (None, Some(right)) => Some(if left_common.is_none() { right } else { S::ALL }),
  })
}

/// Removes the two unknown rows that repeat an extreme common selection.
#[doc(hidden)]
pub fn normalize_unknown<S: Selector, C: Selector>(row: Option<S>, common: &C) -> Option<S> {
  row.filter(|row| !((common.is_none() && row.is_none()) || (common.is_all() && row.is_all())))
}

/// Flips a named unknown type to the supplied empty selector.
#[doc(hidden)]
pub fn flip_unknown<S>(row: Option<S>, none: S) -> Option<S> {
  row.map(|_| none)
}

/// Checks inclusion of inherited common fields and named unknown rows.
#[doc(hidden)]
pub fn unknown_within<S: Selector, C: Selector>(
  left: Option<&S>,
  left_common: &C,
  right: Option<&S>,
  right_common: &C,
) -> bool {
  match (left, right) {
    (Some(left), Some(right)) => left.is_subset_of(right),
    (None, None) => left_common.is_subset_of(right_common),
    (Some(left), None) => left.is_none() || right_common.is_all(),
    (None, Some(right)) => right.is_all() || left_common.is_none(),
  }
}

/// The schema-specific part of reading an interface selector.
#[doc(hidden)]
pub trait ReadInterface<A: Allocator + Clone> {
  /// The common-fields selector.
  type Common: ReadSelector<A>;
  /// Removes the named type entries before reading a selector.
  fn clear_types(&mut self);
  /// The selector for common fields, filled in its final place.
  fn common_mut(&mut self) -> &mut Self::Common;
  /// Whether this schema knows the given concrete type.
  fn knows(&self, id: u32) -> bool;
  /// Reads an entry for a known type.
  fn read_known(
    &mut self,
    id: u32,
    r: &mut Reader<'_>,
    unknown: &mut UnknownPart<A>,
    cx: &mut DecodeCx<'_, Brina, A>,
  ) -> Result<(), DecodeError>;
  /// Records an unknown named type as everything or nothing.
  fn exclude_unknown(
    &mut self,
    id: u32,
    all: bool,
    at: usize,
    cx: &mut DecodeCx<'_, Brina, A>,
  ) -> Result<(), DecodeError>;
  /// Restores the type entries to increasing id order after reading.
  fn finish_read(&mut self);
  /// Marks whether an entry belongs to the report.
  fn mark_reported(&mut self, id: u32, reported: bool);
  /// The marked ids, in increasing order.
  fn reported_ids(&self) -> impl Iterator<Item = u32>;
  /// Drops entries equal to the common selection projected by tag.
  fn normalize(&mut self);
}

/// Reads the common or by-type form, reporting unknown selections in the caller's buffer.
#[doc(hidden)]
pub fn read_interface<S: ReadInterface<A>, A: Allocator + Clone>(
  selector: &mut S,
  r: &mut Reader<'_>,
  unknown: &mut UnknownPart<A>,
  cx: &mut DecodeCx<'_, Brina, A>,
) -> Result<(), DecodeError> {
  #[cfg(not(any(feature = "std", feature = "alloc")))]
  let result = {
    // Without a report buffer each nested reader tracks its own yes/no result.
    let mut local = UnknownPart::new_in(cx.budget().allocator().clone());
    let result = read_into(selector, r, &mut local, cx);
    unknown.any |= local.any;
    result
  };
  #[cfg(any(feature = "std", feature = "alloc"))]
  let result = read_into(selector, r, unknown, cx);
  if result.is_err() {
    selector.clear_types();
    let common = selector.common_mut();
    *common = S::Common::ALL;
    common.flip();
  }
  result
}

fn read_into<S: ReadInterface<A>, A: Allocator + Clone>(
  selector: &mut S,
  r: &mut Reader<'_>,
  unknown: &mut UnknownPart<A>,
  cx: &mut DecodeCx<'_, Brina, A>,
) -> Result<(), DecodeError> {
  let first = r.clone();
  let at = r.offset();
  let x = match head(r)? {
    Head::ByType(x) => x,
    _ => {
      *r = first;
      selector.clear_types();
      return selector.common_mut().read(r, unknown, cx);
    }
  };
  let count = count_types(x, at)?;
  let mut ids = r.clone();
  let mut id = 0_u32;
  for _ in 0..count {
    let at = r.offset();
    let distance = r.varint32()?;
    if distance == 0 {
      return Err(invalid(at));
    }
    id = id
      .checked_add(distance)
      .ok_or(DecodeError::new(DecodeErrorKind::IntegerOverflow, at))?;
  }
  selector.clear_types();
  cx.deeper::<(), _>(r.offset(), |cx| {
    let start = unknown.len();
    let before = r.clone();
    selector.common_mut().read(r, unknown, cx)?;
    let common = r.since(&before);
    let others = unknown.len() > start;
    let mut id = 0_u32;
    for _ in 0..count {
      // The same distances have already passed all checks above.
      id += ids.varint32()?;
      let before = r.clone();
      let end = unknown.len();
      if selector.knows(id) {
        match r.rest().first() {
          None => {
            return Err(DecodeError::new(
              DecodeErrorKind::UnexpectedEnd,
              before.offset(),
            ));
          }
          Some(&byte) if byte < 0x80 && byte & 3 == 3 => return Err(invalid(before.offset())),
          _ => {}
        }
        if matches!(common, [0] | [1]) && r.rest().first() == common.first() {
          return Err(invalid(before.offset()));
        }
        selector.read_known(id, r, unknown, cx)?;
      } else {
        pass_over(r, true, cx)?;
        let row = r.since(&before);
        if matches!(common, [0] | [1]) && row == common {
          return Err(invalid(before.offset()));
        }
        let all = row == [1];
        if row != [0] && !all {
          unknown.push(row, before.offset(), cx)?;
        }
        selector.exclude_unknown(id, all, before.offset(), cx)?;
      }
      #[cfg(any(feature = "std", feature = "alloc"))]
      {
        if unknown.len() == end && others {
          unknown.push(&[0], before.offset(), cx)?;
        }
        selector.mark_reported(id, unknown.len() > end);
      }
      #[cfg(not(any(feature = "std", feature = "alloc")))]
      let _ = (end, others);
    }
    selector.finish_read();
    #[cfg(any(feature = "std", feature = "alloc"))]
    put_header(selector, unknown, start, others, at, cx)?;
    selector.normalize();
    Ok(())
  })
}

#[cfg(any(feature = "std", feature = "alloc"))]
fn put_header<S: ReadInterface<A>, A: Allocator + Clone>(
  selector: &S,
  report: &mut UnknownPart<A>,
  start: usize,
  others: bool,
  at: usize,
  cx: &mut DecodeCx<'_, Brina, A>,
) -> Result<(), DecodeError> {
  let (mut count, mut previous, mut ids_len) = (0_u64, 0_u32, 0_usize);
  for id in selector.reported_ids() {
    ids_len += varing::encode_u32_varint(id - previous).len();
    previous = id;
    count += 1;
  }
  if count == 0 {
    return Ok(());
  }
  let prefix = varing::encode_u64_varint((count << 2) | 3);
  let len = prefix.len() + ids_len + usize::from(!others);
  cx.budget().make_room(&mut report.bytes, len, at)?;
  let end = report.bytes.len();
  report.bytes.resize(end + len, 0);
  report.bytes.copy_within(start..end, start + len);
  report.bytes[start..start + prefix.len()].copy_from_slice(&prefix);
  let mut cursor = start + prefix.len();
  let mut previous = 0_u32;
  for id in selector.reported_ids() {
    let distance = varing::encode_u32_varint(id - previous);
    report.bytes[cursor..cursor + distance.len()].copy_from_slice(&distance);
    cursor += distance.len();
    previous = id;
  }
  if !others {
    report.bytes[cursor] = 0;
  }
  Ok(())
}
