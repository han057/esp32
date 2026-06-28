#![no_std]
#![no_main]
#![deny(
    clippy::mem_forget,
    reason = "mem::forget is generally not safe to do with esp_hal types, especially those \
    holding buffers for the duration of a data transfer."
)]
#![deny(clippy::large_stack_frames)]

use defmt::export::display;
use defmt::info;
use embassy_executor::Spawner;
use embassy_time::{Duration, Timer};

use esp_hal::clock::CpuClock;
use esp_hal::timer::timg::TimerGroup;

use defmt_rtt as _;

//I2C
use esp_hal::i2c::master::Config as I2cConfig;
use esp_hal::i2c::master::I2c;
use esp_hal::time::Rate;

//OLED
use ssd1306::{I2CDisplayInterface, Ssd1306Async, prelude::*};

// Embedded Graphics
use embedded_graphics::{
    mono_font::{MonoTextStyleBuilder, ascii::FONT_6X10},
    pixelcolor::BinaryColor,
    prelude::Point,
    prelude::*,
    text::{Baseline, Text},
};

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    loop {}
}

// This creates a default app-descriptor required by the esp-idf bootloader.
// For more information see: <https://docs.espressif.com/projects/esp-idf/en/stable/esp32/api-reference/system/app_image_format.html#application-description>
esp_bootloader_esp_idf::esp_app_desc!();

/*#[allow(
    clippy::large_stack_frames,
    reason = "it's not unusual to allocate larger buffers etc. in main"
)]*/
#[esp_rtos::main]
async fn main(spawner: Spawner) -> ! {
    let config = esp_hal::Config::default().with_cpu_clock(CpuClock::max());
    let peripherals = esp_hal::init(esp_hal::Config::default());

    let timg0 = TimerGroup::new(peripherals.TIMG0);
    esp_rtos::start(timg0.timer0);

    info!("Embassy initialized!");

    let _ = spawner;

    let i2c_bus = I2c::new(
        peripherals.I2C0,
        I2cConfig::default().with_frequency(Rate::from_khz(400)),
    )
    .unwrap()
    .with_scl(peripherals.GPIO18)
    .with_sda(peripherals.GPIO23)
    .into_async();

    let interface = I2CDisplayInterface::new(i2c_bus);
    let mut display = Ssd1306Async::new(interface, DisplaySize128x64, DisplayRotation::Rotate0)
        .into_buffered_graphics_mode();
    display.init().await.unwrap();

    let text_style = MonoTextStyleBuilder::new()
        .font(&FONT_6X10)
        .text_color(BinaryColor::On)
        .build();

    let speed: i32 = 5;
    let x: i32 = 32;
    let mut y: i32 = speed;

    loop {
        display.clear(BinaryColor::Off).unwrap();
        Text::with_baseline("Hello, Rust!", Point::new(x, y), text_style, Baseline::Top)
            .draw(&mut display)
            .unwrap();
        display.flush().await.unwrap();
        Timer::after(Duration::from_millis(100)).await;

        if y < 64 {
            y += speed;
        } else {
            y = speed;
        }
    }
}

/*fn main() -> ! {
    // generator version: 1.2.0
    esp_println::logger::init_logger_from_env();
    let config = esp_hal::Config::default().with_cpu_clock(CpuClock::max());
    let peripherals = esp_hal::init(config);

    let mut led = Output::new(peripherals.GPIO12, Level::Low, OutputConfig::default());
    let led_button = Input::new(peripherals.GPIO14, InputConfig::default().with_pull(Pull::Up));

    let mut buzzer = Output::new(peripherals.GPIO27, Level::Low, OutputConfig::default());
    let buzzer_button = Input::new(peripherals.GPIO26, InputConfig::default().with_pull(Pull::Up));

    info!("Sistema iniciado - LED en GPIO33, Botón en GPIO25");

    let mut led_on = false;
    let mut led_button_was_released = true;

    let mut buzzer_on = false;
    let mut buzzer_button_was_released = true;

    loop {
        let led_button_pressed = led_button.is_low();
        let buzzer_button_pressed = buzzer_button.is_low();

        // Detect falling edge: button was released, now pressed
        if led_button_pressed && led_button_was_released {
            led_on = !led_on;
            if led_on {
                led.set_high();
                info!("LED encendido");
            } else {
                led.set_low();
                info!("LED apagado");
            }
            // Debounce
            delay_millis(200);
        }

        if buzzer_button_pressed && buzzer_button_was_released {
            buzzer_on = !buzzer_on;
            if buzzer_on {
                info!("Buzzer encendido");
                buzzer.set_high();
            } else {
                info!("Buzzer apagado");
                buzzer.set_low();
            }
        }

        buzzer_button_was_released = !buzzer_button_pressed;
        led_button_was_released = !led_button_pressed;
    }
}*/
