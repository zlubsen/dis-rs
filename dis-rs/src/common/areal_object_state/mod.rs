pub mod builder;
pub mod model;
pub mod parser;
pub mod writer;

#[cfg(test)]
mod tests {
    use super::model::ArealObjectState;
    use crate::{
        common::{
            BodyRaw,
            model::{Pdu, PduHeader, TimeUnits, Timestamp},
            parser::parse_pdu,
        },
        enumerations::{
            AppearanceEntityOrObjectState, AppearanceObjectGeneralDamage,
            AppearanceObjectGeneralIEDPresent, AppearanceObjectGeneralPredistributed, ForceId,
            ObjectKind, ObjectStateAppearanceGeneral, ObjectStateModificationArealObject, PduType,
            PlatformDomain,
        },
        model::{Location, ObjectId, ObjectType, SimulationAddress},
    };
    use bytes::BytesMut;

    #[test]
    fn create_areal_object_state_internal_consistency() {
        let header = PduHeader::new_v6(1, PduType::ArealObjectState);

        let body = ArealObjectState {
            object_id: ObjectId::new(10, 10, 10),
            referenced_object_id: ObjectId::new(20, 20, 20),
            update_number: u16::MAX / 2,
            force_id: ForceId::Friendly5,
            modifications: ObjectStateModificationArealObject {
                is_location_modified: true,
            },
            object_type: ObjectType {
                domain: PlatformDomain::Other,
                kind: ObjectKind::Obstacle,
                category: 2,
                subcategory: 3,
            },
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
            points: (1u8..=3u8)
                .map(|i| {
                    let i_f64 = f64::from(i);
                    Location::new(10.0 * i_f64, 20.0 * i_f64, 30.0 * i_f64)
                })
                .collect(),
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
    fn areal_object_state_builder() {
        let areal_object_state = ArealObjectState {
            object_id: ObjectId::new(10, 10, 10),
            referenced_object_id: ObjectId::new(20, 20, 20),
            update_number: u16::MAX / 2,
            force_id: ForceId::Friendly5,
            modifications: ObjectStateModificationArealObject {
                is_location_modified: true,
            },
            object_type: ObjectType {
                domain: PlatformDomain::Other,
                kind: ObjectKind::Obstacle,
                category: 2,
                subcategory: 3,
            },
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
            points: (1u8..=3u8)
                .map(|i| {
                    let i_f64 = f64::from(i);
                    Location::new(10.0 * i_f64, 20.0 * i_f64, 30.0 * i_f64)
                })
                .collect::<Vec<_>>(),
        };

        let areal_object_state_from_builder = ArealObjectState::builder()
            .with_object_id(areal_object_state.object_id)
            .with_referenced_object_id(areal_object_state.referenced_object_id)
            .with_update_number(areal_object_state.update_number)
            .with_force_id(areal_object_state.force_id)
            .with_modifications(areal_object_state.modifications)
            .with_object_type(areal_object_state.object_type)
            .with_specific_object_appearance(areal_object_state.specific_object_appearance)
            .with_general_object_appearance(areal_object_state.general_object_appearance)
            .with_requester_simulation_id(areal_object_state.requester_simulation_id)
            .with_receiving_simulation_id(areal_object_state.receiving_simulation_id)
            .with_point(areal_object_state.points[0])
            .with_point(areal_object_state.points[1])
            .with_point(areal_object_state.points[2])
            .build();

        assert_eq!(areal_object_state, areal_object_state_from_builder);
        let areal_object_state_from_builder = areal_object_state_from_builder
            .into_builder()
            .with_points(areal_object_state.points.clone())
            .build();
        assert_eq!(areal_object_state, areal_object_state_from_builder);
    }
}
