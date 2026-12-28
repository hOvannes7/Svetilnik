<p align="center">
  <img src="assets/banner.svg" alt="Svetilnik — keeper of purity and sobriety" width="820">
</p>

<p align="center">
  <b>English</b> · <a href="README.md">Русский</a>
</p>

<p align="center">
  <a href="https://www.rust-lang.org/"><img alt="Rust" src="https://img.shields.io/badge/Rust-2021-orange?logo=rust&logoColor=white"></a>
  <a href="https://github.com/emilk/egui"><img alt="egui" src="https://img.shields.io/badge/UI-egui%200.27-ffb44a"></a>
  <a href="LICENSE"><img alt="MIT" src="https://img.shields.io/badge/license-MIT-2ea44f"></a>
  <img alt="Windows, Linux, macOS" src="https://img.shields.io/badge/platform-Windows%20%7C%20Linux%20%7C%20macOS-4c6ef5">
  <img alt="offline" src="https://img.shields.io/badge/offline-no%20telemetry-2ea44f">
  <img alt="5 languages" src="https://img.shields.io/badge/languages-5-8e7cc3">
</p>

<p align="center"><em>A personal calendar of purity with a Christian spirit</em></p>

---

> "Watch and pray, that ye enter not into temptation: the spirit indeed is willing, but the flesh is weak."
> — Matthew 26:41

**Svetilnik** is a desktop app for anyone who wants to see their relapses honestly and not face the urge alone. It is not a "success tracker" and not another reminder: it is a quiet journal with a calendar, trigger notes, and a first-aid tab for the hardest moments.

Nothing leaves your computer: no accounts, no cloud, no telemetry. Everything lives in a single encrypted file on your machine.

The interface and the devotional texts are available in five languages: Russian, English, Armenian, Greek, and Chinese.

## Screenshots

<p align="center">
  <img src="assets/screenshots/en/calendar.png" alt="Calendar" width="48%">
  <img src="assets/screenshots/en/emergency.png" alt="First aid" width="48%">
</p>

<p align="center">
  <img src="assets/screenshots/en/journal.png" alt="Journal" width="48%">
  <img src="assets/screenshots/en/settings.png" alt="Settings" width="48%">
</p>

## Features

| Section | What it does |
| --- | --- |
| **Calendar** | A month grid: relapses are red, today is underlined. Pick a date to open the day card. |
| **Day card** | The trigger and a note: what you felt, what set it off, and what would help next time. |
| **First aid** | 4–7–8 breathing with a timer, prayers, 5–4–3–2–1 grounding, an action checklist, and an "I made it" button. |
| **Journal** | Current and best clean streaks, total relapses and wins, all entries in one list. |
| **Five languages** | Русский, English, Հայերեն, Ελληνικά, 中文. Switch them in Settings; the choice is saved. |
| **Settings** | Light and dark themes, language, password change, journal wipe. |
| **Protection** | Password login, AES-256-GCM, Argon2id key derivation, atomic file writes. |

## How it works

1. On first launch you choose a password. It becomes the encryption key and is never stored — remember it.
2. In the calendar you mark a relapse and write down what led to it. This is not a verdict; it is data for reflection.
3. When the urge hits, open **First aid**: breathe, pray, shift your attention, do one item from the list.
4. Once a week, look at the journal: where the relapses were, which triggers repeat, which streak was the best.

## Security

- **Argon2id**, 19 MiB of memory, 2 iterations, a 32-byte key.
- **AES-256-GCM**, a new 96-bit nonce for every save.
- Atomic writes: a temporary file first, then a rename.
- The password is not stored in the file or in the settings.
- There are no network requests — the app has nowhere to send your data.

| OS | Vault path |
|---|---|
| Windows | `%APPDATA%\svetilnik\vault.dat` |
| Linux | `~/.local/share/svetilnik/vault.dat` |
| macOS | `~/Library/Application Support/svetilnik/vault.dat` |

**What is protected.** The file at rest: if the laptop is stolen or the vault reaches another user, there is only ciphertext without the password.

**What is not protected.** A compromised machine, a keylogger, screen capture, a weak password, or an unlocked session. If an attacker is already inside the system, the app cannot help — no local journal can.

**The password cannot be recovered.** That is not a bug but a property: there is no backdoor, no security question, and no server that could reset access.

## Keyboard shortcuts

| Shortcut | Action |
|---|---|
| `Ctrl+1` … `Ctrl+4` | Switch tabs |
| `Ctrl+E` | First aid |
| `Ctrl+L` | Lock the vault |
| `Ctrl+Q` | Save and quit |
| `Enter` | Log in on the password screen |

