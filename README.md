# BeamRS

BeamRS is a Rust reimplementation of [Dedac/Beam](https://github.com/Dedac/Beam),
preserving its anonymous, frequency-based social experience with a new
Leptos + Axum + PostgreSQL architecture.

Users receive a browser-local `Anon<N>` identity, can retune that display name,
create and browse frequencies, transmit short rays, prism/unprism rays, and
view authored or prismed rays on user profiles. The settings page includes an
animated canvas beam and visible pass counter.

The interface supports English, French, Spanish, and Russian. BeamRS uses a
supported language from the browser’s preferences, or English when none matches.
To override it, open **Settings → Language**, choose a language, and apply it.
The choice is saved in a cookie for this browser and takes effect when the
server renders the page. Names, frequency names, and ray text are never translated.

## Architecture

```text
Browser
  ├── hydrated Leptos router and reactive components compiled to WASM
  ├── Rust client module for local identity and REST calls
  ├── web_sys Canvas animation
  └── accessible responsive CSS
          │
          ▼
Axum router / REST API
          │
          ▼
BeamStore boundary
          │
          ▼
SQLx PostgreSQL repository
```

The server and browser render the same Leptos component tree. `cargo-leptos`
builds the Axum SSR binary and the hydration library as a `wasm32` bundle;
there is no handwritten application JavaScript. Rust reactive signals own
navigation, forms, loading/error/empty states, identity, and prism controls.
The browser-only layer uses `gloo-net` for the existing REST API and `web_sys`
for local storage and Canvas. Axum owns SSR, generated assets, health checks,
and the JSON API. SQLx runs embedded migrations at startup.

## Prerequisites

- Rust 1.96 or newer
- `wasm32-unknown-unknown`
- `cargo-leptos` 0.3.11
- PostgreSQL 16+, or Docker with Docker Compose

## Run locally

```sh
cd beamrs
cp .env.example .env
docker compose up -d db
rustup target add wasm32-unknown-unknown
cargo install cargo-leptos --version 0.3.11 --locked
cargo leptos watch
```

Open <http://localhost:8080>. The application automatically applies migrations
and installs demo frequencies, users, rays, and a prism on a new database.

To use an existing PostgreSQL instance, set:

```sh
export DATABASE_URL=postgresql://beamrs:beamrs@localhost:5432/beamrs
export HOST=127.0.0.1
export PORT=8080
cd beamrs
cargo leptos watch
```

`DATABASE_URL` is required. `HOST` defaults to `0.0.0.0`, and `PORT` defaults
to `8080`.

## Docker workflow

Run the complete application and database:

```sh
cd beamrs
docker compose up --build
```

Stop containers while preserving the database:

```sh
docker compose down
```

Add `--volumes` only when you intentionally want to delete local database data.

## API

| Method | Route | Purpose |
|---|---|---|
| `GET` | `/api/frequencies` | List frequencies |
| `POST` | `/api/frequencies` | Create a frequency |
| `GET` | `/api/frequencies/:id/rays` | List rays on a frequency |
| `POST` | `/api/users` | Get or create a user by username |
| `PATCH` | `/api/users/:id` | Change a display name |
| `GET` | `/api/users/:username/rays` | List authored rays |
| `GET` | `/api/users/:username/prisms` | List prismed rays |
| `POST` | `/api/rays` | Transmit a ray |
| `POST` | `/api/prisms` | Prism a ray idempotently |
| `DELETE` | `/api/prisms/:user_id/:ray_id` | Remove a prism idempotently |

State changes never use `GET`. JSON errors use an `{"error":"..."}` body and
an appropriate HTTP status. The three ray-feed routes return a paged object
with `rays` and `next_cursor` fields. `limit` defaults to 25 and must be between
1 and 100; pass the returned cursor as the next request's `cursor` query
parameter. Pages preserve newest-first ordering by `created_at` and ray ID.
`next_cursor` is `null` when the feed is exhausted.

## Load testing

BeamRS ships a `loadtest` binary that drives the real Axum router under
configurable concurrency and reports throughput and latency percentiles,
either in-process or over HTTP.

```sh
cd beamrs
docker compose up -d db
export DATABASE_URL=postgres://beamrs:beamrs@localhost:5432/beamrs
cargo run --bin loadtest -- --scenario read-mix --concurrency 8 --requests 200
```

| Flag | Default | Purpose |
|---|---|---|
| `--scenario` | `read-mix` | `health`, `read-mix`, or `write-mix` |
| `--transport` | `in-process` | `in-process` or `http` (see below) |
| `--target` | none | `http://host:port` of a running server; implies `--transport http` |
| `--http-timeout` | `30` seconds | Deadline for a complete HTTP request and response body; requires an HTTP transport |
| `--concurrency` | `16` | Concurrent workers |
| `--requests` | `200` | Total requests to send |
| `--frequency-id` | `1` | Frequency used by read requests |
| `--username` | `Anon1` | User used by profile requests |
| `--feed-page-size` | `25` | Feed response size, from 1 to 100 |
| `--json` | off | Print the report as JSON instead of text |

Scenarios are weighted request mixes: `health` hits the health route only,
`read-mix` exercises frequency, ray, and prism listings, and `write-mix` adds
the idempotent get-or-create user route so the write path is covered without
growing the database on every request. Requests are generated from a
deterministic weighted schedule, so repeated runs send the same mix.

```text
BeamRS load test
  transport        in-process
  concurrency      8
  requests         200
  elapsed          122.1 ms
  throughput       1638.3 req/s
  successes        200
  failures         0
  status counts    200=180 204=20

endpoint                       count   failed   mean ms    p50 ms    p95 ms    p99 ms    max ms
(all)                            200        0      4.84      0.82      2.59    117.22    121.82
frequency-rays                    60        0      6.38      0.88      2.89    117.25    117.25
health                            20        0      0.01      0.01      0.02      0.02      0.02
```

A response status of 400 or above counts as a failure, and the process exits
with status 1 when any request fails, so the harness can gate a pipeline.
Reports include response-body byte totals and per-endpoint mean and maximum
sizes in addition to latency and status statistics.

Transports:

- `in-process` (default) calls the router without opening sockets. Latency is
  handler plus database latency and excludes kernel networking and HTTP wire
  parsing; treat it as an application performance signal.
- `http` builds the same router, serves it on an ephemeral loopback port
  inside the `loadtest` process, and sends HTTP/1.1 requests over TCP with a
  keep-alive connection pool (one connection per worker). Latency includes
  connection handling and HTTP parsing, but client and server share one
  process and CPU budget.
- `--target http://host:port` loads an already running server, for example
  `cargo run --release --bin beamrs` in another terminal. The harness does
  not connect to a database in this mode, and results include the full
  server stack and database pool settings of that server.
  HTTPS is not supported.

Requests that cannot be delivered (for example, connection refused) count as
failures under the `transport-error` status key. All modes are closed-loop:
each worker sends its next request as soon as the previous one completes, so
throughput is an outcome of concurrency, not a fixed target rate. Run them
against a disposable database, never production.
For HTTP transports, the 30-second default deadline covers sending the request,
waiting for response headers, and reading the complete response body. Override
it with `--http-timeout SEC`; an expired request is reported as
`transport-error`. The in-process transport is not subject to this HTTP timeout.

The engine is also usable as a library: `beamrs::loadtest::run_load_test`
accepts any `axum::Router` and a `LoadProfile`, and
`beamrs::loadtest::run_load_test_with` accepts a `Transport`.

### Reproducible growth benchmark

From `beamrs/`, run `./scripts/growth-benchmark.sh` to seed and measure a
disposable PostgreSQL 16 database. The script starts a uniquely named container
on a random loopback port with no persistent volume, applies the application
migrations, creates a deterministic ray/user/prism dataset, warms up the
read-mix workload, records the load report and query plans, then removes only
its own container. It never uses the database configured by the ordinary Docker
Compose workflow.

The plans use `EXPLAIN (ANALYZE, BUFFERS)` on prepared statements that mirror
the repository's feed query. Each feed is explained for its first page and for
a page starting at the feed's midpoint under forced generic plans, which show
whether the plan stays index-bounded for any parameter value. Generic plans
cannot see the page limit, so a large feed may cross PostgreSQL's
`jit_above_cost` and include one-time JIT compilation. A final plan records what
PostgreSQL keeps under the default `plan_cache_mode` after six executions.

The default run seeds 100,000 rays and writes a Markdown report under
`target/`. Configure `RAY_COUNT` (1–1,000,000), `FEED_PAGE_SIZE` (1–100),
`CONCURRENCY` (1–64), `REQUESTS` (1–100,000), or `REPORT_PATH` to adjust the
run. The script will not overwrite an existing report. Docker, Docker Compose,
Cargo, and `rustc` are required; `psql` is invoked inside the disposable
PostgreSQL container.

Frequency and authored feeds read only the requested page through their
`(…, created_at, id)` indexes, then look up authors and prisms per returned ray.
The prismed feed is ordered by ray creation time, so its cost still grows with
the number of rays that user has prismed. Each returned ray also lists every
prismer's username.

## Validation

```sh
cd beamrs
cargo fmt --all -- --check
cargo clippy --all-targets --features ssr -- -D warnings
cargo clippy --lib --no-default-features --features hydrate \
  --target wasm32-unknown-unknown -- -D warnings
cargo test --all-targets
cargo leptos build --release
```

CI also starts the application against PostgreSQL and checks the health route,
the paged response contract for all three feeds, and the built hydration assets.

## Security model

BeamRS intentionally preserves Beam's unauthenticated identity model. A
username is a display identity, not proof of ownership, and anyone with API
access can act as any known user ID. Do not deploy this version where identity,
authorization, privacy, or abuse resistance is required without adding an
authentication and authorization layer.

User-controlled text is validated, rendered as text, and escaped in generated
markup. Database constraints reinforce application validation. This repository
does not copy Beam's bundled assets or source verbatim.

BeamRS is inspired by Dedac/Beam and is an independent Rust implementation.
