#![no_std]
#![no_main]

use panic_halt as _;

use cortex_m_rt::entry;
use stm32f1xx_hal::{
    pac,
    prelude::*,
    timer::Timer,
};

#[entry]
fn main() -> ! {
    // Get access to the device specific peripherals
    let dp = pac::Peripherals::take().unwrap();
    let cp = cortex_m::Peripherals::take().unwrap();

    // Get access to the RCC (Reset and Clock Control)
    let rcc = dp.RCC.constrain();

    // Get access to the flash memory
    let mut flash = dp.FLASH.constrain();

    // Configure the system clock to 72 MHz
    let clocks = rcc
        .cfgr
        .sysclk(72.MHz())
        .freeze(&mut flash.acr);

    // Get access to GPIOC
    let mut gpioc = dp.GPIOC.split();

    // Configure PC13 as push-pull output (built-in LED on most STM32F103 boards)
    let mut led = gpioc.pc13.into_push_pull_output(&mut gpioc.crh);

    // Create a delay timer
    let mut timer = Timer::syst(cp.SYST, &clocks).counter_hz();
    timer.start(5.Hz()).unwrap(); // 5Hz = 200ms period

    // Main loop - blink LED every 200ms
    loop {
        // Toggle LED
        led.toggle();
        
        // Wait for 200ms
        nb::block!(timer.wait()).unwrap();
    }
}
