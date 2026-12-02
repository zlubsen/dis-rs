use super::model::ArealObjectState;
use crate::common::{Serialize, SerializePdu, SupportedVersion};
use bytes::{BufMut, BytesMut};

impl SerializePdu for ArealObjectState {
    fn serialize_pdu(&self, _: SupportedVersion, buf: &mut BytesMut) -> u16 {
        let object_id_bytes = self.object_id.serialize(buf);
        let referenced_object_id_bytes = self.referenced_object_id.serialize(buf);
        buf.put_u16(self.update_number);
        let force_id_bytes = self.force_id.serialize(buf);
        let modifications_bytes = self.modifications.serialize(buf);
        let object_type_bytes = self.object_type.serialize(buf);
        buf.put_u32(self.specific_object_appearance);
        let general_object_appearance_bytes = self.general_object_appearance.serialize(buf);
        buf.put_u16(self.points.len() as u16);
        let requester_simulation_id_bytes = self.requester_simulation_id.serialize(buf);
        let receiving_simulation_id_bytes = self.receiving_simulation_id.serialize(buf);
        let points_bytes: u16 = self.points.iter().map(|point| point.serialize(buf)).sum();

        object_id_bytes
            + referenced_object_id_bytes
            + 2
            + force_id_bytes
            + modifications_bytes
            + object_type_bytes
            + 4
            + general_object_appearance_bytes
            + 2
            + requester_simulation_id_bytes
            + receiving_simulation_id_bytes
            + points_bytes
    }
}
