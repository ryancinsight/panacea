use eunomia::RealField;
use horae::{system::ExplicitSystem, time::Instant};

use super::{
    BrainExposure, BrainExposureError, STATE_LEN,
    model::{BRAIN_AMOUNT, BRAIN_AUC},
};
use crate::pk::{numeric::scaled_concentration, oral_exposure};

impl<T: RealField> ExplicitSystem<T> for BrainExposure<T> {
    type Error = BrainExposureError;

    #[inline]
    fn evaluate(
        &self,
        time: Instant<T>,
        state: &[T],
        derivative: &mut [T],
    ) -> Result<(), Self::Error> {
        let state: &[T; STATE_LEN] = state.try_into().map_err(|_| BrainExposureError::Shape)?;
        let derivative: &mut [T; STATE_LEN] = derivative
            .try_into()
            .map_err(|_| BrainExposureError::Shape)?;
        let mut oral_rates = [T::ZERO; oral_exposure::STATE_LEN];
        self.oral
            .evaluate(time, &state[..oral_exposure::STATE_LEN], &mut oral_rates)
            .map_err(BrainExposureError::Oral)?;
        let brain = self.unbound_brain(state[BRAIN_AMOUNT], state[BRAIN_AUC])?;
        let transfer = self.barrier.net_transfer(
            || self.oral.scaled_unbound_plasma(state[1]),
            || {
                scaled_concentration(
                    state[BRAIN_AMOUNT],
                    *self.brain_unbound_fraction.as_base(),
                    *self.brain_volume.as_base(),
                )
            },
        );
        if !transfer.is_finite() {
            return Err(BrainExposureError::BarrierFlux);
        }
        let [depot, plasma, eliminated, plasma_auc] = oral_rates;
        let plasma = plasma - transfer;
        if !plasma.is_finite() {
            return Err(BrainExposureError::PlasmaRate);
        }
        *derivative = [depot, plasma, eliminated, plasma_auc, transfer, brain];
        Ok(())
    }
}
