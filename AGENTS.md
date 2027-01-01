# Mycel Rust SDK

- Keep daemon implementation and source protobuf contracts in their owning
  repositories. See [CONTRIBUTING.md](CONTRIBUTING.md) for SDK boundaries and checks.
- Do not hand-edit `crates/mycel/gen/rust/`. Regenerate from the pinned
  `mycel-api` checkout and run `make ci` before opening a PR.
- For release work, follow the [Rust SDK release runbook](docs/operations/release.md)
  and the [shared component release runbook](https://github.com/MycelDB/mycel/blob/develop/docs/operations/releasing-components.md)
  (tracked in [Mycel #442](https://github.com/MycelDB/mycel/issues/442)). These
  runbooks are not approval to promote source, publish a tag or Release, or deploy.
