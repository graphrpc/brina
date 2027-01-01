//! Selection of common fields and of two concrete node types.

use core::{
  fmt,
  hash::{Hash, Hasher},
};
use std::vec::Vec;

use brina_proto::{
  alloc::{Allocator, Global},
  context::DecodeCx,
  error::{DecodeError, EncodeError, MergeError},
  limits::{Budget, Limits},
  selector::{InPlace, Merge, MergeRef, Part, Selector, TryCloneIn},
  shape::Message,
  sheer::{
    Out, Reader, Sheer,
    selector::{
      ReadSelector, UnknownPart, WireSelector,
      by_type::{
        ReadInterface, flip_unknown, merge_unknown, normalize_unknown, read_interface,
        unknown_within,
      },
    },
  },
};

use crate::numeric::{
  Alpha, AlphaIndex, AlphaSelector, Beta, BetaIndex, BetaSelector, NodeFields, NodeFieldsIndex,
  NodeFieldsSelector,
};

pub(crate) const ALPHA: u32 = 300;
pub(crate) const BETA: u32 = 301;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
enum Row {
  Alpha(AlphaSelector),
  Beta(BetaSelector),
  Unknown(UnknownRow),
}

/// The two selections this program can retain for an unknown type.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum UnknownRow {
  None,
  All,
}

impl Selector for UnknownRow {
  const ALL: Self = Self::All;
  type Held<A: Allocator + Clone> = InPlace<Self>;
  fn is_all(&self) -> bool {
    *self == Self::All
  }
  fn is_none(&self) -> bool {
    *self == Self::None
  }
  fn flip(&mut self) {
    *self = Self::None;
  }
  fn is_subset_of(&self, wider: &Self) -> bool {
    self.is_none() || wider.is_all()
  }
}

impl<A> Merge<A> for UnknownRow {
  fn merge(&mut self, other: Self, _: &mut Budget<A>) -> Result<(), MergeError> {
    if other.is_all() {
      *self = Self::All;
    }
    Ok(())
  }
}

impl Row {
  fn says_nothing(&self) -> bool {
    match self {
      Self::Alpha(s) => s.says_nothing(),
      Self::Beta(s) => s.says_nothing(),
      Self::Unknown(row) => row.is_none(),
    }
  }
  fn len(&self) -> usize {
    match self {
      Self::Alpha(s) => s.encoded_len(),
      Self::Beta(s) => s.encoded_len(),
      Self::Unknown(_) => 1,
    }
  }
  fn write(&self, out: &mut Out<'_>) -> Result<(), EncodeError> {
    match self {
      Self::Alpha(s) => s.write(out),
      Self::Beta(s) => s.write(out),
      Self::Unknown(row) => out.put(&[u8::from(row.is_all())]),
    }
  }

  fn flip(&mut self) {
    match self {
      Self::Alpha(s) => s.flip(),
      Self::Beta(s) => s.flip(),
      Self::Unknown(row) => {
        if let Some(flipped) = flip_unknown(Some(*row), UnknownRow::None) {
          *row = flipped;
        }
      }
    }
  }
  fn within(&self, other: &Self) -> bool {
    match (self, other) {
      (Self::Alpha(a), Self::Alpha(b)) => a.is_subset_of(b),
      (Self::Beta(a), Self::Beta(b)) => a.is_subset_of(b),
      (Self::Unknown(a), Self::Unknown(b)) => a.is_subset_of(b),
      _ => false,
    }
  }
}

#[derive(Clone)]
struct Entry {
  id: u32,
  row: Row,
  reported: bool,
}

fn find_entry_by<F>(entries: &[Entry], id: u32, mut compare: F) -> Result<usize, usize>
where
  F: FnMut(u32, u32) -> core::cmp::Ordering,
{
  entries.binary_search_by(|entry| compare(entry.id, id))
}

// These concrete selectors contain only in-place numeric leaves, so their unions cannot allocate.
fn union_common(a: &NodeFieldsSelector, b: &NodeFieldsSelector) -> NodeFieldsSelector {
  if a.is_all() || b.is_all() {
    return NodeFieldsSelector::ALL;
  }
  let mut result = a.clone();
  for field in [NodeFieldsIndex::Id, NodeFieldsIndex::Code] {
    if b.contains(field) {
      result.insert(field);
    }
  }
  result
}

fn union_known(a: &Row, b: &Row) -> Row {
  match (a, b) {
    (Row::Alpha(a), Row::Alpha(b)) => {
      if a.is_all() || b.is_all() {
        return Row::Alpha(AlphaSelector::ALL);
      }
      let mut result = a.clone();
      for field in [AlphaIndex::Id, AlphaIndex::Extra, AlphaIndex::Code] {
        if b.contains(field) {
          result.insert(field);
        }
      }
      Row::Alpha(result)
    }
    (Row::Beta(a), Row::Beta(b)) => {
      if a.is_all() || b.is_all() {
        return Row::Beta(BetaSelector::ALL);
      }
      let mut result = a.clone();
      for field in [BetaIndex::Id, BetaIndex::Extra, BetaIndex::Code] {
        if b.contains(field) {
          result.insert(field);
        }
      }
      Row::Beta(result)
    }
    _ => unreachable!("a known id has one row kind"),
  }
}

