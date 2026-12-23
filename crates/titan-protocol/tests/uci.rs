use titan_core::{Move, Position, START_FEN};
use titan_protocol::uci::{
    apply_position, format_bestmove, parse_uci_line, score_to_uci, GoParams, UciCommand, UciError,
};
use titan_search::{search_depth, SCORE_MATE};

#[test]
fn handshake_and_control_commands_parse() {
    assert_eq!(parse_uci_line("uci"), Ok(UciCommand::Uci));
    assert_eq!(parse_uci_line("isready"), Ok(UciCommand::IsReady));
    assert_eq!(parse_uci_line("quit"), Ok(UciCommand::Quit));
    assert_eq!(parse_uci_line("stop"), Ok(UciCommand::Stop));
    assert_eq!(parse_uci_line("ucinewgame"), Ok(UciCommand::Ucinewgame));
    assert_eq!(parse_uci_line("debug on"), Ok(UciCommand::DebugOn));
    assert_eq!(parse_uci_line("debug off"), Ok(UciCommand::DebugOff));
    assert_eq!(
        parse_uci_line("uci extra"),
        Err(UciError::UnexpectedArgument { command: "uci" })
    );
}

#[test]
fn position_commands_parse() {
    assert_eq!(
        parse_uci_line("position startpos"),
        Ok(UciCommand::PositionStartpos { moves: vec![] })
    );
    assert_eq!(
        parse_uci_line("position startpos moves e2e4 e7e5"),
        Ok(UciCommand::PositionStartpos {
            moves: vec!["e2e4".into(), "e7e5".into()]
        })
    );
    assert_eq!(
        parse_uci_line("position fen 8/8/8/8/8/8/8/K6k w - - 0 1 moves a1a2"),
        Ok(UciCommand::PositionFen {
            fen: "8/8/8/8/8/8/8/K6k w - - 0 1".into(),
            moves: vec!["a1a2".into()]
        })
    );
    // 4-field FEN (no clocks) is accepted.
    assert!(parse_uci_line("position fen 8/8/8/8/8/8/8/K6k w - -").is_ok());
    // Too few FEN tokens before end-of-line: parser-level rejection.
    assert!(matches!(
        parse_uci_line("position fen 8/8 w"),
        Err(UciError::InvalidFenFields { .. })
    ));
    // 5 tokens pass the parser but fail core FEN validation at apply time.
    let five = parse_uci_line("position fen 8/8 w - -").unwrap();
    assert!(apply_position(&Position::initial(), &five).is_err());
    assert!(matches!(
        parse_uci_line("position banana"),
        Err(UciError::InvalidPositionKind(_))
    ));
    assert!(matches!(
        parse_uci_line("position startpos moves e9e4"),
        Err(UciError::InvalidMove { .. })
    ));
    assert!(matches!(
        parse_uci_line("position"),
        Err(UciError::MissingArgument(_))
    ));
}

#[test]
fn go_commands_parse() {
    assert_eq!(
        parse_uci_line("go depth 3"),
        Ok(UciCommand::Go(GoParams {
            depth: Some(3),
            ..GoParams::default()
        }))
    );
    assert_eq!(
        parse_uci_line("go nodes 1000 movetime 250"),
        Ok(UciCommand::Go(GoParams {
            nodes: Some(1000),
            movetime_ms: Some(250),
            ..GoParams::default()
        }))
    );
    assert_eq!(
        parse_uci_line("go infinite"),
        Ok(UciCommand::Go(GoParams {
            infinite: true,
            ..GoParams::default()
        }))
    );
    assert!(matches!(
        parse_uci_line("go depth x"),
        Err(UciError::InvalidInteger { .. })
    ));
    assert!(matches!(
        parse_uci_line("go depth"),
        Err(UciError::MissingArgument("depth"))
    ));
    assert!(matches!(
        parse_uci_line("go wtime 100"),
        Err(UciError::UnknownCommand(_))
    ));
    assert_eq!(parse_uci_line(""), Err(UciError::Empty));
    assert!(matches!(
        parse_uci_line("ponderhit"),
        Err(UciError::UnknownCommand(_))
    ));
}

#[test]
fn uci_move_round_trip_and_rejection() {
    for uci in ["e2e4", "g1f3", "e7e8q", "a7b8n"] {
        let (from, to, promo) = Move::parse_uci(uci).unwrap();
        let mv = match promo {
            Some(p) => Move::promotion(from, to, p, false),
            None => Move::new(from, to),
        };
        assert_eq!(mv.to_uci(), uci);
    }
    for bad in ["e2e", "e2e4q9", "i2e4", "e9e4", "", "e2 e4"] {
        assert!(Move::parse_uci(bad).is_none(), "{bad:?} must be rejected");
    }
}

#[test]
fn position_apply_replays_and_preserves_on_error() {
    let start = Position::initial();
    let cmd = parse_uci_line("position startpos moves e2e4 e7e5 g1f3").unwrap();
    let after = apply_position(&start, &cmd).unwrap();
    assert_eq!(
        after.to_fen(),
        "rnbqkbnr/pppp1ppp/8/4p3/4P3/5N2/PPPP1PPP/RNBQKB1R b KQkq - 1 2"
    );

    // Illegal move: error, and the caller's position is untouched
    // (apply_position returns Err; Engine keeps its previous position).
    let bad = parse_uci_line("position startpos moves e2e5").unwrap();
    assert!(apply_position(&start, &bad).is_err());
    assert_eq!(start.to_fen(), START_FEN);
}

#[test]
fn invalid_fen_rejected() {
    let cmd = parse_uci_line("position fen 8/8/8/8/8/8/8/8 w - - 0 1").unwrap();
    assert!(apply_position(&Position::initial(), &cmd).is_err());
}

#[test]
fn score_formatting() {
    assert_eq!(score_to_uci(0), "cp 0");
    assert_eq!(score_to_uci(150), "cp 150");
    assert_eq!(score_to_uci(-80), "cp -80");
    assert_eq!(score_to_uci(SCORE_MATE - 1), "mate 1");
    assert_eq!(score_to_uci(-(SCORE_MATE - 1)), "mate -1");
    // Mate in 2 moves = mate delivered at ply 3.
    assert_eq!(score_to_uci(SCORE_MATE - 3), "mate 2");
}

#[test]
fn bestmove_none_when_mated() {
    let p = Position::from_fen("rnb1kbnr/pppp1ppp/8/4p3/6Pq/5P2/PPPPP2P/RNBQKBNR w KQkq - 1 3")
        .unwrap();
    let r = search_depth(&p, 1);
    assert_eq!(format_bestmove(&r), "bestmove (none)");
}
