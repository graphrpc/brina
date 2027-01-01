//! Replayable sources for lists, maps, sets, text and bytes.
//!
//! These adapters do not collect their inputs. Each takes an iterator that can be cloned, because
//! an encoder may walk it several times. The caller must supply the same items in the same order
//! on each walk: `Clone` alone does not promise that. Size and count checks catch some changes, but
//! cannot detect a change whose resulting length and counts still agree. An iterator's own `Clone`
//! may allocate. A source that can be walked only once can first be collected into a container of
//! the caller's choice.

use core::{
  borrow::Borrow,
  fmt::{self, Write as _},
};

use crate::{
  codec::{EachEntry, EachRef, Encode, PartialEncode, Select, Whole},
  context::{SizeCx, WriteCx},
  error::EncodeError,
  flavor::Flavor,
  marker::{BytesMarker, KeyMarker, ListMarker, MapMarker, SetMarker, StringMarker, Wire},
  shape::{Encodable, Never, Selectable},
  sheer::{Out, Sheer, WireType},
};

/// What a field of a whole message takes: a value that is written as `M`, and is whole itself.
///
/// It only names a set of bounds, and every type that meets them has it. A part of a message is written
/// as `M` too, and is no [`Selectable`]: a reader of the whole message would miss what it lacks.
#[diagnostic::on_unimplemented(
  message = "`{Self}` cannot stand in a field of a whole message that is written as `{M}`",
  note = "a part of a message stands in another part: write it with a selector, or make it whole with `complete()`",
  note = "a type of your own needs `Encode` for that marker, and `Selectable`"
)]
pub trait Source<F: Flavor, M: Wire<F>>: Encode<F, M> + Selectable {}

impl<F: Flavor, M: Wire<F>, T: Encode<F, M> + Selectable + ?Sized> Source<F, M> for T {}

/// A map entry that lends its key and value to a flavor's layout.
pub trait Entry<K: ?Sized, V: ?Sized> {
  /// Lends the key and value.
  fn parts(&self) -> (&K, &V);
}
impl<K: ?Sized, V: ?Sized, A: Borrow<K>, B: Borrow<V>> Entry<K, V> for (A, B) {
  fn parts(&self) -> (&K, &V) {
    (self.0.borrow(), self.1.borrow())
  }
}
impl<K: ?Sized, V: ?Sized, A: Borrow<K>, B: Borrow<V>> Entry<K, V> for &(A, B) {
  fn parts(&self) -> (&K, &V) {
    (self.0.borrow(), self.1.borrow())
  }
}

/// The key and value types yielded by an entry source.
#[doc(hidden)]
pub trait SourcePair: Entry<Self::Key, Self::Value> {
  /// The key as yielded by the source.
  type Key;
  /// The value as yielded by the source.
  type Value;
}
impl<K, V> SourcePair for (K, V) {
  type Key = K;
  type Value = V;
}
impl<K, V> SourcePair for &(K, V) {
  type Key = K;
  type Value = V;
}

/// A list supplied by a replayable iterator.
#[derive(Debug, Clone)]
pub struct Each<I>(I);

