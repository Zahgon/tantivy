/// Computes the estimated number of documents in the intersection of multiple docsets
/// given their sizes.
///
/// # Arguments
/// * `docset_sizes` - An iterator over the sizes of the docsets (number of documents in each set).
/// * `max_docs` - The maximum number of docs that can hit, usually number of documents in the
///   segment.
///
/// # Returns
/// The estimated number of documents in the intersection.
pub fn estimate_intersection<I>(mut docset_sizes: I, max_docs: u32) -> u32
where
    I: Iterator<Item = u32>,
{
    panic!("STUB: not implemented");
}
/// Computes the estimated number of documents in the union of multiple docsets
/// given their sizes.
///
/// # Arguments
/// * `docset_sizes` - An iterator over the sizes of the docsets (number of documents in each set).
/// * `max_docs` - The maximum number of docs that can hit, usually number of documents in the
///   segment.
///
/// # Returns
/// The estimated number of documents in the union.
pub fn estimate_union<I>(docset_sizes: I, max_docs: u32) -> u32
where
    I: Iterator<Item = u32>,
{
    panic!("STUB: not implemented");
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_estimate_intersection_small1() {
        let docset_sizes = &[500, 1000];
        let n = 10_000;
        let result = estimate_intersection(docset_sizes.iter().copied(), n);
        assert_eq!(result, 60);
    }
    #[test]
    fn test_estimate_intersection_small2() {
        let docset_sizes = &[500, 1000, 1500];
        let n = 10_000;
        let result = estimate_intersection(docset_sizes.iter().copied(), n);
        assert_eq!(result, 10);
    }
    #[test]
    fn test_estimate_intersection_large_values() {
        let docset_sizes = &[100_000, 50_000, 30_000];
        let n = 1_000_000;
        let result = estimate_intersection(docset_sizes.iter().copied(), n);
        assert_eq!(result, 198);
    }
    #[test]
    fn test_estimate_union_small() {
        let docset_sizes = &[500, 1000, 1500];
        let n = 10000;
        let result = estimate_union(docset_sizes.iter().copied(), n);
        assert_eq!(result, 2228);
    }
    #[test]
    fn test_estimate_union_large_values() {
        let docset_sizes = &[100000, 50000, 30000];
        let n = 1000000;
        let result = estimate_union(docset_sizes.iter().copied(), n);
        assert_eq!(result, 137997);
    }
    #[test]
    fn test_estimate_intersection_large() {
        let docset_sizes: Vec<_> = (0..10).map(|_| 4_000_000).collect();
        let n = 5_000_000;
        let result = estimate_intersection(docset_sizes.iter().copied(), n);
        assert_eq!(result, 708_670);
    }
    #[test]
    fn test_estimate_intersection_overflow_safety() {
        let docset_sizes: Vec<_> = (0..100).map(|_| 4_000_000).collect();
        let n = 5_000_000;
        let result = estimate_intersection(docset_sizes.iter().copied(), n);
        assert_eq!(result, 0);
    }
    #[test]
    fn test_estimate_union_overflow_safety() {
        let docset_sizes: Vec<_> = (0..100).map(|_| 1_000_000).collect();
        let n = 20_000_000;
        let result = estimate_union(docset_sizes.iter().copied(), n);
        assert_eq!(result, 19_662_594);
    }
}
