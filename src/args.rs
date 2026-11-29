//! Arguments definition and shell completion & man page generation

use anyhow::Context;
use clap::{Command, CommandFactory, Parser};
use clap_complete::{Generator, Shell, generate};
use clap_mangen::Man;
use clap_mangen::roff::{Roff, bold, roman};
use std::io;
use std::path::PathBuf;

// Arguments and help message
#[derive(Parser)]
#[command(
    author,
    version,
    about = "A fast and powerful patterns searcher for AUR packages sources.",
    long_about = "A fast and powerful patterns searcher for AUR packages sources.

Run the `aps` command to search for given patterns in AUR packages sources.

It requires a clone of the AUR GitHub mirror.
A bare clone is recommended for optimal scanning performance: `git clone --bare https://github.com/archlinux/aur.git`.

Search patterns are read from a given file, one pattern per line.
It supports wildcard (`*`) expansion. Lines starting with `#` are ignored.

You can optionally provide a specific list of `pkgbases` to search patterns for.
Otherwise, `aps` searches through every `pkgbases` by default.",
    after_help = "For more information, see the aps(1) man page.",
    help_template = "{about}

{all-args} {after-help}"
)]
pub struct Args {
    #[arg(
        short = 'r',
        long,
        help = "Path to the AUR GitHub mirror clone",
        value_name = "PATH",
        default_value = "aur.git"
    )]
    pub repo: PathBuf,

    #[arg(
        short = 'p',
        long,
        help = "Path to the patterns list to search for",
        value_name = "PATH",
        default_value = "patterns.txt"
    )]
    pub patterns: PathBuf,

    #[arg(
        short = 'P',
        long,
        help = "Path to the pkgbases list to search patterns for",
        value_name = "PATH",
        default_value = "pkgbases.txt"
    )]
    pub pkgbases: PathBuf,

    #[arg(
        short = 'f',
        long,
        help = "Fetch new changes in the AUR repo clone before searching for patterns"
    )]
    pub fetch: bool,

    #[arg(
        short = 'R',
        long,
        help = "Refresh the pkgbases list with the full list of the current AUR pkgbases before searching for patterns,\nthis option overwrites the pkgbases list file if it already exists"
    )]
    pub refresh_pkgbases: bool,

    #[arg(
        long,
        help = "Generate shell completion for the specified shell",
        value_name = "SHELL",
        value_enum
    )]
    pub completion: Option<Shell>,

    #[arg(long, help = "Generate the man page")]
    pub manual: bool,
}

// Print shell completions
pub fn print_completions<G: Generator>(generator: G, cmd: &mut Command) {
    generate(
        generator,
        cmd,
        cmd.get_name().to_string(),
        &mut io::stdout(),
    );
}

// Print man page with customized sections ordering and content
pub fn print_manual() -> anyhow::Result<()> {
    let man = Man::new(Args::command())
        .title("aps")
        .section("1")
        .date(r"\&") // Empty place holder for the date, it doesn't bring much value and may be a source of non-determinism
        .manual("APS Manual");
    let mut roff = Roff::default();
    let mut stdout = io::stdout();

    // Title
    man.render_title(&mut stdout)
        .context("Failed to render man page title")?;

    // Name
    man.render_name_section(&mut stdout)
        .context("Failed to render man page name section")?;

    // Description
    man.render_description_section(&mut stdout)
        .context("Failed to render man page description section")?;

    // Synopsis
    roff.control("SH", ["SYNOPSIS"]);
    roff.text([roman("aps [OPTIONS]")]);
    roff.to_writer(&mut stdout)
        .context("Failed to render man page synopsis section")?;
    roff = Roff::default();

    // Options
    man.render_options_section(&mut stdout)
        .context("Failed to render man page options section")?;

    // Exit status
    roff.control("SH", ["EXIT STATUS"]);
    for (code, description) in [
        ("0", "OK"),
        (
            "3",
            "Failed to access the repository or the directory isn't a Git repository",
        ),
        (
            "4",
            "Failed to access the patterns file or it contains no data",
        ),
        ("5", "Failed to access the pkgbases file"),
        ("6", "Failed to fetch new changes in the repository"),
        ("7", "Failed to download the current AUR pkgbases list"),
        (
            "8",
            "Failed to scan the repository when searching for patterns",
        ),
        ("99", "Failed to generate the man page"),
    ] {
        roff.control("TP", []);
        roff.text([bold(code)]);
        roff.text([roman(description)]);
    }
    roff.to_writer(&mut stdout)
        .context("Failed to render man page exit status section")?;
    roff = Roff::default();

    // Bugs
    roff.control("SH", ["BUGS"]);
    roff.text([roman(
        "Please report bugs at <https://github.com/Antiz96/aps/issues>",
    )]);
    roff.to_writer(&mut stdout)
        .context("Failed to render man page bug section")?;

    // Author
    man.render_authors_section(&mut stdout)
        .context("Failed to render man page authors section")?;

    Ok(())
}
