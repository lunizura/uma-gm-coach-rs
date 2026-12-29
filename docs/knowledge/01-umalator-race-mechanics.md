# 01 — Umalator Tick-by-Tick Race Mechanics & Rust Simulator Blueprint

> **Scope:** Deep specification of Cygames' frame-by-frame Umamusume race simulation physics (`dt = 1/15 s ≈ 0.06667 s`) beyond the closed-form estimator currently in [`src/core/race.rs`](../../src/core/race.rs), calibrated for **Umamusume: Pretty Derby Global** (*Grandmasters: Legacies Immortal*, Dec 2026 – Apr 2027, post-1st/2nd Anniversary mechanics).
>
> **Notation & Units:** Distance in meters (`m`), speed in `m/s`, acceleration in `m/s²`, **1 Horse Length (`bashin`) = `2.5 m`**, **1 Course Width = `11.25 m`**, **1 Horse Lane = `1/18` Course Width = `0.625 m`**. Races consist of **24 equal sections** grouped into 4 phases: Opening Leg (Phase `0`, Sec `1–4`, `0%–16.7%`), Middle Leg (Phase `1`, Sec `5–16`, `16.7%–66.7%`), Final Leg (Phase `2`, Sec `17–20`, `66.7%–83.3%`), and Last Spurt Phase (Phase `3`, Sec `21–24`, `83.3%–100%`).
>
> **Stat Tiers:** `RawStat` (UI panel) → halve excess above `1200` (`eff_stat`) → add Unity/scenario bonuses → multiply by `MoodCoef` (`0.96–1.04`) and clamp `[1, 2000]` to get `BaseStat` (used for **Wit skill checks**) → apply surface/ground/course modifiers & clamp `[1, 2000]` to get `AdjustedStat` (`AdjustedWit` also multiplies by `StrategyProf`: `S=1.1, A=1.0, B=0.85, C=0.75, ...`) → add green-skill bonuses to get `FinalStat`. *(Exception: Stamina Limit Break and Conserve Power check unhalved base+skills > `1200` — see §4.)*

---

## 1. Position Keeping, Spot Struggle & Dueling

### 1.1 Opening/Mid-Leg Position Keeping (Sections `1–10`, `0%–41.67%`)

Position Keep modifies `TargetSpeed` multiplicatively (`BaseTargetSpeed * PositionKeepCoef`) across **Sections 1–10** (e.g., `0–833 m` on a `2000 m` track; `0–1333 m` on `3200 m`). None of these modes change base strategy coefficients.

**Cadence & Exit Rules:**
- While in **Normal** (`1.0×`), evaluate entry conditions every **`2.0 s`**.
- Exit when the mode's exit condition triggers **OR** after traveling **1 section** (`floor(course_len / 24)` meters; **3 sections** for Runaway / *Ōnige*).
- After exiting a non-normal mode, apply a **`1.0 s` cooldown** (effective next check is `3.0 s` later).
- **Pacemaker:** Non-runners measure gaps against the race's pacemaker (post-1.5th Anniversary: uses a `range = 10.0` / `count = 2` rule whose exact selection heuristic is not fully reverse-engineered; pre-1.5th Anniversary it was the 1st-place runner of the most forward style present).
- **Runaway (`Ōnige`) Reference Values** (currently missing from `Style` in `src/core/race.rs`): phase target-speed coefs `[1.063, 0.962, 0.95]`, accel coefs `[1.17, 0.94, 0.956]`, HP coef `0.86`.

#### Position Keep Modes Table

| Mode | Applies To | `TargetSpeed` Mult | Entry Condition | Wit Check | Exit Condition | Special Side Effects |
| :--- | :--- | :---: | :--- | :--- | :--- | :--- |
| **Speed Up** | Front / Runaway | `1.04×` | In 1st place **and** lead over 2nd `< 4.5 m` (`12.5 m` if solo Front; `17.5 m` for Runaway) | `20 × log10(Wit × 0.1)%` | Lead ≥ threshold (or 1 section / 3 for Runaway) | Forced active when Front is **Rushed** |
| **Position Overtake** | Front / Runaway | `1.05×` | Not 1st place within same strategy | `20 × log10(Wit × 0.1)%` | `10.0 m` ahead of 2nd of same strategy (`27.5 m` Runaway) | Distinct from *Lane Overtake Mode* |
| **Pace Up** | Pace / Late / End | `1.04×` | Gap behind pacemaker `> MaxDist` | `15 × log10(Wit × 0.1)%` | Gap `< Uniform(MinDist, MaxDist)` | — |
| **Pace Down** | Pace / Late / End | `0.915×` (Phase 0)<br>`0.945×` (Phase 1) | Gap behind pacemaker `< MinDist` **and** no target/current-speed skill active | Automatic (no roll) | Gap `> Uniform(MinDist, MaxDist)` *(Phase 1 replaces `MaxDist` with `0.5·(Min+Max)`)*, **or** any speed skill activates | HP drain **`0.6×`**; decel override **`-0.5 m/s²`**; target lane `0.18`; increases Conserve Power |
| **Pace Up EX** | All | `2.0×` | Front/Runaway: a trailing-style runner is ahead. Non-Front: pacemaker's strategy should be behind yours | Automatic (priority override) | No trailing-style runner remains ahead | Highest priority among Position Keep modes |

#### Non-Runner Distance Thresholds

Let:

$$\text{CourseFactor} = 0.0008 \times (\text{CourseLength} - 1000) + 1.0$$

| Strategy | `MinDist` (m) | `MaxDist` (m) | At `2000 m` (`CF=1.8`) | At `3200 m` (`CF=2.76`) |
| :--- | :--- | :--- | :--- | :--- |
| **Pace Chaser** | `3.0` | `5.0 × CF` | `3.0 – 9.0 m` | `3.0 – 13.8 m` |
| **Late Surger** | `6.5 × CF` | `7.0 × CF` | `11.7 – 12.6 m` | `17.9 – 19.3 m` |
| **End Closer** | `7.5 × CF` | `8.0 × CF` | `13.5 – 14.4 m` | `20.7 – 22.1 m` |

*Sample Position Keep Wit Rolls:* At `300 / 600 / 900 / 1200` Wit, `log10(Wit × 0.1) = 1.477 / 1.778 / 1.954 / 2.079`:
- Runner (`20 × log10`): `29.5% / 35.6% / 39.1% / 41.6%`
- Non-Runner (`15 × log10`): `22.2% / 26.7% / 29.3% / 31.2%`

> **Tactical Note — Pace Down Breaking:** Because Pace Down cancels immediately on *any* target-speed or current-speed skill (and cannot enter while one is active), mid-race speed skills (e.g., `Corner Adept`, `Tail Held High`) prevent Late/End/Pace aces from bleeding speed to `0.945×` — though giving up Pace Down also forfeits `0.6×` HP drain and its Conserve Power accumulation (`+6.7` vs Normal `+4.2`).

---

### 1.2 Spot Struggle / Lead Competition (`CompeteTop`, Front & Runaway)

Added in the 1st Anniversary balance update. Internal name: `CompeteTop`.

- **Eligible Window:** From **`150 m` after start** until entering **Section 6** (`20.8%` of race). Always **hard-terminates upon entering Section 9** (`33.3%`), regardless of remaining duration.
- **Participants:** Requires `≥ 2` Front Runners **OR** `≥ 2` Runaways. Fronts compete only with Fronts; Runaways compete only with Runaways (a regular Front Runner does **not** trigger Spot Struggle with a Runaway).
- **Proximity Trigger:**
  - **Front Runners:** `DistanceGap < 3.75 m` **and** `LaneGap < 0.165 × CourseWidth` (`≈ 1.86 m` / `~2.97` horse lanes).
  - **Runaways:** `DistanceGap < 5.0 m` **and** `LaneGap < 0.416 × CourseWidth` (`≈ 4.68 m` / `~7.49` horse lanes).
