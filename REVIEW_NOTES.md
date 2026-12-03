# Taria source review

Review basis: uploaded `Taria.zip`, source tree `Taria/Taria`.
Review date: 2026-12-03.

## Changes applied
- Fixed local `.deb` installation so a valid file path containing spaces is not
  rejected as a package name.
- Canonicalized the `.deb` path and passed it as a single argument to APT,
  allowing APT to resolve local package dependencies.
- Moved the Git clone ZIP-name collision check before cloning, so an existing
  archive does not cause a failed command after a successful clone.
- Updated README backend/version descriptions to include DNF/RPM.

## Important limitations found
- The release workflow currently publishes only x86_64 Linux assets; AArch64
  self-update is not currently published.
- GitHub search is discovery only. Arbitrary GitHub projects are not installed
  automatically, by design.
- The package catalog is currently empty.
- Debian/RPM/Arch repository package generation is still roadmap work.
- SHA-256 checks detect corruption/mismatch but do not authenticate the release
  publisher; signed release verification remains unimplemented.

## Verification status
This environment did not provide an executable Cargo toolchain, so `cargo fmt`,
`cargo clippy`, `cargo test`, and `cargo build --release` could not be run here.
The edits are source-reviewed but must be compiled and tested on the user's
Ubuntu machine before release. Do not publish a new release solely on this review.
