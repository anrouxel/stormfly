mod dns;
mod pac;

use dns::build_dns_resolver;
use pac::build_pac_layer;
use rama::{
    Layer, Service,
    dns::client::{DnsConnector, try_init_global_dns_resolver},
    graceful::Scope,
    http::{
        Body, Request, Response, StatusCode,
        client::{
            EasyHttpWebClient, HttpConnectorLayer, proxy::layer::HttpConnectProxyConnectorLayer,
        },
        layer::{
            remove_header::{RemoveRequestHeaderLayer, RemoveResponseHeaderLayer},
            trace::TraceLayer,
            upgrade::{EagerHttpProxyConnector, UpgradeLayer},
        },
        matcher::MethodMatcher,
        server::HttpServer,
    },
    layer::{ConsumeErrLayer, TimeoutLayer},
    net::{client::ProxyRoutesConnector, proxy::IoForwardService},
    service::service_fn,
    tcp::{client::service::TcpConnector, posted_recv::PostedRecvLayer, server::TcpListener},
};

use std::{convert::Infallible, sync::Arc, time::Duration};

use crate::config::Config;

pub async fn run(config: Config) {
    let dns_resolver = build_dns_resolver(&config.dns);

    try_init_global_dns_resolver(dns_resolver.clone()).unwrap();

    let scope = Scope::new()
        .with_default_signal()
        .with_grace(config.server.grace);

    let weak_scope = scope.clone_weak();
    scope.spawn_task(async move {
        let listener = TcpListener::build(weak_scope.clone())
            .bind_address((config.server.listen, config.server.port.get()))
            .await
            .expect("failed to bind proxy listener");

        let connect = EagerHttpProxyConnector::new(
            ProxyRoutesConnector::new(HttpConnectProxyConnectorLayer::new().into_layer(
                HttpConnectorLayer::default().into_layer(
                    TimeoutLayer::new(Duration::from_secs(30)).into_layer(DnsConnector::new(
                        PostedRecvLayer::new().into_layer(TcpConnector::new()),
                    )),
                ),
            )),
            IoForwardService::new(weak_scope.clone()),
        );

        let client = Arc::new(EasyHttpWebClient::default());
        let pac_layer = build_pac_layer(&config.pac, client.clone());

        let plain_proxy = service_fn(move |req: Request| {
            let client = client.clone();
            async move { http_plain_proxy(client, req).await }
        });

        let http_service = HttpServer::auto(weak_scope.clone()).service(
            (
                TraceLayer::new_for_http(),
                ConsumeErrLayer::trace_as_error(),
                pac_layer,
                UpgradeLayer::new(weak_scope.clone(), MethodMatcher::CONNECT, connect),
                RemoveResponseHeaderLayer::hop_by_hop(),
                RemoveRequestHeaderLayer::hop_by_hop(),
            )
                .into_layer(plain_proxy),
        );

        listener.serve(http_service).await;
    });
    scope.join().await.unwrap();
}

async fn http_plain_proxy<S>(client: Arc<S>, req: Request) -> Result<Response, Infallible>
where
    S: Service<Request, Output = Response>,
    S::Error: std::fmt::Debug,
{
    match client.serve(req).await {
        Ok(resp) => Ok(resp),
        Err(err) => {
            tracing::error!("upstream error: {err:?}");
            Ok(Response::builder()
                .status(StatusCode::BAD_GATEWAY)
                .body(Body::empty())
                .unwrap())
        }
    }
}
