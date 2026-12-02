//! Devices module: a key that lists the devices the application manages (mice,
//! headphones), each with its battery as a badge. Pressing a device does
//! nothing unless it has something to offer: a mouse that vibrates opens the
//! list of its haptic waveforms, played when pressed; the headphones open
//! their settings (noise cancelling and ambient sound, equalizer presets).
//! The ambient sound also stays on a dial (turn: ambient level, press: next
//! mode) and in the radial menu (one petal action per mode).
//!
//! The headphones are reached through a [`HeadsetControl`] and the mice
//! through a [`MouseDirectory`]: the manager's hubs, or simulations. The
//! module asks and the headphones confirm: what is shown is what they said,
//! but a request is remembered until they answer so that a dial turned fast
//! adds up. Headphones serve one settings client at a time: the module opens
//! the link when the person presses them, or on an ambient request when nobody
//! opened it yet; closed on purpose or cut, it stays closed until the person
//! asks again (pressing the headphones, or the Headphones page). Until the link
//! is open the petal shows nothing and a change shows ⚠.

mod backend;
mod battery;
mod icons;
mod mice;
mod pages;
mod simulated;

use std::sync::Arc;

use async_trait::async_trait;
use hubergamof_module_api::{
    Command, DialFunctionDescriptor, DialFunctionId, DialHint, HapticEventDescriptor,
    HapticWaveform, ImageData, ItemId, KeyContent, Module, ModuleCapabilities, ModuleContext,
    ModuleDescriptor, ModuleError, ModuleEvent, ModuleFactory, ModuleLifetime, PageContent, PageId,
    RadialActionDescriptor, RadialGlyph, RadialItem, RadialItemState,
};
use serde_json::Value;

pub use backend::{
    Ambient, Battery, Equalizer, Headset, HeadsetControl, HeadsetFault, Link, MAX_LEVEL, Mode,
    NoHeadset, Preset,
};
pub use battery::{
    FONT_SIZE as BATTERY_FONT_SIZE, badge as battery_badge, text_room as battery_text_room,
};
pub use mice::{Mouse, MouseDirectory, MouseFault, NoMice, SimulatedMice};
pub use simulated::SimulatedHeadset;

use crate::background::forward_states;

/// Kind of the devices module.
pub const DEVICES_KIND: &str = "devices";

/// Dial function: turning changes the ambient level, pressing the mode.
pub const AMBIENT_FUNCTION: &str = "ambient";

const MODULE_LABEL: &str = "Périphériques";
const ROTATE_HINT: &str = "Niveau ambiant";
const PRESS_HINT: &str = "Mode suivant";

/// Radial actions of the module (`on_radial_action`).
const RADIAL_NEXT_MODE: &str = "next-mode";
const RADIAL_NOISE_CANCELLING: &str = "noise-cancelling";
const RADIAL_AMBIENT: &str = "ambient";
const RADIAL_OFF: &str = "off";

/// Haptic event raised when the mode is changed from the radial menu.
const HAPTIC_MODE_CHANGED: &str = "mode-changed";

/// What a mode is called.
fn mode_label(mode: Mode) -> &'static str {
    match mode {
        Mode::NoiseCancelling => "Réduction de bruit",
        Mode::Ambient => "Son ambiant",
        Mode::WindReduction => "Réduction du vent",
        Mode::Off => "Normal",
    }
}

/// The mode after `mode`: noise cancelling, ambient, off. The wind reduction
/// is not part of the round (the Headphones page sets it); headphones found in
/// it go to off.
fn next_mode(mode: Mode) -> Mode {
    match mode {
        Mode::NoiseCancelling => Mode::Ambient,
        Mode::Ambient | Mode::WindReduction => Mode::Off,
        Mode::Off => Mode::NoiseCancelling,
    }
}

/// What became of a request for an ambient sound.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Outcome {
    /// Asked of the headphones.
    Asked,
    /// Already the way it was asked: nothing to do.
    Unchanged,
    /// Could not be asked.
    Failed,
}

impl Outcome {
    /// What the surface that triggered the request shows.
    fn commands(self) -> Vec<Command> {
        match self {
            Self::Asked | Self::Unchanged => Vec::new(),
            Self::Failed => Command::alert(),
        }
    }

