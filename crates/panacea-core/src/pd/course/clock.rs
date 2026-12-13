//! Project a clock once and borrow its offsets across independent paths.
//! Keeping the origin alongside the projection distinguishes sampling
//! instants from PK durations without changing the existing course layout.

use super::{ExposureCourse, TracerExposure};
use aequitas::systems::si::quantities::Time;
use eunomia::RealField;
use horae::time::Instant;

/// Failure projecting an instant schedule into a caller-owned buffer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClockError {
    Length {
        points: usize,
        offsets: usize,
    },
    Empty,
    BeforeOrigin {
        index: usize,
    },
    Unordered {
        index: usize,
    },
    Overflow {
        index: usize,
    },
    /// Distinct sampling instants round to one elapsed duration.
    Collapsed {
        index: usize,
    },
}

/// Finite sampling points expressed relative to one identified input instant.
#[derive(Clone, Copy, Debug)]
pub struct SamplingClock<'a, T: RealField> {
    origin: Instant<T>,
    offsets: &'a [Time<T>],
}

impl<'a, T: RealField> SamplingClock<'a, T> {
    /// Validate all points, then write each elapsed duration once.
    ///
    /// Subtraction is monotone for finite inputs under nearest rounding.
    /// Thus increasing points may coincide after translation but cannot
    /// reverse. Check both orders to distinguish a caller error from loss
    /// of resolution. Equality with the input instant is a valid sample.
    /// Replaying the subtraction uses O(1) extra storage and keeps the
    /// buffer untouched on every error.
    ///
    /// # Errors
    /// Requires equal nonempty lengths, ordered points at or after the
    /// origin and distinct finite represented offsets.
    #[inline]
    pub fn new(
        origin: Instant<T>,
        points: &[Instant<T>],
        offsets: &'a mut [Time<T>],
    ) -> Result<Self, ClockError> {
        if points.len() != offsets.len() {
            return Err(ClockError::Length {
                points: points.len(),
                offsets: offsets.len(),
            });
        }
        if points.is_empty() {
            return Err(ClockError::Empty);
        }
        let elapsed = |point: Instant<T>| point.into_time() - origin.into_time();
        let mut previous = None;
        for (index, &point) in points.iter().enumerate() {
            if point < origin {
                return Err(ClockError::BeforeOrigin { index });
            }
            if index > 0 && point <= points[index - 1] {
                return Err(ClockError::Unordered { index });
            }
            let offset = elapsed(point);
            if !offset.into_base().is_finite() {
                return Err(ClockError::Overflow { index });
            }
            if previous == Some(offset) {
                return Err(ClockError::Collapsed { index });
            }
            previous = Some(offset);
        }
        for (out, &point) in offsets.iter_mut().zip(points) {
            *out = elapsed(point);
        }
        Ok(Self { origin, offsets })
    }

    /// The common input instant in the original coordinate system.
    pub const fn origin(&self) -> Instant<T> {
        self.origin
    }

    /// Offsets in the caller's buffer, suitable for closed-form PK.
    pub const fn offsets(&self) -> &'a [Time<T>] {
        self.offsets
    }

    /// Bind tracers to the shared offsets. Keep the clock to retain the
    /// origin, which is absent from the returned course. The response view
    /// validates tracer identities and provenance during construction.
    #[inline]
    pub fn course<'r, 's, const N: usize>(
        &self,
        tracers: &'r [TracerExposure<'r, 's, T>; N],
    ) -> ExposureCourse<'r, 's, T, N>
    where
        'a: 'r,
    {
        ExposureCourse {
            tracers,
            times: self.offsets,
        }
    }
}
