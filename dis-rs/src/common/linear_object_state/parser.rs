use super::model::{LinearObjectState, LinearSegmentParameter};
use crate::{
    BodyRaw,
    common::{
        entity_state::parser::force_id,
        model::PduBody,
        parser::{
            self, location, object_state_appearance_general,
            object_state_modification_linear_object, orientation, simulation_address,
        },
    },
};
use alloc::vec;
use nom::{
    IResult, Parser,
    multi::count,
    number::complete::{be_f32, be_u8, be_u16, be_u32},
};

pub(crate) fn linear_object_state_body(input: &[u8]) -> IResult<&[u8], PduBody> {
    let (input, object_id) = parser::object_id(input)?;
    let (input, referenced_object_id) = parser::object_id(input)?;
    let (input, update_number) = be_u16(input)?;
    let (input, force_id) = force_id(input)?;
    let (input, number_of_linear_segments) = be_u8(input)?;
    let (input, requester_simulation_id) = simulation_address(input)?;
    let (input, receiving_simulation_id) = simulation_address(input)?;
    let (input, object_type) = parser::object_type(input)?;
    let (input, linear_segment_parameters) = if number_of_linear_segments > 0 {
        count(linear_segment_parameter, number_of_linear_segments as usize).parse(input)?
    } else {
        (input, vec![])
    };

    let body = LinearObjectState {
        object_id,
        referenced_object_id,
        update_number,
        force_id,
        requester_simulation_id,
        receiving_simulation_id,
        object_type,
        linear_segment_parameters,
    };

    Ok((input, body.into_pdu_body()))
}

pub(crate) fn linear_segment_parameter(input: &[u8]) -> IResult<&[u8], LinearSegmentParameter> {
    let (input, segment_number) = be_u8(input)?;
    let (input, segment_modification) = object_state_modification_linear_object(input)?;
    let (input, general_segment_appearance) = object_state_appearance_general(input)?;
    let (input, specific_segment_appearance) = be_u32(input)?;
    let (input, segment_location) = location(input)?;
    let (input, segment_orientation) = orientation(input)?;
    let (input, segment_length) = be_f32(input)?;
    let (input, segment_width) = be_f32(input)?;
    let (input, segment_height) = be_f32(input)?;
    let (input, segment_depth) = be_f32(input)?;
    let (input, _padding) = be_u32(input)?;

    let data = LinearSegmentParameter {
        segment_number,
        segment_modification,
        general_segment_appearance,
        specific_segment_appearance,
        segment_location,
        segment_orientation,
        segment_length,
        segment_width,
        segment_height,
        segment_depth,
    };

    Ok((input, data))
}