- **Formulas (Guts-scaled):**

$$\Delta V_{\text{target}} = (500 \times \text{Guts})^{0.6} \times 0.0001\ [\text{m/s}]$$

$$\text{Duration} = (700 \times \text{Guts})^{0.5} \times 0.012\ [\text{s}]$$

- **HP Drain Multipliers (replaces normal `1.0×` / `1.6×` base):**
  - Front Runner: **`1.4×`** (`+0.4×` extra) | Front + Rushed: **`3.6×`**
  - Runaway: **`3.5×`** | Runaway + Rushed: **`7.7×`** (catastrophic drain — dual Runaways without massive heals die before Final Leg)
- **Benchmarks:** At `600` adjusted Guts: `+0.1933 m/s` for **`7.78 s`** (`≈ 1.50 m` / `0.60 L` raw velocity×time before accel lag). At `1000` Guts: `+0.2627 m/s` for `10.04 s`.
- **Conserve Power Interaction:** Decreases conserved power (`ID 3`, drain factor `0.95`, `ActivityCoef = 0.98`).

---

### 1.3 Final Straight Dueling (`Competition Fight` / *Oikurabe*)

Triggers on the **final straight** when runners battle side-by-side.

- **Target Criteria (continuous for `> 2.0 s`):**
  1. `|DistanceGap| < 3.0 m`
  2. `|LaneGap| < 0.25 × CourseWidth` (`≈ 2.81 m` / `4.5` horse lanes)
  3. `|SpeedGap| < 0.6 m/s`
  4. **Top 50%** placement
  5. **Entry HP ≥ `15%`** of `MaxHP` (terminates immediately if **HP `< 5%`**)
- **Formulas (Guts-scaled, active as long as conditions hold and HP ≥ `5%`):**

$$\Delta V_{\text{target}} = (200 \times \text{Guts})^{0.708} \times 0.0001\ [\text{m/s}]$$

$$\Delta a = (160 \times \text{Guts})^{0.59} \times 0.0001\ [\text{m/s}^2]$$

- **Benchmarks:**

| Adjusted Guts | `ΔV_target` (m/s) | `Δa` (m/s²) | Note |
| :---: | :---: | :---: | :--- |
| `400` | `+0.2961` | `+0.0685` | Low-Guts baseline |
| `600` | `+0.3945` | `+0.0870` | Classic CM target |
| `1000` | `+0.5664` | `+0.1176` | Beats a Gold velocity skill (`+0.35 m/s`) continuously |
| `1200` | `+0.6445` | `+0.1310` | Peak Dueling spike on long straights (Tokyo 2400m) |

*(Note: Long straights like Tokyo 2400m have a `525 m` (`~22 s`) final straight, making high Guts hugely impactful for LoH/CM Dueling; short straights like Nakayama 2000m `310 m` (`~13 s`) rarely maintain `>2 s` proximity long enough unless tightly matched.)*

---

### 1.4 Secondary Mid-Race Competition Modes (Parameter-File Spec)

Documented on `umamusu.wiki/Game:Mechanics` (post-2nd Anniversary / parameter-file derived; lower reverse-engineering certainty than §1.1–1.3 — mark as optional toggles in the simulator):

1. **Compete Before Spurt (Sections `11–15`, `45.8%–62.5%`):** Checks every `2 s` if behind the lead beyond threshold (`Front 0 m`, `Pace 2.5 m`, `Late 5 m`, `End 10 m`, `Runaway 0 m`, scaled with course/Wit) or near opponents (Guts-scaled). Activates for `2 s` (`1 s` cooldown):
   - `ΔV = ((Pow / 1500)^0.5 × 2.0 + (Guts / 3000)^0.2) × 0.1 × StyleCoef` (`0.8` Front, `1.0` Pace/Late/End, `0.2` Runaway; `×1.1` Front / `×2.0` Runaway if isolated within `10 m`).
   - Extra stamina drain `= 20 × (StyleDrainCoef × DistCoef + NearFactor)`, with `StyleDrainCoef` `1.2` Front / `1.0` Pace,Late,End / `1.5` Runaway; `DistCoef` `0.3` (`<1801m`), `0.5` (`<2101m`), `0.8` (`<2201m`), `1.0` (`<2401m`), `1.1` (`<2601m`), `1.2` (`≥2601m`); `NearFactor = 0.5` if triggered by proximity alone.
2. **Secure Lead (Sections `11–15`):** Checks every `2 s` (~`20%` base chance, Wit-scaled) if lead over a trailing-style runner is below `DesirableLead = StylePairCoef + 0.0003 × (CourseDist + 1000)`. Activates `2 s` (`1 s` cooldown) for `ΔV = (Guts / 2000)^0.5 × 0.3 × StyleCoef` (`×2.0` Front / `×7.0` Runaway if solo within `10 m`) at HP cost `20 × StyleDrainCoef × DistCoef`.
3. **Stamina Keep:** Prevents entering *Compete Before Spurt* / *Secure Lead* if remaining HP `< Uniform(1.035, 1.04) × RequiredHP`. Checks every `2 s` (speculative trigger formula `30% × (Wit/1000 + Wit^0.03)`, though packet captures at `1000` Wit show `~93%` immediate activation). Any HP recovery resets Stamina Keep.

---

## 2. Acceleration-Zone Timing & Dead-Zone Overlap Math

### 2.1 Why Acceleration Timing Dominates Everything

During Phases `0–1` (Opening/Mid-Leg), `TargetSpeed` does **not** scale with the Speed stat (`BaseSpeed × StrategyCoef`). Entering Phase `2` (Final Leg, `66.67%` of track distance), if HP suffices for full spurt, `TargetSpeed` jumps abruptly by **`+4.5 to +5.5 m/s`** (e.g., `19.60 → 24.13 m/s` on Nakayama 2000m Front; `18.80 → 24.05 m/s` on Kyoto 3200m End).

Because base acceleration is small:

$$a_{\text{base}} = \text{BaseAccel} \times \sqrt{500 \times \text{PowerStat}} \times \text{StrategyPhaseCoef} \times \text{GroundProfMod} \times \text{DistProfMod}$$

with **`BaseAccel = 0.0006`** flat/downhill and **`0.0004`** uphill (`StrategyPhaseCoef` in Phase 2/3: Front `0.996`, Pace `0.996`, Late `1.0`, End `0.967`, Runaway `0.956`; `DistProfMod = 1.0` for `S–D`), a runner at `1040` adjusted Power accelerates at only **`0.431 m/s²` (flat)** or **`0.279 m/s²` (uphill End Closer)**!

- Crossing the `+4.53 m/s` gap takes **`10.47 s` (flat)** or **`16.47 s` (uphill Kyoto 3200m End Closer)** with zero accel skills.
- Once `CurrentSpeed` hits `v_max` (at time `t_vmax`), **all remaining acceleration skill duration is strictly wasted (`0.00 L`)** — the **accel dead zone**.

### 2.2 Key Acceleration Skills: Guaranteed vs Random/Conditional

All base durations scale by **`CourseDistance / 1000`**. Inherited uniques (`90xxxx`) drop from `0.4 → 0.2 m/s²` and `4.0 s → 2.4 s` (`0.6×` duration; note `Shooting for Victory!` inherit is `3.0 s` base per wiki).