    /// The same for a petal action: the mouse confirms what the hand did, when
    /// it did something.
    fn petal_commands(self) -> Vec<Command> {
        match self {
            Self::Asked => vec![Command::haptic(HAPTIC_MODE_CHANGED)],
            Self::Unchanged | Self::Failed => self.commands(),
        }
    }
}

/// Creates [`Devices`] instances, all following the same devices.
#[derive(Debug, Clone)]
pub struct DevicesFactory {
    control: Arc<dyn HeadsetControl>,
    mice: Arc<dyn MouseDirectory>,
}

impl DevicesFactory {
    /// Factory following the headphones of `control` and the `mice`.
    #[must_use]
    pub fn new(control: Arc<dyn HeadsetControl>, mice: Arc<dyn MouseDirectory>) -> Self {
        Self { control, mice }
    }
}

fn descriptor() -> ModuleDescriptor {
    ModuleDescriptor {
        kind: DEVICES_KIND.into(),
        name: MODULE_LABEL.into(),
        description: "Liste les souris et le casque gérés par l'application, avec leur \
                      batterie : une souris à retour haptique permet d'essayer ses \
                      vibrations, le casque ouvre ses réglages (réduction de bruit, son \
                      ambiant, égaliseur). La molette règle le niveau ambiant."
            .into(),
        capabilities: ModuleCapabilities {
            key: true,
            ..Default::default()
        },
        dial_functions: vec![DialFunctionDescriptor {
            id: AMBIENT_FUNCTION.into(),
            name: "Son ambiant".into(),
            description: "Tourner règle le niveau ambiant, appuyer passe au mode suivant.".into(),
        }],
        settings: Vec::new(),
    }
}

impl ModuleFactory for DevicesFactory {
    /// One instance for the whole application.
    fn lifetime(&self) -> ModuleLifetime {
        ModuleLifetime::Application
    }

    fn descriptor(&self) -> ModuleDescriptor {
        descriptor()
    }

    fn haptic_events(&self) -> Vec<HapticEventDescriptor> {
        vec![HapticEventDescriptor::new(
            HAPTIC_MODE_CHANGED,
            "Mode du casque changé",
            "Le son ambiant du casque est changé depuis le menu circulaire.",
            HapticWaveform::SharpStateChange,
        )]
    }

    fn radial_actions(&self) -> Vec<RadialActionDescriptor> {
        vec![
            RadialActionDescriptor::new(
                RADIAL_NEXT_MODE,
                "Casque : mode suivant",
                "Passe de la réduction de bruit au son ambiant, puis au mode normal.",
            ),
            RadialActionDescriptor::new(
                RADIAL_NOISE_CANCELLING,
                "Casque : réduction de bruit",
                "Active la réduction de bruit.",
            ),
            RadialActionDescriptor::new(
                RADIAL_AMBIENT,
                "Casque : son ambiant",
                "Laisse passer le son extérieur.",
            ),
            RadialActionDescriptor::new(
                RADIAL_OFF,
                "Casque : mode normal",
                "Coupe la réduction de bruit et le son ambiant.",
            ),
        ]
    }

    fn icon(&self) -> Option<ImageData> {
        Some(icons::DEVICES.clone())
    }

    fn create(&self, ctx: ModuleContext, settings: &Value) -> Result<Box<dyn Module>, ModuleError> {
        descriptor().validate_settings(settings)?;
        let states = self.control.watch();
        let headset = states.borrow().clone();
        ctx.tasks().spawn(forward_states(
            states,
            ctx.events().clone(),
            DeviceEvent::Headset,
        ));
        let mice = self.mice.watch();
        let known = mice.borrow().clone();
        ctx.tasks().spawn(forward_states(
            mice,
            ctx.events().clone(),
            DeviceEvent::Mice,
        ));
        Ok(Box::new(Devices {
            control: Arc::clone(&self.control),
            directory: Arc::clone(&self.mice),
            headset,
            mice: known,
            asked: None,
        }))
    }
}

