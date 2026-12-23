//! TITAN standalone UCI engine: stdin commands → stdout protocol lines.
//! Everything else (including this file's diagnostics) goes to stderr.
//!
//! Loop shape: blocking line reads are interleaved with non-blocking
//! drains of search-worker events. stdin is fed by a helper thread over a
//! channel so the main loop can poll events while waiting for input.
//!
//! Termination rules (exactly one bestmove per accepted `go`):
//! - `quit` while searching: stop is requested, the worker's final
//!   bestmove is printed, then the process exits.
//! - stdin EOF while searching: same as `quit`.
//! - `quit` while idle: exit immediately (no bestmove).

use std::io::{BufRead, BufReader, Write};
use std::sync::mpsc::{channel, RecvTimeoutError};
use std::time::Duration;

use titan_engine::{Engine, WorkerEvent};
use titan_protocol::uci::{
    format_bestmove, format_final_info, format_info, parse_uci_line, UciCommand,
};
use titan_search::SearchResult;

const POLL: Duration = Duration::from_millis(5);

fn print_info(out: &mut impl Write, info: &titan_search::IterationInfo) {
    let ms = info.elapsed.as_millis() as u64;
    let _ = writeln!(out, "{}", format_info(info, ms));
    let _ = out.flush();
}

fn print_result(out: &mut impl Write, result: &SearchResult) {
    // No duplicate final-info line: per-iteration `info` lines already
    // carry the completed depths. When zero iterations completed
    // (e.g. immediate stop), emit one honest depth-0 info line so GUIs
    // still get score/nodes context.
    if result.completed_depth == 0 {
        let _ = writeln!(out, "{}", format_final_info(result));
    }
    let _ = writeln!(out, "{}", format_bestmove(result));
    let _ = out.flush();
}

/// Block (printing queued infos) until the running search emits Done via
/// the poll loop. Returns the result; the caller prints it exactly once.
fn drain_until_done(engine: &mut Engine, out: &mut impl Write) -> Option<SearchResult> {
    loop {
        match engine.poll_event() {
            Some(WorkerEvent::Info(info)) => print_info(out, &info),
            Some(WorkerEvent::Done(result)) => return Some(result),
            None => {
                if !engine.is_searching() {
                    return None;
                }
                std::thread::sleep(POLL);
            }
        }
    }
}

fn main() {
    let stdin = std::io::stdin();
    let mut reader = BufReader::new(stdin);
    let stdout = std::io::stdout();
    let mut out = stdout.lock();

    let (line_tx, line_rx) = channel::<String>();
    std::thread::spawn(move || loop {
        let mut line = String::new();
        match reader.read_line(&mut line) {
            Ok(0) => break,
            Ok(_) => {
                if line_tx.send(line).is_err() {
                    break;
                }
            }
            Err(_) => break,
        }
    });

    let mut engine = Engine::new();

    'outer: loop {
        while let Some(ev) = engine.poll_event() {
            match ev {
                WorkerEvent::Info(info) => print_info(&mut out, &info),
                WorkerEvent::Done(result) => print_result(&mut out, &result),
            }
        }

        match line_rx.recv_timeout(POLL) {
            Ok(line) => {
                let trimmed = line.trim();
                if trimmed.is_empty() {
                    continue 'outer;
                }
                match parse_uci_line(trimmed) {
                    Ok(UciCommand::Quit) => {
                        // Stop the search (if any) but still emit its one
                        // bestmove before exiting.
                        engine.request_stop();
                        if let Some(result) = drain_until_done(&mut engine, &mut out) {
                            print_result(&mut out, &result);
                        }
                        engine.shutdown();
                        break 'outer;
                    }
                    Ok(UciCommand::Stop) => {
                        engine.request_stop();
                        if let Some(result) = drain_until_done(&mut engine, &mut out) {
                            print_result(&mut out, &result);
                        }
                    }
                    Ok(cmd) => match engine.handle(&cmd) {
                        Ok(lines) => {
                            for l in lines {
                                let _ = writeln!(out, "{l}");
                            }
                            let _ = out.flush();
                        }
                        Err(e) => eprintln!("info string error: {e}"),
                    },
                    Err(parse_err) => {
                        eprintln!("info string parse error: {parse_err}");
                    }
                }
            }
            Err(RecvTimeoutError::Timeout) => continue 'outer,
            Err(RecvTimeoutError::Disconnected) => {
                // stdin EOF: same contract as `quit`.
                engine.request_stop();
                if let Some(result) = drain_until_done(&mut engine, &mut out) {
                    print_result(&mut out, &result);
                }
                engine.shutdown();
                break 'outer;
            }
        }
    }
}
