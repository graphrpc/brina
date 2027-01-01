use brina_family::{
  node_selector::NodeSelector,
  numeric::{AlphaIndex, NodeFieldsSelector, PartialAlpha, PartialAlphaRef},
};
use brina_proto::{
  alloc::Allocator,
  brina::{self, Brina, Context, Out, Reader, selector},
  context::{Common, DecodeCx},
  error::{DecodeError, DecodeErrorKind},
  limits::{Budget, Limits},
  selector::{Merge, Selector},
};

#[path = "../../brina-proto/tests/allocators/heap.rs"]
#[allow(dead_code)]
mod heap;

// This bounded reader exercises recursive selectors and the typed reader with
// a 100-type registry. It does not implement arbitrary recursive selector merge.
brina_proto::message_selector! {
  tagged pub CategoryFieldsSelector [; A] CategoryFieldsIndex 1 {
    parent want_parent set_parent set_parent_in: CategoryFieldsSelector<A> = Parent 0,
    id want_id set_id set_id_in: () = Id 1,
  }
}
const fn category_types() -> [u32; 100] {
  let mut ids = [0; 100];
  let mut n = 0;
  while n < ids.len() {
    ids[n] = n as u32 + 1;
    n += 1;
  }
  ids
}
const CATEGORY_TYPES: [u32; 100] = category_types();
struct CategoryEntry<A: Allocator + Clone> {
  id: u32,
  row: Option<CategoryFieldsSelector<A>>,
  reported: bool,
}
struct CategoryReader<A: Allocator + Clone> {
  common: CategoryFieldsSelector<A>,
  entry: Option<Box<CategoryEntry<A>, A>>,
}
impl<A: Allocator + Clone> CategoryReader<A> {
  fn entry(
    &mut self,
    id: u32,
    row: Option<CategoryFieldsSelector<A>>,
    at: usize,
    cx: &mut DecodeCx<'_, Brina, A>,
  ) -> Result<&mut CategoryEntry<A>, DecodeError> {
    if self.entry.is_some() {
      return Err(DecodeError::new(DecodeErrorKind::InvalidSelector, at));
    }
    cx.budget()
      .charge_elements(1, size_of::<CategoryEntry<A>>(), at)?;
    self.entry = Some(cx.budget().boxed(
      CategoryEntry {
        id,
        row,
        reported: false,
      },
      at,
    )?);
    Ok(self.entry.as_deref_mut().unwrap())
  }
}
impl<A: Allocator + Clone> brina_proto::brina::selector::by_type::ReadInterface<A>
  for CategoryReader<A>
{
  type Common = CategoryFieldsSelector<A>;
  fn clear_types(&mut self) {
    self.entry = None;
  }
  fn common_mut(&mut self) -> &mut Self::Common {
    &mut self.common
  }
  fn knows(&self, id: u32) -> bool {
    CATEGORY_TYPES.binary_search(&id).is_ok()
  }
  fn read_known(
    &mut self,
    id: u32,
    r: &mut Reader<'_>,
    report: &mut selector::UnknownPart<A>,
    cx: &mut DecodeCx<'_, Brina, A>,
  ) -> Result<(), DecodeError> {
    let entry = self.entry(
      id,
      Some(<CategoryFieldsSelector<A> as Selector>::ALL),
      r.offset(),
      cx,
    )?;
    selector::ReadSelector::read(entry.row.as_mut().unwrap(), r, report, cx)?;
    Ok(())
  }
  fn exclude_unknown(
    &mut self,
    id: u32,
    all: bool,
    at: usize,
    cx: &mut DecodeCx<'_, Brina, A>,
  ) -> Result<(), DecodeError> {
    self.entry(
      id,
      all.then_some(<CategoryFieldsSelector<A> as Selector>::ALL),
      at,
      cx,
    )?;
    Ok(())
  }
  fn finish_read(&mut self) {}
  fn mark_reported(&mut self, id: u32, reported: bool) {
    let entry = self.entry.as_deref_mut().unwrap();
    assert_eq!(entry.id, id);
    entry.reported = reported;
  }
  fn reported_ids(&self) -> impl Iterator<Item = u32> {
    self
      .entry
      .iter()
      .filter(|entry| entry.reported)
      .map(|entry| entry.id)
  }
  fn normalize(&mut self) {
    if self.entry.as_ref().is_some_and(|entry| match &entry.row {
      Some(row) => row == &self.common,
      None => self.common.is_none(),
    }) {
      self.entry = None;
    }
  }
}
fn read_category<A: Allocator + Clone>(
  input: &[u8],
  context: &Context,
  alloc: A,
) -> Result<(CategoryReader<A>, selector::UnknownPart<A>), DecodeError> {
  let mut state = CategoryReader {
    common: CategoryFieldsSelector::none(),
    entry: None,
  };
  let (_, mut report) = selector::decode_in::<(), _>(&[1], context, alloc.clone())?;
  let mut cx = DecodeCx::new_in(context, alloc);
  let mut reader = Reader::new(input);
  selector::by_type::read_interface(&mut state, &mut reader, &mut report, &mut cx)?;
  assert!(reader.is_empty());
  Ok((state, report))
}
fn write_category<A: Allocator + Clone>(state: &CategoryReader<A>) -> Vec<u8> {
  use brina_proto::brina::selector::WireSelector;
  let common = selector::to_vec(&state.common).unwrap();
  let Some(entry) = state.entry.as_ref() else {
    return common;
  };
  let row = entry
    .row
    .as_ref()
    .map(|row| selector::to_vec(row).unwrap())
    .unwrap_or_else(|| vec![0]);
  if row == common {
    return common;
  }
  if row == [0] && state.common.says_nothing() {
    return common;
  }
  let mut output = vec![0; common.len() + row.len() + 12];
  let n = Out::fill(&mut output[..], |out| {
    out.varint32(7)?;
    out.varint32(entry.id)?;
    state.common.write(out)?;
    if let Some(row) = &entry.row {
      row.write(out)
    } else {
      out.put(&[0])
    }
  })
  .unwrap()
  .len();
  output.truncate(n);
  output
}
#[test]
fn category_recursive_registry_and_invisible_rows() {
  let cx = Context::default();
  let arena = heap::Arena::new();
  let deep = [5, 1, 5, 1, 5, 1, 4];
  let (sel, report) = heap::without_heap(|| read_category(&deep, &cx, &arena).unwrap());
  assert!(report.is_none());
  assert_eq!(
    arena.asked(),
    3,
    "one root and exactly three held selectors"
  );
  let mut current = &sel.common;
  let mut selectors = 1;
  while let brina_proto::selector::Want::Part(parent) = current.want_parent() {
    selectors += 1;
    current = parent;
  }
  assert_eq!(selectors, 4);
  assert!(matches!(
    current.want_id(),
    brina_proto::selector::Want::All
  ));
  assert_eq!(write_category(&sel), deep);
  drop(report);
  drop(sel);
  assert!(arena.is_even());
  let shallow =
    Context::default().with_common(Common::default().with_limits(Limits::default().with_depth(2)));
  assert_eq!(
    read_category(&deep, &shallow, brina_proto::alloc::Global)
      .err()
      .unwrap()
      .kind(),
    DecodeErrorKind::DepthLimit
  );

  let (named, report) = read_category(&[7, 50, 2, 4], &cx, brina_proto::alloc::Global).unwrap();
  assert!(report.is_none());
  assert!(CATEGORY_TYPES.binary_search(&50).is_ok());
  assert_eq!(write_category(&named), [7, 50, 2, 4]);

  let (invisible, report) =
    read_category(&[7, 105, 5, 1, 8, 0], &cx, brina_proto::alloc::Global).unwrap();
  assert!(!invisible.common.is_none());
  assert!(brina_proto::brina::selector::WireSelector::says_nothing(
    &invisible.common
  ));
  assert_eq!(write_category(&invisible), [0]);
  assert_eq!(report.as_bytes(), [7, 105, 5, 1, 8, 0]);
}

