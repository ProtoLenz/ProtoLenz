# Threat model

## Assets

- The integrity of the rule pack: a rule that is silently wrong can hide a real
  upgrade hazard or create noise that causes maintainers to ignore the tool.
- The integrity of a report: its findings, its ordering, and its SHA-256 digest.
- The Readiness Registry's canonical digest for a `(protocol, epoch)` pair.
- Attester and admin keys.

## Adversaries and failures

| Threat | Impact | Mitigation |
| --- | --- | --- |
| A scanned repository contains hostile filenames, symlinks, or huge files | Path traversal, hangs, memory exhaustion | Manifest paths reject absolute and parent-traversing values; symlinks are not followed; files over 2 MiB are skipped; the engine only reads text. |
| A rule uses an expensive regex | Slow scans | Patterns are compiled by the Rust `regex` crate, which has linear-time matching. |
| The engine executes scanned code | Code execution | It never compiles, evaluates, or executes the target. |
| Rule pack drift | A rule claims a threshold that the source does not support | Every rule cites a primary source; maturity `draft` until an independent reviewer verifies it; fixture pairs and failing tests. |
| Report tampering | Attesters publish a digest that does not match the report | The digest is recomputable by anyone from the canonical report bytes. |
| A single attester publishes a bad digest first | Wrong canonical digest | A digest only finalizes at the threshold; conflicting digests are recorded and a finalized report is never overwritten. |
| Colluding attesters | A false report finalizes | The threshold is only as strong as the attester set; the registry does not prove attestations are independent. |
| Compromised admin | Attacker changes membership or the threshold | Two-step admin handover; threshold bounds; all admin actions require admin authorization. |
| Entry expiry | Attestations or reports disappear | Every persistent write extends TTL; operators must keep the registry active. |
| Key leakage | Impersonation | Keys stay in the Stellar CLI keystore; `.gitignore` excludes common key material; testnet-only identities for v0.1. |

## Out of scope for v0.1

- Proving that a report was produced by a particular engine version. The report
  records the version, but it is not signed.
- Preventing an attester from running a modified engine. Attesters are trusted
  to publish the digest they claim.
- Mainnet deployment or mainnet key handling.
- Detecting hazards that only appear after macro expansion, code generation, or
  dynamic evaluation.

## Residual risk

Text heuristics have false positives and false negatives. A clean Protolens
report is evidence that the shipped rules did not find a known pattern; it is
not a proof that a repository is ready for an upgrade. The README and every
report use the term "readiness exposure" for this reason.
