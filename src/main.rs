#![no_std]
#![no_main]
#![feature(abi_avr_interrupt)]
#![feature(let_chains)]

pub mod calculator;
pub mod decimal_floating_point;
pub mod ir_remote;
pub mod time;

use core::{convert::Infallible, fmt::Write};

use arduino_hal::{prelude::_unwrap_infallible_UnwrapInfallible, I2c};
use avr_device::interrupt;
use panic_halt as _;
use ssd1306::{
    mode::{DisplayConfig, TerminalMode},
    prelude::{DisplayRotation, I2CInterface},
    size::DisplaySize128x64,
    I2CDisplayInterface, Ssd1306,
};
use ufmt::{uWrite, uwrite};

use crate::{
    calculator::{Calculator, Command},
    ir_remote::IrRemoteCommand,
};

#[arduino_hal::entry]
fn main() -> ! {
    let dp = arduino_hal::Peripherals::take().unwrap();
    let pins = arduino_hal::pins!(dp);
    // let serial = arduino_hal::default_serial!(dp, pins, 57600);

    let i2c = I2c::new(
        dp.TWI,
        pins.a4.into_pull_up_input(),
        pins.a5.into_pull_up_input(),
        50000,
    );

    let interface = I2CDisplayInterface::new(i2c);

    let mut display =
        Ssd1306::new(interface, DisplaySize128x64, DisplayRotation::Rotate0).into_terminal_mode();
    display.init().unwrap();
    display.clear().unwrap();

    time::micros_init(dp.TC0);
    unsafe { interrupt::enable() };

    pins.d2.into_output().set_low();
    pins.d3.into_output().set_high();

    let ir_signal = pins.d4.into_floating_input();
    let mut calculator = Calculator::default();

    let mut writer = Display {
        display,
        column: 0,
        row: 0,
    };
    // let mut writer = serial;

    loop {
        let Some(remote_command) = ir_remote::read(&ir_signal) else {
            continue;
        };

        if let IrRemoteCommand::Instruction {
            address: 0,
            command,
        } = remote_command
        {
            // writer.write_byte(b'\r');
            // for _ in 0..30 {
            //     writer.write_byte(b' ');
            // }
            // writer.write_byte(b'\r');

            writer.clear();

            calculator.send_command(command);

            if let Some(stored_command) = calculator.stored_command {
                let character = match stored_command {
                    Command::Add => '+',
                    Command::Sub => '-',
                    Command::Mul => '*',
                    Command::Div => '/',
                    _ => unreachable!(),
                };

                uwrite!(writer, "{} ", character).unwrap_infallible();
            }

            if let Some(value) = calculator.value
                && calculator.stored_command.is_none()
            {
                uwrite!(writer, "= {}", value).unwrap_infallible();
            } else {
                if calculator.stored_command.is_none() {
                    uwrite!(writer, "  ").unwrap_infallible();
                }

                uwrite!(writer, "{}", calculator.input).unwrap_infallible();
            }
        }
    }
}

pub struct Display {
    display: Ssd1306<I2CInterface<I2c>, DisplaySize128x64, TerminalMode>,
    column: u8,
    row: u8,
}

impl uWrite for Display {
    type Error = Infallible;

    fn write_str(&mut self, s: &str) -> Result<(), Self::Error> {
        for byte in s.bytes() {
            self.display.write_char(byte as char).unwrap();
            self.column += 1;
            if self.column >= 16 {
                self.column = 0;
                self.row += 1;
            }
            self.display.set_position(self.column, self.row).unwrap();
        }

        Ok(())
    }
}

impl Display {
    pub fn clear(&mut self) {
        self.display.clear().unwrap();
        self.column = 0;
        self.row = 0;
    }
}
