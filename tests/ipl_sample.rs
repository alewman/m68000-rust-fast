// SPDX-License-Identifier: MIT
//! `M68000::ipl_sample_clock`: when an instruction samples the interrupt inputs
//! (m68000-python de16351's `tests/test_ipl_sample.py`, carried whole).
//!
//! One rule (m68000-python's docs/interrupt-lifecycle.md, "When the inputs are
//! sampled"): at the start of the last microword that loads IR from IRC. The
//! measured forms are m68000-python's `validation/ipl_sampling.tsv`, copied to
//! `tests/data/ipl_sampling.tsv`: Nuked-MD's brackets, OBSERVED, run as a
//! closed box. Everything here compares this core with the reference's numbers;
//! nothing here is a new hardware claim.

use std::collections::HashMap;

use m68000_rust::{Bus, BusError, CpuState, Cycle, M68000};

const NOP: u16 = 0x4E71;

/// The reference's `Bus`: flat RAM of 16-bit words, byte writes not read back.
struct Words(HashMap<u32, u16>);

impl Bus for Words {
    fn read_byte(&mut self, address: u32, _cycle: Cycle) -> Result<u8, BusError> {
        let word = self.0.get(&(address & !1)).copied().unwrap_or(0);
        Ok(if address & 1 != 0 {
            word as u8
        } else {
            (word >> 8) as u8
        })
    }

    fn read_word(&mut self, address: u32, _cycle: Cycle) -> Result<u16, BusError> {
        Ok(self.0.get(&address).copied().unwrap_or(0))
    }

    fn write_byte(&mut self, _address: u32, _value: u8, _cycle: Cycle) -> Result<(), BusError> {
        Ok(()) // no form reads back a byte it wrote
    }

    fn write_word(&mut self, address: u32, value: u16, _cycle: Cycle) -> Result<(), BusError> {
        self.0.insert(address, value);
        Ok(())
    }
}

fn set_long(memory: &mut HashMap<u32, u16>, address: u32, value: u32) {
    memory.insert(address, (value >> 16) as u16);
    memory.insert(address + 2, value as u16);
}

/// The reference's `make`: a CPU with `program` at $1000 after a reset through
/// vectors 0 and 1.
fn make(program: &[u16]) -> M68000<Words> {
    let mut memory = HashMap::new();
    set_long(&mut memory, 0, 0x8000);
    set_long(&mut memory, 4, 0x1000);
    for (index, word) in program.iter().enumerate() {
        memory.insert(0x1000 + 2 * index as u32, *word);
    }
    let mut cpu = M68000::new(Words(memory));
    cpu.reset();
    cpu
}

fn hex_words(text: &str) -> Vec<u16> {
    text.split_whitespace()
        .map(|word| u16::from_str_radix(word, 16).unwrap())
        .collect()
}

/// One row of `validation/ipl_sampling.tsv`.
struct Row {
    instruction: String,
    before: Vec<u16>,
    words: Vec<u16>,
    clocks: u32,
    before_end: u32,
    refused: f64,
    taken: f64,
}

fn rows() -> Vec<Row> {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/ipl_sampling.tsv");
    let text = std::fs::read_to_string(path).unwrap();
    let mut lines = text
        .lines()
        .filter(|line| !line.starts_with('#') && !line.is_empty());
    let header = lines.next().unwrap();
    assert!(
        header.starts_with(
            "instruction\tbefore\twords\tclocks\tbefore end\tmicroword\trefused\ttaken\tMoira"
        ),
        "{header}"
    );
    lines
        .map(|line| {
            let f: Vec<&str> = line.split('\t').collect();
            Row {
                instruction: f[0].to_string(),
                before: hex_words(f[1]),
                words: hex_words(f[2]),
                clocks: f[3].parse().unwrap(),
                before_end: f[4].parse().unwrap(),
                refused: f[6].parse().unwrap(),
                taken: f[7].parse().unwrap(),
            }
        })
        .collect()
}

