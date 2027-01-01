use aegis::models::{Architecture, Component, LifetimeModel, System};
use aegis::monte_carlo::simulate_mission;

fn system() -> System {
    System {
        name: "single".to_string(),
        architecture: Architecture::Series,
        components: vec![Component {
            id: "c".to_string(),
            lifetime: LifetimeModel::Exponential {
                failure_rate_per_hour: 1e-3,
            },
            repair_rate_per_hour: None,
        }],
    }
}

#[test]
fn fixed_seed_is_reproducible() {
    let first = simulate_mission(&system(), 1000.0, 20_000, 7).unwrap();
    let second = simulate_mission(&system(), 1000.0, 20_000, 7).unwrap();
    assert_eq!(first, second);
}

#[test]
fn monte_carlo_agrees_with_analytic_within_sampling_tolerance() {
    let system = system();
    let analytic = system.reliability(1000.0).unwrap();
    let result = simulate_mission(&system, 1000.0, 100_000, 123).unwrap();
    assert!((result.probability - analytic).abs() < 0.01);
    assert!(result.ci95_lower <= result.probability);
    assert!(result.probability <= result.ci95_upper);
}

// Every architecture and both distributions, within five standard errors.
#[test]
fn monte_carlo_agrees_with_every_architecture() {
    let components: Vec<Component> = [(0.8, 900.0), (1.5, 1500.0), (3.0, 1100.0)]
        .iter()
        .enumerate()
        .map(|(index, &(shape, scale_hours))| Component {
            id: format!("w{index}"),
            lifetime: LifetimeModel::Weibull { shape, scale_hours },
            repair_rate_per_hour: None,
        })
        .chain(system().components)
        .collect();
    for architecture in [
        Architecture::Series,
        Architecture::Parallel,
        Architecture::KOutOfN {
            minimum_operational: 2,
        },
        Architecture::KOutOfN {
            minimum_operational: 3,
        },
    ] {
        let system = System {
            name: "mixed".to_string(),
            architecture,
            components: components.clone(),
        };
        let analytic = system.reliability(700.0).unwrap();
        let result = simulate_mission(&system, 700.0, 100_000, 11).unwrap();
        assert!(
            (result.probability - analytic).abs() < 5.0 * result.standard_error,
            "{:?}: {} against {analytic}",
            system.architecture,
            result.probability
        );
    }
}
