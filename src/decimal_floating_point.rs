use core::ops::{Add, Div, Mul, Neg, Sub};

use ufmt::{uDebug, uDisplay, uwrite};

#[derive(Copy, Clone, Default)]
pub struct DecimalFloatingPoint {
    pub sign: bool,
    pub value: u64,
    pub exponent: i16,
}

impl Mul for DecimalFloatingPoint {
    type Output = Option<Self>;

    fn mul(self, rhs: Self) -> Self::Output {
        let mut value = self.value as u128 * rhs.value as u128;
        let mut exponent = self.exponent.checked_add(rhs.exponent)?;

        let mut remainder = 0;
        while value > u64::MAX as u128 {
            remainder = value % 10;
            value /= 10;
            exponent = exponent.checked_add(1)?;
        }

        if remainder >= 5 {
            value += 1;
        }

        Some(Self {
            sign: self.sign ^ rhs.sign,
            value: value as u64,
            exponent: self.exponent + rhs.exponent,
        })
    }
}

impl Div for DecimalFloatingPoint {
    type Output = Option<Self>;

    fn div(self, rhs: Self) -> Self::Output {
        const DIGIT_OFFSET: u32 = 19;
        const DIGIT_MULTIPLE: u128 = 10u128.pow(DIGIT_OFFSET);

        let mut value = rounding_div(self.value as u128 * DIGIT_MULTIPLE, rhs.value as u128);
        let mut exponent = self
            .exponent
            .checked_sub(rhs.exponent)?
            .checked_sub(DIGIT_OFFSET as i16)?;

        let mut remainder = 0;
        while value != 0 && value % 10 == 0 || value > u64::MAX as u128 {
            remainder = value % 10;
            value /= 10;
            exponent = exponent.checked_add(1)?;
        }

        if remainder >= 5 {
            value += 1;
        }

        Some(Self {
            sign: self.sign ^ rhs.sign,
            value: value as u64,
            exponent,
        })
    }
}

impl Add for DecimalFloatingPoint {
    type Output = Option<Self>;

    fn add(self, rhs: Self) -> Self::Output {
        let (mut smaller, mut larger) = if self.exponent > rhs.exponent {
            (rhs, self)
        } else {
            (self, rhs)
        };

        while larger.exponent > smaller.exponent {
            let Some(value) = larger.value.checked_mul(10) else {
                break;
            };
            larger.value = value;
            larger.exponent -= 1;
        }

        let mut remainder = 0;
        for _ in smaller.exponent..larger.exponent - 1 {
            remainder = smaller.value % 10;
            smaller.value /= 10;
        }
        smaller.exponent = larger.exponent;

        if remainder >= 5 {
            smaller.value += 1;
        }

        let (lhs, rhs) = if self.exponent > rhs.exponent {
            (smaller, larger)
        } else {
            (larger, smaller)
        };

        let sign = if lhs.sign == rhs.sign {
            lhs.sign
        } else {
            (lhs.value < rhs.value) ^ lhs.sign
        };

        let mut exponent = lhs.exponent;

        let mut value = if lhs.sign == rhs.sign {
            let mut value = lhs.value as u128 + rhs.value as u128;
            if value > u64::MAX as u128 {
                let remainder = value % 10;
                value /= 10;
                if remainder >= 5 {
                    value += 1;
                }
                exponent += 1;
            };
            value as u64
        } else {
            lhs.value.abs_diff(rhs.value)
        };

        while value != 0 && value % 10 == 0 && exponent < i16::MAX {
            value /= 10;
            exponent += 1;
        }

        Some(Self {
            sign,
            value,
            exponent,
        })
    }
}

impl Neg for DecimalFloatingPoint {
    type Output = Self;

    fn neg(self) -> Self::Output {
        Self {
            sign: !self.sign,
            ..self
        }
    }
}

impl Sub for DecimalFloatingPoint {
    type Output = Option<Self>;

    fn sub(self, rhs: Self) -> Self::Output {
        self + -rhs
    }
}

fn rounding_div(lhs: u128, rhs: u128) -> u128 {
    (lhs + rhs / 2) / rhs
}

impl uDisplay for DecimalFloatingPoint {
    fn fmt<W>(&self, fmt: &mut ufmt::Formatter<'_, W>) -> Result<(), W::Error>
    where
        W: ufmt::uWrite + ?Sized,
    {
        if self.sign {
            uwrite!(fmt, "-")?;
        }

        uwrite!(fmt, "{}*10^{}", self.value, self.exponent)
    }
}

impl uDebug for DecimalFloatingPoint {
    fn fmt<W>(&self, fmt: &mut ufmt::Formatter<'_, W>) -> Result<(), W::Error>
    where
        W: ufmt::uWrite + ?Sized,
    {
        uwrite!(fmt, "{}", self)
    }
}
