use super::builder::ArealObjectStateBuilder;
use crate::{
    BodyInfo, BodyRaw, Interaction,
    common::model::{Location, ObjectId},
    enumerations::{
        ForceId, ObjectStateAppearanceGeneral, ObjectStateModificationArealObject, PduType,
    },
    model::{EntityId, ObjectType, PduBody, SimulationAddress},
};
use alloc::vec::Vec;
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

const BASE_AREAL_OBJECT_STATE_BODY_LENGTH: u16 = 36;

/// 5.11.3.4 Areal Object State PDU
///
/// 7.10.6 Areal Object State PDU
#[derive(Clone, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct ArealObjectState {
    pub object_id: ObjectId,
    pub referenced_object_id: ObjectId,
    pub update_number: u16, // TODO: https://doc.rust-lang.org/std/num/type.NonZeroU16.html
    pub force_id: ForceId,
    pub modifications: ObjectStateModificationArealObject,
    pub object_type: ObjectType,
    pub specific_object_appearance: u32,
    pub general_object_appearance: ObjectStateAppearanceGeneral,
    pub requester_simulation_id: SimulationAddress,
    pub receiving_simulation_id: SimulationAddress,
    pub points: Vec<Location>,
}

impl BodyRaw for ArealObjectState {
    type Builder = ArealObjectStateBuilder;

    fn builder() -> Self::Builder {
        Self::Builder::new()
    }

    fn into_builder(self) -> Self::Builder {
        Self::Builder::new_from_body(self)
    }

    fn into_pdu_body(self) -> PduBody {
        PduBody::ArealObjectState(self)
    }
}

impl BodyInfo for ArealObjectState {
    fn body_length(&self) -> u16 {
        BASE_AREAL_OBJECT_STATE_BODY_LENGTH + (Location::LENGTH * (self.points.len() as u16))
    }

    fn body_type(&self) -> PduType {
        PduType::ArealObjectState
    }
}

impl Interaction for ArealObjectState {
    fn originator(&self) -> Option<&EntityId> {
        None
    }

    fn receiver(&self) -> Option<&EntityId> {
        None
    }
}
