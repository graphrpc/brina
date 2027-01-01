//! Budgeted union of a known row and a nested common field.
use brina_family::{node_selector::NodeSelector, page::PageSelector};
use brina_proto::{
  alloc::{Allocator, Global},
  context::DecodeCx,
  error::{DecodeError, DecodeErrorKind, EncodeError, MergeError},
  limits::{Budget, Limits},
  selector::{Merge, Part, Selector, TryCloneIn, Want, merge_ref_field, within},
  sheer::{
    Context, Out, Reader, Sheer,
    selector::{
      self, ReadSelector, UnknownPart, WireSelector,
      by_type::{ReadInterface, read_interface},
    },
  },
};
use core::{
  fmt,
  hash::{Hash, Hasher},
};
#[path = "../../brina-proto/tests/allocators/heap.rs"]
#[allow(dead_code)]
mod heap;

brina_proto::message_selector! { tagged BSelector [; A] BIndex 1 { x want_x set_x set_x_in: () = X 0, } }
brina_proto::message_selector! {
  tagged ChildSelector [; A] ChildIndex 1 {
    a want_a set_a set_a_in: () = A 0,
    c want_c set_c set_c_in: () = C 1,
    b want_b set_b set_b_in: BSelector<A> = B 2,
  }
}
brina_proto::message_selector! { tagged CommonSelector [; A] CommonIndex 1 { child want_child set_child set_child_in: ChildSelector<A> = Child 0, } }
brina_proto::message_selector! {
  tagged KnownSelector [; A] KnownIndex 1 {
    child want_child set_child set_child_in: ChildSelector<A> = Child 0,
    own want_own set_own set_own_in: () = Own 1,
  }
}

struct Nested<A: Allocator + Clone = Global> {
  common: CommonSelector<A>,
  own: bool,
  row: Option<KnownSelector<A>>,
}
impl<A: Allocator + Clone> Clone for Nested<A> {
  fn clone(&self) -> Self {
    Self {
      common: self.common.clone(),
      own: self.own,
      row: self.row.clone(),
    }
  }
}
impl<A: Allocator + Clone> PartialEq for Nested<A> {
  fn eq(&self, other: &Self) -> bool {
    self.common == other.common && self.own == other.own && self.row == other.row
  }
}
impl<A: Allocator + Clone> Eq for Nested<A> {}
impl<A: Allocator + Clone> Hash for Nested<A> {
  fn hash<H: Hasher>(&self, state: &mut H) {
    self.common.hash(state);
    self.own.hash(state);
    self.row.hash(state);
  }
}
impl<A: Allocator + Clone> fmt::Debug for Nested<A> {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.debug_struct("Nested")
      .field("common", &self.common)
      .field("own", &self.own)
      .field("row", &self.row)
      .finish()
  }
}
impl<A: Allocator + Clone> Nested<A> {
  fn normalize(&mut self) {
    if self.common.is_all() {
      self.own = false;
    }
    if let Some(row) = &self.row {
      if self.common.is_all() && row.is_all() {
        self.row = None;
      } else if !self.common.is_all()
        && !row.is_all()
        && row.want_child() == self.common.want_child()
      {
        self.own = row.contains(KnownIndex::Own);
        self.row = None;
      } else {
        self.own = false;
      }
    }
  }
  fn known_child(&self) -> Want<'_, ChildSelector<A>> {
    self
      .row
      .as_ref()
      .map_or_else(|| self.common.want_child(), KnownSelector::want_child)
  }
  fn known_own(&self) -> bool {
    self.row.as_ref().map_or_else(
      || self.common.is_all() || self.own,
      |row| row.contains(KnownIndex::Own),
    )
  }
  fn projected_len(&self) -> usize {
    match self.common.want_child() {
      Want::None | Want::All => 1,
      Want::Part(child) => 2 + child.encoded_len(),
    }
  }
  fn write_projected(&self, out: &mut Out<'_>) -> Result<(), EncodeError> {
    match self.common.want_child() {
      Want::None => out.put(&[4]),
      Want::All => out.put(&[6]),
      Want::Part(child) => {
        out.put(&[13, 1])?;
        child.write(out)
      }
    }
  }
}
impl<A: Allocator + Clone> Selector for Nested<A> {
  const ALL: Self = Self {
    common: <CommonSelector<A> as Selector>::ALL,
    own: false,
    row: None,
  };
  type Held<B: Allocator + Clone> = Part<Self, B>;
  fn is_all(&self) -> bool {
    self.common.is_all() && self.row.is_none()
  }
  fn is_none(&self) -> bool {
    self.common.is_none() && !self.known_own() && self.row.as_ref().is_none_or(Selector::is_none)
  }
  fn flip(&mut self) {
    let all = self.common.is_all();
    self.common.flip();
    self.own = if all { false } else { !self.own };
    if let Some(row) = &mut self.row {
      row.flip();
    }
    self.normalize();
  }
  fn is_subset_of(&self, wider: &Self) -> bool {
    self.common.is_subset_of(&wider.common)
      && within(self.known_child(), wider.known_child())
      && (!self.known_own() || wider.known_own())
  }
}

