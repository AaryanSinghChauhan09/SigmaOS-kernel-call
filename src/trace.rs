//! Syscall trace model: enter/exit events, `-e trace=` filters, and
//! strace-style line rendering.
//!
//! This is a *model* layer — it does not ptrace processes. It consumes
//! trace records (from a replay file or synthetic source), applies
//! strace-compatible filters, and renders `strace(1)`-style output.

use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::fmt::Write as _;

/// A single syscall argument value.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", content = "value", rename_all = "snake_case")]
pub enum Arg {
    /// Integer / pointer-ish value.
    Int(i64),
    /// NUL-terminated string preview.
    Str(String),
    /// File descriptor.
    Fd(i64),
    /// NULL pointer.
    Null,
}

/// Outcome of a syscall: success value, errno name, or unfinished.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Result_ {
    /// Syscall returned a value.
    Ok(i64),
    /// Syscall failed with an errno name (e.g. `ENOENT`).
    Err(String),
    /// Enter seen, exit not yet (strace prints `= ?`).
    Unfinished,
}

/// One syscall trace record (enter+exit merged when available).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TraceEvent {
    /// Sequence number within the trace.
    pub seq: u64,
    /// Process id.
    pub pid: u32,
    /// Syscall number.
    pub nr: i64,
    /// Resolved syscall name when known.
    pub name: Option<String>,
    /// Arguments at entry.
    pub args: Vec<Arg>,
    /// Exit result; `None`/`Unfinished` renders as `= ?`.
    pub result: Option<Result_>,
}

/// Syscall trace classes, strace `%class` style.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TraceClass {
    /// File-related syscalls (open/stat/unlink/link/...).
    File,
    /// Network syscalls (socket/connect/send/recv/...).
    Network,
    /// Memory syscalls (mmap/munmap/mprotect/brk/...).
    Memory,
    /// Process syscalls (fork/clone/execve/wait/exit/...).
    Process,
    /// Descriptor syscalls (dup/fcntl/ioctl/poll/epoll/...).
    Desc,
    /// Signal syscalls (kill/rt_sig*/...).
    Signal,
}

impl TraceClass {
    /// All classes in stable order.
    pub const ALL: [TraceClass; 6] = [
        TraceClass::File,
        TraceClass::Network,
        TraceClass::Memory,
        TraceClass::Process,
        TraceClass::Desc,
        TraceClass::Signal,
    ];

    /// strace `%name` spelling.
    pub fn token(self) -> &'static str {
        match self {
            TraceClass::File => "%file",
            TraceClass::Network => "%network",
            TraceClass::Memory => "%memory",
            TraceClass::Process => "%process",
            TraceClass::Desc => "%desc",
            TraceClass::Signal => "%signal",
        }
    }

    /// Parse a `%class` token.
    pub fn parse(token: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|c| c.token() == token)
    }
}

