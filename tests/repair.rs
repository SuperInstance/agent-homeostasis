use agent_homeostasis::*;

#[test]
fn severity_never_drops_as_an_error_rate_climbs() {
    let rule = ActionRule::new("error_rate", Action::EscalateToHuman, 0.5, true);
    let mut fired = false;
    for i in 1..=1000 {
        let g = Gauge::error_rate(i as f64 / 1000.0);
        let now = rule.should_fire(g.satisfaction(), g.value, g.setpoint.ideal);
        assert!(!fired || now.is_some(), "stopped firing at {}", g.value);
        fired |= now.is_some();
    }
    assert!(fired);
}

#[test]
fn floor_never_allocates_more_than_the_pool() {
    for floor in [-1.0, 0.0, 0.3, 1.0, 1.5, 9.0, f64::NAN] {
        for agents in 1..5 {
            let mut e = Ecology::new(ResourcePool::new(10.0, 20.0, 30.0, 40.0));
            for i in 0..agents {
                e.add_agent(HomeostaticAgent::default_agent(i.to_string()));
            }
            let a = e.balance_with_floor(floor);
            let gpu: f64 = a.iter().map(|a| a.gpu_compute).sum();
            assert!((0.0..=10.0 + 1e-9).contains(&gpu), "{floor} {gpu}");
            assert!(a.iter().all(|a| a.gpu_compute >= 0.0));
        }
    }
}

#[test]
fn utilization_does_not_add_unlike_units() {
    let mut pool = ResourcePool::new(1.0, 1.0, 1.0, 1_000_000.0);
    pool.allocated_gpu = 1.0;
    assert!((pool.utilization() - 0.25).abs() < 1e-12);
}

#[test]
fn bad_input_does_not_panic_or_stick() {
    let mut g = Gauge::new("g", 1.0, Setpoint::new(0.0, 1.0, 0.5));
    g.max_history = 0;
    g.update(0.2);
    let mut pid = PIDController::new(1.0, 1.0, 1.0)
        .with_integral_limit(-1.0)
        .with_output_limits(1.0, -1.0);
    pid.compute(f64::NAN);
    assert!(pid.compute(0.1).output.is_finite());
    let mut a = HomeostaticAgent::default_agent("a");
    assert!(a.update_gauge("accuracy", f64::NAN).is_err());
    let mut e = Ecology::new(ResourcePool::new(1.0, 1.0, 1.0, 1.0));
    e.agents.push(a); // pushed without add_agent
    assert_eq!(e.balance_resources().len(), 1);
}

#[test]
fn cycle_reports_what_the_controllers_said() {
    let mut a = HomeostaticAgent::default_agent("a");
    a.cycle(&std::collections::HashMap::from([(
        "latency_ms".to_string(),
        900.0,
    )]));
    assert_eq!(a.last_outputs["latency_ms"], 1.0);
}