Text fields support the usual `Ctrl+A`, `Ctrl+C`, `Ctrl+X`, `Ctrl+V`.

## Installation

You do not have to build anything. A ready-made `svetilnik.exe` for Windows 10/11 x64 is available under **Releases**: download, unpack, and run. Rust is not required on the user's machine, and there is no installer.

The executable is not code-signed, so SmartScreen may warn you: "More info" → "Run anyway".

**Portable mode.** Keep the vault next to the app or on a USB drive:

```powershell
svetilnik.exe --data D:\Svetilnik\vault.dat
```

If the file does not exist, it is created on the first save.

## Building

You need a stable Rust toolchain via [rustup](https://rustup.rs). The project has been built and tested on Windows 11; Linux and macOS build from the same sources.

### Windows

```powershell
winget install Rustlang.Rustup
cargo build --release
```

If Visual Studio Build Tools are not installed, use the GNU toolchain:

```powershell
rustup toolchain install stable-x86_64-pc-windows-gnu
rustup default stable-x86_64-pc-windows-gnu
winget install BrechtSanders.WinLibs.POSIX.UCRT -e
# add ...\WinLibs\...\mingw64\bin to PATH
cargo build --release
```

### Linux

```bash
sudo apt install build-essential pkg-config libx11-dev libxi-dev \
  libxkbcommon-dev libwayland-dev libgl1-mesa-dev
cargo build --release
```

### macOS

```bash
xcode-select --install
cargo build --release
```

The binary appears at `target/release/svetilnik` (`svetilnik.exe` on Windows).

## Architecture

```text
src/
├── main.rs      — entry point, --data parsing, window
├── app.rs       — app screens and state
├── theme.rs     — palette, typography and design tokens
├── widgets.rs   — buttons, inputs, icons, lantern illustration
├── crypto.rs    — Argon2id + AES-256-GCM, vault format
├── model.rs     — data model, language, streak statistics
└── i18n.rs      — five languages: UI, quotes, prayers, exercises
assets/
├── banner.svg
├── fonts/       — Golos Text, Literata, Noto Sans, Noto Sans Armenian, Noto Sans SC (OFL)
└── screenshots/
```

Golos Text (UI), Literata (scripture and prayers) and Noto Sans (Armenian, Greek, Chinese) are embedded into the binary, so all five languages work without installing extra system fonts.

Vault format:

```text
SVTL | version 1 | salt 16 B | nonce 12 B | ciphertext
```

| Crate | Role |
|---|---|
| `eframe` / `egui` | window and UI |
| `aes-gcm` | vault encryption |
| `argon2` | key derivation from the password |
| `serde` / `serde_json` | data serialization |
| `chrono` | dates, calendar, streaks |
| `rand` | salt and nonce |
| `dirs` | platform data directory |

## FAQ

**Does the user need Rust?** No. Rust is only needed to build from source; the ready-made exe runs on its own.

**Can the password be recovered?** No. The key is derived from the password only and is never stored.

**Can I move my data?** Yes. Close the app and copy `vault.dat` to the new device. You will need the same password.

**Can I sync it through the cloud?** Technically yes, the file is encrypted. But password strength becomes critical, and nothing resolves version conflicts.

**How do I change the language?** In Settings, under Appearance. The choice is stored in the vault; a small `svetilnik.lang` file sits next to it so the login screen uses the selected language too.

**Does it cure addiction?** No. The app helps you keep a journal and get through acute moments, but it does not replace a doctor or therapist.

## Contributing

Issues and pull requests are welcome. Before a PR, please run:

```bash
cargo fmt
cargo clippy --all-targets
cargo build --release
```

Do not commit `vault.dat`, passwords, or personal notes. Report vulnerabilities according to [SECURITY.md](SECURITY.md), not in a public issue. See [CONTRIBUTING.md](CONTRIBUTING.md) for details.

## License

MIT. See [LICENSE](LICENSE).

Golos Text, Literata, Noto Sans, Noto Sans Armenian, and Noto Sans SC are distributed under the SIL Open Font License 1.1; license texts are in [assets/fonts/](assets/fonts/).

Scripture quotations: Russian — Synodal Translation, English — King James Version, Chinese — Chinese Union Version; Armenian and Greek — texts from [Azbyka.ru](https://azbyka.ru/biblia/?am) (Armenian translation and Greek TGV).

<br>

<p align="center">
  <sub>"Create in me a clean heart, O God; and renew a right spirit within me." — Psalm 51:10</sub>
</p>