| Skill | ID (Base / Inh) | Accel (`m/s²`) | Base Dur (`s`) | Trigger Type | Exact Condition (Global post-1st-Anni) | Best / Dead Track Examples |
| :--- | :--- | :---: | :---: | :--- | :--- | :--- |
| **Angling and Scheming** (Seiun Sky) | `100201` / `900201` | `+0.4` / `+0.2` | `4.0` / `2.4` | **Guaranteed** corner entry | `phase >= 2 && corner != 0 && order == 1` | **Instant:** Nakayama 2000m (`1333 m`, C3). **Late/dead:** Kyoto 3200m (C3 starts `2300 m`, `+167 m` late) |
| **Moving Past, and Beyond** (Mejiro Dober) | `100591` / `900591` | `+0.4` / `+0.2` | `4.0` / `2.4` | **Guaranteed** corner entry | `(phase>=2 && corner!=0 && is_finalcorner==0)` OR `(phase==1 && corner!=0 && is_finalcorner==1)`, **`temptation_count==0`**, `order_rate 50..=70` (CM `5–6`, LoH `6–8`) | **Instant:** Nakayama 2000m (C3 ≠ Final Corner). **Fails if Rushed** at *any* time! **Dead:** Kyoto 3200m (`C3` at `2300 m`) |
| **Let's Pump Some Iron!** (Mejiro Ryan) | `100271` / `900271` | `+0.4` / `+0.2` | `4.0` / `2.4` | **Guaranteed** corner entry | `phase >= 2 && corner != 0 && order_rate 65..=70` (CM **`6th only`**, LoH **`8th only`**) | **Instant:** Nakayama 2000m. Narrow 1-slot placement; **Late:** Kyoto 3200m (`2300 m`) |
| **Straightaway Spurt** / **Encroaching Shadow** | `200642` / `200641` | `+0.2` / `+0.4` | `0.9` | **Guaranteed** straight entry | `running_style == 4 (End) && is_lastspurt == 1 && corner == 0` | **Instant:** Kyoto 3200m (`2133 m` Straight 3). **Dead:** corner-start spurts (Nakayama 2000m) |
| **Red Shift/LP1211-M** (Maruzensky) | `100041` / `900041` | `+0.4` / `+0.2` | `4.0` / `2.4` | **Corner-locked** (often delayed) | `is_finalcorner == 1 && order <= 5 && order_rate <= 50` (CM `1–5`, LoH `1–6`) | **Strong/Near-instant:** Tokyo 2400m (C4 `1625 m`, only `+25 m` past `1600 m`!). **Delayed:** Nakayama 2000m (`1450 m`, `+117 m` late). **Dead/early:** Tokyo 2000m (C4 `1225 m`, `-108 m` early) & Tokyo 1600m (C4 `825 m`) |
| **Shooting for Victory!** (Taiki Shuttle) | `100101` / `900101` | `+0.4` / `+0.2` | `5.0` / `3.0` | **Late final corner** (post-1st-Anni nerf) | `is_finalcorner_laterhalf == 1 && corner != 0 && order >= 3 && order_rate <= 40` (CM `3–4`, LoH `3–5`) | Changed from `is_finalcorner` & `<=50%` in Half-Anni patch; fires **late** on Nakayama 2000m (`~1570 m`) |
| **No Stopping Me!** / **Nimble Navigator** | `200491` / `200492` | `+0.4` / `+0.2` | `3.0` *(cd 30s)* | **Dynamic/Conditional** (post-patch) | `infront_near_lane_time >= 1 && is_lastspurt == 1 && hp_per >= 1` (`+0.025`/`+0.005` lane speed) | Changed from `blocked_front_continuetime` → checks **the trainee `1` place ahead** (`\|DistGap\| < 2.5 m` & `\|LaneGap\| < 1 HL` for `1 s`; timer **resets if placement changes**)! Huge on Kyoto 3200m & crowded packs |
| **Highlander** (*Tozanka*) | `201581` | `+0.2` | `3.0` | **Random uphill** | `up_slope_random == 1` *(changed from `slope==1` in balance patch)* | On Kyoto 3200m, uphills exist at `208–533 m` (Lap 1) **and** `2050–2375 m` (Lap 2 straddling `2133 m` spurt) → high variance gamble |

### 2.3 Exact Dead-Zone Overlap Math (Simulated at `dt = 1/15 s`)

> **Test Baseline (reproducible via Euler integration at `dt = 1/15 s` with linear photo-finish crossing interpolation):** `1400` raw Speed, `1000` raw Power (`1040` adj.), `600` raw Guts (`624` adj.), Great mood (`1.04×`), Distance `S` (`1.05×`), Surface/Style `A`, no Stamina Limit Break, Firm Turf. Lengths converted via `Δt × v_max / 2.5`.

#### Case A — Nakayama 2000m Turf Inner (CM23, Front Runner, `v_max = 24.13 m/s`, Spurt `1333.3 m` on Corner 3)

Track geometry (`GameTora`): Corner 3 `1200–1450 m`, Corner 4 `1450–1690 m`, Final Straight `1690–2000 m`, Uphill `1825–1935 m (+2%)`, Downhill `625–1025 m (-1.5%, 400 m)`. Duration scaling = `2.0×`.

| Skill Setup | `t_vmax` (s) | Time Saved (`Δt`) | Total Gain (`L`) | Marginal vs Prior | Dead-Zone Waste Analysis |
| :--- | :---: | :---: | :---: | :---: | :--- |
| No accel baseline | `10.47 s` | `0.000 s` | `0.00 L` | — | Full `~230 m` accel ramp |
| **A&S Inherit** (`+0.2, 4.8 s`) @ `t=0` | `8.27 s` | `0.278 s` | **`+2.69 L`** | `+2.69 L` | 100% of `4.8 s` used (`4.8 < 8.27`) |
| **Red Shift Inh** (`+0.2, 4.8 s`) @ `t=5.2 s` (`1450 m`) | `8.80 s` | `0.080 s` | **`+0.77 L`** | `+0.77 L` | **71% weaker than A&S**; fires halfway through ramp |
| **A&S Inh + Red Shift Inh** (`t=0` + `t=5.2 s`) | `7.27 s` | `0.304 s` | `+2.94 L` | **`+0.25 L`** | `67.5%` of RS solo value lost |
| **NSM** (`+0.4, 6.0 s`) @ `t=0` | `5.40 s` | `0.475 s` | **`+4.59 L`** | `+4.59 L` | `0.60 s` wasted after `t_vmax` |
| **NSM** (`+0.4, 6.0 s`) @ `t=2.0 s` | `6.40 s` | `0.306 s` | `+2.95 L` | — | `2 s` delay costs **`-1.64 L`** (`35.7%` loss) |
| **A&S Unique** (`+0.4, 8.0 s`) @ `t=0` | `5.40 s` | `0.475 s` | **`+4.59 L`** | `+4.59 L` | `2.60 s` of `8.0 s` (`32.5%`) is already dead zone |
| **A&S Unique + A&S Inh** (100% overlap @ `t=0`) | `4.33 s` | `0.573 s` | `+5.53 L` | **`+0.95 L`** | **`64.7%` wasted** vs `+2.69 L` solo! |
| **A&S Unique + NSM** (100% overlap @ `t=0`) | `3.67 s` | `0.640 s` | `+6.18 L` | **`+1.60 L`** | **`65.1%` wasted** vs `+4.59 L` solo! |

#### Case B — Kyoto 3200m Turf Outer (CM24, End Closer, `v_max = 24.05 m/s`, Spurt `2133.3 m` on Straight 3 + Uphill)

Track geometry (`GameTora`): Straight 3 `1850–2300 m`, Corner 3 `2300–2550 m`, Corner 4 `2550–2797 m`, Final Straight `2797–3200 m`. Slopes: Lap 1 Uphill `208–533 m` (`+2%`/`+1%`), Downhill `533–683 m (-2%, 150 m)`; Lap 2 Uphill `2050–2150 m (+2%)` & `2150–2375 m (+1%)`, Downhill `2375–2525 m (-2%, 150 m)`. Duration scaling = `3.2×`. *(Because `2133–2375 m` is uphill, `BaseAccel = 0.0004`!)*

