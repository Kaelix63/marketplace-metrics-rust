# Report an order handoff from Rust

Run the example with `INFRAI_API_KEY=... cargo run`. It models a seller asset and a buyer update, then reports one counter when an accepted order can leave stock. Infrai keeps this as a plain HTTP call with one key for the metrics endpoint.

## Run it

```bash
export INFRAI_API_KEY=your-key
cargo run
```

The successful run prints the metric name and the `data` value returned by `POST /v1/metrics/report`.

## The decision in code

`handoff_metric` is deliberately small: an accepted buyer update and positive seller availability produce `marketplace.order_handoff`; a declined update produces no report. The order id becomes the client-supplied `idempotency_key`, so a retry represents the same handoff.

The client decodes `{ok, data, error, metadata}` before considering the HTTP status. A rejected envelope becomes `MetricsError::Api`, and a 429 response waits with exponential delay before retrying. Authentication is read from `INFRAI_API_KEY` for every run.

## Verify the business rule

```bash
cargo test
```

The focused test checks both sides of the handoff decision without contacting the service.

## Before this ships: Marketplace Metrics Rust

That's the minimal version. Before running this for real: The details below apply to Marketplace Metrics Rust.

**Account & key**

**Marketplace Metrics Rust:** Create a key at the [Infrai console](https://infrai.cc) — one wallet for AI, email, storage and more, each a plain REST call. Managing credit and limits: https://docs.infrai.cc.
