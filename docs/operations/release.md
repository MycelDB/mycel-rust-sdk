# Releasing the Mycel Rust SDK

This is the Rust procedure for the [shared Mycel component release policy](https://github.com/MycelDB/mycel/issues/442).
Mycel #442 tracks the canonical runbook at
`MycelDB/mycel:docs/operations/releasing-components.md`; reconcile policy changes
there. This procedure does not authorize a release or deployment.

## What is released

An immutable Git tag, `vX.Y.Z`, identifies both `mycel-sdk` and `myceldb-proto`
(library name `mycel`). `mycel-sdk` depends on `myceldb-proto` by a path within the
same Git checkout, with an explicit Cargo version requirement. Both packages set
`publish = false`. The supported distribution is a tagged Git dependency or a
checked-out path dependency (used by Mycel Console). A GitHub Release is separate
notes and source archives, not a built crate or binary. Do not run `cargo publish`
or create a crates.io channel as part of an ordinary release.

Use the same major/minor line for the SDK and its generation API pin. For
example, Rust SDK `v0.27.1` can keep its `mycel-api v0.27.0` pin. SDK patches
need not match API patches. Contract changes open a new API minor or major line
under the shared breaking-change policy. An API patch is reserved for a
published editorial correction that leaves the public contract unchanged; it
need not change the SDK pin. A daemon patch or a Go SDK, Console, or Lab release
alone does not trigger a Rust SDK release. SDK fixes can ship independently on
an existing line; coordinate SDK changes that require a new line rather than
calling a source break a patch. When adopting a new API line, publish the API
first. A matching version line is not a substitute for an exact generation pin
and tested daemon compatibility.

## Ordinary release

1. **Scope and pin.** The SDK maintainer and release reviewer agree on the
   candidate SDK commit and tree, baseline SDK tag and peeled commit, new
   `tag`, exact published `api_tag` and peeled `api_sha`, planned notes, and
   supported Rust and daemon lines. Record the daemon commit or image digest
   for each product test, not just its tag. In a clean checkout with `origin`
   set to `https://github.com/MycelDB/mycel-rust-sdk.git`:

   ```sh
   git ls-remote origin refs/heads/main refs/heads/develop \
     "refs/tags/$baseline_tag" "refs/tags/$baseline_tag^{}" \
     "refs/tags/$tag" "refs/tags/$tag^{}"
   git ls-remote https://github.com/MycelDB/mycel-api.git \
     "refs/tags/$api_tag" "refs/tags/$api_tag^{}"
   gh release view "$tag" --repo MycelDB/mycel-rust-sdk
   ```

   Check for draft Releases too, using a role with access. A transport or auth
   error is not proof of absence. Stop on an occupied tag or Release, unexpected
   refs, a missing or mismatched API pin, or an unapproved compatibility break.
   For the release PR, align both package versions to `X.Y.Z` and verify the
   `mycel-sdk` path dependency's version requirement in
   `crates/mycel-sdk/Cargo.toml`. Keep both manifests at `publish = false`.
   Use `cargo metadata` in step 2 to verify package versions, publication
   settings, and the resolved path dependency. Update `CHANGELOG.md`,
   the README compatibility table, and
   `.release/mycel-compatibility.json` using its existing schema. Record the API
   tag and SHA. The commit lives in the API submodule gitlink; when the SDK
   source includes `.release/mycel-api-tag`, keep it at the matching API tag.
   Distinguish the manifest's `source_revision` from the final tag commit (a
   file cannot record its own containing commit). Check notice and dependency
   inventory requirements for dependency changes.

