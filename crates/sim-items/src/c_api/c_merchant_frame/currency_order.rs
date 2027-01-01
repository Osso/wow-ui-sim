//! The order of `C_MerchantFrame.GetMerchantCurrencies`: that of a native hash set.
//! VERIFIED on Retail and Forever (clean room 657, 10), with the example 5, 4, 1, 5.

const FIRST_BUCKETS: usize = 8;

/// The finalizer of MurmurHash3 for 64 bits.
fn hash(id: i32) -> u64 {
    let mut key = i64::from(id) as u64;
    key ^= key >> 33;
    key = key.wrapping_mul(0xff51_afd7_ed55_8ccd);
    key ^= key >> 33;
    key = key.wrapping_mul(0xc4ce_b9fe_1a85_ec53);
    key ^ (key >> 33)
}

/// The position of the bucket in a list with a power of two as its length.
fn bucket(id: i32, count: usize) -> usize {
    hash(id) as usize & (count - 1)
}

/// Each ID once. A new ID goes to the end of its bucket.
pub(super) fn in_native_order(ids: impl Iterator<Item = i32>) -> Vec<i32> {
    let mut buckets = vec![Vec::new(); FIRST_BUCKETS];
    let mut count = 0;
    for id in ids {
        let index = bucket(id, buckets.len());
        if buckets[index].contains(&id) {
            continue;
        }
        buckets[index].push(id);
        count += 1;
        if count > buckets.len() {
            buckets = doubled(&buckets);
        }
    }
    buckets.concat()
}

/// The growth puts each ID at the start of its new bucket.
fn doubled(old: &[Vec<i32>]) -> Vec<Vec<i32>> {
    let mut buckets = vec![Vec::new(); old.len() * 2];
    for &id in old.iter().flatten() {
        let index = bucket(id, buckets.len());
        buckets[index].insert(0, id);
    }
    buckets
}

#[cfg(test)]
mod tests {
    use super::in_native_order;

    #[test]
    fn the_order_is_that_of_the_buckets() {
        assert_eq!(in_native_order([5, 4, 1, 5].into_iter()), [1, 5, 4]);
    }

    #[test]
    fn the_ninth_id_doubles_the_buckets() {
        assert_eq!(in_native_order(1..10), [6, 9, 5, 4, 8, 2, 1, 7, 3]);
    }
}
