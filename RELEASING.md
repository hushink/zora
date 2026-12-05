# Releasing zora

zora uses [release-plz](https://release-plz.dev) for versioning, changelog
generation, tags, GitHub releases, and crates.io publishing. `main` is
protected: changes reach it only through pull requests, and every release is
published by merging a release-plz PR.

The first publish of any crate uses a short-lived crates.io API token because
crates.io does not allow a new crate's first publish through trusted publishing.
The token is retained so a newly added crate can take the same path; subsequent
releases use crates.io trusted publishing (GitHub OIDC).

## One-time repository setup

### 1. Add repository secrets

| Secret | Purpose | Lifetime |
| --- | --- | --- |
| `RELEASE_PLZ_TOKEN` | Fine-grained PAT for release PR creation. Needs **Contents: Read and write** and **Pull requests: Read and write** on `hushink/zora`. A PAT is required so the release PR triggers CI and can satisfy branch protection. | Rotate on expiry. |
| `CARGO_REGISTRY_TOKEN` | crates.io API token with `publish-new` and `publish-update` scopes. Used only while a publishable crate is absent from crates.io. | Keep as the first-publish fallback for new crates. |

Add both before the first push. If the first **Release** run happens without
them, add the secrets and re-run the workflow from the Actions tab.

### 2. Push the initial repository contents

Push to `main`. This bootstrap push is the only push that can precede branch
protection. It triggers the **Release** workflow: the release job does nothing
until a release PR is merged, while the release-plz PR job opens the first
release PR. The changelog in that PR is generated from the Conventional Commit
history.

### 3. Protect `main`

The `main protection` ruleset is applied directly with `gh api`; no workflow is
involved. Because GitHub rulesets reject the first push to a branch that does
not exist yet, the bootstrap push uses a temporary repository-administrator
bypass that is removed immediately after `main` exists. The ruleset:

- requires a pull request (zero approvals, so a solo maintainer can merge),
- requires the `CI success` status check and an up-to-date branch,
- requires conversation resolution,
- blocks deletion and non-fast-forward pushes.

Every change after the bootstrap push is PR-only.

### 4. Allow merge commits for release PRs

In **Settings → General → Pull requests**, allow **merge commits**. Merge every
release PR with **Create a merge commit**, not squash or rebase. release-plz
uses `release_always = false`, which detects the release PR from the merge
commit's branch (`release-plz-…`); a squash or rebase rewrites that association
and the release is skipped or can race.

## First release

1. Wait for `CI success` on the release PR created by the initial push. Because
   release PRs are created with `RELEASE_PLZ_TOKEN`, CI runs normally. The PR
   typically changes only `CHANGELOG.md`: `0.1.0` is already the version in
   `Cargo.toml`, and release-plz does not bump crates that are not yet on
   crates.io.
2. Merge the release PR with **Create a merge commit**.
3. The release job runs with all four crates absent from crates.io, so it takes
   the **first-publish token** path and publishes `zora`, `zora-derive`,
   `zora-doc`, and `zora-cli` in dependency order. It also creates tags and
   GitHub releases.
4. Configure trusted publishing for **each** crate on crates.io:
   - Go to the crate's **Settings → Trusted Publishing**.
   - Add a GitHub publisher with repository `hushink/zora`, workflow
     `release.yml`, and no environment.
   - Repeat for `zora`, `zora-derive`, `zora-doc`, and `zora-cli`.
5. Keep `CARGO_REGISTRY_TOKEN`. The four existing crates now use trusted
   publishing; the token is only used for the first publish of a crate added
   later. Configure trusted publishing for each new crate after its first
   publish.

If the first publish is interrupted after some crates are published, keep
`CARGO_REGISTRY_TOKEN` in place. The next run detects the remaining missing
crates and uses the bootstrap token again.

## Ongoing releases

1. Merge feature/fix PRs into `main`.
2. release-plz updates or opens the release PR with the next version and
   `CHANGELOG.md` changes.
3. Merge the release PR with **Create a merge commit**.
4. The release job publishes through crates.io trusted publishing, creates the
   per-crate tags, and creates GitHub releases.

Only release PR merges publish: `release_always = false` makes the release job
ignore other merges. Do not bump versions manually outside a release PR.

The `Release-plz PR` job depends on `Release-plz release`, so publishing and
tag creation finish before release-plz computes the next version. Without that
ordering, the PR job can race the release job, see the just-merged feature
commit as unreleased, and open a duplicate release PR.

`release-plz.toml` keeps all four crates in one version group. Only the `zora`
crate writes the shared changelog: its `changelog_include` list folds the
commits of `zora-derive`, `zora-doc`, and `zora-cli` into the same release
section, so `CHANGELOG.md` has one section per release instead of four
duplicates. Only the `zora` GitHub release is marked latest; the companion
crates use `git_release_latest = false` and their release notes link to the
main changelog.

The release workflow derives the publishable crate list from `cargo metadata`,
so a new workspace crate is detected without editing the workflow. Its first
publish uses `CARGO_REGISTRY_TOKEN`; configure trusted publishing for it
afterward.

`semver_check` is intentionally disabled while the API is pre-1.0; bump
versions through Conventional Commits (`feat:`, `fix:`, `feat!:`).

## Troubleshooting

| Symptom | Fix |
| --- | --- |
| Release job does nothing after merging | The release PR was squashed or rebased. Use **Create a merge commit** for release PRs. |
| Initial release PR only changes `CHANGELOG.md` | Expected: new crates release the version already in `Cargo.toml` (0.1.0); release-plz does not bump unpublished crates. |
| Release PR has no CI checks | `RELEASE_PLZ_TOKEN` is missing, expired, or lacks pull-request permissions. |
| Release PR is not created | Check the **Release-plz PR** job log; confirm `RELEASE_PLZ_TOKEN` is set and has Contents/Pull requests write access. |
| Trusted publishing fails | Configure the trusted publisher for every crate; verify the workflow filename is exactly `release.yml` and the repository is `hushink/zora`. |
| First release fails | Ensure `CARGO_REGISTRY_TOKEN` is present and has `publish-new`/`publish-update` scopes; rerun the **Release** workflow after fixing. |

Workflows:

- `.github/workflows/ci.yml` — CI matrix plus the required `CI success` check.
- `.github/workflows/release.yml` — release PRs, first-publish bootstrap, and
  trusted publishing.
