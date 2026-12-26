# Changelog

## 0.2.0

- A rule keeps firing as a value gets worse: severity outside the range is now 1 to 2, above anything inside it. Thresholds behave differently outside the range.
- `balance_with_floor` never allocates more than the pool.
- `ResourcePool::utilization` is the mean of per-resource fractions instead of a sum of unlike units.
- `HomeostaticAgent` has a new field, `last_outputs`.
- NaN input no longer poisons a controller; `update_gauge` rejects it.
- `max_history = 0`, reversed PID limits and agents pushed directly into an `Ecology` no longer panic.
