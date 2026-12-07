# Testnet deployment

Protocol 30 (Bell) is active on testnet. This record was produced from real
`stellar` CLI output on 2026-12-07.

## Deployment

| Field | Value |
| --- | --- |
| Network | Testnet |
| Network passphrase | `Test SDF Network ; September 2015` |
| Contract ID | `CAYCGAXOUCHQD2X454XXU5WGQHOZZRDG4OUB2Q6WBBODAMI6XNHQI4DK` |
| Wasm hash | `97ed1ed6ebb88394768b0f6d2668556b777f662b0de2b2ae42b9c384253e6abb` |
| Wasm size | 11,593 bytes optimized |
| Stellar CLI | 30.0.1 |
| `soroban-sdk` | 30.0.0 |
| Constructor | admin, threshold 2, two attesters |

Explorer: <https://stellar.expert/explorer/testnet/contract/CAYCGAXOUCHQD2X454XXU5WGQHOZZRDG4OUB2Q6WBBODAMI6XNHQI4DK>

## Testnet-only identities

These are fresh testnet identities funded from the testnet faucet. Private key
material stays in the Stellar CLI keystore and is not reproduced here.

| Role | Public key |
| --- | --- |
| Admin | `GDHPGOWBK4OMZDSO4SMWOKOLX47UO3LMTLPLBDQOFHIEQ7Q22NVCDVG7` |
| Attester 1 | `GBE3COQG6PBPZMN3IPLS5MI5D4LPR4A3RBADYGD6E7WU6CX5WTZC5RLF` |
| Attester 2 | `GDVF46JTCQFTE4WQDVRSBBJFMOY27TMZWE4FTZCDHRQTIE7GPZJXD7SF` |

## Transactions

| Step | Transaction hash | Explorer |
| --- | --- | --- |
| Upload Wasm | `3eca44e0d3373177aae1e7d973e13d8e0dc95b6dd358abfdd2496d0b40867727` | <https://stellar.expert/explorer/testnet/tx/3eca44e0d3373177aae1e7d973e13d8e0dc95b6dd358abfdd2496d0b40867727> |
| Deploy + constructor | `58b8fe96fabace3c0080aab684c51b51054c5dd1e94d493dccef5b8428ff9c4a` | <https://stellar.expert/explorer/testnet/tx/58b8fe96fabace3c0080aab684c51b51054c5dd1e94d493dccef5b8428ff9c4a> |
| Attestation (attester 1) | `54fb346e7f7f4380ab6def6709ec19d0e7d991560ab55bca4e764095f9964d27` | <https://stellar.expert/explorer/testnet/tx/54fb346e7f7f4380ab6def6709ec19d0e7d991560ab55bca4e764095f9964d27> |
| Attestation + finalization (attester 2) | `605ebc6b2bc706cd679a309a3e68ce15bd847246d3bc7964186c8b8d0dbc0dd9` | <https://stellar.expert/explorer/testnet/tx/605ebc6b2bc706cd679a309a3e68ce15bd847246d3bc7964186c8b8d0dbc0dd9> |

## Attested report

The report is [data/soroban-examples-a9a06d1.json](../data/soroban-examples-a9a06d1.json),
produced from `stellar/soroban-examples` at commit
`a9a06d13ae5f3c479b045f64f909e54cb01aaa27`.

| Field | Value |
| --- | --- |
| Digest | `e8ea2d89896baf26382b1124b780189e7a10feb8b091004df18a016f2af314e8` |
| Protocol | 30 |
| Epoch | 1 |
| Threshold | 2 distinct attesters |
| Findings | 10 total: 8 high, 0 critical, 0 medium, 2 low |

Finalization event emitted by the second attestation:

```text
Finalized (finalized), protocol: 30, epoch: 1,
digest: "e8ea2d89896baf26382b1124b780189e7a10feb8b091004df18a016f2af314e8",
attestations: 2
```

## Verification

```sh
stellar contract invoke \
  --id CAYCGAXOUCHQD2X454XXU5WGQHOZZRDG4OUB2Q6WBBODAMI6XNHQI4DK \
  --source-account protolens-admin --network testnet \
  -- get_report --protocol 30 --epoch 1
```

Result:

```json
{"attestations":2,"conflicts":[],"digest":"e8ea2d89896baf26382b1124b780189e7a10feb8b091004df18a016f2af314e8","finalized":true,"stats":{"critical":0,"findings":10,"high":8,"low":2,"medium":0}}
```

## Safety

- The identities were generated for testnet only and funded through the
  testnet faucet.
- No mainnet identity or key was used.
- The CLI wrote key material to the Stellar keystore; it is not in this
  repository.
- The contract and identities are testnet artifacts, not production
  infrastructure.
