# Changelog

## Unreleased

- Fixed the missing `Duration` import that prevented the updater module from compiling.
- Added interactive `doas`/`sudo` elevation for package installation, removal and system updates.
- Made self-update request administrator approval automatically when required.
- Removed automatic network requests from the generic error handler; online diagnostics are now opt-in.
- Added package-name validation tests.
- Added `install.sh` for a one-command build and system installation.
- Changed CI to verify formatting, Clippy, tests and release builds without write access or automatic commits.
- Removed stale patch rejects, backup sources and the machine-specific repair script from the source package.