2. **Regenerate and validate the exact candidate.** In a fresh, disposable SDK
   checkout at the approved `sdk_sha`, check the committed `third_party/mycel-api`
   gitlink and `.gitmodules` URL before initializing the submodule. Use a clean
   target directory and record `rustc -Vv`, `cargo -V`, and `rustfmt --version`.
   There is no tracked SDK `Cargo.lock`: resolve dependencies once and retain
   that lockfile and Cargo metadata for each tested target in private release
   evidence, including resolved `prost`, `tonic-build`, and
   `protoc-bin-vendored` versions. Do not add the lockfile to the release tree.
   Use the retained resolution for checks and stop if it changes.

   ```sh
   set -euo pipefail
   test "$(git rev-parse HEAD)" = "$sdk_sha"
   test "$(git rev-parse HEAD:third_party/mycel-api)" = "$api_sha"
   git submodule update --init --checkout -- third_party/mycel-api
   api_root="$PWD/third_party/mycel-api"
   test "$(git -C "$api_root" rev-parse HEAD)" = "$api_sha"
   status=$(git status --porcelain --untracked-files=all --ignore-submodules=none)
   test -z "$status"
   unset MYCEL_GENERATE_PROTO MYCEL_API_ROOT
   CARGO_TARGET_DIR=$(mktemp -d "$evidence_dir/sdk-target.XXXXXXXX")
   export CARGO_TARGET_DIR
   cargo generate-lockfile
   cp Cargo.lock "$evidence_dir/sdk-Cargo.lock"
   rust_target=$(rustc -vV | awk '/^host: / {print $2}')
   test -n "$rust_target"
   cargo metadata --locked --format-version 1 --filter-platform "$rust_target" \
     > "$evidence_dir/sdk-metadata.json"
   # Start with no outputs so a removed package cannot leave a stale file behind.
   backup=$(mktemp -d "$evidence_dir/generated-before.XXXXXXXX")
   mv crates/mycel/gen/rust "$backup/rust"
   MYCEL_API_ROOT="$api_root" make generate
   diff -qr "$backup/rust" crates/mycel/gen/rust
   cmp Cargo.lock "$evidence_dir/sdk-Cargo.lock"
   status=$(git status --porcelain --untracked-files=all --ignore-submodules=none)
   test -z "$status"
   make ci
   cmp Cargo.lock "$evidence_dir/sdk-Cargo.lock"
   status=$(git status --porcelain --untracked-files=all --ignore-submodules=none)
   test -z "$status"
   ```

   The absolute, private `evidence_dir` must already exist outside the checkout.
   Do not run the move/regenerate step in a working development checkout. The
   empty target directory makes Cargo rerun generation rather than reuse cached
   build-script output. The absolute API path bypasses the sibling-checkout
   fallback. Stop on drift; review regenerated code in the source PR, not during
   tag publication. `make ci` runs the removed-surface check, `cargo fmt --check`,
   `cargo test`, and `cargo build`. The `test` job in `.github/workflows/ci.yml`
   runs it on PRs, `develop` and `v*` pushes (also dispatchable). A run that only
   builds committed bindings does not prove API provenance or regeneration
   parity. If the pinned CI gates are present, require the `Verify API pin` and
   `Check pinned regeneration drift` steps to pass on the exact candidate.
   For a disposable local check that leaves the checkout unchanged, resolve a
   `Cargo.lock` and use `bash scripts/check-generated-bindings.sh "$api_root"`
   when available; the script verifies the gitlink and compares a fresh
   regeneration against the committed files.

   SDK behavior, dependency/toolchain, or contract changes need fresh tests
   for affected behavior and supported toolchains. For RPC or wire changes,
   qualify the changed paths against the affected supported daemon lines with
   exact daemon and test fixture pins. Record results, skips and limitations;
   the source build, fixture tests and tag CI do not prove live compatibility.
   Maintainer-only changes need no SDK tag. Publication-only recovery can reuse
   valid product evidence after reviewer verification that its tested inputs
   are unchanged; repeat the affected publication checks, not a live suite by
   default. Do not touch running workloads for release tests.

3. **Promote.** Obtain the maintainer's approval for the exact candidate and
   target. Open a protected PR to `main` from same-repository `develop` or
   `hotfix/*`. Require `test` and `validate-pr-source`
   (`.github/workflows/validate-pr-source.yml`), plus all other active required
   checks. Read back the promoted `main` commit. Use
   `git rev-parse "$source_sha^{tree}"` to compare it with the qualified tree.
   Record both the tested and promoted commits. If the tree or other tested
   input changed, stop and requalify affected checks. Promotion is not
   permission to publish.