| Skill Setup | `t_vmax` (s) | Time Saved (`Δt`) | Total Gain (`L`) | Marginal vs Prior | Dead-Zone Waste Analysis |
| :--- | :---: | :---: | :---: | :---: | :--- |
| No accel baseline | `16.47 s` | `0.000 s` | `0.00 L` | — | Brutal uphill drag extends accel to `~16.5 s` |
| **Straightaway Spurt** (`+0.2, 2.88 s`) @ `t=0` | `15.00 s` | `0.355 s` | **`+3.41 L`** | `+3.41 L` | Huge leverage per second (`1.18 L/s`!) |
| **Encroaching Shadow** (`+0.4, 2.88 s`) @ `t=0` | `13.47 s` | `0.671 s` | **`+6.46 L`** | `+6.46 L` | Mandatory End Closer backbone |
| **Highlander** (`+0.2, 9.6 s`) @ `t=0` *(high-roll)* | `11.67 s` | `0.753 s` | `+7.24 L` | `+7.24 L` | Best-case roll on `2133 m` uphill (unreliable due to Lap 1 uphill) |
| **ES + Highlander** @ `t=0` | `11.27 s` | `1.146 s` | `+11.02 L` | **`+4.56 L`** | Only `37%` overlap loss — long uphill keeps both alive |
| **NSM** (`+0.4, 9.6 s`) @ `t=0` | `11.33 s` | `1.089 s` | `+10.47 L` | `+10.47 L` | Massive due to `9.6 s` duration × `0.4` accel |
| **ES + NSM** @ `t=0` | `11.07 s` | `1.340 s` | **`+12.90 L`** | **`+6.44 L`** | Stacking works strongly on Long uphills (`38.5%` waste, still `+6.44 L` marginal!) |
| **LPSI Inh** (`+0.2, 7.68 s`) @ `t=8.5 s` (`2300 m`) | `13.87 s` | `0.180 s` | `+1.73 L` | `+1.73 L` | Weak solo — `167 m` late |
| **ES + LPSI Inh** @ `t=7.7 s` (`2300 m`) | `11.60 s` | `0.766 s` | `+7.37 L` | **`+0.91 L`** | `47.4%` wasted; inferior SP spend vs NSM |

> **Core Overlap Law:** Marginal value of stacking a second acceleration skill shrinks **super-linearly** as `t_vmax` approaches `0` (`ΔL ∝ ∫ (v_with - v_without) dt` vanishes once `v` hits `v_max`). On **flat/short** tracks (Sprint/Mile/2000m), `1` instant `0.4` accel + `1` secondary `0.2` already saturates the window — invest excess SP into **mid-race velocity** instead of stacking a 3rd accel. On **Long uphills** (Kyoto 3200m), `t_vmax` is `11–16 s`, so stacking `Encroaching Shadow + NSM` still yields `+6.44 L` marginal!

---

## 3. Target Speed vs Current Speed, Lane Movement, Blocking & Slopes

### 3.1 `Target Speed` vs `Current Speed` Skills & Carryover

Cygames tracks two distinct speed variables per tick (`umamusu.wiki/Game:Mechanics`):
- **`CurrentSpeed` (`LastSelfSpeed`):** Output of the frame's acceleration/deceleration integration toward `TargetSpeed`. **Used for HP consumption** and fed into the next tick.
- **`ActualSpeed` (`LastSpeed`):** `CurrentSpeed + Σ(CurrentSpeedSkills) - Σ(SpeedDebuffs)`. Applied **instantaneously** after acceleration, bypassing inertia completely. **Used for distance traveled, blocking, and overtaking checks.**

| Skill Type | What It Modifies | During Accel Zone (`v < v_max`) | During Cruise / Post-Accel (`v == v_max`) | Carryover Across Phase Boundary | HP Drain Impact |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Target Speed** | Raises ceiling `TargetSpeed` | **`0.00 L` wasted!** (`v` is still capped by `a`, never reaches new ceiling) | Accelerates up to `v_max + Δv`, yielding `≈ Δv·t/2.5` (minus ramp lag) | **Yes — *if still active* entering Phase 2**, `v_phase1 + Δv` enters the accel zone directly (**speed carryover / "connection"**) | Yes (because `CurrentSpeed` rises) |
| **Current Speed** | Adds directly to `ActualSpeed` | **100% effective!** Bypasses accel lag completely (`+0.67 L` in Case A even with zero accel skills!) | Instant `+Δv`, zero ramp loss (`+0.67 L` vs `+0.64 L` for Target Speed) | No ramp needed; expires cleanly when timer ends | **No** (not in `LastSelfSpeed`!) |
| **Current Speed w/ Natural Decel** (ID `22`) | Instant `ActualSpeed` buff, then converts to `CurrentSpeed` on expiry | Instant value during duration, then smoothly decays at `-1.0 m/s²` (`-0.8` mid-leg) | Same, plus small post-expiry tail distance | **Strong carryover** if expiring right after Phase 2 entry | Only during post-expiry decay |

**Verified Carryover Numbers (Nakayama 2000m Front baseline):**
- Firing **`+0.35 m/s` Target Speed (`4.8 s`) at `t = 0`** (inside accel zone): **`0.00 L`** gained (completely eaten).
- Firing **`+0.35 m/s` Current Speed (`4.8 s`) at `t = 0`**: **`+0.67 L`** gained (identical to firing post-accel at `t = 12 s`: `+0.67 L` vs `+0.64 L` Target Speed).
- Entering Phase 2 with **`+0.35 m/s` speed carryover** (from a mid-race skill finishing at/crossing `1333 m`): **`+1.41 L`** with no accel skills, **`+0.73 L`** with A&S unique active. *(Note: Current-speed buffs & speed debuffs are immune to inertia; speed debuffs like `Dominator` instantly reduce `ActualSpeed` without deceleration lag!)*

### 3.2 Lane Movement, Blocking & Vision

- **Coordinate System:** Measured from inner fence in `CourseWidth` units (`1.0 CW = 11.25 m`, `1 HL = 1/18 CW = 0.625 m`). Max width varies from `1.1 CW` (Sapporo/Hakodate/Niigata Dirt) to `1.5 CW` (Tokyo Turf).
- **Initial Lane:** `HorseIndex × 1 HL + Adjustor` (`0` Ooi; `1.86 HL` if gate ≥ `14`; `0.6 HL` if gate ≥ `10` on other JRA courses). *(Note: Nakayama 2000m max width shifts mid-race per wiki; exact impact undocumented.)*

#### Lateral Velocity Formulas
- `LaneTargetSpeed = 0.02 × (0.3 + 0.001 × PowerStat) × FirstMoveMod × OrderMod`
  - `FirstMoveMod` (Opening/Mid-Leg before move lane point): `1 + (LaneDist / MaxLaneDist) × 0.05`
  - `OrderMod` (Final Leg / Last Spurt): `1 + Order × 0.01`
- Constant lateral acceleration: `LaneAccel = 0.02 × 1.5 = 0.03 CW/s²` (resets `CurrentLaneSpeed = 0` on reaching target lane, **but keeps accelerating** while side-blocked!).
- `ActualLaneSpeed = clamp(CurrentLaneSpeed + SkillMod, 0, 0.6) × DirMod` (`DirMod = +1` outward, `-(1 + LaneDist)` inward — moving in is faster than moving out!).