struct MergeSides<'a> {
  left_common: &'a NodeFieldsSelector,
  left_own: u8,
  right_common: &'a NodeFieldsSelector,
  right_own: u8,
  common: &'a NodeFieldsSelector,
}

impl MergeSides<'_> {
  fn swapped(&self) -> Self {
    Self {
      left_common: self.right_common,
      left_own: self.right_own,
      right_common: self.left_common,
      right_own: self.left_own,
      common: self.common,
    }
  }
}

fn merged_row(
  id: u32,
  left: Option<&Entry>,
  right: Option<&Entry>,
  sides: &MergeSides<'_>,
  own: &mut u8,
) -> Option<Row> {
  if id == ALPHA || id == BETA {
    let a = left
      .map(|entry| entry.row.clone())
      .or_else(|| project(sides.left_common, sides.left_own, id))
      .expect("known type");
    let b = right
      .map(|entry| entry.row.clone())
      .or_else(|| project(sides.right_common, sides.right_own, id))
      .expect("known type");
    let row = union_known(&a, &b);
    if project(sides.common, *own, id).as_ref() == Some(&row) {
      return None;
    }
    let bit = if id == ALPHA { 1 } else { 2 };
    if !sides.common.is_all() && project(sides.common, *own | bit, id).as_ref() == Some(&row) {
      *own |= bit;
      None
    } else {
      *own &= !bit;
      Some(row)
    }
  } else {
    let unknown = |entry: Option<&Entry>| {
      entry.and_then(|entry| match entry.row {
        Row::Unknown(row) => Some(row),
        _ => None,
      })
    };
    let mut scratch = Budget::new(Limits::DEFAULT);
    let merged = merge_unknown(
      unknown(left),
      sides.left_common,
      unknown(right),
      sides.right_common,
      &mut scratch,
    )
    .expect("UnknownRow::merge is infallible");
    normalize_unknown(merged, sides.common).map(Row::Unknown)
  }
}

struct RowPlan {
  count: usize,
  own: u8,
  split_left: usize,
  split_right: usize,
}

fn next_ids(left: &[Entry], right: &[Entry], i: &mut usize, j: &mut usize) -> (u32, bool, bool) {
  let a = left.get(*i).map(|entry| entry.id);
  let b = right.get(*j).map(|entry| entry.id);
  let id = match (a, b) {
    (Some(a), Some(b)) => a.min(b),
    (Some(a), None) | (None, Some(a)) => a,
    (None, None) => unreachable!("the row stream is nonempty"),
  };
  let has_left = a == Some(id);
  let has_right = b == Some(id);
  *i += usize::from(has_left);
  *j += usize::from(has_right);
  (id, has_left, has_right)
}

fn plan_rows(left: &[Entry], right: &[Entry], sides: &MergeSides<'_>) -> RowPlan {
  let mut own = if sides.common.is_all() {
    0
  } else {
    sides.left_own | sides.right_own
  };
  let (mut i, mut j, mut count) = (0, 0, 0);
  let (mut balance, mut maximum) = (0_i128, 0_i128);
  let (mut split_left, mut split_right) = (0, 0);
  while i < left.len() || j < right.len() {
    let (id, has_left, has_right) = next_ids(left, right, &mut i, &mut j);
    let row = merged_row(
      id,
      has_left.then(|| &left[i - 1]),
      has_right.then(|| &right[j - 1]),
      sides,
      &mut own,
    );
    count += usize::from(row.is_some());
    balance += (if row.is_some() { 1 } else { 0 }) - (if has_left { 1 } else { 0 });
    if balance > maximum {
      maximum = balance;
      split_left = i;
      split_right = j;
    }
  }
  RowPlan {
    count,
    own,
    split_left,
    split_right,
  }
}

