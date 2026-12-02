//! What the devices module needs of the headphones: their ambient sound,
//! battery and equalizer, and whether the link to them is open, whoever keeps
//! them (the manager's hub, a simulation).

use std::fmt::Debug;

use tokio::sync::watch;

/// Highest ambient level the headphones take.
pub const MAX_LEVEL: u8 = 20;

/// What noise cancelling and ambient sound do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// Outside noise cancelled.
    NoiseCancelling,
    /// Outside sound let through.
    Ambient,
    /// Outside sound let through, wind reduced (set on the Headphones page).
    WindReduction,
    /// Neither.
    Off,
}

/// The ambient sound setting.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ambient {
    /// What to do.
    pub mode: Mode,
    /// How much outside sound, from 0 to [`MAX_LEVEL`].
    pub level: u8,
    /// Whether voices are let through.
    pub focus_on_voice: bool,
}

/// How the settings channel of the headphones is linked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Link {
    /// Not opened yet: nobody asked for it.
    Idle,
    /// Opening.
    Connecting,
    /// Open: the headphones can be set.
    Connected,
    /// Closed on purpose.
    Released,
    /// Closed by the headphones or by another application.
    Cut,
}

/// The equalizer presets a person can choose.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Preset {
    /// No equalizer.
    Off,
    /// Bright.
    Bright,
    /// Excited.
    Excited,
    /// Mellow.
    Mellow,
    /// Relaxed.
    Relaxed,
    /// Vocal.
    Vocal,
    /// Treble boost.
    TrebleBoost,
    /// Bass boost.
    BassBoost,
    /// Speech.
    Speech,
    /// First preset of the person.
    Custom1,
    /// Second preset of the person.
    Custom2,
}

impl Preset {
    /// Every preset, in the order the pages list them.
    pub const ALL: [Self; 11] = [
        Self::Off,
        Self::Bright,
        Self::Excited,
        Self::Mellow,
        Self::Relaxed,
        Self::Vocal,
        Self::TrebleBoost,
        Self::BassBoost,
        Self::Speech,
        Self::Custom1,
        Self::Custom2,
    ];
}

/// What the equalizer is set to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Equalizer {
    /// One of the presets.
    Preset(Preset),
    /// The bands set by hand, or a preset this version does not know: none
    /// of the presets is the current one.
    Other,
}

/// How full the battery of a device is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Battery {
    /// Charge, from 0 to 100.
    pub percent: u8,
    /// Plugged in and charging.
    pub charging: bool,
}

/// What is known of the headphones the module follows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Headset {
    /// The link to their settings channel.
    pub link: Link,
    /// Their ambient sound, once read.
    pub ambient: Option<Ambient>,
    /// Their battery, once read.
    pub battery: Option<Battery>,
    /// Their equalizer, once read.
    pub equalizer: Option<Equalizer>,
}

/// Why the headphones were not set.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum HeadsetFault {
    /// No headphones connected, or their link is not open.
    #[error("the headphones are not linked")]
    NotLinked,
    /// The request was not taken (too many waiting, value refused).
    #[error("the headphones did not take the request")]
    Refused,
}

/// The headphones, as the module sees them.
pub trait HeadsetControl: Send + Sync + Debug {
    /// What is known of the headphones, as it changes; `None` while none is
    /// connected.
    fn watch(&self) -> watch::Receiver<Option<Headset>>;

    /// Asks for an ambient sound; the headphones confirm it through
    /// [`HeadsetControl::watch`].
    ///
    /// # Errors
    /// [`HeadsetFault`] when the request cannot be made.
    fn set_ambient(&self, ambient: Ambient) -> Result<(), HeadsetFault>;

    /// Asks for an equalizer preset; the headphones confirm it through
    /// [`HeadsetControl::watch`].
    ///
    /// # Errors
    /// [`HeadsetFault`] when the request cannot be made.
    fn set_equalizer(&self, preset: Preset) -> Result<(), HeadsetFault>;

    /// Opens the link if nobody opened it yet; a link closed on purpose or
    /// cut is left alone (the person resumes it on the Headphones page).
    fn open(&self);

    /// Opens the link again after it was closed on purpose or cut: the
    /// person asked for the headphones.
    fn resume(&self);
}

/// Nothing to talk to: `--no-headsets`, or a system without them.
#[derive(Debug)]
pub struct NoHeadset(watch::Sender<Option<Headset>>);

impl Default for NoHeadset {
    fn default() -> Self {
        Self(watch::channel(None).0)
    }
}

impl HeadsetControl for NoHeadset {
    fn watch(&self) -> watch::Receiver<Option<Headset>> {
        self.0.subscribe()
    }

    fn set_ambient(&self, _ambient: Ambient) -> Result<(), HeadsetFault> {
        Err(HeadsetFault::NotLinked)
    }

    fn set_equalizer(&self, _preset: Preset) -> Result<(), HeadsetFault> {
        Err(HeadsetFault::NotLinked)
    }

    fn open(&self) {}

    fn resume(&self) {}
}
