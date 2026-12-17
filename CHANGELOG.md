# Tay Tweaks — Changelog

## v9.0.2 — Usage monitoring reliability
- CPU usage now uses the native Windows `GetSystemTimes` API, with the Processor performance counter as a fallback.
- RAM usage now uses `GlobalMemoryStatusEx`, with the Memory performance counter as a fallback.
- GPU usage now checks the Windows GPU Engine WMI provider first and falls back to GPU Engine performance counters.
- GPU values are marked unavailable when the installed driver does not expose a supported provider; no synthetic percentages are displayed.
- Corrected GPU aggregation to use the busiest 3D engine rather than summing every engine instance.
- Added diagnostic logging for monitoring initialization and read failures.


## v9.0.1 — UI stability patch
- Confirmation and output windows inherit the selected app theme.
- Custom maximize/restore uses the monitor working area and remembers the prior window bounds.
- Minimize/restore avoids applying rounded window regions while minimized.
- Removed duplicate resize-driven dashboard layout work to reduce random flicker and clipping.


## v9.0.0 — Development

### UI and workflow
- Preserved the original v8 PowerShell/WinForms application shell and navigation.
- Reworked the Tweaks page into a responsive three-column rounded card layout with subtle theme-aware borders and hover feedback.
- Added live search and category filters.
- Kept the existing tweak catalogue, IDs, presets and saved selection compatibility.
- Added 40 optional Universal / Extra Tweaks, all unchecked by default and kept out of the performance presets.
- Added Process Lowering with the existing Store-app background policy plus three new opt-in policies, process-priority controls, Startup Apps, Task Manager and CPU/RAM reporting.
- Added Apply All and Clear All controls; Apply All uses the same confirmation, registry snapshot and rollback path.
- Added a centered custom confirmation dialog with a subtle fade-in.
- Made Windows System Restore point creation optional.
- Kept the registry snapshot as the automatic rollback baseline.
- Added an explicit confirmation if a requested restore point cannot be created.
- Improved Undo reporting so registry restoration failures are visible.

### Build
- Updated executable version metadata to 9.0.0.0.
- Added a PowerShell parser validation step to the Windows build workflow.
- Kept PowerShell/WinForms as the main implementation to avoid unnecessary dependencies.

## v8.1.1 — Previous baseline
- Original Tay Tweaks shell, navigation and WinForms implementation.
- Existing tweak catalogue, quick presets and per-tweak application reporting.
- CPU, RAM and GPU monitoring.
- Registry snapshot, rollback, logging and utility pages.
