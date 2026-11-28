# Lessons

Measured rules from building and reviewing the labs; read them before building one. A lab in parentheses marks where a rule was learned. Lessons useful to any study path go upstream to StudyForge.

## Cargo and the verifier
- A starter whose bodies are `todo!()` compiles and its tests fail with `not yet implemented`; check it with `cargo test --no-run` too, because the verifier cannot tell a compile error from a red test (1.2).
- Mark assertion helpers `#[track_caller]`, or the failure points at the helper instead of the test line (1.2).
- On Rust 1.100, `cargo test` prints the test binary under `target\debug\build\…\out\`; do not quote that path in a guide (1.2).

## Quoted output
- Replace thread ids, absolute paths and line numbers of learner-written code with `…`, and give timings as a range measured over several runs (1.1: release ran in 34 to 67 ms).
- `ls -a` fails in PowerShell 5.1 (ambiguous parameter); show `ls -Force` for PowerShell and `ls -a` for Bash (1.1).
