# Contributing to Protolens

Protolens is currently maintained by a single maintainer. First response to a
new issue or pull request is targeted within **48 hours**.

## Ground rules

- Every rule cites a primary source and ships with a hazard/fixed fixture pair
  and a test that fails without the detector.
- Findings are **readiness exposures**, never "vulnerabilities".
- No secrets, key material, or testnet identities in commits.
- Keep code small and readable: no unused dependencies, no `unsafe`, `thiserror`
  for errors, `clap` for the CLI.

These rule requirements apply to new or changed rules. Documentation fixes,
test improvements, and small code cleanups do not need a primary source or a
fixture pair.

## Maturity

| Maturity | Meaning |
| --- | --- |
| `draft` | One author wrote the rule. Not independently verified. |
| `reviewed` | Someone other than the author verified the rule against its primary source. |
| `stable` | Also run on a real corpus with an acceptable false-positive rate. |

A rule authored by the maintainer stays `draft` until an outside reviewer
verifies it. **Verify a draft rule** is an excellent first contribution: open
the cited source, check the threshold or pattern, and leave a review comment
with what you checked.

## Good first contributions

- Verify a draft rule against its primary source.
- Add a hazard/fixed fixture for an existing rule.
- Improve a rule's false-positive notes without changing its detector.
- Fix a documentation claim that does not match the code.

If you are unsure where to start, open an issue and ask. A maintainer will help
scope it before you spend time on a branch.

## Complexity table

| Task | Complexity | Notes |
| --- | --- | --- |
| Verify a draft rule against its source | Low | No code; requires reading the source carefully. |
| Add a fixture pair or a failing-first test | Low | Touches `fixtures/` and one test file. |
| Add a text (`regex`) rule | Medium | Needs a primary source, fixtures, and false-positive notes. |
| Add a manifest-version check | Medium | Needs an exact threshold from release notes. |
| Change the contract | High | Needs the full test list and a testnet deployment note. |
| Add a Wasm reader | High | New binary parsing surface; needs a real-file corpus. |

## Workflow

1. Open an issue or pick one scoped for a Drips Wave. State the rule id or
   component and the acceptance test.
2. Fork, create a branch, and make one logical commit per unit of work using
   Conventional Commits.
3. Run the gates before pushing:

   ```sh
   cargo fmt --all --check
   cargo clippy --workspace --all-targets -- -D warnings
   cargo test --workspace
   ```

4. Open a pull request using the template. Keep the README status checkboxes
   and Quickstart truthful.

Commits are never backdated or squashed to simulate history. Direct pushes to
`main` are avoided; changes land through pull requests.

## Drips Wave workflow

Work is organized in Drips Wave waves. Issues scoped for a wave describe the
deliverable, the primary source, and the acceptance test. The maintainer
triages issues before a wave starts; a wave issue without a source and an
acceptance test is not ready to be claimed. Completed work is reviewed against
the acceptance test, not against the amount of code changed.

## AI-assistance policy

AI assistance is allowed. The human author is responsible for every line.

- Disclose AI assistance in the pull request description.
- Do not submit a rule that an AI generated unless you have personally opened
  the primary source and checked the threshold or pattern.
- AI output cannot serve as the independent reviewer for the `reviewed`
  maturity level.
- Do not paste secrets, private keys, or unreleased protocol material into an
  AI tool.
- Tests, fixtures, and citations are checked by a human; a generated test that
  cannot fail is rejected.

## Adding a rule

1. Create `rules/PL-PNN-NNN.yaml` following [rules/SCHEMA.md](rules/SCHEMA.md).
2. Add `fixtures/PL-PNN-NNN/hazard/` and `fixtures/PL-PNN-NNN/fixed/`.
3. Write a test that asserts the hazard is flagged and the fixed fixture is
   clear. Run it against the unimplemented detector first; it must fail.
4. Implement the detector or manifest check.
5. Add false-positive notes and set maturity to `draft`.
6. Bump `rules/VERSION`.

## Reporting a security issue

Use the private advisory link in [SECURITY.md](SECURITY.md).
