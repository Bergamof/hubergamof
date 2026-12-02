//! The pages of the devices module: the devices, the haptic waveforms of a
//! mouse, the settings of the headphones (noise cancelling, equalizer).

use hubergamof_module_api::{
    Command, ContextDial, HapticWaveform, ItemId, KeyContent, PageContent, PageId, PageItem,
};

use super::{
    Battery, Devices, Equalizer, Headset, MODULE_LABEL, Mode, Mouse, Outcome, Preset, icons,
    mode_label,
};

/// The list of the devices.
pub(super) const DEVICES: &str = "devices";
/// The settings of the headphones.
pub(super) const HEADSET: &str = "headset";
/// Noise cancelling and ambient sound.
pub(super) const ANC: &str = "anc";
/// The equalizer presets.
pub(super) const EQUALIZER: &str = "equalizer";
/// Prefix of the page of a mouse's waveforms: followed by its serial.
const HAPTICS_PREFIX: &str = "haptics:";

/// Prefixes of the items that stand for something with an index or a name.
const MOUSE_PREFIX: &str = "mouse:";
const WAVE_PREFIX: &str = "wave:";
const PRESET_PREFIX: &str = "preset:";

const HEADSET_ITEM: &str = "headset";
const ANC_ITEM: &str = "anc";
const EQUALIZER_ITEM: &str = "equalizer";
const NOTHING_ITEM: &str = "nothing";
const VOICE_ITEM: &str = "voice";

const HEADSET_LABEL: &str = "Casque";
const ANC_LABEL: &str = "Réduction de bruit";
const EQUALIZER_LABEL: &str = "Égaliseur";
const VOICE_LABEL: &str = "Voix";
const NOTHING_LABEL: &str = "Aucun périphérique";
const AMBIENT_ROTATE_HINT: &str = "Niveau ambiant";
const VOICE_PRESS_HINT: &str = "Mode Voix";

fn haptics_page(serial: &str) -> PageId {
    PageId(format!("{HAPTICS_PREFIX}{serial}"))
}

/// What a battery says on top of a key: its charge, with a `+` while it
/// charges.
fn battery_caption(battery: Battery) -> String {
    let plus = if battery.charging { "+" } else { "" };
    format!("{plus}{}%", battery.percent)
}

fn with_battery(key: KeyContent, battery: Option<Battery>) -> KeyContent {
    match battery {
        Some(battery) => key.with_caption(battery_caption(battery)),
        None => key,
    }
}

fn mode_icon(mode: Mode) -> &'static hubergamof_module_api::ImageData {
    match mode {
        Mode::NoiseCancelling => &icons::ANC,
        Mode::Ambient | Mode::WindReduction => &icons::EAR,
        Mode::Off => &icons::HEADPHONES,
    }
}

fn mode_item_id(mode: Mode) -> &'static str {
    match mode {
        Mode::NoiseCancelling => "mode:noise-cancelling",
        Mode::Ambient => "mode:ambient",
        Mode::WindReduction => "mode:wind-reduction",
        Mode::Off => "mode:off",
    }
}

fn mode_of(item: &str) -> Option<Mode> {
    [Mode::NoiseCancelling, Mode::Ambient, Mode::Off]
        .into_iter()
        .find(|mode| mode_item_id(*mode) == item)
}

fn preset_label(preset: Preset) -> &'static str {
    match preset {
        Preset::Off => "Désactivé",
        Preset::Bright => "Brillant",
        Preset::Excited => "Dynamique",
        Preset::Mellow => "Doux",
        Preset::Relaxed => "Détendu",
        Preset::Vocal => "Voix",
        Preset::TrebleBoost => "Aigus",
        Preset::BassBoost => "Basses",
        Preset::Speech => "Parole",
        Preset::Custom1 => "Perso 1",
        Preset::Custom2 => "Perso 2",
    }
}

fn waveform_label(waveform: HapticWaveform) -> &'static str {
    match waveform {
        HapticWaveform::SharpStateChange => "Tic net",
        HapticWaveform::DampStateChange => "Tic doux",
        HapticWaveform::SharpCollision => "Choc net",
        HapticWaveform::DampCollision => "Choc sourd",
        HapticWaveform::SubtleCollision => "Choc léger",
        HapticWaveform::WhisperCollision => "Murmure",
        HapticWaveform::HappyAlert => "Joyeux",
        HapticWaveform::AngryAlert => "Alerte",
        HapticWaveform::Completed => "Terminé",
        HapticWaveform::Square => "Carré",
        HapticWaveform::Wave => "Onde",
        HapticWaveform::Firework => "Feu d'artifice",
        HapticWaveform::Mad => "Insistant",
        HapticWaveform::Knock => "Toc toc",
        HapticWaveform::Jingle => "Clochette",
        HapticWaveform::Ringing => "Sonnerie",
        _ => "Vibration",
    }
}

