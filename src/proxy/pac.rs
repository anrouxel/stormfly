use std::sync::Arc;

use rama::{
    Layer, Service,
    combinators::Either,
    http::{Request, Response, layer::uri::FileUriLayer},
    js::{
        JsBackend,
        pac::{
            FetchPacScript, PacEnv, PacProxyRoutesLayer, PacResolver, PacScriptCacheLayer,
            PacUrlSanitize, SystemPacProxy,
        },
    },
    net::client::SystemProxyLayer,
};

use crate::config::{Config, PacBackend, PacMode};

pub fn build_pac_layer<S>(
    config: &Config,
    client: Arc<S>,
) -> Either<PacProxyRoutesLayer, SystemProxyLayer<SystemPacProxy>>
where
    S: Service<Request, Output = Response>,
    S::Error: Into<Box<dyn std::error::Error + Send + Sync>>,
{
    let backend = match config.pac.backend {
        PacBackend::Native => JsBackend::Native,
        PacBackend::Cranelift => JsBackend::Cranelift,
    };

    let provider = PacScriptCacheLayer::new()
        .into_layer(FetchPacScript::new(FileUriLayer::new().into_layer(client)));

    let env = PacEnv::default();

    let resolver_builder = PacResolver::builder()
        .with_backend(backend)
        .with_env(env)
        .with_sanitize(PacUrlSanitize::All);

    return match &config.pac.mode {
        PacMode::Manual { url } => {
            let resolver = resolver_builder.build(provider, url.clone()).unwrap();

            Either::A(PacProxyRoutesLayer::new(Arc::new(resolver)))
        }

        PacMode::Auto => Either::B(SystemProxyLayer::new().with_pac_service(
            SystemPacProxy::new(provider).with_resolver_builder(resolver_builder),
        )),
    };
}