/// What the devices told the instance.
#[derive(Debug)]
enum DeviceEvent {
    Headset(Option<Headset>),
    Mice(Vec<Mouse>),
}

/// One instance: what the devices said, and what was asked of the headphones
/// since.
pub struct Devices {
    control: Arc<dyn HeadsetControl>,
    directory: Arc<dyn MouseDirectory>,
    headset: Option<Headset>,
    mice: Vec<Mouse>,
    /// The last ambient sound asked for, until the headphones say something:
    /// the next change starts from it, not from a state they did not reach yet.
    asked: Option<Ambient>,
}

impl Devices {
    /// The ambient sound to start a change from: known only while the link is
    /// open, since otherwise what the headphones last said may be out of date.
    fn ambient(&self) -> Option<Ambient> {
        let headset = self
            .headset
            .as_ref()
            .filter(|headset| headset.link == Link::Connected)?;
        self.asked.or(headset.ambient)
    }

    /// Asks for `change` of the ambient sound known. Failed when there is none
    /// to start from (the link is not open, and is opened if nobody did) or
    /// the headphones cannot be set.
    fn request(&mut self, change: impl FnOnce(Ambient) -> Ambient) -> Outcome {
        let Some(ambient) = self.ambient() else {
            self.control.open();
            return Outcome::Failed;
        };
        let changed = change(ambient);
        if changed == ambient {
            return Outcome::Unchanged;
        }
        match self.control.set_ambient(changed) {
            Ok(()) => {
                self.asked = Some(changed);
                Outcome::Asked
            }
            Err(HeadsetFault::NotLinked) => {
                self.control.open();
                Outcome::Failed
            }
            Err(HeadsetFault::Refused) => Outcome::Failed,
        }
    }

    fn set_mode(&mut self, mode: Mode) -> Outcome {
        self.request(|ambient| Ambient { mode, ..ambient })
    }

    fn cycle_mode(&mut self) -> Outcome {
        self.request(|ambient| Ambient {
            mode: next_mode(ambient.mode),
            ..ambient
        })
    }

    /// Opens the link of the headphones the person pressed, whatever stopped
    /// it before: asking for them is an explicit act.
    fn connect_headset(&self) {
        match self.headset.as_ref().map(|headset| headset.link) {
            Some(Link::Idle) => self.control.open(),
            Some(Link::Released | Link::Cut) => self.control.resume(),
            Some(Link::Connecting | Link::Connected) | None => {}
        }
    }

    /// Asks for an equalizer preset: failed when the link is not open.
    fn request_preset(&mut self, preset: Preset) -> Outcome {
        let current = self
            .headset
            .as_ref()
            .filter(|headset| headset.link == Link::Connected)
            .map(|headset| headset.equalizer);
        match current {
            None => {
                self.control.open();
                return Outcome::Failed;
            }
            Some(Some(Equalizer::Preset(now))) if now == preset => return Outcome::Unchanged,
            Some(_) => {}
        }
        match self.control.set_equalizer(preset) {
            Ok(()) => Outcome::Asked,
            Err(HeadsetFault::NotLinked) => {
                self.control.open();
                Outcome::Failed
            }
            Err(HeadsetFault::Refused) => Outcome::Failed,
        }
    }

    /// Turns the voice mode of the ambient sound on or off.
    fn toggle_voice(&mut self) -> Outcome {
        self.request(|ambient| Ambient {
            focus_on_voice: !ambient.focus_on_voice,
            ..ambient
        })
    }

    /// Moves the ambient level by `ticks`, within the levels the headphones
    /// take; `mode` is what the sound becomes.
    fn move_level(&mut self, ticks: i32) -> Outcome {
        if ticks == 0 {
            return Outcome::Unchanged;
        }
        self.request(|ambient| {
            let level = i32::from(ambient.level)
                .saturating_add(ticks)
                .clamp(0, i32::from(MAX_LEVEL));
            Ambient {
                // Turning is about the outside sound: it makes it heard.
                mode: Mode::Ambient,
                level: u8::try_from(level).unwrap_or(MAX_LEVEL),
                ..ambient
            }
        })
    }
}

