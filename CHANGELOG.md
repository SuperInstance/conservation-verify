# Changelog

## 0.2.0

Checks no longer pass when there was nothing to check. These change behaviour.

- `RoleBalance` now fails on an unbalanced split. It took the mean of the three role fractions, which is always 1/3. `observed` is now the fraction farthest from 1/3, and `expected` is 1/3 rather than 0.333.
- A scale with no interactions fails both role balance checks. It was skipped.
- With no results, all baseline laws and cross-scale invariants fail.
- `VerificationSummary::all_passed` is false and `pass_rate` is 0.0 when no test ran. The report says so.
- `ScaleSweep` used 0.01 whatever `with_tolerance` said. It now uses the configured value, and has its own `with_tolerance`.
- `all_scales_conserved` is false for no results. `worst_scale` picks a NaN scale.
- A NaN avoidance ratio is out of bounds.
