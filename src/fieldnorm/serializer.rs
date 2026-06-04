use std::io;
use std::io::Write;
use crate::directory::{CompositeWrite, WritePtr};
use crate::schema::Field;
/// The fieldnorms serializer is in charge of
/// the serialization of field norms for all fields.
pub struct FieldNormsSerializer {
    composite_write: CompositeWrite,
}
impl FieldNormsSerializer {
    /// Constructor
    pub fn from_write(write: WritePtr) -> io::Result<FieldNormsSerializer> {
        panic!("STUB: not implemented");
    }
    /// Serialize the given field
    pub fn serialize_field(
        &mut self,
        field: Field,
        fieldnorms_data: &[u8],
    ) -> io::Result<()> {
        panic!("STUB: not implemented");
    }
    /// Clean up / flush / close
    pub fn close(self) -> io::Result<()> {
        panic!("STUB: not implemented");
    }
}
