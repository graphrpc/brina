//! The codecs of the view of numbers.
//!
//! They are generic over the marker of the element, because the view knows only at run time how its
//! numbers stand. Where they stand as the marker asks, the bytes are copied: strict decoding has made
//! sure that no others mean the same. Otherwise each number is written anew.

use super::{
  Brina, Out, Reader, Record,
  flavor::{Packed, header, size_items, varint_len, write_items},
};
use crate::{
  codec::{
    Decode, Each, EachRef, Encode, Grow, PartialDecode, PartialEncode, Put, ReadList, Whole,
  },
  context::{DecodeCx, SizeCx, WriteCx},
  error::{DecodeError, DecodeErrorKind, Edited, EncodeError},
  limits::Budget,
  marker::{ListMarker, Marker, SetMarker, Wire},
  numbers::{Layout, Number, NumberItem, Numbers},
  shape::{IntoOwnedList, Keep},
};

/// How the values of a packed list stand when the marker of its element is `M`.
#[inline]
const fn layout<M: Wire<Brina>>() -> Layout {
  match M::FIXED {
    Some(_) => Layout::Fixed,
    None => Layout::Varint { zigzag: M::ZIGZAG },
  }
}

const OTHER_WIDTH: &str = "the raw value of this number has another width than its encoding";

/// Whether the raw values of `E` are as wide as the elements of `M`. A view that is read or written
/// with others is a mistake in an impl, and does not compile.
const fn same_width<M: Wire<Brina>, E: NumberItem>() -> bool {
  match M::FIXED {
    Some(width) => width == Numbers::<E>::WIDTH,
    None => true,
  }
}

/// The bitmap and the values, if the view holds them as `M` writes them.
#[inline]
fn held<'n, M: Wire<Brina>, E: NumberItem>(
  list: &Numbers<'n, E>,
) -> Option<(Option<&'n [u8]>, &'n [u8])> {
  const { assert!(same_width::<M, E>(), "{}", OTHER_WIDTH) }
  let (stands, validity, values) = list.as_packed()?;
  (stands == layout::<M>()).then_some((validity, values))
}

/// How many bytes the packed list of these numbers takes.
fn size<M, E>(list: &Numbers<'_, E>, cx: &mut SizeCx<'_, Brina>) -> usize
where
  M: Wire<Brina>,
  E: Encode<Brina, M> + NumberItem,
{
  let Some((validity, values)) = held::<M, E>(list) else {
    return size_items::<M, E, _, _>(list.iter(), &Whole, cx);
  };
  cx.delimited(|_| {
    let header = header(list.len() as u64, M::NULLABLE, validity.is_some());
    varint_len(header) + validity.map_or(0, <[u8]>::len) + values.len()
  })
}

/// Writes that list.
fn write<M, E>(
  list: &Numbers<'_, E>,
  out: &mut Out<'_>,
  cx: &mut WriteCx<'_, Brina>,
) -> Result<(), EncodeError>
where
  M: Wire<Brina>,
  E: Encode<Brina, M> + NumberItem,
{
  let Some((validity, values)) = held::<M, E>(list) else {
    return write_items::<M, E, _, _>(list.iter(), &Whole, out, cx);
  };
  cx.delimited(out, |out, _| {
    out.varint64(header(list.len() as u64, M::NULLABLE, validity.is_some()))?;
    if let Some(bits) = validity {
      out.put(bits)?;
    }
    out.put(values)
  })
}

