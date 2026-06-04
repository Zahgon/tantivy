use std::ops::BitOr;
use serde::{Deserialize, Serialize};
use super::flags::CoerceFlag;
use crate::schema::flags::{FastFlag, IndexedFlag, SchemaFlagList, StoredFlag};
/// Define how an `u64`, `i64`, or `f64` field should be handled by tantivy.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(from = "NumericOptionsDeser")]
pub struct NumericOptions {
    indexed: bool,
    fieldnorms: bool,
    fast: bool,
    stored: bool,
    #[serde(skip_serializing_if = "is_false")]
    coerce: bool,
}
fn is_false(val: &bool) -> bool {
    panic!("STUB: not implemented");
}
/// For backward compatibility we add an intermediary to interpret the
/// lack of fieldnorms attribute as "true" if and only if indexed.
///
/// (Downstream, for the moment, this attribute is not used anyway if not indexed...)
/// Note that: newly serialized `NumericOptions` will include the new attribute.
#[derive(Deserialize)]
struct NumericOptionsDeser {
    indexed: bool,
    #[serde(default)]
    fieldnorms: Option<bool>,
    #[serde(default)]
    fast: bool,
    stored: bool,
    #[serde(default)]
    coerce: bool,
}
impl From<NumericOptionsDeser> for NumericOptions {
    fn from(deser: NumericOptionsDeser) -> Self {
        panic!("STUB: not implemented");
    }
}
impl NumericOptions {
    /// Returns true iff the value is stored in the doc store.
    #[inline]
    pub fn is_stored(&self) -> bool {
        panic!("STUB: not implemented");
    }
    /// Returns true iff the value is indexed and therefore searchable.
    #[inline]
    pub fn is_indexed(&self) -> bool {
        panic!("STUB: not implemented");
    }
    /// Returns true iff the field has fieldnorm.
    #[inline]
    pub fn fieldnorms(&self) -> bool {
        panic!("STUB: not implemented");
    }
    /// Returns true iff the value is a fast field.
    #[inline]
    pub fn is_fast(&self) -> bool {
        panic!("STUB: not implemented");
    }
    /// Returns true if values should be coerced to numbers.
    #[inline]
    pub fn should_coerce(&self) -> bool {
        panic!("STUB: not implemented");
    }
    /// Try to coerce values if they are not a number. Defaults to false.
    #[must_use]
    pub fn set_coerce(mut self) -> Self {
        panic!("STUB: not implemented");
    }
    /// Set the field as stored.
    ///
    /// Only the fields that are set as *stored* are
    /// persisted into the Tantivy's store.
    #[must_use]
    pub fn set_stored(mut self) -> NumericOptions {
        panic!("STUB: not implemented");
    }
    /// Set the field as indexed.
    ///
    /// Setting an integer as indexed will generate
    /// a posting list for each value taken by the integer.
    ///
    /// This is required for the field to be searchable.
    #[must_use]
    pub fn set_indexed(mut self) -> NumericOptions {
        panic!("STUB: not implemented");
    }
    /// Set the field with fieldnorm.
    ///
    /// Setting an integer as fieldnorm will generate
    /// the fieldnorm data for it.
    #[must_use]
    pub fn set_fieldnorm(mut self) -> NumericOptions {
        panic!("STUB: not implemented");
    }
    /// Set the field as a fast field.
    ///
    /// Fast fields are designed for random access.
    #[must_use]
    pub fn set_fast(mut self) -> NumericOptions {
        panic!("STUB: not implemented");
    }
}
impl From<()> for NumericOptions {
    fn from(_: ()) -> NumericOptions {
        panic!("STUB: not implemented");
    }
}
impl From<CoerceFlag> for NumericOptions {
    fn from(_: CoerceFlag) -> NumericOptions {
        panic!("STUB: not implemented");
    }
}
impl From<FastFlag> for NumericOptions {
    fn from(_: FastFlag) -> Self {
        panic!("STUB: not implemented");
    }
}
impl From<StoredFlag> for NumericOptions {
    fn from(_: StoredFlag) -> Self {
        panic!("STUB: not implemented");
    }
}
impl From<IndexedFlag> for NumericOptions {
    fn from(_: IndexedFlag) -> Self {
        panic!("STUB: not implemented");
    }
}
impl<T: Into<NumericOptions>> BitOr<T> for NumericOptions {
    type Output = NumericOptions;
    fn bitor(self, other: T) -> NumericOptions {
        panic!("STUB: not implemented");
    }
}
impl<Head, Tail> From<SchemaFlagList<Head, Tail>> for NumericOptions
where
    Head: Clone,
    Tail: Clone,
    Self: BitOr<Output = Self> + From<Head> + From<Tail>,
{
    fn from(head_tail: SchemaFlagList<Head, Tail>) -> Self {
        panic!("STUB: not implemented");
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_int_options_deser_if_fieldnorm_missing_indexed_true() {
        let json = r#"{
            "indexed": true,
            "stored": false
        }"#;
        let int_options: NumericOptions = serde_json::from_str(json).unwrap();
        assert_eq!(
            & int_options, & NumericOptions { indexed : true, fieldnorms : true, fast :
            false, stored : false, coerce : false, }
        );
    }
    #[test]
    fn test_int_options_deser_if_fieldnorm_missing_indexed_false() {
        let json = r#"{
            "indexed": false,
            "stored": false
        }"#;
        let int_options: NumericOptions = serde_json::from_str(json).unwrap();
        assert_eq!(
            & int_options, & NumericOptions { indexed : false, fieldnorms : false, fast :
            false, stored : false, coerce : false, }
        );
    }
    #[test]
    fn test_int_options_deser_if_fieldnorm_false_indexed_true() {
        let json = r#"{
            "indexed": true,
            "fieldnorms": false,
            "stored": false
        }"#;
        let int_options: NumericOptions = serde_json::from_str(json).unwrap();
        assert_eq!(
            & int_options, & NumericOptions { indexed : true, fieldnorms : false, fast :
            false, stored : false, coerce : false, }
        );
    }
    #[test]
    fn test_int_options_deser_if_fieldnorm_true_indexed_false() {
        let json = r#"{
            "indexed": false,
            "fieldnorms": true,
            "stored": false
        }"#;
        let int_options: NumericOptions = serde_json::from_str(json).unwrap();
        assert_eq!(
            & int_options, & NumericOptions { indexed : false, fieldnorms : true, fast :
            false, stored : false, coerce : false, }
        );
    }
    #[test]
    fn test_int_options_deser_if_coerce_true() {
        let json = r#"{
            "indexed": false,
            "fieldnorms": true,
            "stored": false,
            "coerce": true
        }"#;
        let int_options: NumericOptions = serde_json::from_str(json).unwrap();
        assert_eq!(
            & int_options, & NumericOptions { indexed : false, fieldnorms : true, fast :
            false, stored : false, coerce : true, }
        );
    }
}
