use clap::Parser;
use i18n_embed::{
    DesktopLanguageRequester, LanguageLoader, fluent::{FluentLanguageLoader, fluent_language_loader},
};
use i18n_embed_fl::fl;
use rust_embed::RustEmbed;
use tracing::info;

#[derive(RustEmbed)]
#[folder = "i18n/"]
struct Localizations;

#[derive(Debug, Parser)]
#[command(version, about, long_about = None)]
struct Cli {
    #[command(flatten)]
    verbosity: clap_verbosity_flag::Verbosity,
}

fn init_i18n() -> Result<FluentLanguageLoader, Box<dyn std::error::Error>> {
    let loader: FluentLanguageLoader = fluent_language_loader!();

    let requested_languages = DesktopLanguageRequester::requested_languages();

    i18n_embed::select(
        &loader,
        &Localizations,
        &requested_languages,
    )?;

    Ok(loader)
}

#[tokio::main]
async fn main() {
    let loader = init_i18n().expect("Failed to initialize i18n");

    let cli = Cli::parse();
    tracing_subscriber::fmt()
        .with_max_level(cli.verbosity)
        .init();
    
    info!("{}", fl!(loader, "hello-world"));
}