// A row inherits the other side's common fields before the two common rows are merged.
fn add_common<A: Allocator + Clone>(
  row: &mut KnownSelector<A>,
  common: &CommonSelector<A>,
  own: bool,
  budget: &mut Budget<A>,
) -> Result<(), MergeError> {
  if common.is_all() {
    *row = <KnownSelector<A> as Selector>::ALL;
    return Ok(());
  }
  let wanted = common.contains(CommonIndex::Child);
  merge_ref_field::<ChildSelector<A>, _, A>(
    row.contains(KnownIndex::Child),
    &mut row.child,
    wanted,
    &common.child,
    budget,
  )?;
  if wanted {
    row.__places = row.__places.with(KnownIndex::Child.place());
  }
  if own {
    row.insert(KnownIndex::Own);
  }
  Ok(())
}
impl<A: Allocator + Clone> Merge<A> for Nested<A> {
  fn merge(&mut self, mut other: Self, budget: &mut Budget<A>) -> Result<(), MergeError> {
    let result = match (&mut self.row, other.row.take()) {
      (Some(row), Some(other)) => row.merge(other, budget),
      (Some(row), None) => add_common(row, &other.common, other.own, budget),
      (slot @ None, Some(mut row)) => match add_common(&mut row, &self.common, self.own, budget) {
        Ok(()) => {
          *slot = Some(row);
          Ok(())
        }
        Err(error) => Err(error),
      },
      (None, None) => Ok(()),
    };
    if let Err(error) = result {
      self.normalize();
      return Err(error);
    }
    if let Err(error) = self.common.merge(other.common, budget) {
      self.normalize();
      return Err(error);
    }
    self.own |= other.own;
    self.normalize();
    Ok(())
  }
}
impl<A: Allocator + Clone> WireSelector for Nested<A> {
  fn encoded_len(&self) -> usize {
    self.common.encoded_len()
      + self.row.as_ref().map_or_else(
        || {
          if self.own {
            3 + self.projected_len()
          } else {
            0
          }
        },
        |row| 3 + row.encoded_len(),
      )
  }
  fn write(&self, out: &mut Out<'_>) -> Result<(), EncodeError> {
    if self.row.is_some() || self.own {
      out.put(&[7, 0xac, 2])?;
    }
    self.common.write(out)?;
    if let Some(row) = &self.row {
      row.write(out)?;
    } else if self.own {
      self.write_projected(out)?;
    }
    Ok(())
  }
  fn says_nothing(&self) -> bool {
    self.common.says_nothing() && !self.own && self.row.is_none()
  }
}
impl<A: Allocator + Clone> ReadSelector<A> for Nested<A> {
  fn read(
    &mut self,
    r: &mut Reader<'_>,
    report: &mut UnknownPart<A>,
    cx: &mut DecodeCx<'_, Sheer, A>,
  ) -> Result<(), DecodeError> {
    read_interface(self, r, report, cx)
  }
}
impl<A: Allocator + Clone> ReadInterface<A> for Nested<A> {
  type Common = CommonSelector<A>;
  fn clear_types(&mut self) {
    self.own = false;
    self.row = None;
  }
  fn common_mut(&mut self) -> &mut Self::Common {
    &mut self.common
  }
  fn knows(&self, id: u32) -> bool {
    id == 300
  }
  fn read_known(
    &mut self,
    _: u32,
    r: &mut Reader<'_>,
    report: &mut UnknownPart<A>,
    cx: &mut DecodeCx<'_, Sheer, A>,
  ) -> Result<(), DecodeError> {
    self.row = Some(<KnownSelector<A> as Selector>::ALL);
    self.row.as_mut().unwrap().read(r, report, cx)
  }
  fn exclude_unknown(
    &mut self,
    _: u32,
    _: bool,
    at: usize,
    _: &mut DecodeCx<'_, Sheer, A>,
  ) -> Result<(), DecodeError> {
    Err(DecodeError::new(DecodeErrorKind::InvalidSelector, at))
  }
  fn finish_read(&mut self) {}
  fn mark_reported(&mut self, _: u32, _: bool) {}
  fn reported_ids(&self) -> impl Iterator<Item = u32> {
    core::iter::empty()
  }
  fn normalize(&mut self) {
    Nested::normalize(self);
  }
}
const VECTORS: &[(&[u8], &[u8], &[u8])] = &[
  (
    &[7, 0xac, 2, 0, 5, 1, 4],
    &[5, 1, 0x11, 1, 2],
    &[7, 0xac, 2, 5, 1, 0x11, 1, 2, 5, 1, 0x19, 2, 2],
  ),
  (
    &[7, 0xac, 2, 5, 1, 2, 5, 1, 4],
    &[5, 1, 0x11, 1, 2],
    &[7, 0xac, 2, 5, 1, 0x15, 2, 2, 5, 1, 0x19, 2, 2],
  ),
];
fn decode<'a>(bytes: &[u8], arena: &'a heap::Arena) -> Nested<&'a heap::Arena> {
  let (value, report) = selector::decode_in(bytes, &Context::default(), arena).unwrap();
  assert!(report.is_none());
  value
}

