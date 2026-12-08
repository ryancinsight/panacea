use eunomia::RealField;
use horae::{system::ExplicitSystem, time::Instant};

use super::{
    MetaboliteAccounting, MetaboliteError, STATE_LEN,
    model::{AMOUNT, ELIMINATED, EXPOSURE},
};
use crate::pk::{brain_exposure, oral_exposure::REMOVAL_COORDINATE};

impl<T: RealField> ExplicitSystem<T> for MetaboliteAccounting<T> {
    type Error = MetaboliteError;

    #[inline]
    fn evaluate(
        &self,
        time: Instant<T>,
        state: &[T],
        derivative: &mut [T],
    ) -> Result<(), Self::Error> {
        let state: &[T; STATE_LEN] = state.try_into().map_err(|_| MetaboliteError::Shape)?;
        let derivative: &mut [T; STATE_LEN] =
            derivative.try_into().map_err(|_| MetaboliteError::Shape)?;
        let mut rates = [T::ZERO; STATE_LEN];
        self.parent
            .evaluate(
                time,
                &state[..brain_exposure::STATE_LEN],
                &mut rates[..brain_exposure::STATE_LEN],
            )
            .map_err(MetaboliteError::Parent)?;
        let concentration = self.unbound_metabolite(state)?;
        let eliminated = *self.elimination.as_base() * state[AMOUNT];
        if !eliminated.is_finite() {
            return Err(MetaboliteError::EliminationFlux);
        }
        let formed = *self.yield_fraction.as_base() * rates[REMOVAL_COORDINATE];
        // Both flux magnitudes are finite and nonnegative. Formation
        // reuses the reported total parent removal exactly once.
        rates[AMOUNT] = formed - eliminated;
        rates[ELIMINATED] = eliminated;
        rates[EXPOSURE] = concentration;
        *derivative = rates;
        Ok(())
    }
}
