//! The packed map: its keys in one column, and its values in another one behind it.
//!
//! ```text
//! values not nullable:            total_length  count          keys            values
//! nullable, no null among them:   total_length  count * 2      keys            values
//! nullable, with a null:          total_length  count * 2 + 1  keys    bitmap  values
//! ```

use super::{
  Brina, Out, Reader, WireType,
  flavor::{
    Header, count_items, header, is_set, nothing_left, null_slot, put_bitmap, saturating_usize,
    varint_len,
  },
};
use crate::{
  codec::{Encode, Entries, ItemWriter},
  context::{DecodeCx, SizeCx, WriteCx},
  error::{DecodeError, EncodeError},
  marker::Wire,
};

/// How many bytes a packed map takes.
///
/// It walks the entries once, and the second pass walks the keys before the values. The lengths that
/// the first pass keeps come back in order all the same: a key is a leaf and keeps none.
pub(super) fn size<KM, VM, K, V, W, I>(entries: I, how: &W, cx: &mut SizeCx<'_, Brina>) -> usize
where
  KM: Wire<Brina>,
  VM: Wire<Brina>,
  K: Encode<Brina, KM>,
  W: ItemWriter<Brina, VM, V>,
  I: Iterator<Item: crate::source::Entry<K, V>>,
{
  cx.delimited(|cx| {
    if let (Some(key), Some(value)) = (KM::FIXED, VM::FIXED)
      && !VM::NULLABLE
    {
      let count = count_items(entries);
      let entry_width = (key as u64).saturating_add(value as u64);
      let payload = saturating_usize(count.saturating_mul(entry_width));
      return varint_len(count).saturating_add(payload);
    }
    let (mut count, mut nulls, mut columns) = (0_u64, false, 0_usize);
    for entry in entries {
      let (key, value) = crate::source::Entry::<K, V>::parts(&entry);
      count = count.saturating_add(1);
      nulls |= VM::NULLABLE && !how.present(value);
      columns = columns
        .saturating_add(<K as Encode<Brina, KM>>::encoded_len(key, cx))
        .saturating_add(how.len(value, cx));
    }
    let bitmap = if nulls {
      saturating_usize(count.div_ceil(8))
    } else {
      0
    };
    varint_len(header(count, VM::NULLABLE, nulls))
      .saturating_add(bitmap)
      .saturating_add(columns)
  })
}

/// Writes a packed map.
///
/// It walks the entries up to four times, and nobody vouches that they are the same each time. So the
/// count is compared behind each column.
pub(super) fn write<KM, VM, K, V, W, I>(
  entries: I,
  how: &W,
  out: &mut Out<'_>,
  cx: &mut WriteCx<'_, Brina>,
) -> Result<(), EncodeError>
where
  KM: Wire<Brina>,
  VM: Wire<Brina>,
  K: Encode<Brina, KM>,
  W: ItemWriter<Brina, VM, V>,
  I: Iterator<Item: crate::source::Entry<K, V>> + Clone,
{
  cx.delimited(out, |out, cx| {
    let (count, nulls) = if VM::NULLABLE {
      entries
        .clone()
        .fold((0_u64, false), |(count, nulls), entry| {
          (
            count.saturating_add(1),
            nulls | !how.present(crate::source::Entry::<K, V>::parts(&entry).1),
          )
        })
    } else {
      (count_items(entries.clone()), false)
    };
    let stated = u32::try_from(count).map_err(|_| EncodeError::TooLong)?;
    out.varint64(header(stated.into(), VM::NULLABLE, nulls))?;

    let mut written = 0_u64;
    for entry in entries.clone() {
      let key = crate::source::Entry::<K, V>::parts(&entry).0;
      <K as Encode<Brina, KM>>::encode(key, out, cx)?;
      written = written.saturating_add(1);
    }
    if written != count {
      return Err(EncodeError::SizeMismatch);
    }
    if nulls {
      let present = entries
        .clone()
        .map(|entry| how.present(crate::source::Entry::<K, V>::parts(&entry).1));
      put_bitmap(out, stated, present)?;
    }
    let mut written = 0_u64;
    for entry in entries {
      let value = crate::source::Entry::<K, V>::parts(&entry).1;
      how.write(value, out, cx)?;
      written = written.saturating_add(1);
    }
    if written == count {
      Ok(())
    } else {
      Err(EncodeError::SizeMismatch)
    }
  })
}

/// Reads a packed map with two cursors, because the bitmap stands behind keys whose length nobody
/// knows ahead. The first one passes over the keys, and then both walk together.
///
/// So a fault in the frame of a later key is found before a fault inside an earlier one. No key is
/// decoded, and nothing is allocated, before the whole frame is checked.
pub(super) fn read<'de, KM, VM, S, A>(
  r: &mut Reader<'de>,
  sink: &mut S,
  cx: &mut DecodeCx<'_, Brina, A>,
) -> Result<(), DecodeError>
where
  KM: Wire<Brina>,
  VM: Wire<Brina>,
  S: Entries<'de, Brina, A>,
{
  let mut values = r.delimited()?;
  let header = Header::read::<VM>(&mut values)?;
  // Each entry takes a byte for its key and one for its value at least. So a count that lies is
  // refused before anything walks so many keys.
  let least = header.count.checked_mul(KM::MIN_LEN + VM::MIN_LEN);
  if least.is_none_or(|least| least > values.rest().len()) {
    return Err(header.mismatch());
  }

  let column = values.clone();
  skip_column::<KM>(&mut values, header.count)?;
  let mut keys = values.again_since(&column);
  let validity = header.bitmap(&mut values)?;
  if let Some(width) = VM::FIXED
    && header.count.checked_mul(width) != Some(values.rest().len())
  {
    return Err(header.mismatch());
  }

  sink.begin(Some(header.count), header.at, cx)?;
  for i in 0..header.count {
    sink.key(&mut keys, cx)?;
    if validity.is_none_or(|bits| is_set(bits, i)) {
      sink.value(&mut values, cx)?;
    } else {
      sink.null(null_slot::<VM>(&mut values)?, cx)?;
    }
  }
  // It can only be a codec that is wrong when a key is left.
  nothing_left(&keys)?;
  nothing_left(&values)
}

/// Passes over the keys of `count` entries. A key has no identifier that says how long it is, so its
/// marker does.
fn skip_column<M: Wire<Brina>>(r: &mut Reader<'_>, count: usize) -> Result<(), DecodeError> {
  if let Some(width) = M::FIXED {
    return r.take(count.saturating_mul(width)).map(|_| ());
  }
  for _ in 0..count {
    if let Some(WireType::Varint) = M::WIRE_TYPE {
      r.varint64()?;
    } else {
      r.delimited()?;
    }
  }
  Ok(())
}

#[cfg(all(test, any(feature = "std", feature = "alloc")))]
mod tests;
