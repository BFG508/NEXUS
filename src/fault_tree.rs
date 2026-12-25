use crate::error::AegisError;
use std::collections::HashSet;

#[derive(Debug, Clone, PartialEq)]
pub enum FaultTreeNode {
    BasicEvent { id: String, probability: f64 },
    And(Vec<FaultTreeNode>),
    Or(Vec<FaultTreeNode>),
}

impl FaultTreeNode {
    pub fn evaluate(&self) -> Result<f64, AegisError> {
        self.evaluate_unique(&mut HashSet::new())
    }

    fn evaluate_unique<'a>(&'a self, events: &mut HashSet<&'a str>) -> Result<f64, AegisError> {
        match self {
            Self::BasicEvent { id, probability } => {
                if id.trim().is_empty() {
                    return Err(AegisError::InvalidInput(
                        "fault-tree event id cannot be empty".to_string(),
                    ));
                }
                validate_probability(*probability)?;
                if !events.insert(id.as_str()) {
                    return Err(AegisError::InvalidInput(format!(
                        "repeated fault-tree event {id:?} violates the independent-event model"
                    )));
                }
                Ok(*probability)
            }
            Self::And(children) => {
                if children.is_empty() {
                    return Err(AegisError::InvalidInput(
                        "AND gate must have at least one child".to_string(),
                    ));
                }
                let mut result = 1.0;
                for child in children {
                    result *= child.evaluate_unique(events)?;
                }
                Ok(result)
            }
            Self::Or(children) => {
                if children.is_empty() {
                    return Err(AegisError::InvalidInput(
                        "OR gate must have at least one child".to_string(),
                    ));
                }
                // log1p and expm1 keep probabilities below the machine epsilon.
                let mut log_complement = 0.0;
                for child in children {
                    log_complement += (-child.evaluate_unique(events)?).ln_1p();
                }
                Ok(-log_complement.exp_m1())
            }
        }
    }
}

fn validate_probability(probability: f64) -> Result<(), AegisError> {
    if !probability.is_finite() || !(0.0..=1.0).contains(&probability) {
        return Err(AegisError::InvalidInput(
            "fault-tree probabilities must be finite and in [0, 1]".to_string(),
        ));
    }
    Ok(())
}