/// The codecs of the view under `$marker`: a list, or a set, which has the same bytes. A number has
/// no parts, so each partial codec is the whole one.
///
/// A view of a set keeps what comes twice. To look for it would need memory.
macro_rules! packed_view {
  ($($marker:ident),*) => {$(
    impl<M, E> Encode<Brina, $marker<M>> for Numbers<'_, E>
    where
      M: Wire<Brina>,
      E: Encode<Brina, M> + NumberItem,
    {
      fn encoded_len(&self, cx: &mut SizeCx<'_, Brina>) -> usize {
        size::<M, E>(self, cx)
      }

      fn encode(&self, out: &mut Out<'_>, cx: &mut WriteCx<'_, Brina>) -> Result<(), EncodeError> {
        write::<M, E>(self, out, cx)
      }
    }

    impl<M, E> PartialEncode<Brina, $marker<M>> for Numbers<'_, E>
    where
      M: Wire<Brina>,
      E: Encode<Brina, M> + NumberItem,
    {
      fn partial_encoded_len(
        &self,
        _: &<$marker<M> as Marker>::Selector,
        cx: &mut SizeCx<'_, Brina>,
      ) -> usize {
        size::<M, E>(self, cx)
      }

      fn partial_encode(
        &self,
        _: &<$marker<M> as Marker>::Selector,
        out: &mut Out<'_>,
        cx: &mut WriteCx<'_, Brina>,
      ) -> Result<(), EncodeError> {
        write::<M, E>(self, out, cx)
      }
    }

    impl<'de: 'a, 'a, M, E> Decode<'de, Brina, $marker<M>> for Numbers<'a, E>
    where
      M: Wire<Brina>,
      E: Decode<'de, Brina, M> + NumberItem,
    {
      fn decode(r: &mut Reader<'de>, cx: &mut DecodeCx<'_, Brina>) -> Result<Self, DecodeError> {
        check::<M, E>(r, E::null, E::decode, cx).map(view::<M, E>)
      }

      fn merge(
        self,
        r: &mut Reader<'de>,
        cx: &mut DecodeCx<'_, Brina>,
      ) -> Result<Self, DecodeError> {
        let at = r.offset();
        let more = <Self as Decode<'de, Brina, $marker<M>>>::decode(r, cx)?;
        joined(self, more, at, cx)
      }
    }

    impl<'de: 'a, 'a, M, E> PartialDecode<'de, Brina, $marker<M>> for Numbers<'a, E>
    where
      M: Wire<Brina>,
      E: Decode<'de, Brina, M> + NumberItem,
    {
      fn partial_decode(
        r: &mut Reader<'de>,
        _: &<$marker<M> as Marker>::Selector,
        cx: &mut DecodeCx<'_, Brina>,
      ) -> Result<Self, DecodeError> {
        check::<M, E>(r, E::null, E::decode, cx).map(view::<M, E>)
      }

      fn partial_merge(
        self,
        r: &mut Reader<'de>,
        _: &<$marker<M> as Marker>::Selector,
        cx: &mut DecodeCx<'_, Brina>,
      ) -> Result<Self, DecodeError> {
        <Self as Decode<'de, Brina, $marker<M>>>::merge(self, r, cx)
      }
    }
  )*};
}
packed_view!(ListMarker, SetMarker);

impl<E: NumberItem> EachRef<E> for Numbers<'_, E> {
  #[inline]
  fn each<X>(&self, mut f: impl FnMut(&E) -> Result<(), X>) -> Result<(), X> {
    self.iter().try_for_each(|item| f(&item))
  }
}

/// The numbers of both, in a vector.
#[cfg(any(feature = "std", feature = "alloc"))]
fn joined<'a, E: NumberItem>(
  mut list: Numbers<'a, E>,
  more: Numbers<'a, E>,
  at: usize,
  cx: &mut DecodeCx<'_, Brina>,
) -> Result<Numbers<'a, E>, DecodeError> {
  list.add(more.iter(), cx.budget(), at)?;
  Ok(list)
}

/// Without a heap there is nowhere to add them up.
#[cfg(not(any(feature = "std", feature = "alloc")))]
fn joined<'a, E>(
  _: Numbers<'a, E>,
  _: Numbers<'a, E>,
  at: usize,
  _: &mut DecodeCx<'_, Brina>,
) -> Result<Numbers<'a, E>, DecodeError> {
  Err(DecodeError::new(DecodeErrorKind::MixedDelivery, at))
}

/// A list whose elements came in records of their own is collected.
#[cfg(any(feature = "std", feature = "alloc"))]
impl<'a, E: NumberItem> Grow<'a, Brina, E> for Numbers<'a, E> {
  fn grow(
    container: &mut Option<Self>,
    item: E,
    at: usize,
    _: Record<'a>,
    cx: &mut DecodeCx<'_, Brina>,
  ) -> Result<(), DecodeError> {
    let list = container.get_or_insert_with(Numbers::collected);
    list.add([item].into_iter(), cx.budget(), at)
  }

  fn join(
    self,
    more: Self,
    at: usize,
    _: Record<'a>,
    cx: &mut DecodeCx<'_, Brina>,
  ) -> Result<Self, DecodeError> {
    joined(self, more, at, cx)
  }
}

