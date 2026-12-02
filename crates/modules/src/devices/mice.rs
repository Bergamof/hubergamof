//! What the devices module needs of the mice: which are connected, how full
//! their batteries are, and a way to make one vibrate, whoever keeps them (the
//! manager's hub, a simulation).

use std::fmt::Debug;
use std::sync::{Mutex, PoisonError};

use hubergamof_module_api::HapticWaveform;
use tokio::sync::watch;

use super::backend::Battery;

/// A connected mouse.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mouse {
    /// Identifies the mouse.
    pub serial: String,
    /// Name shown on its key.
    pub name: String,
    /// Its battery, once it said it.
    pub battery: Option<Battery>,
    /// Whether it can vibrate.
    pub haptics: bool,
}

/// Why a mouse did not vibrate.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum MouseFault {
    /// The mouse is gone or cannot vibrate.
    #[error("the mouse cannot vibrate")]
    Unavailable,
}

/// The mice, as the module sees them.
pub trait MouseDirectory: Send + Sync + Debug {
    /// The mice connected, as they change.
    fn watch(&self) -> watch::Receiver<Vec<Mouse>>;

    /// Makes the mouse `serial` play `waveform`, for the person to feel it.
    ///
    /// # Errors
    /// [`MouseFault`] when the mouse is not connected or cannot vibrate.
    fn play(&self, serial: &str, waveform: HapticWaveform) -> Result<(), MouseFault>;
}

/// Nothing to talk to: `--no-mice`, or a system without them.
#[derive(Debug)]
pub struct NoMice(watch::Sender<Vec<Mouse>>);

impl Default for NoMice {
    fn default() -> Self {
        Self(watch::channel(Vec::new()).0)
    }
}

impl MouseDirectory for NoMice {
    fn watch(&self) -> watch::Receiver<Vec<Mouse>> {
        self.0.subscribe()
    }

    fn play(&self, _serial: &str, _waveform: HapticWaveform) -> Result<(), MouseFault> {
        Err(MouseFault::Unavailable)
    }
}

/// Mice that vibrate at once, for the tests and the services of `--demo`.
#[derive(Debug)]
pub struct SimulatedMice {
    mice: watch::Sender<Vec<Mouse>>,
    played: Mutex<Vec<(String, HapticWaveform)>>,
}

impl SimulatedMice {
    /// A mouse that vibrates and one that does not.
    #[must_use]
    pub fn demo() -> Self {
        Self::with(vec![
            Mouse {
                serial: "demo-master".into(),
                name: "MX Master 4".into(),
                battery: Some(Battery {
                    percent: 72,
                    charging: false,
                }),
                haptics: true,
            },
            Mouse {
                serial: "demo-anywhere".into(),
                name: "MX Anywhere 3S".into(),
                battery: Some(Battery {
                    percent: 15,
                    charging: true,
                }),
                haptics: false,
            },
        ])
    }

    /// These mice.
    #[must_use]
    pub fn with(mice: Vec<Mouse>) -> Self {
        Self {
            mice: watch::channel(mice).0,
            played: Mutex::default(),
        }
    }

    /// Replaces the mice connected, as a change they made themselves.
    pub fn say(&self, mice: Vec<Mouse>) {
        self.mice.send_replace(mice);
    }

    /// What was played, in order.
    #[must_use]
    pub fn played(&self) -> Vec<(String, HapticWaveform)> {
        self.played
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }
}

impl MouseDirectory for SimulatedMice {
    fn watch(&self) -> watch::Receiver<Vec<Mouse>> {
        self.mice.subscribe()
    }

    fn play(&self, serial: &str, waveform: HapticWaveform) -> Result<(), MouseFault> {
        let vibrates = self
            .mice
            .borrow()
            .iter()
            .any(|mouse| mouse.serial == serial && mouse.haptics);
        if !vibrates {
            return Err(MouseFault::Unavailable);
        }
        self.played
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push((serial.to_owned(), waveform));
        Ok(())
    }
}
