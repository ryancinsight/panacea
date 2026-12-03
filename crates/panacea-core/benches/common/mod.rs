use std::time::Instant;

pub fn measure(label: &str, inputs: usize, mut batch: impl FnMut()) {
    const BATCHES: u32 = 250_000;
    let inputs = u32::try_from(inputs).expect("fixed corpus size fits u32");
    let mut trials = [0.0; 9];
    for trial in &mut trials {
        let start = Instant::now();
        for _ in 0..BATCHES {
            batch();
        }
        *trial = start.elapsed().as_secs_f64() * 1e9 / f64::from(BATCHES * inputs);
    }
    trials.sort_by(f64::total_cmp);
    println!(
        "{label}: {:.2} [{:.2}, {:.2}] ns/item (median [min, max])",
        trials[4], trials[0], trials[8]
    );
}
