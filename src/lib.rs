/// Top‑level crate for the STM32H7 ECU.
///
/// All public APIs are re‑exported from here so that users only need to depend
/// on `stm32h7_ecu` instead of all internal modules.

#![no_std]
#![deny(clippy::all)]
#![deny(missing_docs)]

pub mod hal;
pub mod drivers;
pub mod services;
pub mod utils;

pub use hal::init_hardware;
pub use services::ecu_service;

/// Error type for the ECU crate.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// HAL‑specific errors.
    #[error("HAL error: {0}")]
    Hal(#[from] hal::HalError),

    /// Driver‑specific errors.
    #[error("Driver error: {0}")]
    Driver(#[from] drivers::DriverError),

    /// Service‑specific errors.
    #[error("Service error: {0}")]
    Service(#[from] services::ServiceError),

    /// Generic error.
    #[error("Unknown error")]
    Unknown,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_service_initialisation() {
        let svc = ecu_service::EcuService::new();
        // Ensure the service starts in a known state.
        assert!(svc.run().is_ok());
    }

    #[test]
    fn test_hal_init() {
        // Since `init_hardware` consumes the peripherals, we can't call it
        // twice in the same test run. This is just a placeholder for real
        // hardware‑in‑the‑loop tests.
        let res = init_hardware();
        assert!(res.is_ok());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mockall::{mock, predicate::*};

    mock! {
        pub CanMock {}
        impl embedded_hal::can::Can for CanMock {
            fn transmit(&mut self, _msg: &mut [u8]) -> Result<(), ()> { Ok(()) }
            fn receive(&mut self) -> Result<&[u8], ()> { Ok(&[]) }
        }
    }

    #[test]
    fn test_service_send() {
        let mut can = CanMock::new();
        can.expect_transmit()
            .returning(|_| Ok(()));
        let mut svc = EcuService::new();
        svc.can = can;
        assert!(svc.run().is_ok());
    }
}