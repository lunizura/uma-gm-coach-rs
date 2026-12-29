# Uma GM Coach (Rust Native Windows Overlay)

[![CI](https://github.com/lunizura/uma-gm-coach-rs/actions/workflows/ci.yml/badge.svg)](https://github.com/lunizura/uma-gm-coach-rs/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/lunizura/uma-gm-coach-rs)](https://github.com/lunizura/uma-gm-coach-rs/releases)
[![License: MIT](https://img.shields.io/badge/License-MIT-green.svg)](LICENSE)

A fast, **100% read-only** native Rust desktop companion & floating overlay for **Umamusume: Pretty Derby Global** (*Grandmasters: Legacies Immortal*, Dec 2026 – Apr 2027 meta).

<p align="center">
  <img src="docs/showcase.png" alt="Uma GM Coach native Rust Windows overlay UI" width="95%" />
</p>

- **Zero external installs on Windows:** Uses built-in Win32 GDI capture (`PrintWindow` with `BitBlt` fallback) and Windows 10/11 WinRT `OcrEngine`.
- **100% read-only & safe:** Only takes window screenshots like your eyes do. Never reads game memory, injects DLLs, or sends mouse/keyboard inputs.
- **Covers everything:** Live Training Turns & 8-Slot Insight Tree, Exact Datamined Training Gain Calculator, Exact Cygames Race Physics & Stamina / Debuff Survival Calculator, Support Card Efficiency Comparator & Auto-Deck Builder (HL4→0 Hint Pruning + CM Debuffer Mode), Projected Career Stats & Rainbow Odds, Umas & Evolved Skills, Veteran Parents & Spark Looping Math, Dialogue Events, SP/Skill Shop Calculator, PvP/Glue Benchmarks, and live ROI Calibration.

## What's New in v0.3.0 (Exact Race Physics & CM Debuffer Mode)

- **Exact Cygames Race Physics & Stamina / Debuff Survival Calculator (`Tab 6: PvP & Glue Check`):** Implements the `umamusu.wiki/Game:Mechanics` equations fed live by your current run stats, running style, and mood — Wit skill proc %, Rushed (Kakari) % (with Restraint `-3%`), `MaxHP`, Guts Spurt drain multiplier, `>1200` Stamina Limit Break speed bonus (`≥2101m`), `>1200` Conserve Power accel bonus, downhill HP savings, enemy HP & speed-debuff lengths lost, and Clean / Rushed / vs-Debuffs required raw Stamina. Includes a **Sync Target Track** button and `debuff_med` / `debuff_long` targets in the PvP calendar.
- **Full CM Debuffer Mode (48 Datamined Cards & `CardType::Pal`):** Added `CardType::Pal`, 8 datamined debuffer support cards (40 → 48 cards total, with 2LB welfare overrides for `rice_stam_ssr` and `nature_wit_sr`), 5 debuffer/parent Umas (`tachyon`, `rudolf`, `nice_nature`, `wed_mayano`, `goldship_summer`), 11 debuffer skills, and Traps #13–#14 (`Top 14 UG & Debuffer Traps Quick-Check`).
- **Load Debuffer Preset & Debuffer-Aware Engine:** New **Load Debuffer Preset** button in `Tab 2` configures Grass Wonder + `564 Escapades` + `debuff_med` and borrows Gold City Speed (`Keen Eye`); `auto_build_deck` prevents same-character card/trainee conflicts, `calc_parent_odds` audits `564 Escapades`, and `evaluate_turn` prioritizes Blue Wisdom hint floods (`hint_ev = 28.0`) and warns during the finale never to evolve `Dominator` or buy extra Golds.

## What's New in v0.2.0 (Exact Datamined Math Engine)

- **40-Card Exact Per-LB (`0LB..MLB`) Database:** Replaced heuristic card power ratings with exact `master.mdb` per-limit-break stats across all 40 cards (`FB`, `TE`, `MoodEff`, `SPrio`, `Stat/SP Bonus`, `Init Bond`, `Race Bonus`, `Hint Lv/Freq`, `Wit Rec`, `Energy Disc`, `Fail Prot`, and event totals), including manual overrides for conditional uniques (Ramonu, Maruzensky Speed, Oguri Wit, Bourbon Wit, Sirius Wit) and 2LB-locked welfares (Haru Urara, Katsuragi, Kris Guts).
- **Exact Cygames + Grandmasters Training Gain Calculator:** Collapsible Live Coach simulator with 1-click **Apply to Turn Row** implementing multiplicative Friendship Bonus, additive TE/MoodEff (including bonded off-specialty bonuses), `1 + 0.05×N` headcount scaling, the pure `100` stat cap, GM Fragment/Crystal + Goddess Insight Red Bonus ordering, separate `>1200` halving, **Blue Wisdom** 2× double-dip, **Yellow Wisdom** all-rainbow override, **Red Wisdom** Lv6 tables, and a calibrated quadratic failure% model (with Practice Perfect/Poor).
- **Exact `2ⁿ` Subset-Combinatorics Card EV & Career Projections:** New **Support Card Efficiency Comparator** (with *Owned Only*, *Force MLB*, and type filters, plus `0LB → MLB` cliff preview) and **Projected Career Stats & Rainbow Odds** panel (`1+` / `2+` rainbow collision odds, projected raw/effective stats, net energy, and estimated rests).
- **Upgraded Auto-Deck Builder, Turn EV & Compact HUD:** Type-cap-aware greedy EV deck selection (using single-LB fast evaluation), tiered Normal/Severe failure costs & `GM_BASE_ENERGY` in Turn EV, Active Wisdom HUD pill (`F11`), extended Custom Card stat inputs, and separate **SR vs SSR Level-to-LB OCR** (`Lv 45/45` SR → `MLB` vs `Lv 45/50` SSR → `LB3`).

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

## Pro Knowledge Base & F2P Guides (`docs/knowledge/`)

See the [**Knowledge Base Index (`docs/knowledge/README.md`)**](docs/knowledge/README.md) for quick navigation and the verified codebase discrepancy backlog:

- [**01 — Umalator Race Mechanics & Simulator Blueprint**](docs/knowledge/01-umalator-race-mechanics.md) — Position Keep, Spot Struggle, Dueling, accel overlap math, exact slope/downhill physics, `Rushed`, `SLB`, `Conserve Power`, `564` dilution, and `dt = 1/15 s` Rust design.
- [**02 — Skill Scoring, SP Efficiency & Live Shop OCR Spec**](docs/knowledge/02-skill-scoring-and-sp-efficiency.md) — SP-to-Lengths math, Hint/`Fast Learner` discounts, `○` vs `◎` vs Gold efficiency, 2nd-Anni Evos & `DO NOT EVOLVE` traps, Ramonu buying sequence, and OCR + 0/1 knapsack spec.
- [**03 — Pro GM Macro, Decision Theory & `master.mdb` Sync**](docs/knowledge/03-pro-gm-macro-and-decision-theory.md) — Bellman lookahead vs 1-turn EV, 8-slot Insight Tree manipulation, Energy/Gamble break-even fail%, `SPrio`/`RB` cliffs, `HL4→HL0` Hint Pruning, and `master.mdb` sync architecture.
- [**04 — Limited Roster & Budget / F2P Playbook**](docs/knowledge/04-limited-roster-and-budget-f2p-playbook.md) — `Progenitors` borrow decision tree, `0–2LB` SSR vs `MLB SR` cliffs, 2LB welfares, 14 accessible CM/LoH Umas + Pink Spark Dirt patching, `564` SR debuffer comps, parent bootstrapping & carat roadmap.
- [**05 — Upcoming Global Meta Roadmap (CM24–26, LoH & L'Arc)**](docs/knowledge/05-upcoming-global-meta-cm24-loh-larc.md) — CM23 recap, CM24 Aries (Kyoto 3200m), LoH #1/#2 12-runner scoring, CM25/CM26 Mile & Dirt Mile, and Dec 2026 – Apr 2027 banner + Project L'Arc guide.

