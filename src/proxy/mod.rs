use std::{convert::Infallible, sync::Arc, time::Duration};

use rama::{
    Layer, Service,
    combinators::Either,
    dns::client::{DnsConnector, HickoryDnsResolver, hickory::resolver::config::ResolverOpts},
    graceful::Scope,
    http::{
        Body, Request, Response, StatusCode,
        client::{EasyHttpWebClient, HttpConnectorLayer, proxy::layer::HttpConnectProxyConnectorLayer},
        layer::{
            remove_header::{RemoveRequestHeaderLayer, RemoveResponseHeaderLayer},
            trace::TraceLayer,
            upgrade::{EagerHttpProxyConnector, UpgradeLayer},
            uri::FileUriLayer,
        },
        matcher::MethodMatcher,
        server::HttpServer,
    },
    js::{
        JsBackend,
        pac::{
            FetchPacScript, PacEnv, PacProxyRoutesLayer, PacResolver, PacScriptCacheLayer,
            PacUrlSanitize, SystemPacProxy,
        },
    },
    layer::{ConsumeErrLayer, TimeoutLayer},
    net::{client::{ProxyRoutesConnector, SystemProxyLayer}, proxy::IoForwardService},
    service::service_fn,
    tcp::{client::service::TcpConnector, posted_recv::PostedRecvLayer, server::TcpListener},
};

use crate::config::{Backend, Config, PacMode};

pub async fn run(config: Config) {
    let scope = Scope::new()
        .with_default_signal()
        .with_grace(Duration::from_secs(config.server.grace_secs));

    let weak_scope = scope.clone_weak();
    scope.spawn_task(async move {
        let listener = TcpListener::build(weak_scope.clone())
            .bind_address((config.server.listen, config.server.port.get()))
            .await
            .expect("failed to bind proxy listener");

        let mut dns_options = ResolverOpts::default();
        dns_options.positive_max_ttl = Some(Duration::from_secs(60));
        dns_options.negative_min_ttl = Some(Duration::from_secs(10));
        dns_options.negative_max_ttl = Some(Duration::from_secs(10));
        let dns_resolver = HickoryDnsResolver::try_new_system_with_options(dns_options).unwrap();

        let backend = match config.pac.backend {
            Backend::Native => JsBackend::Native,
            Backend::Cranelift => JsBackend::Cranelift,
        };

        let env = PacEnv::default().with_dns_resolver(dns_resolver.clone());

        let provider = PacScriptCacheLayer::new().into_layer(FetchPacScript::new(
            FileUriLayer::new().into_layer(EasyHttpWebClient::default()),
        ));

        let resolver_builder = PacResolver::builder()
            .with_backend(backend)
            .with_env(env)
            .with_sanitize(PacUrlSanitize::All);

        let pac_layer = match config.pac.mode {
            PacMode::Manual { url } => Either::A(PacProxyRoutesLayer::new(Arc::new(
                resolver_builder
                    .build(provider, url)
                    .expect("failed to build PAC resolver"),
            ))),
            PacMode::Auto => Either::B(SystemProxyLayer::new().with_pac_service(
                SystemPacProxy::new(provider).with_resolver_builder(resolver_builder),
            )),
        };

        let connect = EagerHttpProxyConnector::new(
            ProxyRoutesConnector::new(HttpConnectProxyConnectorLayer::new().into_layer(HttpConnectorLayer::default().into_layer(
                TimeoutLayer::new(Duration::from_secs(30)).into_layer(DnsConnector::with_resolver(
                    PostedRecvLayer::new().into_layer(TcpConnector::new()),
                    dns_resolver.clone(),
                )),
            ))),
            IoForwardService::new(weak_scope.clone()),
        );

        let client = Arc::new(EasyHttpWebClient::default());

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
