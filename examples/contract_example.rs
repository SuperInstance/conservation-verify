// Compile-verified copy of the CONTRACT.md example.
fn main() {
    use conservation_verify::{ConservationTest, DeterministicSimulation};
    let sim = DeterministicSimulation::new(0.0, 0.001);
    let summary = ConservationTest::new(&sim).with_scales(vec![10, 100])
        .with_steps(1_000).with_tolerance(0.01).run_and_report();
    assert!(summary.all_passed());
}
