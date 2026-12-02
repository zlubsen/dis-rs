use super::model::PointObjectState;
use crate::{
    enumerations::{ForceId, ObjectStateAppearanceGeneral, ObjectStateModificationPointObject},
    model::{Location, ObjectId, ObjectType, Orientation, SimulationAddress},
};

pub struct PointObjectStateBuilder(PointObjectState);

impl Default for PointObjectStateBuilder {
    fn default() -> Self {
        Self::new()
    }
}

impl PointObjectStateBuilder {
    #[must_use]
    pub fn new() -> Self {
        Self(PointObjectState::default())
    }

    #[must_use]
    pub fn new_from_body(body: PointObjectState) -> Self {
        Self(body)
    }

    #[must_use]
    pub fn build(self) -> PointObjectState {
        self.0
    }

    #[must_use]
    pub fn with_object_id(mut self, object_id: ObjectId) -> Self {
        self.0.object_id = object_id;
        self
    }

    #[must_use]
    pub fn with_referenced_object_id(mut self, referenced_object_id: ObjectId) -> Self {
        self.0.referenced_object_id = referenced_object_id;
        self
    }

    #[must_use]
    pub fn with_update_number(mut self, update_number: u16) -> Self {
        self.0.update_number = update_number;
        self
    }

    #[must_use]
    pub fn with_force_id(mut self, force_id: ForceId) -> Self {
        self.0.force_id = force_id;
        self
    }

    #[must_use]
    pub fn with_modifications(mut self, modifications: ObjectStateModificationPointObject) -> Self {
        self.0.modifications = modifications;
        self
    }

    #[must_use]
    pub fn with_object_type(mut self, object_type: ObjectType) -> Self {
        self.0.object_type = object_type;
        self
    }

    #[must_use]
    pub fn with_object_location(mut self, object_location: Location) -> Self {
        self.0.object_location = object_location;
        self
    }

    #[must_use]
    pub fn with_object_orientation(mut self, object_orientation: Orientation) -> Self {
        self.0.object_orientation = object_orientation;
        self
    }

    #[must_use]
    pub fn with_specific_object_appearance(mut self, specific_object_appearance: u32) -> Self {
        self.0.specific_object_appearance = specific_object_appearance;
        self
    }

    #[must_use]
    pub fn with_general_object_appearance(
        mut self,
        general_object_appearance: ObjectStateAppearanceGeneral,
    ) -> Self {
        self.0.general_object_appearance = general_object_appearance;
        self
    }

    #[must_use]
    pub fn with_requester_simulation_id(
        mut self,
        requester_simulation_id: SimulationAddress,
    ) -> Self {
        self.0.requester_simulation_id = requester_simulation_id;
        self
    }

    #[must_use]
    pub fn with_receiving_simulation_id(
        mut self,
        receiving_simulation_id: SimulationAddress,
    ) -> Self {
        self.0.receiving_simulation_id = receiving_simulation_id;
        self
    }
}