/// Classify a syscall name into trace classes (name-prefix model;
/// real strace uses kernel syscall tables).
pub fn class_of(name: &str) -> Vec<TraceClass> {
    let n = name;
    let mut out = Vec::new();
    let has = |p: &str| n.starts_with(p);
    if [
        "open",
        "stat",
        "lstat",
        "fstat",
        "newfstatat",
        "statx",
        "access",
        "faccessat",
        "faccessat2",
        "readlink",
        "readlinkat",
        "unlink",
        "unlinkat",
        "rename",
        "renameat",
        "renameat2",
        "mkdir",
        "mkdirat",
        "rmdir",
        "link",
        "linkat",
        "symlink",
        "symlinkat",
        "mknod",
        "mknodat",
        "truncate",
        "ftruncate",
        "chmod",
        "fchmod",
        "fchmodat",
        "chown",
        "fchown",
        "lchown",
        "fchownat",
        "utime",
        "utimes",
        "utimensat",
        "futimesat",
        "chdir",
        "fchdir",
        "getcwd",
        "chroot",
        "pivot_root",
        "mount",
        "umount",
        "umount2",
        "swapon",
        "swapoff",
        "quotactl",
        "sync",
        "syncfs",
        "fsync",
        "fdatasync",
        "readahead",
        "copy_file_range",
        "sendfile",
        "splice",
        "tee",
        "vmsplice",
    ]
    .iter()
    .any(|p| has(p))
    {
        out.push(TraceClass::File);
    }
    if [
        "socket",
        "socketpair",
        "bind",
        "connect",
        "listen",
        "accept",
        "accept4",
        "getsockname",
        "getpeername",
        "socketcall",
        "sendto",
        "sendmsg",
        "sendmmsg",
        "recvfrom",
        "recvmsg",
        "recvmmsg",
        "shutdown",
        "setsockopt",
        "getsockopt",
        "recvmmsg_time64",
    ]
    .iter()
    .any(|p| has(p))
    {
        out.push(TraceClass::Network);
    }
    if [
        "mmap",
        "munmap",
        "mprotect",
        "mremap",
        "madvise",
        "brk",
        "sbrk",
        "remap_file_pages",
        "mlock",
        "munlock",
        "mlockall",
        "munlockall",
        "mincore",
        "msync",
        "pkey_mprotect",
        "shmat",
        "shmdt",
        "shmget",
        "shmctl",
        "memfd_create",
    ]
    .iter()
    .any(|p| has(p))
    {
        out.push(TraceClass::Memory);
    }
    if [
        "fork",
        "vfork",
        "clone",
        "clone3",
        "execve",
        "execveat",
        "wait4",
        "waitid",
        "waitpid",
        "exit",
        "exit_group",
        "getpid",
        "getppid",
        "gettid",
        "set_tid_address",
        "set_robust_list",
        "prctl",
        "arch_prctl",
        "ptrace",
        "process_vm_readv",
        "process_vm_writev",
        "unshare",
        "setns",
        "sched_setaffinity",
        "sched_getaffinity",
        "sched_yield",
        "sched_get_priority_max",
        "sched_get_priority_min",
        "sched_setscheduler",
        "sched_getscheduler",
        "sched_setparam",
        "sched_getparam",
        "restart_syscall",
        "kexec_load",
        "kexec_file_load",
        "finit_module",
        "delete_module",
        "init_module",
        "iopl",
        "ioperm",
        "reboot",
        "syslog",
        "acct",
        "capget",
        "capset",
        "personality",
        "setdomainname",
        "sethostname",
        "sysinfo",
        "times",
        "uname",
    ]
    .iter()
    .any(|p| has(p))
    {
        out.push(TraceClass::Process);
    }
    if [
        "dup",
        "dup2",
        "dup3",
        "pipe",
        "pipe2",
        "fcntl",
        "ioctl",
        "flock",
        "select",
        "pselect6",
        "poll",
        "ppoll",
        "epoll_create",
        "epoll_create1",
        "epoll_ctl",
        "epoll_wait",
        "epoll_pwait",
        "epoll_pwait2",
        "eventfd",
        "eventfd2",
        "signalfd",
        "signalfd4",
        "timerfd_create",
        "timerfd_settime",
        "timerfd_gettime",
        "inotify_init",
        "inotify_init1",
        "inotify_add_watch",
        "inotify_rm_watch",
        "fanotify_init",
        "fanotify_mark",
        "perf_event_open",
        "bpf",
        "close_range",
        "closefrom",
        "openat2",
        "getdents",
        "getdents64",
        "pread64",
        "pwrite64",
        "preadv",
        "pwritev",
        "preadv2",
        "pwritev2",
        "lseek",
        "_llseek",
        "read",
        "write",
        "pread",
        "pwrite",
        "readv",
        "writev",
        "preadv",
        "pwritev",
    ]
    .iter()
    .any(|p| has(p))
    {
        out.push(TraceClass::Desc);
    }
    if [
        "kill",
        "tkill",
        "tgkill",
        "rt_sigaction",
        "rt_sigprocmask",
        "rt_sigpending",
        "rt_sigtimedwait",
        "rt_sigqueueinfo",
        "rt_sigsuspend",
        "sigaltstack",
        "signalfd",
        "pidfd_send_signal",
        "process_madvise",
    ]
    .iter()
    .any(|p| has(p))
    {
        out.push(TraceClass::Signal);
    }
    out
}

/// strace-style `-e trace=` filter: names, `%classes`, `!` negation,
/// and `none`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TraceFilter {
    /// Explicit syscall names included.
    pub names: BTreeSet<String>,
    /// Classes included (`%file` etc.).
    pub classes: BTreeSet<TraceClass>,
    /// Explicit names excluded (strace `!name`).
    pub excluded: BTreeSet<String>,
    /// When true, nothing matches (strace `trace=none`).
    pub none: bool,
}

