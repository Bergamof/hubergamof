//! Key icons of the devices module (SVG, drawn by the host), among them the
//! wave each haptic waveform sends.

use std::collections::HashMap;
use std::fmt::Write as _;
use std::sync::LazyLock;

use hubergamof_module_api::{HapticWaveform, ImageData};

use super::Preset;
use crate::icons::{asset, svg};

/// The module: a headphones and a mouse, connected.
pub(super) static DEVICES: LazyLock<ImageData> = LazyLock::new(|| svg(asset!("devices")));
/// Headphones.
pub(super) static HEADPHONES: LazyLock<ImageData> =
    LazyLock::new(|| svg(asset!("devices-headphones")));
/// A mouse.
pub(super) static MOUSE: LazyLock<ImageData> = LazyLock::new(|| svg(asset!("devices-mouse")));
/// Noise cancelling, the page of the headphones.
pub(super) static ANC: LazyLock<ImageData> = LazyLock::new(|| svg(asset!("devices-anc")));
/// The headphones without noise cancelling or ambient sound.
pub(super) static MODE_OFF: LazyLock<ImageData> = LazyLock::new(|| svg(asset!("devices-mode-off")));
/// The noise cancelling mode.
pub(super) static MODE_ANC: LazyLock<ImageData> = LazyLock::new(|| svg(asset!("devices-mode-anc")));
/// The ambient sound mode.
pub(super) static MODE_AMBIENT: LazyLock<ImageData> =
    LazyLock::new(|| svg(asset!("devices-mode-ambient")));
/// The voice mode of the ambient sound.
pub(super) static VOICE: LazyLock<ImageData> = LazyLock::new(|| svg(asset!("devices-voice")));
/// Equalizer, the page of the presets.
pub(super) static EQUALIZER: LazyLock<ImageData> =
    LazyLock::new(|| svg(asset!("devices-equalizer")));

/// The curve of an equalizer preset.
pub(super) fn preset(preset: Preset) -> ImageData {
    let source = match preset {
        Preset::Off => asset!("devices-eq-off"),
        Preset::Bright => asset!("devices-eq-bright"),
        Preset::Excited => asset!("devices-eq-excited"),
        Preset::Mellow => asset!("devices-eq-mellow"),
        Preset::Relaxed => asset!("devices-eq-relaxed"),
        Preset::Vocal => asset!("devices-eq-vocal"),
        Preset::TrebleBoost => asset!("devices-eq-treble-boost"),
        Preset::BassBoost => asset!("devices-eq-bass-boost"),
        Preset::Speech => asset!("devices-eq-speech"),
        Preset::Custom1 => asset!("devices-eq-custom-1"),
        Preset::Custom2 => asset!("devices-eq-custom-2"),
    };
    svg(source)
}

/// Height of the bars of a wave, from 1 (a whisper) to [`PEAK`] (full), left
/// to right. The shapes describe the feel of each waveform; the pattern the
/// mouse plays is its own, and they have not been measured.
fn profile(waveform: HapticWaveform) -> &'static [u8] {
    const PEAK: u8 = 10;
    match waveform {
        HapticWaveform::SharpStateChange => &[2, PEAK, 3],
        HapticWaveform::DampStateChange => &[3, 7, 4, 2],
        HapticWaveform::SharpCollision => &[PEAK, 6, 2],
        HapticWaveform::DampCollision => &[7, 5, 3, 1],
        HapticWaveform::SubtleCollision => &[4, 3, 1],
        HapticWaveform::WhisperCollision => &[2, 1, 1],
        HapticWaveform::HappyAlert => &[3, 6, 4, 8, 5, PEAK],
        HapticWaveform::AngryAlert => &[PEAK, 2, PEAK, 2, PEAK],
        HapticWaveform::Completed => &[2, 3, 5, 7, PEAK],
        HapticWaveform::Square => &[8, 8, 1, 8, 8, 1, 8, 8],
        HapticWaveform::Wave => &[1, 3, 6, PEAK, 6, 3, 1],
        HapticWaveform::Firework => &[PEAK, 7, 1, 5, 1, 3, 1, 2],
        HapticWaveform::Mad => &[PEAK, 4, PEAK, 4, PEAK, 4, PEAK],
        HapticWaveform::Knock => &[PEAK, 1, PEAK],
        HapticWaveform::Jingle => &[6, 9, 5, 8, 4, 7, 3],
        HapticWaveform::Ringing => &[8, 8, 1, 1, 8, 8, 1, 1, 8, 8],
        _ => &[5, 5, 5],
    }
}

/// Width of the drawing and of the room each bar takes.
const SIZE: u32 = 128;
const BAR_WIDTH: u32 = 8;
const MAX_BAR_HEIGHT: u32 = 96;

/// The wave of `waveform`: vertical bars as high as the pattern is strong.
fn wave_icon(waveform: HapticWaveform) -> ImageData {
    let bars = profile(waveform);
    let count = u32::try_from(bars.len()).unwrap_or(1).max(1);
    let step = (SIZE - 2 * BAR_WIDTH) / count;
    let left = (SIZE - step * count) / 2 + step.saturating_sub(BAR_WIDTH) / 2;
    let mut source = String::from(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 128 128\"><defs>\
         <linearGradient id=\"g0\" x1=\"0\" y1=\"0\" x2=\"1\" y2=\"1\">\
         <stop offset=\"0\" stop-color=\"#67E8F9\"/><stop offset=\"1\" stop-color=\"#0EA5E9\"/>\
         </linearGradient></defs>",
    );
    for (index, strength) in bars.iter().enumerate() {
        let height = (MAX_BAR_HEIGHT * u32::from(*strength) / 10).max(BAR_WIDTH);
        let x = left + step * u32::try_from(index).unwrap_or(0);
        let y = (SIZE - height) / 2;
        // Writing to a String cannot fail.
        let _ = write!(
            source,
            "<rect x=\"{x}\" y=\"{y}\" width=\"{BAR_WIDTH}\" height=\"{height}\" rx=\"4\" \
             fill=\"url(#g0)\"/>"
        );
    }
    source.push_str("</svg>");
    svg(&source)
}

/// The wave of each haptic waveform, drawn once.
static WAVES: LazyLock<HashMap<HapticWaveform, ImageData>> = LazyLock::new(|| {
    HapticWaveform::ALL
        .into_iter()
        .map(|waveform| (waveform, wave_icon(waveform)))
        .collect()
});

/// The wave icon of `waveform`.
pub(super) fn wave(waveform: HapticWaveform) -> ImageData {
    WAVES
        .get(&waveform)
        .cloned()
        .unwrap_or_else(|| wave_icon(waveform))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::icons::is_complete_svg;

    #[test]
    fn every_preset_has_its_own_complete_curve() {
        let mut seen = Vec::new();
        for preset in Preset::ALL {
            let icon = super::preset(preset);
            let source = std::str::from_utf8(&icon.bytes).unwrap();
            assert!(is_complete_svg(source), "{preset:?}");
            assert!(!seen.contains(&icon), "{preset:?} looks like another");
            seen.push(icon);
        }
    }

    #[test]
    fn every_waveform_has_its_own_complete_wave() {
        let mut seen = Vec::new();
        for waveform in HapticWaveform::ALL {
            let icon = wave(waveform);
            let source = std::str::from_utf8(&icon.bytes).unwrap();
            assert!(is_complete_svg(source), "{waveform:?}");
            assert!(!seen.contains(&icon), "{waveform:?} looks like another");
            seen.push(icon);
        }
    }
}
