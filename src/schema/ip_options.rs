use std::net::{IpAddr, Ipv6Addr};
use std::ops::BitOr;
use serde::{Deserialize, Serialize};
use super::flags::{FastFlag, IndexedFlag, SchemaFlagList, StoredFlag};
/// Trait to convert into an Ipv6Addr.
pub trait IntoIpv6Addr {
    /// Consumes the object and returns an Ipv6Addr.
    fn into_ipv6_addr(self) -> Ipv6Addr;
}
impl IntoIpv6Addr for IpAddr {
    fn into_ipv6_addr(self) -> Ipv6Addr {
        panic!("STUB: not implemented");
    }
}
/// Define how an ip field should be handled by tantivy.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct IpAddrOptions {
    fast: bool,
    stored: bool,
    indexed: bool,
    fieldnorms: bool,
}
impl IpAddrOptions {
    /// Returns true iff the value is a fast field.
    #[inline]
    pub fn is_fast(&self) -> bool {
        panic!("STUB: not implemented");
    }
    /// Returns `true` if the ip address should be stored in the doc store.
    #[inline]
    pub fn is_stored(&self) -> bool {
        panic!("STUB: not implemented");
    }
    /// Returns true iff the value is indexed and therefore searchable.
    #[inline]
    pub fn is_indexed(&self) -> bool {
        panic!("STUB: not implemented");
    }
    /// Returns true if and only if the value is normed.
    #[inline]
    pub fn fieldnorms(&self) -> bool {
        panic!("STUB: not implemented");
    }
    /// Set the field as normed.
    ///
    /// Setting an integer as normed will generate
    /// the fieldnorm data for it.
    #[must_use]
    pub fn set_fieldnorms(mut self) -> Self {
        panic!("STUB: not implemented");
    }
    /// Sets the field as stored
    #[must_use]
    pub fn set_stored(mut self) -> Self {
        panic!("STUB: not implemented");
    }
    /// Set the field as indexed.
    ///
    /// Setting an ip address as indexed will generate
    /// a posting list for each value taken by the ip address.
    /// Ips are normalized to IpV6.
    ///
    /// This is required for the field to be searchable.
    #[must_use]
    pub fn set_indexed(mut self) -> Self {
        panic!("STUB: not implemented");
    }
    /// Set the field as a fast field.
    ///
    /// Fast fields are designed for random access.
    #[must_use]
    pub fn set_fast(mut self) -> Self {
        panic!("STUB: not implemented");
    }
}
impl From<()> for IpAddrOptions {
    fn from(_: ()) -> IpAddrOptions {
        panic!("STUB: not implemented");
    }
}
impl From<FastFlag> for IpAddrOptions {
    fn from(_: FastFlag) -> Self {
        panic!("STUB: not implemented");
    }
}
impl From<StoredFlag> for IpAddrOptions {
    fn from(_: StoredFlag) -> Self {
        panic!("STUB: not implemented");
    }
}
impl From<IndexedFlag> for IpAddrOptions {
    fn from(_: IndexedFlag) -> Self {
        panic!("STUB: not implemented");
    }
}
impl<T: Into<IpAddrOptions>> BitOr<T> for IpAddrOptions {
    type Output = IpAddrOptions;
    fn bitor(self, other: T) -> IpAddrOptions {
        panic!("STUB: not implemented");
    }
}
impl<Head, Tail> From<SchemaFlagList<Head, Tail>> for IpAddrOptions
where
    Head: Clone,
    Tail: Clone,
    Self: BitOr<Output = Self> + From<Head> + From<Tail>,
{
    fn from(head_tail: SchemaFlagList<Head, Tail>) -> Self {
        panic!("STUB: not implemented");
    }
}
