# Repository metadata recommendations

Status: recommendations only. Nothing on this page has been applied. No badges are present,
no workflow files are changed by this task, and no repository setting is asserted as enabled.

## Badges — wait for a verified default-branch run

Do not add CI or proof badges yet. The only green workflow evidence is hosted run 45646863052
on `local/t-phase0-spike` at `eedcc02`, a non-default branch
(see [Phase 0 verification status](phase0-verification-status.md)). A badge pinned to that run
would misrepresent the default branch.

Before adding any badge:

1. Confirm the workflow has run successfully on the default branch.
2. Pin the badge to that branch, not to a one-off local branch run.
3. Use the workflow file `.github/workflows/phase0-proof.yml` as-is; this task does not alter it.

Suggested badge targets once the above holds (illustrative, not added):

- workflow status: `Verus smoke proof`, scoped to the default branch.
- toolchain: the pinned Rust/Verus/Z3 versions in `README.md`.

## Security settings

- Do not state that GitHub private vulnerability reporting is enabled. Its state was not
  verified here; the recommendation is only to review and, if desired, enable it.
- If a `SECURITY.md` is added later, it should state the actual reporting channel after that
  setting is confirmed. None exists at this commit.
- Keep the workflow's minimal `permissions: contents: read`; do not broaden token scope.

## Repository settings to review (not changed)

- **Default branch:** confirm which branch is default before any badge or branch-protection
  work; local clones show `main` and several `local/*` branches.
- **Branch protection:** require the Phase 0 proof workflow on the default branch once it runs
  there.
- **License:** no `LICENSE` file is present; choose and add one in a separate, reviewed change.
- **CODEOWNERS/CI:** out of scope for this task; do not modify workflows or settings here.

## Guardrails this task honors

- No badges added before a verified default-branch workflow run.
- No workflow or repository-setting changes.
- No claim about private vulnerability reporting being enabled.
