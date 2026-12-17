//! How the system wants things to look and move, read from the system: its colours, the accent the
//! person chose, whether animations are to be kept still, whether contrast is to be raised, whether
//! every control takes the keyboard, and the system's own symbols. GPUI reads none of these.
//!
//! Each answer is read when asked, so a change in the system's settings is seen the next time.

use raw_window_handle::HasWindowHandle;

/// A colour, in sRGB, each part from 0 to 1: red, green, blue and alpha.
pub type Rgba = [f32; 4];

/// The system's named colours, as they are for one window: light or dark, and with contrast raised
/// or not, as that window is drawn.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Palette {
    /// Behind everything in the window.
    pub window: Rgba,
    /// Behind text that is written in, such as a field.
    pub text_background: Rgba,
    pub label: Rgba,
    pub secondary_label: Rgba,
    pub tertiary_label: Rgba,
    pub placeholder: Rgba,
    pub separator: Rgba,
    /// The colour the person chose for controls.
    pub accent: Rgba,
    /// Words on the accent colour.
    pub on_accent: Rgba,
    /// The ring around what has the keyboard.
    pub focus: Rgba,
    pub link: Rgba,
    pub red: Rgba,
    pub green: Rgba,
    pub orange: Rgba,
    /// The system's high-contrast colours are in force: these are all there are, and nothing is to be
    /// drawn in other colours.
    pub forced: bool,
}

/// The system's colours for this window, where the system has them for every part of it: macOS
/// always, Windows only under a contrast theme. Elsewhere the app keeps its own.
pub fn palette(window: &impl HasWindowHandle) -> Option<Palette> {
    system::palette(window)
}

/// The fill of the one main button, from the accent the person chose, on systems where it is chosen
/// apart from the other colours: Windows, as its own lighter shade in dark mode and darker one in light.
pub fn accent_fill(dark: bool) -> Option<Rgba> {
    system::accent_fill(dark)
}

/// Movement that is not needed is to be left out: Reduce Motion on macOS, animations off on Windows.
pub fn reduce_motion() -> bool {
    system::reduce_motion()
}

/// Edges and words are to stand out more: Increase Contrast on macOS, a contrast theme on Windows.
pub fn increase_contrast() -> bool {
    system::increase_contrast()
}

/// Every control, buttons too, takes the keyboard by Tab. On macOS only text and lists do unless
/// Keyboard Navigation is on; on Windows every control always does.
pub fn full_keyboard_access() -> bool {
    system::full_keyboard_access()
}

/// One of the system's symbols, drawn in one colour.
#[derive(Debug, Clone, PartialEq)]
pub struct Symbol {
    /// A PNG, `scale` pixels to the point.
    pub png: Vec<u8>,
    /// Its size, in points.
    pub width: f32,
    pub height: f32,
}

/// The symbol of the system's own set with this name, such as `chevron.backward`, at this text size
/// and weight (as `NSFontWeight`: 0 regular, 0.23 medium, 0.3 semibold), drawn in `color` at `scale`
/// pixels to the point. Only macOS has them; elsewhere there is none.
pub fn symbol(name: &str, point_size: f32, weight: f32, color: Rgba, scale: f32) -> Option<Symbol> {
    system::symbol(name, point_size, weight, color, scale)
}

#[cfg(target_os = "macos")]
mod system {
    use std::ptr;

    use objc2::runtime::AnyObject;
    use objc2::{class, msg_send};
    use raw_window_handle::HasWindowHandle;

    use super::{Palette, Rgba, Symbol};
    use crate::mac::{Rect, is_main_thread, ns_string, with_window};

    /// `NSBitmapImageFileTypePNG`.
    const PNG: usize = 4;
    /// `NSCompositingOperationSourceIn`: paint only where something is drawn already.
    const SOURCE_IN: usize = 5;

    unsafe extern "C" {
        /// AppKit's: fills `rect` in the current graphics context with the current colour.
        fn NSRectFillUsingOperation(rect: Rect, operation: usize);
    }

