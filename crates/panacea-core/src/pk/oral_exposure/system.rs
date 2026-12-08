use eunomia::RealField;
use horae::{system::ExplicitSystem, time::Instant};

use super::{OralExposure, OralExposureError, STATE_LEN, model::validate_state};

impl<T: RealField> ExplicitSystem<T> for OralExposure<T> {
    type Error = OralExposureError;

    #[inline]
    fn evaluate(
        &self,
        _time: Instant<T>,
        state: &[T],
        derivative: &mut [T],
    ) -> Result<(), Self::Error> {
        let state: &[T; STATE_LEN] = state.try_into().map_err(|_| OralExposureError::Shape)?;
        let derivative: &mut [T; STATE_LEN] = derivative
            .try_into()
            .map_err(|_| OralExposureError::Shape)?;
        validate_state(state)?;
        let [depot, plasma, ..] = *state;
        let absorbed = *self.absorption.as_base() * depot;
        if !absorbed.is_finite() {
            return Err(OralExposureError::AbsorptionFlux);
        }
        let eliminated = *self.elimination.as_base() * plasma;
        if !eliminated.is_finite() {
            return Err(OralExposureError::EliminationFlux);
        }
        let unbound = self.unbound_plasma(plasma)?;
        *derivative = [-absorbed, absorbed - eliminated, eliminated, unbound];
        Ok(())
    }
}
