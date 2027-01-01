# SigmaOS-kernel-call — Status

> **Last Inspected:** 2026-12-25 | **Component ID:** `sigmaos-kernel-call` | **License:** `GPL-3.0-or-later`

## 1. Current Working Status

- **Description:** Strace-inspired syscall tracer: enter/exit trace events, -e trace filters, strace-style rendering
- **Working State**: Working — CLI verified end-to-end
- **Declared Maturity**: Beta
- **Test Evidence**: 16 tests green (filter parse/match, class_of buckets, builder enter/exit, strace formatting, string quoting/truncation); e2e: `demo` renders filtered views, `replay` on JSONL emits correct strace lines incl. `= ?` and `-1 EAFNOSUPPORT`, `%file` filter selects only openat.
- **Next Milestone**: ptrace backend for live traces, syscall nr tables for class_of, -e signal=/trace=desc precision, output -o file / -p pid follow
- **CI Workflows**: scaffold workflows present; candidate for `cargo test` matrix
- **Git State**: Local commit; GitHub repo creation pending (rate limit)

## 2. What's implemented

`trace.rs` (`Arg`, `Result_`, `TraceEvent`, `TraceClass` ×6 + `class_of`, `TraceFilter` parse/match, `TraceBuilder` enter/exit/unfinished, `render_arg`/`format_event`/`render`, `FilterError`) · CLI `demo`/`classes`/`replay` with JSONL input.

## 3. Architecture

Single mechanism-only module over the fleet `ComponentLifecycle` scaffold; pure data + formatting, `#![forbid(unsafe_code)]`, no ptrace.

## 4. Honest limits & scope split

Model/replay layer only — no live tracing. Distinct from `SigmaOS-syscall-dispatcher` (handler routing), `SigmaOS-auditd` (audit inspection), `SigmaOS-seccomp` (filter policy).

<!-- sigmaos-whats-next:begin -->

## What's next

- **Declared maturity:** `Beta`
- **Next milestone:** ptrace backend, nr tables for class_of, signal filters, -o/-p options
- **Test evidence:** 16 tests green; CLI e2e verified (demo, classes, JSONL replay with filters)
- Declared next milestone: ptrace backend, nr tables for class_of, signal filters, -o/-p options
- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

<!-- sigmaos-whats-next:end -->