/// The name the contract gives a waveform: stable, unlike its place in
/// [`HapticWaveform::ALL`].
fn wave_name(waveform: HapticWaveform) -> String {
    serde_json::to_value(waveform)
        .ok()
        .and_then(|name| name.as_str().map(str::to_owned))
        .unwrap_or_default()
}

fn wave_of(item: &str) -> Option<HapticWaveform> {
    let name = item.strip_prefix(WAVE_PREFIX)?;
    HapticWaveform::ALL
        .into_iter()
        .find(|waveform| wave_name(*waveform) == name)
}

fn preset_name(preset: Preset) -> &'static str {
    match preset {
        Preset::Off => "off",
        Preset::Bright => "bright",
        Preset::Excited => "excited",
        Preset::Mellow => "mellow",
        Preset::Relaxed => "relaxed",
        Preset::Vocal => "vocal",
        Preset::TrebleBoost => "treble-boost",
        Preset::BassBoost => "bass-boost",
        Preset::Speech => "speech",
        Preset::Custom1 => "custom-1",
        Preset::Custom2 => "custom-2",
    }
}

fn preset_of(item: &str) -> Option<Preset> {
    let name = item.strip_prefix(PRESET_PREFIX)?;
    Preset::ALL
        .into_iter()
        .find(|preset| preset_name(*preset) == name)
}

impl Devices {
    fn headset_ready(&self) -> Option<&Headset> {
        self.headset.as_ref()
    }

    /// The mouse `serial`, when it is connected and vibrates.
    fn vibrating_mouse(&self, serial: &str) -> Option<&Mouse> {
        self.mice
            .iter()
            .find(|mouse| mouse.serial == serial && mouse.haptics)
    }

    /// Whether the ambient sound is let through (the level means something).
    pub(super) fn in_ambient_mode(&self) -> bool {
        self.ambient()
            .is_some_and(|ambient| ambient.mode == Mode::Ambient)
    }

    pub(super) fn page_ids_now(&self) -> Vec<PageId> {
        let mut ids: Vec<PageId> = [DEVICES, HEADSET, ANC, EQUALIZER]
            .into_iter()
            .map(PageId::from)
            .collect();
        ids.extend(
            self.mice
                .iter()
                .filter(|mouse| mouse.haptics)
                .map(|mouse| haptics_page(&mouse.serial)),
        );
        ids
    }

    pub(super) fn page_content(&self, page: &PageId) -> Option<PageContent> {
        match page.0.as_str() {
            DEVICES => Some(self.devices_page()),
            HEADSET => self.headset_ready().map(|_| headset_page()),
            ANC => self.headset_ready().map(|_| self.anc_page()),
            EQUALIZER => self.headset_ready().map(equalizer_page),
            other => {
                let serial = other.strip_prefix(HAPTICS_PREFIX)?;
                self.vibrating_mouse(serial).map(haptic_page)
            }
        }
    }

    fn devices_page(&self) -> PageContent {
        let mut items: Vec<PageItem> = self
            .mice
            .iter()
            .map(|mouse| {
                let key = KeyContent::with_icon(&icons::MOUSE, mouse.name.clone());
                PageItem::new(
                    ItemId(format!("{MOUSE_PREFIX}{}", mouse.serial)),
                    with_battery(key, mouse.battery),
                )
            })
            .collect();
        if let Some(headset) = &self.headset {
            let key = KeyContent::with_icon(&icons::HEADPHONES, HEADSET_LABEL);
            items.push(PageItem::new(
                HEADSET_ITEM.into(),
                with_battery(key, headset.battery),
            ));
        }
        if items.is_empty() {
            items.push(PageItem::new(
                NOTHING_ITEM.into(),
                KeyContent::with_label(NOTHING_LABEL),
            ));
        }
        PageContent::new(MODULE_LABEL, items)
    }