#[test]
fn nested_known_union_copies_only_the_missing_b() {
  for &(a, b, expected) in VECTORS {
    for reverse in [false, true] {
      let source = heap::Arena::new();
      let dest = heap::Arena::new();
      let mut left = decode(if reverse { b } else { a }, &source);
      let right = decode(if reverse { a } else { b }, &source);
      let bytes = size_of::<BSelector<&heap::Arena>>();
      let mut budget = Budget::new_in(Limits::DEFAULT.with_element_memory(bytes), &dest);
      heap::without_heap(|| left.merge(right, &mut budget)).unwrap();
      assert_eq!((dest.asked(), dest.given()), (1, bytes));
      let wire = selector::to_vec(&left).unwrap();
      assert_eq!(wire, expected);
      assert_eq!(decode(&wire, &source), left);
    }
  }
  let a = [7, 0xac, 2, 0, 4];
  let b = [5, 1, 0x11, 1, 2];
  let expected = [7, 0xac, 2, 5, 1, 0x11, 1, 2, 0x0d, 1, 0x11, 1, 2];
  for reverse in [false, true] {
    let source = heap::Arena::new();
    let dest = heap::Arena::granting(0);
    let mut left = decode(if reverse { &b } else { &a }, &source);
    let right = decode(if reverse { &a } else { &b }, &source);
    let mut budget = Budget::new_in(Limits::DEFAULT.with_element_memory(0), &dest);
    heap::without_heap(|| left.merge(right, &mut budget)).unwrap();
    assert_eq!(dest.asked(), 0);
    assert_eq!(selector::to_vec(&left).unwrap(), expected);
  }
}
#[test]
fn nested_known_refusal_keeps_a_valid_subset() {
  for &(a, b, expected) in VECTORS {
    for reverse in [false, true] {
      for deny in [false, true] {
        let source = heap::Arena::new();
        let dest = heap::Arena::granting(if deny { 0 } else { usize::MAX });
        let mut left = decode(if reverse { b } else { a }, &source);
        let before = decode(if reverse { b } else { a }, &source);
        let right = decode(if reverse { a } else { b }, &source);
        let union = decode(expected, &source);
        let bytes = size_of::<BSelector<&heap::Arena>>();
        let limit = if deny { bytes } else { bytes - 1 };
        let mut budget = Budget::new_in(Limits::DEFAULT.with_element_memory(limit), &dest);
        assert_eq!(
          heap::without_heap(|| left.merge(right, &mut budget)),
          Err(if deny {
            MergeError::OutOfMemory
          } else {
            MergeError::MemoryLimit
          })
        );
        assert!(before.is_subset_of(&left));
        assert!(left.is_subset_of(&union));
        let wire = selector::to_vec(&left).unwrap();
        assert_eq!(decode(&wire, &source), left);
        assert_eq!(dest.asked(), usize::from(deny));
      }
    }
  }
}
#[test]
fn absent_child_is_charged_for_child_and_b() {
  let a = [7, 0xac, 2, 5, 1, 4, 4];
  let b = [5, 1, 0x11, 1, 2];
  let expected = [7, 0xac, 2, 5, 1, 0x19, 2, 2, 0x0d, 1, 0x11, 1, 2];
  for reverse in [false, true] {
    let source = heap::Arena::new();
    let dest = heap::Arena::new();
    let mut left = decode(if reverse { &b } else { &a }, &source);
    let right = decode(if reverse { &a } else { &b }, &source);
    let bytes = size_of::<ChildSelector<&heap::Arena>>() + size_of::<BSelector<&heap::Arena>>();
    let mut budget = Budget::new_in(Limits::DEFAULT.with_element_memory(bytes), &dest);
    heap::without_heap(|| left.merge(right, &mut budget)).unwrap();
    assert_eq!((dest.asked(), dest.given()), (2, bytes));
    assert_eq!(selector::to_vec(&left).unwrap(), expected);
  }
}
#[test]
fn all_child_after_merge_becomes_a_whole_parent_field() {
  let cx = Context::default();
  let decode_node = |bytes: &[u8]| selector::decode::<NodeSelector>(bytes, &cx).unwrap().0;
  let mut a = PageSelector::<NodeSelector>::NONE;
  a.set_items(decode_node(&[7, 5, 1, 0])).unwrap();
  let mut b = PageSelector::<NodeSelector>::NONE;
  b.set_items(decode_node(&[2])).unwrap();
  a.merge(b, &mut Budget::new(Limits::DEFAULT)).unwrap();
  assert!(matches!(a.want_items(), Want::All));
  let wire = selector::to_vec(&a).unwrap();
  assert_eq!(wire, [2]);
  assert_eq!(
    selector::decode::<PageSelector<NodeSelector>>(&wire, &cx)
      .unwrap()
      .0,
    a
  );
}