// Raw unknown rows are kept apart from the locally resolved selector.
brina_proto::message_selector! {
  tagged inside RawRow [] RawIndex 1 {
    a want_a set_a: () = A 0,
    b want_b set_b: () = B 1,
    c want_c set_c: () = C 2,
  }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Raw {
  common: NodeFieldsSelector,
  unknown: Option<RawRow>,
}

impl Raw {
  fn read(bytes: &[u8]) -> Self {
    let cx = Context::default();
    let (common, unknown) = if bytes.first() == Some(&7) {
      assert_eq!(bytes.len(), 4, "raw by-type {bytes:x?}");
      assert_eq!(bytes[1], 5);
      let (common, _) = selector::decode::<NodeFieldsSelector>(&bytes[2..3], &cx).unwrap();
      let (row, _) = selector::decode::<RawRow>(&bytes[3..4], &cx).unwrap();
      (common, Some(row))
    } else {
      let (common, _) = selector::decode::<NodeFieldsSelector>(bytes, &cx).unwrap();
      (common, None)
    };
    Self { common, unknown }
  }

  fn bytes(&self) -> Vec<u8> {
    let mut bytes = Vec::new();
    if self.unknown.is_some() {
      bytes.extend_from_slice(&[7, 5]);
    }
    bytes.extend(selector::to_vec(&self.common).unwrap());
    if let Some(row) = &self.unknown {
      bytes.extend(selector::to_vec(row).unwrap());
    }
    bytes
  }

  fn merged(self, other: Self) -> Self {
    use selector::by_type::{merge_unknown, normalize_unknown};
    let mut common = self.common.clone();
    let mut budget = Budget::new(Limits::DEFAULT);
    common.merge(other.common.clone(), &mut budget).unwrap();
    let row = merge_unknown(
      self.unknown,
      &self.common,
      other.unknown,
      &other.common,
      &mut budget,
    )
    .unwrap();
    Self {
      unknown: normalize_unknown(row, &common),
      common,
    }
  }

  fn flipped(self) -> Self {
    use selector::by_type::{flip_unknown, normalize_unknown};
    let mut common = self.common;
    common.flip();
    Self {
      unknown: normalize_unknown(flip_unknown(self.unknown, RawRow::NONE), &common),
      common,
    }
  }

  // Interpret the raw row under a newer schema that knows type 5.
  fn in_new_type(&self, places: [u32; 2]) -> RawRow {
    use brina_family::numeric::NodeFieldsIndex;
    if let Some(row) = &self.unknown {
      return row.clone();
    }
    if self.common.is_all() {
      return RawRow::ALL;
    }
    let mut row = RawRow::NONE;
    for (common, target) in [NodeFieldsIndex::Id, NodeFieldsIndex::Code]
      .into_iter()
      .zip(places)
    {
      if self.common.contains(common) {
        row.insert(RawIndex::at(target).unwrap());
      }
    }
    row
  }
}

fn unhex(input: &str) -> Vec<u8> {
  let (pairs, rest) = input.as_bytes().as_chunks::<2>();
  assert!(rest.is_empty());
  pairs
    .iter()
    .map(|pair| {
      let digits = std::str::from_utf8(pair).unwrap();
      u8::from_str_radix(digits, 16).unwrap()
    })
    .collect()
}

#[test]
#[cfg_attr(miri, ignore = "needs python3")]
fn raw_algebra_matches_python_reference() {
  // The oracle evaluates the in-tree reference itself, not a second Rust algorithm.
  let program = r#"
import itertools, random, runpy, sys
from pathlib import Path
sys.path.insert(0, str(Path(sys.argv[1]).parent))
m = runpy.run_path(sys.argv[1])
ByType, Interface = m['ByType'], m['Interface']
ALL, named = m['EVERYTHING'], m['named']
write, merge, flip = m['write_selector'], m['merge'], m['flip']
schema = Interface(dict.fromkeys((1,3)), {})
none = {}
def construct(common, row=None):
    if row is None or (common == none and row == none) or (common == ALL and row == ALL):
        return common
    return ByType(common, {5: row})
def text(s): return write(s).hex()
common = [none, named(0), named(1), named(0,1), ALL]
rows = [named(*(p for p in range(3) if mask & (1 << p))) for mask in range(8)] + [ALL]
selectors = []
for c in common:
    selectors.append(construct(c))
    for r in rows:
        if (c == none and r == none) or (c == ALL and r == ALL): continue
        selectors.append(construct(c, r))
assert len(selectors) == 48 and len({text(s) for s in selectors}) == 48
for s in selectors:
    print('F', text(s), text(flip(s, schema)))
for a, b in itertools.product(selectors, repeat=2):
    out = merge(a, b, schema)
    assert out == merge(b, a, schema)
    print('M', text(a), text(b), text(out))
rng = random.Random(20261227)
for _ in range(4096):
    a, b, c = (rng.choice(selectors) for _ in range(3))
    left = merge(merge(a,b,schema),c,schema)
    right = merge(a,merge(b,c,schema),schema)
    if left != right:
        raise SystemExit('ASSOCIATIVITY FAILURE ' + ' '.join(map(text, (a,b,c,left,right))))
    print('A', text(a), text(b), text(c), text(left))
"#;
  let reference = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
    .join("../brina-proto/tests/reference/selection.py");
  let run_python = |bin: &str| {
    std::process::Command::new(bin)
      .arg("-I")
      .arg("-c")
      .arg(program)
      .arg(&reference)
      .output()
  };
  let output = if cfg!(windows) {
    match run_python("python") {
      Ok(output) => output,
      Err(_) => run_python("python3").expect("run Python reference"),
    }
  } else {
    run_python("python3").expect("run Python reference")
  };
  assert!(
    output.status.success(),
    "reference failed: {}",
    String::from_utf8_lossy(&output.stderr)
  );
  let text = std::str::from_utf8(&output.stdout).unwrap();
  let mut counts = [0; 3];
  for line in text.lines() {
    let words: Vec<_> = line.split_whitespace().collect();
    let a = Raw::read(&unhex(words[1]));
    assert_eq!(a.bytes(), unhex(words[1]), "raw roundtrip {line}");
    let (actual, expected) = match words[0] {
      "F" => {
        counts[0] += 1;
        (a.flipped(), unhex(words[2]))
      }
      "M" => {
        counts[1] += 1;
        let b = Raw::read(&unhex(words[2]));
        let forward = a.clone().merged(b.clone());
        assert_eq!(forward, b.clone().merged(a.clone()), "commutativity {line}");
        for places in [[0, 2], [1, 2]] {
          let mut wished = a.in_new_type(places);
          wished
            .merge(b.in_new_type(places), &mut Budget::new(Limits::DEFAULT))
            .unwrap();
          assert!(
            wished.is_subset_of(&forward.in_new_type(places)),
            "lost wish {places:?} {line}"
          );
        }
        (forward, unhex(words[3]))
      }
      "A" => {
        counts[2] += 1;
        let b = Raw::read(&unhex(words[2]));
        let c = Raw::read(&unhex(words[3]));
        let left = a.clone().merged(b.clone()).merged(c.clone());
        assert_eq!(left, a.merged(b.merged(c)), "associativity {line}");
        (left, unhex(words[4]))
      }
      _ => panic!("bad reference line: {line}"),
    };
    assert_eq!(actual.bytes(), expected, "reference differs: {line}");
  }
  assert_eq!(counts, [48, 2304, 4096]);
}

#[test]
fn by_type_reports_preserve_rows_and_unknown_ids() {
  let cx = Context::default();
  for (input, written, report) in [
    (&[7, 5, 2, 4][..], &[7, 5, 2, 0][..], &[7, 5, 0, 4][..]),
    (&[7, 5, 2, 1][..], &[7, 5, 2, 1][..], &[0][..]),
    (&[7, 5, 2, 0][..], &[7, 5, 2, 0][..], &[0][..]),
    (&[7, 0xad, 2, 10, 2][..], &[2][..], &[7, 0xad, 2, 8, 0][..]),
    (
      &[7, 0xad, 2, 16, 16][..],
      &[0][..],
      &[7, 0xad, 2, 16, 16][..],
    ),
    (
      &[11, 5, 4, 2, 4, 8][..],
      &[11, 5, 4, 2, 0, 0][..],
      &[11, 5, 4, 0, 4, 8][..],
    ),
    (
      &[15, 5, 4, 3, 2, 4, 0, 8][..],
      &[15, 5, 4, 3, 2, 0, 0, 0][..],
      &[11, 5, 7, 0, 4, 8][..],
    ),
  ] {
    let (sel, unknown) = selector::decode::<NodeSelector>(input, &cx).unwrap();
    assert_eq!(
      selector::to_vec(&sel).unwrap(),
      written,
      "resolved {input:x?}"
    );
    assert_eq!(unknown.as_bytes(), report, "report {input:x?}");
  }
}

#[test]
fn selector_flip_complements_known_types_and_roundtrips() {
  let cx = Context::default();
  let mut sel = NodeSelector::<brina_proto::alloc::Global>::common(NodeFieldsSelector::NONE);
  sel.flip();
  let wire = selector::to_vec(&sel).unwrap();
  let (decoded, report) = selector::decode::<NodeSelector>(&wire, &cx).unwrap();
  assert!(report.is_none());
  assert_eq!(decoded, sel);
  assert!(sel.alpha().contains(AlphaIndex::Extra));
  assert!(sel.beta().contains(brina_family::numeric::BetaIndex::Extra));
  let (mut unknown, _) = selector::decode::<NodeSelector>(&[7, 5, 2, 0], &cx).unwrap();
  unknown.flip();
  assert!(unknown.common_for_unknown(5).is_none());
  assert_eq!(
    selector::to_vec(&unknown).unwrap(),
    [15, 5, 0xa7, 2, 1, 4, 0, 12, 12]
  );
}

#[test]
fn merging_unknown_rows_and_subset() {
  let cx = Context::default();
  let decode = |input: &[u8]| selector::decode::<NodeSelector>(input, &cx).unwrap().0;
  let mut left = decode(&[7, 5, 2, 0]);
  left
    .merge(
      NodeSelector::common(NodeFieldsSelector::NONE),
      &mut Budget::new(Limits::DEFAULT),
    )
    .unwrap();
  assert_eq!(selector::to_vec(&left).unwrap(), [7, 5, 2, 0]);
  assert!(!decode(&[2]).is_subset_of(&left));
  let mut joined = left.clone();
  joined
    .merge(decode(&[4]), &mut Budget::new(Limits::DEFAULT))
    .unwrap();
  assert_eq!(selector::to_vec(&joined).unwrap(), [7, 5, 6, 1]);
  assert!(decode(&[2]).is_subset_of(&joined));
  assert!(!joined.is_none());
  let mut both = left;
  both
    .merge(decode(&[7, 5, 4, 0]), &mut Budget::new(Limits::DEFAULT))
    .unwrap();
  assert_eq!(selector::to_vec(&both).unwrap(), [7, 5, 6, 0]);
}

#[test]
fn malformed_by_type_selectors_are_refused() {
  let cx = Context::default();
  for (bytes, kind, at) in [
    (&[7, 0, 2, 4][..], DecodeErrorKind::InvalidSelector, 1),
    (
      &[11, 5, 0, 2, 4, 6][..],
      DecodeErrorKind::InvalidSelector,
      2,
    ),
    (&[3, 2][..], DecodeErrorKind::InvalidSelector, 0),
    (&[7, 5, 1, 1][..], DecodeErrorKind::InvalidSelector, 3),
    (&[7, 5, 0, 0][..], DecodeErrorKind::InvalidSelector, 3),
    (
      &[7, 5, 7, 6, 2, 4, 2][..],
      DecodeErrorKind::InvalidSelector,
      2,
    ),
    (
      &[7, 5, 2, 7, 6, 2, 4][..],
      DecodeErrorKind::InvalidSelector,
      3,
    ),
    (
      &[11, 1, 0xff, 0xff, 0xff, 0xff, 15, 2, 4, 6][..],
      DecodeErrorKind::IntegerOverflow,
      2,
    ),
  ] {
    assert_eq!(
      selector::decode::<NodeSelector>(bytes, &cx).unwrap_err(),
      DecodeError::new(kind, at),
      "{bytes:x?}"
    );
  }
}

#[test]
fn interface_projects_common_fields_by_tag_not_rank() {
  let cx = Context::default();
  let (same, report) = selector::decode::<NodeSelector>(&[7, 0xac, 2, 4, 8], &cx).unwrap();
  assert!(report.is_none());
  assert_eq!(selector::to_vec(&same).unwrap(), [4]);
  let (different, report) = selector::decode::<NodeSelector>(&[7, 0xac, 2, 4, 4], &cx).unwrap();
  assert!(report.is_none());
  assert_eq!(selector::to_vec(&different).unwrap(), [7, 0xac, 2, 4, 4]);
}

#[test]
fn partial_numeric_strict_distinguishes_known_unselected() {
  use brina_family::numeric::AlphaSelector;
  let strict = Context::default().with_flag(brina::Flags::ERR_ON_UNKNOWN);
  let select = AlphaSelector::of(&[AlphaIndex::Id]);
  let known = [8, 1, 16, 2, 24, 3];
  let partial = brina::partial_decode::<PartialAlpha, _>(&known, &select, &strict).unwrap();
  assert_eq!(partial.id, Some(1));
  assert_eq!((partial.extra, partial.code), (None, None));
  let loan = brina::partial_decode::<PartialAlphaRef<'_>, _>(&known, &select, &strict).unwrap();
  assert_eq!(loan.id(), Some(1));
  let unknown = [8, 1, 16, 2, 24, 3, 32, 4];
  assert_eq!(
    brina::partial_decode::<PartialAlpha, _>(&unknown, &select, &strict).err(),
    Some(DecodeError::new(DecodeErrorKind::UnknownField, 6))
  );
  assert_eq!(
    brina::partial_decode::<PartialAlphaRef<'_>, _>(&unknown, &select, &strict).err(),
    Some(DecodeError::new(DecodeErrorKind::UnknownField, 6))
  );
}

#[test]
fn nested_unknown_rows_merge_without_allocation() {
  use selector::by_type::{flip_unknown, merge_unknown, normalize_unknown};
  let cx = Context::default();
  let arena = heap::Arena::new();
  let left =
    selector::decode_in::<CategoryFieldsSelector<&heap::Arena>, _>(&[5, 1, 2], &cx, &arena)
      .unwrap()
      .0;
  let right =
    selector::decode_in::<CategoryFieldsSelector<&heap::Arena>, _>(&[5, 1, 4], &cx, &arena)
      .unwrap()
      .0;
  let common = NodeFieldsSelector::NONE;
  let mut budget = Budget::new_in(Limits::DEFAULT, &arena);
  let joined = heap::without_heap(|| {
    normalize_unknown(
      merge_unknown(Some(left), &common, Some(right), &common, &mut budget).unwrap(),
      &common,
    )
    .unwrap()
  });
  assert_eq!(selector::to_vec(&joined).unwrap(), [5, 1, 6]);
  let empty = CategoryFieldsSelector::<&heap::Arena>::none();
  let flipped = heap::without_heap(|| flip_unknown(Some(joined), empty).unwrap());
  assert!(flipped.is_none());
  drop(flipped);
  assert!(arena.is_even());
}

#[test]
fn selector_entry_limits_use_the_requested_allocator() {
  let input = [7, 5, 2, 0];
  let context = Context::default();
  let arena = heap::Arena::granting(0);
  let error = heap::without_heap(|| {
    selector::decode_in::<NodeSelector<&heap::Arena>, _>(&input, &context, &arena)
  })
  .err()
  .unwrap();
  assert_eq!(error.kind(), DecodeErrorKind::OutOfMemory);
  assert_eq!(arena.asked(), 1);
  assert!(arena.is_even());

  let arena = heap::Arena::granting(0);
  let limited = Context::default()
    .with_common(Common::default().with_limits(Limits::DEFAULT.with_element_memory(0)));
  let error = heap::without_heap(|| {
    selector::decode_in::<NodeSelector<&heap::Arena>, _>(&input, &limited, &arena)
  })
  .err()
  .unwrap();
  assert_eq!(error.kind(), DecodeErrorKind::MemoryLimit);
  assert_eq!(arena.asked(), 0);
  assert!(arena.is_even());

  let arena = heap::Arena::new();
  let (sel, report) = heap::without_heap(|| {
    selector::decode_in::<NodeSelector<&heap::Arena>, _>(&input, &context, &arena).unwrap()
  });
  let copy = heap::without_heap(|| sel.clone());
  assert_eq!(sel, copy);
  assert_eq!(arena.asked(), 2);
  drop((sel, report, copy));
  assert!(arena.is_even());
}

#[test]
fn many_named_rows_clone_and_compare() {
  const COUNT: usize = if cfg!(miri) { 128 } else { 4096 };
  let mut memory = vec![0; 2 * COUNT + 64];
  let length = Out::fill(&mut memory[..], |out| {
    out.varint64((COUNT as u64) * 4 + 3)?;
    out.varint32(500)?;
    for _ in 1..COUNT {
      out.varint32(1)?;
    }
    out.put(&[2])?;
    for _ in 0..COUNT {
      out.put(&[0])?;
    }
    Ok::<(), brina_proto::error::EncodeError>(())
  })
  .unwrap()
  .len();
  memory.truncate(length);
  std::thread::Builder::new()
    .stack_size(96 * 1024)
    .spawn(move || {
      let (sel, report) = selector::decode::<NodeSelector>(&memory, &Context::default()).unwrap();
      assert!(report.is_none());
      let clone = sel.clone();
      assert!(sel == clone, "clone changed named rows");
      assert!(heap::without_heap(
        || sel.is_subset_of(&clone) && clone.is_subset_of(&sel)
      ));
    })
    .unwrap()
    .join()
    .unwrap();
}
