# Changelog

Dates are UTC. One line per release, what changed and why, so a reader of the diff has the
sentence beside it.

## Unreleased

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
- Bytes fed after a line ends, or before the first `start_line`, are edited without echo, and the
  next `start_line` paints them once; they used to be echoed when fed and painted again after the
  prompt.
- The rustdoc says that `feed` echoes `^C` and `^Z`, that `repaint` paints from the terminal's
  cursor, how long `line` stays valid, how CR and LF pair, and what `expand_output` does with a
  `\r\n`; the README says how to run one proof, what a passing run prints and costs, how to check a
  falsification patch, how to fuzz and how to check the minimum Rust version.
- The proof harnesses' assertions carry fixed messages, so a failing run names the property.

## BUGS

- The template's lag check guards the CI pin, not this file; a change that matters to a user of
  the crate belongs in a release line here.