#[test]
fn explicit_row_clears_the_inherited_own_bit() {
  let arena = heap::Arena::new();
  let mut left = decode(&[7, 0xac, 2, 0, 4], &arena);
  let right = decode(&[7, 0xac, 2, 5, 1, 2, 5, 1, 4], &arena);
  left
    .merge(right, &mut Budget::new_in(Limits::DEFAULT, &arena))
    .unwrap();
  let wire = selector::to_vec(&left).unwrap();
  let again = decode(&wire, &arena);
  assert_eq!(left, again);
  let mut a = std::collections::hash_map::DefaultHasher::new();
  let mut b = std::collections::hash_map::DefaultHasher::new();
  left.hash(&mut a);
  again.hash(&mut b);
  assert_eq!(a.finish(), b.finish());
}

#[test]
fn nested_known_groupings_survive_wire_intermediates() {
  let a = [7, 0xac, 2, 2, 0];
  let b = [7, 0xac, 2, 5, 1, 4, 0x0d, 1, 0x19, 2, 2];
  let c = [7, 0xac, 2, 5, 1, 0x19, 2, 2, 0x0d, 1, 0x11, 1, 2];
  let expected = [7, 0xac, 2, 2, 0x0d, 1, 0x19, 2, 2];
  let arena = heap::Arena::new();
  let mut left = decode(&a, &arena);
  left
    .merge(
      decode(&b, &arena),
      &mut Budget::new_in(Limits::DEFAULT, &arena),
    )
    .unwrap();
  let intermediate = selector::to_vec(&left).unwrap();
  assert_eq!(intermediate, expected);
  let mut left = decode(&intermediate, &arena);
  left
    .merge(
      decode(&c, &arena),
      &mut Budget::new_in(Limits::DEFAULT, &arena),
    )
    .unwrap();
  let mut right = decode(&b, &arena);
  right
    .merge(
      decode(&c, &arena),
      &mut Budget::new_in(Limits::DEFAULT, &arena),
    )
    .unwrap();
  let intermediate = selector::to_vec(&right).unwrap();
  assert_eq!(
    intermediate,
    [7, 0xac, 2, 5, 1, 0x19, 2, 2, 0x0d, 1, 0x19, 2, 2]
  );
  let right = decode(&intermediate, &arena);
  let mut other = decode(&a, &arena);
  other
    .merge(right, &mut Budget::new_in(Limits::DEFAULT, &arena))
    .unwrap();
  assert_eq!(selector::to_vec(&left).unwrap(), expected);
  assert_eq!(selector::to_vec(&other).unwrap(), expected);
  assert_eq!(left, other);
}

