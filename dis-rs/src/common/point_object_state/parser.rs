use super::model::PointObjectState;
use crate::{
    BodyRaw,
    common::{
        entity_state::parser::force_id,
        model::PduBody,
        parser::{
            self, location, object_state_appearance_general,
            object_state_modification_point_object, orientation, simulation_address,
        },
    },
};
use nom::{
    IResult,
    number::complete::{be_u16, be_u32},
};

pub(crate) fn point_object_state_body(input: &[u8]) -> IResult<&[u8], PduBody> {
    let (input, object_id) = parser::object_id(input)?;
    let (input, referenced_object_id) = parser::object_id(input)?;
    let (input, update_number) = be_u16(input)?;
    let (input, force_id) = force_id(input)?;
    let (input, modifications) = object_state_modification_point_object(input)?;
    let (input, object_type) = parser::object_type(input)?;
    let (input, object_location) = location(input)?;
    let (input, object_orientation) = orientation(input)?;
    let (input, specific_object_appearance) = be_u32(input)?;
    let (input, general_object_appearance) = object_state_appearance_general(input)?;
    let (input, _padding) = be_u16(input)?;
    let (input, requester_simulation_id) = simulation_address(input)?;
    let (input, receiving_simulation_id) = simulation_address(input)?;
    let (input, _padding) = be_u32(input)?;

    let body = PointObjectState {
        object_id,
        referenced_object_id,
        update_number,
        force_id,
        modifications,
        object_type,
        object_location,
        object_orientation,
        specific_object_appearance,
        general_object_appearance,
        requester_simulation_id,
        receiving_simulation_id,
    };

    Ok((input, body.into_pdu_body()))
}
