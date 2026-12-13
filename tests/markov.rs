use aegis::markov::Ctmc;

#[test]
fn two_state_steady_state_matches_availability() {
    let lambda = 1e-4;
    let mu = 1e-2;
    let model = Ctmc::new(vec![vec![-lambda, lambda], vec![mu, -mu]]).unwrap();
    let steady = model.steady_state(1e-12, 200_000).unwrap();
    let expected = mu / (lambda + mu);
    assert!((steady[0] - expected).abs() < 1e-9);
    assert!((steady.iter().sum::<f64>() - 1.0).abs() < 1e-12);
}

#[test]
fn transient_distribution_is_normalized() {
    let model = Ctmc::new(vec![vec![-0.1, 0.1], vec![0.2, -0.2]]).unwrap();
    let transient = model.transient(&[1.0, 0.0], 5.0, 1e-12, 1000).unwrap();
    assert!((transient.iter().sum::<f64>() - 1.0).abs() < 1e-12);
    assert!(transient.iter().all(|p| (0.0..=1.0).contains(p)));
}

#[test]
fn malformed_generator_is_rejected() {
    assert!(Ctmc::new(vec![vec![-0.1, 0.2], vec![0.1, -0.1]]).is_err());
}

// Birth-death chain with rates 1e-9 and 1e3: the old iteration stopped at 1/3 each.
#[test]
fn stiff_steady_state_matches_closed_form() {
    let (slow, fast) = (1.0e-9, 1.0e3);
    let model = Ctmc::new(vec![
        vec![-slow, slow, 0.0],
        vec![3.0 * slow, -3.0 * slow - fast, fast],
        vec![0.0, fast, -fast],
    ])
    .unwrap();
    let steady = model.steady_state(1e-10, 200_000).unwrap();
    for (value, expected) in steady.iter().zip([0.6, 0.2, 0.2]) {
        assert!((value - expected).abs() < 1e-14, "{steady:?}");
    }
}

#[test]
fn steady_state_ignores_transient_states_and_rejects_ambiguity() {
    let absorbing = Ctmc::new(vec![vec![-1.0, 1.0], vec![0.0, 0.0]]).unwrap();
    assert_eq!(absorbing.steady_state(1e-10, 100).unwrap(), vec![0.0, 1.0]);

    let split = Ctmc::new(vec![vec![-2.0, 1.0, 1.0], vec![0.0; 3], vec![0.0; 3]]).unwrap();
    assert!(split.steady_state(1e-10, 100).is_err());
}

// exp(-qt) is zero for these times, and the old series never converged.
#[test]
fn long_transients_match_closed_form() {
    let (fail, repair) = (1.0, 0.25);
    let model = Ctmc::new(vec![vec![-fail, fail], vec![repair, -repair]]).unwrap();
    for time in [0.5_f64, 800.0, 5_000.0] {
        let up =
            repair / (fail + repair) + fail / (fail + repair) * (-(fail + repair) * time).exp();
        let transient = model
            .transient(&[1.0, 0.0], time, 1e-12, 1_000_000)
            .unwrap();
        assert!((transient[0] - up).abs() < 1e-11, "t={time}: {transient:?}");
    }
    assert!(model.transient(&[1.0, 0.0], 5_000.0, 1e-12, 100).is_err());
}