#### Target Lane State Machine
Re-evaluates when `< 0.5 HL` from `TargetLane` or side-blocked.
1. **Overtake Targets:** Visible runners `1–20 m` ahead where `DistGap / SpeedGap < 15 s` and either slower target speed or blocked with lower current speed than your target (plus closest front blocker automatically).
2. **Normal Mode** (no targets, or within `200 m` before move lane point in Phases `0–1`): out of HP → hold lane; Pace Down → `0.18 CW`; final straight outside Extra Move Lane → move out to Extra Move Lane; Opening/Mid-Leg → nudge in `0.05 CW` (or keep `2.0 HL` buffer if `< 1.75 HL` from inside runner).
3. **Overtake Mode** (persists `1.5 s` after losing all targets): finds innermost/outermost edges of crowd (`0 ≤ DistGap ≤ 3.0 m`, `0 < LaneGap < 2 HL`), tests `±1 HL` candidates clear of traffic (`[OwnerDist, EdgeDist+0.5]` × `±0.8 HL`), plus `1 HL` in (Phases `0–1`) or straight ahead (`+3.0 m`), picks minimum score:
   - `Score = |CandidateLane - LaneDist| × PhaseCoef` (`Opening: In=1, Out=100`; `Mid: In=1, Out=1`; `Final/Spurt: In=1, Out=1.15`).
4. **Fixed Mode:** Forced lane from skills (e.g., `Dodging Danger` → middle lane).
5. **Extra Move Lane (Final Corner Lane):** On entering Final Corner, sets `clamp(LaneDist / 0.1, 0, 1) × 0.5 + Random(0.1)`.

#### Blocking, Overlapping & Vision Cones

| Mechanic | Exact Condition | Effect |
| :--- | :--- | :--- |
| **Front Blocking** | `0 < DistGap < 2.0 m` and `\|LaneGap\| ≤ (1.0 - 0.6 × DistGap/2) × 0.75 HL` (`0.75 HL` at `0 m`, `0.30 HL` at `2 m`) | Speed capped at **`(0.988 + 0.012 × DistGap/2) × Speed_front`** (`0.988×` to `1.0×` linear clamp) |
| **Side Blocking** | `\|DistGap\| < 1.05 m` and `\|LaneGap\| < 2.0 HL` | Lateral movement blocked in that direction (but lateral speed keeps charging up) |
| **Overlapping** | `\|DistGap\| < 0.4 m` and `\|LaneGap\| < 0.4 HL` | Outer runner is **instantly bumped `0.4 HL` outward** and re-runs Target Lane update |
| **Vision Cone** | `DistGap ≤ VisDist` (base `20 m`) and `\|LaneGap\| ≤ ((DistGap / VisDist) × 11.5 + 2) / 2 HL` | Triangle width capped at `6.75 HL` at max range; governs overtake detection & vision-gated debuffs |

### 3.3 Uphill & Downhill Exact Tick Mechanics

> [!WARNING]
> **Formula Clarification (`Wit/10000` Myth vs Datamined Truth):** Some guides mistakenly quote Downhill Mode's speed bonus as `+0.3 + Wit/10000 m/s`. Verified across [`uma.guide/guides/race-track-features`](https://uma.guide/guides/race-track-features), `KuromiAK`'s Race Mechanics Doc, `umamusumeschool.com`, and JP Markov analyses, **`Wit` affects only the entry probability — NOT the speed magnitude**. The exact speed bonus scales with slope grade `|SlopePer|` (in `%`).

| Slope Type | Exact Per-Tick / Per-Second Formula | Key Consequence |
| :--- | :--- | :--- |
| **Uphill** (`SlopePer > 0`) | 1. **`BaseAccel = 0.0004`** (down from `0.0006`, **`-33.3%` accel**)<br>2. **`TargetSpeed -= SlopePer × 200 / PowerStat`** `[m/s]` | On `+2.0%` uphill: `500 Pow` loses `-0.80 m/s`; `1000 Pow` loses `-0.40 m/s`; `1200 Pow` loses `-0.33 m/s`. Brutal if coinciding with spurt start (`Kyoto 3200m`). |
| **Downhill** (`SlopePer < 0`) | 1. **Entry Roll (every `1.0 s`):** `p = AdjustedWit × 0.04%` (`0.0004 × AdjustedWit`, capped `[0, 1]`)<br>2. **Exit Roll (every `1.0 s`):** `q = 20%` (or exits when downhill ends)<br>3. **`TargetSpeed += 0.3 + \|SlopePer\| / 10`** `[m/s]`<br>4. **HP Drain Multiplier:** **`0.4×`** (`60%` reduction; stacks multiplicatively with `Pace Down 0.6×`, `Rushed 1.6×`, `GutsMult`) | At `-1.5%` (Nakayama 2000m): **`+0.45 m/s`**.<br>At `-2.0%` (Kyoto 3200m): **`+0.50 m/s`**.<br>Uses **`AdjustedWit`** (so **Style S `1.1×` directly boosts entry rate!**). |

#### Stationary Downhill Occupancy: Exact Markov Chain vs `src/core/race.rs`

Per AKT's 4-state Markov chain (`note.com/akt4250/n/n40f324da5141`) with entry prob `p = AdjustedWit × 0.0004` and exit prob `q = 0.20`, the steady-state fraction of time spent in Downhill Mode is:

$$\pi_{\text{dh}} = \frac{5p}{1 + 5p} = \frac{p}{p + 0.20}$$

| `AdjustedWit` | Entry `p` (`/s`) | Exact `π_dh` (Markov) | Current `race.rs` `clamp(wit/1200, 0.15, 0.85)` | Error in `race.rs` |
| :---: | :---: | :---: | :---: | :---: |
| `300` | `12.0%` | **`37.5%`** | `25.0%` | `-12.5 pp` (overstates drain) |
| `600` | `24.0%` | **`54.5%`** | `50.0%` | `-4.5 pp` |
| `900` | `36.0%` | **`64.3%`** | `75.0%` | `+10.7 pp` (understates drain) |
| `1200` | `48.0%` | **`70.6%`** | `85.0%` | **`+14.4 pp` (optimistic!)** |
| `1400` | `56.0%` | **`73.7%`** | `85.0%` | `+11.3 pp` |

*(Plus: on **Kyoto 3200m**, `150 m` of the `300 m` downhill is in **Late Race `2375–2525 m`**, where `GutsMult` multiplies the `0.4×` drain — whereas `race.rs` places all `300 m` in Mid-Leg!)*

---

## 4. Rushed, Stamina Limit Break, Conserve Power & `564 Escapades`

### 4.1 `Rushed` (*Kakari*)

- **Pre-Race Roll:**

$$\text{RushedChance} = \left(\frac{6.5}{\log_{10}(0.1 \times \text{BaseWit} + 1)}\right)^2\ [\%]$$

  - Benchmarks: `300 Wit → 19.00%` | `600 Wit → 13.26%` | `900 Wit → 11.01%` | `1200 Wit → 9.74%`.
  - **`Restraint` (*Jiseishin*)** subtracts a flat **`-3.0%`** (e.g., `19% → 16%`, `9.74% → 6.74%`).
- **Trigger Timing:** If rolled true, fires immediately upon entering a uniformly random section in **Sections `2–9`** (`4.2%–37.5%` of track).
- **Duration & Recovery:** Every **`3.0 s`**, **`55%`** chance to snap out; **hard cap at `12.0 s`** (`0.55 + 0.2475 + 0.1114 + 0.0911`). Expected un-debuffed duration:

$$\mathbb{E}[T_{\text{rushed}}] = 3(0.55) + 6(0.2475) + 9(0.111375) + 12(0.091125) = \mathbf{5.23\text{ s}}$$

  *(Current `src/core/race.rs` line 281 hardcodes `6.0 s`, conservative by `+0.77 s`.)*
  - **`Frenzied` debuffs** extend the Rushed timer by **`+5.0 s`** each (stackable).