/// megadrive's `test_the_measured_forms`: the core's sample lies in the bracket
/// the detector left: refused below, taken above.
#[test]
fn the_measured_forms() {
    const HEAD: [u16; 13] = [
        0x41F9, 0x00FF, 0x1000, // lea $FF1000.l,a0
        0x43F9, 0x00FF, 0x5000, // lea $FF5000.l,a1
        0x4FF9, 0x00FF, 0xFE00, // lea $FFFE00.l,a7
        0x7A00, 0x7003, 0x7205, 0x7800, // moveq #0,d5; #3,d0; #5,d1; #0,d4
    ];
    let all = rows();
    assert!(all.len() >= 240, "rows: {}", all.len());
    for row in all {
        let mut before = HEAD.to_vec();
        before.extend_from_slice(&row.before);
        let mut program = before.clone();
        program.extend_from_slice(&row.words);
        program.extend([NOP; 6]);
        let mut memory: HashMap<u32, u16> = HashMap::new();
        for (index, word) in program.iter().enumerate() {
            memory.insert(0x1000 + 2 * index as u32, *word);
        }
        memory.insert(4, 0);
        memory.insert(6, 0x1000);
        let mut cpu = M68000::new(Words(memory));
        cpu.reset();
        let target = 0x1000 + 2 * before.len() as u32;
        for _ in 0..before.len() {
            if cpu.program_counter() == target {
                break;
            }
            cpu.step();
        }
        assert_eq!(cpu.program_counter(), target, "{}", row.instruction);
        assert_eq!(cpu.step(), row.clocks, "{}", row.instruction);
        let sample = cpu
            .ipl_sample_clock()
            .unwrap_or_else(|| panic!("{}: no sample", row.instruction));
        let before_end = cpu.step_clocks() - sample;
        assert!(
            row.refused < f64::from(before_end) && f64::from(before_end) < row.taken,
            "{}: {before_end} not in ({}, {})",
            row.instruction,
            row.refused,
            row.taken
        );
        assert_eq!(before_end, row.before_end, "{}", row.instruction);
    }
}

/// A bus that logs each access as `(step_clocks - 4, kind)` with kind p, r or w,
/// returning what the reference's `test_every_opcode_follows_the_charts` does.
#[derive(Default)]
struct RuleBus {
    log: Vec<(u32, u8)>,
    trapped: Vec<u32>,
    fetched: HashMap<u32, u32>,
}

impl RuleBus {
    fn read(&mut self, address: u32, cycle: Cycle) -> u16 {
        let program = cycle.fc & 3 == 2;
        self.log
            .push((cycle.step_clocks - 4, if program { b'p' } else { b'r' }));
        if program {
            self.fetched.insert(address, cycle.step_clocks);
        }
        if address < 0x400 {
            self.trapped.push(address);
            return if address & 2 != 0 { 0x2000 } else { 0 };
        }
        0x4000
    }
}

impl Bus for RuleBus {
    fn read_byte(&mut self, address: u32, cycle: Cycle) -> Result<u8, BusError> {
        Ok(self.read(address, cycle) as u8)
    }
    fn read_word(&mut self, address: u32, cycle: Cycle) -> Result<u16, BusError> {
        Ok(self.read(address, cycle))
    }
    fn write_byte(&mut self, _address: u32, _value: u8, cycle: Cycle) -> Result<(), BusError> {
        self.log.push((cycle.step_clocks - 4, b'w'));
        Ok(())
    }
    fn write_word(&mut self, _address: u32, _value: u16, cycle: Cycle) -> Result<(), BusError> {
        self.log.push((cycle.step_clocks - 4, b'w'));
        Ok(())
    }
}

/// The rule over the bus log: the closing prefetch, unless the charts load IR
/// earlier (the reference's `expected`).
fn expected(opcode: u16, log: &[(u32, u8)], trapped: bool) -> u32 {
    let program: Vec<u32> = log
        .iter()
        .filter(|(_, k)| *k == b'p')
        .map(|(s, _)| *s)
        .collect();
    let reads: Vec<u32> = log
        .iter()
        .filter(|(_, k)| *k == b'r')
        .map(|(s, _)| *s)
        .collect();
    let writes: Vec<u32> = log
        .iter()
        .filter(|(_, k)| *k == b'w')
        .map(|(s, _)| *s)
        .collect();
    if trapped {
        return *program.last().unwrap();
    }
    let line = opcode >> 12;
    let size = (opcode >> 6) & 3;
    let mode = (opcode >> 3) & 7;
    if (1..=3).contains(&line) {
        let to = (opcode >> 6) & 7;
        let from_queue = mode < 2 || (opcode & 0x3F) == 0x3C;
        if to == 3 || (line == 2 && from_queue && matches!(to, 2 | 5 | 6)) {
            return *writes.last().unwrap();
        }
    }
    if (line == 9 || line == 0xD) && opcode & 0x138 == 0x108 && size != 3 {
        return if size == 2 {
            writes[0]
        } else {
            *reads.last().unwrap()
        };
    }
    if (line == 8 || line == 0xC) && opcode & 0x1F8 == 0x108 {
        return *reads.last().unwrap();
    }
    if line == 0xB && opcode & 0x138 == 0x108 && size != 3 {
        return if size == 2 { reads[2] } else { reads[1] };
    }
    if opcode & 0xF138 == 0x0108 && opcode & 0x80 == 0 {
        return *reads.last().unwrap();
    }
    if opcode & 0xFFB8 == 0x4C98 {
        return reads[0];
    }
    if opcode & 0xFFF8 == 0x4E50 {
        return writes[0];
    }
    if opcode & 0xFFF8 == 0x4E58 {
        return *reads.last().unwrap();
    }
    if opcode & 0xFFF8 == 0x4870 || opcode == 0x487B {
        return *program.last().unwrap() - 2;
    }
    if opcode == 0x4E70 {
        return 2;
    }
    *program.last().unwrap()
}