    fn anc_page(&self) -> PageContent {
        let ambient = self.ambient();
        // The wind reduction is set on the Headphones page of the interface,
        // not chosen here (decision of 2026-11-25).
        let modes = [Mode::Off, Mode::NoiseCancelling, Mode::Ambient];
        let mut items: Vec<PageItem> = modes
            .into_iter()
            .map(|mode| {
                let key = KeyContent::with_icon(mode_icon(mode), mode_label(mode))
                    .checked(ambient.is_some_and(|ambient| ambient.mode == mode));
                PageItem::new(mode_item_id(mode).into(), key)
            })
            .collect();
        let Some(ambient) = ambient.filter(|ambient| ambient.mode == Mode::Ambient) else {
            return PageContent::new(ANC_LABEL, items);
        };
        let level = KeyContent::with_icon(&icons::EAR, VOICE_LABEL)
            .with_caption(ambient.level.to_string())
            .checked(ambient.focus_on_voice)
            .focused(true);
        items.push(PageItem::new(VOICE_ITEM.into(), level));
        PageContent::new(ANC_LABEL, items).with_context_dial(
            ContextDial::none()
                .rotating(AMBIENT_ROTATE_HINT)
                .pressing(VOICE_PRESS_HINT),
        )
    }

    pub(super) fn press_item(&mut self, page: &PageId, item: &ItemId) -> Vec<Command> {
        let item = item.0.as_str();
        match page.0.as_str() {
            DEVICES => self.press_device(item),
            HEADSET => match item {
                ANC_ITEM => vec![Command::OpenPage(ANC.into())],
                EQUALIZER_ITEM => vec![Command::OpenPage(EQUALIZER.into())],
                _ => Vec::new(),
            },
            ANC => self.press_anc(item),
            EQUALIZER => match preset_of(item) {
                Some(preset) => self.request_preset(preset).commands(),
                None => Vec::new(),
            },
            other => match other.strip_prefix(HAPTICS_PREFIX) {
                Some(serial) => self.play_wave(serial, item),
                None => Vec::new(),
            },
        }
    }

    /// A device of the list: nothing by default, a page for what has one.
    fn press_device(&self, item: &str) -> Vec<Command> {
        if item == HEADSET_ITEM {
            if self.headset.is_none() {
                return Vec::new();
            }
            self.connect_headset();
            return vec![Command::OpenPage(HEADSET.into())];
        }
        let Some(serial) = item.strip_prefix(MOUSE_PREFIX) else {
            return Vec::new();
        };
        match self.vibrating_mouse(serial) {
            Some(mouse) => vec![Command::OpenPage(haptics_page(&mouse.serial))],
            None => Vec::new(),
        }
    }

    fn press_anc(&mut self, item: &str) -> Vec<Command> {
        if item == VOICE_ITEM {
            return self.toggle_voice().commands();
        }
        match mode_of(item) {
            Some(mode) => self.set_mode(mode).commands(),
            None => Vec::new(),
        }
    }

    fn play_wave(&self, serial: &str, item: &str) -> Vec<Command> {
        let Some(waveform) = wave_of(item) else {
            return Vec::new();
        };
        match self.directory.play(serial, waveform) {
            Ok(()) => Vec::new(),
            // Only the alert matters: the mouse left or cannot vibrate.
            Err(_) => Outcome::Failed.commands(),
        }
    }
}

fn headset_page() -> PageContent {
    let anc = KeyContent::with_icon(&icons::ANC, ANC_LABEL);
    let equalizer = KeyContent::with_icon(&icons::EQUALIZER, EQUALIZER_LABEL);
    PageContent::new(
        HEADSET_LABEL,
        vec![
            PageItem::new(ANC_ITEM.into(), anc),
            PageItem::new(EQUALIZER_ITEM.into(), equalizer),
        ],
    )
}

fn equalizer_page(headset: &Headset) -> PageContent {
    let items = Preset::ALL
        .into_iter()
        .map(|preset| {
            let key = KeyContent::with_icon(&icons::EQUALIZER, preset_label(preset))
                .checked(headset.equalizer == Some(Equalizer::Preset(preset)));
            PageItem::new(
                ItemId(format!("{PRESET_PREFIX}{}", preset_name(preset))),
                key,
            )
        })
        .collect();
    PageContent::new(EQUALIZER_LABEL, items)
}

fn haptic_page(mouse: &Mouse) -> PageContent {
    let items = HapticWaveform::ALL
        .into_iter()
        .map(|waveform| {
            let key = KeyContent::with_icon(&icons::wave(waveform), waveform_label(waveform));
            PageItem::new(ItemId(format!("{WAVE_PREFIX}{}", wave_name(waveform))), key)
        })
        .collect();
    PageContent::new(mouse.name.clone(), items)
}