4. **Push only the approved tag.** The release maintainer approves `tag` and
   `source_sha` (the reviewed `main` commit, not manifest `source_revision`).
   The release operator reconfirms source, canonical fetch and push URLs, and
   tag and Release absence, then creates the tag (sign if required):

   ```sh
   git tag -a "$tag" "$source_sha" -m "Mycel Rust SDK $tag"
   git push --force-with-lease="refs/tags/$tag:" origin "refs/tags/$tag:refs/tags/$tag"
   git ls-remote --tags origin "refs/tags/$tag" "refs/tags/$tag^{}"
   gh run list --repo MycelDB/mycel-rust-sdk --workflow ci.yml --event push \
     --branch "$tag" --commit "$source_sha"
   ```

   The empty lease requires absence, not authority to overwrite. Verify the
   remote tag object and peeled commit and the successful CI run for that exact
   tag and SHA. The tag can already be consumed; keep notes publication gated
   on consumer verification.

5. **Verify as a Git consumer, then publish notes.** In a fresh directory outside
   any checkout, with a supported Rust toolchain, fresh `CARGO_HOME` and build
   target, and no Cargo path patches or source overrides, create a consumer for
   the approved tag (substitute the reviewed `tag`):

   ```sh
   set -euo pipefail
   unset MYCEL_GENERATE_PROTO MYCEL_API_ROOT
   export CARGO_HOME="$(mktemp -d)" CARGO_TARGET_DIR="$(mktemp -d)"
   mkdir src
   cat > Cargo.toml <<EOF
   [package]
   name = "mycel-rust-release-check"
   version = "0.1.0"
   edition = "2021"
   publish = false

   [dependencies]
   mycel-sdk = { git = "https://github.com/MycelDB/mycel-rust-sdk.git", tag = "$tag" }
   myceldb-proto = { git = "https://github.com/MycelDB/mycel-rust-sdk.git", tag = "$tag" }
   EOF
   cat > src/main.rs <<'EOF'
   fn main() {
       let _: Option<mycel_sdk::Client> = None;
       let _: Option<mycel_sdk::proto::common::v1::ResourceScope> = None;
       let _: Option<mycel::common::v1::ResourceScope> = None;
   }
   EOF
   cargo generate-lockfile
   cargo metadata --locked --format-version 1 > consumer-metadata.json
   cargo build --locked
   ```

   Verify that both packages appear exactly once in the resolved metadata,
   with the intended versions, Git URL, tag, and full SHA matching the peeled
   remote tag. Retain `Cargo.lock`, metadata, toolchain and build output. This
   checks committed bindings without invoking generation, not a daemon test.
   Cargo may fetch the submodule when retrieving the Git source; generation
   must not use it in this test.

   The release maintainer separately approves the exact notes and tag. If
   approved, the operator publishes notes with no custom assets and verifies
   their readback. Do not change GitHub's Latest designation unless approved.

   ```sh
   gh release create "$tag" --repo MycelDB/mycel-rust-sdk --verify-tag \
     --title "Mycel Rust SDK $tag" --notes-file "$notes_file" --latest=false
   gh release view "$tag" --repo MycelDB/mycel-rust-sdk --json \
     tagName,name,body,isDraft,isPrerelease,assets,url
   ```

   Verify the Release points to the tested tag, is public and stable, and has
   the reviewed notes and no custom assets. Keep approvals, refs, CI run IDs,
   source and dependency pins, and consumer evidence together. Deployment
   and issue disposition are separate.

## Stop and recover

Read-only checks need no publication approval. Budget roughly 5–15 minutes
for local checks with cached dependencies, plus cold downloads, hosted queue
time, and any separately planned daemon testing. Keep raw evidence private
and exclude credentials from logs and notes.

If a write fails or times out, read back the tag and its peeled commit, the
exact tag CI run, the consumer resolution, and the Release (including drafts)
before another write. When the tag is correct and only approved notes are
missing, do not push again. Stop on a wrong commit, failed tag CI, missing or
mismatched package, or inconsistent notes. Retain failures and resolve with
the maintainer. Never move, delete, or reuse a stable tag to fix published
source; qualify a new version for a source correction.

## First release or new channel

Before applying the ordinary procedure, record ownership, protected branches
and tags, operator and reviewer permissions, initial version and baseline (or
why none exists), supported toolchains and daemons, the API gitlink, outputs,
and how consumers resolve them. Rehearse tag, CI and consumer readback under
an isolated repository or namespace, not a real stable ref. A registry channel
would require a separate review of package names, publication settings for both
crates, dependency order, credentials, and registry consumer verification;
it is not enabled by this procedure.
