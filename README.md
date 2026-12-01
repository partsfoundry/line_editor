# line_editor

[![check](https://github.com/partsfoundry/line_editor/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/partsfoundry/line_editor/actions/workflows/ci.yml?query=branch%3Amain)
[![proofs](https://github.com/partsfoundry/line_editor/actions/workflows/proofs.yml/badge.svg?branch=main)](https://github.com/partsfoundry/line_editor/actions/workflows/proofs.yml?query=branch%3Amain)
[![license](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](https://github.com/partsfoundry/line_editor#license)
[![minimum Rust version](https://img.shields.io/badge/rust-1.88%2B-blue.svg)](https://github.com/partsfoundry/line_editor/blob/main/Cargo.toml)

An allocation-free line editor for a serial terminal that does no input or output of its own. Bytes
go in one at a time, and echo comes out through a `Sink`.

The editor edits at a cursor, moves by control characters and ANSI (American National Standards
Institute) escape sequences, kills and yanks, and keeps eight lines of history. It ends a line on a
carriage return (CR), a line feed (LF) or a carriage return line feed (CRLF), and reports `^C`,
`^D`, `^Z` and Tab as an `Event`. It holds a few KiB of fixed buffers and never allocates.

## The contract

### Key bindings

| Input | Effect |
|---|---|
| a printable character, ASCII or UTF-8 | insert at the cursor, echoed once it is whole |
| `^B`, `^F`, Left, Right | move one character |
| `^A`, `^E`, Home, End | move to the start or the end |
| `^K` | kill from the cursor to the end into the kill buffer |
| `^U` | kill from the start to the cursor |
| `^W` | kill the word before the cursor |
| `^Y` | insert the kill buffer at the cursor; refused with a bell when it does not fit |
| Backspace, Delete | delete the character before, or under, the cursor |
| Up, Down | step through history, the line in progress stashed; an edit to a shown entry lasts until the next Up or Down |
| `^L` | clear the screen and repaint the prompt and the line |
| CR, LF, CRLF | end the line, echoing CR LF; CR CR and LF CR are two lines |
| `^D` | end of input on an empty line, with no echo; delete under the cursor otherwise |
| `^C`, `^Z` | discard the line, echo `^C` or `^Z` and CR LF, and report an interrupt or a suspend |
| Tab | report an event; the caller decides what it means |

A control sequence's parameters do not change the key it names, so `ESC [ 1 ; 5 D` (Control-Left
on many terminals) is Left. History records each non-empty line that differs from the newest entry.

### Reads and typed-ahead bytes

A read begins with `start_line`, which paints the prompt and the line, and ends with the line, `^C`
or `^Z`. Between two reads the terminal belongs to the application, so the editor echoes nothing:
a byte fed then is edited into the next line silently, with no bell, and the next `start_line`
paints the result once. Bytes fed before the first `start_line` are typed ahead in the same way. A
line completed by a typed-ahead carriage return is returned without ever having been painted.
`repaint` paints from wherever the terminal's cursor is, so a caller that printed something first
moves to the start of a fresh row.

### Limits

| Constant | Value | What it bounds |
|---|---|---|
| `MAXIMUM_LINE_BYTES` | 256 | bytes in a line; a character that does not fit is refused with a bell |
| `MAXIMUM_PROMPT_BYTES` | 64 | bytes of prompt repainted; the editor cuts a longer prompt at a character boundary |
| `HISTORY_LINES` | 8 | history lines held; a new line overwrites the oldest |
| `MAXIMUM_RAW_QUEUE_BYTES` | 64 | bytes a `RawQueue` holds; the queue drops a burst past it |

## EXAMPLES

```rust
use line_editor::{Event, LineEditor, Sink};

struct Echo(Vec<u8>);
impl Sink for Echo {
    fn put(&mut self, bytes: &[u8]) {
        self.0.extend_from_slice(bytes);
    }
}

let mut out = Echo(Vec::new());
let mut editor = LineEditor::new();
editor.start_line(b"> ", &mut out);
for byte in b"hello" {
    editor.feed(*byte, &mut out);
}
assert_eq!(editor.feed(b'\r', &mut out), Some(Event::Line));
assert_eq!(editor.line(), b"hello");
```

## What is proven

Two Kani harnesses (`src/line_disc/verification.rs`), each with a falsification patch that turns it
red: a control sequence leaves the cursor inside the line, and a range delete removes exactly its
range. The rest is host tests.

## Handoff

`LineEditor::save` and `LineEditor::restore` write and read the editor's state as a blob, through a
`handoff::Writer` or `handoff::Reader` over the caller's buffer, and `RawQueue` has the same pair.
The encoding is the crate's own and versioned: a test pins it byte for byte, and a build refuses a
blob in any layout but its own.

## Build, test and prove

You need a Rust toolchain at or above the minimum version at the foot of this page (`rustup` is the
usual way to get one) and a git checkout. From the crate root:

- `cargo build` and `cargo test` run on the host and need nothing else. The tests are unit tests
  and doctests.
- The crate also builds for bare metal. Add the three targets with `rustup target add
  riscv64imac-unknown-none-elf aarch64-unknown-none-softfloat x86_64-unknown-none`. Then run
  `cargo build --lib --target <target>` for each.
- To check the minimum Rust version, install it with `rustup toolchain install 1.88` and run
  `cargo +1.88 test`.

### Proofs

The proofs need Kani 0.68.0, which `rustup` does not install. Run `cargo install --locked
kani-verifier --version 0.68.0`, then `cargo kani setup`. The setup step downloads a model checker,
so it needs network access.

`cargo kani` runs both harnesses, one after the other. It takes about 11 minutes on one core and
needs about 6 GB of memory at its peak. `cargo kani -j 2 --output-format=terse` runs the two side
by side; Kani accepts `-j` only with the terse output. To run one harness, name it by its path in
the crate:

```sh
cargo kani --harness line_disc::verification::a_control_sequence_leaves_the_cursor_inside_the_line
cargo kani --harness line_disc::verification::a_range_delete_removes_exactly_its_range
```

The first takes about 4 minutes and the second about 7.

A passing run ends with `VERIFICATION:- SUCCESSFUL` for each harness and then `Complete - 2
successfully verified harnesses, 0 failures, 2 total.` Before that it prints the following, all
of which are expected on a passing run:

- `warning: use of an unstable feature`, about `#![feature(register_tool)]`, which Kani requests
  itself on the command line.
- `warning: Found the following unsupported constructs:` naming `caller_location` and `foreign
  function`, and adding that verification will fail if one of them is reachable. Neither is
  reachable from these harnesses; if one were, the run would end in failure, not success.
- A list of checks, some with `Status: UNREACHABLE`, and lines such as `aborting path on
  assume(false)` and `SAT checker: instance is SATISFIABLE`. They are the solver's own reports.

### Falsification records

Each harness has a falsification patch in `falsifications/`, named after the harness's path with
dots: `line_disc.verification.<harness>.patch`. The patch breaks the code the harness checks, and
its opening text says how and which assertion should fail. To check one:

1. Apply it from the crate root: `git apply -p1
   falsifications/line_disc.verification.a_range_delete_removes_exactly_its_range.patch`.
2. Run that harness alone, as above.
3. The run ends `VERIFICATION:- FAILED`, and among the failed checks is the harness assertion the
   patch names, printed with its message, for example `a cursor inside the range did not land at
   its start`. The range delete patch also produces an index-out-of-bounds failure, as its text
   says.
4. Revert it with `git checkout -- src` before the next.

### Fuzzing

Two fuzz targets, `line_editor_feed` and `line_editor_handoff`, live in `fuzz/`, and
`fuzz/README.md` says what each checks. They need a nightly toolchain and cargo-fuzz (`cargo
install --locked cargo-fuzz`). No starting inputs are committed, so give each run a scratch
directory of its own, and bound it with libFuzzer's `-max_total_time`, in seconds:

```sh
mkdir -p "$TMPDIR/feed"
cargo +nightly fuzz run line_editor_feed "$TMPDIR/feed" -- -max_total_time=60
```

A crash input lands in `fuzz/artifacts/`, which git ignores, and the run prints its path.

## BUGS

- Each character takes one column, so a wide character or a combining mark puts the cursor out of
  step with the screen.
- The redraw math assumes one row, so a line that wraps past the margin redraws wrongly.
- History is eight lines, fixed, and the editor skips only a repeat of the newest line. The kill
  buffer holds one entry. An edit to a recalled entry is lost when Up or Down moves away from it.
- The editor drops a Meta-prefixed key (Escape, then a key other than `[` or `O`) with its
  introducer.
- The editor cuts a prompt past the limit short.

## Minimum Rust version

Rust 1.88, the first release with `let` chains, which the UTF-8 decoding uses.

## License

MIT OR Apache-2.0, at your option: see `LICENSE-MIT` and `LICENSE-APACHE`.
