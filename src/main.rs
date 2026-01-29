#![no_main]
#![no_std]

use ariel_os::debug::log::info;

use ariel_os::{
    gpio::{Level, Output},
    hal::i2c::controller::Config,
    i2c::controller::{Kilohertz, highest_freq_in},
    time::{Delay, Timer},
};

use ariel_os::{
    net,
    reexports::embassy_net::{Ipv4Address, tcp::TcpSocket},
};

use core::fmt::Write as _;
use core::str::FromStr as _;
use embedded_io_async::Write as _;
use heapless::String;

use embedded_sht3x::{DEFAULT_I2C_ADDRESS, Sht3x};

#[cfg(context = "nrf5284dk")]
mod board {
    use ariel_os::hal::{define_peripherals, peripherals};

    pub type SensorI2c = ariel_os::hal::i2c::controller::TWISPI0;

    define_peripherals!(Peripherals {
        led0: P0_13,
        i2c_sda: P0_26,
        i2c_scl: P0_27,
    });
}

#[cfg(context = "rpi-pico")]
mod board {
    use ariel_os::hal::{define_peripherals, peripherals};

    pub type SensorI2c = ariel_os::hal::i2c::controller::I2C0;

    define_peripherals!(Peripherals {
        led0: PIN_25,
        i2c_sda: PIN_12,
        i2c_scl: PIN_13,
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

        let mut s: String<64> = String::new();
        write!(s, "temp: {temp:.1} °C, rel. hum.: {hum:.1} %\n").unwrap();

        info!("{}", s.as_str());

        if let Err(e) = report(s.as_str()).await {
            info!("reporting failed: {}", e);
        }

        Timer::after_millis(1000).await;
    }
}

async fn report(s: &str) -> Result<(), &'static str> {
    let host_addr = Ipv4Address::from_str("192.168.1.131").unwrap();
    let stack = net::network_stack().await.unwrap();
    let mut rx_buffer = [0; 256];
    let mut tx_buffer = [0; 256];
    stack.wait_config_up().await;
    let mut socket = TcpSocket::new(stack, &mut rx_buffer, &mut tx_buffer);
    socket
        .connect((host_addr, 4242))
        .await
        .map_err(|_| "connect")?;
    socket
        .write_all(s.as_bytes())
        .await
        .map_err(|_| "write_all")?;
    socket.flush().await.map_err(|_| "flush")?;
    Ok(())
}
