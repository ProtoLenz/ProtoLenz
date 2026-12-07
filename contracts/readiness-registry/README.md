# Readiness Registry

Soroban contract where registered attesters publish the SHA-256 digest of a
Protolens report. A digest finalizes once a threshold of distinct attesters
submit it; conflicting digests are recorded and a finalized report is never
overwritten.

Built against `soroban-sdk` 30.0.0 and Stellar CLI 30.0.1 (Protocol 30, Bell).

## Interface

| Function | Authorization | Behavior |
| --- | --- | --- |
| `__constructor(admin, threshold, attesters)` | admin | Sets the admin, threshold, and unique attester set. Rejects `threshold == 0` and `threshold > attester count`. |
| `attest(attester, protocol, epoch, digest, stats)` | attester | One attestation per attester per `(protocol, epoch)`. Each digest has its own count; the leading digest finalizes at the threshold. |
| `get_report(protocol, epoch)` | none | Returns the report record, including conflicts. |
| `latest(protocol)` | none | Returns the most recently finalized report for a protocol. |
| `add_attester(attester)` | admin | Adds an attester. |
| `remove_attester(attester)` | admin | Removes an attester; rejected if the count would fall below the threshold. |
| `set_threshold(new_threshold)` | admin | Rejects `0` and values above the attester count. |
| `propose_admin(new_admin)` | admin | Starts a two-step handover. |
| `accept_admin()` | pending admin | Completes the handover. |
| `admin()`, `threshold()`, `attester_count()`, `is_registered(address)` | none | Read-only getters. |

`stats` is `{ findings, critical, high, medium, low }`, all `u32`. The first
stats submitted for a digest are retained; later attestations with the same
digest do not overwrite them. A report's stats are the retained value for its
leading digest.

## Conflict semantics

- Every `(protocol, epoch)` tracks a digest count per submitted digest.
- The digest with the most attestations leads; equal counts break on the
  lexicographically smaller digest bytes, so the result is deterministic.
- A digest finalizes when its count reaches the threshold.
- A differing digest is appended to `conflicts` (once). If the report is
  already finalized, a later differing attestation is recorded but never
  changes the finalized digest.
- Finalization emits a `Finalized` event; conflicts emit a `Conflict` event.

## TTL

Every persistent write calls `extend_ttl` with a 30-day renewal threshold and a
120-day extension. Removing an entry does not extend it.

## Tests

The contract test module covers:

- threshold finalization;
- conflicting digests, including a conflict against an already finalized
  report;
- duplicate attestation rejection;
- unauthorized attester rejection;
- two-step admin handover;
- threshold bounds and removal below threshold;
- persistent TTL extension.

## Build

```sh
stellar contract build --package readiness-registry --out-dir target/wasm
```

Plain `cargo build --target wasm32v1-none` fails by design: `soroban-sdk` 30
requires Stellar CLI 30.0.0 or newer to build a contract.

Testnet deployment details are recorded in `docs/TESTNET.md`.
