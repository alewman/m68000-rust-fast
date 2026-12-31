<!-- SPDX-License-Identifier: MIT -->
# Status

Where the fork stands on 2026-12-31: its code is commit `80c805c`'s (the parent's reader mends
on `03f5ea4`, whose core is m68000-python `de16351`'s); the sections below are the baseline it
was carried on. Every count names the commit and the date of the run it came from. What the fork
changed and how it was measured is in [fast.md](fast.md); what was tried and removed is in
[not-kept.md](not-kept.md).

Every rung shows agreement with m68000-python, the Python reference, or with a test set the
reference also runs. None is evidence about a real 68000.

## The parent's reader mends merged (2026-12-31, branch `reader-mends-2026-12-31`)

m68000-rust's four reader commits (`7df483d`, `2707fe3`, `5b97423`, `0995b67` at the parent,
following m68000-python `652675a`: `f5877bb`, `14aa420`, `b92a2fa`) carried here as `b596aaf`,
`624fae3`, `c21923a`, `80c805c` (the trees are the parent's; replayed with author
`alewman <alewman@gmail.com>`): `src/trace.rs` and `src/conformance.rs` refuse an access whose
value does not fit its size, a word access at an odd address, a record whose kind disagrees with
its before, a file entry past the end of its file, and non-ASCII instruction hex text;
`tests/conformance_kit.rs` gains the three tests (11 -> 14 functions, schema table 25 rows, file
cases 15). The core is unchanged. The fetch pin stays `de16351`; the rungs ran against a
checkout of `652675a` named through `M68000_PYTHON_COMMIT`.

Run on Linux x86_64, rustc 1.100.1, the reference at `652675a` on CPython 3.12.3 (rungs 1, 5, 7)
and PyPy 7.3.23 (rungs 3, 6), `CARGO_BUILD_JOBS=4`:

| Check | Result |
| --- | --- |
| `cargo fmt --check`; `cargo clippy --release --all-targets -- -D warnings` | clean; clean |
| `cargo test --release` | 53 pass (conformance_kit 14, instruction_words 1, ipl_sample 7, json_text 3, manual_rules 23, reference_sweep 1, rung1 2, runners 1, doc 1) |
| `cargo build --release --no-default-features --lib` | builds |
| `python3 scripts/test_scripts.py` | 10 tests pass |
| `scripts/ladder.sh`, all seven rungs | clean in 545 s: rung 1 3 of 3 `traces are identical`; rung 2 `TOTAL: 317500 passed, 0 failed / 317500 cases in 127 files; step_clocks checked in 261894`; rung 4 `BCD tables: all 525,312 inputs agree`; rung 5 20 of 20 `traces are identical`; rung 7 131,070 lines; rung 6 `the classification is the reference's, line for line` (787,660 of 1,000,060 agree); rung 3 genesis 28,253,448 records / 306,763,197 clocks and altbeast 24,597,382 records / 263,504,451 clocks, both `traces are identical` |
| `python3 scripts/seeded_faults.py --self-test` | 4 of 4 as they must be |
| `python3 scripts/seeded_faults.py` | control passes; **11 of 11 caught** |
| `python3 scripts/seeded_faults.py --rules` | control passes; **131 of 131 caught** |

## The parent's tests, and faults in the fork's own code (2026-12-30)

`src/conformance.rs`, `src/trace.rs`, the check programs, rungs 1, 2, 5, 6 and 7, the tests and
`scripts/rule_faults.txt` are m68000-rust's: the readers refuse what the reference refuses, and a rung that
checked nothing does not pass. The core is unchanged. `cargo test --release`: 50 tests, nothing to fetch.

The rule list has 131 faults, 13 of them in what only the fork has (the fast path of `step()`, the handlers
made once per operand kind); the 11 tests before caught 50 of them. A random list of 600 one-token faults
(513 judged) drawn afterwards: `cargo test` alone caught 294 before and 482 with these tests; seven of the 31
missed were real holes and have tests now, 24 change nothing as far as reading shows. Beside m68000-rust in
one program, 80,000,000 random steps over all 65,536 first words: no difference.

## The fault runner judges the unchanged copy first (2026-12-29, commit `967d930`)

The merge of m68000-rust `e11b724`: `scripts/seeded_faults.py` had no control and took any failure
of `cargo test`, and a run past its time limit, for a catch ([validation.md](validation.md), notes
of 2026-12-29). `src/`, `tests/` and `build.rs` are `5df8911`'s. `serde`, which nothing used
directly, is out of `Cargo.toml` and of the `std` feature.

