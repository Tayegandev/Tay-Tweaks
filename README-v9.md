# TayTweaks v9 — Rust UI

A redesigned Windows 10/11 desktop interface for the existing TayTweaks v9 tweak catalog.

## What's new
- Native Rust/egui desktop UI with a responsive three-column tweak-card grid.
- Rounded cards, thin borders, search and category filtering.
- Centered, readable confirmation windows with clear Yes/No actions.
- Restore points are optional. Registry snapshots are still saved automatically for the Undo workflow.
- The UI starts immediately and loads the tweak catalog in the background.
- Existing PowerShell tweak definitions and per-tweak rollback behavior are retained through a small CLI bridge.

## Build
Requires Rust stable and Windows 10/11.

```powershell
cargo build --release
```

The executable and its companion files must be kept together:
- `taytweaks.exe`
- `TayTweaks.ps1`
- `TayTweaks.ico`

The executable requests Administrator permission because some existing tweaks write machine-wide policy values. The optional restore point is not required to use the application.

## Safety notes
- A registry snapshot is saved before each apply session and can be restored with **Undo last session**.
- If a selected tweak fails, that tweak is rolled back individually and the result is reported.
- Restore point creation is opt-in. If enabled and Windows cannot create one, the apply operation is cancelled.
- Some policies are edition/build dependent. A successful registry write does not guarantee Windows honors the setting.
- No tweak guarantees higher FPS or lower latency. Review descriptions and select only settings you understand.

Logs and backup files are stored under `%ProgramData%\TayTweaks`.
