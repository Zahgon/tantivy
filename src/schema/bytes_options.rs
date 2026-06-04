use std::ops::BitOr;
use serde::{Deserialize, Serialize};
use super::flags::{FastFlag, IndexedFlag, SchemaFlagList, StoredFlag};
/// Define how a bytes field should be handled by tantivy.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "BytesOptionsDeser")]
pub struct BytesOptions {
    indexed: bool,
    fieldnorms: bool,
    fast: bool,
    stored: bool,
}
/// For backward compatibility we add an intermediary to interpret the
/// lack of fieldnorms attribute as "true" if and only if indexed.
///
/// (Downstream, for the moment, this attribute is not used if not indexed...)
/// Note that: newly serialized NumericOptions will include the new attribute.
#[derive(Deserialize)]
struct BytesOptionsDeser {
    indexed: bool,
    #[serde(default)]
    fieldnorms: Option<bool>,
    fast: bool,
    stored: bool,
}
impl From<BytesOptionsDeser> for BytesOptions {
    fn from(deser: BytesOptionsDeser) -> Self {
        panic!("STUB: not implemented");
    }
}
impl BytesOptions {
    /// Returns true if the value is indexed.
    #[inline]
    pub fn is_indexed(&self) -> bool {
        panic!("STUB: not implemented");
    }
    /// Returns true if and only if the value is normed.
    #[inline]
    pub fn fieldnorms(&self) -> bool {
        panic!("STUB: not implemented");
    }
    /// Returns true if the value is a fast field.
    #[inline]
    pub fn is_fast(&self) -> bool {
        panic!("STUB: not implemented");
    }
    /// Returns true if the value is stored.
    #[inline]
    pub fn is_stored(&self) -> bool {
        panic!("STUB: not implemented");
    }
    /// Set the field as indexed.
    ///
    /// Setting an integer as indexed will generate
    /// a posting list for each value taken by the integer.
    #[must_use]
    pub fn set_indexed(mut self) -> BytesOptions {
        panic!("STUB: not implemented");
    }
    /// Set the field as normed.
    ///
    /// Setting an integer as normed will generate
    /// the fieldnorm data for it.
    #[must_use]
    pub fn set_fieldnorms(mut self) -> BytesOptions {
        panic!("STUB: not implemented");
    }
    /// Set the field as a fast field.
    ///
    /// Fast fields are designed for random access.
    #[must_use]
    pub fn set_fast(mut self) -> BytesOptions {
        panic!("STUB: not implemented");
    }
    /// Set the field as stored.
    ///
    /// Only the fields that are set as *stored* are
    /// persisted into the Tantivy's store.
    #[must_use]
    pub fn set_stored(mut self) -> BytesOptions {
        panic!("STUB: not implemented");
    }
}
impl<T: Into<BytesOptions>> BitOr<T> for BytesOptions {
    type Output = BytesOptions;
    fn bitor(self, other: T) -> BytesOptions {
        panic!("STUB: not implemented");
    }
}
impl From<()> for BytesOptions {
    fn from(_: ()) -> Self {
        panic!("STUB: not implemented");
    }
}
impl From<FastFlag> for BytesOptions {
    fn from(_: FastFlag) -> Self {
        panic!("STUB: not implemented");
    }
}
impl From<StoredFlag> for BytesOptions {
    fn from(_: StoredFlag) -> Self {
        panic!("STUB: not implemented");
    }
}
impl From<IndexedFlag> for BytesOptions {
    fn from(_: IndexedFlag) -> Self {
        panic!("STUB: not implemented");
    }
}
impl<Head, Tail> From<SchemaFlagList<Head, Tail>> for BytesOptions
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
    use crate::schema::{BytesOptions, FAST, INDEXED, STORED};
    #[test]
    fn test_bytes_option_fast_flag() {
        assert_eq!(BytesOptions::default().set_fast(), FAST.into());
        assert_eq!(
            BytesOptions::default().set_indexed().set_fieldnorms(), INDEXED.into()
        );
        assert_eq!(BytesOptions::default().set_stored(), STORED.into());
    }
    #[test]
    fn test_bytes_option_fast_flag_composition() {
        assert_eq!(
            BytesOptions::default().set_fast().set_stored(), (FAST | STORED).into()
        );
        assert_eq!(
            BytesOptions::default().set_indexed().set_fieldnorms().set_fast(), (INDEXED |
            FAST).into()
        );
        assert_eq!(
            BytesOptions::default().set_stored().set_fieldnorms().set_indexed(), (STORED
            | INDEXED).into()
        );
    }
    #[test]
    fn test_bytes_option_fast_() {
        assert!(! BytesOptions::default().is_stored());
        assert!(! BytesOptions::default().is_fast());
        assert!(! BytesOptions::default().is_indexed());
        assert!(! BytesOptions::default().fieldnorms());
        assert!(BytesOptions::default().set_stored().is_stored());
        assert!(BytesOptions::default().set_fast().is_fast());
        assert!(BytesOptions::default().set_indexed().is_indexed());
        assert!(BytesOptions::default().set_fieldnorms().fieldnorms());
    }
    #[test]
    fn test_bytes_options_deser_if_fieldnorm_missing_indexed_true() {
        let json = r#"{
            "indexed": true,
            "fast": false,
            "stored": false
        }"#;
        let bytes_options: BytesOptions = serde_json::from_str(json).unwrap();
        assert_eq!(
            & bytes_options, & BytesOptions { indexed : true, fieldnorms : true, fast :
            false, stored : false }
        );
    }
    #[test]
    fn test_bytes_options_deser_if_fieldnorm_missing_indexed_false() {
        let json = r#"{
            "indexed": false,
            "stored": false,
            "fast": false
        }"#;
        let bytes_options: BytesOptions = serde_json::from_str(json).unwrap();
        assert_eq!(
            & bytes_options, & BytesOptions { indexed : false, fieldnorms : false, fast :
            false, stored : false }
        );
    }
    #[test]
    fn test_bytes_options_deser_if_fieldnorm_false_indexed_true() {
        let json = r#"{
            "indexed": true,
            "fieldnorms": false,
            "fast": false,
            "stored": false
        }"#;
        let bytes_options: BytesOptions = serde_json::from_str(json).unwrap();
        assert_eq!(
            & bytes_options, & BytesOptions { indexed : true, fieldnorms : false, fast :
            false, stored : false }
        );
    }
    #[test]
    fn test_bytes_options_deser_if_fieldnorm_true_indexed_false() {
        let json = r#"{
            "indexed": false,
            "fieldnorms": true,
            "fast": false,
            "stored": false
        }"#;
        let bytes_options: BytesOptions = serde_json::from_str(json).unwrap();
        assert_eq!(
            & bytes_options, & BytesOptions { indexed : false, fieldnorms : true, fast :
            false, stored : false }
        );
    }
}
