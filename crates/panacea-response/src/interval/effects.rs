//! Corner predictions and outward hull shared by every interval API.
/// Native predictions at both ordered corners and the outward hull.
#[derive(Clone, Copy)]
pub(crate) struct Effects<T> {
    pub(crate) corners: [T; 2],
    pub(crate) lower: T,
    pub(crate) upper: T,
}
