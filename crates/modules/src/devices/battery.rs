//! The battery of a device, drawn on its icon: a small pill in the top right
//! corner holding the charge as text, filled to the charge, and a bolt left of
//! it while the device charges.
//!
//! The text is the font of the key labels (`Noto Sans`, the font the host
//! embeds for SVG sources), white with a thin dark outline, written over a
//! pill that is dark whatever the theme: it keeps its contrast on the empty
//! part, on the colour of the gauge, on a light or a dark key, and it is one
//! colour from end to end wherever the gauge stops. The pill must hold the widest charge (`100%`): the manager
//! measures every charge with the real font (`tests/battery_badge.rs`), so
//! that nothing overflows.

use hubergamof_module_api::ImageData;

use super::Battery;

/// Everything is drawn on the 128 × 128 of the icons.
const SIZE: f32 = 128.0;
/// The pill: `[left, top, width, height]`, a nub on its right like a battery.
pub const PILL: [f32; 4] = [78.2, 4.4, 44.5, 22.25];
const PILL_RADIUS: f32 = 5.5;
const PILL_STROKE: f32 = 2.25;
const NUB_WIDTH: f32 = 3.4;
const NUB_HEIGHT: f32 = 8.9;
const NUB_GAP: f32 = 0.9;
/// Room between the border of the pill and its gauge.
const INSET: f32 = 3.4;
const GAUGE_RADIUS: f32 = 2.75;
/// The text of the charge.
const FONT_FAMILY: &str = "Noto Sans";
/// Size of the text of the charge, on the 128 × 128 of the icons.
pub const FONT_SIZE: f32 = 12.25;
const FONT_WEIGHT: u16 = 600;
/// Where the baseline sits under the middle of the digits, in font sizes.
const BASELINE_SHIFT: f32 = 0.36;
/// The bolt, left of the pill.
const BOLT_WIDTH: f32 = 8.75;
const BOLT_HEIGHT: f32 = 15.0;
const BOLT_GAP: f32 = 5.0;
/// Where the icon goes, under the pill: as large as the room left.
const ICON_SIZE: f32 = 86.3;
const ICON_LEFT: f32 = (SIZE - ICON_SIZE) / 2.0;
const ICON_TOP: f32 = 25.8;

/// Charges up to which the gauge is red, then amber; green above.
const LOW: u8 = 20;
const MEDIUM: u8 = 50;
const RED: &str = "#F87171";
const AMBER: &str = "#FBBF24";
const GREEN: &str = "#34D399";
const PILL_FILL: &str = "#12151A";
const PILL_BORDER: &str = "#E5E7EB";
const TEXT_FILL: &str = "#FFFFFF";
const TEXT_OUTLINE: &str = "#0B1410";
/// Width of the outline of the text, centred on the edge of the letters.
const TEXT_OUTLINE_WIDTH: f32 = 2.4;

fn color(percent: u8) -> &'static str {
    if percent <= LOW {
        RED
    } else if percent <= MEDIUM {
        AMBER
    } else {
        GREEN
    }
}

fn pill() -> String {
    let [x, y, width, height] = PILL;
    format!(
        "<rect x=\"{x}\" y=\"{y}\" width=\"{width}\" height=\"{height}\" rx=\"{PILL_RADIUS}\" \
         fill=\"{PILL_FILL}\" fill-opacity=\"0.92\" stroke=\"{PILL_BORDER}\" \
         stroke-opacity=\"0.75\" stroke-width=\"{PILL_STROKE}\"/>\
         <rect x=\"{}\" y=\"{}\" width=\"{NUB_WIDTH}\" height=\"{NUB_HEIGHT}\" rx=\"1\" \
         fill=\"{PILL_BORDER}\" fill-opacity=\"0.75\"/>",
        x + width + NUB_GAP,
        y + (height - NUB_HEIGHT) / 2.0,
    )
}

/// The room the text of the charge has in the pill, outline included, less a
/// hair of margin.
#[must_use]
pub fn text_room() -> f32 {
    PILL[2] - 2.0 * INSET - TEXT_OUTLINE_WIDTH - 1.0
}

/// The charge, white, its outline drawn first so that it stays under the
/// letters and does not thin them.
fn text(percent: u8) -> String {
    let [x, y, width, height] = PILL;
    format!(
        "<text x=\"{}\" y=\"{}\" font-family=\"{FONT_FAMILY}\" font-size=\"{FONT_SIZE}\" \
         font-weight=\"{FONT_WEIGHT}\" text-anchor=\"middle\" fill=\"{TEXT_FILL}\" \
         stroke=\"{TEXT_OUTLINE}\" stroke-width=\"{TEXT_OUTLINE_WIDTH}\" \
         stroke-linejoin=\"round\" paint-order=\"stroke\">{percent}%</text>",
        x + width / 2.0,
        y + height / 2.0 + FONT_SIZE * BASELINE_SHIFT,
    )
}

