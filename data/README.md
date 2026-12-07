# Data

Real reports produced by `protolens check` are committed here. Reports are not
edited by hand; the JSON is the CLI's output, including its digest.

| Report | Source | Commit | Date | Digest | Summary |
| --- | --- | --- | --- | --- | --- |
| `soroban-examples-a9a06d1.json` | <https://github.com/stellar/soroban-examples> | `a9a06d13ae5f3c479b045f64f909e54cb01aaa27` | 2026-12-07 | `e8ea2d89896baf26382b1124b780189e7a10feb8b091004df18a016f2af314e8` | 10 findings: 8 high, 2 low |

The digest is also attested on testnet; see [docs/TESTNET.md](../docs/TESTNET.md).

Reproduce the report:

```sh
git clone --depth 1 https://github.com/stellar/soroban-examples.git
cd soroban-examples
protolens check --path . --format json \
  --rules /path/to/ProtoLenz/rules \
  --repo-url https://github.com/stellar/soroban-examples \
  --commit a9a06d13ae5f3c479b045f64f909e54cb01aaa27 \
  --generated-at 2026-12-07 > report.json
protolens digest report.json
```