/// Every word but STOP, with every Dn.w count (0: DBcc expires) and even
/// addresses. The rule needs one thing whatever the charts say: the sample is a
/// load of IR from IRC, so the next instruction's first word must be in IRC by
/// then.
#[test]
fn every_opcode_follows_the_charts() {
    for count in [0u32, 5] {
        let mut cpu = M68000::new(RuleBus::default());
        let mut seen = 0u32;
        for opcode in 0..=0xFFFFu16 {
            if opcode == 0x4E72 {
                continue;
            }
            let mut state: CpuState = cpu.capture_state();
            state.d = [count; 8];
            state.a = [0x4000; 7];
            state.ssp = 0x4000;
            state.sr = 0x2700;
            state.pc = 0x1000; // restore_state puts the queue four bytes ahead: $1004
            state.ir = opcode;
            state.irc = 0x4000;
            cpu.restore_state(&state);
            cpu.bus.log.clear();
            cpu.bus.trapped.clear();
            cpu.bus.fetched.clear();
            cpu.step();
            let sample = cpu
                .ipl_sample_clock()
                .unwrap_or_else(|| panic!("{opcode:#06x}: no sample"));
            assert_eq!(
                sample,
                expected(opcode, &cpu.bus.log, !cpu.bus.trapped.is_empty()),
                "{opcode:#06x}"
            );
            assert!(
                cpu.bus
                    .fetched
                    .get(&(cpu.program_counter() & 0xFFFFFF))
                    .copied()
                    .unwrap_or(0)
                    <= sample,
                "{opcode:#06x}"
            );
            seen += 1;
        }
        assert_eq!(seen, 0xFFFF);
    }
}

#[test]
fn steps_that_load_no_instruction_have_no_sample() {
    let mut cpu = make(&[0x4E72, 0x2700, NOP]);
    assert_eq!(cpu.ipl_sample_clock(), Some(cpu.step_clocks() - 4)); // the reset's closing prefetch
    cpu.step(); // STOP
    assert!(cpu.stopped);
    assert_eq!(cpu.ipl_sample_clock(), None);
    let mut cpu = make(&[NOP, 0x4E72, 0x2700]);
    cpu.step();
    assert_eq!(cpu.ipl_sample_clock(), Some(0));
    cpu.stopped = true;
    cpu.step(); // idle clocks
    assert_eq!(cpu.ipl_sample_clock(), None);
    cpu.stopped = false;
    cpu.step(); // STOP, after a step that had none
    assert_eq!(cpu.ipl_sample_clock(), None);
    let mut cpu = make(&[NOP]);
    cpu.halted = true;
    cpu.step();
    assert_eq!(cpu.ipl_sample_clock(), None);
}

/// A double bus fault: MOVE.W D0,(A0) to an odd address faults before any
/// prefetch, MOVE.L D0,-(A0) after its own; the vector is odd, so the entry
/// faults again.
#[test]
fn the_step_that_halts_has_no_sample() {
    for opcode in [0x3080u16, 0x2100] {
        let mut cpu = make(&[NOP, opcode, NOP]);
        set_long(&mut cpu.bus.0, 3 * 4, 0x3001);
        cpu.r[8] = 0x5001;
        cpu.step();
        assert_eq!(cpu.ipl_sample_clock(), Some(0), "{opcode:#06x}");
        cpu.step();
        assert!(cpu.halted, "{opcode:#06x}");
        assert_eq!(cpu.ipl_sample_clock(), None, "{opcode:#06x}");
    }
}

#[test]
fn a_reset_that_halts_has_no_sample() {
    let mut cpu = make(&[NOP]);
    cpu.step();
    set_long(&mut cpu.bus.0, 4, 0x1001);
    cpu.reset();
    assert!(cpu.halted);
    assert_eq!(cpu.ipl_sample_clock(), None);
}

#[test]
fn a_new_cpu_has_no_sample_and_the_property_is_read_only() {
    let cpu = M68000::new(Words(HashMap::new()));
    assert_eq!(cpu.ipl_sample_clock(), None);
}

/// MOVE.L D0,-(A0), 12 clocks: a level that rises 11 clocks before its end waits
/// for the next instruction, and one that rises 12 before it does not.
#[test]
fn a_host_can_place_the_boundary_with_it() {
    for (rises, taken_after) in [(0u64, 1u32), (1, 2)] {
        let mut cpu = make(&[0x2100, NOP, NOP, NOP]);
        set_long(&mut cpu.bus.0, 28 * 4, 0x2000);
        cpu.r[8] = 0x5000;
        cpu.sr = 0x2000;
        let start = cpu.clock;
        let mut steps = 0u32;
        while cpu.program_counter() != 0x2000 && steps < 4 {
            let began = cpu.clock;
            cpu.step();
            steps += 1;
            if let Some(sample) = cpu.ipl_sample_clock() {
                if start + rises <= began + u64::from(sample) {
                    cpu.set_ipl(4);
                }
            }
        }
        assert_eq!(steps - 1, taken_after);
    }
}