/// Makes a list source without collecting it.
///
/// The iterator must be cloneable. A source that can be walked only once is collected first.
///
/// Each walk begins with a clone of the iterator. Give one that lends, `each(list.iter())`: that of an
/// owned `Vec` copies the whole list each time, and nobody can refuse the memory.
///
/// ```compile_fail,E0277
/// use brina_proto::source::each;
/// let keys = std::collections::BTreeMap::from([(1_u32, 2_u32)]).into_keys();
/// let _ = each(keys);
/// ```
pub fn each<I: IntoIterator<IntoIter: Clone>>(items: I) -> Each<I::IntoIter> {
  Each(items.into_iter())
}
impl<I: Iterator<Item: Selectable>> Selectable for Each<I> {
  type Selector = <I::Item as Selectable>::Selector;
  type Null = Never;
}
impl<F: Flavor, M: Wire<F>, I: Iterator<Item: Encode<F, M>> + Clone> Encode<F, ListMarker<M>>
  for Each<I>
{
  fn encoded_len(&self, cx: &mut SizeCx<'_, F>) -> usize {
    F::list_len::<M, I::Item, _, _>(self.0.clone(), &Whole, cx)
  }
  fn encode(&self, out: &mut F::Writer<'_>, cx: &mut WriteCx<'_, F>) -> Result<(), EncodeError> {
    F::write_list::<M, I::Item, _, _>(self.0.clone(), &Whole, out, cx)
  }
}
impl<F: Flavor, M: Wire<F>, I: Iterator<Item: PartialEncode<F, M>> + Clone>
  PartialEncode<F, ListMarker<M>> for Each<I>
{
  fn partial_encoded_len(&self, sel: &M::Selector, cx: &mut SizeCx<'_, F>) -> usize {
    F::list_len::<M, I::Item, _, _>(self.0.clone(), &Select(sel), cx)
  }
  fn partial_encode(
    &self,
    sel: &M::Selector,
    out: &mut F::Writer<'_>,
    cx: &mut WriteCx<'_, F>,
  ) -> Result<(), EncodeError> {
    F::write_list::<M, I::Item, _, _>(self.0.clone(), &Select(sel), out, cx)
  }
}
impl<I: Iterator + Clone> EachRef<I::Item> for Each<I> {
  fn each<X>(&self, mut f: impl FnMut(&I::Item) -> Result<(), X>) -> Result<(), X> {
    self.0.clone().try_for_each(|item| f(&item))
  }
}

/// A set supplied by a replayable iterator.
#[derive(Debug, Clone)]
pub struct Distinct<I>(I);

/// Makes a set source. The caller supplies distinct items; a reader checks for duplicates.
pub fn distinct<I: IntoIterator<IntoIter: Clone>>(items: I) -> Distinct<I::IntoIter> {
  Distinct(items.into_iter())
}
impl<I: Iterator<Item: Selectable>> Selectable for Distinct<I> {
  type Selector = ();
  type Null = Never;
}
impl<F: Flavor, M: Wire<F> + KeyMarker, I: Iterator<Item: Encode<F, M>> + Clone>
  Encode<F, SetMarker<M>> for Distinct<I>
{
  fn encoded_len(&self, cx: &mut SizeCx<'_, F>) -> usize {
    F::list_len::<M, I::Item, _, _>(self.0.clone(), &Whole, cx)
  }
  fn encode(&self, out: &mut F::Writer<'_>, cx: &mut WriteCx<'_, F>) -> Result<(), EncodeError> {
    F::write_list::<M, I::Item, _, _>(self.0.clone(), &Whole, out, cx)
  }
}
impl<F: Flavor, M: Wire<F> + KeyMarker, I: Iterator<Item: Encode<F, M>> + Clone>
  PartialEncode<F, SetMarker<M>> for Distinct<I>
{
  fn partial_encoded_len(&self, _: &(), cx: &mut SizeCx<'_, F>) -> usize {
    <Self as Encode<F, SetMarker<M>>>::encoded_len(self, cx)
  }
  fn partial_encode(
    &self,
    _: &(),
    out: &mut F::Writer<'_>,
    cx: &mut WriteCx<'_, F>,
  ) -> Result<(), EncodeError> {
    <Self as Encode<F, SetMarker<M>>>::encode(self, out, cx)
  }
}
impl<I: Iterator + Clone> EachRef<I::Item> for Distinct<I> {
  fn each<X>(&self, mut f: impl FnMut(&I::Item) -> Result<(), X>) -> Result<(), X> {
    self.0.clone().try_for_each(|item| f(&item))
  }
}

/// A map supplied by a replayable iterator of pairs.
#[derive(Debug, Clone)]
pub struct Entries<I>(I);

