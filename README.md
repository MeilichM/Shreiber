<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/readme/logo-dark.svg">
    <img src="assets/readme/logo-light.svg" alt="Shreiber" width="420">
  </picture>
</p>

<p align="center">
  <b>Speak Yiddish. Shreiber writes it.</b><br>
  Yiddish speech to text that runs entirely on your own computer.
</p>

Shreiber is a fork of [3Yiddish](https://gitlab.com/TripleU613/3Yiddish). Our mission is
just to be simple, on-device and private, so we took the simple parts and made a nice, clean
app out of them.

![Shreiber: talk, and the Yiddish appears](assets/readme/desktop-transcribe-dark.png)

- **On your device.** Your voice is never uploaded to be transcribed, and it works offline.
- **Free.** No account, no subscription, no limits.
- **Everywhere you type.** Hold a key in any program, speak, and the Yiddish appears.

## Download

| Your computer | Download |
| --- | --- |
| **Windows** 10 or 11 | [Shreiber-windows-x64-setup.exe](https://github.com/MeilichM/Shreiber/releases/latest/download/Shreiber-windows-x64-setup.exe) |
| **Mac** with Apple chip (M1 and newer) | [Shreiber-macos-apple-silicon.dmg](https://github.com/MeilichM/Shreiber/releases/latest/download/Shreiber-macos-apple-silicon.dmg) |
| **Linux** (any) | [Shreiber-linux-x64.AppImage](https://github.com/MeilichM/Shreiber/releases/latest/download/Shreiber-linux-x64.AppImage) |
| **Linux** (Ubuntu, Debian, Mint) | [Shreiber-linux-x64.deb](https://github.com/MeilichM/Shreiber/releases/latest/download/Shreiber-linux-x64.deb) |

The first time you open it, pick a speech model to download (once). Start with the small one,
Whisper-turbo (575 MB), and add others any time from the **Model** menu. The biggest ones
(5.9 to 8.6 GB) are quick with a graphics card and slower without one.

Coming from 3Yiddish Desktop? It's the same app, renamed. Just update: everything carries over.

<details>
<summary><b>Windows</b> says "Windows protected your PC"</summary>

Shreiber has no paid certificate. Click **More info**, then **Run anyway**.
</details>

<details>
<summary><b>Mac</b> won't open it, or keeps asking for permissions</summary>

Shreiber has no paid Apple certificate. Drag it into **Applications** and open it once. Then go
to **System Settings → Privacy & Security** and click **Open Anyway**.

If it says the app "is damaged", it isn't. Paste this into **Terminal**:

```sh
xattr -dr com.apple.quarantine /Applications/Shreiber.app
```

If push-to-talk keeps opening System Settings after updating from 3Yiddish Desktop 0.7.2 or
older, quit Shreiber, run this, then open it and allow both permissions again:

```sh
tccutil reset Accessibility com.threeyiddish.desktop; tccutil reset Microphone com.threeyiddish.desktop
```
</details>

<details>
<summary><b>Linux</b>: how to install</summary>

- **AppImage:** `chmod +x Shreiber-linux-x64.AppImage && ./Shreiber-linux-x64.AppImage`
- **.deb:** `sudo apt install ./Shreiber-linux-x64.deb`
</details>

## Use it

Click the mic or hold **Space**, and talk. Click the text to copy it. For a recording you
already have, click **+**, drag it in, or paste it.

<p align="center"><img src="assets/readme/desktop-transcribe-light.png" alt="The same screen in light mode" width="640"></p>

The buttons at the top switch the model and choose between CPU and GPU.

## Type Yiddish anywhere

Hold **F9** in any program, speak, and let go. The Yiddish is typed where your cursor is.
Change the key or turn it off in **Settings**. On a Mac, allow the microphone and
Accessibility when asked.

![Settings: push-to-talk, models, history](assets/readme/desktop-settings-dark.png)

<details>
<summary><b>Linux</b>: push-to-talk on Wayland</summary>

- Install `wtype` (types the words) and `gtk-layer-shell` (shows the pill; already included in
  the AppImage and .deb).
- KDE and GNOME 48+ ask you to confirm the key the first time.
- **Hyprland** takes it from its config, e.g. `~/.config/hypr/hyprland.conf`:

  ```
  bind = , F9, global, com.threeyiddish.desktop:push-to-talk
  ```

  or with a Lua config (Omarchy), in `~/.config/hypr/bindings.lua`:

  ```lua
  local shreiber = hl.dsp.global("com.threeyiddish.desktop:push-to-talk")
  o.bind_hold("F9", "Shreiber: start talking", function() hl.dispatch(shreiber) end,
    "Shreiber: stop talking", function() hl.dispatch(shreiber) end)
  ```
</details>

## Private by design

Your recordings and their text stay on your computer. Shreiber only goes online to download a
speech model and to check for updates, and neither sends anything about you.

The one exception is **Contribute**, which is **off unless you turn it on**. It sends the
sentences you record and correct to the 3Yiddish project, to improve its models. While it's
on, it also sends everything you transcribe from then on: recordings, text, and technical
facts like versions and timings. No name is required and no computer ID is sent. Turn it off
in Settings at any time.

<p align="center"><img src="assets/readme/desktop-contribute-light.png" alt="Contribute: say it, fix what it heard, send" width="640"></p>

## How good is it?

About **8.3 words in 100 wrong** on natural heimish speech: the most accurate free option we
tested. Paid online services still do better. See the [benchmark](BENCHMARK.md).

## Built on 3Yiddish

Shreiber stands on the work of **[TripleU613](https://gitlab.com/TripleU613)** and his
[3Yiddish](https://gitlab.com/TripleU613/3Yiddish) project. The speech models, the engine
that runs them and almost everything that makes Shreiber understand Yiddish come from there.
Shreiber started as a desktop app for 3Yiddish and is now its own app, focused on one thing:
a private, free, on-device desktop experience. The 3Yiddish project goes its own way, with
a terminal app and more.

The full list of what Shreiber is built on, with each part's license, is in [NOTICE](NOTICE).

## Build it yourself

You need Rust, Node.js 20+, CMake and a C++ compiler.

```sh
cd desktop
npm install
npm run tauri build
```

More in [desktop/README.md](desktop/README.md) and [CONTRIBUTING.md](CONTRIBUTING.md).

## License

[PolyForm Noncommercial 1.0.0](LICENSE): use it, share it, change it. **Don't sell it.**
The speech models and some other parts have their own terms (see [NOTICE](NOTICE)).
