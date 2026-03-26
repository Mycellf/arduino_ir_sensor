use ufmt::derive::uDebug;

use crate::decimal_floating_point::DecimalFloatingPoint;

#[derive(Default)]
pub struct Calculator {
    pub value: Option<DecimalFloatingPoint>,
    pub stored_command: Option<Command>,

    pub input: DecimalFloatingPoint,
    pub decimal: bool,
}

impl Calculator {
    pub fn send_command(&mut self, command_id: u8) {
        let Some(command) = Command::from_id(command_id) else {
            return;
        };

        match command {
            Command::Clear => {
                self.value = None;
                self.reset_input();
            }
            Command::Enter => {
                self.run_operation();
            }

            Command::Add | Command::Sub | Command::Mul | Command::Div => {
                if self.value.is_none() {
                    self.value = Some(self.input);
                } else {
                    self.run_operation();
                }
                self.reset_input();
                self.stored_command = Some(command);
            }

            Command::Neg => {
                self.input.sign ^= true;
            }
            Command::Decimal => {
                self.decimal = true;
            }
            Command::Digit(digit) => 'outer: {
                if self.stored_command.is_none() {
                    self.value = None;
                }
                if let Some(value) = self.input.value.checked_mul(10) {
                    if self.decimal {
                        if self.input.exponent <= i16::MIN {
                            break 'outer;
                        }

                        self.input.exponent -= 1;
                    }
                    self.input.value = value + digit as u64;
                } else if digit == 0 && !self.decimal {
                    self.input.exponent = self.input.exponent.saturating_add(1);
                }
            }
        }
    }

    pub fn reset_input(&mut self) {
        self.stored_command = None;

        self.input = DecimalFloatingPoint {
            sign: false,
            value: 0,
            exponent: 0,
        };
        self.decimal = false;
    }

    pub fn run_operation(&mut self) {
        if let Some(value) = &mut self.value
            && let Some(command) = self.stored_command
        {
            self.value = match command {
                Command::Add => *value + self.input,
                Command::Sub => *value - self.input,
                Command::Mul => *value * self.input,
                Command::Div => *value / self.input,

                _ => return,
            };

            self.reset_input();
        }
    }
}

#[derive(Copy, Clone, uDebug)]
pub enum Command {
    Clear,
    Enter,

    Add,
    Sub,
    Mul,
    Div,

    Neg,
    Decimal,
    Digit(u8),
}

impl Command {
    pub fn from_id(id: u8) -> Option<Command> {
        Some(match id {
            69 => Command::Clear,
            71 => Command::Enter,

            70 => Command::Add,
            21 => Command::Sub,
            9 => Command::Mul,
            7 => Command::Div,

            64 => Command::Neg,
            25 => Command::Decimal,
            22 => Command::Digit(0),
            12 => Command::Digit(1),
            24 => Command::Digit(2),
            94 => Command::Digit(3),
            8 => Command::Digit(4),
            28 => Command::Digit(5),
            90 => Command::Digit(6),
            66 => Command::Digit(7),
            82 => Command::Digit(8),
            74 => Command::Digit(9),

            _ => return None,
        })
    }
}
