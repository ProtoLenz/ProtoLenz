# Pull request

## Summary

What does this change, and why?

## Checklist

- [ ] The change is one logical unit and the commit message follows
      Conventional Commits.
- [ ] `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D
      warnings`, and `cargo test --workspace` pass locally.
- [ ] No secrets, key material, or testnet identities are included.
- [ ] The README status and Quickstart remain truthful.

### For a new or changed rule

- [ ] A primary source is cited in `references`.
- [ ] A hazard/fixed fixture pair exists under `fixtures/<rule-id>/`.
- [ ] A test fails without the detector and passes with it.
- [ ] Maturity matches the evidence: `draft` for one author, `reviewed` only
      after someone other than the author verified it against the source.
- [ ] The rule is not described as detecting "vulnerabilities".
