# Changelog

Dates are UTC. One line per release, what changed and why, so a reader of the diff has the
sentence beside it.

## 0.1.0-pre.2

- Every count of bytes puts a quantity word before `_bytes`. The `Debug` output of `Writer` shows `written_length_bytes` and `buffer_capacity_bytes` in place of `written_bytes` and `buffer_bytes`, and that of `Reader` shows `read_length_bytes` and `buffer_length_bytes` in place of `read_bytes` and `buffer_bytes`. The writer's buffer is room, so it is a capacity, and the reader's buffer is the extent of the saved blob, so it is a length. The private `partial_expected_bytes` is now `partial_expected_length_bytes`. No behavior changes.

## 0.1.0-pre.1

- First version.
- `LineEditor::feed` returns `Option<Event>`, and `Event::None` is gone, so a caller matches only
  real events.
- Every function that takes a sink accepts a `dyn Sink` as well as a concrete one.
- A mutable borrow of a sink is a sink, so a function that takes a sink by value accepts `&mut sink`
  and the caller keeps the sink.
- `RawQueue::read` moves queued bytes into a buffer of the caller's size, in place of
  `pop_up_to_eight`.
- The handoff encoding is private: `LineEditor::restore` and `RawQueue::restore` build a value
  from a `Reader`, `Writer::finish` returns a `Result`, and two error types say why a blob was
  not saved (`SaveError`) or not restored (`RestoreError`); each implements `Error`.
- `LineEditor`, `RawQueue`, `Writer` and `Reader` implement `Debug`, and `Event`, `SaveError` and `RestoreError` are
  non-exhaustive and implement `Hash`.
- The editor accepts UTF-8 text and edits it one character at a time.
- The documentation describes the crate in its own terms, every fallible function has an Errors
  section, every public type has an example, and the manifest names the documentation.
- `^Y` inserts the whole kill buffer or, when it does not fit, nothing and a bell, as typing
  refuses a character that does not fit; it used to insert what fit and drop the rest silently.
- The editor edits bytes fed after a line ends, or before the first `start_line`, without echo,
  and the next `start_line` paints them once. It used to echo them when fed and paint them again
  after the prompt.
- The rustdoc says that `feed` echoes `^C` and `^Z`, that `repaint` paints from the terminal's
  cursor, how long `line` stays valid, how carriage return (CR) and line feed (LF) pair, and what
  `expand_output` does with a `\r\n`. The README says how to run one proof, what a passing run
  prints and costs, how to check a falsification patch, how to fuzz and how to check the minimum
  Rust version.
- The proof harnesses assert with `kani::assert` and a fixed message. A failing run names the
  property. Kani prints a placeholder for an `assert!` message in a `no_std` crate.

## BUGS

- The template's lag check guards the CI pin, not this file; a change that matters to a user of
  the crate belongs in a release line here.
