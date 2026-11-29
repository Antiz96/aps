//! APS - AUR Pattern Searcher

use clap::{CommandFactory, Parser};
use std::process;

mod args;
mod fetch;
mod pkgbases;
mod results;
mod scan;
mod validate;

fn main() {
    // Parse arguments
    let args = args::Args::parse();

    // Generate shell completions if the `completion` subcommand is passed
    if let Some(args::Commands::Completion { shell }) = args.command {
        args::print_completions(shell, &mut args::Args::command());
        return;
    }

    // Generate the man page if the `manual` subcommand is passed
    if let Some(args::Commands::Manual) = args.command {
        args::print_manual().unwrap_or_else(|error| {
            eprintln!("Error: {error:?}");
            process::exit(99);
        });
        return;
    }

    // Validate and set repo
    let repo = validate::validate_repo(&args.repo).unwrap_or_else(|error| {
        eprintln!("Error: {error:?}");
        process::exit(3);
    });

    // Validate and set patterns
    let patterns = validate::validate_patterns(&args.patterns).unwrap_or_else(|error| {
        eprintln!("Error: {error:?}");
        process::exit(4);
    });

    // Validate and set pkgbases
    let (mut pkgbases, needs_download) = validate::validate_pkgbases(&args.pkgbases)
        .unwrap_or_else(|error| {
            eprintln!("Error: {error:?}");
            process::exit(5);
        });

    // Fetch new changes in the repo and download / refresh pkgbases list if the -f / --fetch option is passed
    if args.fetch {
        println!("Fetching new changes from the remote repository...\n");
        fetch::fetch_repo(&repo).unwrap_or_else(|error| {
            eprintln!("Error: {error:?}");
            process::exit(6);
        });
    }

    // Fetch (or refresh) the list of current AUR pkgbases if the -R / --refresh-pkgbases option is passed
    // or if the provided list of pkgbases is non-existing / empty
    if args.refresh_pkgbases || needs_download {
        println!("Fetching AUR pkgbases list...\n");
        pkgbases = pkgbases::download_pkgbases(&args.pkgbases).unwrap_or_else(|error| {
            eprintln!("Error: {error:?}");
            process::exit(7);
        });
    }

    // Scan repo for matching patterns
    println!("Scanning repository for matching patterns...\n");
    let matches =
        scan::scan_repo(&repo, &args.repo, &pkgbases, &patterns).unwrap_or_else(|error| {
            eprintln!("Error: {error:?}");
            process::exit(8);
        });

    // Print scan results summary
    println!("Results summary:\n");
    results::summary_results(&patterns, &matches);

    // Print scan detailed summary
    println!("\nDetailed results:\n");
    results::detailed_results(&patterns, &matches);
}
