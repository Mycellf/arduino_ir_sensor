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
use ufmt::uwriteln;

use crate::{calculator::Calculator, ir_remote::IrRemoteCommand};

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
            calculator.send_command(command);

            uwriteln!(
                serial,
                "value: {:?}, input: {}, command: {:?}",
                calculator.value,
                calculator.input,
                calculator.stored_command,
            )
            .unwrap_infallible();
        }
    }
}
