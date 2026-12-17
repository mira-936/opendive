# Branch `native-gpui`: the native app

This branch adds a second desktop app, drawn with [GPUI](https://www.gpui.rs/) (Zed's UI framework), beside the Tauri + React app in `app/`. It is meant to replace that app completely: the same panel, overlay, settings, voice and agent, with no webview. It is headed upstream as a pull request, so it follows upstream's style throughout.

This file is for whoever picks the work up next, person or agent. It says what was built, why each choice was made, what the system taught us the hard way, and what is still open.

Started 2026-12-16. Last updated 2026-12-17.

---

## Ground rules that still apply

- **Upstream style.** Plain-English comments, errors and commit messages, the way the existing crates are written. Tests go in `tests/`. Workspace clippy runs with `-D warnings`, and rustfmt `max_width` is 140.
- **`unsafe` lives in one crate only.** The workspace forbids `unsafe_code`. The one exception is `crates/window` (`opendive-window`), and every block there has a `SAFETY:` comment. Anything that needs the OS directly goes there.
- **The shared crates' 343 tests stay unchanged.** `crates/core`, `model`, `platform` and `whisper` are shared with the Tauri app. Don't change their behaviour or their user-facing strings to suit the native app; wrap them in `native/` instead. `native/src/input.rs` is an example.
- **Commits.** Only when the user asks for one. Never add co-author or tool attribution lines, and never push: the user pushes.
- **Real model calls cost the user money.** Use the fakes and the free checks. When a real call is needed, use the cheapest model (`gpt-6-luna`), and never print or log a key.
- **Screenshots.** Capture only the app's own windows with `screencapture -x -o -l <window id>`, finding the ids with CGWindowList by pid. Never capture the full screen. Synthetic keystrokes and clicks aren't allowed in this environment, which has no Accessibility permission.

---

## Where things are

```
native/                     opendive-native: the app (library + binary "opendive-native")
  build.rs                  embeds icons/opendive.ico into the Windows .exe
  icons/                    app icons, tray images, and make.swift that draws them all
  src/
    panel.rs                the panel as plain state: everything the user sees and presses
    model_settings.rs       the model page's state (provider, key, address, model)
    models.rs               the model lists per provider
    desktop.rs              the Desktop trait (what the panel asks of the computer) + messages
    system.rs               SystemDesktop: the real computer behind Desktop
    fakes.rs                FakeDesktop: the fake computer the tests use
    input.rs                MainInput: SystemInput with keys pressed on the main thread
    shell.rs                starts the app: windows, tray, menus, signals
    tray.rs, hotkeys.rs     tray icon and global shortcut
    companion.rs, place.rs, preview.rs, steps.rs, spent.rs, shortcut.rs, log.rs
    ui/
      panel_view.rs         draws Panel with GPUI; the timeline, pages, composer
      controls.rs           native-looking controls (push button, segmented, pop-up, field…)
      theme.rs              Style = system colours + per-platform metrics
      symbols.rs            SF Symbols (macOS) / Segoe Fluent Icons (Windows) marks
      overlay_view.rs       the see-through overlay with the companion pointer
      menus.rs, keys.rs, assets.rs
  tests/                    188 tests, see "Testing"
crates/window/              opendive-window: every unsafe OS call
  src/lib.rs                window tricks (click-through, keep out of captures, level…), on_main
  src/mac.rs                AppKit helpers, main-thread check, on_main via dispatch_sync_f
  src/look.rs               system palette, accent, reduce motion, contrast, SF Symbol drawing
  src/menu.rs               real system pop-up menus (NSPopUpButtonCell / TrackPopupMenuEx)
  tests/main_thread.rs      harness = false: on_main really runs on the main thread
```

**State and drawing are kept apart.** `Panel` is plain Rust state with methods such as `submit`, `press_talk` and `receive(Message)`, and the tests assert on it. `PanelView` only draws it and forwards presses. This mirrors how the React app was tested, and it's why the 165 vitest tests could be ported one for one.

---

## Build, run, test

```sh
cargo build -p opendive-native
cargo test --workspace                 # 531: 343 shared + 188 native (+ the window crate's main-thread check)
cargo clippy --workspace --all-targets -- -D warnings
cargo clippy -p opendive-window --target x86_64-pc-windows-msvc -- -D warnings   # Windows type-check
swift native/icons/make.swift native/icons             # redraw every icon (add "preview" for big PNGs)
```

**Run it as an app bundle on macOS, not as a bare binary.** Started from a terminal or editor, macOS attributes the binary to the program that launched it. Its microphone, screen recording and accessibility permissions are then that program's. The microphone in particular gives only silence (see below). A bare binary also shows up as "opendive-native" in the Dock and menu bar. There is no packaging in the repo yet. During development the binary was wrapped like this, and the result opened with `open target/bundle/Opendive.app`:

```sh
app=target/bundle/Opendive.app
rm -rf "$app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
cp target/debug/opendive-native "$app/Contents/MacOS/Opendive"   # a fresh copy: never write over a running app's binary
cp native/icons/opendive.icns "$app/Contents/Resources/opendive.icns"
# Info.plist: CFBundleExecutable Opendive, CFBundleIdentifier com.opendive.native.dev,
# CFBundleIconFile opendive, CFBundleName Opendive, CFBundleDisplayName Opendive, CFBundlePackageType APPL,
# LSMinimumSystemVersion 12.0, NSHighResolutionCapable true,
# NSMicrophoneUsageDescription "Opendive listens after you press Talk, to write down what you say."
codesign --force --sign - "$app"
```

An older bundle, `target/debug/opendive.app`, still has the lowercase name. Leave it alone if a copy of the app is running from it.

The bundle is a new app as far as macOS is concerned. Drive mode needs **Accessibility** and **Screen Recording** granted to it, and Talk needs the **Microphone**. Each rebuild re-signs it ad hoc, so macOS may ask for these again.

The native app doesn't read `.env.local`. The model, provider and key come from the model page and are saved in the app's settings folder.

---

## What was built, in order

| Commit | What |
|---|---|
| `5923459` | `.env.local` kept out of git. |
| `4208137` | The `native/` crate, beside the Tauri app. `gpui-kit` 1.0 (pins `gpui =0.3.0`) and `gpui_platform` with `runtime_shaders`. |
| `c74c40a` | Panel, settings and overlay pointer as plain state, with the vitest suite ported to Rust. |
| `129c4c6` | `SystemDesktop`: the real computer behind the panel (agent loop, screen, input, voice, models, settings, log). |
| `3ed1084` | Architecture drawing in the README. |
| `dd28f0a` | The GPUI panel and overlay views, tray icon, global shortcut, `crates/window`. |
| `fbca26c` | The panel became a plain app window, with system title bar, resizing and menus, and words in place of icons. |
| `62f1965` | Native look: system colours (`look.rs`), real system menus (`menu.rs`), AppKit-measured controls, keyboard and accessibility. |
| `c3abae9` | Key-press crash fix, worker threads that can't hang the panel, mic silence detection, waveform, Run/Talk marks, larger macOS controls, first new icon. |
| `2486a2e`, `a5d890a` | Icon redesigns (sky, glass, arrowhead). |
| *uncommitted* | Hugeicons-based icon, step timeline with pulsing current dot, test observation and panel focus fix, all 21 view tests passing, wording pass, the app shown as "Opendive". |

---

## Decisions, and why

### Stack
- **`gpui-kit` 1.0 with `default-features = false`** and the features `gpui-pre`, `component` and `assets`. The kit is GPUI plus a component library (Input, Theme, Root), and the defaults would pull in X11 and web support we don't use.
- **`gpui_platform` with `runtime_shaders`.** Shaders compile when the app starts, so building needs no Metal compiler. Only a full Xcode ships one, and the dev machine has only the Command Line Tools.
- **`tray-icon` and `global-hotkey`** cover what GPUI lacks: a tray or menu-bar icon, and keys heard from any program.
- **GPUI also lacks** whole-window click-through, changing the window level, hiding a window from screen captures, showing or hiding an existing window, and non-activating windows. All of these are in `crates/window/src/lib.rs`, as AppKit on macOS and Win32 on Windows.

### Look and feel: "an app, not a PWA"
The user's standing direction is to follow the Apple HIG and Windows Fluent guidelines.
- **System window management.** The native title bar, traffic lights, resizable edges and system shadow, and the macOS app menu (Settings… ⌘,, Edit, Window). No self-drawn chrome.
- **The system font only** (`.SystemUIFont`). No bundled fonts, not even monospace.
- **No icons unless needed.** Buttons are words. The exceptions are marks the OS itself draws: SF Symbols, through AppKit, on macOS, and the Segoe Fluent Icons font on Windows (`ui/symbols.rs`). Nothing is bundled. The back arrow, the pop-up chevrons and the Run, Say and Talk marks use these.
- **Controls copy AppKit's measurements.** A scratch Swift program rendered real NSButtons, NSSegmentedControls and NSTextFields and they were measured. Sizes and colours are in `ui/theme.rs`.
  - macOS uses AppKit's *large* size: 28 pt controls with 14 pt text. The user asked for things "a bit bigger" than the regular 24 pt and 13 pt.
  - Windows uses Fluent's standard sizes: 32 px controls, 14 px text, 4 px corners and a 2 px focus ring.
- **Colours come from the system** (`crates/window/src/look.rs`): the named NSColors resolved for the window's appearance, the user's accent colour, Increase Contrast and Reduce Motion. On Windows they come from the accent palette in the registry and from High Contrast through `GetSysColor`. Nothing is hard-coded per theme.
- **The window background is the system's own.** On macOS the window is transparent with the NSWindow background colour, so the desktop picture tints it as it does Apple's apps. gpui-component's `Root` paints `theme.tokens.background` behind everything, and `Style::apply_to_kit` sets that to transparent.
- **Hover.** macOS controls don't react to hover, as AppKit's don't. Windows controls do.
- **Pop-up menus are the real system menus** (`crates/window/src/menu.rs`), not drawn ones.
- **Settings are pages inside the panel, not a separate window.** The HIG would put them in their own window (⌘,). The user decided to keep them as pages in the native app. The panel state and its tests are built around pages too.

### Behaviour
- **Step timeline.** The user asked for it to look like order tracking.
  - Each command the user gives is a bold main node: a hollow ring while it runs, filled once it ends.
  - The steps under it are indented, with small dots on the same line. A dot is filled when the step was carried out and hollow when it was only shown in Dry-run. The model's final answer is green and a question for the user is orange.
  - What is happening now, such as "Looking at the screen…", is a ring at the bottom.
  - The dot being worked on pulses: a halo grows and fades over 1.4 s. With Reduce Motion it stays still.
  - The visible "Done"/"Shown" words were removed; screen readers still hear them. This is `step_list`, `stop` and `entry_line` in `ui/panel_view.rs`.
- **Voice.** While the microphone is open, a waveform of the last few seconds is drawn under the buttons (`Progress::Level`). A microphone that gives nothing but exact zeros for 1.5 s is closed, and the panel says where to allow it (`Progress::NoSound`).
- **Every worker thread answers the panel, even when it panics.** `on_a_thread` and `goal_on_a_thread` in `system.rs` wrap the work in `catch_unwind`. Without that the panel would wait forever.

### The app's name
- **What people see is "Opendive", with a capital O,** as the user asked. That covers the window title (also the Windows taskbar), the macOS app menu ("Hide Opendive", "Quit Opendive", "Get Opendive 0.x…"), the tray tooltip, the Shortcut row ("Shows or hides Opendive"), the error messages, and the bundle name on macOS.
- **On Windows the .exe also has a name.** `native/icons/opendive.rc` has a VERSIONINFO block with FileDescription and ProductName "Opendive", which Task Manager, the taskbar and Properties show. `build.rs` fills in the version numbers from the crate's version. No Windows resource compiler was available, so this block hasn't been compiled yet. Check it on the first Windows build. If it fails, the build only warns, and the icon would be missing too.
- **Code names stay lowercase:** crate names, the `opendive-native` binary, `com.opendive.app`, the settings folder, `opendive.log`, the icon files, and the project's own name in comments and docs.
- **The shared crates still say "opendive" in a few places,** because they are left unchanged. The only one a user can see is a Whisper model error in `crates/whisper/src/file.rs`. Codex is also told its client is called "opendive" (`crates/model/src/codex.rs`).

### Wording
The user asked for plain, short and polite wording that doesn't sound machine-written.
- **Words:** "task", not "goal", in the UI. "Images", not "a picture". Contractions, and "please" where the user is asked to do something.
- **Errors:** "Something went wrong in Opendive. Details are in the log." Before it said "opendive itself failed at this".
- **Model list:** the first model is labelled "(most commonly used)", where it used to say "(the usual one)".
- **Left alone:** the standard platform button and menu names, and the strings in the shared crates, which are covered by the 343 tests.

### Icon
- **Shape:** the pointer is Hugeicons' `CursorMagicSelection04Icon` from `@hugeicons/core-free-icons` 4.5.0, filled where the original is an outline. It's MIT-licensed, and the full notice is in the header of `native/icons/make.swift`, next to the path data.
- **Look:** a deep-blue cursor with white glowing "spark" rays at its tip. It sits on a sky gradient of blue into cyan, with violet and rose low on the right, under a glass shine. The user pointed to Skydive's pointer and to the glass of macOS Preview's icon as the feel they wanted.
- **Per platform:**
  - **macOS:** `opendive.icns`, on Apple's grid, an 824 px rounded square inside 1024 with a drop shadow.
  - **Windows:** `opendive.ico`, full-bleed with Fluent's gentler corners, put into the .exe by `build.rs` through `embed-resource`, only when the target is Windows.
  - **Menu bar:** a one-colour template image (`tray-template@2x.png`) set with `with_icon_as_template`, so macOS colours it for light and dark.
  - **Windows tray:** `tray@2x.png`.
  - 16–32 px sizes drop the glow and draw the shape bolder.
- **Rejected along the way:** a full classic cursor, which read as a "download" arrow when rotated; and a wide arrowhead with rings, which read as a "play" button.

---

## Things the system taught us (read before touching these areas)

1. **macOS 27 ends an app that looks up the keyboard layout off the main thread.** `enigo` does exactly that for letter keys (`TSMGetInputSourceProperty`), and the result is a `SIGTRAP` that can't be caught. The agent runs on a worker thread. The fix is `native/src/input.rs`: `MainInput` sends `press` and `type_text` through `opendive_window::on_main`, which uses `dispatch_sync_f` on the main queue. This can't deadlock as long as the main thread never waits on the session lock while a goal runs. `set_mode` is refused while busy, and `mode()` is only read at startup; keep it that way. The shared `SystemInput` in `crates/platform` still has this bug for the Tauri app.
2. **objc2 0.6 checks every message's types in debug builds, and a mismatch aborts.** It can't unwind through Objective-C. Declare the exact types: `bytes` returns `*const c_void`; `retain` returns `*mut AnyObject`, and its result has to be bound, as in `let _: *mut AnyObject = msg_send![...]`; `initWithBitmapDataPlanes:` takes `*mut *mut c_char`. The same applies to any new `msg_send!`.
3. **An unbundled binary hears silence from the microphone.** macOS gives the responsible process's permission, and when that is denied the samples are exact zeros, with no error and no prompt. The answer is a bundle with `NSMicrophoneUsageDescription`, and the app now detects the silence and says so.
4. **GPUI only sends keys to the focused element and its ancestors.** On a page with no text field nothing had focus, so Esc, ⌘[ and Ctrl+Space did nothing. `PanelView` now has its own `FocusHandle` (`own`), tracked on the root div, and takes focus whenever nothing inside the panel has it (`render`).
5. **gpui-kit's UI tests only see elements marked `.test_support()`.** The mark returns `Observed<E>`, which keeps the builder traits (Styled, InteractiveElement, StatefulInteractiveElement, ParentElement), so it goes right after `.id(...)`, before `track_focus`. Controls are typed `controls::Control` (= `ObservedElement<Stateful<Div>>`), which is the plain element in normal builds. Any new element with an id should be marked the same way, or the view tests can't click or name it.
6. **Some kit defaults fight the native look.** The kit's `Input` pads text by size (Medium is 10 px), so fields use `Size::XSmall` with our own padding. The kit's `Root` paints a background colour, set to transparent as described above. The kit's Tab and Shift-Tab bindings move focus, which we keep.
7. **The masked key field is a `PasswordInput` to assistive technology,** not a `TextInput`. Tests look for it by that role.

---

## Testing

- **343 shared tests:** unchanged.
- **188 native tests** (`native/tests/`):
  - **Ported vitest suite:** `panel`, `panel_settings`, `panel_voice`, `steps`, `spent`, `preview`, `place`, `companion`, `shortcut`, `keys`, `hotkeys` and `desktop`. They drive `Panel` through `tests/common` with the `FakeDesktop`. They assert exact wording, so a wording change means updating them too.
  - **`panel_view` (21):** headless GPUI windows (`#[gpui_kit::test]`), drawn and pressed by element id. They check that every control is named for screen readers (`assert_all_named`), that keys reach the panel, that every page draws in a 120 × 90 window, and that a missing system menu (headless) changes nothing.
- **`crates/window/tests/main_thread.rs`:** a `harness = false` binary that runs the main run loop and checks that `on_main` work really runs on the main thread.
- **Not covered by tests:** real AppKit and Win32 calls (beyond `on_main`), VoiceOver by ear, light mode by eye (only dark mode was screenshotted), and anything on Windows. The Windows code is type-checked with clippy only and has never been run.
- **Seeing a UI state without clicking:** write a throwaway `native/examples/*.rs` that opens `PanelView` on a `FakeDesktop`, feeds it `Progress` messages, and screenshots the window. Delete it afterwards. The timeline and pulse were checked this way.

---

## Open items

- **Packaging:** a real `.app`, `.dmg` and Windows installer, signing, and CI for the native crate. Until then the bundle recipe above is the only way to run it with its own permissions.
- **Run on Windows.** Everything there is type-checked only, and only `crates/window` can be cross-checked from a Mac: `opendive-native` pulls in aws-lc, whose C code doesn't build for Windows here. The new VERSIONINFO block has never been compiled.
- **Architecture drawing:** add `crates/window` to `docs/architecture.svg`.
- **Removing the Tauri app** (`app/`) is for the repo owner to decide, not this branch. Leave it in place.
- **Tauri app's key crash:** `crates/platform`'s `SystemInput` has the off-main-thread layout lookup bug (item 1 above) for the Tauri app. Fixing it there changes a shared crate, so ask first.
- **Model row in the composer:** with Stop showing, the model name is cut short in the narrowest window. It could move or shrink.
- **Icons nobody has looked at yet:** the menu-bar (tray) icon and the app icon in the Dock. Only the app's own windows were screenshotted, never the menu bar or Dock, so someone needs to open the app and check that both show and look right.
