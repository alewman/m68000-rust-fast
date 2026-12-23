<!-- SPDX-License-Identifier: MIT -->
# Status

Where `main` stands on 2026-12-22, at commit `fd45f83` (2026-12-02). Every count names the
commit and the date of the run it came from. What each rung compares is in
[validation.md](validation.md).

Every rung shows agreement with m68000-python, the Python reference, or with a test set the
reference also runs. None is evidence about a real 68000; for that, read the reference's
`docs/claims.md`.

This repository's history was reset to one commit, `6d701a5`, on 2026-11-20, and so was the
reference's. A hash older than that (in [build-record.md](build-record.md),
[provenance.md](provenance.md) and the moved README text) no longer resolves; it is kept as the
name of a recorded run. Since `6d701a5`, `src/` and `tests/` have not changed
(`git diff 6d701a5 fd45f83 -- src tests` is empty); the two later commits repinned the fetch
script and added licence header lines to the scripts and the CI workflow.

## Checks run for this page (2026-12-22, commit `fd45f83`)

rustc 1.93.1 on a shared Linux machine under load, at low priority. For rungs 1 and 5 the
reference was a m68000-python checkout at `587c2a2`, not the pinned `4454d54`; its `src/` differs
from the pin's by licence header lines and one docstring. Its interpreter was CPython 3.14.4.

| Check | Command | Result |
| --- | --- | --- |
| Tests | `cargo test --release` | 4 passed (stored copies of the reference's traces replayed without Python, and the instruction-length table) |
| Format and lints | `cargo fmt --check`, `cargo clippy --release --all-targets -- -D warnings` | clean |
| Rung 1: three example programs side by side with the reference | `scripts/rung1.sh <m68000-python> <python>` | 3 of 3 `traces are identical` |
| Rung 2: SingleStepTests/m68000 (pin `64b2531`) | `scripts/rung2.sh <corpus v1 directory>` | `TOTAL: 317500 passed, 0 failed / 317500 cases in 127 files; step_clocks checked in 261894` |
| Rung 4: the BCD tables | `scripts/rung4.sh` | `BCD tables: all 525,312 inputs agree`, SHA-256 `8432868c...80147e5` |
| Rung 5: twenty interrupt and STOP scenarios side by side | `scripts/rung5.sh <m68000-python> <python>` | 20 of 20 `traces are identical` |
| The README's example | built as a program against this checkout and run | its three assertions hold |

Continuous integration (format, lints, tests, rungs 2 and 4) was green on the push of `fd45f83`
(2026-12-03).

## Recorded runs, not repeated on 2026-12-22

| Check | Command | Count | Run |
| --- | --- | --- | --- |
| Rung 3: two recorded MAME 0.285 runs replayed through both cores | `scripts/rung3.sh` | System 16B Altered Beast 24,597,382 records and Genesis Altered Beast 28,253,448 records, both identical | 2026-11-19, against m68000-python `27c3792`, the reference on PyPy ([provenance.md](provenance.md), "Wave 2, second pass") |
| Rung 6: SingleStepTests/680x0 (pin `e0d5ece`) classified as the reference classifies it | `scripts/rung6.sh` | 787,660 of 1,000,060 agree; the table equals the reference's line for line | 2026-11-19, the same run |
| All six rungs together | the six scripts | all pass | 2026-11-19, the same run |
| Faults put in on purpose | by hand | V never set for ADD.w: rung 2 fails 250 cases and rung 6 fails; TAS's write two clocks early: rung 2 fails 2,108 cases | 2026-10-02 and 2026-10-03 ([build-record.md](build-record.md)) |
| Speed, the reference's four workloads | `target/release/m68k-bench` | 101 to 157 million instructions a second | 2026-10-02, one run, one build |

Why the rows of 2026-11-19 are still believed: the pinned reference `4454d54` has the tree of
`27c3792` plus one line of a document (the pin's own record, [validation.md](validation.md)), and
this crate's `src/` and `tests/` have not changed since the reset. What is not shown: rungs 3 and
6 were not run at `fd45f83` itself. Rung 3 needs replay files made from MAME recordings of two
games, which are not committed anywhere; rung 6 needs a test set with no licence.

## Upstream and downstream

Upstream is m68000-python. This crate transcribes commit `4454d54`
(`scripts/fetch_m68000python.sh`). The reference's `main` is at `587c2a2`; nothing in its `src/`
since the pin changes behaviour, so nothing is waiting to be carried down.

| Depends on this crate | At revision (its `Cargo.toml`, read 2026-12-22) |
| --- | --- |
| m68000-rust-fast (the speed fork) | merges `main`; last merge `fd45f83` |
| megadrive-rust, segacd-rust | git revision `8a5bbb7` |
| neogeo-rust and neogeo-rust-fast | git revision `fd45f83` |
| cps2-rust, system16-rust, saturn-rust and the first and last one's `-fast` forks | a copy at `fd45f83` under their `external/` |

`8a5bbb7` and `fd45f83` are the same crate: the commit between them adds licence header lines to
the scripts and the workflow and the lineage line to the README.

## Branches

`main` only, equal to `origin/main` at `fd45f83`. The documentation pass of 2026-12-22 is on the
local branch `docs-2026-12-22`. When the fork m68000-rust-fast next merges this repository it
will meet two new files with names it also uses or may use, `docs/status.md` and
`docs/validation.md`; the fork's own status page should win there.

## Owed

- A run of all six rungs at the current commit, rungs 3 and 6 included.
- `scripts/fetch_680x0.sh` still fetches the unlicensed 680x0 set into `external/` inside this
  checkout when given no destination; the fork's script refuses that since 2026-12-03. The same
  change is owed here ([validation.md](validation.md), "Notes of 2026-12-22").
- A script that runs every rung in order (the fork has `scripts/ladder.sh`; this repository has
  only the six rung scripts), and a wider set of deliberate faults than the two on record.
