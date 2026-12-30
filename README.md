# `lib-rs`

Zero-dependency, `GPL-3.0-or-later` Rust utility library following [`lib-agent`](../lib-agent/AGENTS.md) conventions (`1p`-only, `--offline`, `var/build/rs` isolation).

## Modules

- `json`: RFC 8259 JSON parser (`json_parse`) and serializer (`json_stringify`, `json_stringify_pretty`) with UTF-16 surrogate pair decoding and depth limiting.

## Build & Test

```sh
cargo test --offline
```