// Cut after the greatest prefix of outputs minus consumed left slots. Walking from
// that cut and wrapping cannot overwrite an unread row. Padding supplies the free
// slots; rotating the two emitted runs restores id order without allocating.
fn fill_rows<A: Allocator + Clone>(
  left: &mut Vec<Entry, A>,
  right: &[Entry],
  plan: &RowPlan,
  sides: &MergeSides<'_>,
) {
  let original_len = left.len();
  let padded_len = original_len.max(plan.count);
  debug_assert!(padded_len > 0 && left.capacity() >= padded_len);
  while left.len() < padded_len {
    left.push(Entry {
      id: 0,
      row: Row::Unknown(UnknownRow::None),
      reported: false,
    });
  }
  let start = plan.split_left % padded_len;
  let mut out = start;
  let mut own = if sides.common.is_all() {
    0
  } else {
    sides.left_own | sides.right_own
  };
  let mut suffix_count = 0;
  for (phase, (mut i, end_i, mut j, end_j)) in [
    (plan.split_left, original_len, plan.split_right, right.len()),
    (0, plan.split_left, 0, plan.split_right),
  ]
  .into_iter()
  .enumerate()
  {
    while i < end_i || j < end_j {
      let a = (i < end_i).then(|| left[i].id);
      let b = (j < end_j).then(|| right[j].id);
      let id = match (a, b) {
        (Some(a), Some(b)) => a.min(b),
        (Some(a), None) | (None, Some(a)) => a,
        (None, None) => unreachable!("the row stream is nonempty"),
      };
      let has_left = a == Some(id);
      let has_right = b == Some(id);
      let row = merged_row(
        id,
        has_left.then(|| &left[i]),
        has_right.then(|| &right[j]),
        sides,
        &mut own,
      );
      i += usize::from(has_left);
      j += usize::from(has_right);
      if let Some(row) = row {
        if phase == 0 {
          suffix_count += 1;
        }
        left[out] = Entry {
          id,
          row,
          reported: false,
        };
        out = (out + 1) % padded_len;
      }
    }
  }
  debug_assert_eq!(own, plan.own);
  left.rotate_left(start);
  left.truncate(plan.count);
  left.rotate_left(suffix_count);
}

fn reserve_rows<A: Allocator + Clone>(
  count: usize,
  budget: &mut Budget<A>,
) -> Result<Vec<Entry, A>, MergeError> {
  budget
    .charge_growth::<(), Entry>(count)
    .map_err(|_| MergeError::MemoryLimit)?;
  let mut rows = budget.list();
  rows
    .try_reserve_exact(count)
    .map_err(|_| MergeError::OutOfMemory)?;
  Ok(rows)
}

// A new array is filled in order; both paths use linear work.
fn materialize_rows<A: Allocator + Clone>(
  left: &[Entry],
  right: &[Entry],
  plan: &RowPlan,
  sides: &MergeSides<'_>,
  budget: &mut Budget<A>,
) -> Result<Vec<Entry, A>, MergeError> {
  let mut output = reserve_rows(plan.count, budget)?;
  let (mut i, mut j) = (0, 0);
  let mut own = if sides.common.is_all() {
    0
  } else {
    sides.left_own | sides.right_own
  };
  while i < left.len() || j < right.len() {
    let (id, has_left, has_right) = next_ids(left, right, &mut i, &mut j);
    if let Some(row) = merged_row(
      id,
      has_left.then(|| &left[i - 1]),
      has_right.then(|| &right[j - 1]),
      sides,
      &mut own,
    ) {
      output.push(Entry {
        id,
        row,
        reported: false,
      });
    }
  }
  debug_assert_eq!(own, plan.own);
  Ok(output)
}

/// What is wanted of a node, including sparse selectors for named types.
///
/// A merge can widen an unknown type's selection because its field places are not known.
/// A named unknown type selects all common fields, or excludes them.
pub struct NodeSelector<A: Allocator + Clone = Global> {
  common: NodeFieldsSelector,
  // A flip of an unnamed type includes each of its own fields. One bit per type carries that
  // fact without allocating a selector for every implementor.
  own: u8,
  entries: Option<Vec<Entry, A>>,
}