/// Without a heap the view walks the records of the stream. There is nowhere to add them up with
/// those of a packed record. So that is [`MixedDelivery`](DecodeErrorKind::MixedDelivery) wherever a
/// policy would add them up, which is `ProtobufMerge`, and so is a second packed record.
#[cfg(not(any(feature = "std", feature = "alloc")))]
impl<'a, E: NumberItem> Grow<'a, Brina, E> for Numbers<'a, E> {
  fn grow(
    container: &mut Option<Self>,
    _: E,
    at: usize,
    record: Record<'a>,
    _: &mut DecodeCx<'_, Brina>,
  ) -> Result<(), DecodeError> {
    match container {
      Some(list) => {
        if list.lengthen(|stretch| record.since(stretch)) {
          Ok(())
        } else {
          Err(DecodeError::new(DecodeErrorKind::MixedDelivery, at))
        }
      }
      None => {
        let (stretch, element) = (record.stretch(), record.element());
        *container = Some(Numbers::scattered(stretch, element, record.zigzag()));
        Ok(())
      }
    }
  }

  fn join(
    self,
    more: Self,
    at: usize,
    _: Record<'a>,
    cx: &mut DecodeCx<'_, Brina>,
  ) -> Result<Self, DecodeError> {
    joined(self, more, at, cx)
  }
}

impl<'a, M: Wire<Brina>, E: NumberItem> ReadList<'a, Brina, M, E> for Numbers<'a, E> {
  fn read(
    r: &mut Reader<'a>,
    null: impl Fn(usize, &mut DecodeCx<'_, Brina>) -> Result<Option<E>, DecodeError>,
    one: impl FnMut(&mut Reader<'a>, &mut DecodeCx<'_, Brina>) -> Result<E, DecodeError>,
    cx: &mut DecodeCx<'_, Brina>,
  ) -> Result<Self, DecodeError> {
    check::<M, E>(r, null, one, cx).map(view::<M, E>)
  }
}

/// Checks a list of numbers, and gives back where they stand. Nothing is charged, because nothing is
/// allocated.
///
/// Each number is read once, by `one`. Where every pattern of a fixed width is a number there is
/// nothing to learn from that: the count fits the bytes. Then only the nulls are looked at.
fn check<'de, M: Wire<Brina>, E: NumberItem>(
  r: &mut Reader<'de>,
  null: impl Fn(usize, &mut DecodeCx<'_, Brina>) -> Result<Option<E>, DecodeError>,
  one: impl FnMut(&mut Reader<'de>, &mut DecodeCx<'_, Brina>) -> Result<E, DecodeError>,
  cx: &mut DecodeCx<'_, Brina>,
) -> Result<Packed<'de>, DecodeError> {
  const { assert!(same_width::<M, E>(), "{}", OTHER_WIDTH) }
  let list = Packed::open::<M>(r)?;
  if M::FIXED.is_some() && <E::Number as Number>::EVERY_PATTERN {
    list.each_null::<M>(|at| match null(at, cx)? {
      Some(_) => Ok(()),
      None => Err(DecodeError::new(DecodeErrorKind::UnexpectedNullElement, at)),
    })?;
    return Ok(list);
  }
  list
    .clone()
    .read::<M, _, _>(&mut Each::new(null, one, Nowhere), cx)?;
  Ok(list)
}

/// A view of numbers that [`check`] has read.
#[inline]
fn view<M: Wire<Brina>, E: NumberItem>(list: Packed<'_>) -> Numbers<'_, E> {
  Numbers::packed(layout::<M>(), list.count, list.validity, list.values.rest())
}

/// Lets each element go.
struct Nowhere;

/// It makes no room, and pays nothing.
impl<E> Put<E> for Nowhere {
  #[inline]
  fn reserve(&mut self, _: usize, _: usize, _: &mut Budget) -> Result<(), DecodeError> {
    Ok(())
  }

  #[inline]
  fn room_for(&mut self, _: &E, _: usize, _: &mut Budget) -> Result<(), DecodeError> {
    Ok(())
  }

  #[inline]
  fn put(&mut self, _: E, _: usize) -> Result<(), DecodeError> {
    Ok(())
  }
}

impl<E: NumberItem> IntoOwnedList<Brina, E> for Numbers<'_, E> {
  fn len(&self) -> usize {
    Numbers::len(self)
  }

  fn each_owned(
    &self,
    _: &mut DecodeCx<'_, Brina>,
    push: impl FnMut(E) -> Result<(), DecodeError>,
  ) -> Result<(), DecodeError> {
    self.iter().try_for_each(push)
  }
}

impl<E> Keep<()> for Numbers<'_, E> {
  #[inline]
  fn keep(&mut self, _: &()) -> Result<(), Edited> {
    Ok(())
  }
}

#[cfg(test)]
mod of_a_stream;
#[cfg(all(test, any(feature = "std", feature = "alloc")))]
mod tests;
