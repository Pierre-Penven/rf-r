# 0005. IEEE-754 special values instead of Result

Date: 2026-12-07
Status: Accepted

## Context

Many inputs to RF formulas are outside their domain: a zero bandwidth, a negative distance, a missing
contribution in a C/N sum. The library must report these without slowing down the scalar fast path
(see [ADR 0001](0001-plain-f64-unit-suffixed-api.md)) and stay usable in batch loops over slices.

A review on 2026-12-07 found that the rules were not applied the same way everywhere:
`log_sum(+inf, +inf)` and `combine_cn2_db(-inf, -inf)` returned `NaN` while their slice versions returned
`±inf`, and `pfd_in_bandwidth_dbw_m2` silently ignored a `NaN` or negative bandwidth because `f64::min`
returns the operand that is not `NaN`.

## Options considered

1. **`Result<f64, Error>`** from every function: explicit, but adds a branch and an error path to every
   call, blocks auto-vectorisation, and forces `?` or `unwrap` through all numeric code.
2. **Validated input types** (`Hertz::new(x)?`): moves the check to the boundary, but needs the newtype
   layer that ADR 0001 rejected.
3. **IEEE-754 special values**, with one documented contract for all functions.

## Decision

Option 3, with this contract:

| Rule | Example |
|---|---|
| A `NaN` input always gives `NaN`. No function may swallow a `NaN`. | `pfd_in_bandwidth_dbw_m2(-110.0, 36e6, NaN)` is `NaN` |
| A zero linear input converted to dB gives `-inf`. | `to_db(0.0)`, `fspl_db(0.0, f)` |
| A negative linear input converted to dB gives `NaN`. | `to_db(-1.0)`, `cn_db(cn0, -1.0)` |
| In power sums, `-inf` dB (no power) is the neutral element and `+inf` absorbs any other value. | `log_sum(x, -inf) == x`, `log_sum(+inf, +inf) == +inf` |
| In C/N combinations, `+inf` (no impairment) is the neutral element and `-inf` (no carrier) absorbs any other value. | `combine_cn2_db(x, +inf) == x`, `combine_cn2_db(-inf, -inf) == -inf` |
| Two-value and slice versions agree on every input. | `combine_cn2_db(a, b) == combine_cn_db(&[a, b])` |
| Functions never panic on values. Only batch functions panic, on mismatched slice lengths (`# Panics`). | `fspl_db_batch` |

C/N combinations are implemented as the inverse power sum `-log_sum(-a, -b)` and `-log_sum_all(-x)`, so
both families share one implementation and cannot drift apart.
Where a formula subtracts nearly equal quantities (`10^(x/10) - 1`, `10·log10(1 + x)`), it uses
`exp_m1`/`ln_1p` so the result keeps full precision near 0 dB.

## Consequences

- No error branches in the fast path, and batch loops stay simple.
- Callers must check results with `is_nan()`/`is_finite()` where bad input is possible. The README and
  each function's docs state which inputs give `NaN` or `±inf`.
- Every rule above has a unit test, and property tests check that the two-value and slice versions agree.
- A validated layer that returns `Result` can still be added on top later, behind its own error enum.
