# Protocol watch

Protolens is only useful if the rule pack tracks what changes on the network.
This document describes the review process, not a promise of real-time
monitoring.

## Sources to watch

- **Stellar protocol CAPs** — <https://github.com/stellar/stellar-protocol>
  (the `core/` directory contains the CAP text).
- **SDF upgrade guides** — the protocol upgrade pages under
  <https://developers.stellar.org>.
- **SDK release notes** — the release feeds for the Rust, JavaScript, Go,
  Python, iOS, and Android SDKs, plus the XDR definitions they consume.

A rule is not promoted from `draft` until someone other than its author has
opened the cited source and confirmed the threshold or pattern.

## Review checklist for a protocol activation

1. Read the final CAP text and the SDF upgrade guide, not only the summary.
2. List behavior changes that can break existing code: new ledger entries,
   changed encodings, changed time or ordering guarantees, new authorization
   forms, and removed or deprecated types.
3. For each change, decide whether it is detectable from text or manifests.
   If not, record it under "not detectable yet" in `ROADMAP.md`.
4. Extract exact SDK and XDR minimum versions from release notes. Do not infer
   them from the rule id or the protocol number.
5. Add or update the rule, its hazard/fixed fixtures, and the test that fails
   without the detector.
6. Bump `rules/VERSION`.
7. Run the full test suite and update the maturity of any rule that an
   independent reviewer verified.

## Current gaps

- No automated watcher. Review is manual.
- PL-P30-001 covers Cargo, npm, and Go manifests. Python and mobile SDK
  thresholds are not checked.
- The three rules are `draft`. Their sources were checked on 2026-12-07
  (Protocol 30 software-version table, the Bell upgrade guide, CAP-0071-02, and
  CAP-0088), but no outside reviewer has verified them.
- There is no Wasm inspection yet, so protocol changes visible only in compiled
  contracts are out of scope for v0.1.