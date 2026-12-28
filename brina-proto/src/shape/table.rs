//! What a hash table takes from the allocator.
//!
//! Both `std::collections::{HashMap, HashSet}` and `indexmap` are backed by SwissTable layouts
//! whose bucket count is a power of two rounded up from `8/7` of the requested capacity, with a
//! group-aligned array of control bytes behind the buckets. Because the control bytes sit after
//! the buckets rather than as a fixed header before items, this layout does not use
//! `limits::header_and_items`. Neither crate promises this layout, so a test compares it with what
//! an allocator is asked for.

/// The width of one SIMD group of control bytes in `std`'s hashbrown (built with `nightly`, so
/// `loongarch64` with `lsx` uses 16-byte groups).
#[cfg(feature = "std")]
const STD_GROUP_WIDTH: usize = {
  #[cfg(any(
    all(
      target_feature = "sse2",
      any(target_arch = "x86", target_arch = "x86_64")
    ),
    all(target_arch = "loongarch64", target_feature = "lsx")
  ))]
  {
    16
  }
  #[cfg(all(
    not(any(
      all(
        target_feature = "sse2",
        any(target_arch = "x86", target_arch = "x86_64")
      ),
      all(target_arch = "loongarch64", target_feature = "lsx")
    )),
    any(
      target_pointer_width = "64",
      target_arch = "aarch64",
      target_arch = "x86_64",
      target_arch = "wasm32"
    )
  ))]
  {
    8
  }
  #[cfg(not(any(
    all(
      target_feature = "sse2",
      any(target_arch = "x86", target_arch = "x86_64")
    ),
    all(target_arch = "loongarch64", target_feature = "lsx"),
    target_pointer_width = "64",
    target_arch = "aarch64",
    target_arch = "x86_64",
    target_arch = "wasm32"
  )))]
  {
    size_of::<usize>()
  }
};

/// The width of one SIMD group of control bytes in `indexmap`'s hashbrown (built without
/// `nightly`, so `loongarch64` uses 8-byte groups).
#[cfg(all(feature = "indexmap_2", any(feature = "std", feature = "alloc")))]
const INDEX_GROUP_WIDTH: usize = {
  #[cfg(all(
    target_feature = "sse2",
    any(target_arch = "x86", target_arch = "x86_64")
  ))]
  {
    16
  }
  #[cfg(all(
    not(all(
      target_feature = "sse2",
      any(target_arch = "x86", target_arch = "x86_64")
    )),
    any(
      target_pointer_width = "64",
      target_arch = "aarch64",
      target_arch = "x86_64",
      target_arch = "wasm32"
    )
  ))]
  {
    8
  }
  #[cfg(not(any(
    all(
      target_feature = "sse2",
      any(target_arch = "x86", target_arch = "x86_64")
    ),
    any(
      target_pointer_width = "64",
      target_arch = "aarch64",
      target_arch = "x86_64",
      target_arch = "wasm32"
    )
  )))]
  {
    size_of::<usize>()
  }
};

/// How many buckets a table of `cap` entries allocates for `group_width`. `None` when the count
/// overflows.
const fn buckets_for(cap: usize, elem_size: usize, group_width: usize) -> Option<usize> {
  if cap == 0 {
    return Some(0);
  }
  if cap < 15 {
    let min_cap = match (group_width, elem_size) {
      (16, 0..=1) => 14,
      (16, 2..=3) | (8, 0..=1) => 7,
      _ => 3,
    };
    let cap = if min_cap > cap { min_cap } else { cap };
    return Some(if cap < 4 {
      4
    } else if cap < 8 {
      8
    } else {
      16
    });
  }
  let Some(scaled) = cap.checked_mul(8) else {
    return None;
  };
  Some((scaled / 7).next_power_of_two())
}

/// How many entries a table of `buckets` buckets holds before growing.
#[cfg(all(feature = "indexmap_2", any(feature = "std", feature = "alloc")))]
pub(crate) const fn bucket_capacity(buckets: usize) -> usize {
  if buckets == 0 {
    0
  } else if buckets <= 8 {
    buckets - 1
  } else {
    (buckets / 8) * 7
  }
}

