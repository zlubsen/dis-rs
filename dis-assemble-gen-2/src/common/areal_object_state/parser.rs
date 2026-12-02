use super::model::ArealObjectState;
use crate::{
    BodyRaw,
    common::{
        entity_state::parser::force_id,
        model::PduBody,
        parser::{
            self, location, object_state_appearance_general,
            object_state_modification_areal_object, simulation_address,
        },
    },
};
use alloc::vec;
use nom::{
    IResult, Parser,
    multi::count,
    number::complete::{be_u16, be_u32},
};

pub(crate) fn areal_object_state_body(input: &[u8]) -> IResult<&[u8], PduBody> {
    let (input, object_id) = parser::object_id(input)?;
    let (input, referenced_object_id) = parser::object_id(input)?;
    let (input, update_number) = be_u16(input)?;
    let (input, force_id) = force_id(input)?;
    let (input, modifications) = object_state_modification_areal_object(input)?;
    let (input, object_type) = parser::object_type(input)?;
    let (input, specific_object_appearance) = be_u32(input)?;
    let (input, general_object_appearance) = object_state_appearance_general(input)?;
    let (input, number_of_points) = be_u16(input)?;
    let (input, requester_simulation_id) = simulation_address(input)?;
    let (input, receiving_simulation_id) = simulation_address(input)?;
    let (input, points) = if number_of_points > 0 {
        count(location, number_of_points as usize).parse(input)?
    } else {
        (input, vec![])
    };

    let body = ArealObjectState {
        object_id,
        referenced_object_id,
        update_number,
        force_id,
        modifications,
        object_type,
        specific_object_appearance,
        general_object_appearance,
        requester_simulation_id,
        receiving_simulation_id,
        points,
    };

    Ok((input, body.into_pdu_body()))
}
