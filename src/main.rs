#![no_main]
#![no_std]

use cortex_m_rt::entry;
use panic_halt as _; // Panic handler that halts the core

use stm32h7_ecu::{ecu_service, init_hardware, Error};

use cortex_m_rt::exception;

#[exception]
fn SysTick() {
    // Timer tick – could wake the ECU service
}

/// Entry point for the ECU.
///
/// The `#[entry]` attribute is provided by `cortex-m-rt`. The function
/// should never return.
#[entry]
fn main() -> ! {
    // Initialise the HAL and acquire peripheral handles.
    let handles = init_hardware().map_err(handle_error).unwrap();

    // Initialise services.
    let mut ecu = ecu_service::EcuService::new();

    // Main loop.
    loop {
        // Run one step of the ECU service.
        ecu.run().map_err(handle_error).ok();

        // Typically, you would put the core to sleep or enter a low‑power
        // mode until the next interrupt.
    }
}

/// Handle errors at the top level.
///
/// In a production ECU you would probably log them or trigger a fault state.
fn handle_error(err: Error) -> ! {
    // Example: log the error, then halt.
    cortex_m::asm::bkpt();
    panic!("ECU error: {:?}", err);
}

#[cfg(feature = "debug")]
fn init_logging() {
    defmt::info!("Booting ECU");
}