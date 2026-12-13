use crate::error::AegisError;

/// Expected jumps in one uniformization segment.
const MAX_SEGMENT_JUMPS: f64 = 100.0;

#[derive(Debug, Clone, PartialEq)]
pub struct Ctmc {
    generator: Vec<Vec<f64>>,
}

impl Ctmc {
    pub fn new(generator: Vec<Vec<f64>>) -> Result<Self, AegisError> {
        validate_generator(&generator)?;
        Ok(Self { generator })
    }

    pub fn state_count(&self) -> usize {
        self.generator.len()
    }

    pub fn transient(
        &self,
        initial: &[f64],
        time: f64,
        tolerance: f64,
        max_terms: usize,
    ) -> Result<Vec<f64>, AegisError> {
        validate_distribution(initial, self.state_count())?;
        if !time.is_finite() || time < 0.0 {
            return Err(AegisError::InvalidInput(
                "Markov time must be finite and non-negative".to_string(),
            ));
        }
        if !tolerance.is_finite() || tolerance <= 0.0 || tolerance >= 1.0 {
            return Err(AegisError::InvalidInput(
                "Markov tolerance must be in (0, 1)".to_string(),
            ));
        }
        if max_terms == 0 {
            return Err(AegisError::InvalidInput(
                "Markov max_terms must be positive".to_string(),
            ));
        }
        if time == 0.0 {
            return Ok(initial.to_vec());
        }

        let max_exit = self
            .generator
            .iter()
            .enumerate()
            .map(|(i, row)| -row[i])
            .fold(0.0_f64, f64::max);
        if max_exit == 0.0 {
            return Ok(initial.to_vec());
        }
        let q = max_exit * 1.01;
        let p = uniformized_transition(&self.generator, q);
        // exp(-qt) underflows for qt above 745, so long times run in segments.
        let segments = (q * time / MAX_SEGMENT_JUMPS).ceil().max(1.0);
        if !segments.is_finite() || segments > max_terms as f64 {
            return Err(not_converged(max_terms));
        }
        let qt = q * time / segments;
        let segment_tolerance = tolerance / segments;
        let mut state = initial.to_vec();
        let mut terms = 0;
        for _ in 0..segments as usize {
            let mut term_vector = state;
            let mut weight = (-qt).exp();
            let mut result = term_vector.iter().map(|v| v * weight).collect::<Vec<_>>();
            let mut n = 0.0;
            loop {
                // Beyond the mean, the rest of the Poisson series is below a
                // geometric series with this ratio.
                let ratio = qt / (n + 1.0);
                if ratio < 1.0 && weight * ratio / (1.0 - ratio) <= segment_tolerance {
                    break;
                }
                if terms == max_terms {
                    return Err(not_converged(max_terms));
                }
                terms += 1;
                n += 1.0;
                term_vector = multiply_row_vector(&term_vector, &p);
                weight *= qt / n;
                for (target, value) in result.iter_mut().zip(term_vector.iter()) {
                    *target += weight * value;
                }
            }
            normalize(&mut result);
            state = result;
        }
        Ok(state)
    }

    /// Return the stationary distribution.
    ///
    /// The Grassmann-Taksar-Heyman elimination is direct and never subtracts,
    /// so stiff generators keep full precision. `tolerance` and
    /// `max_iterations` belonged to the former iteration. They are still
    /// validated, and the result does not depend on them.
    ///
    /// A generator with more than one closed class has no unique stationary
    /// distribution and is an error.
    pub fn steady_state(
        &self,
        tolerance: f64,
        max_iterations: usize,
    ) -> Result<Vec<f64>, AegisError> {
        if !tolerance.is_finite() || tolerance <= 0.0 || tolerance >= 1.0 {
            return Err(AegisError::InvalidInput(
                "Markov tolerance must be in (0, 1)".to_string(),
            ));
        }
        if max_iterations == 0 {
            return Err(AegisError::InvalidInput(
                "Markov max_iterations must be positive".to_string(),
            ));
        }

        let closed = self.closed_class()?;
        let n = closed.len();
        let mut rates = closed
            .iter()
            .map(|&i| {
                closed
                    .iter()
                    .map(|&j| self.generator[i][j])
                    .collect::<Vec<_>>()
            })
            .collect::<Vec<_>>();
        for last in (1..n).rev() {
            let exit: f64 = rates[last][..last].iter().sum();
            for i in 0..last {
                rates[i][last] /= exit;
                for j in 0..last {
                    if i != j {
                        rates[i][j] += rates[i][last] * rates[last][j];
                    }
                }
            }
        }
        let mut weights = vec![1.0; n];
        for state in 1..n {
            weights[state] = (0..state).map(|i| weights[i] * rates[i][state]).sum();
            // Keep the weights bounded when rates differ by many orders.
            normalize(&mut weights[..=state]);
        }
        let mut distribution = vec![0.0; self.state_count()];
        for (&state, weight) in closed.iter().zip(weights) {
            distribution[state] = weight;
        }
        Ok(distribution)
    }

