---
name: sigmaos-kernel-call-maintenance
description: Maintenance rules, current status, competitor gap analysis, and verification gates for SigmaOS-kernel-call.
---

# SigmaOS-kernel-call — Component Maintenance Skill

Use this skill whenever modifying `SigmaOS-kernel-call` code, tests, manifests, or documentation.

## 1. Component Identity

| Field | Value |
|-------|-------|
| **Name** | `SigmaOS-kernel-call` |
| **Kebab** | `kernel-call` |
| **Description** | Strace-inspired syscall tracer: enter/exit trace events, -e trace class/name filters, strace-style rendering |
| **Version** | 0.1.0 |
| **Kind** | component |
| **Category** | System Services |
| **Language** | rust |
| **License** | GPL-3.0-or-later |
| **Tier** | Tier 2 |
| **Provides** | "syscall-tracer", "trace-filter", "strace-renderer" |
| **Depends on** | None declared |

## 2. Current Status

- **Working State:** Working — CLI verified end-to-end
- **Maturity:** Beta
- **Test Evidence:** 16 tests green (filter parse/match, class_of buckets, builder enter/exit, strace formatting, string quoting/truncation); e2e: `demo` renders filtered views, `replay` on JSONL emits correct strace lines incl. `= ?` and `-1 EAFNOSUPPORT`, `%file` filter selects only openat.
- **Next Milestone:** ptrace backend for live traces, syscall nr tables for class_of, -e signal=/trace=desc precision, output -o file / -p pid follow
- **CI Workflows:** scaffold workflows present; candidate for `cargo test` matrix
- **Git State:** Local commit; GitHub repo creation pending (rate limit)

## 3. Rules & Guidelines

### 3.1 Non-Negotiable Directives (all SigmaOS repos)

- **SigmaOS Identity Only:** No upstream distro names, trademarks, or project references in shipped code, CLI output, comments, or UI strings. Internal skills and gap matrices may name competitors for benchmarking only.
- **No Demo, No Stub:** Every scaffold, `todo!()`, `unimplemented!()`, or dummy output must be real, tested, production-ready code before the work is considered done.
- **No Unsafe Code:** Rust crates enforce `#![forbid(unsafe_code)]` at the crate root. Exceptions only for kernel/driver/FFI crates with explicit, justified, reviewed `unsafe` blocks.
- **GPL-3.0-or-later:** All SigmaOS components carry `GPL-3.0-or-later`. Never introduce an incompatible license or strip license headers.
- **Zero Hardcoded Secrets:** No API keys, tokens, passwords, or private keys in source, configuration files, or logs. Use environment variables or `SigmaOS-secret-manager`.

### 3.2 Component-Specific Rules

### Kernel-Specific Rules
- **Memory Safety:** `#![forbid(unsafe_code)]` at crate root. Exceptions only for arch-specific code with explicit, justified `unsafe` blocks.
- **Syscall Interface:** Stable syscall numbers; never break userspace ABI.
- **Boot Verification:** QEMU boot test in CI for every kernel change.
- **Module Isolation:** Each subsystem (scheduler, VFS, network, security) is a separate module with clear boundaries.

### 3.3 Build & Test Commands

```sh
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo build
cargo test
```

## 4. Competitor Gap Analysis

Compare this component against open-source operating system equivalents. Never surface competitor names in shipped code or UI — use them only in internal skills, gap matrices, and wiki benchmarks.

| Competitor OS | Equivalent Feature | SigmaOS Status | Gap | Action |
|---------------|-------------------|----------------|-----|--------|
| systemd | Unit management, dependency ordering | SigmaOS-systemd exists | Full systemd unit parity | Verify dependency ordering & enablement links |
| OpenRC / runit / s6 | Swappable init contracts | Planned | No init abstraction layer | Add swappable init contracts in COMPONENT.toml |

## 5. Verification Gate (before any commit)

```sh
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo build
cargo test
```

For `[contract]` (`provides` / `depends_on`) changes, also run:
```sh
make verify   # in sigmaos-work/SigmaOS/
```

## 6. Fleet Sync Requirements

- Keep `COMPONENT.toml` truthful: `description` must not be a placeholder, `provides` and `depends_on` must be accurate.
- Keep `AGENTS.md` current — must reference this skill and build/test commands.
- Keep `tools-sigmaos.sh` functional (`info`, `test`, `build`, `check`, `status` commands).
- Keep `wiki/` free of `$comp` placeholders; sync to GitHub Wiki (`SigmaOS.wiki.git`).
- Keep `STATUS.md` dated and accurate.
- Run `make verify` in `sigmaos-work/SigmaOS/` when `[contract]` fields change.

## 7. How to Apply This Skill

AI agents must load this skill before modifying `SigmaOS-kernel-call`:

```
Load: ~/.agents/skills/sigmaos-universal-component-maintenance/SKILL.md
Load: ~/.agents/skills/sigmaos-engineering-principles-extended/SKILL.md
Load: .agents/skills/sigmaos-kernel-call-maintenance/SKILL.md
Load: skills/sigmaos-kernel-call-maintenance/SKILL.md   (alternate path)
```

For domain-specific rules (Debian packaging, kernel development, desktop GUI, network protocols, security/auth, storage/filesystem), also load the matching domain skill from `~/.agents/skills/`.
