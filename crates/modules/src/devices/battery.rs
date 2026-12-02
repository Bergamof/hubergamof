//! The battery of a device, drawn on its icon: a pill above the icon holding
//! the charge in digits and a gauge, and a bolt while the device charges.
//!
//! A key is about 72 pixels wide, so the digits are drawn as strokes of a
//! seven-segment font instead of text: their width is known, the pill is made
//! to hold the widest charge (`100%`), and nothing can overflow whatever the
//! fonts of the host are. The pill is dark whatever the theme, so the digits
//! keep their contrast on a light or a dark key.

use std::fmt::Write as _;

use hubergamof_module_api::ImageData;

use super::Battery;

/// Size of the icons, and of the key they are drawn on.
const SIZE: f32 = 128.0;
/// The pill: wide enough for `100%`, with a nub on its right like a battery.
const PILL_WIDTH: f32 = 84.0;
const PILL_HEIGHT: f32 = 38.0;
const PILL_TOP: f32 = 2.0;
const PILL_RADIUS: f32 = 9.0;
const NUB_WIDTH: f32 = 4.0;
const NUB_HEIGHT: f32 = 14.0;
/// The bolt shown left of the pill while charging.
const BOLT_WIDTH: f32 = 16.0;
const BOLT_HEIGHT: f32 = 24.0;
const BOLT_GAP: f32 = 4.0;
/// Where the icon goes: under the pill, as large as the room left.
const ICON_TOP: f32 = 44.0;
const ICON_SIZE: f32 = SIZE - ICON_TOP - 2.0;

/// The digits: one cell is `DIGIT_WIDTH` wide and `DIGIT_HEIGHT` high, drawn
/// with a stroke of `STROKE`, one cell every `PITCH`.
const DIGIT_WIDTH: f32 = 10.0;
const DIGIT_HEIGHT: f32 = 20.0;
const STROKE: f32 = 3.4;
const PITCH: f32 = 18.0;
const PERCENT_WIDTH: f32 = 14.0;
const PERCENT_GAP: f32 = 6.0;
const DIGITS_TOP: f32 = PILL_TOP + 7.0;

/// The gauge under the digits.
const GAUGE_INSET: f32 = 7.0;
const GAUGE_HEIGHT: f32 = 4.0;
const GAUGE_TOP: f32 = PILL_TOP + PILL_HEIGHT - GAUGE_HEIGHT - 4.0;

/// Charges up to which the gauge is red, then amber; green above.
const LOW: u8 = 20;
const MEDIUM: u8 = 50;
const RED: &str = "#F87171";
const AMBER: &str = "#FBBF24";
const GREEN: &str = "#34D399";
const PILL_FILL: &str = "#12151A";
const PILL_STROKE: &str = "#E5E7EB";
const GAUGE_TRACK: &str = "#3A3F4A";

/// The segments of a digit, from the top one clockwise, the middle one last.
const SEGMENTS: [&str; 10] = [
    "abcdef", "bc", "abdeg", "abcdg", "bcfg", "acdfg", "acdefg", "abc", "abcdefg", "abcdfg",
];

/// Where a segment goes in a cell: its two ends.
fn segment(name: char) -> [(f32, f32); 2] {
    let (w, h, mid) = (DIGIT_WIDTH, DIGIT_HEIGHT, DIGIT_HEIGHT / 2.0);
    match name {
        'a' => [(0.0, 0.0), (w, 0.0)],
        'b' => [(w, 0.0), (w, mid)],
        'c' => [(w, mid), (w, h)],
        'd' => [(0.0, h), (w, h)],
        'e' => [(0.0, mid), (0.0, h)],
        'f' => [(0.0, 0.0), (0.0, mid)],
        _ => [(0.0, mid), (w, mid)],
    }
}

fn color(percent: u8) -> &'static str {
    if percent <= LOW {
        RED
    } else if percent <= MEDIUM {
        AMBER
    } else {
        GREEN
    }
}

/// Where the pieces of the badge go, from the left edge of the whole badge.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Layout {
    bolt: Option<f32>,
    pill: f32,
    digits: f32,
}

