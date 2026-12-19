use std::{fs, path::PathBuf, time::Duration};

use clap::{Parser, ValueEnum};
use rama::{
    Layer,
    dns::client::{HickoryDnsResolver, hickory::resolver::config::ResolverOpts},
    http::{client::EasyHttpWebClient, layer::uri::FileUriLayer},
    js::{
        JsBackend,
        pac::{FetchPacScript, PacEnv, PacResolver, PacUrlSanitize},
    },
    net::uri::Uri,
};
use tracing::info;
use url::Url;

#[derive(Debug, Parser)]
struct Cli {
    #[command(flatten)]
    verbosity: clap_verbosity_flag::Verbosity,

    #[arg(long, value_name = "PATH", help = "Path to the PAC file")]
    pac_path: PathBuf,

    #[arg(long, value_enum, default_value_t = JsBackendArg::Native)]
    backend: JsBackendArg,
}

#[derive(Debug, Clone, Copy, Default, ValueEnum)]
enum JsBackendArg {
    #[default]
    Native,
    Cranelift,
    Boa,
    #[value(name = "quickjs")]
    QuickJs,
}

impl From<JsBackendArg> for JsBackend {
    fn from(value: JsBackendArg) -> Self {
        match value {
            JsBackendArg::Native => Self::Native,
            JsBackendArg::Cranelift => Self::Cranelift,
            JsBackendArg::Boa => Self::Boa,
            JsBackendArg::QuickJs => Self::QuickJs,
        }
    }
}

#[tokio::main]
async fn main() {
    let cli = Cli::parse();
    tracing_subscriber::fmt()
        .with_max_level(cli.verbosity)
        .init();
    info!("Hello, world!");

    let pac_path = fs::canonicalize(&cli.pac_path).expect("Failed to canonicalize PAC file path");
    let pac_uri: Uri = Url::from_file_path(pac_path)
        .unwrap()
        .as_str()
        .parse()
        .unwrap();

    let fetch_client = FileUriLayer::new().into_layer(EasyHttpWebClient::default());

    let provider = FetchPacScript::new(fetch_client);

    let mut dns_options = ResolverOpts::default();
    dns_options.positive_max_ttl = Some(Duration::from_secs(60));
    dns_options.negative_min_ttl = Some(Duration::from_secs(10));
    dns_options.negative_max_ttl = Some(Duration::from_secs(10));
    let dns_resolver = HickoryDnsResolver::try_new_system_with_options(dns_options).unwrap();

    let env = PacEnv::default().with_dns_resolver(dns_resolver);
    let resolver = PacResolver::builder()
        .with_backend(cli.backend.into())
        .without_execution_time_limit()
        .with_env(env)
        .with_sanitize(PacUrlSanitize::All)
        .build(provider, pac_uri)
        .unwrap();

    for _ in 0..5 {
        for url in [
            "https://google.com",
            "https://github.com",
            "https://www.google.com",
        ] {
            let uri: Uri = url.parse().unwrap();
            let start = std::time::Instant::now();

            let directive = resolver.find_proxy(&uri).await.unwrap();

            info!(
                "Evaluation of {} took {:?}: {:?}",
                uri,
                start.elapsed(),
                directive
            );
        }
    }
}
