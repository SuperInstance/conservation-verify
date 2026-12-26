use conservation_verify::*;

fn scale(counts: [u64; 3], ratio: f64, avoidance: f64) -> ScaleResult {
    let mut metrics = SimulationMetrics::new(100);
    metrics.role_interaction_counts = counts;
    metrics.conservation_ratio = ratio;
    metrics.avoidance_ratio = avoidance;
    let conservation_holds = metrics.conservation_holds(0.01);
    ScaleResult {
        population_size: 100,
        metrics,
        conservation_holds,
        elapsed_us: 0,
    }
}

#[test]
fn one_role_doing_everything_is_not_balanced() {
    let r = RegressionTest::new(0.01)
        .check_law(BaselineLaw::RoleBalance, &[scale([100, 0, 0], 1.0, 0.5)]);
    assert!(!r.passed, "{r:?}");
}

#[test]
fn a_scale_with_no_interactions_fails_role_checks() {
    let results = [scale([1, 1, 1], 1.0, 0.5), scale([0, 0, 0], 1.0, 0.5)];
    let r = RegressionTest::new(0.01).check_law(BaselineLaw::RoleBalance, &results);
    assert!(!r.passed, "{r:?}");
    let checks = InvariantChecker::new(0.01).check_all(&results);
    assert_eq!(
        checks
            .iter()
            .filter(|c| c.name.starts_with("role_balance"))
            .count(),
        2
    );
    assert!(checks
        .iter()
        .any(|c| c.name.starts_with("role_balance") && !c.passed));
}

#[test]
fn no_results_pass_nothing() {
    assert!(RegressionTest::new(0.01)
        .check(&[])
        .iter()
        .all(|r| !r.passed));
    assert!(InvariantChecker::new(0.01)
        .check_all(&[])
        .iter()
        .all(|r| !r.passed));
    assert!(!ScaleSweep::all_scales_conserved(&[], 0.01));
}

#[test]
fn nan_avoidance_is_out_of_bounds() {
    let r = RegressionTest::new(0.01).check_law(
        BaselineLaw::MetricBounds,
        &[scale([1, 1, 1], 1.0, f64::NAN)],
    );
    assert!(!r.passed, "{r:?}");
}

#[test]
fn a_nan_scale_is_the_worst_scale() {
    let results = [scale([1, 1, 1], f64::NAN, 0.5), scale([1, 1, 1], 1.5, 0.5)];
    let worst = ScaleSweep::worst_scale(&results).unwrap();
    assert!(worst.metrics.conservation_ratio.is_nan());
}

#[test]
fn zero_tests_is_not_a_pass() {
    let s = VerificationSummary::new();
    assert!(!s.all_passed());
    assert_eq!(s.pass_rate(), 0.0);
    assert!(!StatisticalReport::new(&s)
        .format()
        .contains("ALL TESTS PASSED"));
}

#[test]
fn the_sweep_uses_the_configured_tolerance() {
    let sim = DeterministicSimulation::new(0.1, 0.0);
    let summary = ConservationTest::new(&sim)
        .with_scales(vec![10, 100])
        .with_tolerance(0.5)
        .run();
    assert!(summary.scale_results.iter().all(|s| s.conservation_holds));
}
