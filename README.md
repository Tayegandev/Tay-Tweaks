# Tay Tweaks v9.0.2

**Windows Optimization & Gaming Utility**

Tay Tweaks v9 is a refinement of the original v8 PowerShell/WinForms application. It keeps the existing navigation, tools, tweak catalogue, presets, monitoring and rollback workflow while improving the Tweaks page layout and confirmation experience.

## Features retained from v8

- Gaming, Windows, privacy, Explorer and input tweaks
- Existing quick presets and per-tweak apply reporting
- CPU, RAM and GPU monitoring
- Game priority controls
- Cleanup, diagnostics and network utilities
- Theme selection, logs, registry snapshots and Undo
- GitHub update-check infrastructure

## v9.0.2 fixes

- Reworked CPU and RAM monitoring to use native Windows system APIs first, with performance-counter fallbacks.
- Added a Windows GPU Engine WMI provider path and a legacy performance-counter fallback.
- GPU monitoring now reports unsupported driver/provider support explicitly instead of presenting fabricated values.
- CPU and RAM readings no longer depend on Performance Counter registration being healthy.

## v9 improvements

- Responsive three-column tweak cards with thin borders and clearer descriptions
- Live tweak search and category filtering
- Existing tweak IDs and saved selection compatibility preserved
- Optional Windows System Restore point instead of making it a hard requirement
- Registry snapshot remains automatic before applying changes
- Restore-point failure can be bypassed only after a clear confirmation
- Theme-matched confirmation and output windows that follow the selected app palette
- Stabilized custom minimize/maximize behavior with saved restore bounds, monitor working-area handling and reduced duplicate resize passes
- Undo reports individual registry restore failures instead of silently hiding them
- PowerShell remains the main application language to avoid adding a runtime or unnecessary dependencies

## Build

On Windows PowerShell:

```powershell
Set-ExecutionPolicy -Scope Process Bypass
.\Build-TayTweaks-EXE.ps1
```

The build script installs/imports PS2EXE when needed and packages the app as an elevated Windows executable.

## Safety notes

- A registry snapshot is created before a tweak batch is applied.
- A Windows restore point is optional because System Protection and restore-point availability vary by Windows edition and configuration.
- Every selected tweak is applied and reported individually; failed tweaks are rolled back where possible.
- No tweak guarantees higher FPS or lower latency. Review each setting before applying it.

## Development

The v9 refinement branch is based on the original v8.1.1 source. It is not the rejected Rust/egui replacement.
