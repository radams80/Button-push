#![no_std]
#![no_main]

use esp_backtrace as _;
use esp_hal::{
    gpio::{Input, InputConfig, Level, Output, OutputConfig, Pull},
    main,
};
use esp_println::println;

esp_bootloader_esp_idf::esp_app_desc!();

#[main]
fn main() -> ! {
let peripherals = esp_hal::init(esp_hal::Config::default());

let mut led = Output::new(peripherals.GPIO7, Level::High, OutputConfig::default());
let button = Input::new(
    peripherals.GPIO9,
    InputConfig::default().with_pull(Pull::Up),
);

    println!("Hello world!");

    loop {
        if button.is_low() {
            led.set_high();
        } else {
            led.set_low();
        }
    }
}
