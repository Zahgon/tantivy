/// This module helps comparing numerical values of different types (i64, u64
/// and f64).
pub(super) mod num_cmp {
    use std::cmp::Ordering;
    use crate::TantivyError;
    pub fn cmp_i64_f64(left_i: i64, right_f: f64) -> crate::Result<Ordering> {
        panic!("STUB: not implemented");
    }
    pub fn cmp_u64_f64(left_u: u64, right_f: f64) -> crate::Result<Ordering> {
        panic!("STUB: not implemented");
    }
    pub fn cmp_i64_u64(left_i: i64, right_u: u64) -> Ordering {
        panic!("STUB: not implemented");
    }
}
/// This module helps projecting numerical values to other numerical types.
/// When the target value space cannot exactly represent the source value, the
/// next representable value is returned (or AfterLast if the source value is
/// larger than the largest representable value).
///
/// All functions in this module assume that f64 values are not NaN.
pub(super) mod num_proj {
    #[derive(Debug, PartialEq)]
    pub enum ProjectedNumber<T> {
        Exact(T),
        Next(T),
        AfterLast,
    }
    pub fn i64_to_u64(value: i64) -> ProjectedNumber<u64> {
        panic!("STUB: not implemented");
    }
    pub fn u64_to_i64(value: u64) -> ProjectedNumber<i64> {
        panic!("STUB: not implemented");
    }
    pub fn f64_to_u64(value: f64) -> ProjectedNumber<u64> {
        panic!("STUB: not implemented");
    }
    pub fn f64_to_i64(value: f64) -> ProjectedNumber<i64> {
        panic!("STUB: not implemented");
    }
    pub fn i64_to_f64(value: i64) -> ProjectedNumber<f64> {
        panic!("STUB: not implemented");
    }
    pub fn u64_to_f64(value: u64) -> ProjectedNumber<f64> {
        panic!("STUB: not implemented");
    }
}
#[cfg(test)]
mod num_cmp_tests {
    use std::cmp::Ordering;
    use super::num_cmp::*;
    #[test]
    fn test_cmp_u64_f64() {
        assert_eq!(cmp_u64_f64(5, 5.0).unwrap(), Ordering::Equal);
        assert_eq!(cmp_u64_f64(5, 6.0).unwrap(), Ordering::Less);
        assert_eq!(cmp_u64_f64(6, 5.0).unwrap(), Ordering::Greater);
        assert_eq!(cmp_u64_f64(0, 0.0).unwrap(), Ordering::Equal);
        assert_eq!(cmp_u64_f64(0, 0.1).unwrap(), Ordering::Less);
        assert_eq!(cmp_u64_f64(0, - 0.1).unwrap(), Ordering::Greater);
        assert_eq!(cmp_u64_f64(5, - 5.0).unwrap(), Ordering::Greater);
        assert_eq!(cmp_u64_f64(u64::MAX, - 1e20).unwrap(), Ordering::Greater);
        assert_eq!(cmp_u64_f64(u64::MAX, 1e20).unwrap(), Ordering::Less);
        let large_f64 = 18_014_398_509_481_984.0;
        let large_u64 = 18_014_398_509_481_984;
        assert_eq!(large_u64 as f64, large_f64);
        assert_eq!(cmp_u64_f64(large_u64, large_f64).unwrap(), Ordering::Equal);
        let large_u64_plus_1 = 18_014_398_509_481_985;
        assert_eq!(large_u64_plus_1 as f64, large_f64);
        assert_eq!(cmp_u64_f64(large_u64_plus_1, large_f64).unwrap(), Ordering::Greater);
        let large_u64_minus_1 = 18_014_398_509_481_983;
        assert_eq!(large_u64_minus_1 as f64, large_f64);
        assert_eq!(cmp_u64_f64(large_u64_minus_1, large_f64).unwrap(), Ordering::Less);
        assert!(cmp_u64_f64(0, f64::NAN).is_err());
    }
    #[test]
    fn test_cmp_i64_f64() {
        assert_eq!(cmp_i64_f64(5, 5.0).unwrap(), Ordering::Equal);
        assert_eq!(cmp_i64_f64(5, 6.0).unwrap(), Ordering::Less);
        assert_eq!(cmp_i64_f64(6, 5.0).unwrap(), Ordering::Greater);
        assert_eq!(cmp_i64_f64(- 5, - 5.0).unwrap(), Ordering::Equal);
        assert_eq!(cmp_i64_f64(- 5, - 4.0).unwrap(), Ordering::Less);
        assert_eq!(cmp_i64_f64(- 4, - 5.0).unwrap(), Ordering::Greater);
        assert_eq!(cmp_i64_f64(- 5, 5.0).unwrap(), Ordering::Less);
        assert_eq!(cmp_i64_f64(5, - 5.0).unwrap(), Ordering::Greater);
        assert_eq!(cmp_i64_f64(0, - 0.1).unwrap(), Ordering::Greater);
        assert_eq!(cmp_i64_f64(0, 0.1).unwrap(), Ordering::Less);
        assert_eq!(cmp_i64_f64(- 1, - 0.5).unwrap(), Ordering::Less);
        assert_eq!(cmp_i64_f64(- 1, 0.0).unwrap(), Ordering::Less);
        assert_eq!(cmp_i64_f64(0, 0.0).unwrap(), Ordering::Equal);
        assert_eq!(cmp_i64_f64(i64::MAX, 1e20).unwrap(), Ordering::Less);
        assert_eq!(cmp_i64_f64(i64::MIN, - 1e20).unwrap(), Ordering::Greater);
        let large_f64 = 18_014_398_509_481_984.0;
        let large_i64 = 18_014_398_509_481_984;
        assert_eq!(large_i64 as f64, large_f64);
        assert_eq!(cmp_i64_f64(large_i64, large_f64).unwrap(), Ordering::Equal);
        let large_i64_plus_1 = 18_014_398_509_481_985;
        assert_eq!(large_i64_plus_1 as f64, large_f64);
        assert_eq!(cmp_i64_f64(large_i64_plus_1, large_f64).unwrap(), Ordering::Greater);
        let large_i64_minus_1 = 18_014_398_509_481_983;
        assert_eq!(large_i64_minus_1 as f64, large_f64);
        assert_eq!(cmp_i64_f64(large_i64_minus_1, large_f64).unwrap(), Ordering::Less);
        let large_neg_f64 = -18_014_398_509_481_984.0;
        let large_neg_i64 = -18_014_398_509_481_984;
        assert_eq!(large_neg_i64 as f64, large_neg_f64);
        assert_eq!(cmp_i64_f64(large_neg_i64, large_neg_f64).unwrap(), Ordering::Equal);
        let large_neg_i64_plus_1 = -18_014_398_509_481_985;
        assert_eq!(large_neg_i64_plus_1 as f64, large_neg_f64);
        assert_eq!(
            cmp_i64_f64(large_neg_i64_plus_1, large_neg_f64).unwrap(), Ordering::Less
        );
        let large_neg_i64_minus_1 = -18_014_398_509_481_983;
        assert_eq!(large_neg_i64_minus_1 as f64, large_neg_f64);
        assert_eq!(
            cmp_i64_f64(large_neg_i64_minus_1, large_neg_f64).unwrap(), Ordering::Greater
        );
        assert!(cmp_i64_f64(0, f64::NAN).is_err());
    }
    #[test]
    fn test_cmp_i64_u64() {
        assert_eq!(cmp_i64_u64(- 1, 0), Ordering::Less);
        assert_eq!(cmp_i64_u64(i64::MIN, 0), Ordering::Less);
        assert_eq!(cmp_i64_u64(i64::MIN, u64::MAX), Ordering::Less);
        assert_eq!(cmp_i64_u64(0, 0), Ordering::Equal);
        assert_eq!(cmp_i64_u64(1, 0), Ordering::Greater);
        assert_eq!(cmp_i64_u64(1, 1), Ordering::Equal);
        assert_eq!(cmp_i64_u64(0, 1), Ordering::Less);
        assert_eq!(cmp_i64_u64(5, 10), Ordering::Less);
        assert_eq!(cmp_i64_u64(10, 5), Ordering::Greater);
        assert_eq!(cmp_i64_u64(i64::MAX, i64::MAX as u64), Ordering::Equal);
        assert_eq!(cmp_i64_u64(i64::MAX, (i64::MAX as u64) + 1), Ordering::Less);
        assert_eq!(cmp_i64_u64(i64::MAX, u64::MAX), Ordering::Less);
    }
}
#[cfg(test)]
mod num_proj_tests {
    use super::num_proj::{self, ProjectedNumber};
    #[test]
    fn test_i64_to_u64() {
        assert_eq!(num_proj::i64_to_u64(- 1), ProjectedNumber::Next(0));
        assert_eq!(num_proj::i64_to_u64(i64::MIN), ProjectedNumber::Next(0));
        assert_eq!(num_proj::i64_to_u64(0), ProjectedNumber::Exact(0));
        assert_eq!(num_proj::i64_to_u64(42), ProjectedNumber::Exact(42));
        assert_eq!(
            num_proj::i64_to_u64(i64::MAX), ProjectedNumber::Exact(i64::MAX as u64)
        );
    }
    #[test]
    fn test_u64_to_i64() {
        assert_eq!(num_proj::u64_to_i64(0), ProjectedNumber::Exact(0));
        assert_eq!(num_proj::u64_to_i64(42), ProjectedNumber::Exact(42));
        assert_eq!(
            num_proj::u64_to_i64(i64::MAX as u64), ProjectedNumber::Exact(i64::MAX)
        );
        assert_eq!(
            num_proj::u64_to_i64((i64::MAX as u64) + 1), ProjectedNumber::AfterLast
        );
        assert_eq!(num_proj::u64_to_i64(u64::MAX), ProjectedNumber::AfterLast);
    }
    #[test]
    fn test_f64_to_u64() {
        assert_eq!(num_proj::f64_to_u64(- 1e25), ProjectedNumber::Next(0));
        assert_eq!(num_proj::f64_to_u64(- 0.1), ProjectedNumber::Next(0));
        assert_eq!(num_proj::f64_to_u64(1e20), ProjectedNumber::AfterLast);
        assert_eq!(num_proj::f64_to_u64(f64::INFINITY), ProjectedNumber::AfterLast);
        assert_eq!(num_proj::f64_to_u64(0.0), ProjectedNumber::Exact(0));
        assert_eq!(num_proj::f64_to_u64(42.0), ProjectedNumber::Exact(42));
        assert_eq!(num_proj::f64_to_u64(0.5), ProjectedNumber::Next(1));
        assert_eq!(num_proj::f64_to_u64(42.1), ProjectedNumber::Next(43));
    }
    #[test]
    fn test_f64_to_i64() {
        assert_eq!(num_proj::f64_to_i64(- 1e20), ProjectedNumber::Next(i64::MIN));
        assert_eq!(
            num_proj::f64_to_i64(f64::NEG_INFINITY), ProjectedNumber::Next(i64::MIN)
        );
        assert_eq!(num_proj::f64_to_i64(1e20), ProjectedNumber::AfterLast);
        assert_eq!(num_proj::f64_to_i64(f64::INFINITY), ProjectedNumber::AfterLast);
        assert_eq!(num_proj::f64_to_i64(0.0), ProjectedNumber::Exact(0));
        assert_eq!(num_proj::f64_to_i64(42.0), ProjectedNumber::Exact(42));
        assert_eq!(num_proj::f64_to_i64(- 42.0), ProjectedNumber::Exact(- 42));
        assert_eq!(num_proj::f64_to_i64(0.5), ProjectedNumber::Next(1));
        assert_eq!(num_proj::f64_to_i64(42.1), ProjectedNumber::Next(43));
        assert_eq!(num_proj::f64_to_i64(- 0.5), ProjectedNumber::Next(0));
        assert_eq!(num_proj::f64_to_i64(- 42.1), ProjectedNumber::Next(- 42));
    }
    #[test]
    fn test_i64_to_f64() {
        assert_eq!(num_proj::i64_to_f64(0), ProjectedNumber::Exact(0.0));
        assert_eq!(num_proj::i64_to_f64(42), ProjectedNumber::Exact(42.0));
        assert_eq!(num_proj::i64_to_f64(- 42), ProjectedNumber::Exact(- 42.0));
        let max_exact = 9_007_199_254_740_992;
        assert_eq!(
            num_proj::i64_to_f64(max_exact), ProjectedNumber::Exact(max_exact as f64)
        );
        let large_i64 = 9_007_199_254_740_993;
        let closest_f64 = 9_007_199_254_740_992.0;
        assert_eq!(large_i64 as f64, closest_f64);
        if let ProjectedNumber::Next(val) = num_proj::i64_to_f64(large_i64) {
            assert!(val > closest_f64);
            assert!(val - closest_f64 < 2. * f64::EPSILON * closest_f64);
        } else {
            panic!("Expected ProjectedNumber::Next for large_i64");
        }
        let large_neg_i64 = -9_007_199_254_740_993;
        let closest_neg_f64 = -9_007_199_254_740_992.0;
        assert_eq!(large_neg_i64 as f64, closest_neg_f64);
        if let ProjectedNumber::Next(val) = num_proj::i64_to_f64(large_neg_i64) {
            assert_eq!(val, closest_neg_f64);
        } else {
            panic!("Expected ProjectedNumber::Next for large_neg_i64");
        }
    }
    #[test]
    fn test_u64_to_f64() {
        assert_eq!(num_proj::u64_to_f64(0), ProjectedNumber::Exact(0.0));
        assert_eq!(num_proj::u64_to_f64(42), ProjectedNumber::Exact(42.0));
        let max_exact = 9_007_199_254_740_992;
        assert_eq!(
            num_proj::u64_to_f64(max_exact), ProjectedNumber::Exact(max_exact as f64)
        );
        let large_u64 = 9_007_199_254_740_993;
        let closest_f64 = 9_007_199_254_740_992.0;
        assert_eq!(large_u64 as f64, closest_f64);
        if let ProjectedNumber::Next(val) = num_proj::u64_to_f64(large_u64) {
            assert!(val > closest_f64);
            assert!(val - closest_f64 < 2. * f64::EPSILON * closest_f64);
        } else {
            panic!("Expected ProjectedNumber::Next for large_u64");
        }
    }
}
