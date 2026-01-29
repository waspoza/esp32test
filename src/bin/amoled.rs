#![no_std]
#![no_main]
#![feature(asm_experimental_arch)]
// extern crate alloc;

// use core::range::Range;

// use core::time::Duration;

// use alloc::string::String;
// use core::fmt::Write;
// use core::mem::MaybeUninit;
use defmt::info;
use embedded_graphics::mono_font::MonoTextStyleBuilder;
use embedded_graphics::mono_font::ascii::FONT_10X20;
use embedded_graphics::pixelcolor::Rgb565;
use embedded_graphics::prelude::*;
use embedded_graphics::primitives::{Circle, PrimitiveStyleBuilder};
use embedded_graphics::text::{Alignment, Text};
// use esp_backtrace as _;
// use esp_hal::adc::{ADC, ADC2, AdcConfig, Attenuation};
use embedded_hal::delay::DelayNs;
use esp_hal::rtc_cntl::Rtc;
// use esp_hal::rtc_cntl::sleep::TimerWakeupSource;
// use esp_hal::dma::DmaPriority;
// use esp_hal::gdma::Gdma;
// use esp_hal::gpio::NoPin;
// use esp_hal::prelude::_fugit_RateExtU32;
use esp_hal::spi::{Mode, master::Config, master::Spi};
// use esp_hal::spi::master::prelude::*;
use esp_hal::gpio::{Level, Output, OutputConfig};
use esp_hal::time::Rate;
use esp_hal::timer::timg::TimerGroup;
// use esp_hal::xtensa_lx;
// use esp_hal::timer::systimer::SystemTimer;
use esp_hal::{delay::Delay, main};
// use esp_println::println;
// use fugit::rate::ExtU32;
// use core::time::Duration;
// use esp_hal::peripherals::{LPWR, Peripherals};
// use esp_hal::rtc_cntl::{Rtc, sleep::TimerWakeupSource};
// use esp_hal::time::{Duration, Instant};
use esp32test::rm67162::Orientation;
use panic_rtt_target as _;

// #[global_allocator]
// static ALLOCATOR: esp_alloc::EspHeap = esp_alloc::EspHeap::empty();

// fn init_heap() {
//     const HEAP_SIZE: usize = 32 * 1024;
//     static mut HEAP: MaybeUninit<[u8; HEAP_SIZE]> = MaybeUninit::uninit();

//     unsafe {
//         ALLOCATOR.init(HEAP.as_mut_ptr() as *mut u8, HEAP_SIZE);
//     }
// }
esp_bootloader_esp_idf::esp_app_desc!();