impl<A: Allocator + Clone> NodeSelector<A> {
  /// A selection of the common fields.
  pub const fn common(common: NodeFieldsSelector) -> Self {
    Self {
      common,
      own: 0,
      entries: None,
    }
  }
  fn entries(&self) -> core::slice::Iter<'_, Entry> {
    self.entries.as_deref().unwrap_or(&[]).iter()
  }
  fn entry(&self, id: u32) -> Option<&Entry> {
    let entries = self.entries.as_deref().unwrap_or(&[]);
    find_entry_by(entries, id, |a, b| a.cmp(&b))
      .ok()
      .map(|index| &entries[index])
  }

  fn effective(&self, id: u32) -> Option<Row> {
    if let Some(entry) = self.entry(id) {
      return Some(entry.row.clone());
    }
    project(&self.common, self.own, id)
  }
  /// The common selector for an unknown type, if its fields are selected.
  pub fn common_for_unknown(&self, id: u32) -> Option<&NodeFieldsSelector> {
    match self.entry(id).map(|entry| &entry.row) {
      Some(Row::Unknown(UnknownRow::None)) => None,
      Some(Row::Unknown(UnknownRow::All)) => Some(&NodeFieldsSelector::ALL),
      _ => Some(&self.common),
    }
  }
  /// The selection of an Alpha value.
  pub fn alpha(&self) -> AlphaSelector {
    match self.effective(ALPHA) {
      Some(Row::Alpha(row)) => row,
      _ => unreachable!(),
    }
  }
  /// The selection of a Beta value.
  pub fn beta(&self) -> BetaSelector {
    match self.effective(BETA) {
      Some(Row::Beta(row)) => row,
      _ => unreachable!(),
    }
  }
  fn append(
    &mut self,
    id: u32,
    row: Row,
    at: usize,
    cx: &mut DecodeCx<'_, Sheer, A>,
  ) -> Result<&mut Entry, DecodeError> {
    if self.entries.is_none() {
      self.entries = Some(cx.budget().list());
    }
    let entries = self.entries.as_mut().expect("entry array exists");
    debug_assert!(entries.last().is_none_or(|entry| entry.id < id));
    cx.budget().make_room(entries, 1, at)?;
    entries.push(Entry {
      id,
      row,
      reported: false,
    });
    Ok(entries.last_mut().expect("entry just inserted"))
  }
  fn normalize_entries(&mut self) {
    let common = self.common.clone();
    if common.is_all() {
      self.own = 0;
    }
    let own = &mut self.own;
    if let Some(entries) = self.entries.as_mut() {
      entries.retain_mut(|entry| {
        let keep = match &entry.row {
          Row::Unknown(row) => normalize_unknown(Some(*row), &common).is_some(),
          row if project(&common, *own, entry.id).as_ref() == Some(row) => false,
          row => {
            let bit = if entry.id == ALPHA { 1 } else { 2 };
            if !common.is_all() && project(&common, *own | bit, entry.id).as_ref() == Some(row) {
              *own |= bit;
              false
            } else {
              *own &= !bit;
              project(&common, *own, entry.id).as_ref() != Some(row)
            }
          }
        };
        entry.reported = false;
        keep
      });
      if entries.is_empty() {
        self.entries = None;
      }
    }
  }

  fn wire_rows(&self) -> impl Iterator<Item = (u32, Row)> + '_ {
    let common_nothing = self.common.says_nothing();
    let common_all = self.common.is_all();
    let mut entries = self.entries().peekable();
    let mut known = [ALPHA, BETA].into_iter().peekable();
    core::iter::from_fn(move || {
      loop {
        let next_entry = entries.peek().map(|entry| entry.id);
        let next_known = known.peek().copied();
        let id = match (next_entry, next_known) {
          (None, None) => return None,
          (Some(a), None) | (None, Some(a)) => a,
          (Some(a), Some(b)) => a.min(b),
        };
        let entry = if next_entry == Some(id) {
          entries.next()
        } else {
          None
        };
        if next_known == Some(id) {
          known.next();
        }
        let row = entry
          .map(|entry| entry.row.clone())
          .or_else(|| project(&self.common, self.own, id))
          .expect("candidate exists");
        let redundant = match &row {
          Row::Unknown(row) => (row.is_none() && common_nothing) || (row.is_all() && common_all),
          row => {
            project(&self.common, 0, id).as_ref() == Some(row)
              || (common_nothing && row.says_nothing())
          }
        };
        if !redundant {
          return Some((id, row));
        }
      }
    })
  }
}

const fn place(tags: &[u32], tag: u32) -> u32 {
  let mut i = 0;
  while i < tags.len() {
    if tags[i] == tag {
      return i as u32;
    }
    i += 1;
  }
  panic!("common tag absent from implementor")
}
const ALPHA_PLACES: [u32; 2] = [
  place(Alpha::TAGS, NodeFields::TAGS[0]),
  place(Alpha::TAGS, NodeFields::TAGS[1]),
];
const BETA_PLACES: [u32; 2] = [
  place(Beta::TAGS, NodeFields::TAGS[0]),
  place(Beta::TAGS, NodeFields::TAGS[1]),
];

fn project(common: &NodeFieldsSelector, own: u8, id: u32) -> Option<Row> {
  let selected = |at| NodeFieldsIndex::at(at).is_some_and(|field| common.contains(field));
  match id {
    ALPHA => {
      if common.is_all() {
        return Some(Row::Alpha(AlphaSelector::ALL));
      }
      let mut row = AlphaSelector::NONE;
      for (at, &target) in ALPHA_PLACES.iter().enumerate() {
        if selected(at as u32) {
          row.insert(AlphaIndex::at(target).unwrap());
        }
      }
      if own & 1 != 0 {
        row.insert(AlphaIndex::Extra);
      }
      Some(Row::Alpha(row))
    }
    BETA => {
      if common.is_all() {
        return Some(Row::Beta(BetaSelector::ALL));
      }
      let mut row = BetaSelector::NONE;
      for (at, &target) in BETA_PLACES.iter().enumerate() {
        if selected(at as u32) {
          row.insert(BetaIndex::at(target).unwrap());
        }
      }
      if own & 2 != 0 {
        row.insert(BetaIndex::Extra);
      }
      Some(Row::Beta(row))
    }
    _ => None,
  }
}

impl<A: Allocator + Clone> PartialEq for NodeSelector<A> {
  fn eq(&self, other: &Self) -> bool {
    self.common == other.common
      && self.own == other.own
      && self
        .entries()
        .map(|e| (e.id, &e.row))
        .eq(other.entries().map(|e| (e.id, &e.row)))
  }
}
impl<A: Allocator + Clone> Clone for NodeSelector<A> {
  fn clone(&self) -> Self {
    Self {
      common: self.common.clone(),
      own: self.own,
      entries: self.entries.clone(),
    }
  }
}

