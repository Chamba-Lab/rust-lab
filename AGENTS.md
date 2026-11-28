# Agent instructions

This repository is a study path built with [StudyForge](https://github.com/Chamba-Lab/studyforge) (version in `studyforge.toml`). It is the single source of instructions for any AI agent; `CLAUDE.md` only imports it.

## Start here (fresh session)
1. Read this file, `SYLLABUS.md` (plan, status and, in "Notas para los siguientes labs", the brief for the next labs), `docs/lessons.md` (rules learned building labs) and `docs/decisions.md` (what not to undo, and why).
2. Run `git status` and `git log --oneline -15` to see where the work stands.
3. If the StudyForge skill is installed, use it: `build` for the next ⬜ `pending` item in syllabus order (do not ask which), `feedback` when a learner reports on a lab, `review` to audit or upgrade.
4. Without the skill, follow the rules below and the method at https://github.com/Chamba-Lab/studyforge/tree/master/skills/studyforge.

## Context
- **Learner:** members of the [Chamba Lab](https://chambalab.org) community, Spanish-speaking, who already program in another language (functions, loops, conditionals in Python, JavaScript or Java) and have never used Rust. They know basic Git and use the terminal a little.
- **Goal:** write, test and maintain Rust programs with memory and concurrency safety, up to a first web service, at the level of a first job.
- **Stack:** Rust 1.100.1 stable, pinned in `rust-toolchain.toml` (rustup installs it on the first `cargo` command), edition 2024, Cargo, Clippy, rustfmt. Standard library only until lab 6.1.
- **Learner environment:** Windows first (PowerShell, then Bash), VS Code with rust-analyzer; no containers. Everything must also work on macOS and Linux.

## Working agreement
- Chat in the learner's language; lab content in Spanish (`language.content = "es"`, neutral Spanish, no local slang); code, identifiers, comments in code, folders and commits in English. Messages that tests print to the learner are in Spanish.
- Terms of art stay in English, glossed in Spanish the first time (ownership, borrow checker, trait, panic). Section titles use the Spanish column of StudyForge's reference table (`references/writing.md`); *Command dissection* and *Predict first* stay in English.
- Every new concept goes problem → idea → minimal example → name, before a task needs it, and compares with what a Python or JavaScript programmer expects.
- Decide and recommend; do not hand decisions back. Scope, depth and anything outward-facing (remote repositories, publishing, CI) are the maintainer's call: compare briefly, recommend, wait.
- One lab at a time. Labs stay 🟨 `built` until a learner solved them and their feedback was applied; only then ✅ `done`.
- Report outcomes faithfully: what passed, what failed, what was not run.

## Talking with the learner
- Answer first, in a few lines. A longer explanation goes into the lab (Concepts or `CONCEPT.md`); point to it instead of pasting it.
- One question at a time. At most three when unavoidable, numbered, each with options and a recommended answer.
- Predictions are the learner's: never give the answer to a 🔮 prediction, even after a guess; ask them to run it, then explain what they got.
- A hint before the solution: a question, then a more concrete hint, full code only when asked. Do not edit the learner's code unless asked.
- Check understanding with one question, not a quiz.
- End every reply with the next step: "Tu siguiente paso: …".
- Full rules: [didactics](https://github.com/Chamba-Lab/studyforge/blob/master/skills/studyforge/references/didactics.md#in-the-conversation) and [learners](https://github.com/Chamba-Lab/studyforge/blob/master/skills/studyforge/references/learners.md#helping-during-a-lab).

## Repository rules
- Layout, names and IDs follow StudyForge (`labs/NN-block/NN-slug`, `project-<domain>` last in its block; IDs freeze once `built`).
- `master` is the clean template. Learners keep solutions in `solutions/<name>` or a fork; never commit solved starters here.
- Conventional Commits: `feat(lab-1.2): …`, `feat(project-1): …`, `fix(lab-…)`, `docs(syllabus): …`. Push at milestones or on request.
- Never commit secrets or `.env`. No byte-order marks. LF line endings (`.gitattributes`).
- No real usernames, home paths or e-mail addresses in repository files, lessons and verified outputs included: write `C:/Users/<user>/…`, `~/…` or `…\demo`. Before committing, `git grep` the tracked files for your own username and home path.
- Every claim in a lab was run on the pinned toolchain. `python tools/verify.py --lab <ID>` must pass before a lab is `built`.

## Stack specifics
- **Every lab variant is its own Cargo package** (`independent`): `Cargo.toml` with `name = "rust-lab-<block>-<lab>-<variant>"`, `edition = "2024"`, `publish = false`. `Cargo.lock` is committed; `target/` is ignored.
- **Challenges:** the learner completes functions in `src/lib.rs`; tests live in `tests/tasks.rs`, identical in `starter/` and `solution/`, one `taskN_<goal>` test per task. Both variants set the same `[lib] name`, so the tests `use` the same crate name. The starter's bodies are `todo!()` (it compiles; its tests fail with `not yet implemented`) and it carries `#![allow(unused_variables)]` with a comment telling the learner to delete it.
- **No JUnit reports on stable Rust:** `tools/verify.py` sees only the exit code, so a starter that does not compile also looks red. Before marking a lab built, run `cargo test --no-run` in `starter/`; CI does it for every starter.
- **Quote outputs with `…` for what changes per machine**: thread ids (`'task1_…' (…)`), absolute paths, timings (give a range), and line numbers of code the learner writes.
- **Verify on the GNU toolchain is acceptable** for standard-library labs; learners on Windows install the default MSVC host (`SETUP.md`). A lab that links native code must be run on MSVC too.
- Run every Rust snippet shown in Concepts in a scratch package before committing.

## Upgrading the stack
1. Read the Rust release notes (and the edition guide for a new edition) since the pinned version; for a new library, apply StudyForge's checklist for choosing a dependency (`references/dependencies.md`) and run `cargo audit`.
2. Change `rust-toolchain.toml`, `SETUP.md`, `SYLLABUS.md`, `TUTOR.md` (it names the version), this file and every lab's stack line.
3. Run `python tools/verify.py`; re-check every quoted compiler message and output, which change between Rust releases.
4. Commit `chore: upgrade Rust to <version>`.
