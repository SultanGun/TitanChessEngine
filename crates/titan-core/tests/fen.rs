use titan_core::{parse_fen, FenError, Position, START_FEN};

const ROUND_TRIP_FENS: &[&str] = &[
    START_FEN,
    "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1",
    "8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1",
    "rnbqkbnr/pppp1ppp/8/4p3/4P3/8/PPPP1PPP/RNBQKBNR w KQkq e6 0 2",
    "4k3/8/8/8/8/8/8/4K2R w K - 7 12",
];

#[test]
fn fen_round_trip() {
    for fen in ROUND_TRIP_FENS {
        let pos = parse_fen(fen).unwrap_or_else(|e| panic!("parse {fen:?}: {e}"));
        assert_eq!(pos.to_fen(), *fen, "round-trip mismatch for {fen:?}");
    }
}

#[test]
fn startpos_is_initial() {
    assert_eq!(Position::initial().to_fen(), START_FEN);
}

#[test]
fn fen_defaults_for_omitted_clocks() {
    let pos = parse_fen("4k3/8/8/8/8/8/8/4K3 w - -").unwrap();
    assert_eq!(pos.halfmove_clock(), 0);
    assert_eq!(pos.fullmove_number(), 1);
}

#[test]
fn invalid_fens_are_rejected() {
    let cases: &[(&str, &str)] = &[
        ("8/8/8/8/8/8/8/8 w - - 0 1", "missing king"),
        ("4k3/8/8/8/8/8/8/2K1K3 w - - 0 1", "two white kings"),
        ("P3k3/8/8/8/8/8/8/4K3 w - - 0 1", "pawn on back rank"),
        ("8/8/8/8/8/8/4k3/4K3 w - - 0 1", "adjacent kings"),
        ("4k3/8/8/8/8/8/4q3/4K3 b - - 0 1", "opponent in check"),
        ("4k3/8/8/8/8/8/8/4K3 x - - 0 1", "bad side field"),
        ("4k3/8/8/8/8/8/8/4K3 w X - 0 1", "bad castling field"),
        ("4k3/8/8/8/8/8/8/4K3 w - z9 0 1", "bad en-passant field"),
        ("4k3/8/8/8/8/8/8/4K3 w - - x 1", "bad halfmove"),
        ("4k3/8/8/8/8/8/8/4K3 w - - 0 0", "zero fullmove"),
        ("4k3/8/8/8/8/8/8/4K3 w K - 0 1", "castling without rook"),
        ("4k3/8/8/8/8/8/8/4K3 w - e6 0 1", "en passant without pawn"),
        ("9/8/8/8/8/8/8/4K2k w - - 0 1", "invalid digit 9"),
        ("4k3/8/8/8/8/8/8/4K2x w - - 0 1", "invalid piece char"),
        (
            "4k3/8/8/8/8/8/8 w - - 0 1",
            "only 7 ranks present in string",
        ),
        (
            "4k3/8/8/8/8/8/8/4K3 w - -",
            "too few fields is accepted as 4-field? no - placeholder",
        ),
    ];
    // All but the last placeholder must be errors; the last is a 4-field FEN
    // and is intentionally valid, so handle it separately.
    for (fen, why) in &cases[..cases.len() - 1] {
        assert!(
            parse_fen(fen).is_err(),
            "expected rejection ({why}) for {fen:?}"
        );
    }
    assert!(
        parse_fen(cases[cases.len() - 1].0).is_ok(),
        "4-field FEN without clocks must parse"
    );
}

#[test]
fn specific_error_kinds() {
    assert_eq!(
        parse_fen("8/8/8/8/8/8/8/8 w - - 0 1"),
        Err(FenError::MissingKing {
            color: titan_core::Color::White
        })
    );
    assert!(matches!(
        parse_fen("4k3/8/8/8/8/8/8/3KK3 w - - 0 1"),
        Err(FenError::MultipleKings { .. })
    ));
    assert!(matches!(
        parse_fen("8/8/8/8/8/8/4k3/4K3 w - - 0 1"),
        Err(FenError::AdjacentKings)
    ));
}