/// How many bytes a hash table holding `count` entries of `T` allocates for `group_width`. `None`
/// when the layout overflows `isize::MAX`.
const fn memory_for<T>(count: usize, group_width: usize) -> Option<usize> {
  let Some(buckets) = buckets_for(count, size_of::<T>(), group_width) else {
    return None;
  };
  if buckets == 0 {
    return Some(0);
  }
  let ctrl_align = if align_of::<T>() > group_width {
    align_of::<T>()
  } else {
    group_width
  };
  let Some(data) = size_of::<T>().checked_mul(buckets) else {
    return None;
  };
  let Some(aligned) = data.checked_add(ctrl_align - 1) else {
    return None;
  };
  let ctrl_offset = aligned & !(ctrl_align - 1);
  let Some(ctrl) = buckets.checked_add(group_width) else {
    return None;
  };
  let Some(len) = ctrl_offset.checked_add(ctrl) else {
    return None;
  };
  if len > (isize::MAX as usize) - (ctrl_align - 1) {
    return None;
  }
  Some(len)
}

/// How many bytes a `std` hash table holding `count` entries of `T` allocates. `None` when the
/// layout overflows `isize::MAX`.
#[cfg(feature = "std")]
pub(crate) const fn memory<T>(count: usize) -> Option<usize> {
  memory_for::<T>(count, STD_GROUP_WIDTH)
}

/// What the table takes more when one new entry comes to `len` others in a table of `capacity`.
/// Returns `Some(0)` when there is room already, and `None` on overflow.
#[cfg(feature = "std")]
pub(crate) const fn growth<T>(capacity: usize, len: usize) -> Option<usize> {
  if len < capacity {
    return Some(0);
  }
  let Some(next) = len.checked_add(1) else {
    return None;
  };
  let Some(old) = memory::<T>(capacity) else {
    return None;
  };
  let Some(new) = memory::<T>(next) else {
    return None;
  };
  Some(new.saturating_sub(old))
}

/// As large as `indexmap`'s private `Bucket<K, V>`.
#[cfg(all(feature = "indexmap_2", any(feature = "std", feature = "alloc")))]
#[allow(dead_code, reason = "only its size is asked for")]
struct IndexBucket<K, V> {
  hash: usize,
  key: K,
  value: V,
}

/// How many bytes an `IndexMap<K, V, S>` takes for `count` entries after `try_reserve_exact`:
/// its `HashTable<usize>` of indices and its dense `Vec` of buckets.
#[cfg(all(feature = "indexmap_2", any(feature = "std", feature = "alloc")))]
pub(crate) const fn index_memory<K, V>(count: usize) -> Option<usize> {
  if count == 0 {
    return Some(0);
  }
  let Some(indices) = memory_for::<usize>(count, INDEX_GROUP_WIDTH) else {
    return None;
  };
  let Some(entries) = count.checked_mul(size_of::<IndexBucket<K, V>>()) else {
    return None;
  };
  indices.checked_add(entries)
}

/// How many bytes an `IndexMap<K, V, S>` takes after `try_reserve` grows to hold at least `count`
/// entries: `indexmap` rounds its entry buffer capacity up to match its index table's bucket
/// capacity.
#[cfg(all(feature = "indexmap_2", any(feature = "std", feature = "alloc")))]
pub(crate) const fn index_reserved_memory<K, V>(count: usize) -> Option<usize> {
  if count == 0 {
    return Some(0);
  }
  let Some(next_buckets) = buckets_for(count, size_of::<usize>(), INDEX_GROUP_WIDTH) else {
    return None;
  };
  let new_cap = bucket_capacity(next_buckets);
  index_memory::<K, V>(new_cap)
}

/// What an `IndexMap<K, V, S>` takes more on `try_reserve(1)` when `len == capacity`.
/// `indexmap` syncs its entry buffer's capacity up to its index table's capacity.
#[cfg(all(feature = "indexmap_2", any(feature = "std", feature = "alloc")))]
pub(crate) const fn index_growth<K, V>(capacity: usize, len: usize) -> Option<usize> {
  if len < capacity {
    return Some(0);
  }
  let Some(next) = len.checked_add(1) else {
    return None;
  };
  let Some(old) = index_memory::<K, V>(capacity) else {
    return None;
  };
  let Some(new) = index_reserved_memory::<K, V>(next) else {
    return None;
  };
  Some(new.saturating_sub(old))
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn group_width_controls_small_table_layout() {
    assert_eq!(buckets_for(1, size_of::<u8>(), 16), Some(16));
    assert_eq!(buckets_for(1, size_of::<u8>(), 8), Some(8));
    assert_eq!(memory_for::<u8>(1, 16), Some(48));
    assert_eq!(memory_for::<u8>(1, 8), Some(24));

    assert_eq!(buckets_for(1, size_of::<u64>(), 16), Some(4));
    assert_eq!(buckets_for(1, size_of::<u64>(), 8), Some(4));
    assert_eq!(memory_for::<u64>(1, 16), Some(52));
    assert_eq!(memory_for::<u64>(1, 8), Some(44));
  }
}
