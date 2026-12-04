# Lessons

Measured rules from building and reviewing the labs; read them before building one. A lab in parentheses marks where a rule was learned. Lessons useful to any study path go upstream to StudyForge.

## Cargo and the verifier
- A starter whose bodies are `todo!()` compiles and its tests fail with `not yet implemented`; check it with `cargo test --no-run` too, because the verifier cannot tell a compile error from a red test (1.2).
- Mark assertion helpers `#[track_caller]`, or the failure points at the helper instead of the test line (1.2).
- On Rust 1.100, `cargo test` prints the test binary under `target\debug\build\…\out\`; do not quote that path in a guide (1.2).
- A scratch package outside the repository builds with rustup's default toolchain, not the pinned one: copy `rust-toolchain.toml` into the scratch folder before quoting anything from it (1.3).
- A package that only holds tests still needs a `src/lib.rs`, and the library under test goes in `[dev-dependencies]`: in `[dependencies]` Cargo 1.100 warns `unused dependency` (1.P).
- `cargo clippy` flags `for i in 0..a.len()` loops that index `a` (`needless_range_loop`). A lab whose topic is indexing keeps the loop and says so in 💼; other solutions avoid it (1.5, 1.P).

## Quoted output
- A runtime index out of range says `the len is 7 but the index is 7`; a constant index fails to compile with `the length is 7 …`. Quote the one the lab produces (1.5).
- Replace thread ids, absolute paths and line numbers of learner-written code with `…`, and give timings as a range measured over several runs (1.1: release ran in 34 to 67 ms).
- References: comparisons (`>`, `==`) need the same type on both sides, so `&u32 > 14` fails, but arithmetic accepts `&u32` (`days + 1`, `sum += grade`) and rejects `&mut u32`. Never write that operators do not follow references in general (2.3, found by review).
- When a task tells the learner to write code on one line, quote the error of that exact line: rustc draws a one-line `if` differently from a multi-line one (1.4, found by review).
- `ls -l` and `ls -a` fail in PowerShell 5.1 (ambiguous or wrong parameter) (ambiguous parameter); show `ls -Force` for PowerShell and `ls -a` for Bash (1.1).

## Test data
- Compare every `f64` result with a margin (`assert_close`), even when the expected value looks exact: `sum * (1.0 / len)` is a correct average and differs from `sum / len` in the last decimal (2.5, found by review).
- A rule stated in a task ("without `.clone()`") that no test can check must say so in ✔️: it is self-review, not a green test (2.2, found by review).
- When a result rounds a float, search the whole input space with a short program for the cases where `f64` loses a half, and put one case per plausible formula in the tests: one case caught the naive sum but not the sum by pairs (1.P).
- A loop that never moves toward its exit but counts with a `u32` does not hang in `dev`: the counter overflows in about 3 s and panics with `attempt to add with overflow` (1.4).

## Writing files from scripts
- A Python script that writes `\n` inside a normal string writes a real line break, not the two characters: build escapes with `chr(92)` or a raw string. Before committing, search for control characters with `git grep -naP` and the class `[\x00-\x08\x0b-\x1f]`, which includes the carriage return because the repository is LF-only (with `-a`: a NUL makes Git treat the file as binary, and `-I` would skip it). Learned three times: 2.P, 3.1, and a `target\release` path that became a carriage return while applying review fixes. Write such scripts to a file, with raw strings, using the Write tool.