| Check, 2026-12-29 | Result |
| --- | --- |
| `python3 scripts/seeded_faults.py --self-test` | 4 of 4: a real fault caught, a change of a comment survives, a fault that kills the tests NOT JUDGED, one that does not compile BREAKS |
| `python3 scripts/seeded_faults.py` | the control passes; **11 of 11 caught**: the parent's nine and the fork's two |
| `cargo test --release`; `cargo fmt --check`; `cargo clippy --release --all-targets -- -D warnings`; `cargo build --release --no-default-features --lib` | 11 passed; clean; clean; builds |
| Rungs 1, 5, 7, against m68000-python `de16351` on CPython 3.14.4 | 3 of 3 and 20 of 20 `traces are identical`; 131,070 lines the same |
| Rung 4 | all 525,312 inputs agree |
| Rungs 2, 3 and 6 (so not `scripts/ladder.sh` as a whole) | NOT RUN: SingleStepTests/m68000, the replay manifests and SingleStepTests/680x0 were not on this machine |

rustc 1.101.0, Linux x86_64, offline: some crates of `Cargo.lock` were not on the machine, so these
runs used near versions that were (flate2 1.1.11, crc32fast 1.5.6, serde_json 1.0.154, itoa
1.0.19). They read the test data and write traces; the core uses none of them.

## The 68000's own sample (2026-12-25, commit `5df8911`)

The merge of m68000-rust `b3783d7` (m68000-python `de16351`): `ipl_sample_clock` in
`M68000` (not in `CpuState`), set in both prefetches and the handlers whose microcode
loads IR earlier, cleared at the start of every step and after a halt; the fork's own
places -- the fast path of `step()`, the halted return of `step_slow()`, and the start of
`step_slow()` -- clear it too. `scripts/ladder.sh` now runs rung 7.

rustc 1.100.1 on a shared Linux machine under load, at low priority; the reference was
m68000-python `de16351` on PyPy for rungs 3, 6 and 7.

| Check | Command | Result |
| --- | --- | --- |
| Tests | `cargo test --release` | 11 passed |
| Format and lints | `cargo fmt --check`, `cargo clippy --release --all-targets -- -D warnings` | clean |
| The core without the standard library | `cargo build --release --no-default-features --lib` | builds |
| The ladder, all seven rungs | `scripts/ladder.sh` | clean in 804 s: rung 1 (3 of 3 identical), rung 2 (317,500 of 317,500; the clock of each access in 261,894), rung 4 (525,312 inputs agree), rung 5 (20 of 20 identical), rung 7 (ipl_sample_clock is the reference's for every opcode (131,070 lines)), rung 6 (the reference's classification, line for line), rung 3 (genesis 28,253,448 records and altbeast 24,597,382 records, both `traces are identical`) |
| Deliberate faults | `python3 scripts/seeded_faults.py` | 11 of 11 caught: the parent's nine and two of the fork's (the field not cleared on the fast path; not cleared on the halted return) |
| Speed against the base of the carry (`775e6f0`) | `scripts/ab.sh 775e6f0` | default x0.897 (0.271 to 0.302 s), noalign x0.923 (0.274 to 0.297 s), nf5 x1.069 (0.280 to 0.262 s); the minimum over layouts x1.034 (0.271 to 0.262 s). A loss on two layouts, reported; the field stays (a loss is not a reason to drop the field) |

The fork's history was rewritten on 2026-11-20: the parent's reset commit `6d701a5`, then the
fork's whole own work squashed into one commit, `0809db4`. Hashes older than that (the speed
tables' `60e7567` to `ec30440`, the tag `v0.1.0`, the hashes in the build records and in
[provenance.md](provenance.md)) no longer resolve and are kept as the names of recorded runs.
Since `0809db4`, `src/`, `tests/` and `build.rs` have not changed
(`git log 0809db4..291d055 -- src tests build.rs` is empty); the later commits merged the
parent, added licence header lines and moved the 680x0 test set outside the tree.

## The gate, last full run (2026-12-04, commit `cdee6d9`)

`scripts/ladder.sh`, clean in 1,232 s on a shared machine at load 27 to 30; the reference was a
m68000-python checkout at `587c2a2` (the pinned `4454d54` plus licence headers, documents and
one comment in `src/`), on PyPy for rungs 3 and 6 ([build-record.md](build-record.md)). `291d055`, the commit
after, adds only that record.