brina_proto::message_selector! { tagged CopyLeaf [; A] CopyLeafIndex 1 { value want_value set_value set_value_in: () = Value 0, } }
brina_proto::message_selector! {
  tagged CopyChain [S; A] CopyChainIndex 1 {
    value want_value set_value set_value_in: S = Value 0,
    next want_next set_next set_next_in: CopyChain<S, A> = Next 1,
  }
}

#[test]
fn recursive_generic_clone_rebinds_and_refuses_without_fallback() {
  let leaf = CopyLeaf::of(&[CopyLeafIndex::Value]);
  let mut child = CopyChain::<CopyLeaf<Global>>::none();
  child.set_value(leaf).unwrap();
  let mut source = CopyChain::<CopyLeaf<Global>>::none();
  source.set_next(child).unwrap();
  let wire = selector::to_vec(&source).unwrap();
  let bytes = size_of::<CopyChain<CopyLeaf<&heap::Arena>, &heap::Arena>>()
    + size_of::<CopyLeaf<&heap::Arena>>();
  let dest = heap::Arena::new();
  let mut budget = Budget::new_in(Limits::DEFAULT.with_element_memory(bytes), &dest);
  let copied: CopyChain<CopyLeaf<&heap::Arena>, &heap::Arena> =
    heap::without_heap(|| source.try_clone_in(&mut budget)).unwrap();
  assert_eq!((dest.asked(), dest.given()), (2, bytes));
  assert_eq!(selector::to_vec(&copied).unwrap(), wire);
  let mut all_budget = Budget::new_in(Limits::DEFAULT.with_element_memory(0), &dest);
  let all = <CopyChain<CopyLeaf<Global>> as Selector>::ALL;
  let all_copy: CopyChain<CopyLeaf<&heap::Arena>, &heap::Arena> =
    heap::without_heap(|| all.try_clone_in(&mut all_budget)).unwrap();
  assert!(all_copy.is_all());
  assert_eq!(dest.asked(), 2);
  for deny in [false, true] {
    let arena = heap::Arena::granting(if deny { 0 } else { usize::MAX });
    let mut budget = Budget::new_in(
      Limits::DEFAULT.with_element_memory(if deny { bytes } else { bytes - 1 }),
      &arena,
    );
    let copy: Result<CopyChain<CopyLeaf<&heap::Arena>, &heap::Arena>, _> =
      heap::without_heap(|| source.try_clone_in(&mut budget));
    assert_eq!(
      copy.err(),
      Some(if deny {
        MergeError::OutOfMemory
      } else {
        MergeError::MemoryLimit
      })
    );
    assert!(arena.is_even());
  }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Refusal(u8);
impl Selector for Refusal {
  const ALL: Self = Self(3);
  type Held<A: Allocator + Clone> = Part<Self, A>;
  fn is_all(&self) -> bool {
    self.0 == 3
  }
  fn is_none(&self) -> bool {
    self.0 == 0
  }
  fn flip(&mut self) {
    self.0 ^= 3;
  }
  fn is_subset_of(&self, wider: &Self) -> bool {
    self.0 & !wider.0 == 0
  }
}
impl<A> Merge<A> for Refusal {
  fn merge(&mut self, other: Self, _: &mut Budget<A>) -> Result<(), MergeError> {
    self.0 |= other.0;
    Err(MergeError::MemoryLimit)
  }
}
impl<A> brina_proto::selector::MergeRef<A> for Refusal {
  fn merge_ref(&mut self, other: &Self, _: &mut Budget<A>) -> Result<(), MergeError> {
    self.0 |= other.0;
    Err(MergeError::MemoryLimit)
  }
}
impl<A> brina_proto::selector::TryCloneIn<A> for Refusal {
  type Output = Self;
  fn try_clone_into(&self, output: &mut Self, _: &mut Budget<A>) -> Result<(), MergeError> {
    *output = *self;
    Ok(())
  }
}
brina_proto::message_selector! {
  RefusingParent [S; A] RefusingIndex 1 {
    before want_before set_before set_before_in: () = Before 0,
    child want_child set_child set_child_in: S = Child 1,
    after want_after set_after set_after_in: () = After 2,
  }
}

#[test]
fn refusal_commits_processed_fields_and_normalizes_all() {
  use brina_proto::selector::MergeRef;
  for borrowed in [false, true] {
    let arena = heap::Arena::new();
    let mut left = RefusingParent::<Refusal, &heap::Arena>::none();
    left.set_child_in(Refusal(1), &arena).unwrap();
    let before = left.clone();
    let mut right = RefusingParent::<Refusal, &heap::Arena>::none();
    right.insert(RefusingIndex::Before);
    right.set_child_in(Refusal(2), &arena).unwrap();
    right.insert(RefusingIndex::After);
    let mut union = RefusingParent::<Refusal, &heap::Arena>::none();
    union.insert(RefusingIndex::Before);
    union.insert(RefusingIndex::Child);
    union.insert(RefusingIndex::After);
    let mut budget = Budget::new_in(Limits::DEFAULT.with_element_memory(0), &arena);
    let result = if borrowed {
      left.merge_ref(&right, &mut budget)
    } else {
      left.merge(right, &mut budget)
    };
    assert_eq!(result, Err(MergeError::MemoryLimit));
    assert!(before.is_subset_of(&left));
    assert!(left.is_subset_of(&union));
    assert!(left.contains(RefusingIndex::Before));
    assert!(matches!(left.want_child(), Want::All));
    assert!(!left.contains(RefusingIndex::After));
  }
}
impl<A: Allocator + Clone, B: Allocator + Clone> brina_proto::selector::TryCloneIn<B>
  for Nested<A>
{
  type Output = Nested<B>;
  fn try_clone_into(
    &self,
    output: &mut Self::Output,
    budget: &mut Budget<B>,
  ) -> Result<(), MergeError> {
    *output = <Nested<B> as Selector>::ALL;
    self.common.try_clone_into(&mut output.common, budget)?;
    output.own = self.own;
    if let Some(row) = &self.row {
      output.row = Some(<KnownSelector<B> as Selector>::ALL);
      if let Err(error) = row.try_clone_into(output.row.as_mut().unwrap(), budget) {
        output.normalize();
        return Err(error);
      }
    }
    output.normalize();
    Ok(())
  }
}

#[test]
fn nested_witness_clone_rebinds_through_the_real_wire() {
  let source = heap::Arena::new();
  let dest = heap::Arena::new();
  let input = VECTORS[0].2;
  let value = decode(input, &source);
  let bytes = 2 * (size_of::<ChildSelector<&heap::Arena>>() + size_of::<BSelector<&heap::Arena>>());
  let mut budget = Budget::new_in(Limits::DEFAULT.with_element_memory(bytes), &dest);
  let copied: Nested<&heap::Arena> =
    heap::without_heap(|| value.try_clone_in(&mut budget)).unwrap();
  assert_eq!((dest.asked(), dest.given()), (4, bytes));
  assert_eq!(selector::to_vec(&copied).unwrap(), input);
  assert_eq!(decode(input, &source), copied);
}

#[test]
fn node_clone_rebinds_entries_and_refuses_without_fallback() {
  let cx = Context::default();
  let source: NodeSelector = selector::decode(&[7, 5, 2, 0], &cx).unwrap().0;
  let wire = selector::to_vec(&source).unwrap();
  let measure = heap::Arena::new();
  let mut budget = Budget::new_in(Limits::DEFAULT, &measure);
  let copy: NodeSelector<&heap::Arena> =
    heap::without_heap(|| source.try_clone_in(&mut budget)).unwrap();
  let bytes = measure.given();
  assert!(bytes > 0);
  assert_eq!(selector::to_vec(&copy).unwrap(), wire);
  for (limit, grants, error) in [
    (bytes, usize::MAX, None),
    (bytes - 1, usize::MAX, Some(MergeError::MemoryLimit)),
    (bytes, 0, Some(MergeError::OutOfMemory)),
  ] {
    let arena = heap::Arena::granting(grants);
    let mut budget = Budget::new_in(Limits::DEFAULT.with_element_memory(limit), &arena);
    let result: Result<NodeSelector<&heap::Arena>, _> =
      heap::without_heap(|| source.try_clone_in(&mut budget));
    match error {
      Some(error) => {
        assert_eq!(result.err(), Some(error));
        assert!(arena.is_even());
      }
      None => assert_eq!(selector::to_vec(&result.unwrap()).unwrap(), wire),
    }
  }
}

#[test]
fn absent_child_failure_is_safe_at_each_allocation() {
  let a = [7, 0xac, 2, 5, 1, 4, 4];
  let b = [5, 1, 0x11, 1, 2];
  let expected = [7, 0xac, 2, 5, 1, 0x19, 2, 2, 0x0d, 1, 0x11, 1, 2];
  for reverse in [false, true] {
    for mode in 0..3 {
      let source = heap::Arena::new();
      let dest = heap::Arena::granting(if mode == 2 { 1 } else { usize::MAX });
      let mut left = decode(if reverse { &b } else { &a }, &source);
      let before = decode(if reverse { &b } else { &a }, &source);
      let right = decode(if reverse { &a } else { &b }, &source);
      let union = decode(&expected, &source);
      let outer = size_of::<ChildSelector<&heap::Arena>>();
      let inner = size_of::<BSelector<&heap::Arena>>();
      let limit = if mode == 0 {
        outer - 1
      } else {
        outer + inner - usize::from(mode == 1)
      };
      let mut budget = Budget::new_in(Limits::DEFAULT.with_element_memory(limit), &dest);
      let error = heap::without_heap(|| left.merge(right, &mut budget)).unwrap_err();
      assert_eq!(
        error,
        if mode == 2 {
          MergeError::OutOfMemory
        } else {
          MergeError::MemoryLimit
        }
      );
      assert!(before.is_subset_of(&left));
      assert!(left.is_subset_of(&union));
      let wire = selector::to_vec(&left).unwrap();
      assert_eq!(decode(&wire, &source), left);
      assert!(dest.is_even());
    }
  }
}
