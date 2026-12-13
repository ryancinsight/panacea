//! Timed region contains only the validated public query and output consumption.
use aequitas::systems::si::quantities::Time;
use eunomia::RealField;
use panacea_core::pd::{CellKillAgent, CellKillFit};
use panacea_response::{DirectCellKill, ResponseScenarios};
use std::{
    future::Future,
    hint::black_box,
    num::NonZeroUsize,
    pin::pin,
    task::{Context, Poll, Waker},
};

#[path = "../../panacea-core/benches/common/mod.rs"]
mod common;
#[path = "../tests/common/interval.rs"]
mod fixture;
#[path = "../tests/common/scenario.rs"]
mod inputs;

fn window<T: RealField, const BATCHES: u32>(width: usize) {
    let one = T::ONE;
    let assay = fixture::assay();
    let fits = ["A", "B"].map(|id| CellKillFit {
        agent: CellKillAgent::Reported(id),
        ..fixture::fit(&assay, one, one, one)
    });
    let models = fits.each_ref().map(|f| DirectCellKill::new(f).unwrap());
    // Establish the unit-fit midpoint before timing the scenario queries.
    let point = fixture::exposure(one, one);
    let midpoint = models[0].predict_interval(&point).unwrap();
    assert_eq!(midpoint.lower, midpoint.upper);
    assert_eq!(midpoint.lower.into_base(), one.scale_binary(-1));
    let pk_rows = [[8, 4], [12, 16], [20, 1]].map(|row| {
        row.map(|q| inputs::pk(T::from_integer(q).scale_binary(-2), one.scale_binary(-3)))
    });
    let rows = pk_rows
        .each_ref()
        .map(|r| [inputs::tracer("A", &r[0]), inputs::tracer("B", &r[1])]);
    let last = width - 1;
    let times = (0..width)
        .map(|i| Time::from_base(T::from_count(i) / T::from_count(last)))
        .collect::<Vec<_>>();
    let ids = ["red", "blue", "gold"];
    let paths = core::array::from_fn::<_, 3, _>(|i| inputs::scenario(ids[i], &rows[i], &times));
    let set = ResponseScenarios::new(&models, &paths).unwrap();
    let direct = || black_box(set).maximum_decline(0, last).unwrap();
    let budget = NonZeroUsize::new(64).unwrap();
    let samples = width * paths.len();
    let cooperative = || {
        // The source is always ready. Only the known budget can suspend.
        // Count poll cost without an executor. Integration tests verify wakes.
        let mut task = pin!(black_box(set).cooperative(budget).maximum_decline(0, last));
        let mut cx = Context::from_waker(Waker::noop());
        for _ in 0..=samples / budget.get() {
            if let Poll::Ready(result) = task.as_mut().poll(&mut cx) {
                return result.unwrap();
            }
        }
        panic!("exceeded the sample budget")
    };
    assert_eq!(direct(), cooperative());
    let label = format!("{} {width} offsets", core::any::type_name::<T>());
    common::measure::<BATCHES>(&format!("{label} direct"), samples, || {
        black_box(direct());
    });
    common::measure::<BATCHES>(&format!("{label} cooperative"), samples, || {
        black_box(cooperative());
    });
    #[cfg(feature = "stages")]
    {
        use futures_executor::block_on;
        use panacea_response::stages::{Inline, Local, Scheduled, Scoped, SyncTask};
        let k = NonZeroUsize::new(paths.len()).unwrap();
        let inline = || {
            black_box(set)
                .staged(Inline, k)
                .maximum_decline(0, last)
                .unwrap()
        };
        let scoped = || {
            black_box(set)
                .staged(Scoped(SyncTask), k)
                .maximum_decline(0, last)
                .unwrap()
        };
        let local = || {
            block_on(
                black_box(set)
                    .staged(Local, k)
                    .maximum_decline(0, last, budget),
            )
            .unwrap()
        };
        let scheduled = || {
            block_on(
                black_box(set)
                    .staged(Scheduled, k)
                    .maximum_decline(0, last, budget),
            )
            .unwrap()
        };
        timed::<_, BATCHES>(&label, "inline", samples, inline, direct());
        timed::<_, BATCHES>(&label, "scoped", samples, scoped, direct());
        timed::<_, BATCHES>(&label, "local", samples, local, direct());
        timed::<_, BATCHES>(&label, "scheduled", samples, scheduled, direct());
    }
}

#[cfg(feature = "stages")]
fn timed<R: PartialEq + core::fmt::Debug, const BATCHES: u32>(
    label: &str,
    name: &str,
    samples: usize,
    query: impl Fn() -> R,
    expected: R,
) {
    assert_eq!(query(), expected);
    common::measure::<BATCHES>(&format!("{label} {name}"), samples, || {
        black_box(query());
    });
}

fn measure<T: RealField>() {
    // At least 125000 samples per trial, irrespective of schedule length.
    window::<T, 5209>(8);
    window::<T, 1303>(32);
    window::<T, 326>(128);
    window::<T, 11>(4097);
}
fn main() {
    measure::<f32>();
    measure::<f64>();
}
