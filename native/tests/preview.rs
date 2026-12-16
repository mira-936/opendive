use opendive_core::{Point, Size};
use opendive_native::preview::{Area, frame_point};

const FRAME: Size = Size { width: 1280, height: 720 };

// The frame drawn a quarter of its size, 40 from the left and 100 from the top.
const AREA: Area = Area {
    left: 40.0,
    top: 100.0,
    width: 320.0,
    height: 180.0,
};

#[test]
fn is_the_frame_pixel_under_the_pointer() {
    assert_eq!(frame_point(FRAME, AREA, (40.0, 100.0)), Some(Point { x: 0, y: 0 }));
    assert_eq!(frame_point(FRAME, AREA, (200.0, 190.0)), Some(Point { x: 640, y: 360 }));
    assert_eq!(frame_point(FRAME, AREA, (359.9, 279.9)), Some(Point { x: 1279, y: 719 }));
}

#[test]
fn is_nothing_when_the_pointer_is_off_the_picture() {
    for pointer in [(39.0, 150.0), (360.0, 150.0), (100.0, 99.0), (100.0, 280.0)] {
        assert_eq!(frame_point(FRAME, AREA, pointer), None, "{pointer:?}");
    }
}

#[test]
fn is_nothing_while_the_picture_has_no_size() {
    let none = Area {
        left: 0.0,
        top: 0.0,
        width: 0.0,
        height: 0.0,
    };

    assert_eq!(frame_point(FRAME, none, (0.0, 0.0)), None);
}
