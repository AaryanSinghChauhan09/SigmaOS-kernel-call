#![forbid(unsafe_code)]

//! kernel-call — syscall trace replay/format CLI.
//!
//! Commands:
//!   demo                 synthetic trace through filter+format
//!   classes              list trace classes
//!   replay <file.jsonl> [trace-spec]   render JSONL records strace-style
//!
//! JSONL record formats (one per line):
//!   {"seq":N,"pid":P,"nr":N,"name":"open","args":[...],"result":{"ok":3}}
//!   {"seq":N,"pid":P,"nr":N,"name":"read","args":[...],"unfinished":true}
//!   result may be {"ok":N} | {"err":"ENOENT"} | absent (unfinished)

use sigmaos_kernel_call_lib::trace::{self, Arg, Result_, TraceEvent, TraceFilter};
use std::io::{BufRead, BufReader};
use std::process::ExitCode;

#[derive(serde::Deserialize)]
struct RawEvent {
    seq: u64,
    pid: u32,
    nr: i64,
    name: Option<String>,
    #[serde(default)]
    args: Vec<Arg>,
    result: Option<RawResult>,
}

#[derive(serde::Deserialize)]
#[serde(untagged)]
enum RawResult {
    Ok { ok: i64 },
    Err { err: String },
}

fn to_event(r: RawEvent) -> TraceEvent {
    let result = r.result.map(|rr| match rr {
        RawResult::Ok { ok } => Result_::Ok(ok),
        RawResult::Err { err } => Result_::Err(err),
    });
    TraceEvent {
        seq: r.seq,
        pid: r.pid,
        nr: r.nr,
        name: r.name,
        args: r.args,
        result,
    }
}

fn load_jsonl(path: &str) -> Result<Vec<TraceEvent>, String> {
    let f = std::fs::File::open(path).map_err(|e| format!("open {path}: {e}"))?;
    let mut out = Vec::new();
    for (i, line) in BufReader::new(f).lines().enumerate() {
        let line = line.map_err(|e| format!("read line {}: {e}", i + 1))?;
        if line.trim().is_empty() {
            continue;
        }
        let raw: RawEvent =
            serde_json::from_str(&line).map_err(|e| format!("parse line {}: {e}", i + 1))?;
        out.push(to_event(raw));
    }
    Ok(out)
}

fn demo() -> ExitCode {
    use trace::{TraceBuilder, TraceClass};
    let mut b = TraceBuilder::new();
    let h1 = b.enter(
        100,
        257,
        Some("openat".into()),
        vec![
            Arg::Fd(100),
            Arg::Str("/etc/passwd".into()),
            Arg::Int(0),
            Arg::Int(0),
        ],
    );
    let h2 = b.enter(
        100,
        0,
        Some("read".into()),
        vec![Arg::Fd(3), Arg::Str("root:x:0:0".into()), Arg::Int(1024)],
    );
    let h3 = b.enter(
        101,
        41,
        Some("socket".into()),
        vec![Arg::Int(2), Arg::Int(1), Arg::Int(0)],
    );
    b.exit(h2, Result_::Ok(9)).unwrap();
    b.exit(h1, Result_::Ok(3)).unwrap();
    b.exit(h3, Result_::Err("EAFNOSUPPORT".into())).unwrap();
    let evs = b.events();
    println!("# all events:");
    for l in trace::render(evs, &TraceFilter::all()) {
        println!("{l}");
    }
    println!("# -e trace=%file:");
    let f = TraceFilter::parse("%file").unwrap();
    for l in trace::render(evs, &f) {
        println!("{l}");
    }
    println!("# -e trace=%desc,!read:");
    let f2 = TraceFilter::parse("%desc,!read").unwrap();
    for l in trace::render(evs, &f2) {
        println!("{l}");
    }
    println!(
        "# classes: {}",
        TraceClass::ALL
            .iter()
            .map(|c| c.token())
            .collect::<Vec<_>>()
            .join(" ")
    );
    ExitCode::SUCCESS
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(cmd) = args.first().map(String::as_str) else {
        eprintln!("usage: kernel-call demo | classes | replay <file.jsonl> [trace-spec]");
        return ExitCode::from(2);
    };
    match cmd {
        "demo" => demo(),
        "classes" => {
            for c in trace::TraceClass::ALL {
                println!("{}", c.token());
            }
            ExitCode::SUCCESS
        }
        "replay" => {
            let Some(path) = args.get(1) else {
                eprintln!("usage: kernel-call replay <file.jsonl> [trace-spec]");
                return ExitCode::from(2);
            };
            let filter = match args.get(2) {
                Some(spec) => match TraceFilter::parse(spec) {
                    Ok(f) => f,
                    Err(e) => {
                        eprintln!("error: {e}");
                        return ExitCode::from(2);
                    }
                },
                None => TraceFilter::all(),
            };
            match load_jsonl(path) {
                Ok(evs) => {
                    let lines = trace::render(&evs, &filter);
                    for l in &lines {
                        println!("{l}");
                    }
                    eprintln!("# {} events, {} matched", evs.len(), lines.len());
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("error: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        _ => {
            eprintln!("unknown command: {cmd}");
            ExitCode::from(2)
        }
    }
}
