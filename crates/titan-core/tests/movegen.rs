use titan_core::{generate_legal, parse_fen, Color, PieceType};

fn legal_uci(fen: &str) -> Vec<String> {
    let pos = parse_fen(fen).unwrap_or_else(|e| panic!("bad FEN {fen:?}: {e}"));
    let mut moves: Vec<String> = generate_legal(&pos).iter().map(|m| m.to_uci()).collect();
    moves.sort();
    moves
}

#[test]
fn startpos_has_twenty_legal_moves() {
    let moves = legal_uci("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1");
    assert_eq!(moves.len(), 20);
    assert!(moves.contains(&"e2e4".to_string()));
}

#[test]
fn castling_generated_when_legal() {
    let moves = legal_uci("r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 1");
    assert!(
        moves.contains(&"e1g1".to_string()),
        "O-O missing: {moves:?}"
    );
    assert!(
        moves.contains(&"e1c1".to_string()),
        "O-O-O missing: {moves:?}"
    );
}

#[test]
fn castling_through_check_is_illegal() {
    // Black rook on f8 attacks f1 (the king-side transit square) only.
    let moves = legal_uci("5rk1/8/8/8/8/8/8/R3K2R w KQ - 0 1");
    assert!(
        !moves.contains(&"e1g1".to_string()),
        "castled through check: {moves:?}"
    );
    assert!(
        moves.contains(&"e1c1".to_string()),
        "queenside castle should remain legal: {moves:?}"
    );
}

#[test]
fn castling_out_of_check_is_illegal() {
    // Black rook on e8 gives check along the e-file.
    let moves = legal_uci("2k1r3/8/8/8/8/8/8/R3K2R w KQ - 0 1");
    assert!(!moves.contains(&"e1g1".to_string()));
    assert!(!moves.contains(&"e1c1".to_string()));
}

#[test]
fn en_passant_capture_generated() {
    // Black pawn on d5 just double-pushed; c5 pawn may capture e.p. to d6.
    let moves = legal_uci("4k3/8/8/2Pp4/8/8/8/4K3 w - d6 0 1");
    assert!(
        moves.contains(&"c5d6".to_string()),
        "e.p. missing: {moves:?}"
    );
}

#[test]
fn en_passant_pin_is_illegal() {
    // Rank-5 pin: b5 pawn shields the a5 king from the h5 rook; capturing
    // e.p. removes both rank-5 pawns and exposes the king.
    let moves = legal_uci("8/8/8/KPp4r/8/8/8/7k w - c6 0 1");
    assert!(
        !moves.contains(&"b5c6".to_string()),
        "pinned e.p. generated: {moves:?}"
    );
    assert!(
        moves.contains(&"b5b6".to_string()),
        "plain push should be legal: {moves:?}"
    );
}

#[test]
fn promotions_generate_four_moves() {
    let moves = legal_uci("8/P7/8/8/8/8/k6K/8 w - - 0 1");
    for uci in ["a7a8q", "a7a8r", "a7a8b", "a7a8n"] {
        assert!(
            moves.contains(&uci.to_string()),
            "missing promotion {uci}: {moves:?}"
        );
    }
}

#[test]
fn absolutely_pinned_piece_cannot_move() {
    // Knight on e2 is pinned to the e1 king by the e8 rook: no knight moves.
    let moves = legal_uci("4r2k/8/8/8/8/8/4N3/4K3 w - - 0 1");
    assert!(
        !moves.iter().any(|m| m.starts_with("e2")),
        "pinned knight moved: {moves:?}"
    );
}

#[test]
fn checkmate_has_no_legal_moves() {
    // Fool's mate final position: Black mates.
    let pos = parse_fen("rnb1kbnr/pppp1ppp/8/4p3/6Pq/5P2/PPPPP2P/RNBQKBNR w KQkq - 1 3").unwrap();
    assert!(pos.in_check(Color::White));
    assert!(generate_legal(&pos).is_empty());
}

#[test]
fn make_move_updates_state() {
    let pos = parse_fen("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1").unwrap();
    let e4 = pos.find_move_uci("e2e4").unwrap();
    let after = pos.make_move(&e4);
    assert_eq!(after.side_to_move(), Color::Black);
    assert_eq!(after.en_passant_square(), Some(20)); // e3 = file 4, rank 2
    assert_eq!(after.halfmove_clock(), 0);
    assert_eq!(
        after.piece_at(28),
        Some(titan_core::Piece::new(Color::White, PieceType::Pawn))
    );

    let e5 = after.find_move_uci("e7e5").unwrap();
    let after2 = after.make_move(&e5);
    assert_eq!(after2.fullmove_number(), 2);
    assert_eq!(after2.side_to_move(), Color::White);
}