- **HP Drain:** **`1.6×`** (multiplies `Downhill 0.4×`). Inside Spot Struggle, `Rushed + Spot Struggle` **overrides** the `1.4×`/`3.5×` drain directly to **`3.6×` (Front) / `7.7×` (Runaway)** rather than multiplying by `1.6×` (not `1.4 × 1.6 = 2.24×`).
- **AI Strategy Override** (does **not** change base target speed coefficients, forces 100% pass on all Position Keep Wit checks, and **permanently disqualifies** `temptation_count == 0` skills like `Moving Past, and Beyond`!):
  - **Front Runner:** forced into `Speed Up` mode.
  - **Pace Chaser:** `100%` → acts as Front Runner.
  - **Late Surger:** `75%` Front / `25%` Pace.
  - **End Closer:** `70%` Front / `20%` Pace / `10%` Late.

### 4.2 `Stamina Limit Break` (`> 1200` Stamina, `≥ 2101 m`)

Triggers **upon reaching `MaxSpurtSpeed`** (NOT at Phase 2 entry — important distinction from `src/core/race.rs` line 253!) and lasts until the finish line. Requires **unhalved base Stamina + green-skill bonus `> 1200`**.

$$\Delta V_{\text{SLB}} = \sqrt{\text{Stam}_{\text{unhalved}} - 1200} \times 0.0085 \times \text{DistFactor} \times \text{RandomFactor}\ [\text{m/s}]$$

| Race Distance | `DistFactor` | Bonus at `1500` Stam (RF=`1.0`) | `RandomFactor` Table *(exact trigger logic partially speculative)* |
| :--- | :---: | :---: | :--- |
| `≤ 2100 m` | **`0.0×`** | `+0.0000 m/s` | Weight `500k` (50%): `0.98–1.00` |
| `2101–2200 m` | **`0.5×`** | `+0.0736 m/s` | Weight `300k` (30%): `0.95–0.98` |
| `2201–2400 m` | **`1.0×`** | `+0.1472 m/s` | Weight `200k` (20%): `1.00–1.02` |
| `2401–2600 m` | **`1.2×`** | `+0.1767 m/s` | *(Param: `TargetSpeedRandomTableChangeProbabilityByPower: 500`)* |
| **`≥ 2601 m` (e.g., `3200 m`)** | **`1.5×`** | **`+0.2208 m/s`** | ≈ `+1.06 L` over `12 s` post-accel cruise! |

*(Check `race.rs` nuance: `src/core/race.rs` matches `DistFactor` and `0.0085` exactly, uses `raw_stats[1]` without green skills, omits `RandomFactor`, and adds `stam_limit_break_mps` straight into `max_spurt_speed` during accel — slightly inflating accel-window HP drain.)*

### 4.3 `Conserve Power / Release` (`> 1200` Power)

Requires **unhalved `BasePower` (not halved over 1200) + green-skill bonus `> 1200`**.

- **Accumulation vs Drain** *(partially speculative parameter-file spec, evaluated every `1.5 s`)*:
  - **Conserves Power:** `Position Keep Pace Down (+6.7)`, `Position Keep Normal (+4.2)`.
  - **Drains Power:** `Spot Struggle / Lead Competition (ID 3, factor 0.95)`, `Rushed (ID 4, factor 0.8)`, plus speed/lane-move skills (ability types `21, 22, 27, 28, 31`).
- **Release Formula (at Last Spurt start, lasts `~3 s` observed; param `ActivityTimeCoef = 1450`, distance coefs `Sprint 0.45 / Mile 1.0 / Med 0.875 / Long 0.8`):**

$$\Delta a_{\text{release}} = \sqrt{(\text{Pow}_{\text{unhalved}} - 1200) \times 130} \times 0.001 \times \text{StratDistCoef} \times \text{ActivityCoef}\ [\text{m/s}^2]$$

| Strategy | Sprint (`≤1400`) | Mile (`≤1800`) | Med (`≤2400`) | Long (`>2400`) | `1500` Raw Pow (Med, `AC=1.0`) |
| :--- | :---: | :---: | :---: | :---: | :---: |
| **Front Runner** | `1.000` | `1.000` | `1.000` | `1.000` | `+0.1975 m/s²` |
| **Pace Chaser** | `0.700` | `0.800` | `0.800` | `0.800` | `+0.1580 m/s²` |
| **Late Surger** | `0.750` | `0.700` | `0.875` | `1.000` | `+0.1728 m/s²` |
| **End Closer** | `0.700` | `0.750` | `0.860` | `0.900` | `+0.1698 m/s²` |

`ActivityCoef`: `0.98` (if Spot Struggle occurred), `0.80` (if Rushed occurred). *(Note: `src/core/race.rs` computes `conserve_power_accel` using these exact coefs on line 146–166, then **never applies it** to `accel_m` or `drain23`!)*

### 4.4 `564 Escapades` (*Adventure of 564* — Summer Gold Ship)

| Variant | Skill ID | SP Cost | Self Target Speed | Self Base Dur | Random Rare Procs (`k`) | Condition |
| :--- | :---: | :---: | :---: | :---: | :---: | :--- |
| **Unique** (`[RUN! RUIN! LAUNCHER!] Gold Ship`) | `110071` | `0` | `+0.15 m/s` | `5.0 s` | **`2`** | `distance_rate_after_random == 50` (random 10 m segment in **50%–100%** of race) |
| **Inherited** (white spark) | `910071` | `200` *(≥Lv1 → ≤180)* | `+0.035 m/s` | `3.0 s` | **`1`** | `distance_rate_after_random == 50` (needs BaseWit skill check!) |

**Exact Selection & Pool Dilution Mechanics:**
1. **Trigger Window:** Picks a random 10 m segment between `50%` and `100%` of the track (`1000–2000 m` on 2000m; `1600–3200 m` on 3200m). Can fire mid-race, during accel, or 20 m before the goal line!
2. **Bypasses ALL Conditions & Wit Checks:** Can force-trigger wrong-distance skills (`Dominator` on Mile/Long/Dirt, `Keen Eye` on Long), wrong-style skills, and position-locked skills — **ignoring** their normal triggers AND Wit checks.
3. **Exclusion List (cannot be selected into the pool):**
   - **Green / permanent-duration passive skills** (e.g., `Firm Course Menace`, `Right-Handed ◎`, `Runaway` aptitude skill).
   - **Most skills already activated** earlier in the race (or on cooldown).
   - **Normal (white) skills** and **inherited unique skills** — eligible pool is **Rare (Gold) and Evolved (Pink) skills** *(confirming community test evidence that evolved skills remain eligible)*.
4. **Uniform Pool Dilution Math:** If `N` unactivated Rare/Evolved skills remain in the pool when `564` fires, each skill is chosen uniformly without replacement:

