// SPDX-License-Identifier: MIT
//! `ipl_sample_clock` for every opcode (STOP aside), with register lists of 0 and
//! 5 entries: rung 7's half of the comparison with m68000-python's
//! `tests/test_ipl_sample.py` set-up. One line per opcode:
//! `opcode count clocks sample`, sample `-` when none.

use m68000_rust::{Bus, BusError, Cycle, M68000};

struct Plain;

fn value(address: u32) -> u16 {
    if address < 0x400 {
        if address & 2 != 0 {
            0x2000
        } else {
            0
        }
    } else {
        0x4000
    }
}

impl Bus for Plain {
    fn read_byte(&mut self, address: u32, _cycle: Cycle) -> Result<u8, BusError> {
        Ok(value(address) as u8)
    }
    fn read_word(&mut self, address: u32, _cycle: Cycle) -> Result<u16, BusError> {
        Ok(value(address))
    }
    fn write_byte(&mut self, _address: u32, _value: u8, _cycle: Cycle) -> Result<(), BusError> {
        Ok(())
    }
    fn write_word(&mut self, _address: u32, _value: u16, _cycle: Cycle) -> Result<(), BusError> {
        Ok(())
    }
}

fn main() {
    let mut out = String::new();
    for count in [0u32, 5] {
        let mut cpu = M68000::new(Plain);
        for opcode in 0..=0xFFFFu16 {
            if opcode == 0x4E72 {
                continue;
            }
            let mut state = cpu.capture_state();
            state.d = [count; 8];
            state.a = [0x4000; 7];
            state.ssp = 0x4000;
            state.sr = 0x2700;
            state.pc = 0x1000; // restore_state puts the queue four bytes ahead: $1004
            state.ir = opcode;
            state.irc = 0x4000;
            cpu.restore_state(&state);
            let clocks = cpu.step();
            let sample = match cpu.ipl_sample_clock() {
                Some(sample) => sample.to_string(),
                None => String::from("-"),
            };
            out.push_str(&format!("{opcode:04x} {count} {clocks} {sample}\n"));
        }
    }
    print!("{out}");
}
