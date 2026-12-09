# VoiceType

Cross-platform Tauri 2 / Rust floating voice dictation prototype. It records microphone audio, uses a locally installed whisper.cpp CLI and model for transcription, and attempts to paste the result into the selected text field after recording.

## Quick start

Install Node.js 22, Rust, Tauri 2 prerequisites, whisper.cpp (`whisper-cli`) and a GGML model. Set `VOICETYPE_MODEL` to the absolute path of the model, ensure `whisper-cli` is on `PATH`, then run:

```bash
npm install
npm run tauri dev
```

The floating microphone has a start/stop toggle. Select a target text field before recording; after stopping, the app attempts to paste the transcript.

## Desktop builds

GitHub Actions runs on pushes to `main` and manually using the **Desktop installers** workflow. It builds Windows MSI/NSIS, macOS DMG and Linux DEB/AppImage bundles. Download generated bundles from the Actions run artifacts.

## Prototype limitations

- The installer does **not** contain whisper.cpp or a speech model. Install both separately.
- Only f32 microphone formats are supported at present.
- Paste is simulated and may fail when operating system permissions or Wayland restrictions prevent global keyboard input.
- Fixed floating-window coordinates; not adaptive to all monitor layouts.
- No tray, global hotkey, code signing, automatic updates or clipboard restoration.
- Microphone, text-focus handling and installers are not yet verified on all operating systems.

Not a production-ready release.