impl<A: Allocator + Clone, B: Allocator + Clone> TryCloneIn<B> for NodeSelector<A> {
  type Output = NodeSelector<B>;
  fn try_clone_into(
    &self,
    output: &mut Self::Output,
    budget: &mut Budget<B>,
  ) -> Result<(), MergeError> {
    let entries = if let Some(source) = &self.entries {
      let mut rows = reserve_rows(source.len(), budget)?;
      rows.extend(source.iter().cloned());
      Some(rows)
    } else {
      None
    };
    *output = NodeSelector {
      common: self.common.clone(),
      own: self.own,
      entries,
    };
    Ok(())
  }
}

impl<A: Allocator + Clone> Eq for NodeSelector<A> {}
impl<A: Allocator + Clone> Hash for NodeSelector<A> {
  fn hash<H: Hasher>(&self, state: &mut H) {
    self.common.hash(state);
    self.own.hash(state);
    for entry in self.entries() {
      entry.id.hash(state);
      entry.row.hash(state);
    }
  }
}
impl<A: Allocator + Clone> fmt::Debug for NodeSelector<A> {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    struct Rows<'a, A: Allocator + Clone>(&'a NodeSelector<A>);
    impl<A: Allocator + Clone> fmt::Debug for Rows<'_, A> {
      fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_list()
          .entries(self.0.entries().map(|e| (e.id, &e.row)))
          .finish()
      }
    }
    f.debug_struct("NodeSelector")
      .field("common", &self.common)
      .field("own", &self.own)
      .field("entries", &Rows(self))
      .finish()
  }
}

fn unknown_row(entry: Option<&Entry>) -> Option<&UnknownRow> {
  match entry.map(|entry| &entry.row) {
    Some(Row::Unknown(row)) => Some(row),
    _ => None,
  }
}

impl<A: Allocator + Clone> Selector for NodeSelector<A> {
  const ALL: Self = Self {
    common: NodeFieldsSelector::ALL,
    own: 0,
    entries: None,
  };
  type Held<B: Allocator + Clone> = Part<Self, B>;
  fn is_all(&self) -> bool {
    self.common.is_all() && self.entries.is_none()
  }
  fn is_none(&self) -> bool {
    self.common.is_none()
      && self.alpha().is_none()
      && self.beta().is_none()
      && !self
        .entries()
        .any(|entry| matches!(entry.row, Row::Unknown(UnknownRow::All)))
  }

  fn flip(&mut self) {
    let old_all = self.common.is_all();
    self.common.flip();
    self.own = if old_all { 0 } else { self.own ^ 3 };
    if let Some(entries) = self.entries.as_mut() {
      for entry in entries {
        entry.row.flip();
      }
    }

    self.normalize_entries();
  }
  fn is_subset_of(&self, wider: &Self) -> bool {
    if !self.common.is_subset_of(&wider.common) {
      return false;
    }
    let own_bits = self.own | wider.own;
    let mut left = self.entries().peekable();
    let mut right = wider.entries().peekable();
    let mut checked_known = 0_u8;
    while left.peek().is_some() || right.peek().is_some() {
      let id = match (left.peek(), right.peek()) {
        (Some(a), Some(b)) => a.id.min(b.id),
        (Some(a), None) => a.id,
        (None, Some(b)) => b.id,
        (None, None) => unreachable!(),
      };
      let a = if left.peek().is_some_and(|entry| entry.id == id) {
        left.next()
      } else {
        None
      };
      let b = if right.peek().is_some_and(|entry| entry.id == id) {
        right.next()
      } else {
        None
      };
      if id == ALPHA || id == BETA {
        let bit = if id == ALPHA { 1 } else { 2 };
        checked_known |= bit;
        let left_row = a
          .map(|entry| entry.row.clone())
          .or_else(|| project(&self.common, self.own, id))
          .unwrap();
        let right_row = b
          .map(|entry| entry.row.clone())
          .or_else(|| project(&wider.common, wider.own, id))
          .unwrap();
        if !left_row.within(&right_row) {
          return false;
        }
        continue;
      }
      if !unknown_within(unknown_row(a), &self.common, unknown_row(b), &wider.common) {
        return false;
      }
    }
    let remaining_own = own_bits & !checked_known;
    for (id, bit) in [(ALPHA, 1_u8), (BETA, 2_u8)] {
      if remaining_own & bit != 0
        && !project(&self.common, self.own, id)
          .unwrap()
          .within(&project(&wider.common, wider.own, id).unwrap())
      {
        return false;
      }
    }
    true
  }
}

