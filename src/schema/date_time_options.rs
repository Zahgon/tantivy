use std::ops::BitOr;
pub use common::DateTimePrecision;
use serde::{Deserialize, Serialize};
use crate::schema::flags::{FastFlag, IndexedFlag, SchemaFlagList, StoredFlag};
/// The precision of the indexed date/time values in the inverted index.
pub const DATE_TIME_PRECISION_INDEXED: DateTimePrecision = DateTimePrecision::Seconds;
/// Defines how DateTime field should be handled by tantivy.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct DateOptions {
    indexed: bool,
    fieldnorms: bool,
    #[serde(default)]
    fast: bool,
    stored: bool,
    #[serde(default)]
    precision: DateTimePrecision,
}
impl DateOptions {
    /// Returns true iff the value is stored.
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
    /// Set the field as stored.
    ///
    /// Only the fields that are set as *stored* are
    /// persisted into the Tantivy's store.
    #[must_use]
    pub fn set_stored(mut self) -> DateOptions {
        panic!("STUB: not implemented");
    }
    /// Set the field as indexed.
    ///
    /// Setting an integer as indexed will generate
    /// a posting list for each value taken by the integer.
    ///
    /// This is required for the field to be searchable.
    #[must_use]
    pub fn set_indexed(mut self) -> DateOptions {
        panic!("STUB: not implemented");
    }
    /// Set the field with fieldnorm.
    ///
    /// Setting an integer as fieldnorm will generate
    /// the fieldnorm data for it.
    #[must_use]
    pub fn set_fieldnorm(mut self) -> DateOptions {
        panic!("STUB: not implemented");
    }
    /// Set the field as a fast field.
    ///
    /// Fast fields are designed for random access.
    #[must_use]
    pub fn set_fast(mut self) -> DateOptions {
        panic!("STUB: not implemented");
    }
    /// Sets the precision for this DateTime field on the fast field.
    /// Indexed precision is always [`DATE_TIME_PRECISION_INDEXED`].
    ///
    /// Internal storage precision, used to optimize storage
    /// compression on fast fields.
    pub fn set_precision(mut self, precision: DateTimePrecision) -> DateOptions {
        panic!("STUB: not implemented");
    }
    /// Returns the storage precision for this DateTime field.
    ///
    /// Internal storage precision, used to optimize storage
    /// compression on fast fields.
    pub fn get_precision(&self) -> DateTimePrecision {
        panic!("STUB: not implemented");
    }
}
impl From<()> for DateOptions {
    fn from(_: ()) -> DateOptions {
        panic!("STUB: not implemented");
    }
}
impl From<FastFlag> for DateOptions {
    fn from(_: FastFlag) -> Self {
        panic!("STUB: not implemented");
    }
}
impl From<StoredFlag> for DateOptions {
    fn from(_: StoredFlag) -> Self {
        panic!("STUB: not implemented");
    }
}
impl From<IndexedFlag> for DateOptions {
    fn from(_: IndexedFlag) -> Self {
        panic!("STUB: not implemented");
    }
}
impl<T: Into<DateOptions>> BitOr<T> for DateOptions {
    type Output = DateOptions;
    fn bitor(self, other: T) -> DateOptions {
        panic!("STUB: not implemented");
    }
}
impl<Head, Tail> From<SchemaFlagList<Head, Tail>> for DateOptions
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
    fn test_date_options_consistent_with_default() {
        let date_time_options: DateOptions = serde_json::from_str(
                r#"{
            "indexed": false,
            "fieldnorms": false,
            "stored": false
        }"#,
            )
            .unwrap();
        assert_eq!(date_time_options, DateOptions::default());
    }
    #[test]
    fn test_serialize_date_option() {
        let date_options = serde_json::from_str::<
            DateOptions,
        >(
                r#"
            {
                "indexed": true,
                "fieldnorms": false,
                "stored": false,
                "precision": "milliseconds"
            }"#,
            )
            .unwrap();
        let date_options_json = serde_json::to_value(date_options).unwrap();
        assert_eq!(
            date_options_json, serde_json::json!({ "precision" : "milliseconds",
            "indexed" : true, "fast" : false, "fieldnorms" : false, "stored" : false })
        );
    }
    #[test]
    fn test_deserialize_date_options_with_wrong_options() {
        assert!(
            serde_json::from_str::< DateOptions >
            (r#"{
            "indexed": true,
            "fieldnorms": false,
            "stored": "wrong_value"
        }"#)
            .unwrap_err().to_string().contains("expected a boolean")
        );
        assert!(
            serde_json::from_str::< DateOptions >
            (r#"{
            "indexed": true,
            "fieldnorms": false,
            "stored": false,
            "precision": "hours"
        }"#)
            .unwrap_err().to_string().contains("unknown variant `hours`")
        );
    }
}
