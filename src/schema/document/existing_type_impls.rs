//! Implementations of some of the core traits on various types to improve the ergonomics
//! of the API when providing custom documents.
//!
//! This allows users a bit more freedom and ergonomics if they want a simple API
//! and don't care about some of the more specialised types or only want to customise
//! part of the document structure.
use std::collections::{btree_map, hash_map, BTreeMap, HashMap};
use std::iter::Empty;
use std::net::Ipv6Addr;
use common::DateTime;
use serde_json::Number;
use time::format_description::well_known::Rfc3339;
use time::OffsetDateTime;
use super::facet::Facet;
use super::ReferenceValueLeaf;
use crate::schema::document::{
    ArrayAccess, DeserializeError, Document, DocumentDeserialize, DocumentDeserializer,
    ObjectAccess, ReferenceValue, Value, ValueDeserialize, ValueDeserializer,
    ValueVisitor,
};
use crate::schema::Field;
use crate::tokenizer::PreTokenizedString;
pub fn can_be_rfc3339_date_time(text: &str) -> bool {
    panic!("STUB: not implemented");
}
impl<'a> Value<'a> for &'a serde_json::Value {
    type ArrayIter = std::slice::Iter<'a, serde_json::Value>;
    type ObjectIter = JsonObjectIter<'a>;
    #[inline]
    fn as_value(&self) -> ReferenceValue<'a, Self> {
        panic!("STUB: not implemented");
    }
}
impl<'a> Value<'a> for &'a String {
    type ArrayIter = Empty<&'a String>;
    type ObjectIter = Empty<(&'a str, &'a String)>;
    #[inline]
    fn as_value(&self) -> ReferenceValue<'a, Self> {
        panic!("STUB: not implemented");
    }
}
impl<'a> Value<'a> for &'a Facet {
    type ArrayIter = Empty<&'a Facet>;
    type ObjectIter = Empty<(&'a str, &'a Facet)>;
    #[inline]
    fn as_value(&self) -> ReferenceValue<'a, Self> {
        panic!("STUB: not implemented");
    }
}
impl<'a> Value<'a> for &'a u64 {
    type ArrayIter = Empty<&'a u64>;
    type ObjectIter = Empty<(&'a str, &'a u64)>;
    #[inline]
    fn as_value(&self) -> ReferenceValue<'a, Self> {
        panic!("STUB: not implemented");
    }
}
impl<'a> Value<'a> for &'a i64 {
    type ArrayIter = Empty<&'a i64>;
    type ObjectIter = Empty<(&'a str, &'a i64)>;
    #[inline]
    fn as_value(&self) -> ReferenceValue<'a, Self> {
        panic!("STUB: not implemented");
    }
}
impl<'a> Value<'a> for &'a f64 {
    type ArrayIter = Empty<&'a f64>;
    type ObjectIter = Empty<(&'a str, &'a f64)>;
    #[inline]
    fn as_value(&self) -> ReferenceValue<'a, Self> {
        panic!("STUB: not implemented");
    }
}
impl<'a> Value<'a> for &'a bool {
    type ArrayIter = Empty<&'a bool>;
    type ObjectIter = Empty<(&'a str, &'a bool)>;
    #[inline]
    fn as_value(&self) -> ReferenceValue<'a, Self> {
        panic!("STUB: not implemented");
    }
}
impl<'a> Value<'a> for &'a str {
    type ArrayIter = Empty<&'a str>;
    type ObjectIter = Empty<(&'a str, &'a str)>;
    #[inline]
    fn as_value(&self) -> ReferenceValue<'a, Self> {
        panic!("STUB: not implemented");
    }
}
impl<'a> Value<'a> for &'a &'a str {
    type ArrayIter = Empty<&'a &'a str>;
    type ObjectIter = Empty<(&'a str, &'a &'a str)>;
    #[inline]
    fn as_value(&self) -> ReferenceValue<'a, Self> {
        panic!("STUB: not implemented");
    }
}
impl<'a> Value<'a> for &'a [u8] {
    type ArrayIter = Empty<&'a [u8]>;
    type ObjectIter = Empty<(&'a str, &'a [u8])>;
    #[inline]
    fn as_value(&self) -> ReferenceValue<'a, Self> {
        panic!("STUB: not implemented");
    }
}
impl<'a> Value<'a> for &'a &'a [u8] {
    type ArrayIter = Empty<&'a &'a [u8]>;
    type ObjectIter = Empty<(&'a str, &'a &'a [u8])>;
    #[inline]
    fn as_value(&self) -> ReferenceValue<'a, Self> {
        panic!("STUB: not implemented");
    }
}
impl<'a> Value<'a> for &'a Vec<u8> {
    type ArrayIter = Empty<&'a Vec<u8>>;
    type ObjectIter = Empty<(&'a str, &'a Vec<u8>)>;
    #[inline]
    fn as_value(&self) -> ReferenceValue<'a, Self> {
        panic!("STUB: not implemented");
    }
}
impl<'a> Value<'a> for &'a DateTime {
    type ArrayIter = Empty<&'a DateTime>;
    type ObjectIter = Empty<(&'a str, &'a DateTime)>;
    #[inline]
    fn as_value(&self) -> ReferenceValue<'a, Self> {
        panic!("STUB: not implemented");
    }
}
impl<'a> Value<'a> for &'a Ipv6Addr {
    type ArrayIter = Empty<&'a Ipv6Addr>;
    type ObjectIter = Empty<(&'a str, &'a Ipv6Addr)>;
    #[inline]
    fn as_value(&self) -> ReferenceValue<'a, Self> {
        panic!("STUB: not implemented");
    }
}
impl<'a> Value<'a> for &'a PreTokenizedString {
    type ArrayIter = Empty<&'a PreTokenizedString>;
    type ObjectIter = Empty<(&'a str, &'a PreTokenizedString)>;
    #[inline]
    fn as_value(&self) -> ReferenceValue<'a, Self> {
        panic!("STUB: not implemented");
    }
}
impl ValueDeserialize for serde_json::Value {
    fn deserialize<'de, D>(deserializer: D) -> Result<Self, DeserializeError>
    where
        D: ValueDeserializer<'de>,
    {
        panic!("STUB: not implemented");
    }
}
/// A wrapper struct for an iterator producing [Value]s.
pub struct JsonObjectIter<'a>(pub(crate) serde_json::map::Iter<'a>);
impl<'a> Iterator for JsonObjectIter<'a> {
    type Item = (&'a str, &'a serde_json::Value);
    fn next(&mut self) -> Option<Self::Item> {
        panic!("STUB: not implemented");
    }
}
impl Document for BTreeMap<Field, crate::schema::OwnedValue> {
    type Value<'a> = &'a crate::schema::OwnedValue;
    type FieldsValuesIter<'a> = FieldCopyingIterator<
        'a,
        btree_map::Iter<'a, Field, crate::schema::OwnedValue>,
        crate::schema::OwnedValue,
    >;
    fn iter_fields_and_values(&self) -> Self::FieldsValuesIter<'_> {
        panic!("STUB: not implemented");
    }
}
impl DocumentDeserialize for BTreeMap<Field, crate::schema::OwnedValue> {
    fn deserialize<'de, D>(mut deserializer: D) -> Result<Self, DeserializeError>
    where
        D: DocumentDeserializer<'de>,
    {
        panic!("STUB: not implemented");
    }
}
impl Document for HashMap<Field, crate::schema::OwnedValue> {
    type Value<'a> = &'a crate::schema::OwnedValue;
    type FieldsValuesIter<'a> = FieldCopyingIterator<
        'a,
        hash_map::Iter<'a, Field, crate::schema::OwnedValue>,
        crate::schema::OwnedValue,
    >;
    fn iter_fields_and_values(&self) -> Self::FieldsValuesIter<'_> {
        panic!("STUB: not implemented");
    }
}
impl DocumentDeserialize for HashMap<Field, crate::schema::OwnedValue> {
    fn deserialize<'de, D>(mut deserializer: D) -> Result<Self, DeserializeError>
    where
        D: DocumentDeserializer<'de>,
    {
        panic!("STUB: not implemented");
    }
}
pub struct FieldCopyingIterator<'a, I, V>(
    I,
)
where
    V: 'a,
    I: Iterator<Item = (&'a Field, &'a V)>;
impl<'a, I, V> Iterator for FieldCopyingIterator<'a, I, V>
where
    V: 'a,
    I: Iterator<Item = (&'a Field, &'a V)>,
{
    type Item = (Field, &'a V);
    fn next(&mut self) -> Option<Self::Item> {
        panic!("STUB: not implemented");
    }
}
