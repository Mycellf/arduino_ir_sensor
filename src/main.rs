#![no_std]
#![no_main]
#![feature(abi_avr_interrupt)]
#![feature(let_chains)]

pub mod calculator;
pub mod decimal_floating_point;
pub mod ir_remote;
pub mod time;

use arduino_hal::prelude::_unwrap_infallible_UnwrapInfallible;
use avr_device::interrupt;
use panic_halt as _;
use ufmt::uwrite;

use crate::{
    calculator::{Calculator, Command},
    ir_remote::IrRemoteCommand,
};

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
    let mut calculator = Calculator::default();

    loop {
        let Some(remote_command) = ir_remote::read(&ir_signal) else {
            continue;
        };

        if let IrRemoteCommand::Instruction {
            address: 0,
            command,
        } = remote_command
        {
            serial.write_byte(b'\r');
            for _ in 0..30 {
                serial.write_byte(b' ');
            }
            serial.write_byte(b'\r');

            calculator.send_command(command);

            if let Some(stored_command) = calculator.stored_command {
                let character = match stored_command {
                    Command::Add => b'+',
                    Command::Sub => b'-',
                    Command::Mul => b'*',
                    Command::Div => b'/',
                    _ => b'\0',
                };

                serial.write_byte(character);
                serial.write_byte(b' ');
            }

            if let Some(value) = calculator.value
                && calculator.stored_command.is_none()
            {
                uwrite!(serial, "= {}", value).unwrap_infallible();
            } else {
                if calculator.stored_command.is_none() {
                    serial.write_byte(b' ');
                    serial.write_byte(b' ');
                }

                uwrite!(serial, "{}", calculator.input).unwrap_infallible();
            }
        }
    }
}
