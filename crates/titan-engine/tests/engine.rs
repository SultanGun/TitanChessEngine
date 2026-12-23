use std::time::Duration;

use titan_core::{generate_legal, Position};
use titan_engine::{Engine, WorkerEvent};
use titan_protocol::uci::{parse_uci_line, GoParams, UciCommand};
use titan_search::SearchLimits;

fn send(engine: &mut Engine, line: &str) {
    let cmd = parse_uci_line(line).unwrap_or_else(|e| panic!("parse {line:?}: {e}"));
    engine
        .handle(&cmd)
        .unwrap_or_else(|e| panic!("handle {line:?}: {e}"));
}

fn collect_until_done(engine: &mut Engine, timeout: Duration) -> Vec<WorkerEvent> {
    let start = std::time::Instant::now();
    let mut events = Vec::new();
    loop {
        match engine.poll_event() {
            Some(ev @ WorkerEvent::Info(_)) => events.push(ev),
            Some(done @ WorkerEvent::Done(_)) => {
                events.push(done);
                return events;
            }
            None => {
                assert!(
                    start.elapsed() < timeout,
                    "worker did not finish in {timeout:?}"
                );
                std::thread::sleep(Duration::from_millis(2));
            }
        }
    }
}

#[test]
fn handshake_lines() {
    let mut e = Engine::new();
    let cmd = parse_uci_line("uci").unwrap();
    let lines = e.handle(&cmd).unwrap();
    assert!(lines.iter().any(|l| l.contains("id name")), "{lines:?}");
    assert!(lines.iter().any(|l| l == "uciok"), "{lines:?}");
    let cmd = parse_uci_line("isready").unwrap();
    assert_eq!(e.handle(&cmd).unwrap(), vec!["readyok".to_string()]);
}

#[test]
fn depth_search_emits_infos_then_exactly_one_done() {
    let mut e = Engine::new();
    send(&mut e, "position startpos");
    send(&mut e, "go depth 3");
    let events = collect_until_done(&mut e, Duration::from_secs(30));
    let dones: Vec<_> = events
        .iter()
        .filter(|ev| matches!(ev, WorkerEvent::Done(_)))
        .collect();
    assert_eq!(dones.len(), 1);
    // Completed-iteration infos precede Done, depths strictly increasing.
    let mut last_depth = 0u32;
    for ev in &events {
        if let WorkerEvent::Info(info) = ev {
            assert!(info.depth > last_depth);
            last_depth = info.depth;
        }
    }
    if let WorkerEvent::Done(r) = events.last().unwrap() {
        assert_eq!(r.completed_depth, 3);
        let best = r.best_move.unwrap();
        assert!(generate_legal(e.position()).contains(&best));
        assert_eq!(r.principal_variation.first(), Some(&best));
    }
    assert!(!e.is_searching());
}

#[test]
fn stop_during_infinite_search_returns_bestmove() {
    let mut e = Engine::new();
    send(
        &mut e,
        "position fen r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1",
    );
    send(&mut e, "go infinite");
    std::thread::sleep(Duration::from_millis(50));
    e.request_stop();
    let events = collect_until_done(&mut e, Duration::from_secs(30));
    let dones: usize = events
        .iter()
        .filter(|ev| matches!(ev, WorkerEvent::Done(_)))
        .count();
    assert_eq!(dones, 1);
    if let WorkerEvent::Done(r) = events.last().unwrap() {
        let best = r.best_move.expect("stop must still yield a move");
        assert!(generate_legal(e.position()).contains(&best));
    }
}

#[test]
fn second_go_supersedes_search() {
    let mut e = Engine::new();
    send(&mut e, "position startpos");
    send(&mut e, "go infinite");
    std::thread::sleep(Duration::from_millis(30));
    // New go: previous search stopped+discarded internally.
    e.handle(&UciCommand::Go(GoParams {
        depth: Some(2),
        ..GoParams::default()
    }))
    .unwrap();
    let events = collect_until_done(&mut e, Duration::from_secs(30));
    let dones = events
        .iter()
        .filter(|ev| matches!(ev, WorkerEvent::Done(_)))
        .count();
    assert_eq!(dones, 1, "exactly one Done for the accepted go");
    if let WorkerEvent::Done(r) = events.last().unwrap() {
        assert_eq!(r.completed_depth, 2);
    }
}

#[test]
fn invalid_position_preserves_previous() {
    let mut e = Engine::new();
    send(&mut e, "position startpos moves e2e4");
    let before = e.position().to_fen();
    let cmd = parse_uci_line("position startpos moves e2e5").unwrap();
    assert!(e.handle(&cmd).is_err());
    assert_eq!(e.position().to_fen(), before);
    let bad_fen = parse_uci_line("position fen 8/8/8/8/8/8/8/8 w - - 0 1").unwrap();
    assert!(e.handle(&bad_fen).is_err());
    assert_eq!(e.position().to_fen(), before);
}

#[test]
fn mated_and_stalemated_roots_have_no_move() {
    let mut e = Engine::new();
    send(
        &mut e,
        "position fen rnb1kbnr/pppp1ppp/8/4p3/6Pq/5P2/PPPPP2P/RNBQKBNR w KQkq - 1 3",
    );
    send(&mut e, "go depth 2");
    let events = collect_until_done(&mut e, Duration::from_secs(10));
    if let WorkerEvent::Done(r) = events.last().unwrap() {
        assert_eq!(r.best_move, None);
    } else {
        panic!("expected Done");
    }

    let mut e2 = Engine::new();
    send(&mut e2, "position fen 7k/5Q2/6K1/8/8/8/8/8 b - - 0 1");
    send(&mut e2, "go depth 2");
    let events = collect_until_done(&mut e2, Duration::from_secs(10));
    if let WorkerEvent::Done(r) = events.last().unwrap() {
        assert_eq!(r.best_move, None);
    } else {
        panic!("expected Done");
    }
}

#[test]
fn limits_produce_bounded_searches() {
    let mut e = Engine::new();
    send(&mut e, "position startpos");
    e.start_search(SearchLimits {
        max_depth: 64,
        max_nodes: 1_000,
        ..SearchLimits::new()
    });
    let events = collect_until_done(&mut e, Duration::from_secs(10));
    if let WorkerEvent::Done(r) = events.last().unwrap() {
        assert!(
            r.stats.total_nodes() <= 1_000,
            "nodes={}",
            r.stats.total_nodes()
        );
        let _ = Position::initial();
    } else {
        panic!("expected Done");
    }
}
