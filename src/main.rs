mod backend;
mod github;
mod logging;
mod updater;

use anyhow::{Context, Result, bail};
use clap::{Parser, Subcommand, ValueEnum};
use std::process::ExitCode;

const GITHUB_REPOSITORY: &str = "adebe9875-collab/Taria";

#[derive(Debug, Clone, Copy, ValueEnum)]
enum Source {
    Apt,
    Snap,
    Pacman,
    Dnf,
    Dpkg,
    Github,
    All,
}

#[derive(Parser, Debug)]
#[command(
    name = "taria",
    version,
    about = "Taria — terminal-native package manager",
    long_about = "Taria manages Linux packages through available native package managers and searches GitHub for project information."
)]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// Search APT, Snap, Pacman, DNF and GitHub
    #[command(visible_alias = "s")]
    Search {
        query: String,
        #[arg(long, value_enum, default_value = "all")]
        source: Source,
    },
    /// Install a package (alias: i)
    #[command(visible_alias = "i")]
    Install {
        package: String,
        #[arg(long, value_enum)]
        source: Option<Source>,
    },
    /// Remove a package (alias: r)
    #[command(visible_alias = "r")]
    Remove {
        package: String,
        #[arg(long, value_enum)]
        source: Option<Source>,
        #[arg(long)]
        purge: bool,
    },
    /// Show package details
    Info {
        package: String,
        #[arg(long, value_enum, default_value = "apt")]
        source: Source,
    },
    /// List installed packages
    #[command(visible_alias = "ls")]
    List {
        #[arg(long, value_enum, default_value = "all")]
        source: Source,
    },
    /// Refresh package metadata
    #[command(visible_alias = "u")]
    Update {
        #[arg(long, value_enum, default_value = "all")]
        source: Source,
    },
    /// Upgrade installed packages
    #[command(visible_alias = "up")]
    Upgrade {
        #[arg(long, value_enum, default_value = "all")]
        source: Source,
        #[arg(long, help = "Use the distribution's full-upgrade operation")]
        full: bool,
    },
    /// Diagnose package managers and check Taria's GitHub release
    Doctor,
    /// Search the Taria GitHub issue tracker for a related report
    Report { message: String },
    /// Clone a Git repository and create a ZIP archive
    Git {
        #[command(subcommand)]
        command: GitCommands,
    },
    /// Check for or install a verified Taria update from GitHub Releases
    #[command(name = "self-update", visible_alias = "selfupdate")]
    SelfUpdate {
        #[arg(long, help = "Only check; do not replace the executable")]
        check: bool,
    },
}

#[derive(Subcommand, Debug)]
enum GitCommands {
    /// Clone a repository (HTTPS or SSH) and archive the downloaded project
    Clone {
        repository: String,
        #[arg(short, long)]
        directory: Option<String>,
        #[arg(long, help = "Keep the clone but do not create a ZIP archive")]
        no_zip: bool,
    },
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            let message = format!("{error:#}");
            eprintln!("\nTaria error: {message}");
            logging::record_error(&message);

