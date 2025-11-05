mod handlers;
mod models;
mod repositories;
mod services;

use axum::{http::Request, routing::get, Router};
use handlers::AppState;
use opentelemetry::trace::TracerProvider;
use opentelemetry_appender_tracing::layer;
use opentelemetry_otlp::{LogExporter, SpanExporter, WithExportConfig};
use opentelemetry_sdk::{
    logs::SdkLoggerProvider,
    trace::{RandomIdGenerator, Sampler, SdkTracerProvider},
    Resource,
};
use services::UserService;
use std::sync::Arc;
use tower_http::{
    classify::ServerErrorsFailureClass,
    trace::{DefaultOnResponse, TraceLayer},
};
use tracing::{Level, Span};
use tracing_subscriber::{prelude::*, EnvFilter};

async fn setup_telemetry(
) -> Result<(SdkLoggerProvider, SdkTracerProvider), Box<dyn std::error::Error>> {
    let otlp_endpoint =
        std::env::var("OTLP_ENDPOINT").unwrap_or_else(|_| "http://localhost:4317".to_string());

    println!("Connecting to OTLP server: {}", otlp_endpoint);

    let resource = Resource::builder_empty()
        .with_service_name("axum_otel_hyperdx")
        .with_attributes([
            opentelemetry::KeyValue::new("environment", "development"),
            opentelemetry::KeyValue::new("version", "1.0.0"),
        ])
        .build();

    // Setup Log Provider
    let log_exporter = LogExporter::builder()
        .with_tonic()
        .with_endpoint(&otlp_endpoint)
        .build()?;

    let log_provider = SdkLoggerProvider::builder()
        .with_resource(resource.clone())
        .with_batch_exporter(log_exporter)
        .build();

    // Setup Trace Provider
    let trace_exporter = SpanExporter::builder()
        .with_tonic()
        .with_endpoint(&otlp_endpoint)
        .build()?;

    let trace_provider = SdkTracerProvider::builder()
        .with_resource(resource)
        .with_sampler(Sampler::AlwaysOn)
        .with_id_generator(RandomIdGenerator::default())
        .with_batch_exporter(trace_exporter)
        .build();

    let tracer = trace_provider.tracer("axum_otel_hyperdx");

    // Setup tracing layers dengan filter untuk suppress internal library spans
    let filter_otel = EnvFilter::new("info")
        .add_directive("hyper=off".parse().unwrap())
        .add_directive("tonic=off".parse().unwrap())
        .add_directive("h2=off".parse().unwrap())
        .add_directive("tower=off".parse().unwrap())
        .add_directive("tokio=off".parse().unwrap())
        .add_directive("runtime=off".parse().unwrap());

    let otel_log_layer =
        layer::OpenTelemetryTracingBridge::new(&log_provider).with_filter(filter_otel);

    // Filter untuk trace layer - hanya tangkap span dari aplikasi kita
    let filter_trace = EnvFilter::new("axum_otel_hyperdx=trace")
        .add_directive("tower_http=info".parse().unwrap())
        .add_directive("hyper=off".parse().unwrap())
        .add_directive("tonic=off".parse().unwrap())
        .add_directive("h2=off".parse().unwrap())
        .add_directive("tower=off".parse().unwrap())
        .add_directive("tokio=off".parse().unwrap())
        .add_directive("runtime=off".parse().unwrap());

    let otel_trace_layer = tracing_opentelemetry::layer()
        .with_tracer(tracer)
        .with_filter(filter_trace);

    let filter_fmt = EnvFilter::new("info");
    let fmt_layer = tracing_subscriber::fmt::layer()
        .with_thread_names(true)
        .with_filter(filter_fmt);

    tracing_subscriber::registry()
        .with(otel_log_layer)
        .with(otel_trace_layer)
        .with(fmt_layer)
        .init();

    Ok((log_provider, trace_provider))
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Setup OpenTelemetry
    let (log_provider, trace_provider) = setup_telemetry().await?;

    println!("OpenTelemetry initialized!\n");

    // Setup application state
    let state = Arc::new(AppState {
        user_service: UserService::new(),
    });

    // Build router dengan custom TraceLayer untuk span name yang jelas
    let app = Router::new()
        .route("/api/users", get(handlers::get_user))
        .route("/health", get(handlers::health_check))
        .layer(
            TraceLayer::new_for_http()
                .make_span_with(|request: &Request<_>| {
                    let method = request.method();
                    let uri = request.uri();
                    let path = uri.path();
                    let query = uri.query().unwrap_or("");

                    let span_name = if query.is_empty() {
                        format!("{} {}", method, path)
                    } else {
                        format!("{} {}?{}", method, path, query)
                    };

                    tracing::info_span!(
                        "http.request",
                        http.method = %method,
                        http.route = %path,
                        http.target = %uri,
                        otel.name = %span_name,
                        otel.kind = "server",
                    )
                })
                .on_response(DefaultOnResponse::new().level(Level::INFO))
                .on_failure(|error: ServerErrorsFailureClass, _latency, _span: &Span| {
                    tracing::error!("Request failed: {:?}", error);
                }),
        )
        .with_state(state);

    let addr = "0.0.0.0:3000";
    let listener = tokio::net::TcpListener::bind(addr).await?;

    println!("🚀 Server running on http://{}", addr);

    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await?;

    println!("Shutting down and flushing telemetry...");
    log_provider.shutdown()?;
    trace_provider.shutdown()?;
    println!("Shutdown complete!");

    Ok(())
}

async fn shutdown_signal() {
    tokio::signal::ctrl_c()
        .await
        .expect("Failed to install CTRL+C signal handler");
}
