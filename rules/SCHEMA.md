# Rule schema

A rule pack is a directory containing a `VERSION` file and one or more YAML
files. The engine loads every `*.yaml` or `*.yml` file in the directory, in
lexicographic order, validates each rule, and rejects duplicate rule ids.

```text
rules/
├── VERSION          # semver of the whole pack, e.g. 0.1.0
├── PL-P30-001.yaml
└── ...
```

`VERSION` is a plain semver string. The engine copies it into every report as
`rule_pack.version`.

## Rule fields

| Field | Type | Required | Meaning |
| --- | --- | --- | --- |
| `schema_version` | integer | yes | Rule schema version. Must be `1`. |
| `id` | string | yes | `PL-PNN-NNN`, where `NN` is the protocol and `NNN` is a sequence. |
| `title` | string | yes | One-line human title. |
| `protocol` | integer | yes | Protocol number the hazard applies to, greater than zero. |
| `cap` | string | no | Primary CAP identifier (`CAP-NNNN`), when one CAP is the source. |
| `severity` | enum | yes | `low`, `medium`, `high`, or `critical`. |
| `confidence` | enum | yes | `low`, `medium`, or `high`. |
| `maturity` | enum | yes | `draft`, `reviewed`, or `stable`. |
| `summary` | string | yes | What the hazard is and why it matters. |
| `detection` | object | yes | Detector definition (see below). |
| `remediation` | string | yes | What a repository owner should change. |
| `references` | list | yes | One or more `{title, url}` objects. URLs must be HTTPS. |
| `notes` | string | no | Caveats, false-positive notes, or provisional thresholds. Required when `confidence` is `low`. |

## Maturity

- `draft` — authored by one person; the detector, fixtures, and source have not
  been independently verified. New rules start here.
- `reviewed` — someone other than the author verified the rule against its
  primary source.
- `stable` — the rule has run on a real corpus with an acceptable
  false-positive rate, in addition to being reviewed.

## Detection kinds

### `manifest_version`

```yaml
detection:
  kind: manifest_version
  checks:
    - file: Cargo.toml
      ecosystem: cargo
      package: soroban-sdk
      minimum: 30.0.0
```

A check reports a finding when the declared lower bound of `package` is below
`minimum`.

- `file` — a bare file name matches that name at any depth (for example
  `package.json` or `Cargo.lock`). A value containing `/` is matched as an exact
  repository-relative path.
- `ecosystem` — `npm`, `cargo`, or `go`.
- `package` — exact dependency name.
- `minimum` — semver. The first version considered ready.

Semantics:

- **npm**: reads `dependencies`, `devDependencies`, `peerDependencies`, and
  `optionalDependencies` in `package.json`. The lower bound is the first numeric
  version in the range (`^22.1.0`, `~22.1.0`, `>=22.1.0`, and `22.1.0` all have
  a lower bound of `22.1.0`).
- **cargo**: reads `Cargo.toml` dependency sections (`dependencies`,
  `dev-dependencies`, `build-dependencies`, `workspace.dependencies`) or exact
  versions in `Cargo.lock`. In `Cargo.toml`, table dependencies without a
  `version` key (path or git dependencies) are skipped.
- **go**: reads single-line and block `require` directives in `go.mod`.
- Specs with no leading numeric version (`*`, `latest`, git URLs, workspace
  references) are skipped: the rule flags versions that are pinned too low, not
  versions that are unpinned. Unpinned dependencies are a separate concern.

### `regex`

```yaml
detection:
  kind: regex
  files:
    extensions: [rs, ts]
    exclude_dirs: [examples]
  patterns:
    - id: legacy-address-credential
      pattern: 'SorobanCredentials::Address\b'
      message: Constructs the legacy address credential type.
```

- `files.extensions` — extensions to scan, with or without a leading dot.
- `files.exclude_dirs` — directory names skipped in addition to the global
  excludes.
- `patterns` — one or more `{id, pattern, message}` objects. `pattern` is a Rust
  `regex` expression. A finding is produced for each matching line.

Global excludes for every detector are `.git`, `target`, `node_modules`, and
`vendor`. Symlinks are not followed. Files larger than 2 MiB and files that are
not valid UTF-8 are skipped.

## Validation

The loader rejects a rule when:

- `schema_version` is not `1`;
- the id does not match `PL-PNN-NNN`;
- a required string is empty;
- `protocol` is zero;
- `cap` is present but does not match `CAP-NNNN`;
- `references` is empty, a title is empty, or a URL is not HTTPS;
- `confidence` is `low` and `notes` is missing or empty;
- a `manifest_version` check has an empty file or package, an absolute or
  parent-traversing path, or a `minimum` that is not semver;
- a `regex` detector has no extensions or patterns, a pattern id is duplicated,
  a pattern id or message is empty, or a pattern does not compile.

Duplicate rule ids across files are rejected.

## Report and digest

Findings are sorted by `path`, `line`, `rule_id`, then `message`. The report
digest is the SHA-256 of the canonical JSON serialization with the `digest`
field omitted. `protolens digest <report.json>` recomputes it from the file's
contents.
