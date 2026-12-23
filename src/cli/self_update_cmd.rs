use anyhow::Result;
use clap::Subcommand;
use self_update::{backends::github, cargo_crate_version};

#[derive(Debug, Subcommand)]
pub enum SelfUpdateAction {
    Check,
}

pub async fn execute(action: Option<SelfUpdateAction>) -> Result<()> {
    let updater = github::Update::configure()
        .repo_owner("anrouxel")
        .repo_name("stormfly")
        .bin_name("stormfly")
        .show_download_progress(true)
        .current_version(cargo_crate_version!())
        .build_async()?;
    match action {
        Some(SelfUpdateAction::Check) => match updater.is_update_available_async().await? {
            Some(release) => {
                println!(
                    "Update available: {} -> {}",
                    cargo_crate_version!(),
                    release.version()
                );
                println!("Run `stormfly self-update` to update.");
            }
            None => println!("No update available."),
        },
        _ => {
            let status = updater.update_async().await?;
            if status.is_updated() {
                println!("Updated to version {}", status.version());
            } else {
                println!("Already up to date.");
            }
        }
    }
    Ok(())
}
