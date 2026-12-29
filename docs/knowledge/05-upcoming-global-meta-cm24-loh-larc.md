# Upcoming Global Meta Roadmap: CM23 → CM24 → LoH #1–#2 → CM25–#26 → Project L'Arc (Dec 2026 – Mid 2027)

> **Scope & Snapshot Date:** Compiled **December 29, 2026** for [`uma-gm-coach-rs`](file:///home/antigravity/uma-gm-coach-rs/src/data/mod.rs) (Umamusume: Pretty Derby Global, *Grandmasters: Legacies Immortal* era). Global runs on JP event order at **~1.4× JP's original pacing** (median JP→Global lag **1,476 days** as of Dec 27, 2026, per [UmamusumeDB](https://umamusumedb.com/global-release-schedule/)). Dates labeled **Confirmed** come from official/tracked Global schedules; dates labeled **Projected** are unofficial estimates from JP precedent and Global acceleration.

---

## Executive Event Timeline

| Event | Global Window | JP Historical | Venue & Conditions | Format / Key Meta Shift |
| :--- | :--- | :--- | :--- | :--- |
| **CM #23 · Pisces Cup 2** | **Dec 18–24, 2026** *(Ended)* | Mar 2023 | Nakayama 2000m · Turf · Inner · Right · Spring / Sunny / Firm | 9-runner CM · Front/Runaway & `NY Kitasan` dominated |
| **CM #24 · Aries Cup** | **Jan 7–13, 2027** *(League sel. Jan 4–5)* **(Confirmed)** | Apr 2023 | Kyoto 3200m · Turf · Outer · Right · Spring / Sunny / Firm | 9-runner CM · *Tenno Sho (Spring)* · Brutal Stamina check, straight spurt, `564` debuffers |
| **LoH #1 · Debut** | **~Jan 23, 2027** *(Projected)* | May 12–21, 2023 | Tokyo 2400m · Turf · Left · Spring / Day · *Random weather/going* | **12-runner LoH** (6 players + 6 NPCs) · Consistency > high-roll; **0 debuffers** |
| **CM #25 · #1 Mile** | **~Feb 19, 2027** *(Projected)* | Jun 2023 *(Spring/Rainy/Heavy)* | Tokyo 1600m · Turf · Left · *Conditions TBA* | 9-runner CM · 8m corner into 525m final straight; `Encroaching Shadow` + `High Voltage` |
| **LoH #2 · Sprint** | **~Mar 2027** *(Projected)* | Jul 13–22, 2023 | Nakayama 1200m · Turf · Outer · Right · Summer / Day · *Random weather/going* | **12-runner LoH** · `0–200m` downhill, `310m` straight; Guts/Front/Pace thrive; `HV` N/A |
| **CM #26 · #1 Dirt** | **~Apr 4, 2027** *(Projected)* | Aug 2023 *(Summer/Sunny/Firm)* | Funabashi 1600m · Dirt · Left · *Conditions TBA* | 9-runner CM · Flat track, Turn-3 spurt (`225m` to straight); `Copano Rickey` + `High Voltage` |
| **Project L'Arc Launch** | **~Late Mar – Apr 29, 2027** *(Projected)* | Aug 24, 2023 | Longchamp 2400m (Scenario Finale) | 6th scenario · Caps `1600/1600/1500/1500/1300`; Race Bonus crashes; `El Condor Pasa Spd` & `Mei Satake` |

> **Codebase alignment note:** Exact target metadata lives in [`TARGETS`](file:///home/antigravity/uma-gm-coach-rs/src/data/mod.rs#L931-L942) and [`course_preset_for_target`](file:///home/antigravity/uma-gm-coach-rs/src/core/race.rs#L169-L179). Several preset `downhill_m` values in `race.rs` diverge from GameTora course data — all discrepancies are explicitly flagged in Sections 1–3 and summarized in Section 4.4.

---

## 1. CM23 Pisces Recap & CM24 Aries Cup (Kyoto 3200m Turf Long)

### 1.1 CM23 Pisces Cup 2 Recap (Nakayama 2000m · Turf · Inner)

CM23 (Dec 18–24, 2026) was Global's first Grandmasters Champions Meeting and established the structural playbook for the scenario.

**Course Geometry ([GameTora Nakayama](https://gametora.com/umamusume/racetracks/nakayama), Course `10504`):**
- Phases: Early `0–333m` · Mid `333–1333m` · Late `1333–1667m` · Last Spurt `1667–2000m` (`Position Keep` ends `833m`).
- Key segments: C1 `375–625m` · C2 `625–875m` · Backstretch `875–1200m` · C3 `1200–1450m` · Final Corner C4 `1450–1690m` · **Final Straight `310m`** (`1690–2000m`).
- Slopes: Uphill `+2%` `125–235m` · Uphill `+1.5%` `325–525m` · **Downhill `−1.5%` `625–1025m` (`400m` mid-race — matches `race.rs`!)** · Uphill `+2%` `1825–1935m`.

**Simulated Meta Standings (30M races, 22,756 teams, Firm/Sunny/Spring, Dec 17, 2026 — `uma.moe` / Hakuraku via [UmaGrid CM23](https://umagrid.gg/cm/23/)):**

| Tier | Uma (Outfit) | Style | Individual WR | Team WR | Sample | Why She Dominated / Key Lesson |
| :--- | :--- | :--- | :---: | :---: | :---: | :--- |
| **SS** | **Kitasan Black** (`Crane's Ambition`, NY) | Front | **24.1%** | 41.9% | 10,761 | *Current Speed* unique `Bring on the Banquet!` worked inside the accel zone & from top-3 (immune to single-Front denial) |
| **SS** | **Tokai Teio** (`Peak Joy`) | Pace | **19.5%** | 39.7% | 6,213 | Strong 2nd Anni evos + `Neck and Neck` / `Head-On` + `NSM!` |
| **S** | **Ines Fujin** (`Melt Your Heart`, Val.) | Front | **16.5%** | **47.6%** | 3,048 | Highest team WR in top-tier Front pairs (`FFD` / `FFP`) |
| **S** | **Narita Taishin** (`Difference Engineer`) | End | **16.1%** | 35.4% | 669 | High-ceiling counter if mid-race kept pace with Fronts |
| **S** | **Oguri Cap** (`Ashen Miracle`, Xmas) | Pace | **15.4%** | 33.5% | 5,899 | `Festive Miracle` + `Triple 7s` (caveat: `Divine Speed` 1.5% heal desync risk) |
| **S** | **Mihono Bourbon** (`CODE: ICING`, Val.) | Front | **13.2%** | 39.1% | 3,183 | Staple 2nd Front partner to push `Spot Struggle` & trigger `Angling` |
| **S** | **Silence Suzuka** (`Innocent Silence`) | Runaway | **13.1%** | 38.8% | 3,266 | Short `310m` straight made Runaway Ace / `A&S`-denier viable |

*(Note: [`TARGETS`](file:///home/antigravity/uma-gm-coach-rs/src/data/mod.rs#L932) records live `uma.moe` composition meta showing **FFD (2 Front + 1 Debuffer) = 56.0% WR**.)*

**Lessons Carried Forward from CM23 → CM24:**
1. **`>1000 Wit` + Downhill mode** turned `800` Stamina into `~700` Stamina safely on Nakayama 2000m (400m mid-race downhill) — **do NOT assume the same shortcut on Kyoto 3200m**, which only has `150m` of Phase-1 downhill!
2. **`Current Speed` uniques/skills** (`Bring on the Banquet!`, `Divine Speed`, `Shooting Star`) preserve full value inside acceleration phases because they shift instantaneous speed rather than only raising target speed.
3. **Runaway blockers** wrecked lone-Front lobbies in CM23 by denying `Angling & Scheming` (`1st`), which transitions into CM24 where Runaways die to 3200m stamina drain (`×3.5` Spot Struggle, `×7.7` Rushed!) unless specifically built as suicidal rabbits/blockers.
4. **Christmas Oguri `Divine Speed` trap**: Confirmed live — the `1.5%` heal attached to `Divine Speed` (at `>=50%` distance) can prematurely complete the 3-recovery trigger for `Festive Miracle` and desync her accel window.

---

### 1.2 CM24 Aries Cup Overview & Kyoto 3200m Track Geometry

- **Global Dates:** League Selection **Jan 4–5, 2027** → Round 1 **Jan 7–8, 2027** through **Jan 13, 2027** (**Confirmed**; exact start hour varies by timezone: Jan 7 UTC / Jan 8 01:00 MSK per [umamoe.ru](https://umamoe.ru/en/schedule) / `umamusume.gg` and [UmaGrid CM24](https://umagrid.gg/cm/24/)).
- **Venue & Conditions:** **Kyoto 3200m · Turf · Outer · Right-handed · Spring · Sunny · Firm · Afternoon** (*Tenno Sho (Spring)*).
- **Banner Timing Note:** `Sakura Laurel` is estimated to arrive around **Jan 5, 2027** (window Dec 28 – Jan 19, per [UmamusumeDB](https://umamusumedb.com/global-release-schedule/)) — leaving **~2 days** to train her before Round 1 if you pull her on launch!

**Exact Course Geometry ([GameTora Kyoto](https://gametora.com/umamusume/racetracks/kyoto), 3200m Turf Outer):**

```mermaid
flowchart LR
    S1["S1: 0–458m (Early ends 533m | Up +2% 208–308m, +1% 308–533m)"] --> C3A["C3 (Lap 1): 458–708m (Down -2% 533–683m = 150m)"]
    C3A --> C4A["C4 (Lap 1): 708–958m"]
    C4A --> S2["S2: 958–1450m (PK ends 1333m)"]
    S2 --> C12["C1+C2: 1450–1850m (Midpoint 1600m)"]
    C12 --> S3["S3 Backstretch: 1850–2300m (Spurt 2133m! | Up +2% 2050–2150m, +1% 2150–2375m)"]
    S3 --> C3B["C3 (Lap 2): 2300–2550m (Down -2% 2375–2525m = 150m)"]
    C3B --> C4B["C4 Final: 2550–2797m (Last Spurt 2667m)"]
    C4B --> S4["Final Straight: 2797–3200m (403m)"]
```

| Segment | Distance Range | Phase / Critical Mechanic |
| :--- | :--- | :--- |
| **Opening Leg (Phase 0)** | `0 – 533m` | `Uphill +2%` (`208–308m`), `Uphill +1%` (`308–533m`) — slows early separation for Fronts |
| **Middle Leg (Phase 1)** | `533 – 2133m` | **`Downhill −2%` `533–683m` (`150m` only!)** · `PK ends` `1333m` · Midpoint `1600m` (`World in Bloom` / `Ad Astra` / `Jade's Prosperity`) · `Uphill +2%` `2050–2150m` |
| **Late Race (Phase 2)** | `2133 – 2667m` | **Spurt opens `2133m` on Straight 3 (`1850–2300m`) AND inside `Uphill +1%` (`2150–2375m`)!** · `Downhill −2%` `2375–2525m` (`150m` *after* spurt start) · C3 `2300–2550m` · C4 `2550–2797m` |
| **Last Spurt (Phase 3)** | `2667 – 3200m` | Final straight `2797–3200m` (**`403m`** — long enough for Dueling / closing velocity!) |

> **⚠️ `src/core/race.rs` Discrepancy:** [`course_preset_for_target("cm24")`](file:///home/antigravity/uma-gm-coach-rs/src/core/race.rs#L172) sets `downhill_m = 300`, adding **both** the Phase-1 (`533–683m`) and Phase-2 (`2375–2525m`) 150m downhills into Phase-1 `drain1`. Because `2375–2525m` happens *inside Late Race* (when `hp_rate` is much higher and `guts_hp_mult` applies), treat `downhill_m = 150` as the conservative Phase-1 assumption until `race.rs` supports per-phase slopes!

### 1.3 Why `Straightaway Spurt`, `No Stopping Me!`, `Claw Forward`, and `Stamina Limit Break` Shine

1. **Why Straight-Line & Phase-Entry Accels Dominate (and Corner Accels Die):**
   - Late race / Spurt starts at **`2133m`** on the **backstretch straight (`1850–2300m`)** — **`167m` *before* Corner 3** and **`417m` *before* the Final Corner (`2550m`)**.
   - **End Closers:** **`Encroaching Shadow`** (**+4.2 L**, Gold) and **`Straightaway Spurt`** (**+2.2 L**, White) fire **instantaneously at `2133m`**! *(Compare vs `Moving Past, and Beyond` / `Let's Pump Some Iron!`, which cannot fire until `2300m` C3 — after acceleration is nearly finished!)*
   - **Late Surgers:** **`Claw Forward`** (**+4.8 L**, `94%` sim proc rate, costs small HP, pos `≥4th`!) + **`On Your Left!`** (**+1.9 L**, `94%` sim proc rate) trigger immediately at `2133m` — **this is why UmaGrid ranks Late Surger #1 overall on CM24**.
   - **Front Runners:** **`Victory Cheer!`** (OG Kitasan Black, **+1.3 L**, `71%` sim proc, top-2 backstretch) and **`Break It Down!`** (Ballroom Seiun Sky, **+1.0 L**, `71%` sim proc) are the **only** reliable Front instant-accels — `Angling & Scheming` fires too late (`2300m`).
   - **Pace Chasers:** **`Neck and Neck`** (**+1.5 L**, `91%` sim proc) + **`My True Strength`** (**+1.1 L**, `53%` sim proc, within `10m`/4L of lead) — or **`Beast Mode`** on `Narita Brian (Ravenous Wolf)` (2× stronger than `My True Strength`).
2. **Why `No Stopping Me!` / `Nimble Navigator` Shine (With Nuance):**
   - On a `3200m` straight opening, the pack compresses into the backstretch uphill (`2050–2375m`), creating **62–73% simulated activation rates** for `NSM!` / `NN` ([UmaGrid CM24](https://umagrid.gg/cm/24/)).
   - **Exact sim yield:** `NSM!` adds **`+0.8 L`** (Late/Pace, 63–73% proc) to **`+1.1 L`** (End, 62% proc); `Nimble Navigator` adds **`+0.6–0.8 L`**. Treat `NSM!`/`NN` as **strong secondary/gamble accel** stacked *on top of* `Claw Forward` / `Encroaching Shadow` / `Straightaway Spurt` — never as a solo win condition.
3. **Why `Highlander` & High Power (`1100–1200`) Matter:**
   - The spurt opens right inside the **`2050–2375m` uphill (`+2% → +1%`)**. Higher Power directly mitigates uphill speed loss during accel, and **`Highlander`** adds **`+0.7–1.2 L`** when it lands on the second uphill (~50% hit rate; first uphill is `208–533m` where it is wasted for Front/Pace).
4. **Why `Stamina Limit Break` (`>1200` Raw Stam, `≥2101m`) Is Huge on 3200m:**
   - Implemented in [`stamina_limit_break_bonus`](file:///home/antigravity/uma-gm-coach-rs/src/core/race.rs#L129-L143) (sourced from `umamusu.wiki/Game:Mechanics`): `sqrt(raw_stam − 1200) × 0.0085 × 1.5` m/s (maximum `1.5×` distance factor for `≥2601m`). Over Kyoto 3200m's `~49.6s` spurt (`1067m / ~21.5 m/s`):

| Raw Stamina | Distance Factor (3200m) | Bonus Speed (m/s) | Approx. Lengths Gained (`~49.6s` Spurt) |
| :---: | :---: | :---: | :---: |
| `≤ 1200` | — | `+0.0000` | `+0.00 L` |
| `1250` | `1.5×` | **`+0.0902`** | **`+1.79 L`** |
| `1300` | `1.5×` | **`+0.1275`** | **`+2.53 L`** |
| `1400` | `1.5×` | **`+0.1803`** | **`+3.58 L`** |

> **Patch Timing Verification:** In JP, Cygames rolled out the stamina-overcap speed duel bonus (`スタミナ勝負` / Stamina Limit Break) with the **2.5th Anniversary** update (alongside Project L'Arc). Check Global's active 2nd Anniversary patch notes on client launch before over-investing past `1200` solely for speed — **however, pushing `1200–1300` raw Stamina is still mandatory on CM24 for Rushed + debuffer survival regardless!**

---

### 1.4 CM24 Exact Stamina Targets (0G / 1G / 2G + Debuffs)

Computed directly using [`evaluate_race_physics`](file:///home/antigravity/uma-gm-coach-rs/src/core/race.rs#L191-L329) at **Kyoto 3200m Firm, `Spd 1500`, `Guts 800`, `Wit 1100`, `Long S`, `Great` mood**, with **fixed `raw_stats[1] <= 1200` (no `Stamina Limit Break` iteration loop)** and **true Phase-1 `downhill_m = 150m`** (conservative vs `race.rs`'s `300m` preset, which is only ~15–25 Stam lower at 2G). Each `Gold` = `+5.5%` HP, each `White` (`Divine Speed` counts as 1 White!) = `+1.5%` HP; debuffs model `Murmur` = `−3%`, white HP debuff (`Subdued`/`Flustered`) = `−1%`.

| Style | Golds | 0W Clean | 0W Rushed | `+1W (DS)` Clean | `+1W (DS)` Rushed | `+1W` + `1M + 2W` Debuff *(−5%, Rushed)* | `+1W` + `2M + 4W` Debuff *(−10%, Rushed)* |
| :--- | :---: | :---: | :---: | :---: | :---: | :---: | :---: |
| **Front**\* | `0G` | `1501` | `1672` | `1341` | `1510` | `2070` | `2691` |
| **Front**\* | `1G` | `1069` | `1150` | `997` | `1077` | `1457` | `2011` |
| **Front**\* | `2G` | `816` | `893` | `751` | `827` | `1054` | `1404` |
| **Pace** | `0G` | `1833` | `2022` | `1660` | `1847` | `2452` | `3124` |
| **Pace** | `1G` | `1224` | `1404` | `1135` | `1246` | `1789` | `2389` |
| **Pace** | `2G` | `938` | `1023` | `868` | `952` | `1197` | `1733` |
| **Late** | `0G` | `1574` | `1746` | `1419` | `1589` | `2132` | `2734` |
| **Late** | `1G` | `1114` | `1196` | `1045` | `1125` | `1537` | `2075` |
| **Late** | `2G` | `869` | `946` | `806` | `882` | `1102` | `1486` |
| **End** | `0G` | `1818` | `1992` | `1659` | `1831` | `2388` | `3007` |
| **End** | `1G` | `1258` | `1423` | `1158` | `1278` | `1778` | `2330` |
| **End** | `2G` | `977` | `1055` | `912` | `990` | `1230` | `1726` |

*\***Critical Front Runner caveat:** `race.rs` does **not** simulate **Spot Struggle** (which spikes Phase 0/1 HP drain dramatically whenever 2+ Fronts contest the lead — and Runaways burn `×3.5` normal / `×7.7` Rushed!). That is why competitive community guides require **more** Stamina on Fronts than the table above!*

**Practical Community Benchmarks (Cross-Checked: [UmaGrid CM24](https://umagrid.gg/cm/24/) · [MooMooCows](https://neouniver.se/moomoocows/guides/cm24-tennosho-spring) · JP Aries Note):**
- **Target Statline:** `Spd 1400–1500+ / Stam 1150–1300 / Pow 1100–1200 / Guts 800–1100 / Wit 1100` + **`Long S`**.
- **Rule of thumb per recovery (at `~800 Guts`):** `1 Gold ≈ 275 Stamina` · `1 White ≈ 75 Stamina`.
- **Style baselines (safe against light debuffs + Rushed):**
  - **Front Runner:** **`1200 Stam` + `2 Gold`** (mandatory for Spot Struggle; `2G + 2W` if double Stam-debuff room).
  - **Pace Chaser:** **`1200–1300 Stam` + `1G + 1–2W`** (or `~1000 Stam + 2 evolved Golds`, e.g., `Biwa Hayahide`!).
  - **Late Surger:** **`1100–1150 Stam` + `1G + 1W` (+ `DS`)** *(includes `Claw Forward`'s HP cost; `~1000` with `2G`)*.
  - **End Closer:** **`1150–1200 Stam` + `1G + 1W` (+ `DS`)** *(`~1000` with `2G`)*.
- **If facing `2×` dedicated Stamina Debuffers:** Aim for **`1200+ Stam` + `2G + 2W`** (per JP Aries Front analysis, [note.com/yasu_20](https://note.com/yasu_20/n/n5930ff15c533?hl=en)). Note that if `Guts` drops from `800` → `600`, required raw Stamina climbs by **`+70` to `+180` raw Stam** (e.g., Pace `2G + 1W` Rushed jumps `952 → 1107`, and `2M+4W` jumps `1733 → 1914`). Compare against [`STAMINA_MATRIX`](file:///home/antigravity/uma-gm-coach-rs/src/data/mod.rs#L981-L988) (`Kyoto 3200m: 0G 1600/1200, 1G 1500/1000, 2G ~1200+`).

---

### 1.5 CM24 Meta Aces & Budget Alternatives

Ratings synthesize **UmaGrid CM24** and **MooMooCows CM24** (note differences explicitly).

| Uma (Outfit) | Style | Tier (UmaGrid / MooMoo) | Growth `[Spd/Stam/Pow/Guts/Wit]` | Key Kit / Win Con | Build Needs & Fatal Traps |
| :--- | :--- | :---: | :--- | :--- | :--- |
| **Sakura Laurel** (`Saisir le rêve`) *[Jan 5 est.]* | Late | **SS / S** | `[0/20/10/0/0]` | `World in Bloom` (huge Long rec. + mid vel.), `Keep Going!`, `In One Fell Swoop` | Borrow `Symboli Kris S Stam` for `Claw Forward` + 1 Gold rec. (`Keep Going!` spends HP). **Trap:** Only ~2 days before R1! |
| **Symboli Kris S** (`Onyx Soldier`) | Late | **SS / A** | `[0/15/0/0/15]` | Innate `Claw Forward` (+4.8L!), `Sure Shot`, strong midpack straight unique | Needs `Super Creek Stam` (`Maestro`). Fails if pushing into **top 3** before `2133m` (`Claw Forward` misses!). |
| **Satono Diamond** (`Jade's Prosperity`) | Late | **SS / A** | `[0/15/0/0/15]` | Innate `Claw Forward` (Awk 3), `Stamina Siphon` offsets cost, unique heals + vel. | Needs 1G + 1W rec. Same top-3 trap as Kris S. |
| **Narita Brian** (`Ravenous Wolf`) | Pace | **SS / S** | *(Blaze alt)* | `Beast Mode` (2× `My True Strength`!) + final-corner vel. unique | Needs `1200 Stam` + 1G + 1–2W (no innate Gold rec.). **Fails vs 2 strong Fronts / Runaway** staying `>10m` ahead at `60%–67%`. |
| **Narita Taishin** (`Nevertheless`) | End | **SS / S** | `[10/0/0/20/0]` | Innate `Encroaching Shadow` (+4.2L) + `Sleeping Lion` Gold rec. | Needs `Daring Strike` (mid-race catch-up vs Late `Claw Forward`). Save Godolphin cleanse for Nikkei Sho mood nuke! |
| **Mr. C.B.** (`Clear Bliss`) | End | **S / S** | `[10/10/0/0/10]` | Innate `Encroaching Shadow`, huge mid-race unique | No innate Gold rec. & **cannot use `Mr. C.B. Wit` card** for `Daring Strike`. Classic Arima secret aligns w/ Cl Dec Red! |
| **Inari One** (`Golden Dream`) | End | **S / A** | — | Innate `Encroaching Shadow` + massive late-race closing velocity | Needs `Daring Strike` + 1G + 1W rec. |
| **Biwa Hayahide** (`pf. Winning Eq...`) | Pace | **S / —** | — | **2× evolved Gold recoveries** make her the easiest survivor (~`1000 Stam`) | Needs `My True Strength` (from `McQueen Stam`!) + stay within `10m` of 1st. |
| **Manhattan Cafe** (`Creeping Shadow`) | Late | **A / A** | `[0/30/0/0/0]` | **`30% Stam` growth** + innate Gold rec. frees deck for `Kris S Stam` (`Claw Forward`) | Watch **Power** — Stam-heavy decks stall on the `2133m` uphill! |
| **Kitasan Black** (`Gilded Shrine`, OG) | Front | **A / A** | `[20/10/0/0/0]` | `Victory Cheer!` fires top-2 right at `2133m` backstretch | Mandatory **`1200 Stam + 2G`** + **2nd Front** (`Seiun Sky Ballroom` or `Daiwa Scarlet`) + `Break It Down!`. |
| **Seiun Sky** (`Soirée des Chatons`) | Front | **A / A** | — | `Break It Down!` fires top-2 at `2133m` + 3 Speed greens in career | No innate Gold rec. — run `2G` + inherit `Victory Cheer!` + pair w/ 2nd Front. |
| **Mejiro McQueen** (`Frontline Elegance`) | Pace | **B / A** | `[0/20/0/0/0]` | `20% Stam` + `Calm and Collected` + `The Duty of Dignity Calls` (final corner vel.) | Accessible (starter/3★/Daily Legend). Needs `My True Strength` (`McQueen Stam` card — **Wait: can't use own support card!** Borrow `Narita Brian Pow` or inherit/hint!). |
| **Super Creek** (`Murmuring Stream`, **2★**) | Pace | **B / A** | — | **Easiest F2P survival**: huge unique heal + innate `Swinging Maestro` | Spend extra SP on mid/late velocity + `My True Strength`. Fails if 1st or outside front 40% mid-race. |
| **Christmas Oguri** (`Ashen Miracle`) | Pace | **B / —** | `[15/15/0/0/0]` | `Festive Miracle` after 3 recoveries (incl. `Triple 7s`) | Starts **Long B** (needs Long sparks!). **TRAP: SKIP `Divine Speed`** — its 1.5% heal prematurely fires `Festive Miracle`! Outclassed by SS Late/End on 3200m. |
| **Gold Ship** (`Red Strife`, **2★**) | End | **— / B (F2P)** | `[0/20/10/0/0]` | Best zero-pull F2P End Closer — innate `Uma Stan`, 20% Stam, mid-to-late surge | Needs `Straightaway Spurt` (`Jungle Pocket SR` / `Mr. C.B. Wit` / sparks) + `Daring Strike` + `Long S`. Loses raw ceiling to `Encroaching Shadow` SSRs. |

**Best Zero-Pull / Budget Alternatives:**
1. **`Gold Ship` (2★ End):** Pairs with `Air Shakur` / `Super Creek` / `Mejiro McQueen Stam` (borrow) + `Jungle Pocket SR` (`Straightaway Spurt`).
2. **`Super Creek` (2★ Pace):** Solves stamina trivially; dump deck into Speed + Wit. *(Note: cannot equip `Super Creek Stam` support on herself — use `McQueen Stam` borrow!)*
3. **`Mayano Top Gun` (2★ `Scramble☆Zone` Late/End, A-tier UmaGrid!):** Natural Late B (fix to A/S), innate `Breath of Fresh Air` + `No Stopping Me!`, plus `Kris S Stam` borrow for `Claw Forward`.
4. **`Matikanetannhauser` (2★ `Clippety-Tippety-Clop` Pace, B-tier):** Recovery in unique + `Overwhelming Pressure`; avoid relying solely on `Unruffled`.
5. **Sample Decks (GM Core = `2 Spd + 2 Wit + 1 Stam + Progenitors`):**
   - **Whale/Dolphin Late/End:** `Kitasan Spd` + `Maruzensky Spd` (or `Eishin`/`Tachyon`) + `Mejiro Ramonu Wit` + `Fine Motion`/`Mr. C.B. Wit` + **`Super Creek Stam` / `McQueen Stam` / `Kris S Stam`** + `Progenitors & Guides`.
   - **F2P Budget:** `El Condor Pasa SR Spd` (`Mud-Caked`) + `Jungle Pocket SR Spd` (End `Spurt`) or `Special Week Spd` / `Shinko Windy SR` + `Marvelous Sunday SR Wit` + `Daiwa Scarlet SR Wit` + **Borrow MLB `Super Creek Stam` / `McQueen Stam` / `Progenitors`**. *(Tip: F2P welfare `Mejiro McQueen [Your Team Ace]` Club Stam or `Air Shakur [Mag!c Number]` free End Gold rec. fill slots if borrowing `Progenitors`!)*

---

### 1.6 The CM24 Debuffer Pivot: Dropping `Keen Eye` for Pure `564 + Dominator` or Stamina Killers

CM24 flips standard Medium debuffer construction on its head because **distance-locked Gold debuffs cannot trigger naturally on 3200m Long**:

| Gold Debuff | Natural Trigger Condition | Effect | Can Fire Naturally on Kyoto 3200m? | CM24 Verdict |
| :--- | :--- | :--- | :---: | :--- |
| **`Dominator`** | **Medium only** · late-race · pos `6–9` | `−0.25 m/s × 3s` (all ahead) | **NO** — requires `564 Escapades` | **S+ (Solo Gold w/ `564`)** — **DO NOT EVOLVE!** |
| **`Mystifying Murmur`** | **Medium only** · mid-race · blocked `≥1s` | `−3%` HP drain | **NO** — requires `564 Escapades` | **S+ (Solo Gold w/ `564` on Stam-killer!)** |
| **`Keen Eye`** | **Mile only** · early-race | `−0.20 m/s × 3s` | **NO** — requires `564 Escapades` | **DROP ON CM24!** Dilutes `564`'s 1-Gold roll! |
| **`All-Seeing Eyes`** | **Late Surger only** · FoV check | `−3%` HP drain | **YES** *(if Late Surger & in FoV)* | **SKIP on `564` End/Murmur builds** — misses Fronts & dilutes `564`! |

**Why `564 Escapades` Dictates Exact 1-Gold Purity:**
- Inherited **`564 Escapades`** (Summer Gold Ship unique) forces **1 random unused Gold skill** while **ignoring all activation conditions** (including distance & blocking!).
- If you buy `Keen Eye` + `Dominator` (the CM23 Med setup!), on 3200m Long neither triggers naturally — so `564` becomes a **50/50 coin flip** between `−0.25 m/s` (`Dominator`) and `−0.20 m/s` (`Keen Eye`), and adding `Divine Speed` / `Swinging Maestro` / `All-Seeing Eyes` craters your hit rate to **25–33%**!
- **Rule (matches [`UG_TRAPS` #13–#14](file:///home/antigravity/uma-gm-coach-rs/src/data/mod.rs#L1003-L1004)):**
  1. **Speed Debuffer (`564 + Dominator` ONLY):** `Grass Wonder (OG)`, `Agnes Tachyon (OG)`, or `Symboli Rudolf (OG)` registered as **End Closer**. Buy **`Dominator` + `564 Escapades` + `Hesitant ×4` + `Subdued/Flustered` whites + high Wit (`1200`)**. **ZERO other Golds!** Skip `Gold City Spd` (`Keen Eye`!) borrow entirely on Long. **NEVER evolve `Dominator`** (`Yamato Nadeshiko` / `Latent One` removes the debuff and turns it into self-Speed!).
  2. **Stamina-Killer Debuffer (`564 + Mystifying Murmur`):** `Nice Nature (OG)` or `Wedding Mayano Top Gun` (Late Surger). Buy **`Mystifying Murmur` + `564 Escapades` + `Subdued/Flustered` whites (`Symboli Rudolf SR/SSR Stam`, `Rice Shower Story SSR`, `Aoi Kiryuin SR Pal`) + `Hesitant ×4`** — skip `All-Seeing Eyes` on `564` builds so `564` guarantees `Mystifying Murmur` (`−3%` HP!). Pair with a second Stam-killer if hunting greedy `1000–1100 Stam` Pace/Front builds! *(Note: `Frenzied` whites remain a **TRAP** — extending Rushed **speeds up** enemies who have enough stamina!)*
  3. **CM24 Recommended Team Comps ([MooMooCows](https://neouniver.se/moomoocows/guides/cm24-tennosho-spring)):**
     - **Triple Backliner** *(highest raw win ceiling)*: `Sakura Laurel` (Late) + `Narita Taishin` (End) + `Mr. C.B.` (End)
     - **Solo Ace + 2 Debuffers** *(best F2P giant-killer — **commit to `2×` Speed OR `2×` Stam, never mix `1+1`!** Half-draining stamina does `0.00 L` if foes survive with 1 HP left!)*: Your single best ace + **`2× 564+Dom` Speed debuffers** (`Grass` / `Tachyon` / `Rudolf`, reliable value every lobby) **OR** `2×` Stam-killers (`Nice Nature` + `Wed. Mayano Top Gun` vs greedy low-Stam builds).
     - **Runaway Blocker + Front Ace + Debuffer:** `Runaway Suzuka/Palmer` (stuffed w/ debuffs, kills enemy Runaways & disrupts `Beast Mode`) + `NY/OG Kitasan` + `1× Debuffer`.

---

## 2. League of Heroes (LoH #1 Tokyo 2400m & LoH #2 Nakayama 1200m Sprint)

### 2.1 Exact 12-Runner Rules, Scoring Table & Rank Thresholds

Source: [NamuWiki LoH](https://en.namu.wiki/w/%EC%9A%B0%EB%A7%88%EB%AC%B4%EC%8A%A4%EB%A9%94%20%ED%94%84%EB%A6%AC%ED%8B%B0%20%EB%8D%94%EB%B9%84/%EC%9D%B4%EB%B2%A4%ED%8A%B8/%EB%A6%AC%EA%B7%B8%20%EC%98%A4%EB%B8%8C%20%ED%9E%88%EC%96%B4%EB%A1%9C%EC%8A%A4) & [UmaGrid LoH1](https://umagrid.gg/loh/1/) (JP rules; verify Global announcement when LoH #1 opens).

- **Field Structure (Main Stage):** **12 runners** = **your 3 Umas + 1 rival player's 3 Umas + 6 NPC mob Umas** (asynchronous matchmaking).
- **Field Structure (Extra Stage — Top 96 only):** 4 player teams (**12 player Umas, 0 NPCs**), mood locked to **Great**, **NO** consumables or Hero Skills allowed.
- **Conditions:** **Season & Time are fixed**; **Weather & Track Condition are rolled randomly once per ticket** and stay identical across all 5 races inside that ticket.
- **No Point Loss:** Scores never drop on losses — the challenge is maximizing average points across **30 tickets** (`150 races`).

| Finish Position | 1st | 2nd | 3rd | 4th | 5th | 6th–12th |
| :--- | :---: | :---: | :---: | :---: | :---: | :---: |
| **League Score (per Uma)** | **`+100 pt`** | **`+60 pt`** | **`+40 pt`** | **`+30 pt`** | **`+20 pt`** | **`+10 pt`** |

- **1-2-3 Sweep (max per race):** `100 + 60 + 40` = **`200 pt/race`** → **`1,000 pt/ticket`** (5 races/ticket).
- **Worst Case (all 6th–12th):** `10 + 10 + 10` = **`30 pt/race`** → **`150 pt/ticket`**.
- **16 Ranks:** Bronze I–IV (**0 → 3,000 pt**, unlimited **free** runs, no tickets used, capped at `4,000 pt` on entering Silver I from JP R2+) → Silver I (`4,000 pt`) → Gold I (`10,000 pt`) → **Platinum I (`20,000 pt`)** → Platinum II (`23,000`) → Platinum III (`26,000`) → **Platinum IV (`30,000 pt`)**.
- **Theoretical Maximum:** `4,000 + (30 × 1,000)` = **`34,000 pt`** *(top whales typically finish `~33,900 pt`; JP introduced `6th–12th = 10 pt` hotfix during R1 and added `Platinum 1–4` subdivision + `PLATINUM Heroes` title in R2 — Global may apply R2 QOL from LoH #1!).*

### 2.2 Why Front + Pace Consistency Beats Late/End Gamblers — & Why Debuffers Wreck Your Score

1. **All 3 Umas Score Separately (Zero Carry Concept):**
   - In Champions Meeting, **1st place wins everything** — winning `1-8-9` = `100%` win.
   - In League of Heroes, **`1-8-9` scores only `120 pt`** (`100 + 10 + 10`), whereas a consistent **`2-3-4` scores `130 pt`** (`60 + 40 + 30`) and **`1-2-3` scores `200 pt`!**
2. **Exact Cost of Running a Debuffer in LoH:**
   - A dedicated debuffer finishes **6th–12th (`10 pt`)** almost every race.
   - Replacing a reliable Ace (`40–100 pt`) with a debuffer (`10 pt`) costs **`−30` to `−90 pt` per race** = **`−150` to `−450 pt` per ticket** = **`−4,500` to `−13,500 pt` over 30 tickets** — guaranteeing you miss **Platinum 4** (`30,000 pt`) and even jeopardizing **Platinum 1** (`20,000 pt`)!
   - *Double penalty:* One of LoH's 7 Hero Skills literally **neutralizes debuff effects**, and AoE/single-target debuffs get diluted across **12 runners** (including 6 NPCs). **NEVER run debuffers in LoH!**
3. **Why Front + Pace Crush Late/End Gamblers:**
   - **Traffic RNG:** With **12 runners** (6 NPC bodies crowding midpack), Late Surgers and End Closers suffer massive blocking variance and lose `10–20%` of races to bad positioning — turning `200 pt` sweeps into `120–150 pt` throws.
   - **Front Runners** (2+ Fronts) + strong mid-race **Pace Chasers** bypass NPC traffic entirely, trigger `Spot Struggle` / mutual dueling to gap the field, and lock in **1-2-3** even when rival aces mis-proc.
   - **12-Runner Skill Threshold Shift:** Placement conditions scale from `9` → `12` runners (`50%` = `1st–6th` instead of `1st–5th`; `40%` = `1st–5th`; `70%` = `1st–8th`). **Do NOT blindly copy 9-runner CM unique/skill rankings!**
   - **`Concentration` Is S-Tier in LoH:** A single late start can cost a Front Runner her lead (`100 → 20 pt` = **`−80 pt`** on one race!).

### 2.3 Hero Gauge, Consumables, Ticket Pacing & `Platinum 4` Benchmarks

- **Hero Gauge:** Charges after each race; at **`100 pt`**, grants **1 random Hero Skill** (out of 7 total) to **all 3 Umas** for the next 5-race ticket set.
- **Consumable Override:** 5 of the 7 Hero Skills pair with Team Trials consumables (e.g., `Sunrise Hero` ↔ `Sunshine Doll`). Normally capped at **3 uses/day per item** (resets at 12:00 noon server time), **a matching Hero Skill bypasses the daily cap!** **TURN ON "Auto-select item matching Hero Skill"** in LoH options so you never waste a Hero Skill!
- **Ticket Economics & "Hisoka" Pacing (`3-3-4-5-5-10`):**
  - Duration: **6 days** × **5 tickets/day** = **30 tickets** (`150 races`).
  - **Storage Cap: `10 tickets` max!** Never hold `>6` tickets before daily reset or you burn free tickets.
  - To maximize the **3×/day `Condition UP Parfait`** cap AND face softer matchmaking bands early in the event *(Note: JP patched score-band Hisoka matchmaking in LoH #14; pre-R14 it works!)*, play: **`Day 1: 3 · Day 2: 3 · Day 3: 4 · Day 4: 5 · Day 5: 5 · Day 6: 10`** = `30` tickets!

| Target Rank | Total Score | Points Needed *After* Silver I (`4,000 pt`) | Avg. per Ticket (`÷30`) | Avg. per Race (`÷150`) | Typical Finish Mix | Rewards / Significance |
| :--- | :---: | :---: | :---: | :---: | :--- | :--- |
| **Platinum I** | `20,000 pt` | `16,000 pt` | **`534 pt`** | **`106.7 pt`** | ~`1-3-6` / `2-4-5` | Key value cliff: **Heroic Tale title + 2 Rainbow Crystal Pieces!** |
| **Platinum II** | `23,000 pt` | `19,000 pt` | `634 pt` | `126.7 pt` | ~`1-4-5` / `2-3-4` | Mid-tier ladder rewards |
| **Platinum III** | `26,000 pt` | `22,000 pt` | `734 pt` | `146.7 pt` | ~`1-2-5` / `1-3-3` | Competitive F2P/Dolphin stretch |
| **Platinum IV** | **`30,000 pt`** | **`26,000 pt`** | **`867 pt`** | **`173.3 pt`** | **`1-2-3` ~60%+** *(avg ~`1-2-3`/`1-2-4`)* | **`PLATINUM Heroes` title** *(JP R2+; repeatable +100 Jewels per +2,000 pt)* |
| **Perfect Hero** | `34,000 pt` | `30,000 pt` | `1,000 pt` | `200.0 pt` | `150/150` `1-2-3` | Mythical prestige title |

> **F2P Reality Check:** Material reward delta between **Platinum IV (`30k`)** and **Rank #1 (`~33.9k`)** pre-R14 is only **~100 Jewels** (and JP added **2 Rainbow Crystal Pieces** by **Platinum I**!). Don't burn sanity chasing `33k` unless hunting Top 96 Extra Stage!

### 2.4 LoH #1: Tokyo 2400m (Turf · Medium · Left · Spring · Day)

- **Course Geometry ([GameTora Tokyo](https://gametora.com/umamusume/racetracks/tokyo), `10606`):**
  - Phases: Early `0–400m` · Mid `400–1600m` · Late `1600–2000m` · Last Spurt `2000–2400m` (`PK ends 1000m`).
  - Key segments: C1 `325–575m` · C2 `575–900m` · Backstretch `900–1350m` · **C3 `1350–1625m` (crosses `1600m`!)** · Final Corner C4 `1625–1875m` · **Final Straight `525m` (`1875–2400m`)**.
  - Slopes: Uphill `+1.5%` `0–40m` · Uphill `+2%` `1125–1200m` · **Downhill `−1.5%` `1250–1500m` (`250m` mid-race — `race.rs` has `0`!)** · Uphill `+1.5%` `1950–2100m`.
- **Fixed Greens (SAFE):** `Tokyo Racecourse ◎`, `Left-Handed ◎`, `Standard Distance ◎`, `Spring Runner ◎`. **SKIP** `Firm Course Menace` / `Sunny Days` (random weather/going)!
- **Stamina Targets (`race.rs` true `dh=250m`, `Spd 1500`, `Guts 800`, `Wit 1100`, `Med S` vs [UmaGrid LoH1](https://umagrid.gg/loh/1/)):**
  - *Heavy / Rushed (`race.rs`):* Front `0G 930 / 1G 724` · Pace `0G 1053 / 1G 829` · Late `0G 967 / 1G 766` · End `0G 1062 / 1G 855`.
  - *UmaGrid LoH1 safe targets (no recovery relied upon, covers Spot Struggle/Heavy):* **Front/Pace `1050+` (or Front `810 + 1G` risky)** · **Late/End `1000+` (or Late `760 + 1G` / `670 + 3W`)**.
- **Top Picks (12-runner consistency!):**
  - **SS:** **`NY Kitasan Black`** (`Crane's Ambition`, Front — both evos active on Global, top-3 accel!).
  - **S:** **`Ines Fujin` (`Melt Your Heart`, Val. Front)**, **`Mihono Bourbon` (`CODE: ICING`, Val. Front)**, **`Tamamo Cross` (`Raging Thunder`, Pace)**, **`Vodka` (`Fiery Aqua Vitae`, Late)** *(note: JP also loved `Neo Universe` if released in time!)*.
  - **A:** **`Tokai Teio` (`Peak Joy`, Pace)**, **`Ines Fujin` (OG Front)**, **`Xmas Oguri` (Late)**, **`Mr. C.B.` (End)**, **`Narita Taishin` (End)**.
  - *Key inherits:* `Angling & Scheming` + `Red Shift/LP1211-M` + `Bring on the Banquet!` (Front/Pace).

### 2.5 LoH #2: Nakayama 1200m (Turf · Sprint · Outer · Right · Summer · Day)

- **Course Geometry ([GameTora Nakayama](https://gametora.com/umamusume/racetracks/nakayama), 1200m Turf Outer):**
  - Phases: Early `0–200m` · Mid `200–800m` · Late `800–1000m` · Last Spurt `1000–1200m` (`PK ends 500m`).
  - Key segments: Initial non-straight/non-corner **`0–300m`** (so straightaway skills ALWAYS hit Final Straight!) · C3 `300–650m` · Final Corner C4 `650–890m` · **Final Straight `310m` (`890–1200m`)**.
  - Slopes: **Downhill `−1.5%` `0–200m` (ALL in Early Race Phase 0 — `race.rs` erroneously sets `downhill_m = 400` in Phase 1!)** · **Uphill `+2%` `1025–1135m`**.
- **Unique Meta Quirks (JP LoH #2, Jul 2023 — [NamuWiki](https://en.namu.wiki/w/%EC%9A%B0%EB%A7%88%EB%AC%B4%EC%8A%A4%EB%A9%94%20%ED%94%84%EB%A6%AC%ED%8B%B0%20%EB%8D%94%EB%B9%84/%EC%9D%B4%EB%B2%A4%ED%8A%B8/%EB%A6%AC%EA%B7%B8%20%EC%98%A4%EB%B8%8C%20%ED%9E%88%EC%96%B4%EB%A1%9C%EC%8A%A4)):**
  - **`High Voltage` does NOT work on Sprint (Mile-only)!** Do not bring `Gold City Guts` for its Gold skill here.
  - **`0–200m` immediate downhill** made **`Downhill Master`** (inherited from Val. Mejiro Ryan / Wedding Nishino Flower / Steampunk Winning Ticket) + **`Uma Stan`** explosive start accelerators — AND uniquely made **`Wisdom of the Sea`** (early random accel, normally a trap!) surprisingly viable on 1200m starts to win early lane positioning!
  - **Guts decks thrive:** `~500 Stam` covers everything; push **`Spd 1500 / Pow 1350 / Guts 800–1200 / Wit 1200`**.
- **Top Picks:**
  - **Front / Runaway:** **`Aston Machan`** (SS solo Front — `Raise the Pitch` evo `1.2→4.0s`!), **`Sports Fest Sakura Bakushin O`** *(needs 2+ Fronts)*, **`Runaway Silence Suzuka`** (gaps `310m` straight cleanly if built high-stat!).
  - **Pace:** **`Seeking the Pearl`** (evo works Sprint/Mile!), **`Nishino Flower`**, **`Summer Taiki Shuttle`**, **`Wedding Curren Chan`**, **`Hishi Akebono`**, **`Oguri Cap`**.
  - **Avoid End Closers** (no reliable accel & crushed by `310m` straight + 12-runner mob traffic).
  - *Key inherits:* `Budding Blossom` + `Shooting for Victory!` (Pace) · `Angling` (Front) · `Concentration` (all!).

---

## 3. CM25 (Tokyo 1600m Turf Mile) & CM26 (Funabashi 1600m Dirt Mile)

### 3.1 CM25 — #1 Mile (Tokyo 1600m · Turf · Left)

- **Projected Global Window:** **~Feb 19, 2027** (JP ran Jun 2023 as **Spring · Rainy · Heavy** — check Global's confirmed announcement; if Heavy, **`Firm Course Menace` is DEAD**!).
- **Exact Course Geometry ([GameTora Tokyo](https://gametora.com/umamusume/racetracks/tokyo), 1600m Turf):**
  - Phases: Early `0–267m` · Mid `267–1067m` · Late `1067–1333m` · Last Spurt `1333–1600m` (`PK ends 667m`).
  - Segments: Straight `0–550m` · C3 `550–825m` · **C4 `825–1075m` → ONLY `8m` of Final Corner overlaps Late Race!** · **Final Straight `525m` (`1075–1600m`)**.
  - Slopes: Uphill `+2%` `325–400m` · **Downhill `−1.5%` `450–700m` (`250m` mid-race — `race.rs` has `0`!)** · Uphill `+1.5%` `1150–1300m`.
- **Accel Zone Implications ([UmaGrid CM25](https://umagrid.gg/cm/25/)):**
  - **`1067m` opens `8m` before the `525m` straight**, so **`Encroaching Shadow` / `Straightaway Spurt`** fires almost *instantly* (`8m` delay) — catapulting **End Closer (`Narita Taishin`)** to #1 in JP!
  - **`High Voltage`** (Gold City Guts, **#1–5 Mile accel** at early late-race) is **the single strongest generalist Mile accel** *(note: `Gold City Guts` is projected late Feb/early Mar 2027 — check whether she drops before CM25 opens; if not, `Neck and Neck` / `On Your Left!` / `SFV` / `Budding Blossom` carry the slot!)*.
  - **`Lightning Surge`** (`Daiichi Ruby` / `Ruby Pow SSR`), **`Budding Blossom`** (Nishino Flower — 3rd–4th), **`Shooting for Victory!`** (Taiki Shuttle), **`Angling & Scheming`** (only gets `8m` corner window → **weak**; Fronts struggle!).
- **Stamina Targets (`0G`, `race.rs` true `dh=250m`, `Spd 1500, Guts 900, Wit 1200, Mile S`):**
  - *Firm:* Front `347 / 432` · Pace `405 / 500` · Late `378 / 464` · End `438 / 525` *(clean / rushed)*.
  - *Heavy:* Front `394 / 481` · Pace `457 / 553` · Late `424 / 512` · End `485 / 574` *(clean / rushed)*.
  - **Practical target:** **`601–670 Stamina`** (`601+` Stamina and `901+` Guts clear GameTora's Tokyo 1600m `Stamina` + `Guts` course stat-threshold bonuses while fueling **Dueling** down the `525m` straight; push `Power 1200+` if Heavy!).
- **Top CM25 Aces:**
  - **SS:** **`Narita Taishin` (OG End)** *(natural **Mile D** → must spark to Mile A/S!)* — `Encroaching Shadow` + `Budding Blossom` inherit.
  - **S:** **`Daiichi Ruby` (Late)** (`Lightning Surge`), **`Summer Taiki Shuttle` (`Bubblegum☆Memories`, Pace)** (`Neck and Neck`), **`Daitaku Helios` (Pace/Front)** *(strong mid-race evos)*, **`Wedding Air Groove` (Pace)**.
  - **A:** **`Oguri Cap` (OG Pace)**, **`Seeking the Pearl` (End B→S / Pace)**, **`El Condor Pasa` (OG Pace)**, **`Bamboo Memory` (Late)**, **`Mr. C.B.` (End, Mile B→S)**.
  - *Common JP team:* `Narita Taishin` + `Daiichi Ruby` + `1× Speed Debuffer (End Closer, Dominator/Keen Eye — Keen Eye fires naturally on Mile!)`.

### 3.2 CM26 — #1 Dirt (Funabashi 1600m · Dirt · Left)

- **Projected Global Window:** **~Apr 4, 2027** (JP ran Aug 2023 as **Summer · Sunny · Firm** — *Kashiwa Kinen*; check Global's confirmed weather/ground!).
- **Exact Course Geometry ([UmaGrid CM26](https://umagrid.gg/cm/26/)):**
  - Phases: Early `0–267m` · Mid `267–1067m` · Late `1067–1333m` · Last Spurt `1333–1600m` (`PK ends 667m`).
  - Segments: Straight `0–260m` · C1 `260–440m` · C2 `440–600m` · Straight `600–970m` · **C3 `970–1140m` (Late race opens at `1067m` — mid-Turn 3, `225m` before final straight!)** · Final Corner C4 `1140–1292m` · **Final Straight `308m` (`1292–1600m`)**.
  - Slopes: **Completely flat** (`0m` uphill, `0m` downhill — matches `race.rs` `downhill_m = 0`!).
- **Accel Zone Implications:**
  - Because `1067m` is **on Corner 3**, **corner-entry accels fire immediately**: **`Angling & Scheming`** (1st, Front), **`Moving Past, and Beyond`** (5th–6th, Late/End), **`Let's Pump Some Iron!`** (6th, Late/End), **`High Voltage`** (`Gold City Guts`, **#1–5**, **will be live on Global by Apr 2027!**), and **`Shine On, Tomakomai!`** (`Hokko Tarumae`, Dirt carryover!). `Shooting for Victory!` / `Budding Blossom` hit slightly delayed (`1140m` C4, `73m` after spurt).
  - **Flat track + Dirt `-100` Power penalty on Firm** (see [`race.rs`](file:///home/antigravity/uma-gm-coach-rs/src/core/race.rs#L206-L211)): push **`Power 1300+`**!
- **Stamina Targets (`0G`, `race.rs` `dh=0m`, `Spd 1500, Guts 700, Wit 1200, Mile S`):**
  - *Firm/Good:* Front `529 / 614` · Pace `606 / 700` · Late `560 / 646` · End `622 / 709` *(clean / rushed)*.
  - *Heavy:* Front `580 / 667` · Pace `661 / 757` · Late `609 / 697` · End `674 / 762`.
  - **Practical target:** **`650–720 Stamina`**, **`0 Gold Rec`**, `Power 1300+`, `Wit 1200`.
- **Top CM26 Aces:**
  - **#1 Queen:** **`Copano Rickey` (Front/Pace)** — stacks **5–6 green skills** (`Firm Course Menace` counts toward her green stack if Firm, plus `Left-Handed`, `Standard Distance`, `Summer Runner`, `Sunny Days`, `Funabashi Racecourse`, `Savvy`!) for an absurdly inflated unique.
  - **S/A Threats:** **`Smart Falcon`** (Front), **`Agnes Digital`** (OG / Halloween, Late), **`Hokko Tarumae`** (Pace — `Shine On, Tomakomai!`), **`Wonder Acute`** (Pace/Late), **`NY Haru Urara`** (Late), **`Inari One`** (Late/End), **`Oguri Cap` (Dirt B→A/S)**.

### 3.3 Dirt Roster & Spark Prep for Accounts Lacking Natural Dirt 3★s

Global added **4 new Dirt G1 races & 3 racecourses** on **July 14, 2026** (*Kawasaki Kinen*, *Zen-Nippon Junior Yushun*, *Kashiwa Kinen*, *Mile CS Nambu Hai* at Kawasaki / Funabashi / Morioka — [GosuGamers](https://www.gosugamers.net/news/78774-umamusume-s-english-version-to-get-four-g1-dirt-races-and-three-new-racecourses)), unlocking `Copano Rickey` / `Hokko Tarumae` secret events (note Dirt fan checks **`40k / 60k / 80k`**!).

**Innate Dirt Aptitudes & Upgrade Path (Pink Spark Math):**
Every `★` of Pink Dirt sparks raises starting aptitude on inheritance creation (1★ = +1 rank up to `A` ceiling at start; **4★–9★** strongly boosts mid-career Inspiration `A → S`!).

| Natural Dirt | Accessible / Meta Umas | Pink Dirt Sparks Needed for `A` at Start | Practical CM26 Role |
| :---: | :--- | :---: | :--- |
| **`A`** | **`Haru Urara`** (**1★ free!**), **`Smart Falcon`**, **`Copano Rickey`**, **`Agnes Digital`**, **`Inari One`**, **`Hokko Tarumae`**, **`Wonder Acute`** | **`0★`** *(stack Mile/Dirt pinks for `S`!)* | Primary Aces (use `Oguri`/`Taiki`/`El` if lacking these!) |
| **`B`** | **`Oguri Cap`** (OG / Xmas — starter ticket / Daily Legend!), **`Taiki Shuttle`** (OG / Summer — Daily Legend!), **`El Condor Pasa`** (**2★ accessible!**) | **`1★` Dirt** *(easy! 1-star parent suffices!)* | **Best F2P Dirt Aces!** Especially **`Oguri Cap`**, **`El Condor Pasa`**, & **`Taiki Shuttle`**! |
| **`D`** | **`Maruzensky`** *(and niche C/D Dirt flexes — verify individual sheet before committing)* | `7★` (`D→A`; `4★` for `C→A`) | Niche / Debuffer (`D` is minimum acceptable for `564` debuffers so they still hit Late Race!) |
| **`E`–`G`** | **`Mayano Top Gun`** (**Dirt E** — `10★` → `A`); most Turf specialists incl. `Sakura Laurel`, `Nice Nature`, `Tachyon`, `Rudolf` (`G`) | `10★` (`E→A`; **`G→A` impossible at start**) | **Never use `G` as Dirt Aces.** *For Dirt `564` debuffers:* borrow `1–9★` Dirt parent to reach **`D` minimum** (`G` risks missing late race!). |

**4-Week F2P Dirt Prep Checklist (No Natural Dirt 3★s):**
1. **Pick 1–2 `B`-Dirt Umas** you already own (`El Condor Pasa` 2★, `Oguri Cap` from ticket/Daily Legend, or `Taiki Shuttle`).
2. **Borrow a `9★ Dirt` or `6★ Dirt + 3★ Mile` guest parent** (`uma.pure-db.com` / `chronogenesis.net`) carrying **`Shine On, Tomakomai!`** (`Hokko Tarumae`) or **`High Voltage` / `SFV`** / **`Moving Past`**.
3. **Build your own `3★ Dirt` grandparent loop** using `Haru Urara` (`1★` — innate Dirt A!) paired with your guest borrow — Blue Spark star odds scale **per rolled stat value** (`<600`: `~90% / 10% / 0%`, `600–1099`: `~50% / 45% / ~5–6%`, `1100+`: `~20% / 70% / 10%`, not overall `SS+` rank; [`src/data/mod.rs:941`](file:///home/antigravity/uma-gm-coach-rs/src/data/mod.rs#L941) uses `SS+` as a rough shorthand), and `30 TP` reroll rescues bad 1★ Blue rolls!
4. **Hit `Power 1300+` & `Mile S` + `Dirt A`** (prioritize `Mile S` over `Dirt S`: Distance `S` gives `+5%` **speed**, whereas Turf/Dirt `S` gives **`+5%` power/acceleration**!).

---

## 4. Global Banner Roadmap (Dec 2026 – Apr 2027) & Project L'Arc Transition

### 4.1 Complete Banner Calendar (JP Exact → Global Confirmed / Projected)

Sources: [UmamusumeDB](https://umamusumedb.com/global-release-schedule/), [umamoe.ru](https://umamoe.ru/en/schedule), [GameTora](https://gametora.com/umamusume/supports/30161-el-condor-pasa), and [GamsGo](https://www.gamsgo.com/blog/uma-musume-banners). *(Note: JP ran free daily pulls — community guides cite `80` free pulls — alongside the `Mihono Bourbon Wit` / `Sakura Laurel Stam` window; verify exact Global free-pull count in the official Scout notice.)*

| JP Date | Global Window | Banner Headliners (Type) | Rating | F2P Verdict |
| :--- | :--- | :--- | :---: | :--- |
| `2023-03-29` | **Dec 27, 2026 – Jan 8/9, 2027** *(**LIVE**)* | **Mejiro McQueen** Stam SSR (`30139`) + **Nice Nature** Pow SSR (`30138`) · *Ballroom Ardan / Chiyono O* | S / Parent SS | **SKIP (Borrow McQueen for CM24; Nature is parent luxury)** |
| `2023-04-10` | **~Jan 5, 2027** *(Dec 28–Jan 19)* | **Sakura Laurel** 3★ (`Saisir le rêve`, Late Long) | **SS** (Long) | **Optional / Oshi** *(god-tier CM24, tight prep)* |
| `2023-04-19` | **~Jan 11, 2027** *(Dec 28–Jan 25)* | **Neo Universe** 3★ (`Universe-Naut`, Med Pace/Late) · *Rudolf SSR / Golshi SR* | **SS** (Med + Parent) | **High-Priority Uma** *(if budget allows)* |
| `2023-04-28` | **~Jan 17, 2027** *(Jan 3–Feb 1)* | **Mihono Bourbon** Wit SSR (`30141`) + **Sakura Laurel** Stam + **Ikuno** · *Bakushin / Mambo* | **SS** (Front) | **Front Mains ONLY** *(0 SP bonus; 3LB/4LB cliff!)* |
| `2023-05-19` | **~Feb 2, 2027** *(Jan 18–Feb 17)* | **Jungle Pocket** Spd SSR (`30147`) · *Tanino Gimlet 3★* | **SS** (Backline) | **Backline Mains** *(skip if saving for Pasa Spd!)* |
| `2023-06-29` | **~Mar 3, 2027** *(Feb 16–Mar 19)* | **Gold City** Guts SSR (`30153`) · *Summer Jordan / Bamboo* | **SS** (Mile) | **BORROW for Mile** *(niche, 0 SP bonus)* |
| `2023-07-21` | **~Mar 19, 2027** *(Mar 3–Apr 4)* | **Sirius Symboli** 3★ (`Féroce`, 2400m Pace) · *Wonder Acute Pow SSR* | **S** (2400m/Parent) | **Skip / Borrow parent** *(saving for L'Arc!)* |
| `2023-08-24` | **~Late Mar – Apr 29, 2027** | **El Condor Pasa** Spd SSR (`30161`) + **Mei Satake** Friend SSR (`30160`) · *Narita Top Road 3★* | **SSS** *(Era-defining!)* | **SAVE 300–400 PULLS (MUST-PULL #1!)** |

> **Timeline Clarification:** While [`CARDS`](file:///home/antigravity/uma-gm-coach-rs/src/data/mod.rs#L413-L603) labels `Jungle Pocket` `[Jan]`, `Gold City` `[Feb]`, and `El Condor Pasa` `[Apr 27]`, exact UmamusumeDB pacing puts `Pocket` around **late Jan – mid Feb**, `Gold City` around **mid Feb – mid Mar**, and **Project L'Arc (`Pasa Spd` + `Mei Satake`) around late Mar – late Apr 2027**. Plan carat savings to be **ready by March 25, 2027!**

### 4.2 Detailed Pull Ratings, GameTora Lv50 Stats & Longevity

1. **`Mejiro McQueen` Stamina SSR `[Heart Aflutter in the Evening Breeze]` (`30139`, Live Dec 27, 2026)**
   - **MLB Stats:** `35% FB` · `80 SPrio` · `20 Init Bond` · `Lv1 HL / 20% HF` · `5% RB / 15% Fan` · `+1 SP Bonus` · `+2 Guts Bonus` · **Unique: `+3 Stam Bonus` at max bond** · **`0% TE`, `0% Mood`**.
   - **Skills:** **`Light-Footed as a Hare`** (Long rec. + mid-race vel.!), `My True Strength`, `All Set`, `Kyoto Racecourse ○`, `Long Corners/Straightaways ○`.
   - **Verdict:** **#1 Long Stamina BORROW for CM24** — *not* a F2P pull target. Only excels on Long; `Super Creek MLB` stays the universal Stamina card (and `Sounds of Earth` arrives ~late 2027).
2. **`Nice Nature` Power SSR `[Don't Close Your Eyes Now]` (`30138`, Live Dec 27, 2026)**
   - **MLB Stats:** `30% FB` · `50 SPrio` · `30 Init Bond` · `30% Mood` · `Lv3 HL / 50% HF` · `5% RB / 15% Fan` · `20 Init Pow` · `+1 Stam / +1 SP Bonus` · **Unique: `+3 Pow Bonus` at max bond** · **`0% TE`**.
   - **Skills:** `Tail Held High` + `Nimble Navigator` + `Perfect Spot!` (events) + `Uma Stan` / `Slipstream` / `Slick Surge` hints (`HL3`!).
   - **Verdict:** **Elite Parent-Run card** (especially for Independent Training), low ace priority. **Skip & borrow for parent loops.**
3. **`Sakura Laurel` 3★ (`Saisir le rêve`, Projected ~Jan 5, 2027)**
   - **Profile:** `[0/20/10/0/0]` · Late A / Long A / Med A · `World in Bloom` (Long huge recovery + midpack velocity) · `Open All the Buds` (`Keep Going!` evo) + `Blossom for Us!` (`In One Fell Swoop` evo).
   - **Verdict:** **Best Long Late Surger for a very long time** (CM24, future LoH #3 Kyoto 3000m, LoH #6 Kyoto 3200m). Still an **Uma banner** — F2P players prioritizing Support Cards should skip or use future selectors.
4. **`Neo Universe` 3★ (`Universe-Naut`, Projected ~Jan 11, 2027)**
   - **Profile:** **`30% Wit` growth** · Pace A / Late A / Med A · `Ad Astra` (massive mid-race Medium velocity at `7+` skills — **`+0.25 m/s` inherit!**) · `Come What May` → `Beyond the Stars with You` + `Luminescence` → `Cross the Sea of Stars` (`13` skills!).
   - **Verdict:** **Medium Queen + Forever Parent** (the "Christmas Oguri 2.0" of Medium!). Best single Trainee pull of early 2027 if your support core (`Ramonu` + `Progenitors`) is already done.
5. **`Mihono Bourbon` Wit SSR `[Mission: Nourishing the Soul]` (`30141`, Projected ~Jan 17, 2027)**
   - **MLB Stats:** `30% FB` · `15% TE` · `30 Init Bond` · `65 SPrio` · `5 Wit Friend Rec` · `Lv2 HL / 40% HF` · `+1 Spd / +2 Wit Bonus` · **Unique: `+10 Init Stat` per card type** · **`0% RB`, `0 SP Bonus`!!**
   - **Skills:** **`Solid Preparation`** (Gold `Groundwork`!) + `Front Runner Savvy ○` + `Focus` + `Groundwork` / `Early Lead` / `Left-Handed ○` / `Firm Conditions ○` (polluted slightly by `Second Wind` / `Final Push` / `Highlander`).
   - **LB Cliffs & Longevity:** **`3LB` & `4LB (MLB)` each grant `+1 Wit Bonus`** (0LB gets you Gold Groundwork in a pinch). **Critical longevity flaw:** **`0 SP Bonus`** hurts badly in L'Arc and beyond where SP decides PvP wins; Fronts eventually migrate back to `Smart Falcon Spd` (`TTL`) + `Daiwa Scarlet Wit` (`+1 SP Bonus`, `HL4`) in late 2027–2028!
   - **Verdict:** **Pull ONLY if dedicated Front Main** *(especially with free pulls if Global mirrors JP!)*; everyone else **skip/borrow**.
6. **`Jungle Pocket` Speed SSR `[The Frontier]` (`30147`, Projected ~Feb 2, 2027)**
   - **MLB Stats:** `30% FB` · **`10% TE`** · `30 Init Bond` · `65 SPrio` · **`10% RB` / `20% Fan`** · `Lv2 HL / 40% HF` · `35 Init Pow` · **`+1 Pow / +1 SP Bonus`** · **Unique: `+3 Spd Bonus` at max bond**.
   - **Skills:** **`Rising Pulse`** (Mid/Long midpack early late-race surge!), `All I've Got`, `Scramble`, `Medium Straightaways/Corners ○`, `Slick Surge`, `Take the Chance`, `Sharp Steps`.
   - **Verdict:** **Strongest Late/End Speed card** until `El Condor Pasa Spd` (pairs with `Pasa Spd` in L'Arc 2-Speed backliner decks!). **Skip if low on carats** — `El Condor Pasa Spd` has strictly higher priority.
7. **`Gold City` Guts SSR `[Gentle Moon]` (`30153`, Projected ~Mar 3, 2027)**
   - **MLB Stats:** `30% FB` · `35 Init Bond` · `50 SPrio` · `30% Mood` · `5% TE` · `Lv3 HL / 40% HF` · `5% RB / 10% Fan` · `20 Init Spd` · **`+1 Pow Bonus`** · **Unique: `+3 Guts Bonus` at max bond** · **`0 SP Bonus`**.
   - **Skills:** **`High Voltage`** (Mile **#1–5** accel — **does NOT work on Sprint!**), `Shifting Gears`, `Summer Gust`, `Mile Corners ○`, `Tail Held High`.
   - **Verdict:** **Mile specialist borrow, NOT a must-pull!** Great premier Mile Guts flex through L'Arc+, but **single-distance lock + `0 SP Bonus`** means F2P accounts should **borrow her for CM25/CM26** and save carats for `Pasa Spd`!
8. **`Sirius Symboli` 3★ (`Féroce`, Projected ~Mar 19, 2027)**
   - **Profile:** `[0/0/10/0/20]` · Pace A / Med A · `Seirios` (huge **`+0.30` accel** inherit on **2400m** when favored!) · `Come What May` → `Unyielding Aster`, `Killer Tunes` → `Arabesque of the Brightest Star`.
   - **Verdict:** **2400m specialist & elite Derby/LoH/Longchamp parent** (great for CM27 Longchamp 2400m!), **skip as F2P** and borrow `Seirios` parents.
9. **`El Condor Pasa` Speed SSR `[大望は飛んでいく]` (`30161`) + `Mei Satake` Friend SSR (`30160`) — Projected ~Late Mar – Apr 29, 2027**
   - **`Pasa Spd` MLB Stats:** `20% FB` · `30 Init Bond` · **`Lv3 HL / 50% HF`** · `65 SPrio` · `40% Mood` · `25 Init Pow` · `5% RB / 10% Fan` · **`10% TE`** · `+1 Spd / +1 SP Bonus` · **Unique: `+1 SP Bonus` & `+1 All Stats Bonus` at 100 bond** → **TOTAL `+2 Spd, +1 Stam, +1 Pow, +1 Guts, +1 Wit, +2 SP Bonus`!!**
   - **`Pasa Spd` Gold Choice:** Bot = **`Professor of Curvature`** (universal, `hint +3` high-roll!), Top = **`Check`** (Pace/Late final-corner accel w/ `≥600m` left). Also `Corner Adept ○`, `Medium Corners ○`, `Downhill Speedster`, `Corner Recovery ○`.
   - **`Mei Satake` Friend SSR MLB Stats:** `30 Init Bond` · `80% Event Recovery` · `25% Energy Cost Red.` · `20% Fail Prot.` · `20% Mood` · `5% TE` · `20% Event Eff.` · **`+1 SP Bonus`** (starts at `1LB`!) · `30 Init Pow` · **Unique (`60+` bond): can appear in 2 facilities at once!** Gifts **`Child of Longchamp`** Gold green skill (`ロンシャンの申し子`, Scenario Link!).
   - **Verdict:** **`El Condor Pasa Spd` = #1 MOST IMPORTANT BANNER OF 2027!** First definitive powercreep replacement of `Kitasan Black Spd` — lasts **~1 full year** across L'Arc, U.A.F., and beyond! Save **300–400 pulls (1.5–2 pities)**; grab **`≥0–1LB Mei Satake`** on the same double banner (1LB unlocks SP Bonus) and dump remainder/crystals into **MLB `El Condor Pasa Spd`**!

### 4.3 How Project L'Arc's Mechanics Reshape Card Value

Per [`umamusu.wiki/Game:Reach_for_the_stars_Project_L'Arc`](https://umamusu.wiki/Game:Reach_for_the_stars_Project_L%27Arc) (JP Aug 24, 2023):

| Mechanic | How It Changes from Grandmasters | Direct Impact on Support Card Value |
| :--- | :--- | :--- |
| **Stat Caps** | `1500/1400/1500/1300/1300` → **`1600/1600/1500/1500/1300`** | Raises Stamina/Guts/Speed ceilings; flat `+Stat` & `All Stats Bonus` (`Pasa Spd`) scale better |
| **Shorter Career & No Optional Race Spam** | Ends **Senior Early October** (after 2nd Prix de l'Arc de Triomphe); Stars Matches replace grinding G1s | **Race Bonus crashes from S-tier → near-dead!** (`34%+` gives minor boost only.) Pure `10% RB` sticks lose relative edge (while `Haru Urara` Guts stays relevant via `15% TE + 1 SP`). |
| **Stars Matches (`SS`/`SSS`) + Overseas Expedition** | Summer Camp replaced by France Expedition; 9 Overseas Aptitudes remove `-200/-250` debuffs & grant **`+3` stat bonuses**, `+50% TE` on expedition trainings, **`+10/+10 SP Bonus`**, and **`Mental Strength Lv3 = +25% Friendship Bonus`**! | **Massive `SP Bonus` + `Hint Level` premium!** SP becomes the #1 PvP differentiator (hence `Pasa Spd +2 SP`, `Tachyon Spd +2 SP` outlasting `Kitasan Spd` and `Bourbon Wit`!). |
| **Supporter Points / Expectation Gauge** | Auto-levels facilities at `20% / 60% / 100%` | Fewer early turns wasted chasing facility levels — fast `Init Bond` + `TE` + **`Mei Satake`** (5-char Star Gauge procs!) explode value. |
| **Deck Archetype Shift** | GM `2 Spd + 2 Wit + 1 Flex + Progenitors` → L'Arc **`1 Wit` standard** (e.g., `2 Spd + 1 Wit + 1 Stam/Guts + Mei + Flex` or `Pasa + 2 Guts + 2 Wit + Mei`) | **`Ramonu Wit` stays SS**, often running as **solo Wit** (cutting `Fine Motion`!). **`Progenitors & Guides`** leaves ace decks (replaced by `Mei Satake`) — *note: only `SSR [導きの光]伝説の体現者` is banned in L'Arc, NOT `Progenitors`, so `Progenitors` remains viable for **parent/loop farming**!* |
| **Scenario Link Golds** | `Gold Ship`, `El Condor Pasa`, `Manhattan Cafe`, `Nakayama Festa`, `Satono Diamond`, `Sirius Symboli` grant linked Golds (`Come What May`, `It's On!`, `Innate Experience`, `Flash Forward`, `Overwhelming Pressure`, etc.) | Boosts **Hidden Link** & Scenario-Link cards (`Pasa Spd`, `Sirius`, `Cafe`, `Festa`, `Satono Diamond`) inside L'Arc. |

**Bottom-Line F2P Carat Discipline (Dec 29, 2026 → Apr 2027):**
1. **SKIP:** `McQueen Stam` / `Nice Nature Pow`, `Gold City Guts`, `Sirius Symboli`, and `Jungle Pocket Spd` *(unless you have `>60k` carats AND main Late/End)*.
2. **CONCENTRATE:** **Save `45,000–60,000` carats (300–400 pulls)** for **Project L'Arc launch (`El Condor Pasa Spd` + `Mei Satake`)** — the single highest ROI pull window between Dec 2026 and late 2027!
3. **Only exception:** Dedicated Front mains spending free pulls (+ optional 1 pity) on **`Mihono Bourbon Wit`** (aiming 0–1LB cope or 3LB+), or players with surplus carats picking up **`Neo Universe`** for permanent Medium/parent dominance.

### 4.4 Codebase Alignment & Discrepancies Found

Cross-checking [`src/core/race.rs`](file:///home/antigravity/uma-gm-coach-rs/src/core/race.rs) and [`src/data/mod.rs`](file:///home/antigravity/uma-gm-coach-rs/src/data/mod.rs) against GameTora surfaced the following small discrepancies for maintainers:

| File & Line | Current Value in Repo | GameTora / Live Global Value | Impact |
| :--- | :--- | :--- | :--- |
| [`race.rs:172`](file:///home/antigravity/uma-gm-coach-rs/src/core/race.rs#L172) | `cm24` / `debuff_long`: `downhill_m = 300` | `150m` Phase-1 (`533–683m`) + `150m` Phase-2 (`2375–2525m`) | Slightly understates Phase-1 HP drain in `drain1` |
| [`race.rs:173`](file:///home/antigravity/uma-gm-coach-rs/src/core/race.rs#L173) | `loh1`: `downhill_m = 0` | `250m` Phase-1 (`1250–1500m`, `-1.5%`) | Slightly overstates Tokyo 2400m stamina need |
| [`race.rs:174`](file:///home/antigravity/uma-gm-coach-rs/src/core/race.rs#L174) | `cm25`: `downhill_m = 0` | `250m` Phase-1 (`450–700m`, `-1.5%`) | Slightly overstates Tokyo 1600m stamina need |
| [`race.rs:175`](file:///home/antigravity/uma-gm-coach-rs/src/core/race.rs#L175) | `loh2`: `downhill_m = 400` | `200m` Phase-0 (`0–200m`, `-1.5%`), **`0m` Phase-1!** | Overstates downhill HP savings on 1200m Sprint |
| [`data/mod.rs:564`](file:///home/antigravity/uma-gm-coach-rs/src/data/mod.rs#L564) & [`card_stats.rs:502`](file:///home/antigravity/uma-gm-coach-rs/src/data/card_stats.rs#L502) | `gold_city` (`Gold City Guts`): `hl: 2` / `hint_lv: 2` | GameTora `30153` Lv50 = **`Lv 3 Hint Levels`** (`3`) | Minor hint discount underestimate (`sim.rs` reads `card_stats.rs`) |
| [`data/mod.rs:685`](file:///home/antigravity/uma-gm-coach-rs/src/data/mod.rs#L685) | `neo` (`Neo Universe`): `growth: [10, 10, 0, 0, 10]` | GameTora `110501` = **`[0, 0, 0, 0, 30]`** (`30% Wit`) | Misrepresents Neo's growth profile in UI/planning |
| [`data/mod.rs:687`](file:///home/antigravity/uma-gm-coach-rs/src/data/mod.rs#L687) | `sirius` (`Sirius Symboli`): `growth: [10, 10, 0, 0, 10]` | GameTora `107001` = **`[0, 0, 10, 0, 20]`** (`10% Pow / 20% Wit`) | Misrepresents Sirius's growth profile in UI/planning |
| [`data/mod.rs:941`](file:///home/antigravity/uma-gm-coach-rs/src/data/mod.rs#L941) | `parent`: `"SS+ Rank shifts stars 20/70/10% (vs <SS 45/50/5%)"` | `umamusu.wiki/Game:Inspiration`: **per rolled stat** (`<600`: `~90/10/0%`, `600–1099`: `~50/45/~5–6%`, `1100+`: `~20/70/10%`) | Rough shorthand; actual odds depend on the rolled stat, not rank |
| [`data/mod.rs:413,563,599`](file:///home/antigravity/uma-gm-coach-rs/src/data/mod.rs#L413-L603) | `Pocket [Jan]`, `City [Feb]`, `Pasa [Apr 27]` | UmamusumeDB est. `Pocket ~Feb 2`, `City ~Mar 3`, `L'Arc ~Mar 27–Apr 29` | Keep labels approximate until official Scout notice |
| [`race.rs:256-280`](file:///home/antigravity/uma-gm-coach-rs/src/core/race.rs#L256-L280) | No Front **Spot Struggle** drain | 2+ Fronts trigger elevated Phase 0/1 drain | Understates CM24 Front stamina vs community `1200 + 2G` |

*(Verified exact matches: `cm23` `downhill_m = 400`, `cm26` `downhill_m = 0`, `Stamina Limit Break` `>=2101m` / `1.5×` at `>=2601m`, `McQueen Stam` `30139`, `Nice Nature Pow` `30138`, `Bourbon Wit` `30141`, `Jungle Pocket Spd` `30147`, `El Condor Pasa Spd` `30161`.)*

---

## 5. Sources & References

- **Course Geometry:** [GameTora Kyoto](https://gametora.com/umamusume/racetracks/kyoto) · [GameTora Nakayama](https://gametora.com/umamusume/racetracks/nakayama) · [GameTora Tokyo](https://gametora.com/umamusume/racetracks/tokyo) · [UmaGrid CM26 Funabashi](https://umagrid.gg/cm/26/)
- **CM & LoH Meta Guides:** [UmaGrid Event Schedule](https://umagrid.gg/events/) · [UmaGrid CM23 (30M uma.moe sim)](https://umagrid.gg/cm/23/) · [UmaGrid CM24 Aries](https://umagrid.gg/cm/24/) · [MooMooCows CM24 Aries Guide](https://neouniver.se/moomoocows/guides/cm24-tennosho-spring) · [UmaGrid LoH1](https://umagrid.gg/loh/1/) · [UmaGrid CM25](https://umagrid.gg/cm/25/) · [NamuWiki League of Heroes](https://en.namu.wiki/w/%EC%9A%B0%EB%A7%88%EB%AC%B4%EC%8A%A4%EB%A9%94%20%ED%94%84%EB%A6%AC%ED%8B%B0%20%EB%8D%94%EB%B9%84/%EC%9D%B4%EB%B2%A4%ED%8A%B8/%EB%A6%AC%EA%B7%B8%20%EC%98%A4%EB%B8%8C%20%ED%9E%88%EC%96%B4%EB%A1%9C%EC%8A%A4) · [JP Aries Front Analysis (yasu_20)](https://note.com/yasu_20/n/n5930ff15c533?hl=en)
- **Support Cards & Trainees:** GameTora [`30138 Nice Nature`](https://gametora.com/umamusume/supports/30138-nice-nature) · [`30139 Mejiro McQueen`](https://gametora.com/umamusume/supports/30139-mejiro-mcqueen) · [`30141 Mihono Bourbon`](https://gametora.com/umamusume/supports/30141-mihono-bourbon) · [`30147 Jungle Pocket`](https://gametora.com/umamusume/supports/30147-jungle-pocket) · [`30153 Gold City`](https://gametora.com/umamusume/supports/30153-gold-city) · [`30160 Mei Satake`](https://gametora.com/umamusume/supports/30160-mei-satake) · [`30161 El Condor Pasa`](https://gametora.com/umamusume/supports/30161-el-condor-pasa) · [`Neo Universe`](https://gametora.com/umamusume/characters/110501-neo-universe) · [`Sakura Laurel`](https://gametora.com/umamusume/characters/107601-sakura-laurel) · [`Sirius Symboli`](https://gametora.com/umamusume/characters/107001-sirius-symboli)
- **Schedules, Dirt Expansion & L'Arc Scenario:** [UmamusumeDB JP→Global Schedule](https://umamusumedb.com/global-release-schedule/) · [umamoe.ru Live Global Calendar](https://umamoe.ru/en/schedule) · [GamsGo 2026–2027 Banner Forecast](https://www.gamsgo.com/blog/uma-musume-banners) · [GosuGamers Global Dirt G1 Expansion (Jul 2026)](https://www.gosugamers.net/news/78774-umamusume-s-english-version-to-get-four-g1-dirt-races-and-three-new-racecourses) · [umamusu.wiki Project L'Arc](https://umamusu.wiki/Game:Reach_for_the_stars_Project_L%27Arc) · [umamusu.wiki Mechanics](https://umamusu.wiki/Game:Mechanics)
- **Local Codebase:** [`src/data/mod.rs`](file:///home/antigravity/uma-gm-coach-rs/src/data/mod.rs) · [`src/core/race.rs`](file:///home/antigravity/uma-gm-coach-rs/src/core/race.rs)
