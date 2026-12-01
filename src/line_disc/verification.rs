//! Machine-checked proofs, by the Kani model checker, for the two pieces of the engine that do index arithmetic on input nobody here chose: the escape
//! parser and the range delete. The editor's
//! invariant is `cursor <= length <= MAXIMUM_LINE_BYTES`, and every edit has to keep it.

use super::*;

/// Asserts a property with a fixed message that a failing run names. Kani 0.68.0 prints a
/// placeholder for an `assert!` message in a `no_std` crate, so the proofs call `kani::assert`.
/// The lint pass compiles these harnesses under clippy against a stand-in for Kani that lacks
/// `kani::assert`, so there the same check is an `assert!`.
macro_rules! property {
    ($condition:expr, $message:literal $(,)?) => {{
        #[cfg(not(clippy))]
        kani::assert($condition, $message);
        #[cfg(clippy)]
        assert!($condition, $message);
    }};
}

/// A sink that keeps nothing: the proofs are about the editor's state, not its echo.
struct Discard;

impl Sink for Discard {
    fn put(&mut self, _bytes: &[u8]) {}
}

/// The longest line a harness starts from. The arithmetic under proof moves bytes by offsets and
/// lengths and does not depend on the capacity, and a solver over a symbolic 256-byte move does
/// not finish; the bound keeps the move small and the offsets fully symbolic below it.
const LONGEST: usize = MAXIMUM_LINE_BYTES;

/// An editor holding any line up to [`LONGEST`] bytes with the cursor anywhere in it, and no
/// history.
fn any_editor() -> LineEditor {
    let mut editor = LineEditor::new();
    let length: usize = kani::any();
    let cursor: usize = kani::any();
    kani::assume(length <= LONGEST && cursor <= length);
    editor.length_bytes = length;
    editor.cursor = cursor;
    editor
}

/// Falsification: replayable `falsifications/line_disc.verification.a_control_sequence_leaves_the_cursor_inside_the_line.patch`
/// **A control sequence leaves the cursor inside the line.** From any line of up to [`LONGEST`] bytes, any cursor, any
/// accumulated parameters and separator count, and any next byte, `continue_escape` ends with
/// `cursor <= length`, and the length does not grow: a digit, a separator, a final byte that moves, deletes or
/// is unknown, and a malformed byte all keep it.
#[kani::proof]
#[kani::unwind(18)]
#[kani::solver(minisat)]
fn a_control_sequence_leaves_the_cursor_inside_the_line() {
    let mut editor = any_editor();
    let state = EscapeState::Csi {
        parameters: [kani::any(), kani::any()],
        n: kani::any(),
    };
    let byte: u8 = kani::any();
    let _ = editor.continue_escape(state, byte, &mut Discard);
    property!(
        editor.cursor <= editor.length_bytes,
        "a control sequence left the cursor past the end of the line",
    );
    property!(
        editor.length_bytes <= LONGEST,
        "a control sequence grew the line",
    );
}

/// Falsification: replayable `falsifications/line_disc.verification.a_range_delete_removes_exactly_its_range.patch`
/// **A range delete removes exactly its range.** From any line and any cursor at or after `a`,
/// `delete_range(a, b)` shortens the line by `b - a`, keeps the bytes outside the range in order,
/// and puts the cursor where the doc comment says: shifted back by the removed count when it was
/// at or past `b`, at `a` when it was inside the range or at `a`.
#[kani::proof]
#[kani::unwind(18)]
#[kani::solver(minisat)]
fn a_range_delete_removes_exactly_its_range() {
    let mut editor = any_editor();
    let (a, b): (usize, usize) = (kani::any(), kani::any());
    kani::assume(a <= b && b <= editor.length_bytes && a <= editor.cursor);
    let (length, cursor) = (editor.length_bytes, editor.cursor);
    // Two marked bytes: one before the range and one after it.
    if a > 0 {
        editor.buffer[a - 1] = 0xa1;
    }
    if b < length {
        editor.buffer[b] = 0xb2;
    }
    editor.delete_range(a, b, &mut Discard);
    property!(
        editor.length_bytes == length - (b - a),
        "the line did not shorten by the range",
    );
    if cursor >= b {
        property!(
            editor.cursor == cursor - (b - a),
            "a cursor at or past the range did not move back by the range",
        );
    } else {
        property!(
            editor.cursor == a,
            "a cursor inside the range did not land at its start",
        );
    }
    property!(
        editor.cursor <= editor.length_bytes,
        "the delete left the cursor past the end of the line",
    );
    if a > 0 {
        property!(
            editor.buffer[a - 1] == 0xa1,
            "the byte before the range changed",
        );
    }
    if b < length {
        property!(
            editor.buffer[a] == 0xb2,
            "the byte after the range did not move to its start",
        );
    }
}
