# Roadmap

## v0.1 (complete)

- [x] Rule schema, loader, validation, canonical report, SHA-256 digest
- [x] Three text-based rules with fixtures and failing-first tests
- [x] `protolens check` and `protolens digest`
- [x] Readiness Registry contract with threshold, conflict, duplicate,
      authorization, admin-handover, threshold-bound, and TTL tests
- [x] Testnet deployment and two attestations of a real report digest
- [x] First real report against a public Stellar repository
- [x] Governance and architecture documentation

## Verification work before v0.2

- [ ] Independently review PL-P30-001 against the Protocol 30 software-version
      table, the Bell upgrade guide, and the SDK release notes; promote it only
      after that review.
- [ ] Independently review PL-P27-001 against CAP-0071-02. The legacy
      credential remains valid; the rule is a hardening note, not a breakage.
- [ ] Independently review PL-P30-003 against CAP-0088's whole-second Soroban
      timestamp semantics.
- [ ] Add Python and mobile-SDK thresholds to PL-P30-001 once their release
      notes are verified.

## v0.2 candidates

- [ ] Wasm reader: contract spec, environment metadata, and exports
- [ ] PL-P30-002: recipient parameter typed `Address` where `MuxedAddress` is
      expected
- [ ] PL-P28-001: custom account built against an interface older than 28
- [ ] A corpus run over several public Stellar repositories, with a
      false-positive review
- [ ] A GitHub Action wrapper around `protolens check`
- [ ] A client for reading and attesting against the registry

## Not planned

- Running or compiling untrusted repository code.
- Auto-fixing findings without human review.
- Mainnet deployment in v0.1.