| Rung | Count |
| --- | --- |
| 1: three example programs side by side with the reference | 3 of 3 identical |
| 2: SingleStepTests/m68000 (pin `64b2531`) | 317,500 of 317,500; the clock of each access in 261,894 |
| 3: two recorded MAME 0.285 game runs replayed through both cores | 24,597,382 and 28,253,448 records identical |
| 4: the BCD tables | 525,312 inputs agree |
| 5: twenty interrupt and STOP scenarios side by side | 20 of 20 identical |
| 6: SingleStepTests/680x0 (pin `e0d5ece`) classified | the reference's table line for line |

## Checks run for this page (2026-12-22, commit `291d055`)

rustc 1.93.1 on a shared Linux machine under load, at low priority; for rungs 1 and 5 the
reference was m68000-python `587c2a2` on CPython 3.14.4.

| Check | Command | Result |
| --- | --- | --- |
| Tests | `cargo test --release` | 4 passed |
| Format and lints | `cargo fmt --check`, `cargo clippy --release --all-targets -- -D warnings` | clean |
| The core without the standard library | `cargo build --release --no-default-features --lib` | builds |
| Rung 1 | `scripts/rung1.sh <m68000-python> <python>` | 3 of 3 `traces are identical` |
| Rung 2 | `scripts/rung2.sh <corpus v1 directory>` | `TOTAL: 317500 passed, 0 failed / 317500 cases in 127 files; step_clocks checked in 261894` |
| Rung 4 | `scripts/rung4.sh` | `BCD tables: all 525,312 inputs agree` |
| Rung 5 | `scripts/rung5.sh <m68000-python> <python>` | 20 of 20 `traces are identical` |
| The README's example | built as a program against this checkout, with the README's `Cargo.toml` rename, and run | its three assertions hold |

Not rerun on 2026-12-22: rungs 3 and 6 (the game replays and the 680x0 set; the run of
2026-12-04 above stands), `scripts/wasm-check.sh` (no `wasm32-unknown-unknown` toolchain on the
machine used), and every speed measurement. Continuous integration (format, lints, tests, rungs
2 and 4) was green on the push of `291d055` (2026-12-05).

## Speed, as recorded

| Measure | Figure | Run |
| --- | --- | --- |
| Two game replays on the minimal host, against the fork's starting point | x1.384, the least of three code layouts (0.382 s to 0.276 s, about 191 million instructions a second) | 2026-10-03, `scripts/ab.sh`, one core of a shared i9-13900K; commits since removed |
| Four synthetic loops, the same comparison | x1.217 | the same |
| Inside the Mega Drive board (megadrive-rust-fast) | x1.010 to x1.017 | that repository's README |
| Inside the Neo Geo board (neogeo-rust-fast) | x1.007 to x1.030 on three layouts, inside its noise; not adopted | that repository's `docs/not-kept.md`, 2026-12 |
| Inside WebAssembly under Node 22, the reference's "base" loop | about 112 million instructions a second (native 134 million) | 2026-10-03; 57.6 and 104.6 million on 2026-11-19 under load |

None of these was repeated on 2026-12-22, and the first two cannot be repeated as written: their
base commits are gone. The provenance rewrite of 2026-11-19 changed the divide clocks' code after
they were measured; no A/B was run for it (the machine was loaded), which [provenance.md](provenance.md)
says. A fresh A/B of `main` against m68000-rust `fd45f83` on three layouts is owed (below).

## Upstream and downstream

Upstream is m68000-rust; the last merge is `e11b724` (commit `967d930`), before it `b3783d7`
(commit `8ef88c9`), its carry of
m68000-python `de16351` (`ipl_sample_clock`), with `5df8911` putting rung 7 in
`scripts/ladder.sh`. Through it the reference is m68000-python `de16351`.

| Depends on this fork | At revision (its `Cargo.toml`, read 2026-12-22) |
| --- | --- |
| megadrive-rust-fast, megadrive-rust-turbo, segacd-rust-fast | git revision `c896088` |

`c896088` and `291d055` have the same `src/`. The 32X boards reach this core through the Mega
Drive board. The Neo Geo, CP System II and Saturn fast boards use m68000-rust, not this fork.

## Branches

- `main`: its code is `291d055`'s; the commits after it change documents only.
- `m68k-waitskip`, local only, two commits (`69ffb38`, `3cd0b1c`): the waiting-loop learner, not
  kept ([not-kept.md](not-kept.md)).
- `docs-2026-12-22`, local: the documentation pass of that date.

When m68000-rust's own documentation branch is merged here it brings `docs/status.md`,
`docs/validation.md` and `docs/layout.md`. This page is the fork's and should win over the
parent's `status.md`; by the convention already used for the brief and the build record, the
parent's can be kept as `docs/m68000-rust-status.md`.

## Owed

- A speed comparison on a small device, and `scripts/wasm-check.sh` at the current commit.