impl Layout {
    /// Width of what the charge writes: the digits and the percent sign.
    fn text_width(percent: u8) -> f32 {
        let digits = digit_count(percent);
        (digits - 1.0) * PITCH + DIGIT_WIDTH + PERCENT_GAP + PERCENT_WIDTH
    }

    /// The badge centred on the key, the bolt and the nub included.
    fn of(percent: u8, charging: bool) -> Self {
        let bolt_room = if charging { BOLT_WIDTH + BOLT_GAP } else { 0.0 };
        let left = (SIZE - (bolt_room + PILL_WIDTH + NUB_WIDTH)) / 2.0;
        let pill = left + bolt_room;
        Self {
            bolt: charging.then_some(left),
            pill,
            digits: pill + (PILL_WIDTH - Self::text_width(percent)) / 2.0,
        }
    }
}

fn digit_count(percent: u8) -> f32 {
    match percent {
        0..=9 => 1.0,
        10..=99 => 2.0,
        _ => 3.0,
    }
}

fn digit_path(digit: u8, left: f32) -> String {
    let mut path = String::new();
    for name in SEGMENTS[usize::from(digit)].chars() {
        let [(x1, y1), (x2, y2)] = segment(name);
        // Writing to a String cannot fail.
        let _ = write!(
            path,
            "M{} {}L{} {}",
            left + x1,
            DIGITS_TOP + y1,
            left + x2,
            DIGITS_TOP + y2
        );
    }
    path
}

/// The digits of `percent` then its sign, as stroked paths.
fn text(percent: u8, left: f32) -> String {
    let digits: Vec<u8> = percent
        .to_string()
        .bytes()
        .map(|byte| byte - b'0')
        .collect();
    let mut path = String::new();
    let mut x = left;
    for digit in &digits {
        path.push_str(&digit_path(*digit, x));
        x += PITCH;
    }
    let sign = x - PITCH + DIGIT_WIDTH + PERCENT_GAP;
    let top = DIGITS_TOP;
    // The sign: a slash between two dots.
    let _ = write!(
        path,
        "M{} {}L{} {}",
        sign + PERCENT_WIDTH - 2.0,
        top,
        sign + 2.0,
        top + DIGIT_HEIGHT
    );
    let mut source = format!(
        "<path d=\"{path}\" fill=\"none\" stroke=\"#FFFFFF\" stroke-width=\"{STROKE}\" \
         stroke-linecap=\"round\" stroke-linejoin=\"round\"/>"
    );
    for (cx, cy) in [
        (sign + 2.5, top + 3.5),
        (sign + PERCENT_WIDTH - 2.5, top + DIGIT_HEIGHT - 3.5),
    ] {
        let _ = write!(
            source,
            "<circle cx=\"{cx}\" cy=\"{cy}\" r=\"2.6\" fill=\"#FFFFFF\"/>"
        );
    }
    source
}

fn pill(percent: u8, layout: Layout) -> String {
    let (x, y) = (layout.pill, PILL_TOP);
    let gauge_width = PILL_WIDTH - 2.0 * GAUGE_INSET;
    let filled =
        (gauge_width * f32::from(percent) / 100.0).max(if percent > 0 { 2.0 } else { 0.0 });
    let mut source = format!(
        "<rect x=\"{x}\" y=\"{y}\" width=\"{PILL_WIDTH}\" height=\"{PILL_HEIGHT}\" rx=\"{PILL_RADIUS}\" \
         fill=\"{PILL_FILL}\" fill-opacity=\"0.92\" stroke=\"{PILL_STROKE}\" stroke-opacity=\"0.7\" \
         stroke-width=\"2.5\"/>\
         <rect x=\"{}\" y=\"{}\" width=\"{NUB_WIDTH}\" height=\"{NUB_HEIGHT}\" rx=\"1.5\" \
         fill=\"{PILL_STROKE}\" fill-opacity=\"0.7\"/>\
         <rect x=\"{}\" y=\"{GAUGE_TOP}\" width=\"{gauge_width}\" height=\"{GAUGE_HEIGHT}\" rx=\"2\" \
         fill=\"{GAUGE_TRACK}\"/>\
         <rect x=\"{}\" y=\"{GAUGE_TOP}\" width=\"{filled}\" height=\"{GAUGE_HEIGHT}\" rx=\"2\" \
         fill=\"{}\"/>",
        x + PILL_WIDTH + 1.0,
        y + (PILL_HEIGHT - NUB_HEIGHT) / 2.0,
        x + GAUGE_INSET,
        x + GAUGE_INSET,
        color(percent),
    );
    source.push_str(&text(percent, layout.digits));
    source
}

