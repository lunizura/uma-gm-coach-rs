# Uma GM Coach (Rust Native Windows Overlay)

A fast, **100% read-only** native Rust desktop companion & floating overlay for **Umamusume: Pretty Derby Global** (*Grandmasters: Legacies Immortal*, Dec 2026 – Apr 2027 meta).

- **Zero external installs on Windows:** Uses built-in Win32 GDI capture (`PrintWindow` with `BitBlt` fallback) and Windows 10/11 WinRT `OcrEngine`.
- **100% read-only & safe:** Only takes window screenshots like your eyes do. Never reads game memory, injects DLLs, or sends mouse/keyboard inputs.
- **Covers everything:** Live Training Turns & 8-Slot Insight Tree, Support Cards & Auto-Deck Builder (HL4→0 Hint Pruning), Umas & Evolved Skills, Veteran Parents & Spark Looping Math, Dialogue Events, SP/Skill Shop Calculator, PvP/Glue Benchmarks, and live ROI Calibration.

## Quick Start (Windows 10/11)

1. Copy `dist/uma_gm_coach.exe` to any folder on your Windows PC and double-click it. *(Windows SmartScreen may show an "Unknown publisher" prompt for unsigned local binaries — click **More info → Run anyway** if you trust your build.)*
2. Make sure the **English (United States)** Windows OCR language pack is enabled (installed by default on most English Windows PCs).
3. Launch Umamusume on Steam / DMM / Google Play Games (windowed or borderless windowed recommended).
4. In **Uma GM Coach**, pick the Umamusume window from the top dropdown (marked `★`).
5. Open **`7. Calibration`**, choose **`Steam Landscape 16:9 Preset`** (or **`Portrait 9:16 Preset`**), click **`Capture Frame (F8)`**, and drag the sliders once so the colored boxes line up tightly over your Shard Bar, Energy Bar, Stats, Fail %, and Event Title. Click **`Save ROIs`**.
6. Press **`F11`** to snap into the narrow **Compact Floating HUD** (`370px`, always on top) next to your game!

## Global Hotkeys

| Key | Action |
| :--- | :--- |
| **`F8`** | Scan live Training screen / Event Dialogue (auto-updates 8-Slot Shards, Energy, Mood, Stats, Fail %, Event popup) |
| **`F9`** | Scan a Support Card screen (shows tier, pull verdict, and 1-click **Save as Owned (LB)**) |
| **`F10`** | Scan a Trainee Uma screen (shows Evolved Skills, schedule alerts, and 1-click **Set Active Trainee**) |
| **`F11`** | Toggle **Compact Floating HUD** ↔ **Full 7-Tab Planner** |

You can also **drag & drop any PNG/JPG screenshot** onto the app window to scan or calibrate offline.

## Saved Data

All owned cards, Limit Breaks, saved parents, active run state, skills, and ROI boxes save to `uma_gm_coach_profile.json` next to `uma_gm_coach.exe` whenever you click **Save** (or apply actions).

## Building From Source (Windows or Linux)

- On Windows (native MSVC): run `build_windows.bat`.
- From Linux (cross-compile):
  ```bash
  rustup target add x86_64-pc-windows-gnu
  cargo test --no-default-features
  cargo build --release --target x86_64-pc-windows-gnu
  ```
