<!-- SPDX-License-Identifier: MIT -->
# Not kept

What was tried in this fork and removed, with its numbers, so that nobody tries it again without
a new reason. The family's rule: a speed change is kept only if it wins on every code layout it
is measured on (`scripts/ab.sh`: three layouts, both sides timed alternately on one core).

## Optimisations measured and not kept (2026-10-02 and 2026-10-03)

> **Moved from the README on 2026-12-22**, as it stood at commit `291d055`, unchanged. The
> commit hash in it belongs to the history removed on 2026-11-20 and no longer resolves.

Measured and not kept (each A/B against the commit it would have followed):

| Change | Replays | Synthetic | Why not |
| --- | ---: | ---: | --- |
| a compile-time table of handler function pointers per host type | -- | -- | const evaluation of 65,536 pointers ran over ten minutes |
| inlining only `extension`, `prefetch`, `jump` | x1.017 | x1.000 | below the noise |
| `GroupZero` packed into a `NonZeroU64`, so `Step` returns in a register | x0.933 | x1.025 | slower on the main measure |
| inlining `jump`, `read_program_word` and the bus read helpers as well | x0.982 | x0.959 | slower |
| ADD/SUB/AND/OR, CMP, CMPI, ADDQ/SUBQ, the unary group, MOVEA, LEA specialized like MOVE | x0.972 | x1.017 | slower on the main measure (code growth) |
| fat LTO, one codegen unit | x0.972 | x0.951 | slower |
| `execute()` inlined into `step()` | x0.909 | x0.967 | slower |
| TST specialized on size as well as kind | x0.968 | x1.009 | slower on the main measure |
| the fault's details kept in the CPU and an empty error type, so every `Result` returns in registers | x1.000 | x0.958 | no gain: returning through memory was not the cost |
| Bcc, MOVE and TST inlined into the dispatch `match` | x0.887 | x0.935 | slower |
| every handler forced out of line (the dispatch a bare jump table) | x0.993 | x1.000 | no gain |
| profile-guided optimization (`scripts/pgo.sh`: trained on the Genesis replay and the synthetic loops, System 16B held out), at `16e40a4` | held-out x0.978, both x0.996 | x1.139 (trained on them) | helps only the loops it was trained on; kept as an optional script, not the build |

## Waiting loops learned by the core (2026-12-02)

For the Mega Drive board's attempt to skip through loops in which the 68000 only waits, this
core gained, on a branch, the processor's half: a learner that recognises a waiting loop from two
identical iterations of plain reads, and a way to advance through it in closed form
(`src/waitloop.rs`, 6 tests). It changes nothing in `step()`. The whole gate was clean on the
branch (all six rungs, 894 s, 2026-12-02). It was not kept, together with the board's half:
megadrive-rust-fast records that the skip was exact on every check and gave no gain in the
browser it was meant for. The code is on the local branch `m68k-waitskip` (two commits,
`69ffb38` and `3cd0b1c`), unmerged and not pushed; `main` never had it.

## Where the fork itself did not pay (recorded by the machines that tried it)

- **Neo Geo board (neogeo-rust-fast), 2026-12.** This fork at `291d055` in place of m68000-rust:
  x1.030, x1.013 and x1.007 on three layouts, inside that board's run-to-run band, so the board
  stays on m68000-rust `fd45f83` (its `docs/not-kept.md`). The reason given there is the one the
  Mega Drive board found: most of the 68000's time in a whole machine is the board's bus cycles
  around the core.
- **Mega Drive board (megadrive-rust-fast).** Adopted, for x1.010 to x1.017 (its README): the
  core's own x1.384 is a couple of percent in a whole machine.
