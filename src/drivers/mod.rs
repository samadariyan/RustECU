/// Driver layer.
///
/// Drivers wrap individual peripherals or external devices (e.g. CAN, LIN,
/// LIN‑ECU, memory, sensors). They provide a small, testable API that can be
/// used by higher‑level services.

/*
#![allow(clippy::module_inception)]

pub mod can;
pub mod lin;
pub mod memory;

/// Error type for drivers.
#[derive(Debug, thiserror::Error)]
pub enum DriverError {
    #[error("CAN error")]
    Can(#[from] can::CanError),
    #[error("LIN error")]
    Lin(#[from] lin::LinError),
    #[error("Memory error")]
    Memory(#[from] memory::MemoryError),
}
*/

// src/drivers/can.rs
use embedded_hal::can::Can;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum CanError {
    #[error("Tx buffer full")]
    TxFull,
    #[error("Rx buffer empty")]
    RxEmpty,
}

pub struct CanDriver {
    // actual HAL peripheral here
}

impl CanDriver {
    pub fn new(/* args */) -> Self { Self {} }

    pub fn send(&mut self, msg: &[u8]) -> Result<(), CanError> {
        // …
        Ok(())
    }
}