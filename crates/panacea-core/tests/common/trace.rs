use tracing_subscriber::fmt::format::FmtSpan;

pub fn traced<T>(test: impl FnOnce() -> T) -> T {
    let subscriber = tracing_subscriber::fmt()
        .with_test_writer()
        .with_span_events(FmtSpan::FULL)
        .finish();
    tracing::subscriber::with_default(subscriber, test)
}
