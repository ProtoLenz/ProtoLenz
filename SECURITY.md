# Security policy

Protolens is pre-1.0 software. Only the `main` branch is supported.

## Reporting a vulnerability

Report security issues privately through GitHub Security Advisories:

<https://github.com/ProtoLenz/ProtoLenz/security/advisories/new>

Do not open a public issue for a suspected vulnerability. Include the affected
component (core engine, CLI, rule pack, or Readiness Registry contract), a
reproduction, and the impact you believe is possible.

## Scope

- **Core engine and CLI** — local, read-only inspection of a repository. It does
  not execute the code it scans and makes no network requests.
- **Rule pack** — a rule that misses its documented hazard, or that reports a
  false exposure on the fixed fixture, is a correctness bug. Report it with the
  rule id and the smallest input that reproduces it.
- **Readiness Registry contract** — authorization, threshold, duplicate
  attestation, conflicting digest, admin handover, and TTL behavior.

## Expectations

- First response within 48 hours.
- Fixes are developed on a private branch and disclosed after a release.
- Testnet deployments and testnet-only identities are not secrets. Never send
  mainnet keys, seed phrases, or keystore files.

## Out of scope

- Findings produced by the rule pack against a real repository. Those are
  readiness exposures for that repository's maintainers, not vulnerabilities in
  Protolens.
- Reports that depend on modifying a scanned repository while it is being
  scanned.
