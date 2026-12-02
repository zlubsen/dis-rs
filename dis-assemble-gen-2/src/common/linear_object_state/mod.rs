pub mod builder;
pub mod model;
pub mod parser;
pub mod writer;

#[cfg(test)]
mod tests {
    use super::model::{LinearObjectState, LinearSegmentParameter};
    use crate::{
        common::{
            BodyRaw,
            model::{Pdu, PduHeader, TimeUnits, Timestamp},
            parser::parse_pdu,
        },
        enumerations::{
            AppearanceEntityOrObjectState, AppearanceObjectGeneralDamage,
            AppearanceObjectGeneralIEDPresent, AppearanceObjectGeneralPredistributed, ForceId,
            ObjectKind, ObjectStateAppearanceGeneral, ObjectStateModificationLinearObject, PduType,
            PlatformDomain,
        },
        model::{Location, ObjectId, ObjectType, Orientation, SimulationAddress},
    };
    use bytes::BytesMut;

    #[test]
    fn create_linear_object_state_internal_consistency() {
        let header = PduHeader::new_v6(1, PduType::LinearObjectState);

        let body = LinearObjectState {
            object_id: ObjectId::new(10, 10, 10),
            referenced_object_id: ObjectId::new(20, 20, 20),
            update_number: u16::MAX / 2,
            force_id: ForceId::Friendly5,
            requester_simulation_id: SimulationAddress::new(30, 30),
            receiving_simulation_id: SimulationAddress::new(40, 40),
            object_type: ObjectType {
                domain: PlatformDomain::Other,
                kind: ObjectKind::Obstacle,
                category: 2,
                subcategory: 3,
            },
            linear_segment_parameters: (1u8..=3u8)
                .map(|i| {
                    let i_f32 = f32::from(i);
                    let i_f64 = f64::from(i);

                    LinearSegmentParameter {
                        segment_number: i,
                        segment_modification: ObjectStateModificationLinearObject {
                            is_location_modified: true,
                            is_orientation_modified: true,
                        },
                        general_segment_appearance: ObjectStateAppearanceGeneral {
                            percent_complete: true,
                            damage: AppearanceObjectGeneralDamage::Damaged,
                            predistributed: AppearanceObjectGeneralPredistributed::ObjectPredistributedPriorToExerciseStart,
                            state: AppearanceEntityOrObjectState::Active,
                            is_smoking: true,
                            is_flaming: true,
                            ied_present: AppearanceObjectGeneralIEDPresent::PartiallyHidden,
                        },
                        specific_segment_appearance: u32::MAX / 2,
                        segment_location: Location::new(10.0 * i_f64, 20.0 * i_f64, 30.0 * i_f64),
                        segment_orientation: Orientation::new(100.0 * i_f32, 200.0 * i_f32, 300.0 * i_f32),
                        segment_length: 10.0 * i_f32,
                        segment_width: 20.0 * i_f32,
                        segment_height: 30.0 * i_f32,
                        segment_depth: 40.0 * i_f32
                    }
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
    fn linear_object_state_builder() {
        let linear_object_state = LinearObjectState {
            object_id: ObjectId::new(10, 10, 10),
            referenced_object_id: ObjectId::new(20, 20, 20),
            update_number: u16::MAX / 2,
            force_id: ForceId::Friendly5,
            requester_simulation_id: SimulationAddress::new(30, 30),
            receiving_simulation_id: SimulationAddress::new(40, 40),
            object_type: ObjectType {
                domain: PlatformDomain::Other,
                kind: ObjectKind::Obstacle,
                category: 2,
                subcategory: 3,
            },
            linear_segment_parameters: (1u8..=3u8)
                .map(|i| {
                    let i_f32 = f32::from(i);
                    let i_f64 = f64::from(i);

                    LinearSegmentParameter {
                        segment_number: i,
                        segment_modification: ObjectStateModificationLinearObject {
                            is_location_modified: true,
                            is_orientation_modified: true,
                        },
                        general_segment_appearance: ObjectStateAppearanceGeneral {
                            percent_complete: true,
                            damage: AppearanceObjectGeneralDamage::Damaged,
                            predistributed: AppearanceObjectGeneralPredistributed::ObjectPredistributedPriorToExerciseStart,
                            state: AppearanceEntityOrObjectState::Active,
                            is_smoking: true,
                            is_flaming: true,
                            ied_present: AppearanceObjectGeneralIEDPresent::PartiallyHidden,
                        },
                        specific_segment_appearance: u32::MAX / 2,
                        segment_location: Location::new(10.0 * i_f64, 20.0 * i_f64, 30.0 * i_f64),
                        segment_orientation: Orientation::new(100.0 * i_f32, 200.0 * i_f32, 300.0 * i_f32),
                        segment_length: 10.0 * i_f32,
                        segment_width: 20.0 * i_f32,
                        segment_height: 30.0 * i_f32,
                        segment_depth: 40.0 * i_f32
                    }
                })
                .collect(),
        };

        let linear_object_state_from_builder = LinearObjectState::builder()
            .with_object_id(linear_object_state.object_id)
            .with_referenced_object_id(linear_object_state.referenced_object_id)
            .with_update_number(linear_object_state.update_number)
            .with_force_id(linear_object_state.force_id)
            .with_requester_simulation_id(linear_object_state.requester_simulation_id)
            .with_receiving_simulation_id(linear_object_state.receiving_simulation_id)
            .with_object_type(linear_object_state.object_type)
            .with_linear_segment_parameter(linear_object_state.linear_segment_parameters[0].clone())
            .with_linear_segment_parameter(linear_object_state.linear_segment_parameters[1].clone())
            .with_linear_segment_parameter(linear_object_state.linear_segment_parameters[2].clone())
            .build();

        assert_eq!(linear_object_state, linear_object_state_from_builder);
        let linear_object_state_from_builder = linear_object_state_from_builder
            .into_builder()
            .with_linear_segment_parameters(linear_object_state.linear_segment_parameters.clone())
            .build();
        assert_eq!(linear_object_state, linear_object_state_from_builder);
    }
}
