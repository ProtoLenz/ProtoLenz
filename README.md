# Protolens for Stellar

Protocol-upgrade readiness for Stellar and Soroban.

Protolens is an open-source toolkit that checks a repository against a rule pack
of protocol-upgrade hazards, records the result as a canonical, digestible JSON
report, and lets independent attesters publish that report's digest to a Soroban
Readiness Registry contract.

Findings are **readiness exposures**, not vulnerabilities. A clean report means
the shipped rules did not find a known pattern in the scanned tree; it is not a
proof that the repository is ready for an upgrade.

## Status

> **v0.1 is implemented and deployed on testnet.** Checkboxes are updated only
> when the corresponding code, tests, and run exist in this repository. The
> three shipped rules are `draft` until an outside reviewer verifies them.

- [x] Rule schema, loader, validation, canonical report, SHA-256 digest
- [x] Three text-based rules with primary-source citations, fixture pairs, and
      failing-first tests
- [x] `protolens check` and `protolens digest`
- [x] Readiness Registry contract with the full test list
- [x] Testnet deployment and two attestations of a real report digest
- [x] First real report against a public Stellar repository
- [x] Governance and architecture documentation

See [ROADMAP.md](ROADMAP.md) for the v0.1 scope and what comes next.

## What v0.1 does

1. Load a versioned YAML rule pack. Each rule cites a primary source and carries
   a severity, a confidence, and a maturity.
2. Scan a repository without executing it. Manifest checks read
   `package.json`, `Cargo.toml`, `Cargo.lock`, and `go.mod`; text checks scan
   source files line by line.
3. Produce a deterministic report. Findings are sorted, duplicates are removed,
   and the report digest is SHA-256 over the canonical JSON with the digest
   field omitted.
4. Let registered attesters publish that digest to a Soroban registry. A digest
   finalizes only when a threshold of distinct attesters agree; conflicting
   digests are recorded and a finalized report is never overwritten.

## Quickstart

These commands are covered by the workspace test suite. The three shipped
rules are `draft`: the Protocol 30 thresholds and CAP text were checked against
their primary sources on 2026-12-07, but an outside reviewer has not yet
verified them.

```sh
# Build the workspace and run the tests
cargo build --workspace
cargo test --workspace

# Check a repository against the rule pack
cargo run -p protolens-stellar-cli -- check --path . --format text

# Emit JSON, then recompute its digest
cargo run -p protolens-stellar-cli -- check --path . --format json > report.json
cargo run -p protolens-stellar-cli -- digest report.json

# Record provenance for a real repository
cargo run -p protolens-stellar-cli -- check --path . --format json \
  --repo-url https://github.com/example/repo \
  --commit <commit-sha> --generated-at 2026-12-07 > report.json
```

`check` exits `0` when there are no findings, `1` when there are findings, and
`2` on an error. The rule pack defaults to the `rules/` directory next to the
working directory; pass `--rules <dir>` to use another pack.

## Rule pack

Rules live in `rules/` as YAML. The schema is documented in
[rules/SCHEMA.md](rules/SCHEMA.md). A rule is only accepted with:

- a primary-source reference;
- a hazard/fixed fixture pair under `fixtures/<rule-id>/`;
- a test that fails without the detector.

### Maturity

| Maturity | Meaning |
| --- | --- |
| `draft` | One author wrote the rule. The detector, fixtures, and source have not been independently verified. |
| `reviewed` | Someone other than the author verified the rule against its primary source. |
| `stable` | The rule has also run on a real corpus with an acceptable false-positive rate. |

Rules authored by the current maintainer stay `draft` until an outside reviewer
verifies them.

## Readiness Registry

The Soroban contract in `contracts/readiness-registry` stores a digest per
`(protocol, epoch)` pair. Its interface and tests are described in
[docs/architecture.md](docs/architecture.md). Testnet deployment details,
including transaction hashes and the attested report digest, are in
[docs/TESTNET.md](docs/TESTNET.md).

## Contributing

- First response to an issue or pull request: targeted within **48 hours**.
- A good first contribution is **verify a draft rule**: open the cited primary
  source and confirm the threshold or pattern.
- Work is organized in Drips Wave waves. Issues scoped for a wave describe the
  deliverable and the acceptance test.
- Read [CONTRIBUTING.md](CONTRIBUTING.md) for the full workflow, the complexity
  table, and the AI-assistance policy.

## Security

See [SECURITY.md](SECURITY.md). Do not open a public issue for a suspected
vulnerability; use the private advisory link.

## License

Apache-2.0. See [LICENSE](LICENSE).
