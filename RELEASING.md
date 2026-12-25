# Releasing

## Choose the version

Use `MAJOR.MINOR.PATCH`. While the crate is at `0.x`, Cargo treats each minor version as a separate compatibility line.

- **Patch**: backward-compatible fixes.
- **Minor**: new features or breaking changes. Check re-exported core and editor APIs for breaking changes too.
- **Major**: major rewrite or structural changes.

## Prepare the release

1. In [Cargo.toml](Cargo.toml), set `[package].version` to the new version. Check the required `wgpu-3dgs-core` and `wgpu-3dgs-editor` versions are available on crates.io too.
2. Run `cargo check --all-features` to refresh [Cargo.lock](Cargo.lock).
3. In the [README Dependencies table](README.md#dependencies), add the new version's row and its `wgpu`, `glam`, and `wesl` versions. Patch releases reuse the same row.
4. Add a dated entry at the top of [CHANGELOG.md](CHANGELOG.md). Start the heading with `## [new version]`, link the version to crates.io, and document breaking changes.
5. Merge the release changes into `master`. Wait for [CI](.github/workflows/ci.yml) to pass on the commit you will tag.

## Tag and publish

From a clean checkout of the verified commit, replace `X.X.X` below with the release version:

```sh
cargo publish --dry-run
git tag -a vX.X.X -m "https://crates.io/crates/wgpu-3dgs-viewer/X.X.X"
git push origin vX.X.X
```

The [Release workflow](.github/workflows/release.yml) runs on pushes matching `v*`. It looks for a `vMAJOR.MINOR.PATCH` tag on the commit.

The workflow checks the full version in `Cargo.toml` and `CHANGELOG.md` and the major.minor row in `README.md`. It then authenticates through the `release` environment using crates.io trusted publishing and runs `cargo publish`.

Check the [workflow run](https://github.com/LioQing/wgpu-3dgs-viewer/actions/workflows/release.yml) and confirm the version appears on [crates.io](https://crates.io/crates/wgpu-3dgs-viewer).
