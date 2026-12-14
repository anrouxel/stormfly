use std::{convert::Infallible, time::Duration};

use clap::Parser;
use rama::{
    Layer, Service, dns::client::DnsConnector, graceful::Scope, http::{
        Body, Request, Response, StatusCode, client::EasyHttpWebClient, layer::{
            remove_header::{RemoveRequestHeaderLayer, RemoveResponseHeaderLayer}, trace::TraceLayer, upgrade::{EagerHttpProxyConnector, UpgradeLayer},
        }, matcher::MethodMatcher, server::HttpServer,
    }, layer::{ConsumeErrLayer, timeout::TimeoutLayer}, net::proxy::IoForwardService, service::service_fn, tcp::{client::service::TcpConnector, posted_recv::PostedRecvLayer, server::TcpListener},
};
use tracing::{error, info};

#[derive(Debug, Parser)]
struct Cli {
    #[command(flatten)]
    verbosity: clap_verbosity_flag::Verbosity,
}

#[tokio::main]
async fn main() {
    let cli = Cli::parse();
    tracing_subscriber::fmt()
        .with_max_level(cli.verbosity)
        .init();
    info!("Hello, world!");

    let scope = Scope::new()
        .with_default_signal()
        .with_grace(Duration::from_secs(30));

    let weak_scope = scope.clone_weak();

    scope.spawn_task(async move {
        // 1. Serveur TCP
        let tcp_listener = TcpListener::build(weak_scope.clone())
            .bind_address("127.0.0.1:12001")
            .await
            .expect("Unable to bind TCP listener");

        // 2. Connecteur pour les tunnels CONNECT
        let connect = EagerHttpProxyConnector::new(
            TimeoutLayer::new(Duration::from_secs(30)).into_layer(
                DnsConnector::new(
                    PostedRecvLayer::new().into_layer(TcpConnector::new()),
                ),
            ),
            IoForwardService::new(weak_scope.clone()),
        );

        // 3. Serveur HTTP
        let http_service = HttpServer::auto(weak_scope.clone()).service(
            (
                TraceLayer::new_for_http(),
                ConsumeErrLayer::default(),
                // Gestion des tunnels HTTPS
                UpgradeLayer::new(weak_scope.clone(), MethodMatcher::CONNECT, connect),
                // Nettoyage des headers HTTP
                RemoveResponseHeaderLayer::hop_by_hop(),
                RemoveRequestHeaderLayer::hop_by_hop(),
            )
                .into_layer(service_fn(http_plain_proxy)),
        );

        info!("HTTP proxy listening on 127.0.0.1:12001");

        // 4. Démarrage du serveur
        tcp_listener.serve(http_service).await;
    });

    // 5. Arrêt gracieux
    scope.join().await.expect("Graceful shutdown");
}

async fn http_plain_proxy(req: Request) -> Result<Response, Infallible> {
    let client = EasyHttpWebClient::default();

    match client.serve(req).await {
        Ok(response) => Ok(response),

        Err(err) => {
            error!(?err, "HTTP proxy request failed");

            Ok(Response::builder()
                .status(StatusCode::BAD_GATEWAY)
                .body(Body::empty())
                .unwrap())
        }
    }
}
