# Skill Scoring, SP Efficiency & Live Shop OCR Spec (Global Grandmasters Meta)

> **Scope:** *Umamusume: Pretty Derby* Global — *Grandmasters: Legacies Immortal* (Dec 2026 – Apr 2027, 2nd Anniversary patch).
> **Codebase alignment:** Cross-referenced against [`src/data/mod.rs`](file:///home/antigravity/uma-gm-coach-rs/src/data/mod.rs) (`SKILLS`, `UG_TRAPS`, `HINT_DISCOUNTS`, `UMAS`), [`src/core/mod.rs`](file:///home/antigravity/uma-gm-coach-rs/src/core/mod.rs) (`discounted_sp`, `deck_telemetry`, `evaluate_turn`), [`src/core/race.rs`](file:///home/antigravity/uma-gm-coach-rs/src/core/race.rs) (`wit_skill_proc_pct`, `evaluate_race_physics`, `course_preset_for_target`), [`src/vision/mod.rs`](file:///home/antigravity/uma-gm-coach-rs/src/vision/mod.rs), [`src/state.rs`](file:///home/antigravity/uma-gm-coach-rs/src/state.rs), and [`src/platform/windows.rs`](file:///home/antigravity/uma-gm-coach-rs/src/platform/windows.rs).

## Executive Summary (5-Rule Cheat Sheet)

1. **Lengths per SP, not raw Gold count:** Convert every candidate skill into expected horse lengths (`1 L = 2.5 m`), weighted by `wit_skill_proc_pct` (`1.0` for guaranteed greens, `≈0.928` at `1200` raw Wit Great mood) and phase validity. A `0.15 m/s` Distance Corner/Straightaway `○` (`100 SP`) beats most `○→◎` upgrades and many off-timing Golds.
2. **Never evaluate `○→◎` or `White→Gold` on total cost—use marginal cost:** Upgrading `Style Corners ○ → ◎` (`+140 SP` for `+0.10 m/s`) costs `583.3 SP/L` at `2000m`, whereas buying another `Distance Corners ○` (`100 SP` for `0.15 m/s`) costs only `277.8 SP/L`.
3. **Hint discounts and Fast Learner stack *additively*:** `effective_cost = floor(base × (1 - hint_disc - fl_disc))`. At Hint Lv5 (`40%`), Fast Learner (`+10%`) drops cost from `60%` to `50%`—a **`1.20×` effective SP multiplier**, not `1.10×`.
4. **Mid-run buys exist for exactly two reasons:** (a) unlocking **Mejiro Ramonu SSR Wit** (`+4% TE` per acquired velocity skill, max `+20%` at 5; unique counts if it has a velocity component), and (b) passing mandatory career races / shrinking a card's hint pool (`Lv4` Ramonu hints). Everything else waits until post-Finale for max hints and `Fast Learner`.
5. **Debuffer `564 Escapades` hygiene & 2nd Anni Evolution traps:** Buying *any* non-debuff Gold (`Divine Speed`, `Swinging Maestro`) dilutes Summer Gold Ship's inherited `564 Escapades`. And evolving `Dominator` (Grass Wonder / Agnes Tachyon / Symboli Rudolf) or `Mystifying Murmur` (Nice Nature) **destroys the debuff effect**—always **DECLINE** evolution on debuffers.

---

## 1. Exact SP-to-Lengths Conversion Math

All race physics constants below match Cygames frame-by-frame mechanics (`15 fps`, `dt ≈ 66.67 ms/frame`, `24` equal track sections: Early-Race = sections `1–4` / Phase `0`, Mid-Race = `5–16` / Phase `1`, Late-Race Accel Zone = `17–20` / Phase `2`, Last Spurt / Homestretch = `21–24` / Phase `3`) and [`src/core/race.rs`](file:///home/antigravity/uma-gm-coach-rs/src/core/race.rs).

### 1.1 Duration Scaling by Track Distance

Skill database durations (`base_dur`) are defined relative to a `1000m` track and scale linearly at `+10%` per `100m`:

$$t_{\text{actual}} = t_{\text{base}} \times \frac{D}{1000}$$

where `D` is track distance in meters.

| `base_dur` | Typical Skill Examples | `1200m` (Sprint) | `1600m` (Mile) | `2000m` (Med) | `2400m` (Derby/LoH1) | `3200m` (CM24) |
| ---: | --- | ---: | ---: | ---: | ---: | ---: |
| `1.2s` | `Taking the Lead` (standard) | `1.44s` | `1.92s` | `2.40s` | `2.88s` | `3.84s` |
| `1.5s` | `Wisdom of the Sea` | `1.80s` | `2.40s` | `3.00s` | `3.60s` | `4.80s` |
| `1.8s` | `Wisdom of the Sun`, `High Voltage`, `Speed Star` | `2.16s` | `2.88s` | `3.60s` | `4.32s` | `5.76s` |
| `2.4s` | `Professor of Curvature`, `Superb Gait`, `In Body and Mind`, `Wisdom of the Earth` | `2.88s` | `3.84s` | `4.80s` | `5.76s` | `7.68s` |
| `3.0s` | `[Dist/Style] Corners/Str`, `Uma Stan`, `Tail Held High`, `Divine Speed`, `Dominator`, `Hesitant` | `3.60s` | `4.80s` | `6.00s` | `7.20s` | `9.60s` |
| `4.0s` | `Raise the Pitch` (Evo), `Recipe for Victory` (Evo), `LOL I'm on FIRE!` (Evo), Inherited `Angling`/`Iron` | `4.80s` | `6.40s` | `8.00s` | `9.60s` | `12.80s` |

> **Economy implication:** A `3.0s` velocity skill gives **`2.67×`** more raw length yield at `3200m` than at `1200m` for the *exact same SP price*. That is why speed skills dominate Long SP budgets and why green speed skills + start/accel skills carry disproportionate weight in Sprint/Mile.

### 1.2 Velocity (`Target Speed`) Skill Length Yield

In steady-state cruising (already at Target Speed, outside acceleration zones), a velocity buff of $\Delta v$ (`m/s`) lasting $t_{\text{actual}}$ seconds yields:

$$L_{\text{raw}} = \frac{\Delta v \times t_{\text{actual}}}{2.5}$$

where `2.5 m = 1 horse length` (*bashin*, matching [`race.rs:306`](file:///home/antigravity/uma-gm-coach-rs/src/core/race.rs#L306)).

**Expected lengths (including Wit proc rate):**

$$L_{\text{EV}} = L_{\text{raw}} \times P_{\text{cond}} \times P_{\text{wit}}, \qquad P_{\text{wit}} = \frac{\max\left(100 - \frac{9000}{\text{BaseWit}},\; 20\right)}{100}$$

At `1200` raw Wit in Great mood (`BaseWit = 1248`), `P_wit = 92.79%`; at the Grandmasters `1300` cap (`eff_stat(1300) = 1250`, Great `1300`), `P_wit = 93.08%`.

**Community proxy vs. exact SP/L:**
`uma.guide` uses a quick distance-agnostic comparison ratio:

$$\text{Skill Effectiveness} = \frac{(\Delta v \times t_{\text{base}}) \times 100}{\text{SP Cost}}$$

To rank skills *across categories* (greens vs. velocity vs. accel vs. cooldown double-procs) on a specific target course, normalize directly to **SP per Expected Length** (`SP / L_EV`, *lower is better*) or **Lengths per 100 SP** (`100 × L_EV / SP`, *higher is better*).

**Ramp-up & deceleration edge adjustment:**
Real Umas cannot jump instantaneously from `v_spurt` to `v_spurt + Δv`. On `2000m` (`Pace`, `1500` Spd / `1200` Pow / `600` Guts, Great mood, Turf A / Dist S, `a_base = 0.4721 m/s²`, Late-Race decel `-1.0 m/s²`), accelerating up costs `Δv²/(2·a_base)` and decelerating back down recovers `Δv²/(2·|d|)`:

- For `Δv = +0.35 m/s × 6.0s` at `t = +12.0s` (pure cruising Last Spurt): raw formula = `0.840 L`, exact integrated gain = **`0.813 L`** (`-0.027 L` edge loss, ~`3.2%`).
- For `Current Speed +0.35 m/s × 6.0s` (instant jump, no accel/decel ramp): exact integrated gain = **`0.840 L`** both inside AND outside the Accel Zone.

**Distance scaling benchmark (`0.15 m/s × 3.0s` White `100 SP` vs. `0.35 m/s × 3.0s` Gold `360–400 SP`, raw pre-Wit/pre-hint):**

| Distance | `t_actual` | White `0.15` Yield | `SP/L` at `100 SP` | Gold `0.35` Yield | `SP/L` at `360 SP` |
| ---: | ---: | ---: | ---: | ---: | ---: |
| `1200m` | `3.6s` | `0.216 L` | `463.0` | `0.504 L` | `714.3` |
| `1600m` | `4.8s` | `0.288 L` | `347.2` | `0.672 L` | `535.7` |
| `2000m` | `6.0s` | `0.360 L` | `277.8` | `0.840 L` | `428.6` |
| `2400m` | `7.2s` | `0.432 L` | `231.5` | `1.008 L` | `357.1` |
| `3200m` | `9.6s` | `0.576 L` | `173.6` | `1.344 L` | `267.9` |

*(Skills with short `30s` cooldowns like `Corner Adept ○` / `Straightaway Adept` / `Professor of Curvature` can trigger **twice** on `2400m–3200m` courses, effectively doubling their yield when proc conditions repeat.)*

### 1.3 Acceleration Skill Length Yield (Why Timing Dominates Duration)

Base acceleration formula (`uma.guide/guides/race-mechanics`, matching `umamusu.wiki`):

$$a = \text{BaseAccel} \times \sqrt{500 \times \text{FinalPower}} \times C_{\text{style,phase}} \times C_{\text{ground}} \times C_{\text{dist}} + \Delta a_{\text{skill}} + \Delta a_{\text{start}}$$

- `BaseAccel = 0.0006` flat/downhill, **`0.0004` uphill** (`Δa_start = +24.0` during Start Dash).
- `GroundMod`: `S = 1.05, A = 1.00, B = 0.90, C = 0.80, D = 0.70, E = 0.50, F = 0.30, G = 0.10`.
- `DistMod` on accel: `1.00` for `S–D`, penalty only at `E = 0.60, F = 0.50, G = 0.40`.
- **Strategy Phase Acceleration Coefficients ($C_{\text{style,phase}}$):**

| Running Style | Opening Leg (`Phase 0`) | Middle Leg (`Phase 1`) | Late-Race (`Phase 2–3`) |
| --- | ---: | ---: | ---: |
| Front Runner | `1.000` | `1.000` | `0.996` |
| Pace Chaser | `0.985` | `1.000` | `0.996` |
| Late Surger | `0.975` | `1.000` | `1.000` |
| End Closer | `0.945` | `1.000` | `0.967` |
| Runaway | `1.170` | `0.940` | `0.956` |

*(Note: Live `umamusu.wiki/Game:Mechanics` lists End Closer Late-Race as **`0.967`**; archived `uma.guide/guides/race-mechanics` shows a typo `0.997`.)*

**Why activation delay dominates duration (exact `dt = 0.001s` integration on `2000m`):**
Setup: Pace Chaser, `1500` raw Spd / `1200` Pow / `600` Guts, Great mood (`1.04×`), Turf A, Dist S.
- `v1 = 19.82 m/s`, `v_spurt = 24.47 m/s`, velocity gap $\Delta v_{\text{gap}} = 4.65\text{ m/s}$.
- Base Late-Race acceleration `a_base = 0.4721 m/s²`, so baseline ramp-up time is **`t_accel = 9.85s`**.

| Activation Delay after Late-Race Start (`t = 0`) | Inherited `Angling` / `Iron!` (`+0.20 m/s²`, `4.0s → 8.0s`) | Gold Accel e.g. `Encroaching` / `NSM!` (`+0.40 m/s²`, `3.0s → 6.0s`) | White Accel e.g. `Str. Spurt` / `NN` (`+0.20 m/s²`, `3.0s → 6.0s`) |
| ---: | ---: | ---: | ---: |
| `0.0s` (exact spurt start) | **`2.727 L`** | **`4.204 L`** | **`2.679 L`** |
| `2.0s` | `1.732 L` | `2.669 L` | `1.732 L` |
| `4.0s` | `0.962 L` | `1.483 L` | `0.962 L` |
| `6.0s` | `0.417 L` | `0.643 L` | `0.417 L` |
| `8.0s` | `0.096 L` | `0.149 L` | `0.096 L` |
| `≥ 10.0s` (already at `v_spurt`) | **`0.000 L`** | **`0.000 L`** | **`0.000 L`** |

**Key takeaway:** Compare `White Accel` (`+0.20 m/s² × 6.0s`) firing at `t = 0s` (**`2.679 L`**) against `Gold Accel` (`+0.40 m/s² × 6.0s`) firing just `2.0s` late (**`2.669 L`**)—*even half the acceleration power firing on frame 0 matches a full Gold firing 2 seconds late!* Likewise, extending `6.0s` to `8.0s` at `t = 0s` adds only **`+0.048 L`** (`2.679 → 2.727 L`), because the Uma hits `v_spurt` at `t = 6.92s` (remaining `1.08s` is wasted!). This is why guaranteed corner/straight entry triggers (`Angling and Scheming`, `Moving Past`, `Let's Pump Some Iron!`, `Straightaway Spurt`/`Encroaching Shadow`) are valued at `10×` the SP/L efficiency of pure cruising skills (`~60–110 SP/L` effective!).

### 1.4 `Target Speed` vs. `Current Speed` & Mid-Race Velocity Carryover

During Phase `2` (the Accel Zone), `Current Speed < Target Speed`, so the Uma is **acceleration-limited**:
- **Pure `Target Speed`** firing at `t ≥ 0` while still accelerating raises a ceiling the Uma has not reached yet → **`0.000 L` gained** until (and only if) she reaches `v_spurt` while the skill is still active.
- **`Current Speed`** (`Divine Speed`, `Bring on the Banquet!`, `Recipe for Victory`, `Eyes of an Emperor`, `Blinding Magia`) directly shifts instantaneous velocity immediately → **full length yield even inside the Accel Zone**.
- **Mid-Race Velocity Carryover:** A mid-race `Target Speed` skill still active at `t = 0` lets the Uma enter the Accel Zone already at `v1 + Δv`. Because she accelerates from a higher baseline at constant `a_base`, she saves $\Delta v / a_{\text{base}}$ seconds of acceleration and maintains a `+Δv` offset across the **entire** ~`9.1–9.8s` ramp-up window!

Simulated **`+0.35 m/s × 6.0s` `Target Speed`** vs. **`Current Speed`** (`2000m`, Pace `1500/1200/600`, `a_base = 0.4721 m/s²`, mid-race decel `-0.8 m/s²`, late-race decel `-1.0 m/s²`):

| Start Time Relative to Late Race (`t = 0`) | Zone Type | `Target Speed` Yield | `Current Speed` Yield | Why |
| ---: | --- | ---: | ---: | --- |
| `-10.0s` | Pure Mid-Race | `0.819 L` | `0.840 L` | Finishes `4s` before Late Race; minor ramp loss |
| **`-6.0s`** | **Perfect Carryover (ends at `t=0`)** | **`2.116 L`** | **`2.116 L`** | **`2.58×` value!** Full mid-race + entire `9.1s` accel offset |
| `-4.0s` | Partial Carryover (`2s` left at `t=0`) | `1.836 L` | `—` | Mid-race portion + carryover offset |
| `-2.0s` | Short Lead-in (`4s` overlaps accel) | `1.556 L` | `—` | Only `2s` pre-spurt, but full carryover offset |
| `-0.5s` | Grazing Carryover | `0.934 L` | `—` | Only reaches ~`+0.24 m/s` before hitting `t=0` |
| **`0.0s`** | **Accel Zone Start** | **`0.000 L`** | **`0.840 L`** | Target ceiling unreachable; Current Speed bypasses! |
| `+3.0s` | Mid Accel Zone | `0.000 L` | `0.840 L` | `t_accel` ends at `9.85s`, skill expires at `9.0s` |
| `+12.0s` | Pure Last Spurt Cruising | `0.813 L` | `0.840 L` | Cruising minus ramp-up/decel edge loss |

> **Design rule:** Any random late-race *Target Speed* skill (e.g., Grass Wonder's `Yamato Nadeshiko`, Tachyon's `Latent One`, `In Body and Mind` on short sprints) carries a dead-zone risk equal to `t_accel / t_late_race` (`~35–40%` on `2000m`, `>50%` on `1200–1600m`!). Conversely, `Current Speed` skills and carryover uniques (`Banquet`, `Festive Miracle`, `Dignified Empress`) bypass this penalty entirely.

### 1.5 Green Stat Skills, Recovery & Debuffs in Lengths

Green skills add flat stat points directly (no Wit check, bypass `1200` stat cap halving): `○ = +40`, `◎ = +60` (so `○→◎` adds only **`+20`**!). Using [`src/core/race.rs:236-253`](file:///home/antigravity/uma-gm-coach-rs/src/core/race.rs#L236-L253) (`1500` raw Spd → `1350` eff → `1404` Great mood, Turf A / Dist S, Pace):

| Distance | Approx. Spurt Cruise `t` | Speed Green `○` (`+40`, `90 SP`) | Speed Green `◎` (`+60`, `200 SP`) | Marginal `○→◎` (`+20`, `110 SP`) | `Firm Course Menace` (`+60 Spd`, excl. `+60 Pow`!) |
| ---: | ---: | ---: | ---: | ---: | ---: |
| `1200m` | `13.5s` | `0.276 L` (`325.8 SP/L`) | `0.413 L` (`484.4 SP/L`) | `0.137 L` (**`804.8 SP/L`**) | N/A (typical Sprint) |
| `1600m` | `19.2s` | `0.391 L` (`230.2 SP/L`) | `0.584 L` (`342.2 SP/L`) | `0.193 L` (`568.6 SP/L`) | `0.584 L` (`222.4` upg / `564.6` tot) |
| `2000m` | `25.0s` | `0.510 L` (`176.6 SP/L`) | `0.762 L` (`262.5 SP/L`) | `0.252 L` (`436.2 SP/L`) | `0.762 L` (`170.6` upg / `433.1` tot) |
| `2400m` | `31.0s` | `0.632 L` (`142.3 SP/L`) | `0.945 L` (`211.5 SP/L`) | `0.313 L` (`351.5 SP/L`) | `0.945 L` (`137.5` upg / `349.1` tot) |
| `3200m` | `43.7s` | `0.891 L` (`101.0 SP/L`) | `1.332 L` (`150.1 SP/L`) | `0.441 L` (`249.4 SP/L`) | `1.332 L` (`97.6` upg / `247.7` tot) |

- **Power Green (`Firm Conditions`, `1200 Pow` base `1248` Great on `2000m`):** `○ (+40 Pow)` yields **`0.143 L`** (`627.6 SP/L`); `◎ (+60 Pow)` yields `0.213 L` (`940.3 SP/L`); **marginal `○→◎` yields only `+0.069 L` (`1,587.3 SP/L`!)**—buy `Firm Conditions ◎` *only* as the stepping stone to `Firm Course Menace` (which adds `+60 Spd + 60 Pow` over `◎` for `130 SP`!) or as a cheap 3rd green for `Groundwork`.
- **Stamina/Guts Greens:** Worth **`0.000 L`** if you already survive the spurt cleanly; worth **`5–15+ L`** if they prevent a delayed spurt! (Same binary rule for `Swinging Maestro` `5.5%` HP / White `1.5%` HP.)
- **Debuff Skills (per enemy hit, matching [`src/core/race.rs:301-306`](file:///home/antigravity/uma-gm-coach-rs/src/core/race.rs#L301-L306)):**
  - `Dominator` (`-0.25 m/s × 3.0s`): `0.60 L` at `2000m`, `0.72 L` at `2400m`, `0.96 L` at `3200m` *per opponent ahead* (effective value scales linearly with number of enemy aces ahead—against 2 aces, `1.20 L` at `2000m`).
  - `Keen Eye` (`-0.20 m/s × 3.0s`, Mile or `564`-forced Med): `0.48 L` per enemy at `2000m` (`0.384 L` at `1600m`).
  - `Hesitant [Style]` (`-0.10 m/s × 3.0s`, guaranteed trigger in Late-Race): `0.24 L` per enemy of that style at `2000m`, `0.384 L` at `3200m`.
  - **HP Drains (`Mystifying Murmur -3%`, `All-Seeing Eyes -3%`, `Subdued -1%`):** Worth `0 L` against over-stammed whales, **+10–20 L instant KO** when pushing greedy `700–1200` Stam builds off full spurt.

---

## 2. Hint Discounts, Fast Learner, and `○` vs. `◎` vs. Gold Efficiency

### 2.1 Exact Hint Level + Fast Learner Discount Table

Authoritative discounts (verified against `uma.guide/guides/skills`, `r/UmaMusume`, `note.com`, and [`src/data/mod.rs:336`](file:///home/antigravity/uma-gm-coach-rs/src/data/mod.rs#L336)):

- **Hint Level `0 → 5`:** `0%`, `10%`, `20%`, `30%`, `35%`, `40%` (`HINT_DISCOUNTS`).
- **Fast Learner (*Kiremono*):** **Additive `-10%`** on top of Hint Level discount (e.g., `200 SP` at Lv4 = `-35%` = `-70`, Fast Learner = `-10%` = `-20`, total **`-90` → `110 SP`**). Does *not* stack with Diligent Student (Fast Learner overrides it).

$$\text{cost} = \left\lfloor \text{base} \times \max(0.10,\; 1.0 - r_{\text{hint}} - 0.10 \cdot \mathbb{I}_{\text{FL}}) \right\rfloor$$

**Why Fast Learner is worth `~1.20×` effective SP (not `1.10×`) at high Hint Levels** (`note.com/huge_gnu1789`):

$$\text{SP Multiplier} = \frac{1 - r_{\text{hint}}}{0.9 - r_{\text{hint}}}$$

| Hint Level | Hint Discount (`r`) | Cost Mult (No FL) | Cost Mult (**With FL**) | Relative SP Savings | Effective SP Multiplier | Pro Shortcut Equivalence |
| :---: | ---: | ---: | ---: | ---: | ---: | --- |
| `Lv 0` | `0%` | `1.00×` | `0.90×` | `10.00%` | `1.111×` | — |
| `Lv 1` | `10%` | `0.90×` | `0.80×` | `11.11%` | `1.125×` | — |
| `Lv 2` | `20%` | `0.80×` | `0.70×` | `12.50%` | `1.143×` | — |
| **`Lv 3`** | **`30%`** | `0.70×` | **`0.60×`** | `14.29%` | `1.167×` | **`Lv 3 + FL ≡ Lv 5 (No FL)`!** |
| **`Lv 4`** | **`35%`** | `0.65×` | **`0.55×`** | `15.38%` | `1.182×` | Ramonu default hint discount |
| **`Lv 5`** | **`40%`** | `0.60×` | **`0.50×`** | **`16.67%`** | **`1.200×`** | Full half-price skill shop |

*(Note: Verified directly with `rustc`, `src/core/mod.rs:1226-1227` (`f32` math) has **0 mismatches at `Lv 3`** (`90→63`, `170→119`, `180→126`, `360→252`), whereas **`f64`** produces off-by-1 errors at `Lv 3` and `Lv 2+FL` (`90→62`, `170→118`, `180→125`, `360→251`). However, `f32` **does** suffer 2 off-by-1 errors at **`Lv 4` (no FL)** because `1.0_f32 - 0.35_f32 = 0.6499999762`: **`180 → 116`** (not `117`) and **`360 → 233`** (not `234`). Using exact integer math `(base * (100 - disc_pct)) / 100` eliminates both `f32` and `f64` drift; always cross-check against live shop OCR in Section 5.)*

**Exact Discounted SP Table (Exact Integer Truncation; No FL / With FL):**

| Base SP | Examples | `Lv 0` | `Lv 1` | `Lv 2` | `Lv 3` | `Lv 4` | `Lv 5` |
| ---: | --- | :---: | :---: | :---: | :---: | :---: | :---: |
| `70` | `Lone Wolf` | `70 / 63` | `63 / 56` | `56 / 49` | `49 / 42` | `45 / 38` | `42 / 35` |
| `90` | Speed/Power Greens `○` | `90 / 81` | `81 / 72` | `72 / 63` | `63 / 54` | `58 / 49` | `54 / 45` |
| `100` | `[Dist] Cor/Str ○`, `Tail Held High`, `Groundwork` | `100 / 90` | `90 / 80` | `80 / 70` | `70 / 60` | `65 / 55` | `60 / 50` |
| `110` | Green `◎` upg, `[Dist] ◎` upg, `Dodging Danger` | `110 / 99` | `99 / 88` | `88 / 77` | `77 / 66` | `71 / 60` | `66 / 55` |
| `130` | `[Style] Cor/Str ○`, `Hesitant`, `FCM` upg | `130 / 117` | `117 / 104` | `104 / 91` | `91 / 78` | `84 / 71` | `78 / 65` |
| `140` | `[Style] ◎` upg, `Focus`, `Concentration` upg | `140 / 126` | `126 / 112` | `112 / 98` | `98 / 84` | `91 / 77` | `84 / 70` |
| `150` | `Nimble Navigator`, `No Stopping Me!` upg | `150 / 135` | `135 / 120` | `120 / 105` | `105 / 90` | `97 / 82` | `90 / 75` |
| `160` | `Uma Stan`, `Slipstream`, `Dominator`/`Murmur`/`Keen Eye` step | `160 / 144` | `144 / 128` | `128 / 112` | `112 / 96` | `104 / 88` | `96 / 80` |
| `170` | `Straightaway Adept`, `Corner Rec. ○`, `Maestro`/`IBM` step | `170 / 153` | `153 / 136` | `136 / 119` | `119 / 102` | `110 / 93` | `102 / 85` |
| `180` | `Corner Adept ○`, `PoC`/`Superb Gait`/`Enc. Shadow` step | `180 / 162` | `162 / 144` | `144 / 126` | `126 / 108` | `117 / 99` | `108 / 90` |
| `200` | Inherited Uniques, `Divine Speed`/`High Speed`, `Wisdoms` | `200 / 180` | `180 / 160` | `160 / 140` | `140 / 120` | `130 / 110` | `120 / 100` |
| `360` | Total `White + Gold` (`180 + 180` no hint) | `360 / 324` | `324 / 288` | `288 / 252` | `252 / 216` | `234 / 198` | `216 / 180` |

*(For `3000 SP` earned in a Grandmasters run, `Fast Learner` saves **`~450–600 SP`** at typical `Lv 3–5` average hint rates—roughly **3–5 extra White skills** or **2 extra Golds**!)*

### 2.2 White `○` vs. Double-Circle `◎` vs. Gold Efficiency (`2000m` Benchmark)

| Skill / Incremental Upgrade | Δ Effect | `t` (`2000m`) | Length Yield (`L`) | Base SP | `SP/L` (`Lv0`) | `SP/L` (`Lv3`) | `SP/L` (`Lv5+FL`) | Verdict |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| **Speed Green `○`** (`Right/Left`, `Season`) | `+40 Spd` | `~25.0s` | **`0.510 L`** | `90` | **`176.5`** | **`123.5`** | **`88.2`** | **S+ (if guaranteed!)** |
| **Distance Corners/Str `○`** | `+0.15 m/s` | `6.0s` | `0.360 L` | `100` | **`277.8`** | `194.4` | `138.9` | **S+ Must-Buy** |
| **Tail Held High** | `+0.15 m/s` | `6.0s` | `0.360 L` | `100` | **`277.8`** | `194.4` | `138.9` | **S Must-Buy** |
| **Inherited Unique (`0.25×3s`, e.g. Neo)** | `+0.25 m/s` | `6.0s` | `0.600 L` | `200` | `333.3` | `233.3` | `166.7` | **S (Mid/Carryover)** |
| **Style Corners/Str `○`** | `+0.15 m/s` | `6.0s` | `0.360 L` | `130` | `361.1` | `252.8` | `180.6` | **S Must-Buy** |
| **Marginal `High → Divine Speed`** (spd only)* | `+0.20 m/s` | `6.0s` | `0.480 L` | `200` | `416.7` | `291.7` | `208.3` | **SS+ (Current Spd + 1.5% Heal!)** |
| **Marginal Speed Green `○ → ◎`** | `+20 Spd` | `~25.0s` | `0.252 L` | `110` | `436.5` | `305.6` | `218.3` | **Trap early; OK on Long/drain** |
| **Uma Stan** | `+0.15 m/s` | `6.0s` | `0.360 L` | `160` | `444.4` | `311.1` | `222.2` | **A+ (great non-Front / PDM break)** |
| **Marginal Distance `○ → ◎`** | `+0.10 m/s` | `6.0s` | `0.240 L` | `110` | `458.3` | `320.8` | `229.2` | **Trap vs. new `○`!** |
| **Marginal `Adept → PoC`** (1 proc)* | `+0.20 m/s` | `4.8s` | `0.384 L` | `180` | `468.8` | `328.1` | `234.4` | **A (2× proc on `2400–3200m`!)** |
| **In Body and Mind** (total `170+170`) | `+0.35 m/s` | `4.8s` | `0.672 L` | `340` | `506.0` | `354.2` | `253.0` | **A (accel-zone risk)** |
| **Superb Gait** (total `180+180`) | `+0.35 m/s` | `4.8s` | `0.672 L` | `360` | `535.7` | `375.0` | `267.9` | **S (mid-race Mile/Med!)** |
| **Marginal Style `○ → ◎`** | `+0.10 m/s` | `6.0s` | `0.240 L` | `140` | **`583.3`** | `408.3` | `291.7` | **TRAP unless SP dump** |
| **Firm Conditions `○`** (`+40 Pow`) | `+40 Pow` | accel | `0.143 L` | `90` | `627.6` | `439.3` | `313.8` | **Only for FCM / GW** |
| **Wisdom of the Earth** (base `200+200`) | `+0.35 m/s` | `4.8s` | `0.672 L` | `400` | `595.2` | `416.7` | `297.6` | **A/B+ (scales w/ #skills)** |
| **Wisdom of the Sun** (base `200+200`) | `+0.35 m/s` | `3.6s` | `0.504 L` | `400` | `793.7` | `555.6` | `396.8` | **A/B+ (scales w/ #skills)** |
| **Ignited Spirit SPD** (`1200+` team) | `+0.18 m/s` | `3.6s` | `0.259 L` | `200` | `771.6` | `540.1` | `385.8` | **Trap vs. `○` corners** |
| **Marginal Power Green `○ → ◎`** | `+20 Pow` | accel | `0.069 L` | `110` | **`1587.3`** | `1111.1` | `793.7` | **HARD TRAP (unless unlocking FCM!)** |

*\*Note: `Divine Speed` also grants `+1.5%` HP recovery AND uses `Current Speed` (zero accel-zone waste); `PoC` has a `30s` cooldown enabling double procs on longer tracks. `Wisdom of the Sun` & `Earth` scale slightly upward with total learned skill count.*

**When Double-Circle `◎` Is a Trap vs. Worth Buying:**
- **Trap (Skip `◎`):**
  1. Unbought `○` Distance/Style Corners/Straightaways, `Tail Held High`, `Slipstream`, `Uma Stan`, or `○` Speed Greens still remain (`583 SP/L` for Style `○→◎` is **2.1× worse** than a fresh `100 SP` Distance `○`!).
  2. Team Trials scoring (`umareference.com/skills-spreadsheet`): `Score/SP` drops **more than in half** from `○` to `◎` (Greens: `5.56 → 2.50`; Dist Cor/Str: `5.00 → 2.38`; Style Cor/Str: `3.85 → 1.85`). Always buy more `○` skills over `◎`.
  3. **Power/Guts/Stamina green `◎`** when already surviving and not unlocking a Gold upgrade (`Firm Conditions ○→◎` = `1,587 SP/L`!).
- **Worth Buying (`◎`):**
  1. **`Firm Conditions ◎`** specifically as the mandatory prerequisite to unlock **`Firm Course Menace`** (`130 SP` upgrade for `+60 Spd / +60 Pow` — only `97.6 SP/L` upgrade at `3200m` and `170.6 SP/L` at `2000m`, ignoring the extra `+60 Pow`!).
  2. **Long (`3200m`) Speed Green `○→◎` (`249.4 SP/L`)** or **Distance `○→◎` (`286.5 SP/L`)** *after* all cheap `○` and key Golds are bought—especially with `Lv 4–5` hints + `Fast Learner`.
  3. **Mid-race positioning breakpoints** on Front Runners (where `+0.10 m/s × 6–9.6s` mid-race helps keep `1st` for `Angling and Scheming`) when no unbought `○` mid-race skill exists.
  4. **Final SP remainder drain** (`<120 SP` left after all core buys).

### 2.3 Skill Cost Reconciliation (`src/data/mod.rs` vs. GameTora / `umamusu.wiki`)

Several `base_sp` values in [`src/data/mod.rs:895-929`](file:///home/antigravity/uma-gm-coach-rs/src/data/mod.rs#L895-L929) reflect mixed *upgrade-step vs. total-chain* costs or pre-verified estimates. For OCR price matching (Section 5), use **exact GameTora / `umamusu.wiki` values**:

| Skill | `src/data/mod.rs` `base_sp` | Authoritative (`umamusu.wiki` / GameTora) | Note |
| --- | ---: | ---: | --- |
| `Uma Stan` | `120` | **`160`** | Discrepancy (`+40`) — update before OCR price check |
| `Tail Held High` | `120` | **`100`** | Discrepancy (`-20`) |
| `Groundwork` | `130` | **`100`** | Discrepancy (`-30`) |
| `Nimble Navigator` | `160` | **`150`** | Discrepancy (`-10`); `No Stopping Me!` = `150 (+150)` |
| `Straightaway Spurt` | `160` | **`180`** | Discrepancy (`+20`) |
| `Encroaching Shadow` | `170` | **`180 (+180 = 360)`** | Upgrade step `180`, total chain `360` |
| `High Speed` | `160` | **`200`** | Discrepancy (`+40`) |
| `Divine Speed` | `200` | **`200 (+200 = 400)`** | Repo stores upgrade step only |
| `Firm Course Menace` | `130` | **`130 (+200 = 330)`** | Repo stores upgrade step only (`90+110+130`) |
| `Superb Gait` | `360` | **`180 (+180 = 360)`** | Repo stores total chain (`Graceful` + `Superb`) |
| `In Body and Mind` | `180` | **`170 (+170 = 340)`** | Upgrade step `170` (`Homestretch Haste` + `IBM`) |
| `Concentration` | `160` | **`140 (+140 = 280)`** | Upgrade step `140` (`Focus` + `Concentration`) |
| `Dominator` / `Murmur` / `Keen Eye` | `200` | **`160 (+160 = 320)`** | Upgrade step `160` each; total chain `320` |
| `Wisdom of the Sun / Earth / Sea` | `200` | **`200 (+200 = 400)`** | Repo stores upgrade step only |

---

## 3. Grandmasters Meta: Must-Buy vs. Trap Skills & 2nd Anniversary Evos

### 3.1 Style-Specific Must-Buys vs. Traps

| Style | Core Must-Buys | Conditional / High-Ceiling Picks | Style-Specific Traps |
| --- | --- | --- | --- |
| **Front Runner** | `Angling and Scheming` (inherit), `Groundwork` (`100 SP`) + **3 guaranteed greens**, `Taking the Lead` / `Early Lead`, `Prudent Positioning` + `Dodging Danger` lane-burst combo, `Fast-Paced` / `Escape Artist`, `Concentration` (LoH mandatory) | `Bring on the Banquet!` (CM23 / Long), `Shooting for Victory!` / `Budding Blossom` (Mile), `Top Runner`, `High Voltage` (Mile Feb+), `Restless` (if uphill mid-race) | **Do NOT upgrade** `Prudent Positioning → Center Stage` or `Dodging Danger → Sixth Sense` (breaks cheap early-race combo efficiency); `Leader's Pride` (inconsistent early overtakes); `Wisdom of the Sea` (≠ `Groundwork`!); `Runaway` trait (skips `Wisdom of the Sun` synergy & massive stam tax) |
| **Pace Chaser** | `[Style/Dist] Cor/Str ○`, `Tail Held High`, `Head-On` (`180 SP`), `Straight Descent` / `Determined Descent` (tracks w/ downhill into spurt!), `Gourmand` > `Race Planner` (Med/Long) | `Bring on the Banquet!` (CM23), `Shooting for Victory!` / `Budding Blossom` (Mile/Short), `Nimble Navigator` / `NSM!`, `High Voltage` (Mile Feb+), `Superb Gait` | **`Moving Past, and Beyond` on CM23 Pace** (bad pos range `5–6` vs. fighting Top 3 w/ `Banquet`); `Tactical Tweak` / `Shatterproof` / `Shrewd Step` / `Technician` (mid-race accel = `0 L`!); `Speed Star` alone (`1.8s` short — unless evolved by Doto) |
| **Late Surger** | `Moving Past, and Beyond` + `Let's Pump Some Iron!` (Corner 3 spurt tracks), `Nimble Navigator` / `No Stopping Me!`, `On Your Left!` / `Slick Surge`, `1,500,000 CC`, `Uma Stan`, `Tail Held High` | `Updrafters` / `Furious Feat` (Mile), `Rising Dragon` / `Outer Swell`, `Fast & Furious`, `Claw Forward` (Long), `High Voltage` (if top 5 at spurt on Mile) | `Hard Worker` / `Fighter` (mid-race accel, unless NY Urara Evo); `A Small Breather` / `Relax` (late-race recovery arrives too late to save full spurt timing); `Calm in a Crowd` / `Unruffled` |
| **End Closer** | `Straightaway Spurt` / `Encroaching Shadow` (straight-entry spurt tracks like CM24 Kyoto 3200m!), `Moving Past, and Beyond` + `Iron!`, `Uma Stan`, `Tail Held High`, `Nimble Navigator` / `NSM!` | `Innate Experience` (Long), `Stamina Eater` (Long), `Updrafters` / `Furious Feat` (Mile), `Pororoca Roar` / `Cry of Victory` (Hishi Amazon) | `Masterful Gambit` / `Sturm und Drang` (random late-race Target Speed dead-zone + back-75% req); `Sleeping Lion` (fails if strong mid-race moves you past 75%); `Steadfast` / `Unyielding` (unless Hishi Amazon Evo) |

### 3.2 Distance & Surface Priorities (Global Dec 2026 – Apr 2027)

| Distance / Surface | Must-Have Accel & Speed Core | Recovery Budget | Key Bait / Skip |
| --- | --- | --- | --- |
| **Sprint (`1200m`, LoH #2)** | `Taking the Lead` (Aston Machan Evo `Raise the Pitch`!), `Concentration` (LoH), `Prudent + Dodging` (FR), `Leave a Footprint`, `Meticulous Measures`, `Plan X`, `Blinding Flash` (gamble), Speed Greens `○` | **`0` Golds** | `High Voltage` (**N/A on Sprint!**); `Huge Lead`/`Staggering Lead` (`12.5m` impossible); `Stop Right There!`; long recoveries |
| **Mile (`1600m`, CM #25)** | **`High Voltage`** (Feb 2027, `0.40 m/s² × 1.8s`, pos #1–5), `SFV` / `Budding Blossom`, `Moving Past`, `Furious Feat`, `Changing Gears` (`LOL I'm on FIRE!`), `Dignified Empress`, `Big-Sisterly` | **`0` Golds** (`Divine Speed` optional bonus) | `Mile Maven` / `Productive Plan` (early-race target speed before top speed + `<5s` dead roll); `Keen Eye` on aces (use on debuffers only) |
| **Medium (`2000–2400m`, CM23 / LoH #1)** | `Angling` + `Banquet` (FR/Pace), `Moving Past` + `Iron!` (Late/End), `Nimble Nav` / `NSM!`, `Superb Gait`, `Firm Course Menace` (Firm CM only!), `Divine Speed`, `In Body and Mind` | `0–1` Gold (`+1` safe in LoH random ground) | `Firm Course Menace` on **LoH** (random ground condition!); `Firm`-only greens in LoH; `Wisdom of the Sea`; `Corner Connoisseur` |
| **Long (`2500–3200m`, CM24 Aries)** | **`Encroaching Shadow` / `Straightaway Spurt`** (End), `Claw Forward` (Late), `Sakura Laurel` unique inherit, `Innate Experience`, `Stamina Eater`, **`Stamina Limit Break`** (`>1200` Stam), `Right-Handed ◎` / `Spring ◎` / `Kyoto ◎` | **`2` Golds** (`Swinging Maestro` + kit/Creek) | `Go-Home Specialist` only if downhill is *after* spurt; `Adrenaline Rush` / `Extra Tank` (`0 HP` = already dead); `Breath of Fresh Air` (`straight_random==1` too volatile) |
| **Dirt Mile (`1600m`, CM #26)** | **Copano Rickey green stack (`5–6` greens!)**, `Shine On, Tomakomai!` (Tarumae), `High Voltage`, `SFV` / `Budding Blossom`, `Forward, March!` / `Lead the Charge!`, `Top Pick` | **`0` Golds** | Pure Long/Turf skills; ignoring Dirt fan thresholds (`40k / 60k / 80k`) |

**Grandmasters Scenario Skills Summary** (from [`src/data/mod.rs:896-903`](file:///home/antigravity/uma-gm-coach-rs/src/data/mod.rs#L896-L903) & `umamusu.wiki`):
- **`Divine Speed`** (`200 + 200`, `+0.35 m/s` **Current Speed** × `3.0s` + `1.5%` Heal, dist ≥ `50%`): **SS+ MUST-BUY on every Ace**—*except* **Xmas Oguri Cap** (premature `1.5%` heal desyncs `Festive Miracle`!) and **`564` Debuffers** (dilutes `564` Gold pool!).
- **`Firm Course Menace`** (`130 + 200`, `+60 Spd / +60 Pow` permanent on Firm): **S+ Auto-buy** on Firm CMs (CM23/24/25) when all 3 Goddesses ≥ `Lv3`. **Skip in LoH** (random ground).
- **`In Body and Mind`** (`170 + 170`, `+0.35 m/s` Target Speed × `2.4s` Last Spurt, won GR+WBC+SWBC): **A** finisher; strong on Long where `t_late` is long and dead-zone risk is low.
- **`Wisdom of the Sun`** (Red Lv4+, `200 + 200`, `+0.35+` Target Speed × `1.8s` Mid-Race side-block ≥ `2s`): **#1 Wisdom Gold** generally (scales with #skills), short `1.8s` duration; skip on Runaways.
- **`Wisdom of the Earth`** (Yellow Lv4+, `200 + 200`, `+0.35+` Target Speed × `2.4s` halfway through Late-Race): **Safer & longer** than Sun (`2.4s` vs `1.8s`), great on backliners or when Red `< Lv4`.
- **`Wisdom of the Sea`** (Blue Lv4+, `200 + 200`, `+0.40–0.48 m/s²` × `1.5s` random first half of Early-Race): **HARD TRAP (`C/D`)!** Does *not* replace `Groundwork` (fires randomly after gate delay when acceleration is already ending).

### 3.3 Global Bait / Trap Skills Table

| Skill | Base SP | Why It's a Trap |
| --- | ---: | --- |
| **`Wisdom of the Sea`** | `200 (+200)` | Random first-half Early-Race accel (`1.5s`); fires too late vs. `Groundwork` / `Taking the Lead`. |
| **`Iron Will` / `Lay Low`** | `170 (+170)` / `160` | Unreliable blocked-early condition; easily overflows HP early or fails to proc altogether. |
| **`Frenzied [Style]`** | `130` | **Actively helps opponents** with enough stamina (`+5s` Rushed increases opponent speed!). |
| **`Corner Connoisseur` / `Corner Acceleration ○`** | `180 (+180)` | Almost always fires on Corner 1 / mid-race (`0 L`) unless track enters Late Race right on a corner. *(Exception: Wedding Air Groove Evo `Moonlight Sommelier`.)* |
| **`Straightaway Acceleration` / `Rushing Gale!`** | `170 (+170)` | Random straight across entire track (`>70%` chance outside accel zone!). |
| **`Mile Maven` / `Productive Plan`** | `160 (+160)` | Early-race Target Speed before reaching cruise speed + risk of rolling `<5s` warmup miss. |
| **`Go with the Flow` / `Lane Legerdemain`** | `120 (+120)` | Pure lane movement outside early-race = `0 L` (buy only as desperate SP dump or OG Eishin Evo `Blinding Magia`). |
| **`Sympathy` / `Lucky Seven` / `Super Lucky Seven`** | `70` / `110 (+110)` | Virtually impossible lobby/gate conditions (`Lucky Seven` even rolls a Wit check!). |
| **Vision Golds** (`The Coast Is Clear!`, `Clairvoyance`, `Crusader`) | `110 (+110)` | Field-of-View has **zero** speed/accel effect (`D` tier, only white `Savvy` helps Nice Nature's `ASE`). |
| **`Ignited Spirit SPD`** | `200` | Only `1.8s × 0.18 m/s` (`771.6 SP/L` at `2000m`!). Worse than any `○` Corner/Straightaway. |
| **`Breath of Fresh Air`** | `170 (+170)` | `straight_random==1` triggers on the opening or final straight far too often. |
| **`Soft Step` → `Miraculous Step`** | `160 (+160)` | Early Medium recovery frequently overflows `5.5%` HP. |

### 3.4 2nd Anniversary Evolved Skill Priorities (Global Patch, Dec 2026)

From `uma.guide/guides/evo-release-evaluations` (Dec 2, 2026) and [`src/data/mod.rs:654-693`](file:///home/antigravity/uma-gm-coach-rs/src/data/mod.rs#L654-L693):

| Tier | Trainee | Evolved Skills (`Gold → Evo`) | Competitive Upgrade Impact |
| :---: | --- | --- | --- |
| **S** | **Aston Machan** | `Taking the Lead → Raise the Pitch` (`1.2→4.0s!`), `In High Spirits → Leave a Footprint` (`+Accel`) | Crushes Sprint starts & LoH #2; uncatchable out-the-gate lead. |
| **S** | **Air Groove (Wedding)** | `Big-Sisterly → Dignified Empress` (`2.4→4.0s!`), `Corner Connoisseur → Moonlight Sommelier` | Eliminates Connoisseur gamble w/ guaranteed floor; top Mile Pace. |
| **S** | **Eishin Flash (Val.)** | `Dominator → Recipe for Victory` (**`0.35 m/s` Current Spd × `4.0s`!**), `Flash Forward → Dark Flash` | Turns useless ace debuff into an S-tier Medium finisher nuke. |
| **S** | **Ines Fujin (OG)** | `Restless → Stubborn Sis` (`+Speed`), `Wild Wind → Wind God's Wrath` (`4s` Speed+Debuff) | Dominates Tokyo `2400m` Derby / LoH #1. |
| **A** | **Daitaku Helios** | `Changing Gears → LOL I'm on FIRE!`, `Reckless Charge → DW I'm on It!` (both `2.4→4.0s!`) | Two `4.0s × 0.35 m/s` mid-race Mile cannons. |
| **A** | **Meisho Doto (OG)** | `Speed Star → Right on the Dot` (`1.8→4.0s!`), `Indomitable → I-I'm Doing My Best!` | Fixes `Speed Star`'s biggest weakness (`1.8s` fizzle). |
| **A** | **Hishi Amazon (OG)** | `Unyielding → Cry of Victory` (overtake rework), `Sturm und Drang → Pororoca Roar` | Fixes broken End Closer trigger; `+0.9 m/s` late-race combo. |
| **A** | **Hishi Akebono** | `Perfect Prep! → Full Tank!` (`0.15 m/s × 4s`), `Gourmand → Always Hungry` | Strong Sprint Pace; note `Always Hungry` isn't worth `360 SP` on Sprint yet. |
| **A** | **Bamboo Memory** | `Full of Vigor → Ready for a Red-Hot Tech!`, `Rising Dragon → Peak Discipline` (both `+Accel`) | Adds Final-Corner Accel for Mile carryover/spurt transitions. |
| **A** | **Eishin Flash (OG)** | `Lane Legerdemain → Blinding Magia` (**`0.25 m/s` Current Spd**), `IBM → On My Honor` | Huge cheap late-race upgrade; synergetic w/ GM `IBM`. |
| **A** | **Haru Urara (NY)** | `Hard Worker → I'll Do My Very Best!` (PDM break + Accel), `Look, Look!` | Niche monster; limited by Sprint/Mile shorter PDM. |
| **A** | **Maruzensky (OG)** | `Step on the Gas! → Revved Up Red-Hot` (reworked to 1st-place Speed), `Let's Floor It, Baby!` | Converts unusable Front accel into Mile mid-late speed. |
| **A/B** | **Symboli Rudolf (OG)** *(Ace)* | `Dominator → Eyes of an Emperor` (**`0.45 m/s` Current Spd**), `PoC → Unquestioned Might` | Strong **if Ace** on Medium—**STILL DO NOT EVOLVE if Debuffer!** |

### 3.5 "DO NOT EVOLVE" Traps (Debuffer & Economy Rules)

| Base Gold Skill | Trainee | Evolved Name | What Evolution Changes | Rule |
| --- | --- | --- | --- | --- |
| **`Dominator`** (`-0.25 m/s` AoE) | **Grass Wonder (OG)** | `Yamato Nadeshiko` | Removes debuff → `0.45 m/s` Target Speed (`3.0s`, random late-race Med) | **DO NOT EVOLVE on Debuffer!** (Even on Ace, `320 SP` random Target Speed has dead-zone risk.) |
| **`Dominator`** (`-0.25 m/s` AoE) | **Agnes Tachyon (OG)** | `Latent One` | Removes debuff → Target Speed (random late-race Med) | **DO NOT EVOLVE on Debuffer!** (Same dead-zone risk on Ace.) |
| **`Dominator`** (`-0.25 m/s` AoE) | **Symboli Rudolf (OG)** | `Eyes of an Emperor` | Removes debuff → **`0.45 m/s` Current Speed** | **DO NOT EVOLVE on Debuffer!** *(Evolve ONLY when building Ace Rudolf.)* |
| **`Mystifying Murmur`** (`-3%` HP) | **Nice Nature (OG)** | `Cynical Charm` | Removes `-3%` HP drain → `+0.40 m/s² × 4.0s` accel **when blocked ≥ `1s` late-race** | **DO NOT EVOLVE on Stamina Debuffer!** |
| **`Mystifying Murmur`** (`-3%` HP) | **Mayano Top Gun (Wed.)** | `Soft White Whisper` | Adds minor self-speed while blocked (still requires `blocked_front ≥ 1s`) | **D-tier Trap:** skip evolving on pure stam-killer builds (`uma.guide`). |
| **`All-Seeing Eyes`** (`-3%` HP) | **Mejiro Dober** | `Cold Look` | Converts debuff → `0.15 m/s` Current Spd (`3.0s`) for `360 SP` | **Trap on Ace** (`360 SP` too expensive!) & **do not evolve** if debuffing. |

> **Critical reminder:** If you use any automated end-of-career workflow, **disable** "auto-evolve all skills" on Debuffer runs! Pick **"Don't evolve"** manually on every red debuff row.

---

## 4. Pro-Player Mid-Run vs. Post-Finale Skill-Buying Sequence

### 4.1 Unlocking Mejiro Ramonu SSR Wit (`+4% TE` per Speed Skill, Max `+20%`)

MLB **Mejiro Ramonu [Radiant]** (`35% FB`, `Lv 4` Hints, `60%` Hint Freq, `+1 SP Bonus`, `+2 Wit`, `50` SPrio, `5% RB`) gains **`+4%` Training Effectiveness** for every *acquired* skill with a **velocity-increasing component** (`Target Speed` or `Current Speed`), up to **`5` skills (`+20% TE`)**:

- **What COUNTS (`unique_is_speed`):** Trainee's own unique **if** it increases speed (e.g., Oguri Cap, NY Kitasan, Mr. C.B. → need **`4` buys**; Seiun Sky, Mejiro Dober, Agnes Tachyon, Sakura Laurel → need **`5` buys**—already tracked by `deck_telemetry().ramonu_target` in [`src/core/mod.rs:300`](file:///home/antigravity/uma-gm-coach-rs/src/core/mod.rs#L300)!). Hybrid skills that include speed *plus* another effect also count (e.g., `U=ma2`, `High Speed`, `Speed Eater`).
- **What does NOT count:** Pure acceleration (`Angling and Scheming`, `Moving Past`, `Groundwork`, `Straightaway Spurt`), pure greens (`Right-Handed ○`, `Firm Conditions`), pure recoveries (`Corner Recovery ○`), lane movement (`Prudent Positioning`), `Focus` / `Concentration`, and pure debuffs (`Hesitant`, `Dominator`).
- **Exact Ramonu 9-Skill Hint Pool (`Lv 4` = `35%` off immediately!):** `All I've Got`, `Focus`, `Graceful Gait`, `Medium Straightaways ○`, `Mile Corners ○`, `Mile Straightaways ○`, `Shifting Gears`, `Steady Gait`, `Straightaway Adept`.
  - **Mile/Medium aces:** Ramonu hands out `Lv 4` velocity hints constantly—**buy them immediately** to hit `4/5` (or `5/5`) right after **Classic Inspiration 1** *and* **prune Ramonu's pool** so remaining hints funnel into missing core skills!
  - **Sprint/Long aces (the Ramonu trap):** Ramonu's *only* non-Mile/Med velocity hint is `Straightaway Adept` (`170 SP` → `110 SP` at Lv4). **Never buy dead Mile/Med skills** just for `+4% TE`—source your 4–5 early velocity skills from `High Speed` (if obtained from NY/Progenitors at Lv3), `Straightaway Adept`, `Corner Adept ○`, `Tail Held High`, `Uma Stan`, or your target Distance/Style `○` hints from Blue Wisdom / other cards.
- **Note on flooring:** `+4% TE` on a `12`-gain off-specialty click yields `12.48 → 12` (no visible jump until paired with higher bases/rainbows), so early Jr buys on low-stat turns are strictly lower priority than waiting for **`Classic Apr` Inspiration 1** unless a skill is already at `Lv 4–5` hint!

### 4.2 Mid-Run vs. Post-Finale Buying Decision Tree

| Career Window | Buy Now? | Rationale |
| --- | --- | --- |
| **Jr Year (`T1–GR`)** | **Hold SP** (exception: `Lv 4–5` must-buy core speed from Ramonu/Slot #1) | Training bases are low (`Lv 1–2`); `Fast Learner` may still drop; `Classic Apr` Inspiration 1 floods white sparks. |
| **Classic Apr (`Insp. 1` → Summer 1)** | **Buy `4` (or `5`) Velocity Skills** (prefer `Lv 4–5` hints first!) | Activates full Ramonu **`+20% TE`** before Classic Summer 1 (`Lv 5` facilities) & Senior Year! Also clears hint pools for Blue Wisdom floods. |
| **Classic Late Dec – Sr Early** | **Conditional recovery/race-consistency buy only** | Only spend extra SP early if struggling to win **Kikuka Sho / Spring Tenno Sho** (`Corner Recovery ○` / `Swinging Maestro`) or secret event G1s (e.g., Taishin's Nikkei Sho). Losing an objective/year-end race costs far more SP (`-20` to `-30` + missed Goddess rewards) than saving `10%` on one recovery. |
| **Senior Apr (`Insp. 2`) → Finale T0** | **Hold EVERYTHING else** (except finishing `5/5` Ramonu if somehow still missing, or buying `Divine Speed`/`High Speed` prerequisite? No—wait until Finale!) | Maximizes odds of **Fast Learner** (`+15–17%` SP stretch at Lv4–5) and higher hints from **Blue Wisdom** / **SWBC** / **Those Who Ran Before (`Lv 3` Gold hint at Sum ≥ `12`!)**. |
| **Post-Finale Shop (`GM Race Complete`)** | **Full Optimal Drain Sequence (below)** | All hints, `Fast Learner`, `Firm Course Menace`, `In Body and Mind`, and `Wisdom` are finalized. |

### 4.3 Post-Finale SP Drain Priority Order

1. **Mandatory Survival / Trigger Core:** Stamina recoveries required by [`evaluate_race_physics`](file:///home/antigravity/uma-gm-coach-rs/src/core/race.rs#L191) (e.g., `2` Golds on `CM24 3200m`; `0` on Mile/Sprint) + **`Groundwork` + `3` guaranteed greens** (Front) + **`Concentration`** (LoH).
2. **Guaranteed Accel Zone Triggers:** `Angling and Scheming`, `Moving Past`, `Let's Pump Some Iron!`, `Encroaching Shadow`/`Straightaway Spurt`, `High Voltage` (Mile), `SFV`/`Budding Blossom`, `Straight/Determined Descent`, `Nimble Navigator`/`No Stopping Me!`.
3. **Scenario SS+ & High-ROI `Current Speed` / Evolvable Golds:** `Divine Speed` (skip XOguri / debuffers!), `Firm Course Menace` (Firm CMs only; skip LoH!), and trainee **S/A-tier Evolvable Golds** (e.g., `Raise the Pitch`, `Dignified Empress`, `Recipe for Victory`, `LOL I'm on FIRE!`).
4. **Tier-1 Efficiency Whites (`<300 SP/L` at `2000m`):** Guaranteed **`○` Speed Greens** (`Right/Left`, `Season`), `[Distance] Cor/Str ○`, `Tail Held High`, `Lone Wolf` (`70 SP` deny/gain!), then `[Style] Cor/Str ○`, `Uma Stan`, `Slipstream`, `Playtime's Over!`.
5. **High-Value Mid-Race / Carryover Golds:** `Superb Gait`, `Bring on the Banquet!` (CM23), `Escape Artist`, `Fast & Furious`, `In Body and Mind`, `Wisdom of the Earth/Sun` (when surplus SP).
6. **Remainder Drain (0/1 Knapsack):** Run leftover SP (`~150–400 SP`) through marginal `○→◎` upgrades (prefer Speed Greens on Long > Distance > Style; **never** `Power ○→◎` unless unlocking FCM) and low-priority `○` velocity fillers so **remaining SP ≈ `0`**.

### 4.4 The Debuffer "0 Extra Gold" Rule for `564 Escapades`

Summer Gold Ship's inherited unique **`564 Escapades`** randomly triggers **`1` unused Gold skill** in the **second half of the race, ignoring all activation conditions** (distance, style, position, and blocked status!). *(Native Summer Golshi triggers `2` Golds; inherited triggers `1`.)*

If you buy *n* Gold skills on a debuffer, the chance that `564 Escapades` fires your target debuff Gold is **strictly diluted by pool size**:

| Target Build | Gold Skills Bought | `P(564 → Dominator)` | `P(564 → Any Debuff Gold)` | Verdict |
| --- | --- | ---: | ---: | --- |
| **CM24 Long (`3200m`) Pure Dom** | **`Dominator` ONLY** (`1` Gold) | **`100%`** | **`100%`** | **OPTIMAL** — Drop `Gold City Spd` (`Keen Eye`)! |
| **CM23/Med Hybrid (`2000–2400m`)** | `Dominator` + `Keen Eye` (`2` Golds) | `50%` | **`100%`** | **OPTIMAL** — `Keen Eye` fires off-distance (`Mile` skill on `Med`)! |
| **Med + Accidental `Divine Speed`** | `Dom` + `Keen Eye` + `Divine Speed` (`3` Golds) | `33%` | `67%` | **33% WASTE!** Never buy `Divine Speed`! |
| **Med + `Divine Speed` + `Maestro` + `Sun`** | `5` Golds | `20%` | `40%` | **BRICKED DEBUFFER** (`60%` dead rolls!) |

*(Note: Debuffers ignore Ramonu's 5-Speed-skill rule and ignore stat caps—spam **Blue Wisdom** all run for hint floods across `Hesitant ×4`, `Subdued ×4`, `Flustered`, `Sharp Gaze`, `Tether`, `Murmur`, and register `Grass Wonder`/`Tachyon`/`Rudolf` as **End Closer** so they stay in positions `6–9` for `Dominator`.)*

> **Stamina-Killer Exception (Nice Nature / Wed. Mayano):** For `Mystifying Murmur` (`-3%` HP, blocked ≥ `1s` mid-race), `564` rescues missed blocks **only** if you keep extra Golds at `0` (and on Nice Nature keep `Late Surger` for `All-Seeing Eyes`!). Still **DO NOT** buy `Divine Speed`, `Swinging Maestro`, or `Wisdom of the Sun/Earth`, and **DO NOT** evolve `Murmur` or `ASE`.

---

## 5. Concrete Engineering Spec: Live Skill-Shop & `!`-Hint-Bubble OCR + SP-to-Lengths Scoring

This spec extends [`uma_gm_coach`](file:///home/antigravity/uma-gm-coach-rs/Cargo.toml) **without adding any external crate dependencies** (reuses `image 0.25`, `strsim 0.11`, and Windows WinRT `OcrEngine` in [`src/platform/windows.rs`](file:///home/antigravity/uma-gm-coach-rs/src/platform/windows.rs)).

### 5.1 Current Codebase Gaps

| Module | Current State | Gap to Close |
| --- | --- | --- |
| [`src/data/mod.rs`](file:///home/antigravity/uma-gm-coach-rs/src/data/mod.rs) | `SkillDef` has only `id, name, base_sp, tier, timing, verdict, is_trap, note` (33 entries, some cost discrepancies per §2.3). | Needs physics params (`dv`, `accel`, `base_dur_s`, `effect_kind`, `phase`, `styles`, `dists`, `upgrade_from`, `counts_for_ramonu`, `evo_trap_debuff`) + `~180–250` common CM/LoH skills (or `master.mdb` import). |
| [`src/core/mod.rs`](file:///home/antigravity/uma-gm-coach-rs/src/core/mod.rs) | `discounted_sp` uses `f32` floor (off-by-1 at `Lv 4` no-FL: `180→116`, `360→233`; `f64` drifts at `Lv 3`); no SP-to-Lengths scorer or knapsack optimizer. | Switch to exact integer math, add `score_skill_lengths()` + `optimize_skill_plan()` (0/1 knapsack with upgrade-chain dependencies). |
| [`src/state.rs`](file:///home/antigravity/uma-gm-coach-rs/src/state.rs) | `RoiSet` has single monolithic `skill_area`. | Needs `skill_shop_sp_balance`, `skill_rows_roi`, `support_cards_col` (for `!`-hint-bubbles), and `SkillShopRow` scan buffer. |
| [`src/vision/mod.rs`](file:///home/antigravity/uma-gm-coach-rs/src/vision/mod.rs) | `match_skills()` only matches flat OCR name strings; ignores prices, `Lv N`, `○/◎`, and `Purchased`/`Evolvable` ribbons. | Needs sub-2ms `!`-bubble HSV detector, per-row shop slicer, price/hint parser, and multi-scroll deduplicating accumulator. |
| [`src/platform/windows.rs`](file:///home/antigravity/uma-gm-coach-rs/src/platform/windows.rs) | `recognize_bgra()` returns flat `res.Text()`. | Needs `recognize_bgra_lines()` returning `(text, rect_px)` per `OcrLine`/`OcrWord` so prices and `Lv N` stay paired to the correct row. |

### 5.2 Extended Data Schema (`src/data/mod.rs` & `src/core/mod.rs`)

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SkillKind {
    TargetSpeed,
    CurrentSpeed,
    Accel,
    HybridSpeedAccel,
    GreenStat(u8),   // 0=Spd, 1=Stam, 2=Pow, 3=Guts, 4=Wit
    RecoveryPct,     // value stored as basis points: 150 = 1.5%, 550 = 5.5%
    DebuffSpeed,     // value stored as negative m/s
    DebuffHpPct,     // value stored as negative basis points
    StartDelay,      // Focus / Concentration
    VisionOrLane,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SkillPhase { Early, Mid, MidCarryover, LateAccel, LateCruise, Any, Start }

#[derive(Debug, Clone)]
pub struct SkillPhysics {
    pub kind: SkillKind,
    pub base_sp_step: u32,            // authoritative GameTora step cost (e.g. 180 for PoC, not 360)
    pub upgrade_from: Option<&'static str>, // parent skill ID (e.g. ○ -> ◎, White -> Gold)
    pub dv_mps: f64,                  // velocity delta (+ or -)
    pub da_mps2: f64,                 // acceleration delta
    pub base_dur_s: f64,              // duration at 1000m
    pub stat_bonus: i32,              // +40 / +60 / -100 etc. for greens/debuffs
    pub phase: SkillPhase,
    pub cond_reliability: f64,        // default P_cond in [0.0, 1.0] for target archetype
    pub style_mask: u8,               // bitmask: 1=Front, 2=Pace, 4=Late, 8=End, 15=All
    pub dist_mask: u8,                // bitmask: 1=Spr, 2=Mile, 4=Med, 8=Long, 15=All
    pub firm_only: bool,              // true for Firm Conditions / FCM
    pub counts_for_ramonu: bool,      // true iff Target/Current Speed component > 0
    pub is_gold: bool,                // true for 564 Escapades dilution accounting
    pub evo_trap_debuff: bool,        // true for Dominator, Mystifying Murmur, ASE
    pub has_30s_cd: bool,             // true for Adept/PoC double-proc eligible on >=2400m
}
```

**Fix integer truncation in `discounted_sp` (`src/core/mod.rs`):**

```rust
pub const HINT_DISCOUNT_PCT: [u32; 6] = [0, 10, 20, 30, 35, 40];

pub fn discounted_sp_exact(base: u32, hint: u8, fast_learner: bool) -> u32 {
    let pct = HINT_DISCOUNT_PCT[hint.min(5) as usize] + if fast_learner { 10 } else { 0 };
    let keep = 100u32.saturating_sub(pct).max(10);
    (base * keep) / 100 // exact integer truncation; 180 @ Lv3 = 126, 90 @ Lv3 = 63
}
```

### 5.3 Live `!`-Hint-Bubble Detector (`src/vision/mod.rs`)

Runs alongside existing sub-1ms `classify_shard_bar` and `detect_energy_pct` on the **Training screen** (`< 2 ms` budget per frame):

1. **ROI (`RoiSet::support_cards_col`):** Right-side vertical stack of the 5–6 support portraits present on the hovered facility (normalize presets for `Portrait9x16` and `LandscapeSteam16x9`).
2. **Per-slot HSV probe:** Slice `support_cards_col` into `5` equal vertical portrait bands (`slot_0..slot_4`, padded for overflow). Within the top-right corner sub-box of each portrait (`[0.62..0.98] × [0.02..0.42]`), count pixels matching Umamusume's **`!` Hint Bubble** signature:
   - Bright yellow/amber pill border/fill (`H ∈ [38°, 58°]`, `S > 0.65`, `V > 0.80`) **OR** coral/red `!` exclamation glyph core (`H ∈ [0°, 16°] ∪ [342°, 360°]`, `S > 0.68`, `V > 0.72`).
   - Require `amber_ratio ≥ 0.14 && red_ratio ≥ 0.05` inside the sub-box (eliminates rainbow aura false positives).
3. **Output & Turn-EV Integration:**
   - Emit `HintBubble { slot_idx: usize, conf: f32, is_blue_wisdom_burst: bool }`.
   - Feed `hint_count` (and *which* deck card has `!`) into `evaluate_turn()` (`src/core/mod.rs:1002`): replace boolean `o.hint` flat `+7/+11/+28` with **`Σ (hint_value(card.hl, card_is_ramonu, is_debuff, stage))`**—e.g. MLB Ramonu `!` (`HL4`) in Classic before `5/5` speed skills scores `+22`, whereas a saturated card at `HL0` scores `+5`. When `active_wisdom == ActiveWisdom::Blue`, every non-Group card on the facility is guaranteed to drop `!` simultaneously.

### 5.4 Skill-Shop Row OCR & Multi-Scroll Stitching Pipeline

1. **New `RoiSet` entries (`src/state.rs`):**
   - `skill_shop_sp_balance`: top-left SP balance counter (`"1,842"`).
   - `skill_rows_roi`: scrollable list rectangle (covers `4–5` visible rows).
2. **Line-preserving WinRT OCR (`src/platform/windows.rs`):**
   - Add `OcrLineBox { text: String, x: u32, y: u32, w: u32, h: u32 }` via `res.Lines()` → `line.Words()` bounding rects. Keep `crop_bgra_upscaled(..., scale = 2)` for crisp UI text.
3. **Row segmentation (`src/vision/mod.rs`):**
   - Detect horizontal bright-cream/white card dividers across `skill_rows_roi` via row-mean luminance (`V > 0.88`, `S < 0.12`) to split the frame into individual `RowBox` bands (robust to scroll offset!).
   - Inside each `RowBox`:
     - **State ribbon (HSV, `<0.1 ms`):** Orange/gold `"Ready to evolve!"` / `"Evolvable"` badge (`H ∈ [24°, 44°]`), muted grey `"Acquired"` button (`S < 0.10, V ∈ [0.45, 0.72]`), or active green `"+"` button (`H ∈ [85°, 130°], S > 0.45`).
     - **Circle glyph (`○` vs `◎`):** Inspect the rightmost `36px` (scaled) of the title span—measure radial stroke ring count (`1` concentric bright ring = `○`, `2` = `◎`), falling back to `norm_text` / regex if OCR emits `"O"` vs `"0"` / `"OO"`.
     - **Skill Name:** Fuzzy-match left-region OCR text against `SKILLS` using existing `fuzzy_score()` (`≥ 0.72` threshold, disambiguating `○`/`◎` by detected glyph).
     - **Hint Badge (`Lv 1..5`):** Regex `lv\s*([1-5])` on small yellow/orange pill in the mid-right sub-region.
     - **SP Cost:** `parse_numbers()` on right-hand cost box (`[10..=400]`).
4. **Auto-Detect `Fast Learner` Cross-Check:**
   - For every matched row with valid `(base_sp_step, hint_lv, ocr_sp)`:
     - Compare `ocr_sp` against `discounted_sp_exact(base, hint, false)` vs `discounted_sp_exact(base, hint, true)`.
     - If `≥ 2` rows match `fast_learner = true` (`±1 SP` tolerance), automatically flip a live session banner **`Fast Learner Detected (-10% additive)`** and recalculate all costs!
5. **Multi-Scroll Stitching (`HashMap<String, SkillShopRow>`):**
   - As the user scrolls the skill shop (auto-scan every `600–800 ms` or manual `F8` in `ScanMode::Skills`), upsert rows keyed by canonical `skill.id`, preserving highest-confidence `hint_lv` and `ocr_sp` and flagging any row where `ocr_sp` disagrees with DB cost by `>5 SP` (catches patch cost changes).
   - Provide a `"Clear Shop Scan"` button when entering a new career.

### 5.5 Automatic SP-to-Lengths Scorer & 0/1 Knapsack Optimizer (`src/core/mod.rs`)

```rust
pub struct CourseSkillContext {
    pub target_id: String,
    pub dist_m: u32,
    pub is_dirt: bool,
    pub firm: bool,
    pub is_loh: bool,
    pub style: Style,
    pub base_wit: f64,
    pub raw_stats: [u32; 5],
    pub sp_budget: u32,
    pub fast_learner: bool,
    pub need_gold_recs: u8,         // from evaluate_race_physics().req_stam_debuffed gap
    pub ramonu_speed_skills_have: u8,
    pub ramonu_target: u8,          // 4 if unique_is_speed else 5
    pub mid_run: bool,              // true before Finale complete
    pub has_564_inherit: bool,
    pub is_xoguri: bool,
}

pub fn expected_lengths(sk: &SkillPhysics, ctx: &CourseSkillContext) -> f64 {
    if ctx.is_debuffer() {
        return score_debuff_lengths(sk, ctx); // penalize non-debuff Golds (-999 L if has_564_inherit!)
    }
    if (sk.style_mask & style_bit(ctx.style)) == 0 || (sk.dist_mask & dist_bit(ctx.dist_m)) == 0 {
        return 0.0;
    }
    if sk.firm_only && !ctx.firm {
        return 0.0; // LoH random ground guard!
    }
    if ctx.is_xoguri && sk.id == "sk_ds" {
        return -10.0; // Divine Speed heal desync trap
    }
    let p_wit = wit_skill_proc_pct(ctx.base_wit) / 100.0;
    let t = sk.base_dur_s * (ctx.dist_m as f64 / 1000.0);
    let cd_mult = if sk.has_30s_cd && ctx.dist_m >= 2400 { 1.65 } else { 1.0 }; // partial 2nd-proc EV
    let raw_l = match sk.kind {
        SkillKind::CurrentSpeed => (sk.dv_mps * t) / 2.5,
        SkillKind::TargetSpeed => {
            let phase_factor = match sk.phase {
                SkillPhase::LateAccel => 0.25,     // heavy dead-zone penalty
                SkillPhase::MidCarryover => 1.85,  // carryover multiplier (§1.4)
                _ => 0.96,                         // ramp/decel edge loss
            };
            (sk.dv_mps * t / 2.5) * phase_factor * cd_mult
        }
        SkillKind::Accel => simulate_accel_ev_lengths(sk, ctx), // 1ms Euler integration (§1.3)
        SkillKind::GreenStat(stat_idx) => green_stat_lengths(stat_idx, sk.stat_bonus, ctx), // p_wit = 1.0!
        SkillKind::RecoveryPct => if ctx.need_gold_recs > 0 { 12.0 } else { 0.0 },
        _ => 0.0,
    };
    let eff_wit = if matches!(sk.kind, SkillKind::GreenStat(_)) { 1.0 } else { p_wit };
    raw_l * sk.cond_reliability * eff_wit
}
```

**Upgrade-Chain Knapsack Formulation:**
Because `○ → ◎` and `White → Gold` require purchasing the prerequisite *first*, model each upgrade family as a **Multiple-Choice Knapsack (MCKP)** group:
- Each family offers mutually exclusive tiers: `[None (0 SP, 0 L), Tier1 (cost₁, L₁), Tier1+Tier2 (cost₁+cost₂, L₁+L₂_marg)]` (plus `Tier3` for `Firm Conditions ○ → ◎ → FCM`).
- Solve exactly via dynamic programming (`dp[sp]`, `O(groups × sp_budget)`, where `sp_budget ≤ 6000` → **`< 1 ms` in release Rust**!).
- **Mid-run mode (`ctx.mid_run == true`):** Override DP to surface only (a) `Lv 4–5` velocity skills until `ramonu_speed_skills_have == ramonu_target`, and (b) recovery warning if `need_gold_recs > 0` before Long career races.
- **Debuffer mode (`is_debuffer_target`):** Hard-exclude `is_gold && !is_debuff_gold` whenever `has_564_inherit == true`, rank pure debuff whites (`Hesitant ×4`, `Subdued ×4`) by `SP/L` & lobby share, and display a red **`DO NOT EVOLVE`** badge next to `Dominator` and `Mystifying Murmur`.

### 5.6 Overlay UX, Performance Budget & Test Plan

- **Overlay additions (`src/ui/mod.rs`):**
  - Compact **Skill Shop table** sorted by `EV_L / 100 SP` with columns: `Buy?` (Knapsack pick checkmark), `Skill`, `Lv`, `Cost SP` (green if matches DB, amber if OCR mismatch), `Est. +L`, `SP/L`, `Tag` (`CORE`, `CARRYOVER`, `RAMONU 3/4`, `TRAP`, `NO-EVO`).
  - Summary header: `Budget: 2,480 SP | Planned: 2,465 SP (15 left) | Total Gain: +9.84 L | Fast Learner: ON`.
- **Latency budget:** `!`-bubble HSV check `< 2 ms`; single shop screenshot WinRT OCR + parse `< 35 ms`; MCKP DP solve `< 1 ms`.
- **Unit & Fixture Tests (extending [`tests/core_and_vision.rs`](file:///home/antigravity/uma-gm-coach-rs/tests/core_and_vision.rs)):**
  1. `discounted_sp_exact` test asserting `180 @ Lv3 = 126`, `90 @ Lv3 = 63`, `180 @ Lv4 = 117`, `360 @ Lv4 = 234`, `200 @ Lv5 + FL = 100`, `360 @ Lv3 = 252`.
  2. `expected_lengths` test confirming `Dist Corner ○` beats `Style ○→◎` at `2000m`, `Firm ○→◎` < `0.08 L` delta, `Wisdom of the Sea` flagged trap, `Divine Speed` negative on XOguri, non-debuff Golds blocked on `564` debuffers.
  3. `mckp_knapsack` test confirming `○→◎` is never chosen ahead of an unbought higher-`L/SP` `○` skill, and `FCM` is correctly priced as the full `○+◎+FCM` bundle unless `◎` is already acquired.
  4. Synthetic RGBA fixture tests for `!`-bubble HSV detection (positive amber+red pill vs. negative rainbow glow) and multi-scroll shop row deduplication + `Fast Learner` auto-inference.
  5. Note Windows-only `OcrLineBox` verification: gate WinRT calls behind `#[cfg(windows)]` with a stub trait in [`src/platform/stub.rs`](file:///home/antigravity/uma-gm-coach-rs/src/platform/stub.rs) so `cargo test` runs on Linux CI.

---

## Sources

- **GameTora** — [Grandmasters Scenario](https://gametora.com/umamusume/grand-masters), [Skill List](https://gametora.com/umamusume/skills), [Skill Condition Viewer](https://gametora.com/umamusume/skill-condition-viewer), [Race Mechanics Handbook](https://gametora.com/umamusume/race-mechanics)
- **Umamusume Wiki (`umamusu.wiki`)** — [List of Skills](https://umamusu.wiki/Game:List_of_Skills), [Divine Speed](https://umamusu.wiki/Game:Skills/202551), [Firm Course Menace](https://umamusu.wiki/Game:Skills/200154), [Firm Conditions](https://umamusu.wiki/Game:Skills/200151), [Uma Stan](https://umamusu.wiki/Game:Skills/201591), [Tail Held High](https://umamusu.wiki/Game:Skills/201611), [Wisdom of the Sun](https://umamusu.wiki/Game:Skills/210261), [Wisdom of the Earth](https://umamusu.wiki/Game:Skills/210281), [Dominator](https://umamusu.wiki/Game:Skills/201151), [Mystifying Murmur](https://umamusu.wiki/Game:Skills/201161), [Keen Eye](https://umamusu.wiki/Game:Skills/200691), [Yamato Nadeshiko](https://umamusu.wiki/Game:Skills/101101111), [Cynical Charm](https://umamusu.wiki/Game:Skills/106001111), [Soft White Whisper](https://umamusu.wiki/Game:Skills/102402111), [High Voltage](https://umamusu.wiki/Game:Skills/202671)
- **GameTora Characters** — [Gold Ship (Summer) — `564 Escapades`](https://gametora.com/umamusume/characters/100702-gold-ship)
- **`uma.guide`** — [Skills Explained](https://uma.guide/guides/skills), [Velocity Skills](https://uma.guide/guides/skills-velocity), [Acceleration Skills](https://uma.guide/guides/skills-acceleration), [Recovery Skills](https://uma.guide/guides/skills-recovery), [Race Mechanics](https://uma.guide/guides/race-mechanics), [Evolved Skill Evaluations (Dec 2026)](https://uma.guide/guides/evo-release-evaluations), [Symboli Rudolf](https://uma.guide/characters/101701)
- **Umamusume Reference Guide & Umalator** — [Skills Tier List & Spreadsheet](https://www.umareference.com/skills-spreadsheet), [Debuff Builds](https://www.umareference.com/guide/support-card-builds/debuff-builds), [Umalator Global (`alpha123/uma-tools`)](https://alpha123.github.io/uma-tools/umalator-global/)
- **Card & Skill DBs** — [Mejiro Ramonu [Radiant] (`umacaratcalculator`)](https://umacaratcalculator.com/app/cards/30134), [Wisdom of the Sea (`umacaratcalculator`)](https://umacaratcalculator.com/app/skills/210271), [Symboli Rudolf (`umacaratcalculator`)](https://umacaratcalculator.com/app/umas/101701)
- **Community Math & Pro Guides** — [`neru` — Fast Learner × Hint Level Effective SP Multiplier (`note.com`)](https://note.com/huge_gnu1789/n/n9bb277333a1c), [Additive Fast Learner Verification (`r/UmaMusume`)](https://www.reddit.com/r/UmaMusume/comments/1ny7jar/discrepancies_with_skill_costs/), [Ramonu Wit Unique Testing (`r/UmamusumeGame`)](https://www.reddit.com/r/UmamusumeGame/comments/1yap0zo/how_do_i_actually_use_ramonu_wit/), [564 Escapades Pool Mechanics (`r/UmamusumeGame`)](https://www.reddit.com/r/UmamusumeGame/comments/1upgu4b/which_skills_do_546_escapades_not_proc/), [Skill Knapsack Architecture Reference (`uma-android-automation`)](https://github.com/steve1316/uma-android-automation/blob/master/HOW_IT_WORKS.md)
