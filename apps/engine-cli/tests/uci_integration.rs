//! Integration tests: launch the real `titan` executable and talk UCI
//! over stdin/stdout. All waits are bounded; every failure path kills the
//! child instead of hanging CI.

use std::io::{BufRead, BufReader, Write};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{channel, Receiver};
use std::time::{Duration, Instant};

struct EngineProc {
    child: Child,
    stdin: Option<ChildStdin>,
    lines: Receiver<String>,
}

impl EngineProc {
    fn spawn() -> EngineProc {
        let exe = env!("CARGO_BIN_EXE_titan");
        let mut child = Command::new(exe)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .expect("spawn titan");
        let stdin = child.stdin.take().unwrap();
        let stdout = child.stdout.take().unwrap();
        let (tx, rx) = channel::<String>();
        std::thread::spawn(move || {
            let reader = BufReader::new(stdout);
            for line in reader.lines() {
                let Ok(line) = line else { break };
                if tx.send(line).is_err() {
                    break;
                }
            }
        });
        EngineProc {
            child,
            stdin: Some(stdin),
            lines: rx,
        }
    }

    fn send(&mut self, line: &str) {
        let stdin = self.stdin.as_mut().expect("stdin already closed");
        writeln!(stdin, "{line}").expect("write to engine stdin");
        let _ = stdin.flush();
    }

    fn collect_until(&self, pred: impl Fn(&str) -> bool, timeout: Duration) -> Vec<String> {
        let start = Instant::now();
        let mut out = Vec::new();
        while start.elapsed() < timeout {
            if let Ok(line) = self.lines.recv_timeout(Duration::from_millis(100)) {
                let done = pred(&line);
                out.push(line);
                if done {
                    return out;
                }
            }
        }
        panic!("timed out after {timeout:?}; collected so far: {out:?}");
    }

    fn quit_and_wait(&mut self) {
        self.send("quit");
        let start = Instant::now();
        loop {
            match self.child.try_wait() {
                Ok(Some(status)) => {
                    assert!(status.success(), "engine exited with {status}");
                    return;
                }
                Ok(None) => {
                    assert!(
                        start.elapsed() < Duration::from_secs(10),
                        "engine did not quit"
                    );
                    std::thread::sleep(Duration::from_millis(20));
                }
                Err(e) => panic!("wait failed: {e}"),
            }
        }
    }
}

