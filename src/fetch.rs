//! Fetch changes in the repo clone

use anyhow::Context;
use gix::progress;
use gix::refspec;
use gix::remote::{Direction, ref_map};

pub fn fetch_repo(repo: &gix::Repository) -> anyhow::Result<()> {
    // Set git remote
    let remote = repo
        .find_fetch_remote(None)
        .context("Failed to find Git remote")?;

    // Configure fetch refspecs
    let mut ref_options = ref_map::Options::default();
    ref_options.extra_refspecs.push(
        refspec::parse(
            "+refs/heads/*:refs/heads/*".into(),
            refspec::parse::Operation::Fetch,
        )
        .map_err(|error| anyhow::anyhow!("Failed to parse fetch refspec: {error}"))?
        .into(),
    );

    // Fetch changes
    remote
        .connect(Direction::Fetch)
        .context("Failed to connect to Git remote")?
        .prepare_fetch(progress::Discard, ref_options)
        .context("Failed to prepare Git fetch")?
        .receive(progress::Discard, &|| false)
        .context("Failed to fetch Git repository")?;

    Ok(())
}
