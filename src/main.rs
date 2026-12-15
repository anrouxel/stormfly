use std::{convert::Infallible, error::Error, sync::Arc, time::Duration};

#[cfg(target_os = "linux")]
use auto_launch::LinuxLaunchMode;
#[cfg(target_os = "windows")]
use auto_launch::WindowsEnableMode;
use auto_launch::{AutoLaunch, AutoLaunchBuilder};
use clap::{Parser, Subcommand};
use rama::{
    Layer, Service,
    dns::client::DnsConnector,
    graceful::Scope,
    http::{
        Body, Response, StatusCode,
        client::{
            EasyHttpWebClient, HttpConnectorLayer,
            proxy::layer::HttpConnectProxyConnector,
        },
        layer::{
            remove_header::{RemoveRequestHeaderLayer, RemoveResponseHeaderLayer},
            trace::TraceLayer,
            upgrade::{EagerHttpProxyConnector, UpgradeLayer},
        },
        matcher::MethodMatcher,
        server::HttpServer,
    },
    js::pac::{FetchPacScript, PacScriptCacheLayer},
    layer::{ConsumeErrLayer, timeout::TimeoutLayer},
    net::{
        client::{MaybeProxiedConnector, ProxiedRoute, ProxyRoutesConnector},
        proxy::IoForwardService,
    },
    service::service_fn,
    tcp::{client::service::TcpConnector, posted_recv::PostedRecvLayer, server::TcpListener},
};
use tracing::{error, info};

#[cfg(not(target_os = "windows"))]
use rama::js::pac::{PacProxyRoutesLayer, PacResolver};
#[cfg(not(target_os = "windows"))]
use rama::net::uri::Uri;
#[cfg(target_os = "windows")]
use rama::{js::pac::SystemPacProxy, net::client::SystemProxyLayer};

#[derive(Debug, Parser)]
struct Cli {
    #[command(flatten)]
    verbosity: clap_verbosity_flag::Verbosity,
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Configure launch at user login
    Autostart {
        #[command(subcommand)]
        action: AutostartAction,
    },
}

#[derive(Debug, Subcommand)]
enum AutostartAction {
    /// Enable launch at login
    Enable,
    /// Disable launch at login
    Disable,
    /// Show whether launch at login is enabled
    Status,
}

fn build_auto_launch() -> Result<AutoLaunch, Box<dyn Error + Send + Sync>> {
    let app_path = std::env::current_exe()?.to_string_lossy().into_owned();

    let mut builder = AutoLaunchBuilder::new();
    builder.set_app_name("Stormfly").set_app_path(&app_path);

    #[cfg(target_os = "linux")]
    builder.set_linux_launch_mode(LinuxLaunchMode::Systemd);
    #[cfg(target_os = "windows")]
    builder.set_windows_enable_mode(WindowsEnableMode::CurrentUser);

    Ok(builder.build()?)
}

fn handle_autostart(
    command: Option<Command>,
) -> Result<bool, Box<dyn Error + Send + Sync>> {
    let Some(Command::Autostart { action }) = command else {
        return Ok(false);
    };

    let auto_launch = build_auto_launch()?;
    match action {
        AutostartAction::Enable => {
            auto_launch.enable()?;
            println!("Stormfly will start automatically at login.");
        }
        AutostartAction::Disable => {
            auto_launch.disable()?;
            println!("Stormfly will no longer start automatically at login.");
        }
        AutostartAction::Status => {
            let status = if auto_launch.is_enabled()? {
                "enabled"
            } else {
                "disabled"
            };
            println!("Stormfly autostart is {status}.");
        }
    }

    Ok(true)
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error + Send + Sync>> {
    let cli = Cli::parse();
    tracing_subscriber::fmt()
        .with_max_level(cli.verbosity)
        .init();
    info!("Hello, world!");

    if handle_autostart(cli.command)? {
        return Ok(());
    }

    let scope = Scope::new()
        .with_default_signal()
        .with_grace(Duration::from_secs(30));
    Ok(())
}
