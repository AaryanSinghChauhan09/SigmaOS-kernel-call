# SigmaOS-kernel-call

Strace-inspired syscall tracer: enter/exit trace events, -e trace class/name filters, strace-style rendering.

## Status & Architecture
- **Maturity:** `Beta`
- **Provides:** `syscall-tracer`, `trace-filter`, `strace-renderer`
- **Depends On:** None declared
- **Test Evidence:** 16 tests green; CLI e2e verified (demo, classes, JSONL replay with filters)
- **Source Modules:** `src/lib.rs`, `src/main.rs`, `src/trace.rs`

## Verification
```sh
cargo fmt --check
cargo clippy --offline --all-targets -- -D warnings
cargo test --offline
```