    /// States of the only closed communicating class.
    fn closed_class(&self) -> Result<Vec<usize>, AegisError> {
        let n = self.state_count();
        let reachable = (0..n)
            .map(|start| self.reachable_from(start))
            .collect::<Vec<_>>();
        let recurrent = (0..n)
            .filter(|&i| (0..n).all(|j| !reachable[i][j] || reachable[j][i]))
            .collect::<Vec<_>>();
        if recurrent
            .iter()
            .any(|&state| !reachable[recurrent[0]][state])
        {
            return Err(AegisError::InvalidInput(
                "Markov generator has several closed classes, so its steady state is not unique"
                    .to_string(),
            ));
        }
        Ok(recurrent)
    }

    fn reachable_from(&self, start: usize) -> Vec<bool> {
        let mut seen = vec![false; self.state_count()];
        seen[start] = true;
        let mut pending = vec![start];
        while let Some(state) = pending.pop() {
            for (next, &rate) in self.generator[state].iter().enumerate() {
                if next != state && rate > 0.0 && !seen[next] {
                    seen[next] = true;
                    pending.push(next);
                }
            }
        }
        seen
    }
}

fn not_converged(max_terms: usize) -> AegisError {
    AegisError::InvalidInput(format!(
        "Markov uniformization did not converge within {max_terms} terms"
    ))
}

fn validate_generator(generator: &[Vec<f64>]) -> Result<(), AegisError> {
    if generator.is_empty() {
        return Err(AegisError::InvalidInput(
            "Markov generator cannot be empty".to_string(),
        ));
    }
    let n = generator.len();
    for (i, row) in generator.iter().enumerate() {
        if row.len() != n {
            return Err(AegisError::InvalidInput(
                "Markov generator must be square".to_string(),
            ));
        }
        let mut sum = 0.0;
        for (j, &value) in row.iter().enumerate() {
            if !value.is_finite() {
                return Err(AegisError::InvalidInput(
                    "Markov generator values must be finite".to_string(),
                ));
            }
            if i != j && value < 0.0 {
                return Err(AegisError::InvalidInput(
                    "Markov off-diagonal rates must be non-negative".to_string(),
                ));
            }
            if i == j && value > 1.0e-14 {
                return Err(AegisError::InvalidInput(
                    "Markov diagonal values must be non-positive".to_string(),
                ));
            }
            sum += value;
        }
        let scale = row.iter().map(|v| v.abs()).sum::<f64>().max(1.0);
        if sum.abs() > 1.0e-10 * scale {
            return Err(AegisError::InvalidInput(format!(
                "Markov generator row {i} does not sum to zero"
            )));
        }
    }
    Ok(())
}

fn validate_distribution(values: &[f64], expected: usize) -> Result<(), AegisError> {
    if values.len() != expected {
        return Err(AegisError::InvalidInput(format!(
            "initial distribution length must be {expected}"
        )));
    }
    let mut sum = 0.0;
    for &value in values {
        if !value.is_finite() || value < 0.0 || value > 1.0 {
            return Err(AegisError::InvalidInput(
                "initial probabilities must be finite and in [0, 1]".to_string(),
            ));
        }
        sum += value;
    }
    if (sum - 1.0).abs() > 1.0e-10 {
        return Err(AegisError::InvalidInput(
            "initial distribution must sum to one".to_string(),
        ));
    }
    Ok(())
}

fn uniformized_transition(generator: &[Vec<f64>], q: f64) -> Vec<Vec<f64>> {
    let n = generator.len();
    let mut p = vec![vec![0.0; n]; n];
    for i in 0..n {
        for j in 0..n {
            p[i][j] = generator[i][j] / q;
            if i == j {
                p[i][j] += 1.0;
            }
        }
    }
    p
}

fn multiply_row_vector(vector: &[f64], matrix: &[Vec<f64>]) -> Vec<f64> {
    let n = vector.len();
    let mut output = vec![0.0; n];
    for i in 0..n {
        for j in 0..n {
            output[j] += vector[i] * matrix[i][j];
        }
    }
    output
}

fn normalize(values: &mut [f64]) {
    let sum: f64 = values.iter().sum();
    if sum > 0.0 {
        for value in values {
            *value /= sum;
        }
    }
}
