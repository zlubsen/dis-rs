use super::builder::PointObjectStateBuilder;
use crate::{
    BodyInfo, BodyRaw, Interaction,
    common::model::{Location, ObjectId},
    enumerations::{
        ForceId, ObjectStateAppearanceGeneral, ObjectStateModificationPointObject, PduType,
    },
    model::{EntityId, ObjectType, Orientation, PduBody, SimulationAddress},
};
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

const POINT_OBJECT_STATE_BODY_LENGTH: u16 = 76;

/// 5.11.3.2 Point Object State PDU
///
/// 7.10.4 Point Object State PDU
#[derive(Clone, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct PointObjectState {
    pub object_id: ObjectId,
    pub referenced_object_id: ObjectId,
    pub update_number: u16, // TODO: https://doc.rust-lang.org/std/num/type.NonZeroU16.html
    pub force_id: ForceId,
    pub modifications: ObjectStateModificationPointObject,
    pub object_type: ObjectType,
    pub object_location: Location,
    pub object_orientation: Orientation,
    pub specific_object_appearance: u32,
    pub general_object_appearance: ObjectStateAppearanceGeneral,
    pub requester_simulation_id: SimulationAddress,
    pub receiving_simulation_id: SimulationAddress,
}

impl BodyRaw for PointObjectState {
    type Builder = PointObjectStateBuilder;

    fn builder() -> Self::Builder {
        Self::Builder::new()
    }

    fn into_builder(self) -> Self::Builder {
        Self::Builder::new_from_body(self)
    }

    fn into_pdu_body(self) -> crate::model::PduBody {
        PduBody::PointObjectState(self)
    }
}

impl BodyInfo for PointObjectState {
    fn body_length(&self) -> u16 {
        POINT_OBJECT_STATE_BODY_LENGTH
    }

    fn body_type(&self) -> PduType {
        PduType::PointObjectState
    }
}

impl Interaction for PointObjectState {
    fn originator(&self) -> Option<&EntityId> {
        None
    }

    fn receiver(&self) -> Option<&EntityId> {
        None
    }
}
