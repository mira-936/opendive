# opendive

An open-source alternative to OpenAI's Skydive: tell your computer what to do and watch it happen.
For Windows and macOS, with any provider and any model.

<a href="https://github.com/sourabhsinha396/opendive/releases/latest"><img src="docs/download-windows.svg" alt="Download for Windows" height="44"></a>
<a href="https://github.com/sourabhsinha396/opendive/releases/latest"><img src="docs/download-macos.svg" alt="Download for macOS" height="44"></a>
<a href="https://www.producthunt.com/products/opendive-2"><img src="docs/product-hunt.svg" alt="opendive on Product Hunt" height="44"></a>

![Told out loud to open Settings and turn on Dark mode, opendive opens it, clicks Appearance, then the switch, and the screen goes dark](docs/goal.gif)

<sub>The app's own window and pointer, over a made-up Settings window. The voice and the prices are made up too, and a real model takes longer to answer.</sub>

## 100% open source, 100% local, 0 telemetry

Choose [Ollama](#set-it-up) and the whole setup is local: its model works on your goals, and Whisper writes down what you
say, both on your own computer. Your voice, your screen and your goals never leave it, and you need no key or account.

## Features

- [x] Say it or write it
- [x] Clicks, types, scrolls and drags
- [x] Opens apps, folders and websites by name
- [x] Waits for your Yes before it sends, buys, deletes, installs or closes something
- [x] Change your mind while it works
- [x] Waits while you move the mouse
- [x] Dry-run, to only see where it would act
- [x] Ctrl+Shift+Space or the tray icon to call it, Esc to stop it
- [x] Shows what a goal cost, in dollars or tokens, when the provider says
- [x] ChatGPT subscription, through Codex
- [x] OpenRouter and OpenAI keys
- [x] Ollama, on your own computer
- [x] Any server with the same chat API
- [x] Voice written down on your computer, where the connection has none

![Told to clear the downloads, opendive asks whether to delete 214 files for good, and clicks Clear only after Yes is pressed](docs/ask.gif)

In Drive, opendive checks each step of a goal just before it is done, and a risky one waits until you press **Yes**. A
Yes is for that one step, and a spoken one is not taken.

The check goes by English names: of the button, the field, the window and the app. It misses a button without a name or
in another language, and an address that does something just by being opened. On macOS it cannot see what is under a
click, or that a field is for a password. The model is told to ask as well, so one step may be asked about twice. Both
can be wrong: watch what it does.

## Install it

Get the free installer from [opendive.chat](https://opendive.chat/#download) or
[GitHub releases](https://github.com/sourabhsinha396/opendive/releases/latest), without an account. It is not signed
yet, so your computer warns you before it opens it.

- **Windows**: run the `.msi`. If Windows says it protected your PC, click **More info**, then **Run anyway**.
- **macOS**: open the `.dmg`, drag opendive to Applications and try to open it. When macOS refuses, go to
  System Settings > Privacy & Security, scroll down and click **Open Anyway**, within about an hour.

## Run it

To run it from source you need [Rust](https://rustup.rs), and on Windows the Visual Studio C++ build tools.

```sh
cargo run -p opendive-native
```

[Give it a model](#give-it-a-model), write what you want, such as `turn on Dark mode`, and press Enter. Good to know:

- The app starts in **Drive**. Pick **Dry-run** first if you only want to see what it would do.
- The microphone, also Ctrl+Space while the window is in front, listens until you press it again. In Drive, anything
  it hears can start real clicks: close it when you talk to someone else.
- Only the mouse makes it wait. Typing on the keyboard is not noticed yet.
- Hiding the window ends nothing. Closing it quits opendive.
- A goal ends when the model says it is done, after 25 turns, or when you stop it.
- You can write a [command](#commands) yourself, which is done without asking. In Dry-run, click
  **Look at the screen**, then a place on the picture, to have it written for you:

<p>
  <img src="docs/aim.gif" width="48%" alt="A click on the picture of the screen writes a click command, and dry-run shows where it would act">
</p>

## Give it a model

Press **Add a model**, or later the model's name, and choose a connection. The model must be able to read a picture.
The gear at the top has this too, with the shortcut and the log.

<p>
  <img src="docs/connect.gif" width="48%" alt="In the settings, OpenRouter asks for a key, ChatGPT and Ollama need none, and Server asks for an address">
  <img src="docs/model.png" width="48%" alt="The settings with ChatGPT chosen: Codex is signed in and no key is needed. Under them is the shortcut that shows opendive">
</p>

### What is sent, and where

| Connection | Key | Your goal and screen | Your voice |
| --- | --- | --- | --- |
| ChatGPT subscription | None | To OpenAI, through Codex | Written down on your computer |
| OpenRouter or OpenAI | Yours | To that provider | To that provider |
| Ollama | None | Stay on your computer | Written down on your computer |
| Server | If it wants one | To its address | To its address, if it takes speech. If not, written down on your computer |

- Each turn sends your goal, what was done so far and a picture of your main display.
- On Windows it also sends the names and places of the controls in the front window, such as buttons, fields and list
  items. What is written in a field is not read, but the picture shows whatever you can see.
- Of the microphone, only what was said is used, not the quiet between. A loud noise may be taken for speech. No sound is kept.
- A command you write yourself is sent nowhere, unless it is an `open` that finds nothing: that becomes a goal.
- Your key is kept in a file on your computer and sent only to its provider. **Forget** deletes it.
- A log of each goal stays on your computer. The settings open its folder. It has the start of the goal, the model, the
  kinds of steps with their times, what you allowed, and why something failed. Keys, what was typed and the names on
  your screen are left out, but a provider's own error message is kept.
- At its start, opendive asks opendive.chat for the newest version, and says so when there is one. It downloads nothing
  by itself.

### Set it up

- **ChatGPT**: install Codex and sign in with ChatGPT, not with an API key. What you ask counts toward your plan's limits.

  ```sh
  npm install -g @openai/codex
  codex login
  ```

- **OpenRouter or OpenAI**: paste your key.
- **Ollama**: pick a model. Only those on your computer that can read a picture are listed, such as `qwen3-vl:4b`.
- **Server**: write its address, such as `http://localhost:1234/v1`, and the name of a model. It must start with
  `https://`, unless it is on this computer. For its own speech it needs
  `audio/transcriptions` with the model `whisper-1`.

Where your computer writes down what you say, it uses Whisper, OpenAI's open speech model. The first time you press the
microphone, opendive asks before it downloads it: 60 MB, from huggingface.co.

Instead of the settings, you can copy `.env.example` to `.env` and fill it in. It is read only while nothing is saved
in the settings.

## Commands

The model answers with these, and you can write them too. A place is a pixel of the picture of the screen, which is at
most 1280 wide. Gemini points from 0 to 1000 instead, across and down, so it is asked for that.

```
move X Y            click X Y [left|right|middle] [xN]     double X Y
drag X1 Y1 X2 Y2    scroll X Y DX DY                        type "text"
key [ctrl+][shift+][alt+][win+]KEY                          open NAME or ADDRESS
wait MS             ask "question"                          done "summary"
```

- **Controls**: on Windows the model is given a numbered list of the front window's controls, and can write `#12` in
  place of X Y, as in `click #12 right`. If that control has gone, moved or changed, nothing is done and it looks again.
  On macOS it points at pixels.
- **`open`** takes an installed app, a folder such as `Downloads`, or an `http`, `https` or `mailto` address. It takes no
  files, paths or options. When several apps fit, or none does, it opens nothing.
- **`key`** takes a letter, a digit, or one of `enter tab backspace delete space up down left right home end pageup
  pagedown f1`–`f12`. Esc is not among them: it stops a goal.

## Where things are

| Folder | What is in it |
| --- | --- |
| `crates/core` | What a command does, and the loop that works on a goal. No operating system and no network. |
| `crates/platform` | The real screen, its controls, mouse, keyboard and microphone, and what starts apps. |
| `crates/model` | The real models, asked over the network: one works on a goal, one writes speech down. |
| `crates/whisper` | Speech written down on this computer, for whoever has no model over the network that does it. |
| `native` | The app: its windows, drawn with GPUI, joined to the crates. Its tests are in `native/tests`, and what builds the installers in `native/installer`. |
| `crates/window` | What the app asks of its windows that GPUI does not do. The one crate where `unsafe` is allowed. |
| `web` | The website. It is a project of its own: `pnpm --dir web install`, then `pnpm --dir web dev`. |
| `docs` | The pictures in this file. |

## Tests

No test captures your screen, moves your mouse, starts an app, opens your microphone or calls a model: they use stand-ins.

```sh
cargo test --workspace
```

To try the real thing by hand, without the app. The last two ask a real model, which costs a little:

```sh
cargo run -p opendive-platform --example probe -- shot screen.png
cargo run -p opendive-platform --example probe -- act "click 640 360"
cargo run -p opendive-platform --example probe -- hear speech.wav
cargo run -p opendive-model --example ask -- picture.png "click the Save button"
cargo run -p opendive-model --example hear -- speech.wav
```

`probe` also takes `pointer`, `controls 3` and `apps`, and `ask` takes `--chatgpt` to ask through your Codex.

## Code signing policy

Free code signing provided by [SignPath.io](https://about.signpath.io), certificate by
[SignPath Foundation](https://signpath.org).

- Committers and reviewers: [Sourabh Sinha](https://github.com/sourabhsinha396)
- Approvers: [Sourabh Sinha](https://github.com/sourabhsinha396)

Only installers that this repository's GitHub Actions build from its own source are signed, and each signing is
approved by hand.

### Privacy

opendive sends nothing to other computers unless you ask it to, with one exception: when it starts, it asks
opendive.chat whether there is a newer version. Once you pick a model, [What is sent, and where](#what-is-sent-and-where)
lists what each connection sends.

## License

Copyright © 2026 Sourabh Sinha.

[MIT](LICENSE): use it, change it, share it or sell it. Keep the copyright notice and the license text with it.

The name opendive and its logo are not part of the license: give a version of your own another name.
