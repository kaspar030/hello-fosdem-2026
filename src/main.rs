#![no_main]
#![no_std]

use ariel_os::debug::log::info;

use ariel_os::{
    gpio::{Level, Output},
    hal::i2c::controller::Config,
    i2c::controller::{Kilohertz, highest_freq_in},
    time::{Delay, Timer},
};

use embedded_sht3x::{DEFAULT_I2C_ADDRESS, Sht3x};

mod board {
    use ariel_os::hal::{define_peripherals, peripherals};

    pub type SensorI2c = ariel_os::hal::i2c::controller::TWISPI0;

    ariel_os::hal::define_peripherals!(Peripherals {
        led0: P0_13,
        i2c_sda: P0_26,
        i2c_scl: P0_27,
    });
}

#[ariel_os::task(autostart, peripherals)]
async fn main(peripherals: board::Peripherals) {
    // initialize led pin as putput
    let mut led0 = Output::new(peripherals.led0, Level::Low);

    // set up i2c bus
    let mut i2c_config = Config::default();
    i2c_config.frequency = const { highest_freq_in(Kilohertz::kHz(100)..=Kilohertz::kHz(400)) };

    let i2c_bus = board::SensorI2c::new(peripherals.i2c_sda, peripherals.i2c_scl, i2c_config);

    // set up sht3x driver
    let mut sensor = Sht3x::new(i2c_bus, DEFAULT_I2C_ADDRESS, Delay);

    loop {
        led0.toggle();

        // Perform a temperature and humidity measurement
        let measurement = sensor.single_measurement().await.unwrap();
        let temp = measurement.temperature.celcius();
        let hum = measurement.relative_humidity;

        info!("temp: {} °C, rel. hum.: {} %\n", temp, hum);

        Timer::after_millis(1000).await;
    }
}
