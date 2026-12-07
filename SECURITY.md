# Security policy

## Supported versions

`rf-r` is not released yet. Only the `main` branch is supported, and fixes land there.

## Reporting a vulnerability

Please do not open a public issue for a security problem.
Report it privately through GitHub: **Security → Report a vulnerability** on
<https://github.com/Pierre-Penven/rf-r/security/advisories/new>.

Include what you found, how to reproduce it, and the impact you expect. You should get a first answer
within 7 days. Once a fix is ready, it is released with a GitHub security advisory that credits you,
unless you prefer to stay anonymous.

## Scope

`rf-r` is a pure-computation library: no I/O, no parsing, no network, no `unsafe` code, and no runtime
dependencies. The most likely security-relevant problems are:

- a result that is silently wrong for some input (for example a `NaN` input that does not give `NaN`),
  when the result feeds a safety or regulatory decision such as a flux-density limit check;
- a vulnerable or compromised dev dependency or CI action.

## How the project protects itself

- `unsafe_code = "forbid"`; clippy pedantic with `unwrap_used` and `expect_used` denied in library code.
- `cargo audit` on every push, on every pull request and weekly; Dependabot for Cargo and GitHub Actions.
- `cargo deny` policy (`deny.toml`): permissive licences only and crates.io as the only source, dev dependencies included.
- gitleaks secret scan in CI; actions pinned to commit SHAs; read-only workflow token, not persisted in checkouts.
- 100 % line coverage, property tests, and the IEEE-754 special-value contract of
  [ADR 0005](docs/adr/0005-ieee-754-special-values-instead-of-result.md).