/// Makes a map source. The caller supplies distinct keys; a reader checks for duplicates.
pub fn entries<I: IntoIterator<IntoIter: Clone>>(items: I) -> Entries<I::IntoIter>
where
  I::Item: SourcePair,
{
  Entries(items.into_iter())
}
impl<I: Iterator<Item: SourcePair<Value: Selectable>>> Selectable for Entries<I> {
  type Selector = <<I::Item as SourcePair>::Value as Selectable>::Selector;
  type Null = Never;
}
impl<F, KM, VM, I> Encode<F, MapMarker<KM, VM>> for Entries<I>
where
  F: Flavor,
  KM: Wire<F> + KeyMarker,
  VM: Wire<F>,
  I: Iterator + Clone,
  I::Item: SourcePair + Entry<<I::Item as SourcePair>::Key, <I::Item as SourcePair>::Value>,
  <I::Item as SourcePair>::Key: Encode<F, KM>,
  <I::Item as SourcePair>::Value: Encode<F, VM>,
{
  fn encoded_len(&self, cx: &mut SizeCx<'_, F>) -> usize {
    F::map_len::<KM, VM, <I::Item as SourcePair>::Key, <I::Item as SourcePair>::Value, _, _>(
      self.0.clone(),
      &Whole,
      cx,
    )
  }
  fn encode(&self, out: &mut F::Writer<'_>, cx: &mut WriteCx<'_, F>) -> Result<(), EncodeError> {
    F::write_map::<KM, VM, <I::Item as SourcePair>::Key, <I::Item as SourcePair>::Value, _, _>(
      self.0.clone(),
      &Whole,
      out,
      cx,
    )
  }
}
impl<F, KM, VM, I> PartialEncode<F, MapMarker<KM, VM>> for Entries<I>
where
  F: Flavor,
  KM: Wire<F> + KeyMarker,
  VM: Wire<F>,
  I: Iterator + Clone,
  I::Item: SourcePair + Entry<<I::Item as SourcePair>::Key, <I::Item as SourcePair>::Value>,
  <I::Item as SourcePair>::Key: Encode<F, KM>,
  <I::Item as SourcePair>::Value: PartialEncode<F, VM>,
{
  fn partial_encoded_len(&self, sel: &VM::Selector, cx: &mut SizeCx<'_, F>) -> usize {
    F::map_len::<KM, VM, <I::Item as SourcePair>::Key, <I::Item as SourcePair>::Value, _, _>(
      self.0.clone(),
      &Select(sel),
      cx,
    )
  }
  fn partial_encode(
    &self,
    sel: &VM::Selector,
    out: &mut F::Writer<'_>,
    cx: &mut WriteCx<'_, F>,
  ) -> Result<(), EncodeError> {
    F::write_map::<KM, VM, <I::Item as SourcePair>::Key, <I::Item as SourcePair>::Value, _, _>(
      self.0.clone(),
      &Select(sel),
      out,
      cx,
    )
  }
}
impl<I> EachEntry<<I::Item as SourcePair>::Key, <I::Item as SourcePair>::Value> for Entries<I>
where
  I: Iterator + Clone,
  I::Item: SourcePair,
{
  fn each<X>(
    &self,
    mut f: impl FnMut(&<I::Item as SourcePair>::Key, &<I::Item as SourcePair>::Value) -> Result<(), X>,
  ) -> Result<(), X> {
    self.0.clone().try_for_each(|item| {
      let (key, value) = Entry::parts(&item);
      f(key, value)
    })
  }
}

/// Text or bytes made from replayable pieces and a separator.
#[derive(Debug, Clone)]
pub struct Joined<I, S> {
  pieces: I,
  separator: S,
}

/// Joins replayable text or byte pieces with a runtime separator, without collecting them.
///
/// The field's marker chooses text or bytes. The iterator is cloned for each walk; its own
/// `Clone` implementation may allocate.
pub fn joined<I: IntoIterator<IntoIter: Clone>, S>(
  pieces: I,
  separator: S,
) -> Joined<I::IntoIter, S> {
  Joined {
    pieces: pieces.into_iter(),
    separator,
  }
}

impl<I, S> Selectable for Joined<I, S> {
  type Selector = ();
  type Null = Never;
}

fn delimited_len(length: usize) -> usize {
  length.saturating_add(varing::encoded_u64_varint_len(length as u64).get())
}