impl<A: Allocator + Clone> Merge<A> for NodeSelector<A> {
  fn merge(&mut self, mut other: Self, budget: &mut Budget<A>) -> Result<(), MergeError> {
    if other.is_none() || self.is_all() {
      return Ok(());
    }
    if self.is_none() || other.is_all() {
      *self = other;
      return Ok(());
    }
    let left_common = self.common.clone();
    let right_common = other.common.clone();
    let common = union_common(&left_common, &right_common);
    let sides = MergeSides {
      left_common: &left_common,
      left_own: self.own,
      right_common: &right_common,
      right_own: other.own,
      common: &common,
    };
    let plan = plan_rows(
      self.entries.as_deref().unwrap_or(&[]),
      other.entries.as_deref().unwrap_or(&[]),
      &sides,
    );
    if plan.count == 0 {
      self.entries = None;
    } else if self
      .entries
      .as_ref()
      .is_some_and(|rows| rows.capacity() >= plan.count)
    {
      fill_rows(
        self.entries.as_mut().expect("array has capacity"),
        other.entries.as_deref().unwrap_or(&[]),
        &plan,
        &sides,
      );
    } else if other
      .entries
      .as_ref()
      .is_some_and(|rows| rows.capacity() >= plan.count)
    {
      let swapped = sides.swapped();
      let reversed = plan_rows(
        other.entries.as_deref().unwrap_or(&[]),
        self.entries.as_deref().unwrap_or(&[]),
        &swapped,
      );
      debug_assert_eq!((reversed.count, reversed.own), (plan.count, plan.own));
      fill_rows(
        other.entries.as_mut().expect("array has capacity"),
        self.entries.as_deref().unwrap_or(&[]),
        &reversed,
        &swapped,
      );
      self.entries = other.entries.take();
    } else {
      let rows = materialize_rows(
        self.entries.as_deref().unwrap_or(&[]),
        other.entries.as_deref().unwrap_or(&[]),
        &plan,
        &sides,
        budget,
      )?;
      self.entries = Some(rows);
    }
    self.common = common;
    self.own = plan.own;
    self.normalize_entries();
    Ok(())
  }
}

impl<A: Allocator + Clone> MergeRef<A> for NodeSelector<A> {
  fn merge_ref(&mut self, other: &Self, budget: &mut Budget<A>) -> Result<(), MergeError> {
    if other.is_none() || self.is_all() {
      return Ok(());
    }
    if other.is_all() {
      *self = Self::ALL;
      return Ok(());
    }
    if self.is_none() {
      *self = other.try_clone_in(budget)?;
      return Ok(());
    }
    let left_common = self.common.clone();
    let right_common = other.common.clone();
    let common = union_common(&left_common, &right_common);
    let sides = MergeSides {
      left_common: &left_common,
      left_own: self.own,
      right_common: &right_common,
      right_own: other.own,
      common: &common,
    };
    let plan = plan_rows(
      self.entries.as_deref().unwrap_or(&[]),
      other.entries.as_deref().unwrap_or(&[]),
      &sides,
    );
    if plan.count == 0 {
      self.entries = None;
    } else if self
      .entries
      .as_ref()
      .is_some_and(|rows| rows.capacity() >= plan.count)
    {
      fill_rows(
        self.entries.as_mut().expect("array has capacity"),
        other.entries.as_deref().unwrap_or(&[]),
        &plan,
        &sides,
      );
    } else {
      let rows = materialize_rows(
        self.entries.as_deref().unwrap_or(&[]),
        other.entries.as_deref().unwrap_or(&[]),
        &plan,
        &sides,
        budget,
      )?;
      self.entries = Some(rows);
    }
    self.common = common;
    self.own = plan.own;
    self.normalize_entries();
    Ok(())
  }
}

fn varint_len(mut n: u64) -> usize {
  let mut len = 1;
  while n >= 128 {
    n >>= 7;
    len += 1;
  }
  len
}
impl<A: Allocator + Clone> WireSelector for NodeSelector<A> {
  fn encoded_len(&self) -> usize {
    let mut count = 0_u64;
    let mut previous = 0_u32;
    let mut len = self.common.encoded_len();
    for (id, row) in self.wire_rows() {
      count += 1;
      len = len
        .saturating_add(varint_len(u64::from(id - previous)))
        .saturating_add(row.len());
      previous = id;
    }
    if count == 0 {
      len
    } else {
      len.saturating_add(varint_len((count << 2) | 3))
    }
  }
  fn write(&self, out: &mut Out<'_>) -> Result<(), EncodeError> {
    let count = self.wire_rows().count();
    if count == 0 {
      return self.common.write(out);
    }
    out.varint64(((count as u64) << 2) | 3)?;
    let mut previous = 0_u32;
    for (id, _) in self.wire_rows() {
      out.varint32(id - previous)?;
      previous = id;
    }
    self.common.write(out)?;
    for (_, row) in self.wire_rows() {
      row.write(out)?;
    }
    Ok(())
  }
  fn says_nothing(&self) -> bool {
    self.common.says_nothing() && self.wire_rows().next().is_none()
  }
}
impl<A: Allocator + Clone> ReadSelector<A> for NodeSelector<A> {
  fn read(
    &mut self,
    r: &mut Reader<'_>,
    unknown: &mut UnknownPart<A>,
    cx: &mut DecodeCx<'_, Sheer, A>,
  ) -> Result<(), DecodeError> {
    read_interface(self, r, unknown, cx)
  }
}
impl<A: Allocator + Clone> ReadInterface<A> for NodeSelector<A> {
  type Common = NodeFieldsSelector;
  fn clear_types(&mut self) {
    self.own = 0;
    self.entries = None;
  }