#[async_trait]
impl Module for Devices {
    fn key(&self) -> KeyContent {
        KeyContent::with_icon(&icons::DEVICES, MODULE_LABEL)
    }

    async fn on_key_press(&mut self) -> Vec<Command> {
        vec![Command::OpenPage(pages::DEVICES.into())]
    }

    fn page_ids(&self) -> Vec<PageId> {
        self.page_ids_now()
    }

    fn page(&self, page: &PageId) -> Option<PageContent> {
        self.page_content(page)
    }

    async fn on_item_press(&mut self, page: &PageId, item: &ItemId) -> Vec<Command> {
        self.press_item(page, item)
    }

    async fn on_context_rotate(
        &mut self,
        page: &PageId,
        ticks: i32,
        _visible: &[ItemId],
    ) -> Vec<Command> {
        if page.0 != pages::ANC || !self.in_ambient_mode() {
            return Vec::new();
        }
        self.move_level(ticks).commands()
    }

    async fn on_context_press(&mut self, page: &PageId) -> Vec<Command> {
        if page.0 != pages::ANC || !self.in_ambient_mode() {
            return Vec::new();
        }
        self.toggle_voice().commands()
    }

    async fn on_radial_action(&mut self, action: &str) -> Vec<Command> {
        match action {
            RADIAL_NEXT_MODE => self.cycle_mode(),
            RADIAL_NOISE_CANCELLING => self.set_mode(Mode::NoiseCancelling),
            RADIAL_AMBIENT => self.set_mode(Mode::Ambient),
            RADIAL_OFF => self.set_mode(Mode::Off),
            _ => return Vec::new(),
        }
        .petal_commands()
    }

    fn radial_items(&self) -> Vec<RadialItem> {
        let Some(current) = self.ambient().map(|ambient| ambient.mode) else {
            return Vec::new();
        };
        let items = [
            (
                Mode::NoiseCancelling,
                RADIAL_NOISE_CANCELLING,
                RadialGlyph::Headphones,
                RadialItemState::Normal,
            ),
            (
                Mode::Ambient,
                RADIAL_AMBIENT,
                RadialGlyph::Ear,
                RadialItemState::Normal,
            ),
            (
                Mode::Off,
                RADIAL_OFF,
                RadialGlyph::Headphones,
                RadialItemState::Off,
            ),
        ];
        items
            .into_iter()
            .filter(|(mode, ..)| *mode != current)
            .map(|(mode, id, glyph, state)| {
                RadialItem::new(id, mode_label(mode), glyph).with_state(state)
            })
            .collect()
    }

    fn radial_status(&self) -> Option<String> {
        let ambient = self.ambient()?;
        Some(match ambient.mode {
            Mode::Ambient => format!("{} {}", mode_label(ambient.mode), ambient.level),
            mode => mode_label(mode).to_owned(),
        })
    }

    async fn on_dial_rotate(&mut self, function: &DialFunctionId, ticks: i32) -> Vec<Command> {
        if function.0 != AMBIENT_FUNCTION {
            return Vec::new();
        }
        self.move_level(ticks).commands()
    }

    async fn on_dial_press(&mut self, function: &DialFunctionId) -> Vec<Command> {
        if function.0 != AMBIENT_FUNCTION {
            return Vec::new();
        }
        self.cycle_mode().commands()
    }

    fn dial_hint(&self, function: &DialFunctionId) -> DialHint {
        if function.0 != AMBIENT_FUNCTION {
            return DialHint::none();
        }
        DialHint::none().rotating(ROTATE_HINT).pressing(PRESS_HINT)
    }

    async fn on_event(&mut self, event: ModuleEvent) -> Vec<Command> {
        match event.downcast::<DeviceEvent>() {
            Ok(event) => {
                match *event {
                    DeviceEvent::Headset(headset) => {
                        self.headset = headset;
                        self.asked = None;
                    }
                    DeviceEvent::Mice(mice) => self.mice = mice,
                }
                Vec::new()
            }
            Err(_) => Vec::new(),
        }
    }

    fn update_settings(&mut self, settings: &Value) -> Result<(), ModuleError> {
        descriptor().validate_settings(settings)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests;
