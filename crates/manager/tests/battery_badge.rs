//! The battery badge drawn on the icons of the devices: its text must fit in
//! its pill with the font the host really draws it with.

#![cfg(test)]

use hubergamof_manager::render::{FontWeight, TextRenderer};
use hubergamof_modules::devices::{BATTERY_FONT_SIZE, battery_text_room};

#[test]
fn every_charge_fits_in_the_pill() {
    let renderer = TextRenderer::new().unwrap();
    let room = battery_text_room();
    let mut widest = 0.0_f32;
    for percent in 0..=100 {
        let text = format!("{percent}%");
        let width = renderer
            .width(&text, BATTERY_FONT_SIZE, FontWeight::SemiBold)
            .unwrap();
        assert!(width > 0.0, "{text} is not measured");
        assert!(width <= room, "{text} is {width} wide in a room of {room}");
        widest = widest.max(width);
    }
    // The pill is not oversized either: the widest charge fills most of it.
    assert!(widest > room * 0.6, "{widest} in a room of {room}");
}