/// The gauge, and the charge written over it.
fn gauge(percent: u8) -> String {
    let [x, y, width, height] = PILL;
    let (inner_width, inner_height) = (width - 2.0 * INSET, height - 2.0 * INSET);
    let filled = inner_width * f32::from(percent) / 100.0;
    format!(
        "<rect x=\"{}\" y=\"{}\" width=\"{filled}\" height=\"{inner_height}\" \
         rx=\"{GAUGE_RADIUS}\" fill=\"{}\"/>{}",
        x + INSET,
        y + INSET,
        color(percent),
        text(percent),
    )
}

/// The bolt of a device that charges, left of the pill and level with it.
fn bolt() -> String {
    let [x, y, _, height] = PILL;
    let left = x - BOLT_GAP - BOLT_WIDTH;
    let top = y + (height - BOLT_HEIGHT) / 2.0;
    // A bolt, as fractions of its box.
    let points = [
        (0.66, 0.0),
        (0.0, 0.58),
        (0.46, 0.58),
        (0.31, 1.0),
        (1.0, 0.4),
        (0.54, 0.4),
    ]
    .map(|(dx, dy)| format!("{},{}", left + dx * BOLT_WIDTH, top + dy * BOLT_HEIGHT))
    .join(" ");
    format!(
        "<polygon points=\"{points}\" fill=\"{AMBER}\" stroke=\"{PILL_FILL}\" \
         stroke-width=\"1\" stroke-linejoin=\"round\"/>"
    )
}

/// `icon` with the battery drawn over its top: the icon is nested as it is,
/// smaller, so that it keeps its own gradients.
#[must_use]
pub fn badge(icon: &ImageData, battery: Battery) -> ImageData {
    let percent = battery.percent.min(100);
    let icon = String::from_utf8_lossy(&icon.bytes);
    let nested = icon.replacen(
        "<svg ",
        &format!(
            "<svg x=\"{ICON_LEFT}\" y=\"{ICON_TOP}\" width=\"{ICON_SIZE}\" height=\"{ICON_SIZE}\" "
        ),
        1,
    );
    let bolt = if battery.charging {
        bolt()
    } else {
        String::new()
    };
    ImageData::new(
        format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 128 128\">{nested}{}{}{bolt}</svg>",
            pill(),
            gauge(percent),
        )
        .into_bytes(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::icons::is_complete_svg;

    fn source(percent: u8, charging: bool) -> String {
        let icon = ImageData::new(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 128 128\"><rect/></svg>"
                .as_bytes(),
        );
        let image = badge(&icon, Battery { percent, charging });
        String::from_utf8(image.bytes.to_vec()).unwrap()
    }

    #[test]
    fn the_badge_is_a_complete_svg_with_the_icon_under_it() {
        let drawing = source(72, false);
        assert!(is_complete_svg(&drawing));
        assert!(drawing.contains("<svg x=\""), "the icon is nested");
        assert!(drawing.contains("<rect/>"));
        assert!(drawing.contains(">72%</text>"));
    }

    #[test]
    fn the_text_is_the_font_of_the_labels() {
        assert!(source(72, false).contains("font-family=\"Noto Sans\""));
    }

    #[test]
    fn everything_stays_on_the_key_and_the_icon_stays_under_the_pill() {
        const {
            let [x, y, width, height] = PILL;
            assert!(x + width + NUB_GAP + NUB_WIDTH <= SIZE);
            assert!(x - BOLT_GAP - BOLT_WIDTH >= 0.0);
            assert!(ICON_LEFT >= 0.0 && ICON_TOP + ICON_SIZE <= SIZE);
            assert!(y + height <= ICON_TOP + ICON_SIZE / 4.0);
        }
    }

    #[test]
    fn the_gauge_follows_the_charge_and_its_colour_the_level() {
        assert!(source(15, false).contains(RED));
        assert!(source(35, false).contains(AMBER));
        assert!(source(80, false).contains(GREEN));
        assert!(!source(80, false).contains(RED));
        let inner = PILL[2] - 2.0 * INSET;
        assert!(source(50, false).contains(&format!("width=\"{}\"", inner * 50.0 / 100.0)));
    }

    #[test]
    fn the_text_is_white_with_an_outline_whatever_the_gauge() {
        for percent in [0, 1, 35, 72, 100] {
            let drawing = source(percent, false);
            assert!(drawing.contains(&format!("fill=\"{TEXT_FILL}\" stroke=\"{TEXT_OUTLINE}\"")));
            assert!(drawing.contains("paint-order=\"stroke\""));
            assert!(!drawing.contains("clipPath"), "one colour from end to end");
        }
    }

    #[test]
    fn a_bolt_is_drawn_only_while_charging() {
        assert!(source(40, true).contains("<polygon"));
        assert!(!source(40, false).contains("<polygon"));
    }

    #[test]
    fn a_charge_above_the_scale_is_drawn_as_full() {
        assert_eq!(source(250, false), source(100, false));
    }
}