    /// `+[NSColor <name>]` as sRGB, as it is drawn under the appearance that is current.
    fn color(name: objc2::runtime::Sel) -> Rgba {
        // SAFETY: each name is one of NSColor's class methods that take nothing and return a colour,
        // asked on the main thread. `colorUsingColorSpace:` takes a colour space and returns the same
        // colour in it, or nil; the components are then CGFloats. Every object is owned by AppKit.
        unsafe {
            let named: *mut AnyObject = msg_send![class!(NSColor), performSelector: name];
            let space: *mut AnyObject = msg_send![class!(NSColorSpace), sRGBColorSpace];
            let Some(named) = named.as_ref() else { return [0.0; 4] };
            let srgb: *mut AnyObject = msg_send![named, colorUsingColorSpace: space];
            let Some(srgb) = srgb.as_ref() else { return [0.0; 4] };
            let r: f64 = msg_send![srgb, redComponent];
            let g: f64 = msg_send![srgb, greenComponent];
            let b: f64 = msg_send![srgb, blueComponent];
            let a: f64 = msg_send![srgb, alphaComponent];
            [r as f32, g as f32, b as f32, a as f32]
        }
    }

    pub fn palette(window: &impl HasWindowHandle) -> Option<Palette> {
        with_window(window, |window| {
            // The named colours change with the appearance they are drawn under, so they are read under
            // the window's own: light or dark, with contrast raised or not.
            // SAFETY: `effectiveAppearance` takes nothing and returns the window's appearance.
            // `currentAppearance` and `setCurrentAppearance:` read and set the appearance colours are
            // drawn under on this thread, which is the main thread; the one there before is put back.
            unsafe {
                let appearance: *mut AnyObject = msg_send![window, effectiveAppearance];
                let before: *mut AnyObject = msg_send![class!(NSAppearance), currentAppearance];
                let () = msg_send![class!(NSAppearance), setCurrentAppearance: appearance];
                let palette = Palette {
                    window: color(objc2::sel!(windowBackgroundColor)),
                    text_background: color(objc2::sel!(textBackgroundColor)),
                    label: color(objc2::sel!(labelColor)),
                    secondary_label: color(objc2::sel!(secondaryLabelColor)),
                    tertiary_label: color(objc2::sel!(tertiaryLabelColor)),
                    placeholder: color(objc2::sel!(placeholderTextColor)),
                    separator: color(objc2::sel!(separatorColor)),
                    accent: color(objc2::sel!(controlAccentColor)),
                    on_accent: color(objc2::sel!(alternateSelectedControlTextColor)),
                    focus: color(objc2::sel!(keyboardFocusIndicatorColor)),
                    link: color(objc2::sel!(linkColor)),
                    red: color(objc2::sel!(systemRedColor)),
                    green: color(objc2::sel!(systemGreenColor)),
                    orange: color(objc2::sel!(systemOrangeColor)),
                    forced: false,
                };
                let () = msg_send![class!(NSAppearance), setCurrentAppearance: before];
                palette
            }
        })
    }

    /// macOS has the accent among its named colours, in [`palette`].
    pub fn accent_fill(_dark: bool) -> Option<Rgba> {
        None
    }

