# Stranger run, 2026-12-01

The first run of this repository's stranger test, before the crate's first publication. This page
records what the stranger did, what it found, and what the README and the crate now say as a
result.

## How it was run

- A fresh agent session. Its instructions said that any project-instruction or memory text in its
  context concerned other projects and that it should ignore that text.
- Its working directory held a fresh clone of `main` from GitHub at `40d266f`. Its instructions
  confined it to that directory and the scratch crates it wrote, and forbade reading anything
  else.
- The operator withheld the answer key by deleting `docs/stranger-test.md` and committing the
  deletion in the clone.
- Its guides were the README and the rustdoc (from `cargo doc`), and it had to report as a finding
  every other file it read. It opened no source file. It tested whether four guessed names of a
  falsification patch existed, because the README did not give the name.
- Task text, in short: get the crate building and its tests and proofs passing from the README;
  then, in a separate crate with a path dependency on the clone, write a program that drives the
  editor through what the docs describe; then write up what the crate is. Its instructions also told it to say
  whenever it guessed and to write down every question it would have asked a person.
- Every cargo and Kani command ran under a 12 GiB memory cap.

## Result

| Measure | Outcome |
|---|---|
| Build | passed, `cargo build` |
| Tests | passed: 82 unit tests and 10 doctests |
| Documentation | `cargo doc --no-deps` passed, no warnings |
| Bare metal | `cargo build --lib --target <target>` passed for `riscv64imac-unknown-none-elf`, `aarch64-unknown-none-softfloat` and `x86_64-unknown-none` |
| Proofs | passed: `cargo kani`, 2 of 2 harnesses, in 11 minutes 11 seconds at 5.8 gigabytes of peak memory; the range delete took 411 seconds over 670 checks and the control sequence 255 seconds over 321 |
| One falsification | the range delete patch applied, `cargo kani --harness line_disc::verification::a_range_delete_removes_exactly_its_range` ended `VERIFICATION:- FAILED` in 8 minutes 20 seconds at 5.5 gigabytes, and `git checkout -- src` left a clean tree |
| Minimum Rust version | 1.88 builds, tests and builds for bare metal; 1.87 is refused by the manifest |
| Fuzzing | not run: the README described none |
| Its own program | about 100 checks, an interactive probe, a scripted demonstration and a `no_std` library for the three bare-metal targets; every check matched the docs except the two defects below |
| Files read beyond README and rustdoc | none; four existence tests of guessed patch names |
| Installed by the stranger | nothing: Kani 0.68.0 and the three targets were already present, so the run did not test the install path |

Kani printed two warnings and still reported success: `use of an unstable feature`
(`#![feature(register_tool)]`), and `Found the following unsupported constructs: caller_location
(1), foreign function (1)`, with the note that verification fails if either is reachable.

## Questions, from its write-up

1. What is `<module>` in `falsifications/<module>.<harness>.patch`?
2. How does one harness run alone?
3. How long does `cargo kani` take, and how much memory does it need?
4. Is the warning about unsupported constructs expected and safe to ignore?
5. Is there fuzzing for this crate, and how is it run?
6. How is the minimum Rust version checked?
7. Should a caller stop feeding bytes after `Event::Line` until it calls `start_line`?
8. Should `^Y` ring a bell when the kill buffer does not fit, as typing does?
9. Does `repaint` start its own fresh row?
10. Who prints `^C` and the carriage return (CR) and line feed (LF) after it, the editor or the caller?
11. Are empty lines added to history, and what does `ESC [ 1 ; 5 D` do?

## Findings, and what changed

1. The README named the falsification patches only as `falsifications/<module>.<harness>.patch`,
   with `<module>` undefined. It now gives the naming rule, the two harness paths, and the
   procedure: apply, run that harness, what fails, revert.
2. The README did not say how to run one harness. It now gives the command for each.
3. The README gave no time or memory for the proofs. It now gives both, for the full run and for
   each harness.
4. The README did not mention the two warnings or the solver lines a passing run prints, and it
   quoted the final summary line only in part. It now lists them, says why the warnings do not
   mean failure, and quotes the whole line.
5. The README said a falsified harness fails "at its own assertion", but every failed check read
   Kani's placeholder for a message formatted at run time, and one was an index panic. In a
   `no_std` crate Kani 0.68.0 prints that placeholder even for `assert!` with a fixed message, so
   the harnesses now assert with `kani::assert` and a fixed message, which Kani prints. Each patch
   and the README name the message to expect and the index failure that comes with it.
6. The README did not say how to check the minimum Rust version. It now gives the command, and
   says why 1.88: the UTF-8 decoding uses `let` chains.
7. The README described no fuzzing. It now names both targets and shows a bounded run into a
   scratch directory, and `fuzz/README.md` no longer points at a corpus directory that does not
   exist.
8. `^Y` inserted only the part of the kill buffer that fit, silently, while the limits say the
   editor refuses a character that does not fit, with a bell. The editor now refuses a yank that
   does not fit, whole and with a bell, and tests cover the refusal, a yank that fits exactly and
   a yank that would split a character.
9. The editor echoed bytes fed after a line ended, and `start_line` painted them again, so the
   screen showed them twice. The editor now echoes nothing between the end of a line and the next
   `start_line` or `resume_line`, because the terminal belongs to the application then, and
   `start_line` paints the line once. Its rustdoc, the crate docs and the README say so, and two
   tests cover it, after a line and after `^C` and `^Z`.
10. The `repaint` rustdoc said it paints "on a fresh row", but it sends no line break. It now says
    the caller moves to a fresh row first.
11. The `abandon` rustdoc implied the caller prints `^C` and CR LF, but `feed` echoes it, and `^Z`
    likewise. The rustdoc of `abandon` and of each event, and the key tables, now say what each
    echoes.
12. The docs did not say that history leaves out empty lines, how CR and LF pair, that
    `ESC [ 1 ; 5 D` acts as Left, or that Up or Down discards an edit to a recalled entry. The crate docs and the
    README now state each.
13. The `Sink::put` rustdoc referred to "the byte-feeding methods below", which the page does not
    list. It now names the functions that call it.
14. The rustdoc of `Event::Line` and of `line` disagreed on how long a line stays readable. Both now
    say: until the next `Event::Line`.
15. The `expand_output` rustdoc did not say that a `\r\n` in the input comes out as `\r\r\n`. It
    now does.
