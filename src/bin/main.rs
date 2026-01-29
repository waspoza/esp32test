#![no_std]
#![no_main]

use defmt::info;
// use display_interface::{DataFormat, WriteOnlyDataCommand};
// use display_interface_parallel_gpio::{Generic8BitBus, PGPIO8BitInterface};
// use display_interface_spi::SpiInterface;
// use embedded_graphics::{
//     pixelcolor::Rgb565,
//     prelude::*,
//     primitives::{Circle, PrimitiveStyle},
// };
// use esp_hal::gpio::{Level, Output, OutputConfig}; // Added OutputConfig
use esp_hal::main;
// use esp_hal::spi::{SpiMode, master::Spi};
use esp_hal::usb_serial_jtag::UsbSerialJtag;
use panic_rtt_target as _;

esp_bootloader_esp_idf::esp_app_desc!();

#[main]
fn main() -> ! {
    rtt_target::rtt_init_defmt!();

    let config = esp_hal::Config::default();
    let peripherals = esp_hal::init(config);
    // let delay = esp_hal::delay::Delay::new();
    // let cfg = OutputConfig::default();

    // // Hardware Reset
    // let mut rst_pin = Output::new(peripherals.GPIO5, Level::Low, cfg);
    // rst_pin.set_low();
    // delay.delay_millis(100);
    // rst_pin.set_high();
    // delay.delay_millis(200);

    // // 1. Setup the SPI peripheral for QSPI pins
    // // Note: We use the pins defined in your Waveshare link
    // let sck = peripherals.GPIO47;
    // let d0 = peripherals.GPIO18;
    // let d1 = peripherals.GPIO7;
    // let d2 = peripherals.GPIO48;
    // let d3 = peripherals.GPIO5;
    // let cs = peripherals.GPIO6;

    // Create the SPI driver in Half-Duplex/QSPI mode
    // For now, let's try standard SPI to see if it responds,
    // as many QSPI displays accept standard SPI for initialization.
    // let spi = Spi::new(peripherals.SPI2, config)
    //     .with_sck(sck)
    //     .with_mosi(d0) // D0 acts as MOSI in standard mode
    //     .with_cs(cs);

    // let di = SpiInterface::new(spi, dc); // You still need a DC pin, usually GPIO 13 on these boards

    // // 2. Create the display with the ST7789 base
    // let mut display = Builder::new(mipidsi::models::ST7789, di)
    //     .display_size(240, 320)
    //     .init(&mut delay)
    //     .unwrap();

    // // The ST7789 model might not turn the display ON for an RM67162
    // // We'll trust the hardware init for now.

    // display
    //     .set_orientation(mipidsi::options::Orientation::default().rotate(Rotation::Deg90))
    //     .unwrap();

    // // Fill the whole screen with Blue
    // display.clear(Rgb565::BLUE).unwrap();
    // delay.delay_millis(1000);

    // 1. Rename: USB_SERIAL_JTAG -> USB_DEVICE
    // 2. Argument: Only 1 argument needed
    let mut usb_serial = UsbSerialJtag::new(peripherals.USB_DEVICE);

    info!("USB Serial Listener Started!");

    loop {
        // In 1.0.0, we can use the simple read_byte() which
        // returns a Result containing the byte if available.
        if let Ok(byte) = usb_serial.read_byte() {
            info!("Received byte: {:x}", byte);
        }

        // Small yield to prevent the loop from hogging the CPU entirely
        // (though in bare-metal this is less critical than in an OS)
    }
}
/*
AMOLED parameters:
Display Panel	AMOLED | Display Size	1.91 inch
Resolution	240×536 |	Display Colors	16.7M
Brightness	350 cd/㎡ |	Contrast Ratio	100000:1
Communication Interface	QSPI |	Driver IC	RM67162

Display Control:
AMOLED pin | ESP32-S3 pin | Description
QSPI_SCK | GPIO47 | QSPI clock pin
QSPL_CS | GPIO6 | QSPI chip selection
QSPI_D0 | GPIO18 | QSPI D0 data
QSPI_D1 | GPIO7 | QSPI D1 data
QSPI_D2 | GPIO48 | QSPI D2 data
QSPI_D3 | GPIO5 | QSPI D3 data

*/