  fn common_mut(&mut self) -> &mut Self::Common {
    &mut self.common
  }
  fn knows(&self, id: u32) -> bool {
    matches!(id, ALPHA | BETA)
  }
  fn read_known(
    &mut self,
    id: u32,
    r: &mut Reader<'_>,
    unknown: &mut UnknownPart<A>,
    cx: &mut DecodeCx<'_, Sheer, A>,
  ) -> Result<(), DecodeError> {
    let row = match id {
      ALPHA => Row::Alpha(AlphaSelector::ALL),
      BETA => Row::Beta(BetaSelector::ALL),
      _ => unreachable!(),
    };
    let entry = self.append(id, row, r.offset(), cx)?;
    match &mut entry.row {
      Row::Alpha(row) => row.read(r, unknown, cx)?,
      Row::Beta(row) => row.read(r, unknown, cx)?,
      Row::Unknown(_) => unreachable!(),
    }
    Ok(())
  }
  fn exclude_unknown(
    &mut self,
    id: u32,
    all: bool,
    at: usize,
    cx: &mut DecodeCx<'_, Sheer, A>,
  ) -> Result<(), DecodeError> {
    self.append(
      id,
      Row::Unknown(if all {
        UnknownRow::All
      } else {
        UnknownRow::None
      }),
      at,
      cx,
    )?;
    Ok(())
  }
  fn finish_read(&mut self) {}
  fn mark_reported(&mut self, id: u32, reported: bool) {
    let entry = self
      .entries
      .as_mut()
      .and_then(|entries| entries.last_mut())
      .expect("entry just read");
    debug_assert_eq!(entry.id, id);
    entry.reported = reported;
  }