#[main]
fn main() -> ! {
    rtt_target::rtt_init_defmt!();
    // init_heap();
    // let peripherals = Peripherals::take();
    let config = esp_hal::Config::default();
    let peripherals = esp_hal::init(config);
    // let system = peripherals.SYSTEM.split();
    // let clocks = ClockControl::boot_defaults(system.clock_control).freeze();

    // Disable the RTC and TIMG watchdog timers
    let mut rtc = Rtc::new(peripherals.LPWR);
    let timer_group0 = TimerGroup::new(peripherals.TIMG0);
    let mut wdt0 = timer_group0.wdt;
    let timer_group1 = TimerGroup::new(peripherals.TIMG1);
    let mut wdt1 = timer_group1.wdt;
    rtc.rwdt.disable();
    wdt0.disable();
    wdt1.disable();
    info!("Hello board!");

    let mut delay = Delay::new();

    info!("GPIO init OK");

    info!("init display");

    let sclk = peripherals.GPIO47;
    let cs = peripherals.GPIO6;
    let rst = peripherals.GPIO17;

    let d0 = peripherals.GPIO18;
    let d1 = peripherals.GPIO7;
    let d2 = peripherals.GPIO48;
    let d3 = peripherals.GPIO5;

    let mut cs = Output::new(cs, Level::Low, OutputConfig::default());
    cs.set_high();
    let mut rst = Output::new(rst, Level::Low, OutputConfig::default());

    let dma_channel = peripherals.DMA_CH0;

    let spi = Spi::new(
        peripherals.SPI2,
        Config::default()
            .with_frequency(Rate::from_mhz(75))
            .with_mode(Mode::_0),
    )
    .expect("Spi::new failed.")
    .with_sck(sclk)
    .with_sio0(d0) // MOSI
    .with_sio1(d1) // MISO
    .with_sio2(d2)
    .with_sio3(d3)
    .with_dma(dma_channel);

    let mut display = esp32test::rm67162::dma::RM67162Dma::new(spi, cs);
    display.reset(&mut rst, &mut delay).unwrap();
    display.init(&mut delay).unwrap();
    display
        .set_orientation(Orientation::LandscapeFlipped)
        .unwrap();

    display.clear(Rgb565::BLACK).unwrap();
    info!("screen init ok");

    // Create ADC instances
    // let analog = peripherals.SENS.split();
    // let mut adc_config = AdcConfig::new();
    // let mut vbat_pin =
    //     adc_config.enable_pin(io.pins.gpio12.into_analog(), Attenuation::Attenuation11dB);
    // let mut adc1 = ADC::<ADC2>::adc(analog.adc2, adc_config).unwrap();

    info!("ADC init OK");

    // let character_style = MonoTextStyle::new(&FONT_10X20, Rgb565::RED);
    // Text::with_alignment(
    //     "Hello,\nRust World!",
    //     Point::new(300, 40),
    //     character_style,
    //     Alignment::Center,
    // )
    // .draw(&mut display)
    // .unwrap();

    let msgs = ["oooooooooooooo", "..............", "oooooooooooooo", "OOOOOOOOOOOOOO"];
    let mut ix = 0;
    // let wakeup = TimerWakeupSource::new(Duration::from_secs(1));
    loop {
        // fps testing
        // let mut s = String::new();

        // let raw_val: u16 = nb::block!(adc1.read(&mut vbat_pin)).unwrap();
        // let vbat = (raw_val as f32 / 4095.0) * 3.3 * (100.0 + 100.0) / 100.0;
        // core::write!(&mut s, "Vbat: {:.2}V\nRaw: {}", vbat, raw_val).unwrap();

        /*
            let elapsed = now_ms() - started;
            core::write!(
                &mut s,
                "Frames: {}\nFPS: {:.1}",
                cnt,
                if elapsed > 0 {
                    cnt as f32 / (elapsed as f32 / 1000.0)
                } else {
                    0.0
                }
            )
            .unwrap();
        */
        // display.clear(Rgb565::BLACK).unwrap();
        Text::with_alignment(
            msgs[ix],
            Point::new(100, 40),
            MonoTextStyleBuilder::new()
                .background_color(Rgb565::BLACK)
                .text_color(Rgb565::CSS_BISQUE)
                .font(&FONT_10X20)
                .build(),
            Alignment::Center,
        )
        .draw(&mut display)
        .unwrap();
        // screen resolution: 536x240
        // 536/9 = 59
        let green_led = PrimitiveStyleBuilder::new()
            .stroke_color(Rgb565::CSS_GREEN_YELLOW)
            .stroke_width(10)
            .fill_color(Rgb565::GREEN)
            .build();
        let red_led = PrimitiveStyleBuilder::new()
            .stroke_color(Rgb565::CSS_ORANGE_RED)
            .stroke_width(10)
            .fill_color(Rgb565::RED)
            .build();
        let disabled_led = PrimitiveStyleBuilder::new()
            .stroke_color(Rgb565::new(2, 3, 1))
            .stroke_width(10)
            .fill_color(Rgb565::new(2, 5, 2))
            .build();
        for i in 0..9 {
            let style = match i {
                1 | 6 => disabled_led,
                _ => green_led,
            };
            Circle::new(Point::new((59 * i) + 5, 60), 45)
                .into_styled(style)
                .draw(&mut display)
                .unwrap();
        }
        for i in 0..9 {
            let style = match i {
                1 | 6 => disabled_led,
                _ => red_led,
            };
            Circle::new(Point::new((59 * i) + 5, 130), 45)
                .into_styled(style)
                .draw(&mut display)
                .unwrap();
        }
        ix = (ix + 1) % msgs.len();
        info!("{}", msgs[ix]);
        delay.delay_ms(250u32);
        // let delay_start = Instant::now();
        // // This is still technically a loop, but much "quieter" for the hardware
        // while delay_start.elapsed() < Duration::from_millis(500) {
        //     unsafe { core::arch::asm!("waiti 0") };
        // }

        // rtc.sleep_light(&[&wakeup]);
    }
}

// fn now_ms() -> u64 {
//     SystemTimer::now() * 1_000 / SystemTimer::TICKS_PER_SECOND
// }
