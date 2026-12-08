mod validation;

use eunomia::RealField;
use horae::{system::ExplicitSystem, time::Instant};

use crate::validation::finite_nonnegative;

use self::validation::first_invalid;

use super::{BalanceError, CompartmentSystem, flow::concentration_rates};

impl<T: RealField, R: ExplicitSystem<T>> ExplicitSystem<T> for CompartmentSystem<'_, T, R> {
    type Error = BalanceError<R::Error>;

    /// Populate the caller's concentration derivative in mol/(m³·s).
    ///
    /// Shape and concentration errors leave the derivative untouched.
    /// Errors during calculation may leave a partial derivative. The
    /// operation allocates no storage and borrows all provider inputs.
    #[inline]
    fn evaluate(
        &self,
        time: Instant<T>,
        state: &[T],
        derivative: &mut [T],
    ) -> Result<(), Self::Error> {
        let expected = self.state_len();
        if state.len() != expected || derivative.len() != expected {
            return Err(BalanceError::Shape {
                expected,
                state: state.len(),
                derivative: derivative.len(),
            });
        }
        if let Some(index) = first_invalid(state, finite_nonnegative) {
            return Err(BalanceError::Concentration { index });
        }

        let blocks = state
            .chunks_exact(self.species)
            .zip(derivative.chunks_exact_mut(self.species));
        for (index, (compartment, (input, output))) in
            self.compartments.iter().zip(blocks).enumerate()
        {
            if let Some(reactions) = compartment.reactions {
                reactions.evaluate(time, input, output).map_err(|error| {
                    BalanceError::Reaction {
                        compartment: index,
                        error,
                    }
                })?;
            } else {
                output.fill(T::ZERO);
            }
        }

        for (index, transfer) in self.transfers.iter().enumerate() {
            let source = transfer.source.get();
            let source_index = source * self.species + transfer.species;
            let concentration = state[source_index];
            let clearance = transfer.clearance.into_base();
            if clearance == T::ZERO || concentration == T::ZERO {
                continue;
            }
            let source_volume = self.compartments[source].volume.into_base();
            let destination = transfer.destination.map(|compartment| {
                let index = compartment.get();
                (
                    index * self.species + transfer.species,
                    self.compartments[index].volume.into_base(),
                )
            });
            let (loss, gain) =
                concentration_rates(clearance, concentration, source_volume, destination)
                    .ok_or(BalanceError::Scaling { transfer: index })?;

            // In exact arithmetic each internal flux contributes -F and +F
            // after multiplying each rate by its corresponding volume.
            derivative[source_index] -= loss;
            if let Some((destination, gain)) = gain {
                derivative[destination] += gain;
            }
        }

        if let Some(index) = first_invalid(derivative, |value| value.is_finite()) {
            return Err(BalanceError::Derivative { index });
        }
        Ok(())
    }
}
