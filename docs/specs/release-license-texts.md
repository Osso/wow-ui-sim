# License texts in releases

- [ ] Each release archive (Linux, Windows with installer, macOS) and the Docker image contain
  `LICENSE`, `THIRD-PARTY-NOTICES.md` and `THIRD-PARTY-LICENSES.txt`.
- [ ] `THIRD-PARTY-LICENSES.txt` holds the license texts of all Rust crates in a release. It is made at
  release time by `scripts/third-party-licenses.sh` with one exact version of `cargo-about` and is
  never committed.
- [ ] `THIRD-PARTY-NOTICES.md` is written by hand. It names each data source and native library that a
  release contains, with its license. Who adds such a source adds it here.
- [ ] A crate with no license, or with one that `about.toml` does not accept, stops the release before
  a program is built. `about.toml` accepts only licenses that are compatible with GPL-3.0-only.
- [ ] `asset-resolver` and `casc-extract` are the only named exceptions: they belong to the owner of
  wow-ui-sim. The exception ends when they name a license.
- [ ] The Docker image also contains the Debian copyright files of its fonts and ICU libraries.

Tests: `scripts/tests/test_third_party_licenses.py`, which the release workflow runs, and
`.github/scripts/verify_docker_image.py`.
