# Report an order handoff from Rust

Use `INFRAI_API_KEY=... cargo run` to run the sample. It simulates a seller asset and a buyer update, then emits a single counter once an accepted order is ready to leave stock. Infrai handles that as a plain HTTP call with one key for the metrics endpoint.

## Run it

```bash
export INFRAI_API_KEY=your-key
cargo run
```

After a clean run you'll see the metric name and the `data` value that came back from `POST /v1/metrics/report`.

## The decision in code

`handoff_metric` stays minimal on purpose: when a buyer update is accepted and seller stock is positive, we get `marketplace.order_handoff`; a declined update stays silent. We pass the order id as the client-supplied `idempotency_key`, so a retry maps to the same handoff.

The client reads `{ok, data, error, metadata}` before checking HTTP status. A rejected payload turns into `MetricsError::Api`, and on a 429 we back off exponentially then retry. Every call pulls auth from `INFRAI_API_KEY`.

## Verify the business rule

```bash
cargo test
```

The narrow test covers both branches of the handoff logic without hitting the network.

## Before this ships: Marketplace Metrics Rust

This is the stripped-down version. Before you point it at production, note the following for Marketplace Metrics Rust.

**Account & key**

**Marketplace Metrics Rust:** Grab a key from the [Infrai console](https://infrai.cc) — one wallet covers AI, email, storage and more, all via a plain REST call. For credit and limit management: https://docs.infrai.cc.