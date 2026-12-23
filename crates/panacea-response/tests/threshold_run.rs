//! Independent oracle checks for longest consecutive threshold-exceeding runs.
use aequitas::systems::si::quantities::{Dimensionless, Time};
use eunomia::RealField;
use panacea_core::pd::{CellKillAgent, CellKillFit};
use panacea_response::{DirectCellKill, ResponseScenarios, ThresholdError};
#[allow(dead_code)]
#[path = "common/interval.rs"]
mod fixture;
#[path = "common/scenario.rs"]
mod inputs;
use inputs::{pk, scenario, tracer};

const IDS: [&str; 3] = ["red", "blue", "gold"];
const CLOCK: [i64; 5] = [0, 1, 2, 3, 4];

fn with_scenarios<T: RealField>(
    choices: [(i64, i64); 3],
    check: impl FnOnce(ResponseScenarios<'_, 'static, T, 1>, [Time<T>; 5]),
) {
    let assay = fixture::assay();
    let fits = [CellKillFit {
        agent: CellKillAgent::Reported("A"),
        ..fixture::fit(&assay, T::ONE, T::ONE, T::ONE)
    }];
    let pk_rows = choices.map(|(a, k)| {
        pk(
            T::from_integer(a),
            T::from_integer(k) * T::from_f64(core::f64::consts::LN_2),
        )
    });
    let times = CLOCK.map(|t| Time::from_base(T::from_integer(t)));
    let models = fits.each_ref().map(|f| DirectCellKill::new(f).unwrap());
    let rows = pk_rows.each_ref().map(|r| [tracer("A", r)]);
    let scenarios = core::array::from_fn::<_, 3, _>(|i| scenario(IDS[i], &rows[i], &times));
    let set = ResponseScenarios::new(&models, &scenarios).unwrap();
    check(set, times);
}

fn verify_precision<T: RealField>() {
    // At t = [0, 1, 2, 3, 4] and k = ln(2):
    //   "red"  (a=4, k=1): C = [4, 2, 1, 0.5, 0.25] => p = [0.8, 0.6667, 0.5, 0.3333, 0.2]
    //   "blue" (a=8, k=1): C = [8, 4, 2, 1, 0.5]    => p = [0.8889, 0.8, 0.6667, 0.5, 0.3333]
    //   "gold" (a=8, k=1): identical to "blue" (tests first-scenario tie break)
    with_scenarios::<T>([(4, 1), (8, 1), (8, 1)], |set, times| {
        let half = Dimensionless::from_base(T::from_f64(0.5));
        let full = set.longest_run_at_or_above(0, 4, half).unwrap();
        assert_eq!(full.scenario_id, "blue");
        assert_eq!(full.len, 4);
        assert_eq!(full.indices, Some([0, 3]));
        assert_eq!(full.offsets, Some([times[0], times[3]]));
        assert!(full.lower_len <= full.len);
        assert!(full.len <= full.upper_len);

        // Exact equality at threshold on "red" at t = 2 (C = 1, EC50 = 1 => p = 0.5).
        let red = set.trajectories().next().unwrap();
        let red_run = red.longest_run_at_or_above(0, 4, half).unwrap();
        assert_eq!(red_run.len, 3);
        assert_eq!(red_run.indices, Some([0, 2]));
        assert!(red_run.lower_len <= red_run.len && red_run.len <= red_run.upper_len);

        // Single-point window: hit and miss.
        let hit = red.longest_run_at_or_above(2, 2, half).unwrap();
        assert_eq!(hit.len, 1);
        assert_eq!(hit.indices, Some([2, 2]));
        assert_eq!(hit.offsets, Some([times[2], times[2]]));

        let miss = red.longest_run_at_or_above(3, 3, half).unwrap();
        assert_eq!(miss.len, 0);
        assert_eq!(miss.indices, None);
        assert_eq!(miss.offsets, None);

        // Impossible threshold yields empty run.
        let none = set
            .longest_run_at_or_above(0, 4, Dimensionless::from_base(T::ONE))
            .unwrap();
        assert_eq!(none.len, 0);
        assert_eq!(none.indices, None);
        assert_eq!(none.offsets, None);
        assert_eq!(none.scenario_id, "red");

        // Zero threshold covers every readout in the window.
        let all = set
            .longest_run_at_or_above(1, 3, Dimensionless::from_base(T::ZERO))
            .unwrap();
        assert_eq!(all.len, 3);
        assert_eq!(all.indices, Some([1, 3]));
        assert_eq!(all.scenario_id, "red");

        // Validation diagnostics and precedence.
        for bad in [-0.1, 1.1, f64::NAN, f64::INFINITY] {
            let theta = Dimensionless::from_base(T::from_f64(bad));
            assert!(matches!(
                set.longest_run_at_or_above(9, 1, theta),
                Err(ThresholdError::InvalidThreshold(_))
            ));
        }
        assert_eq!(
            set.longest_run_at_or_above(5, 0, half),
            Err(ThresholdError::Index { index: 5, len: 5 })
        );
        assert_eq!(
            set.longest_run_at_or_above(3, 2, half),
            Err(ThresholdError::InvalidWindow { first: 3, last: 2 })
        );
    });
}

#[test]
fn longest_run_f32_and_f64() {
    verify_precision::<f32>();
    verify_precision::<f64>();
}
