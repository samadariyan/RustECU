#![no_main]
#![no_std]

use cortex_m_rt::entry;
use panic_halt as _;

use stm32h7_ecu::{init_hardware, Error};

#[entry]
fn diagnostics() -> ! {
    let _handles = init_hardware().map_err(handle_error).unwrap();

    // Run diagnostic routines here, e.g. self‑test, CAN loopback, etc.
    loop {
        cortex_m::asm::nop();
    }
}

fn handle_error(err: Error) -> ! {
    cortex_m::asm::bkpt();
    panic!("Diagnostics error: {:?}", err);
} 