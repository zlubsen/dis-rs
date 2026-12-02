pub mod builder;
pub mod model;
pub mod parser;
pub mod writer;

#[cfg(test)]
mod tests {
    use super::model::PointObjectState;
    use crate::{
        common::{
            BodyRaw,
            model::{Pdu, PduHeader, TimeUnits, Timestamp},
            parser::parse_pdu,
        },
        enumerations::{
            AppearanceEntityOrObjectState, AppearanceObjectGeneralDamage,
            AppearanceObjectGeneralIEDPresent, AppearanceObjectGeneralPredistributed, ForceId,
            ObjectKind, ObjectStateAppearanceGeneral, ObjectStateModificationPointObject, PduType,
            PlatformDomain,
        },
        model::{Location, ObjectId, ObjectType, Orientation, SimulationAddress},
    };
    use bytes::BytesMut;

    #[test]
    fn create_point_object_state_internal_consistency() {
        let header = PduHeader::new_v6(1, PduType::PointObjectState);

        let body = PointObjectState {
            object_id: ObjectId::new(10, 10, 10),
            referenced_object_id: ObjectId::new(20, 20, 20),
            update_number: u16::MAX / 2,
            force_id: ForceId::Friendly5,
            modifications: ObjectStateModificationPointObject {
                is_location_modified: true,
                is_orientation_modified: true,
            },
            object_type: ObjectType {
                domain: PlatformDomain::Other,
                kind: ObjectKind::Obstacle,
                category: 2,
                subcategory: 3,
            },
            object_location: Location::new(10.0, 20.0, 30.0),
            object_orientation: Orientation::new(100.0, 200.0, 300.0),
            specific_object_appearance: u32::MAX / 2,
            general_object_appearance: ObjectStateAppearanceGeneral {
                percent_complete: true,
                damage: AppearanceObjectGeneralDamage::Damaged,
                predistributed:
                    AppearanceObjectGeneralPredistributed::ObjectPredistributedPriorToExerciseStart,
                state: AppearanceEntityOrObjectState::Active,
                is_smoking: true,
                is_flaming: true,
                ied_present: AppearanceObjectGeneralIEDPresent::PartiallyHidden,
            },
            requester_simulation_id: SimulationAddress::new(30, 30),
            receiving_simulation_id: SimulationAddress::new(40, 40),
        }
        .into_pdu_body();
        let original_pdu = Pdu::finalize_from_parts(
            header,
            body,
            Timestamp::Absolute(TimeUnits::new(35_791_394).unwrap()),
        );
        let pdu_length = original_pdu.header.pdu_length;
        let original_length = original_pdu.pdu_length();

        let mut buf = BytesMut::with_capacity(pdu_length as usize);

        let serialized_length = original_pdu.serialize(&mut buf).unwrap();

        assert_eq!(original_length, serialized_length);

        let parsed = parse_pdu(&buf);
        match parsed {
            Ok(ref pdu) => {
                assert_eq!(&original_pdu, pdu);
            }
            Err(ref err) => {
                panic!("Parse error: {err}");
            }
        }
    }

    #[test]
    fn point_object_state_builder() {
        let point_object_state = PointObjectState {
            object_id: ObjectId::new(10, 10, 10),
            referenced_object_id: ObjectId::new(20, 20, 20),
            update_number: u16::MAX / 2,
            force_id: ForceId::Friendly5,
            modifications: ObjectStateModificationPointObject {
                is_location_modified: true,
                is_orientation_modified: true,
            },
            object_type: ObjectType {
                domain: PlatformDomain::Other,
                kind: ObjectKind::Obstacle,
                category: 2,
                subcategory: 3,
            },
            object_location: Location::new(10.0, 20.0, 30.0),
            object_orientation: Orientation::new(100.0, 200.0, 300.0),
            specific_object_appearance: u32::MAX / 2,
            general_object_appearance: ObjectStateAppearanceGeneral {
                percent_complete: true,
                damage: AppearanceObjectGeneralDamage::Damaged,
                predistributed:
                    AppearanceObjectGeneralPredistributed::ObjectPredistributedPriorToExerciseStart,
                state: AppearanceEntityOrObjectState::Active,
                is_smoking: true,
                is_flaming: true,
                ied_present: AppearanceObjectGeneralIEDPresent::PartiallyHidden,
            },
            requester_simulation_id: SimulationAddress::new(30, 30),
            receiving_simulation_id: SimulationAddress::new(40, 40),
        };

        let point_object_state_from_builder = PointObjectState::builder()
            .with_object_id(point_object_state.object_id)
            .with_referenced_object_id(point_object_state.referenced_object_id)
            .with_update_number(point_object_state.update_number)
            .with_force_id(point_object_state.force_id)
            .with_modifications(point_object_state.modifications)
            .with_object_type(point_object_state.object_type)
            .with_object_location(point_object_state.object_location)
            .with_object_orientation(point_object_state.object_orientation)
            .with_specific_object_appearance(point_object_state.specific_object_appearance)
            .with_general_object_appearance(point_object_state.general_object_appearance)
            .with_requester_simulation_id(point_object_state.requester_simulation_id)
            .with_receiving_simulation_id(point_object_state.receiving_simulation_id)
            .build();

        assert_eq!(point_object_state, point_object_state_from_builder);
        let point_object_state_from_builder =
            point_object_state_from_builder.into_builder().build();
        assert_eq!(point_object_state, point_object_state_from_builder);
    }
}