impl TraceFilter {
    /// Empty filter = trace everything.
    pub fn all() -> Self {
        Self::default()
    }

    /// Parse a strace-style trace spec: `read,write`, `%file`, `!open`,
    /// comma-separated mixes, or `none`.
    pub fn parse(spec: &str) -> Result<Self, FilterError> {
        let mut f = Self::default();
        for tok in spec.split(',') {
            let t = tok.trim();
            if t.is_empty() {
                continue;
            }
            if t == "all" {
                continue;
            }
            if t == "none" {
                f.none = true;
                continue;
            }
            if let Some(rest) = t.strip_prefix('!') {
                if rest.is_empty() {
                    return Err(FilterError::BadToken(t.to_string()));
                }
                f.excluded.insert(rest.to_string());
            } else if let Some(class) = TraceClass::parse(t) {
                f.classes.insert(class);
            } else {
                f.names.insert(t.to_string());
            }
        }
        Ok(f)
    }

    /// Whether the filter is empty (match-all).
    pub fn is_empty(&self) -> bool {
        !self.none && self.names.is_empty() && self.classes.is_empty() && self.excluded.is_empty()
    }

    /// Whether an event passes the filter.
    pub fn matches(&self, ev: &TraceEvent) -> bool {
        if self.none {
            return false;
        }
        let name = ev.name.as_deref().unwrap_or("");
        if self.excluded.contains(name) {
            return false;
        }
        if self.is_empty() {
            return true;
        }
        if self.names.contains(name) {
            return true;
        }
        class_of(name).iter().any(|c| self.classes.contains(c))
    }
}

/// Filter parse errors.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum FilterError {
    /// Empty or malformed token.
    #[error("bad trace token: {0}")]
    BadToken(String),
}

/// Build trace events from enter/exit records.
#[derive(Debug, Default)]
pub struct TraceBuilder {
    next_seq: u64,
    pending: std::collections::BTreeMap<u64, (u32, i64, Option<String>, Vec<Arg>)>,
    events: Vec<TraceEvent>,
}

/// Handle for a pending syscall entry.
pub type TraceHandle = u64;

impl TraceBuilder {
    /// New builder.
    pub fn new() -> Self {
        Self::default()
    }

    /// Record a syscall entry; returns a handle for `exit`.
    pub fn enter(
        &mut self,
        pid: u32,
        nr: i64,
        name: Option<String>,
        args: Vec<Arg>,
    ) -> TraceHandle {
        let h = self.next_seq;
        self.next_seq += 1;
        self.pending.insert(h, (pid, nr, name, args));
        h
    }

    /// Record a syscall exit for a pending entry, producing an event.
    /// Unknown handles are ignored (defensive; strace attaches late too).
    pub fn exit(&mut self, handle: TraceHandle, result: Result_) -> Option<TraceEvent> {
        let (pid, nr, name, args) = self.pending.remove(&handle)?;
        let seq = self.next_seq;
        self.next_seq += 1;
        let ev = TraceEvent {
            seq,
            pid,
            nr,
            name,
            args,
            result: Some(result),
        };
        self.events.push(ev.clone());
        Some(ev)
    }

    /// Record an unfinished entry as an event immediately (`= ?`).
    pub fn enter_unfinished(
        &mut self,
        pid: u32,
        nr: i64,
        name: Option<String>,
        args: Vec<Arg>,
    ) -> TraceEvent {
        let seq = self.next_seq;
        self.next_seq += 1;
        let ev = TraceEvent {
            seq,
            pid,
            nr,
            name,
            args,
            result: Some(Result_::Unfinished),
        };
        self.events.push(ev.clone());
        ev
    }

    /// All completed events so far.
    pub fn events(&self) -> &[TraceEvent] {
        &self.events
    }

    /// Number of still-pending entries.
    pub fn pending(&self) -> usize {
        self.pending.len()
    }
}

