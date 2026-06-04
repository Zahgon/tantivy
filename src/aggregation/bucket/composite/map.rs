use std::collections::BinaryHeap;
use std::fmt::Debug;
use std::hash::Hash;
use rustc_hash::FxHashMap;
use smallvec::SmallVec;
use crate::TantivyError;
/// Map backed by a hash map for fast access and a binary heap to track the
/// highest key. The key is an array of fixed size S.
#[derive(Clone, Debug)]
struct ArrayHeapMap<K: Ord, V, const S: usize> {
    pub(crate) buckets: FxHashMap<[K; S], V>,
    pub(crate) heap: BinaryHeap<[K; S]>,
}
impl<K: Ord, V, const S: usize> Default for ArrayHeapMap<K, V, S> {
    fn default() -> Self {
        panic!("STUB: not implemented");
    }
}
impl<K: Eq + Hash + Clone + Ord, V, const S: usize> ArrayHeapMap<K, V, S> {
    /// Panics if the length of `key` is not S.
    fn get_or_insert_with<F: FnOnce() -> V>(&mut self, key: &[K], f: F) -> &mut V {
        panic!("STUB: not implemented");
    }
    /// Panics if the length of `key` is not S.
    fn get_mut(&mut self, key: &[K]) -> Option<&mut V> {
        panic!("STUB: not implemented");
    }
    fn peek_highest(&self) -> Option<&[K]> {
        panic!("STUB: not implemented");
    }
    fn evict_highest(&mut self) {
        panic!("STUB: not implemented");
    }
    fn memory_consumption(&self) -> u64 {
        panic!("STUB: not implemented");
    }
}
impl<K: Copy + Ord + Clone + 'static, V: 'static, const S: usize> ArrayHeapMap<K, V, S> {
    fn into_iter(
        self,
    ) -> Box<dyn Iterator<Item = (SmallVec<[K; MAX_DYN_ARRAY_SIZE]>, V)>> {
        panic!("STUB: not implemented");
    }
}
pub(super) const MAX_DYN_ARRAY_SIZE: usize = 16;
const MAX_DYN_ARRAY_SIZE_PLUS_ONE: usize = MAX_DYN_ARRAY_SIZE + 1;
/// A map optimized for memory footprint, fast access and efficient eviction of
/// the highest key.
///
/// Keys are inlined arrays of size 1 to [MAX_DYN_ARRAY_SIZE] but for a given
/// instance the key size is fixed. This allows to avoid heap allocations for the
/// keys.
#[derive(Clone, Debug)]
pub(super) struct DynArrayHeapMap<K: Ord, V>(DynArrayHeapMapInner<K, V>);
/// Wrapper around ArrayHeapMap to dynamically dispatch on the array size.
#[derive(Clone, Debug)]
enum DynArrayHeapMapInner<K: Ord, V> {
    Dim1(ArrayHeapMap<K, V, 1>),
    Dim2(ArrayHeapMap<K, V, 2>),
    Dim3(ArrayHeapMap<K, V, 3>),
    Dim4(ArrayHeapMap<K, V, 4>),
    Dim5(ArrayHeapMap<K, V, 5>),
    Dim6(ArrayHeapMap<K, V, 6>),
    Dim7(ArrayHeapMap<K, V, 7>),
    Dim8(ArrayHeapMap<K, V, 8>),
    Dim9(ArrayHeapMap<K, V, 9>),
    Dim10(ArrayHeapMap<K, V, 10>),
    Dim11(ArrayHeapMap<K, V, 11>),
    Dim12(ArrayHeapMap<K, V, 12>),
    Dim13(ArrayHeapMap<K, V, 13>),
    Dim14(ArrayHeapMap<K, V, 14>),
    Dim15(ArrayHeapMap<K, V, 15>),
    Dim16(ArrayHeapMap<K, V, 16>),
}
impl<K: Ord, V> DynArrayHeapMap<K, V> {
    /// Creates a new heap map with dynamic array keys of size `key_dimension`.
    pub(super) fn try_new(key_dimension: usize) -> crate::Result<Self> {
        panic!("STUB: not implemented");
    }
    /// Number of elements in the map. This is not the dimension of the keys.
    pub(super) fn size(&self) -> usize {
        panic!("STUB: not implemented");
    }
}
impl<K: Ord + Hash + Clone, V> DynArrayHeapMap<K, V> {
    /// Get a mutable reference to the value corresponding to `key` or inserts a new
    /// value created by calling `f`.
    ///
    /// Panics if the length of `key` does not match the key dimension of the map.
    pub(super) fn get_or_insert_with<F: FnOnce() -> V>(
        &mut self,
        key: &[K],
        f: F,
    ) -> &mut V {
        panic!("STUB: not implemented");
    }
    /// Returns a mutable reference to the value corresponding to `key`.
    ///
    /// Panics if the length of `key` does not match the key dimension of the map.
    pub fn get_mut(&mut self, key: &[K]) -> Option<&mut V> {
        panic!("STUB: not implemented");
    }
    /// Returns a reference to the highest key in the map.
    pub(super) fn peek_highest(&self) -> Option<&[K]> {
        panic!("STUB: not implemented");
    }
    /// Removes the entry with the highest key from the map.
    pub(super) fn evict_highest(&mut self) {
        panic!("STUB: not implemented");
    }
    pub(crate) fn memory_consumption(&self) -> u64 {
        panic!("STUB: not implemented");
    }
}
impl<K: Ord + Clone + Copy + 'static, V: 'static> DynArrayHeapMap<K, V> {
    /// Turns this map into an iterator over key-value pairs.
    pub fn into_iter(
        self,
    ) -> impl Iterator<Item = (SmallVec<[K; MAX_DYN_ARRAY_SIZE]>, V)> {
        panic!("STUB: not implemented");
        #[allow(unreachable_code)]
        std::iter::empty::<(SmallVec<[K; MAX_DYN_ARRAY_SIZE]>, V)>()
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_dyn_array_heap_map() {
        let mut map = DynArrayHeapMap::<u32, &str>::try_new(2).unwrap();
        let key1 = [1u32, 2u32];
        let key2 = [2u32, 1u32];
        map.get_or_insert_with(&key1, || "a");
        map.get_or_insert_with(&key2, || "b");
        assert_eq!(map.size(), 2);
        assert_eq!(map.peek_highest(), Some(& key2[..]));
        map.evict_highest();
        assert_eq!(map.size(), 1);
        assert_eq!(map.peek_highest(), Some(& key1[..]));
        let mut iter = map.into_iter();
        let (k, v) = iter.next().unwrap();
        assert_eq!(k.as_slice(), & key1);
        assert_eq!(v, "a");
        assert_eq!(iter.next(), None);
    }
}
