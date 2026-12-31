<!-- SPDX-License-Identifier: MIT -->
# m68000-rust-fast

> **Lineage:** m68000-python → m68000-rust → **m68000-rust-fast** → megadrive-rust-fast,
> segacd-rust-fast · fixes start in m68000-python and flow down by merges

[![CI](https://github.com/alewman/m68000-rust-fast/actions/workflows/ci.yml/badge.svg)](https://github.com/alewman/m68000-rust-fast/actions/workflows/ci.yml)

The Motorola MC68000 is the 16/32-bit processor of the first Macintosh, the Amiga, the Atari ST
and the Sega Mega Drive (Genesis). This repository is the speed fork of
[m68000-rust](https://github.com/alewman/m68000-rust), the family's Rust 68000: the same core
with a handful of changes that make it faster, and the parent's own checks rerun to show that
nothing a host can see changed. It keeps m68000-rust's crate name and public API, so a program
switches to it with one line in `Cargo.toml`.

**Choose this repository** only if the 68000 core is a measured part of your program's time, or
if you need a core that builds without the standard library (it runs in WebAssembly). Otherwise
use m68000-rust, which behaves identically and is the simpler thing to depend on. To learn the
chip, read [m68000-python](https://github.com/alewman/m68000-python).

```toml
[dependencies]
m68000-rust = { package = "m68000-rust-fast", git = "https://github.com/alewman/m68000-rust-fast", rev = "c93e0484a61a57fcd65a3a166cd60ca7926fa2a4" }
```

## What works, and what does not

**Works.** Everything m68000-rust does, with the same results on every check: the whole 68000
instruction set, the prefetch queue, exceptions and interrupts, every bus access in order, the
clock total of each step, state capture and restore, and the trace format. The core alone builds
`no_std`; the trace writer and the command-line programs need the default `std` feature.

**Faster where.** On its own benchmark (two recorded game runs, 52.9 million instructions, on a
minimal host) it ran 1.38 times as fast as the fork's starting point, counting the slowest of
three code layouts, and 1.22 times on four synthetic loops (2026-10-03, one desktop x86
processor). Inside a whole machine the gain is small, because most of a 68000's time there is
the machine's bus around the core: the family's Mega Drive emulator gained 1.0% to 1.7%, and
its Neo Geo emulator measured nothing outside its noise and stayed on m68000-rust. Twelve other
optimisations were measured and removed ([docs/not-kept.md](docs/not-kept.md)).

**Not known.** Like m68000-rust, this adds no evidence about the real chip: it is checked
against m68000-python and the test sets that reference runs, so it is as right as the reference
and no more. The speed figures come from one processor and from commits that a later history
rewrite removed, so they cannot be rerun as written; no phone or handheld has been measured. The
crate is version 0.1.0 and not on crates.io.

## A short example

```rust
use m68000_rust::{Bus, BusError, Cycle, M68000};

struct Ram(Vec<u8>);
impl Bus for Ram {
    fn read_byte(&mut self, a: u32, _: Cycle) -> Result<u8, BusError> {
        Ok(self.0[a as usize])
    }
    fn read_word(&mut self, a: u32, _: Cycle) -> Result<u16, BusError> {
        Ok(u16::from_be_bytes([self.0[a as usize], self.0[a as usize + 1]]))
    }
    fn write_byte(&mut self, a: u32, v: u8, _: Cycle) -> Result<(), BusError> {
        self.0[a as usize] = v;
        Ok(())
    }
    fn write_word(&mut self, a: u32, v: u16, _: Cycle) -> Result<(), BusError> {
        self.0[a as usize..a as usize + 2].copy_from_slice(&v.to_be_bytes());
        Ok(())
    }
}

fn main() {
    let mut ram = Ram(vec![0; 1 << 16]);
    ram.0[0..8].copy_from_slice(&[0, 0, 0x80, 0, 0, 0, 0x10, 0]); // SSP $8000, PC $1000
    ram.0[0x1000..0x1004].copy_from_slice(&[0x70, 0x05, 0x52, 0x80]); // moveq #5,D0; addq.l #1,D0
    let mut cpu = M68000::new(ram);
    cpu.reset();
    assert_eq!(cpu.step(), 4); // one instruction; returns the clocks it took
    assert_eq!(cpu.step(), 8);
    assert_eq!(cpu.r[0], 6);
}
```

The source is the same as for m68000-rust; only the `Cargo.toml` line differs. (The package is
`m68000-rust-fast` and the library inside it is still `m68000_rust`.) Rust 1.85 or newer.

## How it is tested, and what each test proves

A speed fork has two things to show: that it behaves exactly as its parent, and that it is
faster where that matters. Neither says anything about the real chip.

| Check | What runs | Passing shows |
| --- | --- | --- |
| m68000-rust's seven rungs, run on this code (`scripts/ladder.sh`) | example programs, 20 interrupt scenarios and two recorded game runs side by side with m68000-python; SingleStepTests/m68000, the BCD tables and SingleStepTests/680x0 in Rust; `ipl_sample_clock` for every opcode | the parent's counts exactly: 3 of 3 and 20 of 20 identical traces, 24,597,382 and 28,253,448 identical records, 317,500 of 317,500 cases, 525,312 BCD results, the reference's 680x0 table line for line, 131,070 lines of the sample clock |
| The same core inside WebAssembly (`scripts/wasm-check.sh`) | the BCD tables and the 23 example and interrupt traces, under Node | 525,312 agree and 23 of 23 match: the `no_std` build computes the same |
| The benchmark's own host (`m68k-replay-bench --check`) | the two game runs on the minimal host | the same instruction and clock counts as on the checking host, so the benchmark times the real work |
| Speed, three code layouts (`scripts/ab.sh`) | base and candidate built three ways and timed alternately on one core | a change is kept only if it wins on every layout; a single build can win by where the linker puts code |
| Speed in a whole machine | the family's Mega Drive and Neo Geo emulators with and without this fork | 1.0% to 1.7%, and no measurable gain |

The seven rungs were last run together at `80c805c` on 2026-12-31 against m68000-python
`652675a` (`scripts/ladder.sh`, clean in 545 s): `cargo test --release` passes 53 tests (14
conformance_kit, 1 instruction_words, 7 ipl_sample, 3 json_text, 23 manual_rules, 1
reference_sweep, 2 rung1, 1 runners, 1 doc); the format and lints are clean; `cargo build
--release --no-default-features --lib` builds; and `scripts/seeded_faults.py` catches all 11
faults (the parent's nine and two of the fork's own) and all 131 rule faults (`--rules`); the
unchanged copy is judged first.
[docs/status.md](docs/status.md) has every command, count, commit and date.

```console
cargo test --release                              # 53 tests, seconds, needs nothing else
cargo build --release --no-default-features --lib # the core without the standard library
scripts/ladder.sh                                 # all seven rungs; SKIP3=1 leaves out the game runs
python3 scripts/seeded_faults.py --list           # the seeded faults of the ipl_sample_clock rule
scripts/ab.sh BASE                                # the benchmark against commit BASE, three layouts
```

The scripts need git and Python 3.11 or newer. The rungs need a m68000-python checkout, the test sets and the recorded game runs
([docs/fast.md](docs/fast.md)). Continuous integration runs the format check, lints, tests, rungs 2 and 4.

## Where it sits in the family

This is one of a family of emulators that keeps three versions of each part. The Python one is
the specification, where hardware behaviour is defined and corrected; the Rust one transcribes it
line by line and must match it on every bus cycle; the fast one (this) may optimise freely but
must not change a cycle, and must show a speed gain on every code layout it is measured on. A
wrong behaviour found here is reported to m68000-python, fixed there, and arrives here by merging
m68000-rust. This fork last merged m68000-rust `e11b724`, which has its carry of m68000-python `de16351`
(whose `src/` is `4454d54`'s plus `ipl_sample_clock`). megadrive-rust-fast and
segacd-rust-fast (not public yet) pin it at a fixed revision.

## More to read

- [docs/fast.md](docs/fast.md): the changes that were kept, each with its measurement, the rungs,
  the WebAssembly check, the programs and scripts.
- [docs/not-kept.md](docs/not-kept.md): what was tried and removed, with numbers.
- [docs/status.md](docs/status.md) and [docs/provenance.md](docs/provenance.md): the current
  counts, and where everything came from.
- [docs/handoff-brief.md](docs/handoff-brief.md), [docs/build-record.md](docs/build-record.md) and
  the two `docs/m68000-rust-*.md` files: this fork's and its parent's briefs and records (history).

## Licence and credits

MIT, like the reference; see [LICENSE](LICENSE) and [NOTICE](NOTICE). The SingleStepTests/m68000
corpus (MIT) and flamewing's verifier (GPL-3.0; only the SHA-256 of its table is used) are
external and not bundled. No third-party code is included.

The behaviour is m68000-python's, by way of m68000-rust, and so are its sources: Motorola's
*M68000 Family Programmer's Reference Manual* and *M68000 User's Manual*. The DIVU/DIVS clock rule
is fitted to the SingleStepTests/m68000 corpus (Copyright (c) 2024 SingleStepTests, MIT).
Musashi's BCD mechanism (Karl Stenerud, MIT) is described in m68000-python's documents and
followed in `src/bcd.rs`. The autovector E-clock rule in `src/cpu.rs` is stated in our own words
from MAME's `m68000.cpp` (Olivier Galibert, BSD-3-Clause); no MAME code is reproduced, and MAME's
header-less m68000 files (GPL) are not used. SingleStepTests/680x0 is Tom Harte's (no licence
stated; run only, kept outside this repository). WinUAE (Toni Wilen and the UAE authors, GPL) and
MAME are otherwise only run, as closed boxes, by m68000-python's tooling.
[docs/provenance.md](docs/provenance.md) has the record.