  fn reported_ids(&self) -> impl Iterator<Item = u32> {
    self
      .entries()
      .filter(|entry| entry.reported)
      .map(|entry| entry.id)
  }
  fn normalize(&mut self) {
    self.normalize_entries();
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn typed_row_lookup_has_logarithmic_bound() {
    for count in [0_usize, 25_000, 50_000, 100_000, 200_000, 400_000] {
      let mut entries = Vec::new();
      if count != 0 {
        entries.push(Entry {
          id: ALPHA,
          row: Row::Alpha(AlphaSelector::NONE),
          reported: false,
        });
        entries.push(Entry {
          id: BETA,
          row: Row::Beta(BetaSelector::NONE),
          reported: false,
        });
        entries.extend((0..count - 2).map(|i| Entry {
          id: 1_000 + i as u32,
          row: Row::Unknown(UnknownRow::None),
          reported: false,
        }));
      }
      let mut keys = vec![0, ALPHA, BETA, 999, 1_000, u32::MAX];
      if let Some(first) = entries.first() {
        keys.push(first.id);
      }
      if let Some(mid) = entries.get(entries.len() / 2) {
        keys.push(mid.id);
      }
      if let Some(last) = entries.last() {
        keys.push(last.id);
      }
      let bound = if entries.is_empty() {
        0
      } else {
        (usize::BITS - entries.len().leading_zeros() + 1) as usize
      };
      for key in keys {
        let mut comparisons = 0;
        let result = find_entry_by(&entries, key, |a, b| {
          comparisons += 1;
          a.cmp(&b)
        });
        let wanted = entries.iter().position(|entry| entry.id == key);
        assert_eq!(result.ok(), wanted, "key {key}, rows {count}");
        assert!(
          comparisons <= bound,
          "key {key}, rows {count}, comparisons {comparisons}, bound {bound}"
        );
      }
    }
  }

  #[test]
  fn overlapping_unknown_rows_reuse_exact_capacity() {
    use brina_proto::limits::Limits;
    for left_mask in 1_u8..16 {
      for right_mask in 0_u8..16 {
        for reverse in [false, true] {
          let (left_common, left_row, right_common, right_row, expected) = if reverse {
            (
              NodeFieldsSelector::ALL,
              UnknownRow::None,
              NodeFieldsSelector::NONE,
              UnknownRow::All,
              left_mask & !right_mask,
            )
          } else {
            (
              NodeFieldsSelector::NONE,
              UnknownRow::All,
              NodeFieldsSelector::ALL,
              UnknownRow::None,
              right_mask & !left_mask,
            )
          };
          let rows = |mask: u8, row: UnknownRow| {
            let mut entries = Vec::with_capacity(4);
            for bit in 0..4 {
              if mask & (1 << bit) != 0 {
                entries.push(Entry {
                  id: 4 + bit,
                  row: Row::Unknown(row),
                  reported: false,
                });
              }
            }
            entries
          };
          let mut left: NodeSelector = NodeSelector {
            common: left_common,
            own: 0,
            entries: Some(rows(left_mask, left_row)),
          };
          let right: NodeSelector = NodeSelector {
            common: right_common,
            own: 0,
            entries: (right_mask != 0).then(|| rows(right_mask, right_row)),
          };
          let before = right.clone();
          let mut budget = Budget::new(Limits::default().with_element_memory(0));
          left.merge_ref(&right, &mut budget).unwrap();
          assert_eq!(right, before);
          let actual = left
            .entries()
            .fold(0_u8, |mask, entry| mask | (1 << (entry.id - 4)));
          assert_eq!(
            actual, expected,
            "left={left_mask}, right={right_mask}, reverse={reverse}"
          );
          assert!(
            left
              .entries
              .as_deref()
              .unwrap_or(&[])
              .windows(2)
              .all(|pair| pair[0].id < pair[1].id)
          );
          assert!(
            left
              .entries()
              .all(|entry| matches!(entry.row, Row::Unknown(UnknownRow::None)))
          );
        }
      }
    }
  }

  #[test]
  fn is_subset_of_agrees_with_full_walk_over_all_small_pairs() {
    fn old_is_subset_of(left: &NodeSelector, wider: &NodeSelector) -> bool {
      if !left.common.is_subset_of(&wider.common) {
        return false;
      }
      for id in [ALPHA, BETA] {
        if !left
          .effective(id)
          .unwrap()
          .within(&wider.effective(id).unwrap())
        {
          return false;
        }
      }
      let mut l = left.entries().peekable();
      let mut r = wider.entries().peekable();
      while l.peek().is_some() || r.peek().is_some() {
        let id = match (l.peek(), r.peek()) {
          (Some(a), Some(b)) => a.id.min(b.id),
          (Some(a), None) => a.id,
          (None, Some(b)) => b.id,
          (None, None) => unreachable!(),
        };
        let a = if l.peek().is_some_and(|e| e.id == id) {
          l.next()
        } else {
          None
        };
        let b = if r.peek().is_some_and(|e| e.id == id) {
          r.next()
        } else {
          None
        };
        if id == ALPHA || id == BETA {
          continue;
        }
        if !unknown_within(unknown_row(a), &left.common, unknown_row(b), &wider.common) {
          return false;
        }
      }
      true
    }

    let commons = [
      NodeFieldsSelector::NONE,
      NodeFieldsSelector::of(&[NodeFieldsIndex::Id]),
      NodeFieldsSelector::of(&[NodeFieldsIndex::Code]),
      NodeFieldsSelector::of(&[NodeFieldsIndex::Id, NodeFieldsIndex::Code]),
      NodeFieldsSelector::ALL,
    ];
    let alphas = [
      None,
      Some(AlphaSelector::NONE),
      Some(AlphaSelector::of(&[AlphaIndex::Id])),
      Some(AlphaSelector::of(&[AlphaIndex::Extra])),
      Some(AlphaSelector::of(&[AlphaIndex::Id, AlphaIndex::Extra])),
      Some(AlphaSelector::ALL),
    ];
    let betas = [
      None,
      Some(BetaSelector::NONE),
      Some(BetaSelector::of(&[BetaIndex::Code])),
      Some(BetaSelector::of(&[BetaIndex::Extra])),
      Some(BetaSelector::ALL),
    ];
    let unknowns = [None, Some(UnknownRow::None), Some(UnknownRow::All)];

    let mut seen = std::collections::HashSet::new();
    let mut selectors = Vec::new();
    for common in &commons {
      for own in 0_u8..4 {
        for alpha in &alphas {
          for beta in &betas {
            for unk in &unknowns {
              let mut entries = Vec::new();
              if let Some(u) = unk {
                entries.push(Entry {
                  id: 5,
                  row: Row::Unknown(*u),
                  reported: false,
                });
              }
              if let Some(a) = alpha {
                entries.push(Entry {
                  id: ALPHA,
                  row: Row::Alpha(a.clone()),
                  reported: false,
                });
              }
              if let Some(b) = beta {
                entries.push(Entry {
                  id: BETA,
                  row: Row::Beta(b.clone()),
                  reported: false,
                });
              }
              let mut sel = NodeSelector {
                common: common.clone(),
                own,
                entries: (!entries.is_empty()).then_some(entries),
              };
              sel.normalize_entries();
              if seen.insert(sel.clone()) {
                selectors.push(sel);
              }
            }
          }
        }
      }
    }

    #[cfg(miri)]
    let selectors = &selectors[..selectors.len().min(48)];

    assert!(selectors.len() >= 48);
    for left in selectors.iter() {
      for right in selectors.iter() {
        assert_eq!(
          left.is_subset_of(right),
          old_is_subset_of(left, right),
          "mismatch for left={left:?}, right={right:?}"
        );
      }
    }
  }
}
