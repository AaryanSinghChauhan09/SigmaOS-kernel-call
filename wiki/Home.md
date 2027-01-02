# SigmaOS-kernel-call

Strace-inspired syscall tracer: enter/exit trace events, -e trace class/name filters, strace-style rendering

**Status:** Beta · stability `beta` · rust · GPL-3.0-or-later

## Component Contract

- **Provides:** `syscall-tracer`, `trace-filter`, `strace-renderer`
- **Depends on:** none declared
- **Test evidence:** `16 tests green; CLI e2e verified (demo, classes, JSONL replay with filters)`
- **Next milestone:** ptrace backend, nr tables for class_of, signal filters, -o/-p options

## Modules

- `trace`

## Overview

Strace-inspired syscall tracer — enter/exit trace events, strace-style
`-e trace=` filters, and strace(1)-format rendering.

- **Category:** System Services
- **Engine:** kernel-call
- **Tier:** 2
- **Language:** Rust
- **Provides:** syscall-tracer, trace-filter, strace-renderer

## What it does

- **`TraceEvent`** — merged enter/exit syscall record: seq, pid, nr,
  resolved name, typed args (`Int`/`Str`/`Fd`/`Null`), and result
  (`Ok`/`Err(errno)`/`Unfinished` → `= ?`).
- **`TraceBuilder`** — enter/exit handle pairing; late exits ignored
  defensively; unfinished entries render `= ?` like real strace.
- **`TraceFilter`** — strace `-e trace=` spec parser: comma-separated
  names, `%file %network %memory %process %desc %signal` classes,
  `!name` negation, `none`, `all`.
- **`class_of`** — name-prefix classification into the six strace
  classes (documented as a name model; real strace uses kernel tables).
- **`format_event`** — strace-style lines: `pid\tname(args) = ret`,
  errno as `-1 NAME`, string args quoted with `\n`/`\xNN` escapes and
  `...` truncation at 32 chars.
- **`render`** — filter + format pipeline.

## CLI

```sh
sigmaos-kernel-call demo                     # synthetic trace + filters
sigmaos-kernel-call classes                  # list %classes
sigmaos-kernel-call replay trace.jsonl '%file,!openat'
```

`replay` consumes JSONL records
(`{"seq","pid","nr","name","args":[{kind,value}…],"result":{"ok"|"err"}}`)
and prints strace-style output with a match-count footer.

## Honest limits

Trace *model* only — no ptrace, no live process attachment, no kernel
syscall tables (classification is name-prefix based). Complements
`SigmaOS-syscall-dispatcher` (nr→handler routing) and
`SigmaOS-auditd` (auditctl/ausearch inspection wrapper).

## Build & Test

```sh
cargo build
cargo test
cargo clippy --all-targets --all-features -- -D warnings
cargo fmt --all -- --check
```

Part of the [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS)
multi-repository component ecosystem.

## License

GPL-3.0-or-later — see [LICENSE](../LICENSE).

## See Also

- [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet connector & registry
- [SigmaOS-meta](https://github.com/AaryanSinghChauhan09/SigmaOS-meta) — fleet status & agent guide
- [SigmaOS-ISO](https://github.com/AaryanSinghChauhan09/SigmaOS-ISO) — bootable images + installers

## Links

- [Repository](https://github.com/AaryanSinghChauhan09/SigmaOS-kernel-call)
- [README](../README.md) · [AGENTS](../AGENTS.md) · [COMPONENT.toml](../COMPONENT.toml)
- [SigmaOS Fleet Registry](https://github.com/AaryanSinghChauhan09/SigmaOS)
- [SigmaOS Documentation](https://github.com/AaryanSinghChauhan09/SigmaOS/wiki)
