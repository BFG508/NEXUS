use aegis::metrics::{component_mttf_hours, component_steady_state_availability};
use aegis::models::{Component, LifetimeModel};

fn component(lifetime: LifetimeModel, repair_rate_per_hour: Option<f64>) -> Component {
    Component {
        id: "unit".to_string(),
        lifetime,
        repair_rate_per_hour,
    }
}

#[test]
fn metrics_match_their_closed_forms() {
    let exponential = LifetimeModel::Exponential {
        failure_rate_per_hour: 2.0e-4,
    };
    let repaired = component(exponential.clone(), Some(0.05));
    assert!((component_mttf_hours(&repaired).unwrap() - 5000.0).abs() < 1e-9);
    let availability = component_steady_state_availability(&repaired).unwrap();
    assert!((availability.unwrap() - 0.05 / 0.0502).abs() < 1e-15);
    let alone = component(exponential, None);
    assert_eq!(component_steady_state_availability(&alone).unwrap(), None);

    // With shape 2 the mean is scale * sqrt(pi) / 2.
    let weibull = component(
        LifetimeModel::Weibull {
            shape: 2.0,
            scale_hours: 1000.0,
        },
        Some(0.05),
    );
    let mean = 500.0 * std::f64::consts::PI.sqrt();
    assert!((component_mttf_hours(&weibull).unwrap() - mean).abs() < 1e-9 * mean);
    assert_eq!(component_steady_state_availability(&weibull).unwrap(), None);
}

#[test]
fn metrics_reject_invalid_components() {
    let invalid = component(
        LifetimeModel::Exponential {
            failure_rate_per_hour: -1.0e-4,
        },
        Some(0.05),
    );
    assert!(component_mttf_hours(&invalid).is_err());
    assert!(component_steady_state_availability(&invalid).is_err());
}
