use std::{
    convert::Infallible,
    error::Error,
    net::SocketAddr,
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
    time::Duration,
};

#[cfg(target_os = "linux")]
use auto_launch::LinuxLaunchMode;
#[cfg(target_os = "windows")]
use auto_launch::WindowsEnableMode;
use auto_launch::{AutoLaunch, AutoLaunchBuilder};
use clap::{Parser, Subcommand};
use rama::{
    Layer, Service,
    error::BoxError,
    graceful::Scope,
    http::{
        Body, BodyLimitLayer, Request, Response, StatusCode,
        client::{EasyHttpWebClient, ProxyConnector},
        layer::{
            follow_redirect::{FollowRedirectLayer, policy::Limited},
            remove_header::{RemoveRequestHeaderLayer, RemoveResponseHeaderLayer},
            trace::TraceLayer,
            upgrade::{EagerHttpProxyConnector, UpgradeLayer},
        },
        matcher::MethodMatcher,
        server::HttpServer,
    },
    js::pac::{FetchPacScript, PacScriptCacheLayer, SystemPacProxy, SystemPacResolver},
    layer::{ConsumeErrLayer, timeout::TimeoutLayer},
    net::uri::Uri,
    net::{
        client::{ProxyRoutesLayer, SystemProxyConfig, SystemProxyLayer},
        proxy::IoForwardService,
    },
    service::service_fn,
    tcp::server::TcpListener,
    utils::octets::mib,
};
use tracing::{error, info};

#[derive(Debug, Parser)]
struct Cli {
    /// Address the proxy listens on
    #[arg(short, long, env = "STORMFLY_LISTEN", default_value = "127.0.0.1:3128")]
    listen: SocketAddr,
    /// PAC script URL used to pick the upstream proxy (defaults to the OS settings)
    #[arg(long, env = "WSL_PAC_URL")]
    pac: Option<Uri>,
    /// Number of worker threads evaluating the PAC script concurrently
    #[arg(long, env = "STORMFLY_PAC_WORKERS", default_value_t = 4)]
    pac_workers: usize,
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

fn handle_autostart(command: Option<Command>) -> Result<bool, Box<dyn Error + Send + Sync>> {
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

    run(cli.listen, cli.pac, cli.pac_workers).await
}

/// Round-robins over several PAC resolvers: each one evaluates the script on its
/// own worker thread, so concurrent requests don't queue behind a single one.
#[derive(Clone)]
struct PacPool {
    resolvers: Arc<[SystemPacProxy]>,
    next: Arc<AtomicUsize>,
}

impl PacPool {
    /// The PAC script is fetched directly: going through the proxy to get its
    /// own policy could recurse.
    fn new(workers: usize) -> Self {
        let provider = || {
            let fetch_client = (
                TimeoutLayer::new(Duration::from_secs(30)),
                FollowRedirectLayer::with_policy(Limited::new(10)),
            )
                .into_layer(EasyHttpWebClient::default());
            PacScriptCacheLayer::new().into_layer(FetchPacScript::new(fetch_client))
        };
        Self {
            resolvers: (0..workers.max(1))
                .map(|_| SystemPacProxy::new(provider()))
                .collect(),
            next: Arc::default(),
        }
    }
}

impl Service<Uri> for PacPool {
    type Output = SystemPacResolver;
    type Error = BoxError;

    async fn serve(&self, script_uri: Uri) -> Result<Self::Output, Self::Error> {
        let index = self.next.fetch_add(1, Ordering::Relaxed) % self.resolvers.len();
        self.resolvers[index].serve(script_uri).await
    }
}

/// Resolves the upstream proxy from the PAC script, or from the OS settings.
fn system_proxy_layer(pool: PacPool, pac: Option<Uri>) -> SystemProxyLayer<PacPool> {
    let layer = match pac {
        Some(uri) => SystemProxyLayer::from_cached(SystemProxyConfig::default().with_pac_uri(uri))
            .with_config_refresh(false),
        None => SystemProxyLayer::new(),
    };
    layer.with_pac_service(pool)
}

async fn run(
    listen: SocketAddr,
    pac: Option<Uri>,
    pac_workers: usize,
) -> Result<(), Box<dyn Error + Send + Sync>> {
    let scope = Scope::new()
        .with_default_signal()
        .with_grace(Duration::from_secs(30));

    let weak_scope = scope.clone_weak();
    let listener = TcpListener::build(weak_scope.clone())
        .bind_address(listen)
        .await?;
    info!("Stormfly proxy listening on {listen}");

    scope.spawn_task(async move {
        // Upstream proxy comes from the OS settings (including PAC scripts).
        let pool = PacPool::new(pac_workers);
        let proxies = ProxyConnector::default_with_scope::<Body>(weak_scope.clone());
        let connector = EasyHttpWebClient::connector_builder(weak_scope.clone())
            .with_default_transport_connector()
            .with_default_dns_connector()
            .with_proxy_support(proxies)
            .build_connector();
        let connector = (
            TimeoutLayer::new(Duration::from_secs(30)),
            system_proxy_layer(pool.clone(), pac.clone()).into_connect_layer(),
            ProxyRoutesLayer::new(),
        )
            .into_layer(connector);
        let connect =
            EagerHttpProxyConnector::new(connector, IoForwardService::new(weak_scope.clone()));

        let client = Arc::new(
            (system_proxy_layer(pool, pac), ProxyRoutesLayer::new()).into_layer(
                EasyHttpWebClient::default_using_proxies(
                    weak_scope.clone(),
                    ProxyConnector::default_with_scope(weak_scope.clone()),
                ),
            ),
        );

        let http_service = HttpServer::auto(weak_scope.clone()).service(
            (
                TraceLayer::new_for_http(),
                ConsumeErrLayer::default(),
                UpgradeLayer::new(weak_scope.clone(), MethodMatcher::CONNECT, connect),
                RemoveResponseHeaderLayer::hop_by_hop(),
                RemoveRequestHeaderLayer::hop_by_hop(),
            )
                .into_layer(service_fn(move |req| http_plain_proxy(client.clone(), req))),
        );

        listener
            .serve(BodyLimitLayer::symmetric(mib(64)).into_layer(http_service))
            .await;
    });

    scope.join().await?;
    Ok(())
}

async fn http_plain_proxy<C>(client: Arc<C>, req: Request) -> Result<Response, Infallible>
where
    C: Service<Request, Output = Response, Error: std::fmt::Debug>,
{
    match client.serve(req).await {
        Ok(resp) => Ok(resp),
        Err(err) => {
            error!("upstream request failed: {err:?}");
            Ok(Response::builder()
                .status(StatusCode::BAD_GATEWAY)
                .body(Body::empty())
                .unwrap_or_default())
        }
    }
}
