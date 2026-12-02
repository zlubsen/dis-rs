use super::builder::LinearObjectStateBuilder;
use crate::{
    common::{
        BodyInfo, BodyRaw, Interaction,
        model::{
            EntityId, Location, ObjectId, ObjectType, Orientation, PduBody, SimulationAddress,
        },
    },
    enumerations::{
        ForceId, ObjectStateAppearanceGeneral, ObjectStateModificationLinearObject, PduType,
    },
};
use alloc::vec::Vec;
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

const BASE_LINEAR_OBJECT_STATE_BODY_LENGTH: u16 = 28;
const LINEAR_SEGMENT_PARAMETER_LENGTH: u16 = 64;

/// 5.11.3.3 Linear Object State PDU
///
/// 7.10.5 Linear Object State PDU
#[derive(Clone, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct LinearObjectState {
    pub object_id: ObjectId,
    pub referenced_object_id: ObjectId,
    pub update_number: u16, // TODO: https://doc.rust-lang.org/std/num/type.NonZeroU16.html
    pub force_id: ForceId,
    pub requester_simulation_id: SimulationAddress,
    pub receiving_simulation_id: SimulationAddress,
    pub object_type: ObjectType,
    pub linear_segment_parameters: Vec<LinearSegmentParameter>,
}

impl BodyRaw for LinearObjectState {
    type Builder = LinearObjectStateBuilder;

    fn builder() -> Self::Builder {
        Self::Builder::new()
    }

    fn into_builder(self) -> Self::Builder {
        Self::Builder::new_from_body(self)
    }

    fn into_pdu_body(self) -> PduBody {
        PduBody::LinearObjectState(self)
    }
}

impl BodyInfo for LinearObjectState {
    fn body_length(&self) -> u16 {
        BASE_LINEAR_OBJECT_STATE_BODY_LENGTH
            + (LINEAR_SEGMENT_PARAMETER_LENGTH * (self.linear_segment_parameters.len() as u16))
    }

    fn body_type(&self) -> PduType {
        PduType::LinearObjectState
    }
}

impl Interaction for LinearObjectState {
    fn originator(&self) -> Option<&EntityId> {
        None
    }

    fn receiver(&self) -> Option<&EntityId> {
        None
    }
}

/// 6.2.52 Linear Segment Parameter record
#[derive(Clone, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct LinearSegmentParameter {
    pub segment_number: u8,
    pub segment_modification: ObjectStateModificationLinearObject,
    pub general_segment_appearance: ObjectStateAppearanceGeneral,
    pub specific_segment_appearance: u32,
    pub segment_location: Location,
    pub segment_orientation: Orientation,
    pub segment_length: f32,
    pub segment_width: f32,
    pub segment_height: f32,
    pub segment_depth: f32,
}