impl Drop for EngineProc {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn assert_only_protocol(lines: &[String]) {
    for line in lines {
        assert!(
            line.starts_with("id ")
                || line.starts_with("uciok")
                || line.starts_with("readyok")
                || line.starts_with("info ")
                || line.starts_with("bestmove ")
                || line.starts_with("option "),
            "non-protocol stdout line: {line:?}"
        );
    }
}

fn bestmove_count(lines: &[String]) -> usize {
    lines.iter().filter(|l| l.starts_with("bestmove ")).count()
}

#[test]
fn handshake_and_ready() {
    let mut e = EngineProc::spawn();
    e.send("uci");
    let lines = e.collect_until(|l| l == "uciok", Duration::from_secs(10));
    assert!(lines.iter().any(|l| l.starts_with("id name")), "{lines:?}");
    e.send("isready");
    let lines = e.collect_until(|l| l == "readyok", Duration::from_secs(10));
    assert_only_protocol(&lines);
    e.quit_and_wait();
}

#[test]
fn startpos_depth_search() {
    let mut e = EngineProc::spawn();
    e.send("position startpos");
    e.send("go depth 3");
    let lines = e.collect_until(|l| l.starts_with("bestmove "), Duration::from_secs(60));
    assert_eq!(bestmove_count(&lines), 1, "{lines:?}");
    assert_only_protocol(&lines);
    // info lines carry completed depths only
    for line in &lines {
        if line.starts_with("info depth ") {
            assert!(line.contains("score "), "{line}");
            assert!(line.contains("nodes "), "{line}");
        }
    }
    e.quit_and_wait();
}

#[test]
fn fen_and_history_search() {
    let mut e = EngineProc::spawn();
    e.send("position fen r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1");
    e.send("go depth 2");
    let lines = e.collect_until(|l| l.starts_with("bestmove "), Duration::from_secs(60));
    assert_eq!(bestmove_count(&lines), 1);
    assert_only_protocol(&lines);

    e.send("position startpos moves e2e4 e7e5 g1f3");
    e.send("go depth 2");
    let lines = e.collect_until(|l| l.starts_with("bestmove "), Duration::from_secs(60));
    assert_eq!(bestmove_count(&lines), 1);
    e.quit_and_wait();
}

#[test]
fn node_and_movetime_limits() {
    let mut e = EngineProc::spawn();
    e.send("position startpos");
    e.send("go nodes 5000");
    let lines = e.collect_until(|l| l.starts_with("bestmove "), Duration::from_secs(60));
    assert_eq!(bestmove_count(&lines), 1);

    e.send("go movetime 100");
    let start = Instant::now();
    let lines = e.collect_until(|l| l.starts_with("bestmove "), Duration::from_secs(30));
    assert_eq!(bestmove_count(&lines), 1);
    assert!(
        start.elapsed() < Duration::from_secs(10),
        "movetime search overran"
    );
    e.quit_and_wait();
}

#[test]
fn stop_during_infinite_search() {
    let mut e = EngineProc::spawn();
    e.send("position fen r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1");
    e.send("go infinite");
    std::thread::sleep(Duration::from_millis(150));
    e.send("stop");
    let lines = e.collect_until(|l| l.starts_with("bestmove "), Duration::from_secs(30));
    assert_eq!(
        bestmove_count(&lines),
        1,
        "exactly one bestmove after stop: {lines:?}"
    );
    assert_only_protocol(&lines);
    e.quit_and_wait();
}

#[test]
fn malformed_and_invalid_input_does_not_crash() {
    let mut e = EngineProc::spawn();
    for bad in [
        "",
        "ponderhit",
        "go depth x",
        "position fen 8/8/8/8/8/8/8/8 w - - 0 1",
        "position startpos moves e2e5",
        "position banana",
    ] {
        e.send(bad);
    }
    // Engine must still answer correctly afterwards (previous position
    // preserved: startpos default).
    e.send("isready");
    let lines = e.collect_until(|l| l == "readyok", Duration::from_secs(10));
    assert_only_protocol(&lines);
    e.send("go depth 1");
    let lines = e.collect_until(|l| l.starts_with("bestmove "), Duration::from_secs(30));
    assert_eq!(bestmove_count(&lines), 1);
    e.quit_and_wait();
}

#[test]
fn checkmate_and_stalemate_bestmove_none() {
    let mut e = EngineProc::spawn();
    e.send("position fen rnb1kbnr/pppp1ppp/8/4p3/6Pq/5P2/PPPPP2P/RNBQKBNR w KQkq - 1 3");
    e.send("go depth 2");
    let lines = e.collect_until(|l| l.starts_with("bestmove "), Duration::from_secs(30));
    assert!(lines.iter().any(|l| l == "bestmove (none)"), "{lines:?}");

    e.send("position fen 7k/5Q2/6K1/8/8/8/8/8 b - - 0 1");
    e.send("go depth 2");
    let lines = e.collect_until(|l| l.starts_with("bestmove "), Duration::from_secs(30));
    assert!(lines.iter().any(|l| l == "bestmove (none)"), "{lines:?}");
    e.quit_and_wait();
}

#[test]
fn ucinewgame_and_repeated_position_changes() {
    let mut e = EngineProc::spawn();
    for _ in 0..3 {
        e.send("ucinewgame");
        e.send("position startpos moves e2e4");
        e.send("go depth 1");
        let lines = e.collect_until(|l| l.starts_with("bestmove "), Duration::from_secs(30));
        assert_eq!(bestmove_count(&lines), 1);
    }
    e.quit_and_wait();
}

#[test]
fn eof_terminates_cleanly() {
    let mut e = EngineProc::spawn();
    e.send("uci");
    let _ = e.collect_until(|l| l == "uciok", Duration::from_secs(10));
    drop(e.stdin.take());
    // stdin dropped → EOF: process must exit by itself.
    let start = Instant::now();
    loop {
        match e.child.try_wait() {
            Ok(Some(status)) => {
                assert!(status.success(), "EOF exit status {status}");
                return;
            }
            Ok(None) => {
                assert!(start.elapsed() < Duration::from_secs(10), "no exit on EOF");
                std::thread::sleep(Duration::from_millis(20));
            }
            Err(err) => panic!("wait: {err}"),
        }
    }
}
