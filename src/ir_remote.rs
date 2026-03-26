use arduino_hal::port::{
    mode::{Floating, Input},
    Pin, PinOps,
};
use panic_halt as _;
use ufmt::derive::uDebug;

use crate::time;

pub fn read(ir_signal: &Pin<Input<Floating>, impl PinOps>) -> Option<IrRemoteCommand> {
    if ir_signal.is_high() {
        return None;
    }
    let Some(low_pulse) = read_pulse_length(&ir_signal, false, 9500) else {
        return None;
    };
    if low_pulse < 2500 {
        return None;
    }
    let Some(high_pulse) = read_pulse_length(&ir_signal, true, 5000) else {
        return None;
    };
    if high_pulse < 4000 {
        if high_pulse > 1500 && high_pulse < 2500 {
            return Some(IrRemoteCommand::Repeat);
        } else {
            return None;
        }
    }

    let mut input = [0u8; 4];

    for i in 0..4 {
        for _ in 0..8 {
            let time = loop {
                let Some(time) = read_pulse_length(&ir_signal, true, 5000) else {
                    return None;
                };

                if time > 300 {
                    break time;
                }
            };

            input[i] >>= 1;

            if time > 1000 {
                input[i] |= 1 << 7;
            }
        }
    }

    if input[0] != !input[1] || input[2] != !input[3] {
        return None;
    }

    return Some(IrRemoteCommand::Instruction {
        address: input[0],
        command: input[2],
    });
}

#[derive(uDebug)]
pub enum IrRemoteCommand {
    Instruction { address: u8, command: u8 },
    Repeat,
}

fn read_pulse_length(
    ir_signal: &Pin<Input<Floating>, impl PinOps>,
    state: bool,
    timeout: u64,
) -> Option<u64> {
    let read_start = time::micros();
    while ir_signal.is_high() ^ state {
        if time::micros() - read_start > timeout {
            return None;
        }
    }

    let pulse_start = time::micros();

    while ir_signal.is_low() ^ state {
        if time::micros() - read_start > timeout {
            return None;
        }
    }

    Some(time::micros() - pulse_start)
}
