//! Simulated headphones for the tests and the services of `--demo`.

use std::sync::{Mutex, PoisonError};

use tokio::sync::watch;

use super::backend::{
    Ambient, Battery, Equalizer, Headset, HeadsetControl, HeadsetFault, Link, Mode, Preset,
};

/// Headphones that confirm every request at once.
#[derive(Debug)]
pub struct SimulatedHeadset {
    state: watch::Sender<Option<Headset>>,
    requests: Mutex<Vec<Ambient>>,
    presets: Mutex<Vec<Preset>>,
    opened: Mutex<u32>,
    resumed: Mutex<u32>,
}

impl SimulatedHeadset {
    /// Connected headphones with noise cancelling on.
    #[must_use]
    pub fn demo() -> Self {
        Self::with(Some(Headset {
            link: Link::Connected,
            ambient: Some(Ambient {
                mode: Mode::NoiseCancelling,
                level: 10,
                focus_on_voice: false,
            }),
            battery: Some(Battery {
                percent: 64,
                charging: false,
            }),
            equalizer: Some(Equalizer::Preset(Preset::Off)),
        }))
    }

    /// Headphones in `state`, or none.
    #[must_use]
    pub fn with(state: impl Into<Option<Headset>>) -> Self {
        Self {
            state: watch::channel(state.into()).0,
            requests: Mutex::default(),
            presets: Mutex::default(),
            opened: Mutex::default(),
            resumed: Mutex::default(),
        }
    }

    /// Replaces what the headphones say, as a change they made themselves.
    pub fn say(&self, state: impl Into<Option<Headset>>) {
        self.state.send_replace(state.into());
    }

    /// The ambient sounds asked for, in order.
    #[must_use]
    pub fn requests(&self) -> Vec<Ambient> {
        self.requests
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    /// The equalizer presets asked for, in order.
    #[must_use]
    pub fn presets(&self) -> Vec<Preset> {
        self.presets
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    /// How many times the link was asked to open again.
    #[must_use]
    pub fn resumed(&self) -> u32 {
        *self.resumed.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// How many times the link was asked to open.
    #[must_use]
    pub fn opened(&self) -> u32 {
        *self.opened.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl HeadsetControl for SimulatedHeadset {
    fn watch(&self) -> watch::Receiver<Option<Headset>> {
        self.state.subscribe()
    }

    fn set_ambient(&self, ambient: Ambient) -> Result<(), HeadsetFault> {
        let linked = self
            .state
            .borrow()
            .as_ref()
            .is_some_and(|headset| headset.link == Link::Connected);
        if !linked {
            return Err(HeadsetFault::NotLinked);
        }
        self.requests
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(ambient);
        self.state.send_modify(|state| {
            if let Some(headset) = state {
                headset.ambient = Some(ambient);
            }
        });
        Ok(())
    }

    fn set_equalizer(&self, preset: Preset) -> Result<(), HeadsetFault> {
        let linked = self
            .state
            .borrow()
            .as_ref()
            .is_some_and(|headset| headset.link == Link::Connected);
        if !linked {
            return Err(HeadsetFault::NotLinked);
        }
        self.presets
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(preset);
        self.state.send_modify(|state| {
            if let Some(headset) = state {
                headset.equalizer = Some(Equalizer::Preset(preset));
            }
        });
        Ok(())
    }

    fn resume(&self) {
        *self.resumed.lock().unwrap_or_else(PoisonError::into_inner) += 1;
    }

    fn open(&self) {
        *self.opened.lock().unwrap_or_else(PoisonError::into_inner) += 1;
    }
}
