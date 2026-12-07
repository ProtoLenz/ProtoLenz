# Architecture

Protolens has four parts: a rule pack, a local engine, a CLI, and a Soroban
registry contract. The engine and CLI never execute the repository being
scanned and never make network requests.

## Components

```text
rules/                      YAML rule pack + VERSION
  └── PL-*.yaml
crates/core/                protolens-stellar-core
  ├── rule.rs               schema, validation, loader
  ├── engine.rs             file walking and detectors
  ├── report.rs             canonical report and SHA-256 digest
  └── error.rs
crates/cli/                 protolens-stellar-cli (binary: protolens)
fixtures/<rule-id>/         hazard and fixed fixture pairs
contracts/readiness-registry/
                            Soroban attestation registry
data/                       real reports with source metadata
```

## Check flow

1. The loader reads `rules/VERSION` and every `*.yaml` / `*.yml` file in the
   rule directory. It validates each rule, rejects duplicate ids, and sorts by
   id.
2. The engine walks the target tree. It skips symlinks, `.git`, `target`,
   `node_modules`, and `vendor`, plus any per-rule excluded directory. Files
   over 2 MiB and non-UTF-8 files are skipped.
3. Each rule runs its detector:
   - `manifest_version` parses `package.json`, `Cargo.toml`, `Cargo.lock`, or
     `go.mod` and compares the declared lower bound with the rule minimum.
   - `regex` scans matching text files line by line.
4. Findings carry the rule id, severity, confidence, maturity, relative path,
   line, message, evidence, remediation, and references.
5. The report sorts findings by path, line, rule id, and message, removes exact
   duplicates, and computes the summary.
6. The digest is SHA-256 over the canonical compact JSON with the `digest`
   field omitted. `protolens digest` recomputes it from a saved report.

## Determinism

- Findings are sorted before serialization.
- The report contains no wall-clock timestamp unless `--generated-at` is
  supplied; the caller controls the date.
- `--repo-url` and `--commit` add a `source` object. Both flags are required
  together.
- `target.path` is the path the caller supplied, so a report produced with
  `--path .` is machine-independent.
- The rule pack version is copied into the report.
- The canonical serialization uses the struct field order and omits `digest`.

Two runs over the same tree with the same rule pack and the same `--path`
argument produce the same bytes and digest. Adding source or date metadata
changes the digest, as it changes the report content.

## CLI contract

```text
protolens check --path <dir> [--format text|json] [--rules <dir>] \
  [--repo-url <url> --commit <sha>] [--generated-at <date>]
protolens digest <report.json>
```

Exit codes for `check`:

| Code | Meaning |
| --- | --- |
| 0 | No findings. |
| 1 | One or more findings (readiness exposures). |
| 2 | Error: bad path, invalid rule pack, unreadable input, or bad report. |

Findings are readiness exposures, not vulnerabilities.

## Readiness Registry

The contract stores a 32-byte digest for each `(protocol, epoch)` pair.

- The constructor sets an admin, a threshold, and an initial attester set.
- `attest` requires the attester's authorization and registration. An attester
  can attest once per `(protocol, epoch)`.
- Each submitted digest has its own count. When a digest reaches the threshold
  it finalizes. The report records the finalized digest, its stats, and the
  conflicting digests that were also submitted.
- A finalized report is never overwritten. Later conflicting attestations are
  recorded as conflicts.
- `get_report` returns the record for a `(protocol, epoch)` pair; `latest`
  returns the most recently finalized report for a protocol.
- Admin operations are `add_attester`, `remove_attester`, `set_threshold`, and
  a two-step `propose_admin` / `accept_admin` handover. The threshold is always
  between 1 and the attester count.
- Every persistent write extends the entry's TTL.

## Trust boundaries

| Boundary | Assumption |
| --- | --- |
| Scanned repository | Untrusted input. It is read as text and never executed. |
| Rule pack | Trusted by the engine. A malicious rule can only produce false findings; it cannot escape the target tree because manifest paths are validated and regexes are compiled by the `regex` crate. |
| Report digest | Anyone can recompute it from the report. It is not a signature. |
| Attesters | The registry trusts registered addresses to attest honestly. The threshold makes collusion harder, not impossible. |
| Admin | Trusted for attester membership and threshold changes. Handover is two-step. |

## Known limitations

- The v0.1 detectors are manifest lower-bound checks and text heuristics. They
  miss aliases, generated bindings,
  macro expansions, and dynamic construction.
- Manifest checks use the declared lower bound. A range that permits an old
  version is flagged even if the lockfile currently resolves newer.
- Unpinned dependencies (`*`, `latest`, git URLs) are skipped; the rules target
  versions that are pinned too low.
- There is no Wasm inspection in v0.1.
