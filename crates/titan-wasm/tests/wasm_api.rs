//! Native-side tests for the WASM payload logic. `#[wasm_bindgen]`
//! functions themselves are exercised in the real browser (M4 integration
//! script); everything they delegate to is verified here natively.

use titan_wasm::{analyze as _unused, evaluate_fen, legal_moves_uci, perft_for_fen};

#[test]
fn perft_and_legal_moves_still_work() {
    assert_eq!(
        perft_for_fen(
            "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
            3
        )
        .unwrap(),
        8902
    );
    let moves =
        legal_moves_uci("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1").unwrap();
    assert_eq!(moves.len(), 20);
    assert!(moves.iter().any(|m| m == "e2e4"));
}

#[test]
fn invalid_fen_errors_are_typed_not_panics() {
    assert!(perft_for_fen("8/8/8/8/8/8/8/8 w - - 0 1", 1).is_err());
    assert!(legal_moves_uci("garbage").is_err());
    assert!(evaluate_fen("").is_err());
}

#[test]
fn startpos_evaluates_zero() {
    assert_eq!(
        evaluate_fen("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1").unwrap(),
        0
    );
}

// Referenced to keep the import honest (bindgen fns exist in the API).
#[allow(dead_code)]
fn _bindgen_surface_exists() {
    let _ = _unused;
}
