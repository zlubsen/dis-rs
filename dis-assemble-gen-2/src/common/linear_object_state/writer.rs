use super::model::{LinearObjectState, LinearSegmentParameter};
use crate::common::{Serialize, SerializePdu, SupportedVersion};
use bytes::{BufMut, BytesMut};

impl SerializePdu for LinearObjectState {
    fn serialize_pdu(&self, _: SupportedVersion, buf: &mut BytesMut) -> u16 {
        let object_id_bytes = self.object_id.serialize(buf);
        let referenced_object_id_bytes = self.referenced_object_id.serialize(buf);
        buf.put_u16(self.update_number);
        let force_id_bytes = self.force_id.serialize(buf);
        buf.put_u8(self.linear_segment_parameters.len() as u8);
        let requester_simulation_id_bytes = self.requester_simulation_id.serialize(buf);
        let receiving_simulation_id_bytes = self.receiving_simulation_id.serialize(buf);
        let object_type_bytes = self.object_type.serialize(buf);
        let linear_segment_parameters_bytes: u16 = self
            .linear_segment_parameters
            .iter()
            .map(|linear_segment_parameter| linear_segment_parameter.serialize(buf))
            .sum();

        object_id_bytes
            + referenced_object_id_bytes
            + 2
            + force_id_bytes
            + 1
            + requester_simulation_id_bytes
            + receiving_simulation_id_bytes
            + object_type_bytes
            + linear_segment_parameters_bytes
    }
}

impl Serialize for LinearSegmentParameter {
    fn serialize(&self, buf: &mut BytesMut) -> u16 {
        buf.put_u8(self.segment_number);
        let segment_modification_bytes = self.segment_modification.serialize(buf);
        let general_segment_appearance_bytes = self.general_segment_appearance.serialize(buf);
        buf.put_u32(self.specific_segment_appearance);
        let segment_location_bytes = self.segment_location.serialize(buf);
        let segment_orientation_bytes = self.segment_orientation.serialize(buf);
        buf.put_f32(self.segment_length);
        buf.put_f32(self.segment_width);
        buf.put_f32(self.segment_height);
        buf.put_f32(self.segment_depth);
        buf.put_u32(0);

        1 + segment_modification_bytes
            + general_segment_appearance_bytes
            + 4
            + segment_location_bytes
            + segment_orientation_bytes
            + 4
            + 4
            + 4
            + 4
            + 4
    }
}
