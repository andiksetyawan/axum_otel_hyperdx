# Axum OpenTelemetry HyperDX

Rust Axum API with complete OpenTelemetry instrumentation and HyperDX observability platform.

## Architecture

```
┌─────────────────────────┐
│   Client Request        │
└───────────┬─────────────┘
            │
            ▼
┌─────────────────────────┐
│   Rust Axum API         │  Port 3000
│   ┌─────────────────┐   │
│   │ Handler Layer   │   │  #[instrument]
│   └────────┬────────┘   │
│            │            │
│   ┌────────▼────────┐   │
│   │ Service Layer   │   │  #[instrument]
│   └────────┬────────┘   │
│            │            │
│   ┌────────▼────────┐   │
│   │Repository Layer │   │  #[instrument]
│   └─────────────────┘   │
└───────────┬─────────────┘
            │ OTLP (gRPC)
            │ Port 4317
            ▼
┌─────────────────────────┐
│   HyperDX v2 Beta       │  Port 8080 (Web UI)
│   - Traces              │  Port 8123 (ClickHouse)
│   - Logs                │  Port 4317 (OTLP)
│   - Metrics             │
└─────────────────────────┘
```

## Quick Start

### Running with Docker Compose

```bash
# Start all services
docker compose up -d

# View logs
docker compose logs -f

# Check health
curl http://localhost:3000/health
curl http://localhost:8080/health
```

### Akses Services

| Service | URL | Description |
|---------|-----|-------------|
| **Rust API** | http://localhost:3000 | Axum web server |
| **HyperDX UI** | http://localhost:8080 | Observability dashboard |


## API Endpoints

### Health Check
```bash
curl http://localhost:3000/health
```

**Response:**
```json
{
  "status": "healthy",
  "service": "axum_otel_hyperdx"
}
```

### Get User with Sessions

```bash
# Success case (user_id 1-1000)
curl http://localhost:3000/api/users?user_id=123
# Not found (user_id > 1000)
curl http://localhost:3000/api/users?user_id=1001
# Invalid (user_id = 0)
curl http://localhost:3000/api/users?user_id=0
# Warning (user_id < 10)
curl http://localhost:3000/api/users?user_id=5
```

## Screenshots

![200](ss.png)
![500](ss-err.png)