macro_rules! joined_impl {
  ($marker:ty, $piece:ty, $bytes:expr) => {
    impl<I, S> Encode<Sheer, $marker> for Joined<I, S>
    where
      I: Iterator + Clone,
      I::Item: AsRef<$piece>,
      S: AsRef<$piece>,
    {
      fn encoded_len(&self, _: &mut SizeCx<'_, Sheer>) -> usize {
        let mut length = 0usize;
        let mut first = true;
        for piece in self.pieces.clone() {
          if !first {
            length = length.saturating_add(self.separator.as_ref().len());
          }
          first = false;
          length = length.saturating_add(piece.as_ref().len());
        }
        delimited_len(length)
      }
      fn encode(&self, out: &mut Out<'_>, _: &mut WriteCx<'_, Sheer>) -> Result<(), EncodeError> {
        let at = out.mark();
        let mut first = true;
        for piece in self.pieces.clone() {
          if !first {
            out.put(($bytes)(self.separator.as_ref()))?;
          }
          first = false;
          out.put(($bytes)(piece.as_ref()))?;
        }
        out.put_len_before(at)
      }
    }
    impl<I, S> PartialEncode<Sheer, $marker> for Joined<I, S>
    where
      I: Iterator + Clone,
      I::Item: AsRef<$piece>,
      S: AsRef<$piece>,
    {
      fn partial_encoded_len(&self, _: &(), cx: &mut SizeCx<'_, Sheer>) -> usize {
        <Self as Encode<Sheer, $marker>>::encoded_len(self, cx)
      }
      fn partial_encode(
        &self,
        _: &(),
        out: &mut Out<'_>,
        cx: &mut WriteCx<'_, Sheer>,
      ) -> Result<(), EncodeError> {
        <Self as Encode<Sheer, $marker>>::encode(self, out, cx)
      }
    }
  };
}
fn text_bytes(text: &str) -> &[u8] {
  text.as_bytes()
}
fn byte_slice(bytes: &[u8]) -> &[u8] {
  bytes
}
joined_impl!(StringMarker, str, text_bytes);
joined_impl!(BytesMarker, [u8], byte_slice);

/// A text written from a [`Display`](fmt::Display) value without a `String`.
#[derive(Debug, Clone)]
pub struct Shown<T>(T);

/// Writes a `Display` value as text, including `format_args!`.
pub fn shown<T: fmt::Display>(value: T) -> Shown<T> {
  Shown(value)
}

struct Count(usize);
impl fmt::Write for Count {
  fn write_str(&mut self, s: &str) -> fmt::Result {
    self.0 = self.0.saturating_add(s.len());
    Ok(())
  }
}
struct Formatter<'a, 'b>(&'a mut Out<'b>, Option<EncodeError>);
impl fmt::Write for Formatter<'_, '_> {
  fn write_str(&mut self, s: &str) -> fmt::Result {
    if self.1.is_some() {
      return Err(fmt::Error);
    }
    self.0.put(s.as_bytes()).map_err(|error| {
      self.1 = Some(error);
      fmt::Error
    })
  }
}
impl<T: fmt::Display> Encode<Sheer, StringMarker> for Shown<T> {
  fn encoded_len(&self, _: &mut SizeCx<'_, Sheer>) -> usize {
    let mut count = Count(0);
    let _ = write!(count, "{}", self.0);
    delimited_len(count.0)
  }
  fn encode(&self, out: &mut Out<'_>, _: &mut WriteCx<'_, Sheer>) -> Result<(), EncodeError> {
    let at = out.mark();
    let mut formatter = Formatter(out, None);
    let formatted = write!(formatter, "{}", self.0);
    if let Some(error) = formatter.1 {
      return Err(error);
    }
    if formatted.is_err() {
      return Err(EncodeError::SizeMismatch);
    }
    formatter.0.put_len_before(at)
  }
}
impl<T: fmt::Display> PartialEncode<Sheer, StringMarker> for Shown<T> {
  fn partial_encoded_len(&self, _: &(), cx: &mut SizeCx<'_, Sheer>) -> usize {
    self.encoded_len(cx)
  }
  fn partial_encode(
    &self,
    _: &(),
    out: &mut Out<'_>,
    cx: &mut WriteCx<'_, Sheer>,
  ) -> Result<(), EncodeError> {
    self.encode(out, cx)
  }
}
impl<T> Selectable for Shown<T> {
  type Selector = ();
  type Null = Never;
}
impl<T: fmt::Display> Encodable<Sheer> for Shown<T> {
  type Value = StringMarker;
  type Single = StringMarker;
  type Element = StringMarker;
  const STREAM_ELEMENT: Option<WireType> = None;
}
