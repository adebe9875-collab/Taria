# Taria roadmap

## 0.3.x — CLI foundation and reliability
- [x] Terminal-native command line; no GTK window.
- [x] APT/DPKG, Snap and Pacman adapters.
- [x] GitHub repository discovery and issue search.
- [x] Local error logging and doctor command.
- [x] SHA-256 checked self-update from official GitHub releases.
- [x] Interactive `sudo`/`doas` elevation for package transactions.
- [x] One-command build and system installation (`./install.sh`).
- [x] CI formatting, Clippy, tests and release build without CI write access.
- [ ] Build and run end-to-end tests on Ubuntu 26.10 and Arch.

## 0.4.0 — Catalog and recovery
- [ ] Curated GitHub app manifests with publisher, architecture, exact release asset, checksum and install metadata.
- [ ] Safe install/uninstall from reviewed catalog entries.
- [ ] Terminal progress output and JSON output mode.
- [ ] Signed releases with separately managed public verification key.
- [ ] Debian, RPM and Arch package generation.

## Later
- [ ] Flatpak and AppImage integrations.
- [ ] AArch64 and Windows-target release artifacts (Windows package-management backend remains separate work).
- [ ] Offline metadata cache and transaction history.
