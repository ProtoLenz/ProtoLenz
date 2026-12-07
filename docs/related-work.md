# Related work

Protolens sits between dependency scanners, protocol documentation, and
on-chain registries.

## Dependency and supply-chain scanners

- **Dependabot** and **Renovate** open update pull requests. They answer "is a
  newer version available?", not "does this version still understand the next
  protocol?"
- **cargo-audit** and **cargo-deny** check Rust dependencies against advisory
  databases. They cover known vulnerabilities, not protocol upgrade hazards.
- Language-specific linters can enforce API usage, but they do not ship a
  versioned pack of protocol-specific rules with primary-source citations.

Protolens is complementary: it compares declared SDK and XDR lower bounds with
protocol-aware minima and scans source for specific upgrade hazards.

## Protocol documentation

- The Stellar protocol repository (`stellar/stellar-protocol`) is the canonical
  home of CAP text.
- SDF upgrade guides describe activation steps and migration advice.
- SDK release notes carry the exact version that first supports a change.

These sources are authoritative. The rule pack is an executable index into
them; when a source and a rule disagree, the source wins.

## On-chain attestation

Publishing a digest on-chain is a common pattern for making an off-chain
artifact tamper-evident. Protolens uses a small Soroban registry rather than a
general-purpose attestation protocol so that the semantics are explicit:
per-protocol and per-epoch records, distinct-attester thresholds, conflict
recording, and a finalized record that is never overwritten.

## What Protolens does not replace

- A human review of the relevant CAP and upgrade guide.
- Tests against a network running the target protocol.
- A full security audit of the repository being checked.