fn bolt(left: f32) -> String {
    let top = PILL_TOP + (PILL_HEIGHT - BOLT_HEIGHT) / 2.0;
    let point = |x: f32, y: f32| format!("{},{}", left + x, top + y);
    let points = [
        point(10.0, 0.0),
        point(0.0, 14.0),
        point(7.0, 14.0),
        point(5.0, 24.0),
        point(16.0, 9.0),
        point(9.0, 9.0),
    ]
    .join(" ");
    format!(
        "<polygon points=\"{points}\" fill=\"{AMBER}\" stroke=\"{PILL_FILL}\" stroke-width=\"1.5\" \
         stroke-linejoin=\"round\"/>"
    )
}

/// `icon` under the badge of `battery`. The icon is nested as it is, so that
/// it keeps its own gradients.
pub(super) fn badge(icon: &ImageData, battery: Battery) -> ImageData {
    let percent = battery.percent.min(100);
    let layout = Layout::of(percent, battery.charging);
    let icon = String::from_utf8_lossy(&icon.bytes);
    let nested = icon.replacen(
        "<svg ",
        &format!(
            "<svg x=\"{}\" y=\"{ICON_TOP}\" width=\"{ICON_SIZE}\" height=\"{ICON_SIZE}\" ",
            (SIZE - ICON_SIZE) / 2.0
        ),
        1,
    );
    let bolt = layout.bolt.map(bolt).unwrap_or_default();
    ImageData::new(
        format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 128 128\">{nested}{}{bolt}</svg>",
            pill(percent, layout)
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
    }

    #[test]
    fn nothing_leaves_the_key_whatever_the_charge() {
        for percent in 0..=100 {
            for charging in [false, true] {
                let layout = Layout::of(percent, charging);
                let left = layout.bolt.unwrap_or(layout.pill);
                let right = layout.pill + PILL_WIDTH + NUB_WIDTH;
                assert!(left >= 0.0 && right <= SIZE, "{percent} {charging}");
                // The digits and the sign stay inside the pill, with room for
                // their stroke.
                let text_left = layout.digits - STROKE / 2.0;
                let text_right = layout.digits + Layout::text_width(percent) + STROKE / 2.0;
                assert!(text_left >= layout.pill, "{percent}");
                assert!(text_right <= layout.pill + PILL_WIDTH, "{percent}");
            }
        }
        const {
            assert!(PILL_TOP + PILL_HEIGHT < ICON_TOP);
            assert!(DIGITS_TOP + DIGIT_HEIGHT + STROKE / 2.0 < GAUGE_TOP);
        }
    }

    #[test]
    fn the_gauge_follows_the_charge_and_its_colour_the_level() {
        assert!(source(15, false).contains(RED));
        assert!(source(35, false).contains(AMBER));
        assert!(source(80, false).contains(GREEN));
        assert!(!source(80, false).contains(RED));
        let inner = PILL_WIDTH - 2.0 * GAUGE_INSET;
        assert!(source(50, false).contains(&format!("width=\"{}\"", inner / 2.0)));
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

    #[test]
    fn every_digit_is_drawn_with_its_segments() {
        for digit in 0..=9 {
            assert_ne!(digit_path(digit, 0.0), String::new());
        }
        assert_ne!(digit_path(0, 0.0), digit_path(8, 0.0));
        assert_ne!(digit_path(1, 0.0), digit_path(7, 0.0));
    }
}
