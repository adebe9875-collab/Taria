# Taria

**Taria is a terminal-native, open-source package manager for Linux.** It provides one command interface over native package managers and searches GitHub for upstream project information.

> This is the CLI product. It intentionally has no GTK desktop window.

- Language: Rust
- License: MIT
- Primary target: Ubuntu/Debian
- Additional backends: Snap, DNF/RPM and Pacman where installed
- GitHub: https://github.com/adebe9875-collab/Taria

## How it works

Taria is an orchestrator, not a replacement for APT, DPKG, Snap, or Pacman. It delegates package transactions to the distribution's native tools, preserving native dependency resolution and package signature checks.

| Source | Search | Install/remove | Update |
|---|---:|---:|---:|
| APT/DPKG | Yes | Yes | Yes |
| Snap | Yes, if installed | Yes, if installed | Yes |
| Pacman | Yes, on Arch-based systems | Yes, on Arch-based systems | Full system sync/upgrade (`-Syu`) |
| DNF/RPM | Yes, where DNF is installed | Yes | DNF metadata refresh and upgrade |
| GitHub | Repository discovery and Git clone | Clone + ZIP only; source code is not executed | SHA-256 verified Taria releases |
| DPKG | Local `.deb` metadata | Local `.deb` installation | Managed through APT for upgrades |

When `taria install` is run without `--source`, Taria asks you to choose Snap, GitHub, Pacman, APT, or DPKG. It does not silently select another source if the chosen source has no matching package. DPKG accepts a local `.deb` file path. GitHub is for repository discovery and cloning: `taria git clone <URL>` supports HTTPS and SSH URLs, clones the repository and creates a ZIP archive without executing the downloaded code. For SSH URLs, configure your own SSH key with the Git host; never paste a private key into the repository URL.

## Commands

```bash
# Search across installed package sources and GitHub
taria search firefox
taria s firefox
taria search firefox --source apt
taria search firefox --source snap
taria search firefox --source github

# Package information
taria info firefox --source apt

# Install and remove (without --source, Taria asks you to choose)
taria install firefox
taria install firefox --source apt
taria install ./application.deb --source dpkg
taria i firefox
taria remove firefox
taria r firefox
taria remove firefox --purge

# Installed packages and updates
taria list
taria update
taria upgrade
taria upgrade --full

# Clone a GitHub/GitLab repository and create a ZIP archive
taria git clone https://github.com/OWNER/PROJECT.git
taria git clone git@github.com:OWNER/PROJECT.git
taria git clone git@gitlab.com:GROUP/PROJECT.git --directory ./PROJECT

# Diagnostics and GitHub recovery
taria doctor
taria report "short error description"
taria self-update --check
taria self-update
```

Search, info, list and diagnostics do not need administrator access. For package changes and system updates, Taria invokes `doas` when available, otherwise `sudo`, and lets that tool request your password. Taria itself continues running as your normal user.

Use `--source apt|snap|pacman` where a package exists in more than one ecosystem. For example, Ubuntu's Firefox APT package is a distribution integration package that installs the Snap build.

## Build on Ubuntu

Requirements: Rust stable (1.88 or newer), Cargo, build-essential and pkg-config. This CLI release does not need GTK or PolicyKit development packages.

```bash
sudo apt update
sudo apt install -y build-essential pkg-config
cargo build --release
./target/release/taria --help
```

The binary is created at `target/release/taria`.

## Integrate with the system

From the project root, run the automatic build-and-install script:

```bash
./install.sh
```

The script builds Taria as your normal user, then asks `sudo` or `doas` only for the final system installation. It installs `/usr/local/bin/taria`, a manual page and Bash completion when available. It does not replace native package managers, modify package repositories, or install a background daemon.

Uninstall the integration with:

```bash
sudo ./uninstall-system.sh
```

## GitHub recovery and self-update

The built-in repository is `adebe9875-collab/Taria`.

- Fatal errors are written locally to `~/.local/state/taria/errors.log`.
- On a fatal error, Taria records the error locally and does not make an unsolicited network request. Online issue search and update checks are user-triggered.
- `taria doctor` checks package backends and the latest stable Taria release.
- `taria report "message"` sends only the search text explicitly supplied by the user to GitHub issue search.
- `taria self-update --check` checks for an update without changing files.
- `taria self-update` downloads the release binary and its SHA-256 file, verifies the digest, stages the executable beside the current binary, then atomically replaces it.

Taria does not silently replace itself following an error. Applying a verified update remains an explicit action; Taria requests administrator approval through `doas` or `sudo` when needed. SHA-256 protects against a corrupted or mismatched download, while separately signed release verification is planned.

The tagged GitHub Actions release workflow currently publishes these x86_64 Linux assets:

- `taria-linux-x86_64`
- `taria-linux-x86_64.sha256`

AArch64 publishing is planned; the updater refuses to update an architecture for which a matching release asset does not exist.

## Project layout

```text
Taria/
├── src/                 # Rust CLI, package backends, GitHub and updater
├── catalog/             # reviewed GitHub package manifests (future installs)
├── completions/         # Bash completion
├── man/                 # manual page
└── .github/workflows/   # CI and tagged release builds
```

## Status

This is the CLI-focused 0.3.1 development release. The native package-manager adapters, GitHub discovery, diagnostics, local error logging and checksum-verified self-update are implemented. It still requires an end-to-end build and tests on Ubuntu 26.10 and Arch. Curated GitHub app installation, signed updates and broader distribution packaging remain roadmap items.


## Automatic checks

GitHub Actions runs formatting checks, Clippy, tests and a release build on every push to `main` and every pull request. It reports failures but never pushes formatting commits back into your branch. A release is published only when you push a version tag such as `v0.3.1`.

```bash
git tag v0.3.1
git push origin v0.3.1
```

This publishes the Linux x86_64 executable and its SHA-256 checksum. Automatic installation of arbitrary GitHub projects is intentionally not enabled; that requires reviewed catalog entries to avoid executing untrusted code.


## Clone a Git repository and create a ZIP

Taria provides a `git clone` subcommand. Give it the repository URL; Git does not need to be installed manually. If `git` is missing, Taria attempts to install it with the system package manager (APT, Pacman, DNF, Zypper or APK), asking for `sudo`/`doas` only when required. Python 3 is also checked because it is used to create the ZIP archive.

```bash
taria git clone https://github.com/USER/PROJECT.git
```

SSH URLs are supported too:

```bash
taria git clone git@github.com:USER/PROJECT.git
```

The command clones the repository into a folder named after the repository and creates a ZIP archive beside it. You can choose a destination folder with `--directory` or skip the ZIP with `--no-zip`.

Taria does not ask you to install Git yourself and does not run the downloaded project.

To download our project, you must write in ubuntu/debian

```bash

sudo apt update && sudo apt list --upgradable

sudo apt install taria -y
```
To download our project, you must write in fedora/opensuse

```bash
sudo dnf update

sudo curl -fsSL https://raw.githubusercontent.com/adebe9875-collab/Taria/main/taria.repo -o /etc/yum.repos.d/taria.repo
sudo dnf install -y taria