/// Escape a string argument the way strace does for short reads.
fn quote_str(s: &str, max: usize) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for (i, c) in s.chars().enumerate() {
        if i >= max {
            out.push_str("...");
            break;
        }
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            c if c.is_control() => {
                let _ = write!(out, "\\x{:02x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// Render one argument.
pub fn render_arg(a: &Arg) -> String {
    match a {
        Arg::Int(v) => v.to_string(),
        Arg::Fd(v) => format!("{v}"),
        Arg::Null => "NULL".to_string(),
        Arg::Str(s) => quote_str(s, 32),
    }
}

/// Render an event as a strace(1)-style line.
pub fn format_event(ev: &TraceEvent) -> String {
    let fallback;
    let name = match ev.name.as_deref() {
        Some(n) => n,
        None => {
            fallback = format!("syscall_{}", ev.nr);
            &fallback
        }
    };
    let args = ev
        .args
        .iter()
        .map(render_arg)
        .collect::<Vec<_>>()
        .join(", ");
    let ret = match &ev.result {
        None | Some(Result_::Unfinished) => "?".to_string(),
        Some(Result_::Ok(v)) => v.to_string(),
        Some(Result_::Err(e)) => format!("-1 {e}"),
    };
    format!("{}\t{}({}) = {}", ev.pid, name, args, ret)
}

/// Filter events and render lines.
pub fn render(events: &[TraceEvent], filter: &TraceFilter) -> Vec<String> {
    events
        .iter()
        .filter(|e| filter.matches(e))
        .map(format_event)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filter_parse_names_classes_negation() {
        let f = TraceFilter::parse("read,write,%network,!sendto").unwrap();
        assert!(f.names.contains("read"));
        assert!(f.classes.contains(&TraceClass::Network));
        assert!(f.excluded.contains("sendto"));
        assert!(!f.none);
        let n = TraceFilter::parse("none").unwrap();
        assert!(n.none);
        assert!(TraceFilter::parse("!").is_err());
    }

    #[test]
    fn filter_matches_by_name_class_exclusion() {
        let f = TraceFilter::parse("%file").unwrap();
        let open = TraceEvent {
            seq: 1,
            pid: 1,
            nr: 2,
            name: Some("open".into()),
            args: vec![],
            result: None,
        };
        let sock = TraceEvent {
            seq: 2,
            pid: 1,
            nr: 41,
            name: Some("socket".into()),
            args: vec![],
            result: None,
        };
        assert!(f.matches(&open));
        assert!(!f.matches(&sock));
        let ex = TraceFilter::parse("%file,!open").unwrap();
        assert!(!ex.matches(&open));
    }

    #[test]
    fn class_of_buckets() {
        assert!(class_of("openat").contains(&TraceClass::File));
        assert!(class_of("connect").contains(&TraceClass::Network));
        assert!(class_of("mmap").contains(&TraceClass::Memory));
        assert!(class_of("clone").contains(&TraceClass::Process));
        assert!(class_of("ioctl").contains(&TraceClass::Desc));
        assert!(class_of("rt_sigaction").contains(&TraceClass::Signal));
        assert!(class_of("read").contains(&TraceClass::Desc));
        assert!(class_of("nosuchsyscall").is_empty());
    }

    #[test]
    fn builder_enter_exit_produces_event() {
        let mut b = TraceBuilder::new();
        let h = b.enter(
            42,
            0,
            Some("read".into()),
            vec![Arg::Fd(0), Arg::Null, Arg::Int(128)],
        );
        let ev = b.exit(h, Result_::Ok(6)).unwrap();
        assert_eq!(ev.pid, 42);
        assert_eq!(ev.result, Some(Result_::Ok(6)));
        assert_eq!(b.events().len(), 1);
        assert_eq!(b.pending(), 0);
        assert!(b.exit(999, Result_::Ok(0)).is_none());
    }

    #[test]
    fn format_event_strace_style() {
        let ev = TraceEvent {
            seq: 1,
            pid: 100,
            nr: 0,
            name: Some("read".into()),
            args: vec![Arg::Fd(0), Arg::Str("hi\n".into()), Arg::Int(4096)],
            result: Some(Result_::Ok(3)),
        };
        assert_eq!(format_event(&ev), "100\tread(0, \"hi\\n\", 4096) = 3");
        let un = TraceEvent {
            result: Some(Result_::Unfinished),
            ..ev.clone()
        };
        assert!(format_event(&un).ends_with("= ?"));
        let err = TraceEvent {
            result: Some(Result_::Err("ENOENT".into())),
            ..ev
        };
        assert!(format_event(&err).ends_with("= -1 ENOENT"));
    }

    #[test]
    fn quote_str_truncates() {
        let long = "x".repeat(100);
        let q = quote_str(&long, 32);
        assert!(q.contains("..."));
        assert!(q.len() < 50);
    }
}
