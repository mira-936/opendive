//! The picture of the screen in the panel, which is drawn smaller than the frame it shows.

use opendive_core::{Point, Size};

/// Where a picture is drawn in the window.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Area {
    pub left: f64,
    pub top: f64,
    pub width: f64,
    pub height: f64,
}

/// The pixel of the frame under a pointer on its picture, or nothing when the pointer is off it.
pub fn frame_point(frame: Size, area: Area, pointer: (f64, f64)) -> Option<Point> {
    if area.width <= 0.0 || area.height <= 0.0 {
        return None;
    }
    let across = (pointer.0 - area.left) / area.width;
    let down = (pointer.1 - area.top) / area.height;
    if !(0.0..1.0).contains(&across) || !(0.0..1.0).contains(&down) {
        return None;
    }
    // Both fractions are under 1, so each is a pixel inside the frame.
    Some(Point::new(
        (across * f64::from(frame.width)) as i32,
        (down * f64::from(frame.height)) as i32,
    ))
}
