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

fn panel<T: RealField>(least: T) {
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
    let mut invalid = observations([least, T::ZERO, T::ZERO]);
    invalid[2].uncertainty = Some(" ");
    let invalid_panel = CellKillPanel {
        assay: &assay,
        monotherapies: &invalid,
    };
    assert_eq!(
        invalid_panel.expected_kill(),
        Err(BlissError::BlankUncertainty { index: 2 })
    );
    let tiny = observations([least, least, T::ZERO]);
    let reference = CellKillPanel {
        assay: &assay,
        monotherapies: &tiny,
    };
    let (registry, fused) =
        info_span!("act").in_scope(|| (reference.expected_kill(), expected_kill(&reference)));
    info_span!("assert").in_scope(|| {
        // Both paths now compose through Asclepius 0.6, which keeps the
        // exact union of two least positive effects. The registry method
        // reported `UnresolvedPositiveResponse` on Asclepius 0.5.
        assert_eq!(registry.unwrap().into_base(), least + least);
        assert_eq!(fused.unwrap().into_base(), least + least);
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
        panel(f32::from_bits(1));
        panel(f64::from_bits(1));
    });
}
