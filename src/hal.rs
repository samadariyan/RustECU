/// Hardware abstraction layer for STM32H7.
///
/// This module exposes the peripheral handles and the `init_hardware` function
/// that is called from `main.rs`. The HAL uses the `stm32h7xx-hal` crate under
/// the hood.

#![allow(clippy::module_inception)]

use stm32h7xx_hal as hal;
use hal::{pac, prelude::*, rcc::Config};

/// Error type produced by the HAL initialization.
#[derive(Debug, thiserror::Error)]
pub enum HalError {
    #[error("Clock configuration failed")]
    Clock,
    #[error("Peripheral init failed")]
    Peripherals,
}

/// Holds handles to the peripherals we care about.
pub struct Handles {
    pub pac: pac::Peripherals,
    pub gpioa: hal::gpio::gpioa::Parts,
    // other peripherals …
    // Add additional peripherals here, e.g. `gpioa`, `timer1`, etc.
    // pub gpioa: hal::gpio::gpioa::Parts,
}

impl Handles {
    /// Return a new instance of `Handles`.
    ///
    /// This function should be called once during boot and then passed around
    /// to the rest of the system.
    pub fn new() -> Result<Self, HalError> {
        // Acquire the device peripherals.
        let pac = pac::Peripherals::take().ok_or(HalError::Peripherals)?;
        let rcc = pac.RCC.constrain();
        let clocks = rcc
            .cfgr
            .use_hse(8.mhz())
            .sysclk(400.mhz())
            .freeze();
        let gpioa = pac.GPIOA.split();


        // Configure the clocks.
        pac.RCC.configure_clocks(
            Config::default()
                .use_hse(8.mhz()) // external oscillator
                .sysclk(400.mhz()), // set SYSCLK to 400 MHz
        )
        .map_err(|_| HalError::Clock)?;

        // Example: split GPIOA.
        // let gpioa = pac.GPIOA.split();

        // Ok(Handles { pac })
        Ok(Self { pac, gpioa })
    }
}

/// Public entry‑point for the HAL.
///
/// This function is called from `main.rs` and performs all low‑level
/// initialisation before returning the peripheral handles.
///
/// # Errors
///
/// If any peripheral or clock configuration fails, an error is returned.
pub fn init_hardware() -> Result<Handles, HalError> {
    Handles::new()
}