use aegis::models::{Architecture, Component, LifetimeModel, System};
use aegis::reliability::{exponential, system, weibull};

#[test]
fn invalid_numeric_inputs_are_rejected() {
    assert!(exponential::reliability(-1.0, 1.0).is_err());
    assert!(exponential::reliability(1.0, -1.0).is_err());
    assert!(weibull::reliability(0.0, 1.0, 1.0).is_err());
    assert!(system::series(&[]).is_err());
    assert!(system::k_out_of_n(&[0.9, 0.8], 0).is_err());
    assert!(system::k_out_of_n(&[0.9, 0.8], 3).is_err());
}

#[test]
fn duplicate_component_ids_are_rejected() {
    let component = Component {
        id: "same".to_string(),
        lifetime: LifetimeModel::Exponential {
            failure_rate_per_hour: 1e-5,
        },
        repair_rate_per_hour: None,
    };
    let system = System {
        name: "bad".to_string(),
        architecture: Architecture::Series,
        components: vec![component.clone(), component],
    };
    assert!(system.validate().is_err());
}

#[test]
fn parallel_keeps_small_probabilities() {
    assert!((system::parallel(&[1e-17, 2e-17]).unwrap() / 3e-17 - 1.0).abs() < 1e-14);
    assert_eq!(system::parallel(&[1.0, 0.3]).unwrap(), 1.0);
}

#[test]
fn infinite_mttf_is_an_error() {
    assert!(weibull::mttf(0.001, 1.0).is_err());
    assert!(exponential::mttf(f64::from_bits(1)).is_err());
}
