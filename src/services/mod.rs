/// High‑level services.
///
/// A service is a long‑running component that orchestrates drivers and
/// performs business logic (e.g. diagnostic request handling, ECU state
/// machine, etc.).

use crate::drivers::DriverError;

pub struct EcuService {
    // Dependencies are injected from the outside.
}

impl EcuService {
    /// Create a new ECU service instance.
    pub fn new() -> Self {
        Self {}
    }

    /// Run one step of the service.
    pub fn run(&mut self) -> Result<(), ServiceError> {
        // Example: read CAN, process diagnostics, update outputs.
        Ok(())
    }
}

/// Error type for services.
#[derive(Debug, thiserror::Error)]
pub enum ServiceError {
    #[error("Driver error: {0}")]
    Driver(#[from] DriverError),

    #[error("Unexpected state")]
    UnexpectedState,
}

/*
pub enum State {
    Idle,
    SendingResponse,
    WaitingForAck,
}

pub struct EcuService {
    state: State,
    can: drivers::can::CanDriver,
    // …
}
*/