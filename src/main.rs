#![no_main]
#![no_std]

use ariel_os::debug::log::info;

use ariel_os::{
    gpio::{Level, Output},
    time::Timer,
};

mod board {
    use ariel_os::hal::{define_peripherals, peripherals};

    define_peripherals!(Peripherals { led0: P0_13 });
}

#[ariel_os::task(autostart, peripherals)]
async fn main(peripherals: board::Peripherals) {
    let mut led0 = Output::new(peripherals.led0, Level::Low);

    loop {
        Timer::after_millis(1000).await;
        led0.toggle();
    }
}
