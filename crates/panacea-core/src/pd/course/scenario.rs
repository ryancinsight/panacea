use super::{CourseError, ExposureCourse};
use crate::{EvidenceKind, validation::has_text};
use eunomia::RealField;

/// One named joint PK alternative, fixed for the whole schedule.
#[derive(Clone, Copy, Debug)]
pub struct ExposureScenario<'record, 'source, T: RealField, const N: usize> {
    /// Case-sensitive identity, unique within this finite set.
    pub id: &'source str,
    /// Provenance of this combination of tracer models.
    pub source: &'source str,
    pub evidence: EvidenceKind,
    pub course: ExposureCourse<'record, 'source, T, N>,
}

/// Structural failure in a matched set. All indices are zero-based.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScenarioSetError {
    Empty,
    InvalidId {
        scenario: usize,
    },
    DuplicateId {
        first: usize,
        repeated: usize,
    },
    MissingSource {
        scenario: usize,
    },
    Course {
        scenario: usize,
        source: CourseError,
    },
    ClockMismatch {
        scenario: usize,
    },
    AgentMismatch {
        scenario: usize,
        agent: usize,
    },
}

impl<T: RealField, const N: usize> ExposureScenario<'_, '_, T, N> {
    /// Check the complete finite domain before any response is evaluated.
    /// Origins and offsets must coincide after unit conversion. Callers
    /// supply a common coordinate system and resolve registry aliases.
    ///
    /// # Errors
    /// Rejects an empty set, missing or padded IDs, duplicate IDs, blank
    /// sources, invalid courses and unmatched clocks or agent columns.
    pub fn validate_set(rows: &[Self]) -> Result<(), ScenarioSetError> {
        use ScenarioSetError as Error;
        let reference = &rows.first().ok_or(Error::Empty)?.course;
        for (scenario, row) in rows.iter().enumerate() {
            if row.id.is_empty() || row.id.trim() != row.id {
                return Err(Error::InvalidId { scenario });
            }
            if let Some(first) = rows[..scenario].iter().position(|other| other.id == row.id) {
                return Err(Error::DuplicateId {
                    first,
                    repeated: scenario,
                });
            }
            if !has_text(row.source) {
                return Err(Error::MissingSource { scenario });
            }
            let course = &row.course;
            let invalid = |source| Error::Course { scenario, source };
            if scenario == 0 {
                reference.validate().map_err(invalid)?;
                continue;
            }
            // Shared storage proves equal offsets only. Compare origins
            // even on the fast path before inheriting schedule validation.
            if reference.origin != course.origin
                || (!core::ptr::eq(reference.offsets, course.offsets)
                    && reference.offsets != course.offsets)
            {
                return Err(Error::ClockMismatch { scenario });
            }
            course.validate_tracers().map_err(invalid)?;
            for (agent, (a, b)) in reference.tracers.iter().zip(course.tracers).enumerate() {
                if !a.agent.matches(a.source, b.agent, b.source) {
                    return Err(Error::AgentMismatch { scenario, agent });
                }
            }
        }
        Ok(())
    }
}