    fn workspace() -> Option<&'static AnyObject> {
        // SAFETY: `+[NSWorkspace sharedWorkspace]` takes nothing and returns the one workspace object,
        // which lives as long as the process.
        unsafe { msg_send![class!(NSWorkspace), sharedWorkspace] }
    }

    pub fn reduce_motion() -> bool {
        // SAFETY: an accessibility display option of the workspace, which takes nothing and returns a BOOL.
        workspace().is_some_and(|workspace| unsafe { msg_send![workspace, accessibilityDisplayShouldReduceMotion] })
    }

    pub fn increase_contrast() -> bool {
        // SAFETY: an accessibility display option of the workspace, which takes nothing and returns a BOOL.
        workspace().is_some_and(|workspace| unsafe { msg_send![workspace, accessibilityDisplayShouldIncreaseContrast] })
    }

    pub fn full_keyboard_access() -> bool {
        if !is_main_thread() {
            return false;
        }
        // SAFETY: the application object, on the main thread; `isFullKeyboardAccessEnabled` takes
        // nothing and returns a BOOL.
        unsafe {
            let app: *mut AnyObject = msg_send![class!(NSApplication), sharedApplication];
            app.as_ref().is_some_and(|app| msg_send![app, isFullKeyboardAccessEnabled])
        }
    }

    pub fn symbol(name: &str, point_size: f32, weight: f32, color: Rgba, scale: f32) -> Option<Symbol> {
        if !is_main_thread() {
            return None;
        }
        let name = ns_string(name)?;
        // SAFETY: on the main thread. Each call is to a class or object AppKit gives here, with the
        // argument types its header declares: an image by symbol name (nil when there is none), a
        // configuration of point size and weight, a bitmap of the given pixel size, and drawing into
        // it between saving and restoring the graphics state. The bitmap was made here with
        // `alloc`/`init` and is released here; everything else is autoreleased or owned by a guard.
        unsafe {
            let image: *mut AnyObject = msg_send![
                class!(NSImage),
                imageWithSystemSymbolName: &*name,
                accessibilityDescription: ptr::null::<AnyObject>()
            ];
            let image = image.as_ref()?;
            let config: *mut AnyObject = msg_send![
                class!(NSImageSymbolConfiguration),
                configurationWithPointSize: f64::from(point_size),
                weight: f64::from(weight)
            ];
            let image: *mut AnyObject = msg_send![image, imageWithSymbolConfiguration: config];
            let image = image.as_ref()?;
            let size: (f64, f64) = {
                let size: crate::mac::Size = msg_send![image, size];
                (size.width, size.height)
            };
            let pixels = |points: f64| (points * f64::from(scale)).ceil() as isize;
            let rep: *mut AnyObject = msg_send![class!(NSBitmapImageRep), alloc];
            let rep: *mut AnyObject = msg_send![
                rep,
                initWithBitmapDataPlanes: ptr::null_mut::<*mut std::ffi::c_char>(),
                pixelsWide: pixels(size.0),
                pixelsHigh: pixels(size.1),
                bitsPerSample: 8_isize,
                samplesPerPixel: 4_isize,
                hasAlpha: true,
                isPlanar: false,
                colorSpaceName: &*ns_string("NSCalibratedRGBColorSpace")?,
                bytesPerRow: 0_isize,
                bitsPerPixel: 0_isize
            ];
            let rep = rep.as_ref()?;
            let () = msg_send![rep, setSize: crate::mac::Size { width: size.0, height: size.1 }];
            let context: *mut AnyObject = msg_send![class!(NSGraphicsContext), graphicsContextWithBitmapImageRep: rep];
            let () = msg_send![class!(NSGraphicsContext), saveGraphicsState];
            let () = msg_send![class!(NSGraphicsContext), setCurrentContext: context];
            let rect = Rect {
                x: 0.0,
                y: 0.0,
                width: size.0,
                height: size.1,
            };
            let () = msg_send![image, drawInRect: rect];
            let [r, g, b, a] = color.map(f64::from);
            let paint: *mut AnyObject = msg_send![class!(NSColor), colorWithSRGBRed: r, green: g, blue: b, alpha: a];
            let () = msg_send![paint, set];
            NSRectFillUsingOperation(rect, SOURCE_IN);
            let () = msg_send![class!(NSGraphicsContext), restoreGraphicsState];
            let properties: *mut AnyObject = msg_send![class!(NSDictionary), dictionary];
            let data: *mut AnyObject = msg_send![rep, representationUsingType: PNG, properties: properties];
            let png = data.as_ref().map(|data| {
                let bytes: *const std::ffi::c_void = msg_send![data, bytes];
                let length: usize = msg_send![data, length];
                std::slice::from_raw_parts(bytes.cast::<u8>(), length).to_vec()
            });
            let () = msg_send![rep, release];
            Some(Symbol {
                png: png?,
                width: size.0 as f32,
                height: size.1 as f32,
            })
        }
    }
}

#[cfg(windows)]
mod system {
    use std::mem;
    use std::ptr;

