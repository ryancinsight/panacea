use aequitas::systems::si::quantities::{Dimensionless, MolarConcentration};
use eunomia::RealField;
use panacea_core::{
    AssayConditions, AssayContext, AssayMethod, EvidenceKind,
    pd::{BlissError, CellKillAgent, CellKillAssay, CellKillObservation, CellKillPanel},
};
use panacea_response::{PanelError, expected_kill};
use tracing::info_span;
#[path = "../../panacea-core/tests/common/trace.rs"]
mod trace;

fn panel<T: RealField>(least: T, cases: &[([T; 3], T)]) {
    let assay = info_span!("arrange").in_scope(|| CellKillAssay {
        source: "Independent outcome counts",
        specimen: "Synthetic",
        control_basis: "Normalized untreated survival",
        context: AssayContext {
            method: Some(AssayMethod::FunctionalResponse),
            protocol: None,
            conditions: AssayConditions::default(),
        },
        taxon: None,
    });
    let observations = |values: [T; 3]| {
        core::array::from_fn::<_, 3, _>(|i| CellKillObservation {
            agent: CellKillAgent::Reported(["A", "B", "C"][i]),
            concentration: None,
            fraction_killed: Dimensionless::from_base(values[i]),
            evidence: EvidenceKind::Assumed,
            uncertainty: None,
        })
    };
    // If only one event is nonempty, its union with the others is
    // exactly that event. Test all positions, including a negative zero.
    for value in [
        least,
        T::EPSILON.scale_binary(-2),
        T::EPSILON.scale_binary(-2) * (T::ONE + T::EPSILON),
        T::ONE / T::from_integer(10),
    ] {
        for index in 0..3 {
            let records = info_span!("arrange", index).in_scope(|| {
                let mut input = [T::ZERO, -T::ZERO, T::ZERO];
                input[index] = value;
                observations(input)
            });
            let reference = CellKillPanel {
                assay: &assay,
                monotherapies: &records,
            };
            let (core, adapter) = info_span!("act")
                .in_scope(|| (reference.expected_kill(), expected_kill(&reference)));
            info_span!("assert").in_scope(|| {
                assert_eq!(adapter.unwrap().into_base(), value);
                assert_eq!(core.unwrap().into_base(), value);
            });
        }
    }
    // Exact survival products on represented inputs, rounded once.
    // See docs/bliss-response.md for the independent rational oracle.
    for &(effects, expected) in cases {
        let records = info_span!("arrange", ?effects).in_scope(|| observations(effects));
        let panel = CellKillPanel {
            assay: &assay,
            monotherapies: &records,
        };
        let (core, adapter) =
            info_span!("act").in_scope(|| (panel.expected_kill(), expected_kill(&panel)));
        info_span!("assert", ?effects).in_scope(|| {
            assert_eq!(adapter.unwrap().into_base(), expected);
            assert_eq!(core.unwrap().into_base(), expected);
        });
    }
    for first in [T::ZERO, least, T::ONE] {
        let invalid = info_span!("arrange", ?first).in_scope(|| {
            let mut records = observations([first, T::ZERO, T::ZERO]);
            records[2].uncertainty = Some(" ");
            records
        });
        let panel = CellKillPanel {
            assay: &assay,
            monotherapies: &invalid,
        };
        let (core, adapter) =
            info_span!("act").in_scope(|| (panel.expected_kill(), expected_kill(&panel)));
        info_span!("assert").in_scope(|| {
            let error = BlissError::BlankUncertainty { index: 2 };
            assert_eq!(core, Err(error));
            assert_eq!(adapter, Err(PanelError::Evidence(error)));
        });
    }
    let tiny = observations([least, least, T::ZERO]);
    let reference = CellKillPanel {
        assay: &assay,
        monotherapies: &tiny,
    };
    let (core, adapter) =
        info_span!("act").in_scope(|| (reference.expected_kill(), expected_kill(&reference)));
    info_span!("assert").in_scope(|| {
        // The exact union 2q − q² rounds to 2q in both precisions.
        assert_eq!(core.unwrap().into_base(), least + least);
        assert_eq!(adapter.unwrap().into_base(), least + least);
        let mut regular = observations([
            T::ONE.scale_binary(-1),
            T::ONE.scale_binary(-2),
            T::ONE.scale_binary(-3),
        ]);
        let predict = |r: &[_; 3]| {
            expected_kill(&CellKillPanel {
                assay: &assay,
                monotherapies: r,
            })
        };
        // 1*3*7 of 2*4*8 equally likely outcomes survive.
        assert_eq!(
            predict(&regular).unwrap().into_base(),
            T::from_integer(43).scale_binary(-6)
        );
        regular[2].concentration = Some(MolarConcentration::from_base(T::ZERO));
        assert_eq!(
            predict(&regular),
            Err(PanelError::Evidence(BlissError::NonzeroControl {
                index: 2
            }))
        );
        regular[1] = regular[0];
        assert_eq!(
            predict(&regular),
            Err(PanelError::Evidence(BlissError::DuplicateAgent {
                first: 0,
                repeated: 1
            }))
        );
    });
}
#[test]
fn fused_panels_retain_subnormal_effects_and_evidence_checks() {
    trace::traced(|| {
        panel(
            f32::from_bits(1),
            &[
                ([1e-6, 0., 3e-6], f32::from_bits(0x3686_37b7)),
                ([1e-5, 2e-5, 3e-5], f32::from_bits(0x387b_a754)),
                ([1e-3, 1e-3, 0.], f32::from_bits(0x3b03_01a8)),
                ([1e-9, 2e-9, 0.], f32::from_bits(0x314e_288e)),
            ],
        );
        panel(
            f64::from_bits(1),
            &[
                ([1e-12, 0., 5e-13], f64::from_bits(0x3d7a_6366_41c4_d56e)),
                ([1e-17, 1e-17, 0.], f64::from_bits(0x3c77_0ef5_4646_d497)),
            ],
        );
    });
}
