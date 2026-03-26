//! CREDIT: <https://github.com/Rahix/avr-hal/blob/main/examples/arduino-uno/src/bin/uno-millis.rs>

use core::cell::Cell;

use avr_device::interrupt::{self, Mutex};

// Possible Values:
//
// ╔═══════════╦══════════════╦═══════════════════╗
// ║ PRESCALER ║ TIMER_COUNTS ║ Overflow Interval ║
// ╠═══════════╬══════════════╬═══════════════════╣
// ║         8 ║          125 ║           62.5 μs ║
// ║         8 ║          250 ║            125 μs ║
// ║        64 ║          125 ║            500 μs ║
// ║        64 ║          250 ║           1000 μs ║
// ║       256 ║          125 ║           2000 μs ║
// ║       256 ║          250 ║           4000 μs ║
// ║      1024 ║          125 ║           8000 μs ║
// ║      1024 ║          250 ║          16000 μs ║
// ╚═══════════╩══════════════╩═══════════════════╝
const PRESCALER: u32 = 8;
const TIMER_COUNTS: u32 = 125;

const MICROS_INCREMENT: u32 = PRESCALER * TIMER_COUNTS / 8;

static MICROS_COUNTER: Mutex<Cell<u64>> = Mutex::new(Cell::new(0));

pub fn micros_init(tc0: arduino_hal::pac::TC0) {
    // Configure the timer for the above interval (in CTC mode)
    // and enable its interrupt.
    tc0.tccr0a().write(|w| w.wgm0().ctc());
    tc0.ocr0a().write(|w| w.set(TIMER_COUNTS as u8));
    tc0.tccr0b().write(|w| match PRESCALER {
        8 => w.cs0().prescale_8(),
        64 => w.cs0().prescale_64(),
        256 => w.cs0().prescale_256(),
        1024 => w.cs0().prescale_1024(),
        _ => panic!(),
    });
    tc0.timsk0().write(|w| w.ocie0a().set_bit());

    // Reset the global millisecond counter
    interrupt::free(|cs| {
        MICROS_COUNTER.borrow(cs).set(0);
    });
}

#[avr_device::interrupt(atmega328p)]
fn TIMER0_COMPA() {
    interrupt::free(|cs| {
        let counter_cell = MICROS_COUNTER.borrow(cs);
        let counter = counter_cell.get();
        counter_cell.set(counter + MICROS_INCREMENT as u64);
    })
}

pub fn micros() -> u64 {
    interrupt::free(|cs| MICROS_COUNTER.borrow(cs).get()) / 2
}