    use raw_window_handle::HasWindowHandle;
    use windows_sys::Win32::Graphics::Gdi::{
        COLOR_BTNTEXT, COLOR_GRAYTEXT, COLOR_HIGHLIGHT, COLOR_HIGHLIGHTTEXT, COLOR_HOTLIGHT, COLOR_WINDOW, COLOR_WINDOWTEXT, GetSysColor,
    };
    use windows_sys::Win32::System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_BINARY, RegGetValueW};
    use windows_sys::Win32::UI::Accessibility::{HCF_HIGHCONTRASTON, HIGHCONTRASTW};
    use windows_sys::Win32::UI::WindowsAndMessaging::{SPI_GETCLIENTAREAANIMATION, SPI_GETHIGHCONTRAST, SystemParametersInfoW};

    use super::{Palette, Rgba, Symbol};

    fn wide(text: &str) -> Vec<u16> {
        text.encode_utf16().chain([0]).collect()
    }

    /// A `COLORREF`, 0x00BBGGRR.
    fn of_colorref(color: u32) -> Rgba {
        let part = |shift: u32| ((color >> shift) & 0xff) as f32 / 255.0;
        [part(0), part(8), part(16), 1.0]
    }

    fn high_contrast() -> bool {
        let mut contrast = HIGHCONTRASTW {
            cbSize: mem::size_of::<HIGHCONTRASTW>() as u32,
            dwFlags: 0,
            lpszDefaultScheme: ptr::null_mut(),
        };
        // SAFETY: `contrast` is a whole `HIGHCONTRASTW` with its size set, which the call fills in.
        let read = unsafe { SystemParametersInfoW(SPI_GETHIGHCONTRAST, contrast.cbSize, (&raw mut contrast).cast(), 0) };
        read != 0 && contrast.dwFlags & HCF_HIGHCONTRASTON != 0
    }

    pub fn palette(_window: &impl HasWindowHandle) -> Option<Palette> {
        if !high_contrast() {
            return None;
        }
        // SAFETY: `GetSysColor` takes one of the `COLOR_` numbers and returns a `COLORREF`.
        let system = |index| of_colorref(unsafe { GetSysColor(index) });
        let text = system(COLOR_WINDOWTEXT);
        Some(Palette {
            window: system(COLOR_WINDOW),
            text_background: system(COLOR_WINDOW),
            label: text,
            secondary_label: text,
            tertiary_label: system(COLOR_GRAYTEXT),
            placeholder: system(COLOR_GRAYTEXT),
            separator: system(COLOR_BTNTEXT),
            accent: system(COLOR_HIGHLIGHT),
            on_accent: system(COLOR_HIGHLIGHTTEXT),
            focus: text,
            link: system(COLOR_HOTLIGHT),
            red: text,
            green: text,
            orange: text,
            forced: true,
        })
    }

    pub fn accent_fill(dark: bool) -> Option<Rgba> {
        // The accent and its shades, as Settings keeps them: eight colours of four bytes, red, green,
        // blue and one unused, from the lightest to the darkest.
        let key = wide(r"Software\Microsoft\Windows\CurrentVersion\Explorer\Accent");
        let value = wide("AccentPalette");
        let mut palette = [0_u8; 32];
        let mut size = palette.len() as u32;
        // SAFETY: the key and value names are NUL-ended UTF-16; the buffer and its size are this
        // function's own, and the call writes no more than `size` bytes into it.
        let read = unsafe {
            RegGetValueW(
                HKEY_CURRENT_USER,
                key.as_ptr(),
                value.as_ptr(),
                RRF_RT_REG_BINARY,
                ptr::null_mut(),
                palette.as_mut_ptr().cast(),
                &mut size,
            )
        };
        if read != 0 || size < 32 {
            return None;
        }
        // Fluent fills with the second-lightest shade in dark mode and the one under the accent in light.
        let shade = if dark { 1 } else { 4 };
        let at = shade * 4;
        let part = |offset: usize| f32::from(palette[at + offset]) / 255.0;
        Some([part(0), part(1), part(2), 1.0])
    }

    pub fn reduce_motion() -> bool {
        let mut animate = 1_i32;
        // SAFETY: the parameter is a BOOL, written into this function's own.
        let read = unsafe { SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, (&raw mut animate).cast(), 0) };
        read != 0 && animate == 0
    }

    pub fn increase_contrast() -> bool {
        high_contrast()
    }

    pub fn full_keyboard_access() -> bool {
        true
    }

    pub fn symbol(_name: &str, _point_size: f32, _weight: f32, _color: Rgba, _scale: f32) -> Option<Symbol> {
        None
    }
}

#[cfg(not(any(target_os = "macos", windows)))]
mod system {
    use raw_window_handle::HasWindowHandle;

    use super::{Palette, Rgba, Symbol};

    pub fn palette(_window: &impl HasWindowHandle) -> Option<Palette> {
        None
    }
    pub fn accent_fill(_dark: bool) -> Option<Rgba> {
        None
    }
    pub fn reduce_motion() -> bool {
        false
    }
    pub fn increase_contrast() -> bool {
        false
    }
    pub fn full_keyboard_access() -> bool {
        true
    }
    pub fn symbol(_name: &str, _point_size: f32, _weight: f32, _color: Rgba, _scale: f32) -> Option<Symbol> {
        None
    }
}