$$P(\text{target skill fires via 564}) = \min\!\left(1,\ \frac{k}{N}\right)$$

   - **Why Aces Avoid It:** An Ace with `N = 5` remaining golds only hits a desired skill `20%` of the time via inherited `564` (`k = 1`), and risks mistiming accels/recoveries at useless points (`+0.035 m/s × 3 s` is only `0.08 L` on 2000m).
   - **Team Trials Use:** Acts as a **backup Wit-check insurance** for score on *already-valid* golds (never buy dead-distance golds for TT — `~80%` wasted SP!).
   - **CM Debuffer "0-Extra-Gold" Rule:** On a CM debuffer inheriting `564` (`k = 1`), **buy ZERO non-debuff Golds** (no `Maestro`, no `Prof of Curvature`, no `Focus`!).
     - `N = 1` (pure `Dominator` on CM24 3200m): **`100%` hit rate** (given `564` passes BaseWit check: `90%` @ 900 Wit, `92.5%` @ 1200 Wit).
     - `N = 2` (`Dominator` + `Keen Eye`): **`50%`** per skill if neither has fired yet; on **Mile**, `Keen Eye` can fire naturally early so `564` hits `Dominator` **`100%`** afterward; on **Medium**, `Keen Eye` is Mile-gated and cannot fire naturally, so `564` hits `Keen Eye` **`100%`** only if `Dominator` already fired first in Late Race.
     - `N = 4` (accidentally bought 2 extra Golds): target hit rate crashes to **`25%`** (and `564` buys you an irrelevant heal or speed burst instead).
   - **Teammate Targeting Note (`umamusu.wiki/Game:Mechanics`):** Skills do not distinguish friend vs foe for trigger conditions or maximum target counts, **except teammates are excluded from debuff effects** (so your debuffer's `Dominator` / `Keen Eye` / `Mystifying Murmur` will never slow or drain your own Ace, though teammates still count toward trigger/target-cap checks).

---

## 5. Rust Architecture Blueprint: Upgrading `src/core/race.rs` to a `dt = 1/15 s` Umalator Simulator

### 5.1 Audit of Current `src/core/race.rs` Gaps

| Current Location | Behavior in `src/core/race.rs` | Exact Gap vs Cygames Engine |
| :--- | :--- | :--- |
| `src/core/race.rs` L237–242, L256 | 4 `Style` variants | Missing `Runaway` (`Ōnige`: speed `[1.063, 0.962, 0.95]`, accel `[1.17, 0.94, 0.956]`, HP `0.86`). |
| L195–200 | `eff_stat(raw) * mood_coef` | Missing `SingleModeModifier` (`+400` in Career), Green skill bonuses (`+40/+60/+80`), and `StrategyProf` on `AdjustedWit`. |
| L233 | `let _adj_pow = ...` | Computed and **unused**! Power has zero effect on accel duration, uphill loss, or lane speed. |
| L248 | `conserve_power_accel` | Computed and returned in `RacePhysicsReport`, **never applied** to `accel_m` or travel time. |
| L253 | `max_spurt_speed` includes `stam_limit_break_mps` | `Stamina Limit Break` actually activates *after reaching `max_spurt_speed`*, includes `RandomFactor` (`0.95–1.02`), and checks unhalved base+green stam. |
| L269–272 | `downhill_cov = (base_wit/1200).clamp(0.15, 0.85)` | Wrong curve (up to `+14.4 pp` optimistic at `1200 Wit`); misses `0.3 + \|SlopePer\|/10` speed bonus; puts all `downhill_m` in Mid-Leg (Kyoto 3200m has `150 m` in Late Leg!). |
| L274–278 | Hardcoded `accel_m = 60.0` & linear `v_acc` | Reality is `~120–400 m` depending on Power, uphill, and accel skills! |
| L281 | `rushed_extra = 0.6 * hp_rate(v1) * 6.0` | Ignores Sec `2–9` timing, exact `E[T] = 5.23 s` geometric cap, Frenzied `+5 s`, and style-override / `temptation_count` failure. |
| L285–299 | Closed-form `hp_avail >= hp_needed` | Missing Cygames' **Last Spurt Candidate Search** (`-0.1 m/s` step down, `15 + 0.05×Wit%` acceptance per candidate to `goal - 60 m`, re-calc only on HP recovery — never on debuffs). |
| Whole file | Single-runner closed form | No Position Keep, Spot Struggle, Dueling, skills (`Target` vs `Current` vs `Accel`), lanes/blocking, or Monte Carlo `spurt%` / `mean ± IQR` lengths! |

### 5.2 Proposed Module Layout (Zero New `Cargo.toml` Crates)

Keep `Cargo.toml` lean (`serde`, `serde_json` already present — implement a deterministic 15-line `SplitMix64` / `Xoshiro256PlusPlus` RNG in-module) and split `src/core/race.rs` into a directory module while **preserving full backward compatibility** for `evaluate_race_physics`, `RaceSimInput`, and `RacePhysicsReport`:

```text
src/core/race/
├── mod.rs          // Re-exports legacy API + run_race_sim() / compare_umas_mc()
├── stats.rs        // Stat pipeline (raw→eff→base→adj→final), Ground/Dist/Style prof tables (incl. Runaway)
├── course.rs       // CourseDef, Segment (Straight/Corner/FinalCorner), Slope, presets (cm23/cm24/loh1/cm25/loh2/cm26)
├── skill.rs        // SkillDef, SkillCond AST, SkillEffect (TargetSpeed/CurrentSpeed/CurrDecel/Accel/Recovery/Debuff/Trigger564)
├── rng.rs          // Seeded Xoshiro256++ + CRN (Common Random Numbers) pairing for low-variance A/B Umalator diffs
├── sim.rs          // Tick-by-tick engine (dt = 1/15s), Position Keep, Spot Struggle, Dueling, Lanes/Blocking, Last Spurt search
└── report.rs       // MonteCarloReport (mean/median/min/max/IQR lengths, full_spurt_pct, survival_pct, rushed_pct, skill_proc_hist)
```

### 5.3 Core Rust Data Structures

```rust
pub const DT: f64 = 1.0 / 15.0; // Cygames physics tick (~0.06667 s)
pub const COURSE_WIDTH_M: f64 = 11.25;
pub const HORSE_LANE_CW: f64 = 1.0 / 18.0; // 0.625 m

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SimStyle { Front, Pace, Late, End, Runaway }

#[derive(Debug, Clone)]
pub struct CourseDef {
    pub id: &'static str,
    pub dist_m: u32,
    pub is_dirt: bool,
    pub max_lane_cw: f64,                   // 1.1..=1.5 CourseWidth
    pub straights: Vec<(f64, f64)>,         // [start_m, end_m)
    pub corners: Vec<(u8, f64, f64, bool)>, // (num, start_m, end_m, is_final)
    pub slopes: Vec<(f64, f64, f64)>,       // (start_m, end_m, grade_pct: +up / -down)
    pub move_lane_point_m: f64,
    pub stat_thresholds: Vec<(u8, u32)>,    // e.g., Nakayama 2000m Speed thresholds
}

#[derive(Debug, Clone)]
pub enum SkillEffect {
    TargetSpeed(f64),
    CurrentSpeed(f64),
    CurrentSpeedNaturalDecel(f64),
    Accel(f64),
    RecoveryPct(f64),            // fraction of MaxHP (e.g., 0.055)
    SpeedDebuff(f64),            // instant ActualSpeed delta (e.g., -0.25 Dominator)
    HpDebuffPct(f64),            // fraction of target MaxHP (e.g., 0.03 Murmur)
    ExtendRushedSec(f64),        // +5.0 s per Frenzied debuff
    TriggerRandomRare { count: u8, self_speed: f64 }, // 564 Escapades
}

#[derive(Debug, Clone)]
pub struct RunnerState {
    pub style: SimStyle,
    pub dist_m: f64,
    pub lane_cw: f64,
    pub target_lane_cw: f64,
    pub lane_speed_cw: f64,
    pub current_speed: f64,      // LastSelfSpeed (accel + HP drain basis)
    pub actual_speed: f64,       // LastSpeed (movement + blocking basis)
    pub hp: f64,
    pub max_hp: f64,
    pub start_delay_s: f64,      // [0.0, 0.1] * Focus/Conc mult
    pub pos_keep: PosKeepState,  // Normal/SpeedUp/Overtake/PaceUp/PaceDown/PaceUpEx + cooldown + sec_limit
    pub rushed: RushedState,     // triggered_sec: Option<u8>, active, timer, next_check_s, style_override, temptation_count
    pub downhill_active: bool,
    pub next_slope_roll_s: f64,
    pub spurt_speed: Option<f64>,
    pub spurt_start_m: Option<f64>,
    pub slb_active: bool,
    pub conserve_power_pool: f64,
    pub active_effects: Vec<ActiveEffect>,
    pub fired_skills: Vec<bool>, // tracks cooldowns & 564 exclusion pool
    pub passed_wit_check: Vec<bool>,
}
```

### 5.4 Exact Tick Loop Order (`dt = 1/15 s`)

```mermaid
flowchart TD
    A["Pre-race: Stats, MaxHP, StartDelay, Rushed roll (Sec 2..9), BaseWit skill checks, Random 10m segments"] --> B["Frame tick (t += 1/15 s)"]
    B --> C{"start_delay > 1 tick?"}
    C -- Yes --> B
    C -- No --> D["Update Phase (0..3), Section (1..24), Slope, Section Randomness"]
    D --> E["Roll timers: Rushed (3s/55%/12s), Downhill (1s: AdjWit*0.04% / 20% exit), PosKeep (Sec 1..10, 2s check / 1s cd)"]
    E --> F["Check Spot Struggle (150m..Sec6, end Sec9), Dueling (FinalStr >2s, HP>=15% / <5% exit), Conserve Power"]
    F --> G["Evaluate Skill Triggers & 564 Escapades (if HP recovery in Phase>=2: re-run Last Spurt Search)"]
    G --> H{"First tick in Phase 2?"}
    H -- Yes --> I["Last Spurt Candidate Search (-0.1 m/s step, 15+0.05*Wit% roll, to goal-60m)"]
    H -- No --> J["Compute TargetSpeed (base * pk_coef + force_in + slope + skills + SLB if vmax reached)"]
    I --> J
    J --> K["Integrate CurrentSpeed (accel/decel, StartDash +24 m/s^2 cap 0.85*BaseSpeed, floor MinSpeed)"]
    K --> L["Apply ActualSpeed = CurrentSpeed + CurrentSpdSkills - SpeedDebuffs; Front-Block cap (0.988..1.0x)"]
    L --> M["Update Lanes & Overlap bumps (0.4 HL out); Drain HP via LastSelfSpeed & stacked StatusMod"]
    M --> N{"x >= course.dist_m?"}
    N -- No --> B
    N -- Yes --> O["Interpolate photo-finish time t_cross & record stats"]
```

### 5.5 Simulation Modes & Monte Carlo Design

1. **Mode 1 — Umalator A/B Duel (`compare_umas_mc`, fast solo-physics mode):**
   - Runs `N = 500–2000` iterations with **Common Random Numbers (CRN)** so skill random points, start delay, section RNG, and downhill rolls match between Build A and Build B — cutting variance dramatically (typically `<0.05 L` standard error in `<10 ms` native Rust!).
   - Models simplified single-runner Position Keep / virtual pacemaker (just like `uma-tools` Umalator) when comparing two builds head-to-head without simulating 9/12 AI bodies.
   - Outputs **`mean_lengths`, `median_lengths`, `p25/p75`, `win_pct`, `full_spurt_pct`, `hp_survival_pct`, `rushed_pct`**, and per-skill **marginal length contribution** (`run_without_skill_i - baseline`).
2. **Mode 2 — Full Field (9-runner CM / 12-runner LoH):**
   - Required to accurately simulate **Spot Struggle**, **Dueling (*Oikurabe*)**, **Front/Side Blocking**, **`No Stopping Me!` (`infront_near_lane_time`)**, and **`order_rate`** conditions (`A&S`, `LPSI`, `Moving Past`).
   - Run `N = 200–500` iterations for lobby matchup testing (e.g., testing 2 Front + 1 Ace vs 1 Runaway rabbit vs Debuffer).
3. **Migration & Verification Invariants (unit tests):**
   - Closed-form `evaluate_race_physics()` remains untouched as an instant (`<1 µs`) UI summary for stamina margins, while `simulate_race_mc()` powers an opt-in "Umalator Sim" tab / CLI subcommand.
   - Verify: (a) `StartDash` caps cleanly at `0.85 * BaseSpeed` with zero carryover; (b) `TargetSpeed` skill firing purely inside `v < v_max` yields **`0.00 L`** while `CurrentSpeed` yields **`> 0.5 L`**; (c) Kyoto 3200m `Downhill` at `1200 AdjustedWit` converges to **`~70.6%`** occupancy (not `85%`); (d) `564 Escapades` with `N=1` (`Dominator` only) triggers `Dominator` **`100%`** of procs, excluding green passives; (e) `Rushed` mean duration converges to **`5.23 ± 0.1 s`** (zero Frenzied debuffs).

---

## 6. Sources & References

1. **Umamusume Wiki — Game:Mechanics** (reverse-engineered tick formulas, Position Keep, Competition, Lanes, Blocking, Rushed, SLB, Conserve Power, Last Spurt candidate search): [umamusu.wiki/Game:Mechanics](https://umamusu.wiki/Game:Mechanics)
2. **Umamusume Wiki — Skill Pages:** [`100201` Angling and Scheming](https://umamusu.wiki/Game:Skills/100201), [`900201` A&S Inherit](https://umamusu.wiki/Game:Skills/900201), [`100591` Moving Past](https://umamusu.wiki/Game:Skills/100591), [`900591` Moving Past Inh](https://umamusu.wiki/Game:Skills/900591), [`100271` Let's Pump Some Iron!](https://umamusu.wiki/Game:Skills/100271), [`900041` Red Shift Inh](https://umamusu.wiki/Game:Skills/900041), [`100101` Shooting for Victory!](https://umamusu.wiki/Game:Skills/100101), [`900101` SfV Inh](https://umamusu.wiki/Game:Skills/900101), [`200642` Straightaway Spurt](https://umamusu.wiki/Game:Skills/200642), [`200641` Encroaching Shadow](https://umamusu.wiki/Game:Skills/200641), [`200491` No Stopping Me!](https://umamusu.wiki/Game:Skills/200491), [`200492` Nimble Navigator](https://umamusu.wiki/Game:Skills/200492), [`201581` Highlander](https://umamusu.wiki/Game:Skills/201581), [`110071` 564 Escapades](https://umamusu.wiki/Game:Skills/110071), [`910071` 564 Escapades Inh](https://umamusu.wiki/Game:Skills/910071).
3. **GameTora — Global Server Data (Dec 2026):** [Kyoto Racetrack](https://gametora.com/umamusume/racetracks/kyoto), [Nakayama Racetrack](https://gametora.com/umamusume/racetracks/nakayama), [Half Anniversary Balance Patch — Skills](https://gametora.com/umamusume/guides/half-anni-balance-patch-skills), [Race Mechanics Handbook](https://gametora.com/umamusume/race-mechanics) (citing KuromiAK's Race Mechanics Doc).
4. **uma.guide — Track Features (Slope & Downhill exact formulas):** [uma.guide/guides/race-track-features](https://uma.guide/guides/race-track-features)
5. **Umalator Global (`alpha123/uma-tools`):** [alpha123.github.io/uma-tools/umalator-global](https://alpha123.github.io/uma-tools/umalator-global/)
6. **JP Markov Downhill Analysis (AKT, note.com):** [note.com/akt4250/n/n40f324da5141](https://note.com/akt4250/n/n40f324da5141) & [umamusumeschool.com/downhill](https://umamusumeschool.com/downhill/)
7. **JP Wiki — Adventure of 564 (official exclusion quote & debuffer usage):** [umamusume.wikiru.jp/?Adventure of 564](https://umamusume.wikiru.jp/?Adventure%20of%20564)
8. **Repository Baseline:** [`src/core/race.rs`](../../src/core/race.rs), [`src/core/mod.rs`](../../src/core/mod.rs), [`Cargo.toml`](../../Cargo.toml)
