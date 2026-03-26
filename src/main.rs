#![no_std]
#![no_main]
#![feature(abi_avr_interrupt)]

pub mod time;

use arduino_hal::{
    port::{
        mode::{Floating, Input},
        Pin, PinOps,
    },
    prelude::_unwrap_infallible_UnwrapInfallible,
};
use avr_device::interrupt;
use panic_halt as _;
use ufmt::{derive::uDebug, uwriteln};

#[arduino_hal::entry]
fn main() -> ! {
    let dp = arduino_hal::Peripherals::take().unwrap();
    let pins = arduino_hal::pins!(dp);
    let mut serial = arduino_hal::default_serial!(dp, pins, 57600);

    time::micros_init(dp.TC0);
    unsafe { interrupt::enable() };

    pins.d2.into_output().set_low();
    pins.d3.into_output().set_high();

    let ir_signal = pins.d4.into_floating_input();

    loop {
        let instruction = read_ir_remote(&ir_signal);

        uwriteln!(serial, "{:?}", instruction).unwrap_infallible();
    }
}

fn read_ir_remote(ir_signal: &Pin<Input<Floating>, impl PinOps>) -> IrRemoteCommand {
    'outer: loop {
        while ir_signal.is_high() {}
        let Some(low_pulse) = read_pulse_length(&ir_signal, false, 9500) else {
            continue;
        };
        if low_pulse < 8500 {
            continue;
        }
        let Some(high_pulse) = read_pulse_length(&ir_signal, true, 5000) else {
            continue;
        };
        if high_pulse < 4000 {
            if high_pulse > 1500 && high_pulse < 2500 {
                return IrRemoteCommand::Repeat;
            }

            continue;
        }

        let mut input = [0u8; 4];

        for i in 0..4 {
            for _ in 0..8 {
                let time = loop {
                    let Some(time) = read_pulse_length(&ir_signal, true, 5000) else {
                        continue 'outer;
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
            continue;
        }

        return IrRemoteCommand::Instruction {
            address: input[0],
            command: input[2],
        };
    }
}

#[derive(uDebug)]
enum IrRemoteCommand {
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