            // Keep failures offline and predictable. Network diagnostics are opt-in.
            eprintln!("Local error log: {}", logging::log_path().display());
            eprintln!("For an online issue search, run: taria report \"short description\"");
            eprintln!("To check for updates, run: taria self-update --check");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<()> {
    let cli = Cli::parse();
    let Some(command) = cli.command else {
        println!(
            "Taria {} — terminal package manager",
            env!("CARGO_PKG_VERSION")
        );
        println!("Try 'taria help' or 'taria search firefox'.");
        return Ok(());
    };

    match command {
        Commands::Search { query, source } => search(&query, source),
        Commands::Install { package, source } => install(&package, source),
        Commands::Remove {
            package,
            source,
            purge,
        } => remove(&package, source, purge),
        Commands::Info { package, source } => backend::show_info(source, &package),
        Commands::List { source } => backend::list_installed(source),
        Commands::Update { source } => backend::refresh(source),
        Commands::Upgrade { source, full } => backend::upgrade(source, full),
        Commands::Doctor => doctor(),
        Commands::Report { message } => github::search_issues(GITHUB_REPOSITORY, &message),
        Commands::Git {
            command:
                GitCommands::Clone {
                    repository,
                    directory,
                    no_zip,
                },
        } => git_clone(&repository, directory.as_deref(), no_zip),
        Commands::SelfUpdate { check } => updater::self_update(GITHUB_REPOSITORY, check),
    }
}

fn search(query: &str, source: Source) -> Result<()> {
    if query.trim().is_empty() {
        bail!("search text cannot be empty");
    }

    println!("Searching for '{query}'...\n");
    let mut found = 0usize;
    let strict = !matches!(source, Source::All);

    if matches!(source, Source::All | Source::Apt) && backend::available(backend::Manager::Apt) {
        collect_search(
            &mut found,
            "APT",
            backend::search(backend::Manager::Apt, query),
            strict,
        )?;
    }
    if matches!(source, Source::All | Source::Snap) && backend::available(backend::Manager::Snap) {
        collect_search(
            &mut found,
            "Snap",
            backend::search(backend::Manager::Snap, query),
            strict,
        )?;
    }
    if matches!(source, Source::All | Source::Dnf) && backend::available(backend::Manager::Dnf) {
        collect_search(
            &mut found,
            "DNF",
            backend::search(backend::Manager::Dnf, query),
            strict,
        )?;
    }

    if matches!(source, Source::All | Source::Pacman)
        && backend::available(backend::Manager::Pacman)
    {
        collect_search(
            &mut found,
            "Pacman",
            backend::search(backend::Manager::Pacman, query),
            strict,
        )?;
    }
    if matches!(source, Source::All | Source::Github) {
        collect_search(
            &mut found,
            "GitHub",
            github::search_repositories(query),
            strict,
        )?;
    }

    if found == 0 {
        println!("No matching packages or GitHub repositories were found.");
    } else {
        println!("\n{found} result(s).");
    }
    Ok(())
}

fn collect_search(
    total: &mut usize,
    label: &str,
    result: Result<usize>,
    strict: bool,
) -> Result<()> {
    match result {
        Ok(count) => *total += count,
        Err(error) if strict => return Err(error),
        Err(error) => eprintln!("{label} search unavailable: {error:#}"),
    }
    Ok(())
}

fn install(package: &str, source: Option<Source>) -> Result<()> {
    // Resolve the source first: a DPKG argument is a filesystem path, not a
    // package name, and valid paths may contain spaces.
    // Handle every explicit source. A guarded match arm is not considered
    // exhaustive by Rust, so keep the All/None prompt as a separate arm.
    let selected = match source {
        Some(Source::Apt) => Source::Apt,
        Some(Source::Snap) => Source::Snap,
        Some(Source::Pacman) => Source::Pacman,
        Some(Source::Dnf) => Source::Dnf,
        Some(Source::Dpkg) => Source::Dpkg,
        Some(Source::Github) => Source::Github,
        Some(Source::All) | None => prompt_install_source(package)?,
    };
    if matches!(selected, Source::Dpkg) {
        return backend::install_deb(package);
    }
    validate_package_name(package)?;
    match selected {
        Source::Apt => backend::install(backend::Manager::Apt, package),
        Source::Snap => backend::install(backend::Manager::Snap, package),
        Source::Pacman => backend::install(backend::Manager::Pacman, package),
        Source::Dnf => backend::install(backend::Manager::Dnf, package),
        Source::Dpkg => unreachable!("DPKG installation is handled as a file path above"),
        Source::Github => {
            println!(
                "GitHub source selected. Search results are discovery only; choose a repository URL and clone it with:"
            );
            github::search_repositories(package)?;
            println!("Then run: taria git clone <HTTPS-or-SSH-repository-url>");
            Ok(())
        }
        Source::All => unreachable!(),
    }
}

fn remove(package: &str, source: Option<Source>, purge: bool) -> Result<()> {
    validate_package_name(package)?;
    let manager = match source {
        Some(Source::Apt) => backend::Manager::Apt,
        Some(Source::Snap) => backend::Manager::Snap,
        Some(Source::Pacman) => backend::Manager::Pacman,
        Some(Source::Dnf) => backend::Manager::Dnf,
        Some(Source::Dpkg) => bail!(
            "DPKG removal requires a local package name; use --source apt for managed removal."
        ),
        Some(Source::Github) => bail!("GitHub source is not a system package manager."),
        Some(Source::All) | None => backend::detect_installed_manager(package).context(
            "package is not installed by a supported manager; use --source to select one",
        )?,
    };
    backend::remove(manager, package, purge)
}

fn validate_package_name(name: &str) -> Result<()> {
    if name.is_empty() || name.len() > 200 {
        bail!("package name is empty or too long");
    }
    if name.starts_with('-') || name.chars().any(|c| c.is_control() || c.is_whitespace()) {
        bail!("invalid package name: {name:?}");
    }
    Ok(())
}

fn doctor() -> Result<()> {
    println!("Taria system diagnosis\n======================");
    println!("Version: {}", env!("CARGO_PKG_VERSION"));
    println!("OS: {}", backend::os_description());
    for manager in [
        backend::Manager::Apt,
        backend::Manager::Snap,
        backend::Manager::Pacman,
        backend::Manager::Dnf,
    ] {
        let status = if backend::available(manager) {
            "available"
        } else {
            "not available"
        };
        println!("{}: {status}", manager.label());
    }
    println!("Logs: {}", logging::log_path().display());
    println!();

    match updater::check_latest(GITHUB_REPOSITORY) {
        Ok(Some(version)) => println!(
            "GitHub: Taria {version} is available (current: {}). Run 'sudo taria self-update' after reviewing the release.",
            env!("CARGO_PKG_VERSION")
        ),
        Ok(None) => println!("GitHub: no newer stable release found."),
        Err(error) => println!("GitHub: update check unavailable: {error:#}"),
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::validate_package_name;

    #[test]
    fn accepts_normal_package_names() {
        assert!(validate_package_name("firefox").is_ok());
        assert!(validate_package_name("libssl3:amd64").is_ok());
        assert!(validate_package_name("foo-bar_1.2").is_ok());
    }

    #[test]
    fn rejects_empty_or_option_like_names() {
        assert!(validate_package_name("").is_err());
        assert!(validate_package_name("-y").is_err());
        assert!(validate_package_name("bad name").is_err());
        assert!(validate_package_name("bad\nname").is_err());
    }
}

fn prompt_install_source(package: &str) -> Result<Source> {
    use std::io::{self, Write};
    println!("Choose a download source for '{package}':");
    println!("  1) Snap");
    println!("  2) GitHub (find a repository, then clone it)");
    println!("  3) Pacman");
    println!("  4) APT");
    println!("  5) DPKG (local .deb file only)");
    println!("  6) DNF (Fedora / RPM)");
    print!("Select [1-6]: ");
    io::stdout()
        .flush()
        .context("could not write source menu")?;
    let mut choice = String::new();
    io::stdin()
        .read_line(&mut choice)
        .context("could not read source choice")?;
    match choice.trim() {
        "1" => Ok(Source::Snap),
        "2" => Ok(Source::Github),
        "3" => Ok(Source::Pacman),
        "4" => Ok(Source::Apt),
        "5" => Ok(Source::Dpkg),
        "6" => Ok(Source::Dnf),
        _ => bail!("invalid source selection; no download was started"),
    }
}

fn command_exists(name: &str) -> bool {
    std::env::var_os("PATH")
        .map(|path| std::env::split_paths(&path).any(|dir| dir.join(name).is_file()))
        .unwrap_or(false)
}

fn run_with_admin(program: &str, args: &[&str]) -> Result<()> {
    #[cfg(target_os = "linux")]
    let is_root = unsafe { libc::geteuid() == 0 };
    #[cfg(not(target_os = "linux"))]
    let is_root = false;

    let status = if is_root {
        std::process::Command::new(program)
            .args(args)
            .status()
            .with_context(|| format!("could not start {program}"))?
    } else {
        let admin = if command_exists("doas") {
            "doas"
        } else if command_exists("sudo") {
            "sudo"
        } else {
            bail!("install sudo or doas to let Taria install missing dependencies")
        };
        std::process::Command::new(admin)
            .arg(program)
            .args(args)
            .status()
            .with_context(|| format!("could not start {admin}"))?
    };
    if !status.success() {
        bail!("dependency installation failed: {program} exited with {status}");
    }
    Ok(())
}

fn ensure_command(name: &str) -> Result<()> {
    if command_exists(name) {
        return Ok(());
    }

    println!("{name} is missing. Taria will try to install it automatically.");
    let managers: &[(&str, &[&str])] = match name {
        "git" => &[
            ("apt-get", &["install", "-y", "git"]),
            ("pacman", &["-S", "--needed", "--noconfirm", "git"]),
            ("dnf", &["install", "-y", "git"]),
            ("zypper", &["--non-interactive", "install", "git"]),
            ("apk", &["add", "git"]),
        ],
        "python3" => &[
            ("apt-get", &["install", "-y", "python3"]),
            ("pacman", &["-S", "--needed", "--noconfirm", "python"]),
            ("dnf", &["install", "-y", "python3"]),
            ("zypper", &["--non-interactive", "install", "python3"]),
            ("apk", &["add", "python3"]),
        ],
        _ => bail!("Taria does not know how to install the missing dependency: {name}"),
    };

    let manager = managers
        .iter()
        .find(|(program, _)| command_exists(program))
        .ok_or_else(|| anyhow::anyhow!("no supported package manager found to install {name}"))?;
    if manager.0 == "apt-get" {
        run_with_admin("apt-get", &["update"])?;
    }
    run_with_admin(manager.0, manager.1)?;
    if !command_exists(name) {
        bail!("{name} installation finished, but the command is still unavailable");
    }
    println!("{name} is ready.");
    Ok(())
}

fn git_clone(repository: &str, directory: Option<&str>, no_zip: bool) -> Result<()> {
    use std::path::{Path, PathBuf};
    if repository.trim().is_empty()
        || repository
            .chars()
            .any(|c| c.is_control() || c.is_whitespace())
        || !(repository.starts_with("https://")
            || repository.starts_with("ssh://")
            || repository.starts_with("git@"))
    {
        bail!("repository must be an HTTPS, SSH, or git@host:path URL");
    }

    let default_name = repository
        .trim_end_matches('/')
        .rsplit(|c| c == '/' || c == ':')
        .next()
        .unwrap_or("repository")
        .trim_end_matches(".git");
    let target = directory
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(default_name));
    if target.exists() {
        bail!("destination already exists: {}", target.display());
    }
    let mut archive_name = target.as_os_str().to_os_string();
    archive_name.push(".zip");
    let archive = Path::new(&archive_name);
    if !no_zip && archive.exists() {
        bail!("ZIP destination already exists: {}", archive.display());
    }

    println!("Cloning {repository} into {} ...", target.display());
    ensure_command("git")?;
    ensure_command("python3")?;

    let status = std::process::Command::new("git")
        .args(["clone", "--", repository])
        .arg(&target)
        .status()
        .context("Git is not installed or could not be started")?;
    if !status.success() {
        bail!("git clone failed with status {status}");
    }

    if !no_zip {
        let script = "import pathlib,sys,zipfile\nroot=pathlib.Path(sys.argv[1]).resolve()\nout=pathlib.Path(sys.argv[2]).resolve()\nwith zipfile.ZipFile(out,'w',zipfile.ZIP_DEFLATED) as z:\n  for p in root.rglob('*'):\n    if p.is_file() and '.git' not in p.parts:\n      z.write(p,p.relative_to(root.parent))\n";
        let status = std::process::Command::new("python3")
            .arg("-c")
            .arg(script)
            .arg(&target)
            .arg(&archive)
            .status()
            .context("Python 3 is required to create the ZIP archive")?;
        if !status.success() {
            bail!("clone succeeded, but ZIP creation failed");
        }
        println!("ZIP archive created: {}", archive.display());
    }
    println!("Repository cloned successfully: {}", target.display());
    Ok(())
}
