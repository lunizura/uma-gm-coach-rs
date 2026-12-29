# 04 — Limited Roster & Budget / F2P Playbook (Global Grandmasters, Dec 2026 – Apr 2027)

> **Scope:** Actionable strategies, exact Limit Break (LB) breakpoints, accessible Uma rosters, asymmetric PvP comps, daily borrow bootstrapping, and carat discipline for F2P, low-spender, and newer accounts competing in *Umamusume: Pretty Derby* Global during **Grandmasters: Legacies Immortal** (Dec 2026 – Apr 2027, leading into **Project L'Arc**).
>
> **Codebase alignment:** All per-LB stats, effective Friendship Bonus (`effFB`), effective Specialty Priority (`effSPrio`), and multipliers are computed directly from the 48-card database in [`src/data/mod.rs`](file:///home/antigravity/uma-gm-coach-rs/src/data/mod.rs) and [`src/data/card_stats.rs`](file:///home/antigravity/uma-gm-coach-rs/src/data/card_stats.rs) using [`effective_fb_mult`](file:///home/antigravity/uma-gm-coach-rs/src/core/sim.rs#L58-L65) and [`effective_te_pct`](file:///home/antigravity/uma-gm-coach-rs/src/core/sim.rs#L68-L85) in [`src/core/sim.rs`](file:///home/antigravity/uma-gm-coach-rs/src/core/sim.rs). Cards not yet in the 48-card DB (e.g., `King Halo SR Speed`, Club/Story extras) are sourced from GameTora and explicitly flagged.

---

## 1. Limited Support Card Strategy & Borrow Decision Tree

### 1.1 The Golden Borrow Rule: `Progenitors & Guides` vs MLB Ace Carries

In Grandmasters, **scenario mechanics trump raw card power**: you *must* run `Progenitors & Guides` (`prog`, card ID `30137`) to access Pure Passion, the 3 Goddess Outings, extra fragments, `Uma Stan`, and `Divine Speed`. However, **every single scenario mechanic works at `0LB`** — you only lose incremental stats at lower LB:

| `Progenitors & Guides` LB | `effFB` | `TE` | `ME` (bonded) | Stat Bonus (`Spd/Stam/Pow/Guts/Wit/SP`) | `IB` | `ev_eff` / `ev_rec` | Solo Rainbow Mult (`Great`) |
| --- | ---: | ---: | ---: | :---: | ---: | :---: | ---: |
| **0LB** | 26.5% | 0% | 15% | `+1 / 0 / +1 / 0 / 0 / +1` | 15 | 15% / 20% | `1.556×` |
| **1LB** | 27.6% | 0% | 15% | `+1 / +1 / +1 / 0 / 0 / +1` | 16 | 16% / 23% | `1.569×` |
| **2LB** | 29.8% | 0% | 15% | `+1 / +1 / +1 / 0 / 0 / +1` | 18 | 18% / 26% | `1.597×` |
| **3LB** | 32.0% | 5% | 15% | `+1 / +1 / +1 / 0 / 0 / +1` | 20 | 20% / 30% | `1.705×` |
| **MLB** | 32.0% | 10% | 15% | `+1 / +1 / +1 / 0 / 0 / +1` | 20 | 20% / 30% | `1.786×` |

> **Key Delta Math:** Going `0LB → MLB` Progenitors gains `+10% TE`, `+5.5% effFB`, `+1 Stam Bonus` (already unlocked at `1LB`), `+5 IB`, `+10 Init Pow`, `+10% ev_rec`, and `+1 wit_rec`. Compare that against **what freeing your borrow slot unlocks**:
> - **Borrowing MLB `Mejiro Ramonu`** over `Daiwa Wit SR`: `+20% TE` (at 5 Spd skills), `+2 Wit / +1 SP` bonus, `HL4 / 60% HF` Slot #1 hint engine, `Superb Gait` (`+0.241×` raw mult *before* flat bonuses!).
> - **Borrowing MLB `Kitasan Black`** over `0–2LB Kitasan` or `Sweep SR`: `effSPrio 20 → 116` (`21.1% → 32.4%` Speed appearance rate, **+53.6% more rainbows**), `+1 Pow Bonus`, `Professor of Curvature`.
> - **Borrowing MLB `Mejiro McQueen [Dec 27]`** over `Cafe Stam SR` on Kyoto 3200m (CM24): **`+3 Stam / +2 Guts / +1 SP`** flat bonuses + `Light-Footed as a Hare` Gold recovery + velocity hybrid!
> - **Borrowing MLB `Gold City Guts [Feb/Mar]`** on Mile (CM25/CM26): `High Voltage` (#1–5 Mile accel) + `+3 Guts / +1 Pow`.
> - **Borrowing MLB `Gold City Speed (Run(my)way)`** on Med Debuffers: **Mandatory** `Keen Eye` + `HL4 / 60% HF` + `10% RB` + `+50` Chain Energy!

#### Borrow Decision Tree

```mermaid
flowchart TD
    A["Start Deck Build (Grandmasters)"] --> B{"Training a 564 Debuffer?"}
    B -- "Yes (Medium)" --> B1["BORROW MLB Gold City Spd (Run(my)way) for Keen Eye (slot owned Prog; only skip Prog if unowned)"]
    B -- "Yes (Long CM24)" --> B2["Run SR Debuff Wit/Stam core; borrow Symboli Rudolf Stam SSR (or MLB Wit) if owned Golds cover Dominator"]
    B -- "No (Ace / TT / Parent)" --> C{"Do you own 0LB+ Progenitors?"}
    C -- "No" --> C1["PERMA-BORROW MLB Progenitors (run MLB SRs + Haru/Kris Guts in slots 1-5)"]
    C -- "Yes (0LB-2LB)" --> D{"Is this a Long 3200m Ace (CM24)?"}
    D -- "Yes" --> D1["Run owned 0LB+ Prog -> BORROW MLB McQueen Stam (or MLB Creek if no Gold rec)"]
    D -- "No" --> E{"Own 3LB/MLB Ramonu?"}
    E -- "No" --> E1["Run owned 0LB+ Prog -> BORROW MLB Ramonu (Slot #1!)"]
    E -- "Yes" --> F{"Distance / Style Bottleneck?"}
    F -- "Mile (CM25/26)" --> F1["Run Prog + Ramonu -> BORROW MLB Gold City Guts (High Voltage)"]
    F -- "Front Runner (LoH/CM)" --> F2["Run Prog + Ramonu -> BORROW MLB Bourbon Wit (Groundwork/Solid Prep) or Maruzensky Spd"]
    F -- "General / Missing Spd Carry" --> F3["Run Prog + Ramonu -> BORROW MLB Kitasan (or Jungle Pocket Spd for backliners)"]
```

**Special rule for `0LB Progenitors` + `0LB Ramonu` owners:** Always slot your **owned `0LB` Progenitors** and **borrow MLB `Ramonu`** on Mile/Medium/Sprint Aces. `0LB` Progenitors loses only ~`10% TE` and `5 IB` vs MLB Progenitors, whereas `0LB Ramonu → MLB Ramonu` unlocks `+2 Wit / +1 SP Bonus`, `HL2 → HL4` (`40% → 60% HF`), `RB 1% → 5%`, and `+10% effFB` (`1.800× → 1.944×`!). If you own `3LB Ramonu`, you are in good shape to hold Rainbow Crystals for `El Condor Pasa Speed` (Apr 2027) or finish `MLB Ramonu` before pushing `Progenitors` past `1LB`.

> **Data-Hygiene Note on `0LB Prog` Pulls:** Global merged `Ramonu + Progenitors` on the Dec 1–25, 2026 banner. If you walked away with `3LB Ramonu` + `0LB/1LB Progenitors`, you already beat the worst-case F2P curve — **do not** chase `MLB Progenitors` with crystals.

---

### 1.2 Exact LB Cliffs: `0LB–2LB` SSR vs `MLB SR` Crossover

Formulas used in [`src/core/sim.rs`](file:///home/antigravity/uma-gm-coach-rs/src/core/sim.rs#L52-L65) (and verified against GameTora):
- **Effective Friendship Bonus:** `effFB = (1 + fb/100) × (1 + unique_fb/100) − 1` (multiplicative!)
- **Effective Specialty Priority:** `effSPrio = (100 + sprio) × (1 + unique_sprio/100) − 100`
- **Preferred-Facility Appearance %:** `App% = (100 + effSPrio) / (550 + effSPrio)` (4 other stats × 100 + 50 miss = 450)
- **Solo Rainbow Mult (Great Mood, bonded):** `Mult = (1 + effFB) × (1 + effTE) × (1 + 0.2 × (1 + effME))` *(excludes flat Stat Bonuses — always evaluate both together!)*

#### A. Key SSR LB Cliffs (From [`card_stats.rs`](file:///home/antigravity/uma-gm-coach-rs/src/data/card_stats.rs))

| SSR Card | 0LB | 1LB | 2LB | 3LB (Cliff?) | MLB | Verdict for Budget Accounts |
| --- | :---: | :---: | :---: | :---: | :---: | --- |
| **Kitasan Black** (`Spd`) | `1.637×` / 21.1% app / 0 SB | `1.674×` / 21.1% / `+1P` | `1.740×` / 21.1% / `+1P` | **`1.811×` / 27.2% / `HL2`** | **`1.811×` / 32.4% / 35 IB** | **Hard 3LB cliff.** `0–2LB` loses outright to MLB `Sweep` & `Shinko`. |
| **Mejiro Ramonu** (`Wit`, 5 Spd) | `1.800×` / 23.1% / `RB1` / 0 SB | `+1SP` / `RB2` | `HL3` / `RB3` | **`1.901×` / `+1W+1SP` / `RB5`** | **`1.944×` / `+2W+1SP` / `HL4` / 60% HF** | **3LB+ great; MLB huge** for Slot #1 `HL4`. `0LB` ok *only* for `Superb Gait` + 20% TE. |
| **Fine Motion** (`Wit`) | `1.742×` / 21.1% / 0 SB | `+1W` | `1.818×` / 22.4% | **`1.911×` / 23.1% / `ME15`** | **`1.992×` / `RB10` / `ME30`** | Usable `0–2LB` filler, explodes at `3LB–MLB`. (`15 IB` all LBs!) |
| **Agnes Tachyon** (`Spd`) | `1.739×` / 25.0% / 0 SB | `+1S` | `1.784×` / 26.8% | **`1.814×` / `+1S+1SP`** | **`1.814×` / `+1S+2SP` / `HL3`** | **`1LB+` usable** (44% `effFB` at 3LB+, **0% RB** everywhere). |
| **Maruzensky** (`Spd`, Lv5) | `1.800×` / 21.1% / `+1S` | `+1S+1P` / `RB2` | `1.845×` / `RB3` | **`1.922×` / `ME15` / `RB5`** | **`1.969×` / `ME30` / `HL2`** | **`1LB+` playable** on Fronts thanks to `+25%` Lv5 unique TE. |
| **Jungle Pocket** (`Spd`, Jan/Feb) | `1.500×` / 25.0% / `+3S+1SP` | `+3S+1P+1SP` | `1.524×` / `RB7` | **`1.613×` / `TE5` / `HL2`** | **`1.716×` / `TE10` / `RB10`** | Flat **`+3 Spd`** bonded works even low-LB; **save for Pasa Spd** if F2P. |
| **Super Creek** (`Stam`) | `1.742×` / **0 IB** / `RB5` | `+1St` / **0 IB** | `1.818×` / **0 IB** | **`1.864×` / 15 IB / `RB8`** | **`1.897×` / 30 IB / `RB10`** | **`3LB` bond cliff.** `0–2LB` only for `Swinging Maestro` on Long! |
| **Mejiro McQueen** (`Stam`, Dec 27) | `1.500×` / 25.0% / `+3St` | `+3St+1SP` | `1.560×` / 26.8% | `1.584×` / `+3St+1G+1SP` | **`1.620×` / 28.6% / `+3St+2G+1SP`** | **Borrow MLB** for CM24; even `0LB` has `+3 Stam` bonded. |
| **Mihono Bourbon** (`Wit`, Jan) | `1.650×` / 25.0% / `RB0` | `+1S` | `1.707×` / 25.9% | `1.736×` / `+1S+1W` / `HL2` | **`1.794×` / `+1S+2W` / `TE15`** | Front-only specialist (`Solid Prep` / `Groundwork`, **0% RB**). |
| **Gold City** (`Guts`, Feb/Mar) | `1.627×` / 23.1% / `+3G` | `+1P+3G` | `1.670×` / `HL2` | **`1.693×` / `HF30` / `RB5`** | **`1.720×` / `HF40` / 35 IB / `HL3`**\* | Borrow for Mile `High Voltage`; `0LB` still carries `High Voltage`! |
| **El Condor Pasa** (`Spd`, Apr 27) | `1.449×` / 25.0% / `+2S+1×4+1SP` | `1.469×` / **`+2SP`** | `1.501×` / `RB3` | **`1.613×` / `TE5` / `HL3` / `RB5`** | **`1.690×` / `TE10` / 26.8% / `HF50`** | **`1LB+` unlocks `+2 SP`**, **`3LB` unlocks `TE5` + `HL3` + `RB5`**. **#1 F2P Save!** |

*\*Discrepancy note on `gold_city` `30153`: GameTora `30153` MLB confirms **`Lv 3 Hint Levels`** (`HL3`), whereas [`card_stats.rs`](file:///home/antigravity/uma-gm-coach-rs/src/data/card_stats.rs#L502) and [`mod.rs`](file:///home/antigravity/uma-gm-coach-rs/src/data/mod.rs#L564) currently store `hint_lv: 2` / `hl: 2`.*
*(Exact `pasa_spd` check from [`card_stats.rs`](file:///home/antigravity/uma-gm-coach-rs/src/data/card_stats.rs#L571-L582): all LBs grant `+2 Spd / +1 Stam / +1 Pow / +1 Guts / +1 Wit` bonded; `1LB` adds `+1 SP` (`+2 SP` total = **+8 flat Stat Bonus points!**). At MLB: `TE 10%`, `ME 40%`, `SPrio 65 (26.8% app)`, `IB 30`, `RB 5%`, `HL3 / 50% HF`, `Mult = 1.690×` **plus** those +8 flat bonuses!)*

*(Note on `mcqueen_stam` / `gold_city` / `pasa_spd`: Their `Mult` column looks lower than `mayano_stam_sr` purely because `Mult` excludes **flat Stat Bonuses** like `+3 Stam`, `+3 Guts`, or `+2 Spd / +1×4 / +2 SP` — on a Lv5 facility with base gain 12–15, `+3` flat bonus adds **+20% to +25% MORE base training** before multiplying with `effFB`, `TE`, and `Mood`!)*

#### B. The MLB SR Roster That Beats `0LB–2LB` SSRs (Verified Numbers)

| MLB SR Card | Type | `effFB` | `effSPrio` (`App%`) | `TE` | `ME` | `Mult` (`Great`) | `IB` | `RB` | `HL` / `HF` | Flat SB (`S/St/P/G/W/SP`) | Why It Crushes Low-LB SSRs |
| --- | :---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | :---: | :---: | --- |
| **Sweep Tosho** (`sweep_sr`) | Spd | 30.0% | 50 (`25.0%`) | 10% | 40% | **`1.830×`** | 25 | 5% | 0 / 20% | `+1 SP` | **Beats `0–2LB Kitasan`** on BOTH `Mult` (`1.830` vs `1.637–1.740`) AND `App%` (`25.0%` vs `21.1%`); `+30 En` event. |
| **Shinko Windy** (`shinko_sr`) | Spd | 37.5% | 35 (`23.1%`) | 5% | 30% | **`1.819×`** | 15 | **10%** | 0 / 0% | `+1 Spd` | **Beats `0–2LB Kitasan`** on `Mult`, `App%`, `RB` (`10%` vs `5%`), AND `+1 Spd` bonus + `25 Init Spd`! |
| **King Halo*** (`20020`, GT) | Spd | 20.0% | **60 (`26.2%`)** | 5% | 30% | `1.588×` | 25 | 0% | **3 / 50%** | **`+1 Spd, +1 Pow`** | Huge **`+1 Spd +1 Pow`** + `26.2% App%` (higher than Sweep & 0–2LB Kitasan!) + `HL3` (`Firm ○`, `Corner Rec ○`, `Homestretch Haste`). *0% RB caveat.* |
| **Jungle Pocket** (`pocket_sr`) | Spd | 37.5% | 35 (`23.1%`) | 0% | 20% | `1.705×` | 30 | 5% | 2 / 30% | `+1 Pow, +1 SP` | Budget **`Straightaway Spurt`** hint source for CM24 Aries End Closers! |
| **Daiwa Scarlet** (`daiwa_wit_sr`) | Wit | 30.0% | 50 (`25.0%`) | 0% | 55% | `1.703×` | **40** | 5% | 2 / 30% | `+1 Wit` | Fastest bonding Wit SR (`40 IB` = instant rainbows in Jr Year!) + `50 SPrio`. |
| **Matikanefukukitaru** (`fuku_wit_sr`) | Wit | 32.0% | 35 (`23.1%`) | 5% | 50% | **`1.802×`** | **40** | 0% | 2 / 40% | `+1 Wit` | Highest MLB SR Wit multiplier + `40 IB` + **`+60 En`** event! (Watch `0% RB`.) |
| **Marvelous Sunday** (`marvelous_wit_sr`) | Wit | 20.0% | 50 (`25.0%`) | 0% | 55% | `1.572×` | 25 | **10%** | 2 / 30% | `+1 Wit` | **Debuffer MVP:** `Hesitant Front` + `Hesitant Pace` hints + `10% RB`! |
| **Seiun Sky** (`seiun_wit_sr`) | Wit | 20.0% | 50 (`25.0%`) | 10% | 50% | `1.716×` | 30 | 5% | 2 / 30% | `+1 SP` | Solid F2P Wit stick + **`Hesitant Late Surgers`** hints for debuffers! |
| **Nice Nature** (`nature_wit_sr`) | Wit | 20.0% | 0 (`18.2%`) | **15%** | 30% | `1.739×` | 30 | 5% | 0 / 0% | `+1 Wit` | Off-specialty `15% TE` roamer + `Hesitant Late`/`Sharp Gaze`/`Murmur` (cannot use on Nice Nature trainee). |
| **Manhattan Cafe** (`cafe_stam_sr`) | Stam | 20.0% | **80 (`28.6%`)** | 5% | 40% | `1.613×` | 25 | **10%** | 2 / 30% | `+1 Stam` | **Best F2P Long Stam stick:** beats `0–2LB Creek` on `App%` (`28.6%` vs `24.2–25.7%`), `IB` (`25` vs `0`), and `RB` (`10%`). |
| **Mayano Top Gun** (`mayano_stam_sr`) | Stam | **37.5%** | 62 (`26.5%`) | 10% | 20% | **`1.876×`** | **0** | 5% | 0 / 0% | `+1 SP` | Insane raw multiplier (`1.876×`, close to MLB Creek `1.897×`!), **0 IB** — force early Blue/groupings! |
| **Symboli Rudolf** (`rudolf_stam_sr`) | Stam | 32.0% | 65 (`26.8%`) | 5% | 0% | `1.663×` | 20 | 5% | 2 / 40% | `+1 Stam, +1 SP` | Budget **`Subdued ×4` + `Tether`** debuffer card (strictly better than `R Wit Rudolf`!). |
| **Air Groove** (`air_groove_sr`) | Guts | 20.0% | 60 (`26.2%`) | 10% | 45% | **`1.703×`** | 30 | **10%** | 2 / 40% | `+1 Guts` | **Best F2P Guts SR:** `10% RB`, `10% TE`, beats `kris_guts` MLB (`1.584×`, `0% RB`) in RB & mood, plus `Hesitant/Flustered End` hints! |
| **Oguri Cap** (`oguri_guts_sr`) | Guts | 30.0% | 50 (`25.0%`) | 5% | 0% | `1.638×` | 20 | **10%** | 2 / 40% | `+1 Spd, +1 Pow` | Great Sprint/Mile Guts filler (`+1 Spd / +1 Pow`, `10% RB`). |
| **Aoi Kiryuin** (`aoi_pal_sr`)† | Pal | — | — | 5% | — | `1.260×` | 25 | 0% | — | `20 Init Wit` | **−25% En cost / −35% Fail**, `~232–270 SP` across 5 dates + intro, **`Hesitant End Closers`** (`Gift of Words`) + `Subdued Front` (Date 5). Debuff/parent MVP! |

*\*`King Halo SR Speed` (`20020-king-halo`, GameTora) is **not** in the 48-card DB; add it as a Custom Card in-app if you run it.*
*†**Codebase Discrepancy Note (`aoi_pal_sr` & `gold_city_spd`):** GameTora verifies `Aoi Kiryuin SR` MLB grants **~232–270 SP** across her 5 dates + special events and **+134–164 Energy** (before randoms), while [`card_stats.rs`](file:///home/antigravity/uma-gm-coach-rs/src/data/card_stats.rs#L649-L652) currently stores `events.energy: 240, stats[5]: 65` (swapped vs [`mod.rs`](file:///home/antigravity/uma-gm-coach-rs/src/data/mod.rs#L638)'s `~240 event SP`). Similarly, `Gold City Speed` (`30014`) chain events give **`+50 Energy`** on GameTora (matching [`mod.rs`](file:///home/antigravity/uma-gm-coach-rs/src/data/mod.rs#L608)), whereas [`card_stats.rs`](file:///home/antigravity/uma-gm-coach-rs/src/data/card_stats.rs#L584-L587) stores `stats[5]: 50, energy: 0`. Use GameTora's values when planning energy.*

---

### 1.3 Full Welfare / Event / Story / Friend-Point / Club-Point Tier List

> **CRITICAL 2LB WELFARE RULE:** Welfare/Event SSR cards **unlock their Unique Effect at `2LB`, NOT `0LB`!** Never slot a `0LB` or `1LB` welfare SSR — wait until **`2LB+`**, or stick to MLB SRs.

| Tier | Card (Source & Cost) | Type | 2LB Unique Unlock (Exact Cliff!) | MLB Key Stats & Role |
| :---: | --- | :---: | --- | --- |
| **SS** | **Haru Urara** `[Urara's Day Off!]`<br>*(FP Shop: **10,000 FP × 5 = 50,000 FP**)* | Guts | **2LB:** `+10%` mult FB (`16% → 29.8% effFB`!) & `RB 2% → 8%`! | `32% effFB`, **`15% TE`**, `30% ME`, `50 SPrio`, **`10% RB`**, **`+1 SP`**, `Mult 1.913×` (**higher raw mult than MLB Kitasan `1.811×`!**). *0 IB — force early Blue/groupings!* **Buy copy #1–#5 before follow slots.** |
| **S** | **Symboli Kris S** `[Unyielding Resolve]`<br>*(Free 2nd Anni: 2 Login [until Jan 4, 2027] + 3 Missions [until Jan 6, 2027])* | Guts | **2LB:** `+2 Guts Bonus` when bonded (`0 → +2`)! | `20% effFB`, `10% TE`, `65 SPrio` (`26.8%`), `30 IB`, `+2 Guts / +1 SP`, `HL2 / 40% HF`, **`0% RB`**, `Burning Soul`. Amazing free Sprint/Mile Guts card (pair with `Haru` on LoH #2!). *Claim before Jan 4–6!* |
| **A** | **Mejiro McQueen** `[Your Team Ace]`<br>*(Main Story Act 1 Ch 1 Ep 14 + Club Shop: **6,000 CP** for copies 2–5)* | Stam | **2LB+:** Scales `+1 Stam` + `20 Init Stam` unique | `30% FB`, `50 SPrio`, `30% ME`, `20 IB`, `5% RB`, `+1 Stam / +1 Guts`, `HL2`, **`Cooldown`** (Long gold recovery!). **#1 Club Shop priority** if lacking Creek/McQueen for CM24. |
| **A** | **Narita Brian** `[Two Pieces]`<br>*(Main Story Act 1 Ch 4 + Club Shop: **6,000 CP**)* | Spd | **2LB+:** Story speed scaling (`~35 SPrio` at MLB) | Free Speed filler for Med/Long accounts lacking MLB SRs; grants **`Lone Wolf`** + Med/Long corner/straight whites. **#2 Club Shop priority.** |
| **A (Debuff)** | **Rice Shower** `[Showered in Joy]`<br>*(Main Story Act 1 Ch 2 Ep 13 + Club Shop: **6,000 CP**)* | Stam | **2LB:** `+10%` mult FB (`16% → 29.8%`!) + **`+20% HF` (`33% → 56%`!)** | `32% effFB`, `50% ME`, `35 SPrio`, `15 IB`, `5% RB`, `HL2 / 60% HF`, `+1 Guts`. **Debuffer gem:** `Subdued/Flustered Pace Chasers` + `Firm ○` + `Kyoto ○`! Stop at `2LB` if saving Club Points! |
| **B** | **Katsuragi Ace** `[Hold Aloft the Blazing Torch]`<br>*(Free Grandmasters Event welfare)* | Spd | **2LB:** `+2 Speed Bonus` when bonded (`0 → +2`)! | `25% effFB`, `35 SPrio`, `30% ME`, `20 IB`, `5% RB`, `+2 Spd / +1 SP`, `0% TE`, `HL1`, `Unyielding`. **Trash at `0–1LB` (`1.440–1.452×`, 0 SB);** decent Front/Med filler at `MLB`. |
| **B** | **Winning Ticket** `[Dreams Do Come True!]`<br>*(Main Story Act 1 Ch 3 Ep 13 + Club Shop: **6,000 CP**)* | Pow | **2LB+:** `10% FB` + `15 IB` unique (`30 IB` total at MLB) | `32% effFB`, `5% TE`, `30% ME`, `35 SPrio`, **`+1 Pow`**, `HL2 / 40% HF`, `0% RB`, `In Body and Mind` (GM already hands this out on GR+WBC+SWBC!). Lower Club priority than McQueen/Brian. |
| **B (Niche)** | **Team Sirius** `[Passing the Dream On]`<br>*(Main Story Finale Pt 1 + Club Shop: **6,000 CP**)* | Group | — | `15% FB`, `5% RB`, `10% Fan`, `+1 SP`, Speed-heavy events. **TRAP:** **Blocks** `Special Week`, `Silence Suzuka`, `Mejiro McQueen`, `Rice Shower`, `Narita Brian`, and `Winning Ticket` trainees/cards! Never combine with `Progenitors`. |
| **C** | **Special Week** `[Take Hold of Our Dreams!]`<br>*(Main Story Finale Pt 2 + Club Shop: **6,000 CP**)* | Guts | — | `25% FB`, `5% RB`, `10% Fan`. Heavily outclassed by **free `Haru Urara` + free `Symboli Kris S`** — **skip** spending Club Points here. |
| **Past/Event** | **Mejiro Dober** `[My Thoughts, My Desires]` *(Event)* / **Tokai Teio** *(Dec 27 Story Event)* | Wit / Spd | Always **2LB+** minimum | Grab every event welfare to MLB during `2× TP` Story Event boost (~20 boosted runs for 400k pts) — even niche event SSRs help Team Trials/parent runs! |

**Club Point Budget Rule:** Club Shop copies 2–5 cost **`100 + 900 + 2,000 + 3,000 = 6,000 Club Points`** (with shoe donations capping around **200 CP/day** plus monthly club rank payouts). Join an active club immediately at Team Rank E3 and **MLB ONE card at a time** — Priority: `McQueen Stam` (CM24 Long) → `Rice Shower Stam` (`2LB` stop for debuffer hints, or full MLB) → `Narita Brian Spd` (`Lone Wolf` Med/Long).

---

## 2. Limited Uma Roster Playbook

### 2.1 The 14 Accessible / High-Value Umas That Win CM & LoH

> **Rarity Reality Check:** Of the 14 staple roster Umas below, **12 are `1★` or `2★`** (every account pulls them passively while summoning Support Cards!) and **2 (`Oguri Cap`, `Symboli Rudolf`) are `3★` launch Umas** obtainable via the **3★ Starter Pick Ticket**, anniversaries, or off-rate pulls. *(Save your 3★ Pick Ticket until finishing beginner missions to avoid a duplicate!)*

| Uma (Variant) | Base | Growth (`S/St/P/G/W`) | Surface | Dist (`Sp/Mi/Me/Lo`) | Style (`Fr/Pa/La/En`) | Key Unique / Awakening / Evo | CM & LoH Viability |
| --- | :---: | :---: | :---: | :---: | :---: | --- | --- |
| **Oguri Cap** (`Starlight Beat`) | 3★* | `+20 / 0 / +10 / 0 / 0` | T:**A** D:**B** | E / **A** / **A** / B | F / **A** / **A** / D | `Triumphant Pulse` / `Gourmand` | **#1 Universal Starter Ace.** Wins Sprint/Mile/Med/**Dirt** (CM25, CM26, LoH #2). *1★ Dirt patch → A!* |
| **Symboli Rudolf** (`Emperor's Path`) | 3★* | `0 / +20 / 0 / +10 / 0` | T:**A** D:G | E / C / **A** / **A** | B / **A** / **A** / C | `Divine Might` / **`Dominator`** | **Med/Long Debuffer SS** (DO NOT evolve `Dominator`!) + solid Long Ace backup. |
| **El Condor Pasa** (`El☆Número 1`) | 2★ | `+20 / 0 / 0 / 0 / +10` | T:**A** D:**B** | F / **A** / **A** / B | E / **A** / **A** / C | `Corazón ☆ Ardiente` | **Best F2P Dirt & Mile/Med Ace.** `1★` Dirt patch → A; dominates Budget CM26 Dirt & LoH #1! |
| **Gold Ship** (`Red Strife`) | 2★ | `0 / +20 / +10 / 0 / 0` | T:**A** D:G | G / C / **A** / **A** | G / B / B / **A** | `Warning Shot` / innate `Uma Stan` | **Evergreen F2P Long/Med CM Group A Killer** (CM24 Aries w/ `Straightaway Spurt` / `Encroaching Shadow`). |
| **Daiwa Scarlet** (`Peak Blue`) | 2★ | `+10 / 0 / 0 / +20 / 0` | T:**A** D:G | F / **A** / **A** / B | **A** / **A** / E / G | `Red Ace` / `Head-On` secret | Top F2P Front/Pace Ace; **Sr Late Dec Arima secret** (`+15 All, +50 SP, Head-On/NN`) **triple-dips w/ SWBC + Red!** |
| **Vodka** (`Wild Top Gear`) | 2★ | `+10 / 0 / +20 / 0 / 0` | T:**A** D:G | F / **A** / **A** / F | C / B / **A** / F | `Xceleration` / `Straightaway Rec.` | **Strong F2P Mile Late Ace** (CM25 Tokyo 1600m) + easy Team Trials Mile anchor. |
| **Mayano Top Gun** (`Scramble☆Zone`) | 2★ | `0 / +20 / 0 / +10 / 0` | T:**A** D:E | D / D / **A** / **A** | **A** / **A** / B / B | `1st Place Kiss ☆` / `Deep Breaths` | **Multi-style Flex Ace** (Front/Pace/Late/End on Med & Long CM24!); high utility w/ `20% Stam` growth. |
| **Super Creek** (`Murmuring Stream`) | 2★ | `0 / +10 / 0 / 0 / +20` | T:**A** D:G | G / G / **A** / **A** | D / **A** / B / G | `Clear Heart` + innate **`Swinging Maestro`** | **Best F2P CM24 Long Safety Ace!** Free `Swinging Maestro` lets you skip Creek SSR and borrow `McQueen Stam`! |
| **Grass Wonder** (`Stone-Piercing Blue`) | 1★ | `+20 / 0 / +10 / 0 / 0` | T:**A** D:G | G / **A** / B / **A** | F / **A** / **A** / F | `Focused Mind` / **`Dominator`** | **#1 F2P Speed Debuffer** (End Closer, **DO NOT evolve `Dominator`!**) + viable Budget Mile Late Ace. |
| **Agnes Tachyon** (`tach-nology`) | 1★ | `+20 / 0 / 0 / +10 / 0` | T:**A** D:G | G / D / **A** / B | E / **A** / B / F | `Physiology` (heal) / **`Dominator`** | **#2 F2P Speed Debuffer** (DO NOT evolve!) + **3★ Green Spark parent** (heals `XOguri` / Med stamina!). |
| **Nice Nature** (`Poinsetta Ribbon`) | 1★ | `0 / 0 / +20 / 0 / +10` | T:**A** D:G | G / C / **A** / **A** | F / B / **A** / D | **`Mystifying Murmur` + `All-Seeing Eyes`** | **#1 Stamina Debuffer** (must run **Late Surger** for `All-Seeing Eyes`! Needs **45 Kikuka Sho garlands** to max Awaken). |
| **Sakura Bakushin O** (`Blossom in Learning`) | 1★ | `+20 / 0 / 0 / 0 / +10` | T:**A** D:G | **A** / B / G / G | **A** / **A** / F / G | `Class Rep = Bakushin` | **LoH #2 Nakayama 1200m Sprint Queen** + TT Sprint carry; double Sprinters Stakes secret (`+15 Spd, +45 SP, Hot Topic`). |
| **Air Groove** (`Empress Road`) | 1★ | `+10 / 0 / +20 / 0 / 0` | T:**A** D:G | C / B / **A** / E | D / **A** / **A** / G | `Empress's Pride` | Budget Mile/Med/Sprint filler (`4★` Sprint patch → A!) + solid parent for `Groundwork`/Pace builds. |
| **King Halo** (`King of Emeralds`) | 1★ | `0 / 0 / +20 / +10 / 0` | T:**A** D:G | **A** / B / B / C | G / B / **A** / D | `Call Me King` / `Gap Closer` | Budget **LoH #2 Sprint Late** + TT Sprint flex (1★ Mile/Med patch for easier career goals!). |

*\*`Oguri Cap` and `Symboli Rudolf` are 3★ launch characters (ticket-selectable). Note: Raise your key **1★/2★** parent Umas (`Agnes Tachyon`, `El Condor Pasa`, `Mejiro Ryan`, `Super Creek`) to **3★** using Daily Legend Races / Goddess Statues — **2★ and below cannot generate Green Sparks** (cannot pass down their unique skill)!*

> **Also Free:** **Haru Urara** (`1★`, Dirt A / Sprint A / Mile B) handles your starter Team Trials Dirt slot while you build a Dirt-patched `El Condor Pasa` / `Oguri Cap`. **Mejiro Ryan** (`1★`, `Let's Pump Some Iron!` at `3★`) is the #1 F2P Late/End **parent** — rush her to `3★`!

---

### 2.2 Red / Pink Aptitude Spark Patching Recipes

#### Exact Cumulative Pink Spark Formula (`umamusu.wiki/Game:Inspiration`)

Total stars summed across **both parents + all 4 grandparents** determine your starting aptitude boost (**capped at `A` rank** and **+4 grades max** during Initial Inspiration). Classic & Senior Inspiration events can then bump **`A → S`** (`+10%` stat-equivalent: **Distance S ≈ +10% Speed**, **Surface S ≈ +10% Power/Accel**, **Style S ≈ +10% non-skill-proc Wit**!).

| Total Matching Pink Stars | Initial Aptitude Stage Upgrade | Example Patch |
| :---: | :---: | --- |
| **1★ – 3★** | **+1 grade** | `B → A` (`Oguri` / `El Condor Pasa` / `Taiki` Dirt) |
| **4★ – 6★** | **+2 grades** | `C → A` (`Air Groove` Sprint, `Gold Ship` Mile, `King Halo` Long) |
| **7★ – 9★** | **+3 grades** | `D → A` (`Maruzensky` Dirt, `Agnes Tachyon` Mile) |
| **10★+** | **+4 grades (Initial Cap!)** | `E → A` (`Mayano Top Gun` Dirt), **`F → B`** (`Grass` / `Tachyon` End Closer!) |
| *(Cannot reach A initially)* | `G` maxes at **`C`** initially (`10★`) | Needs Classic/Senior luck for `C → B → A` (avoid for Aces!) |

#### Practical Roster-Patching Playbook

1. **Turning Turf Stars into CM26 Dirt Aces (Funabashi 1600m):**
   - **`El Condor Pasa` (Dirt B) / `Oguri Cap` (Dirt B) / `Taiki Shuttle` (Dirt B):** Only **1★ Dirt** needed for `Dirt A`! Bring **7★–10★ Dirt** *only* if you want high odds to high-roll **`Dirt S`** during Classic/Senior inspirations — otherwise bring **1★ Dirt** + **12–15★ Mile** for `Mile S` (`+10%` Speed > `+10%` Power/Accel!).
   - **`Maruzensky` (Dirt D):** Needs **7★ Dirt** → `Dirt A` (strong budget Front Dirt option if lacking `Copano Rickey` / `Smart Falcon`!).
   - **`Mayano Top Gun` (Dirt E):** Needs **10★ Dirt** → `Dirt A` (only do if you already own a `9★` Dirt borrow + `1★` own Dirt spark).
   - *Reminder:* Dirt career fan checks in Grandmasters require **`40k / 60k / 80k`** fans (keep your optional G1 schedule crisp!).
2. **Turning `Grass Wonder` / `Agnes Tachyon` into End Closer Debuffers (`End F`):**
   - **Pro Secret (Strategy Aptitude Myth-Bust!):** Per [`Game:Mechanics`](https://umamusu.wiki/Game:Mechanics) & the EN Reference Doc, **Strategy Aptitude ONLY scales Wit for positioning, pacing, and Rushed checks — it does NOT affect skill activation rate!**
   - Therefore, a **`Grass Wonder` or `Agnes Tachyon` running `End Closer F` with `1,200 Wit` still procs `Dominator` + `564` + `Hesitant ×4` at full ~92.5% rate!**
   - **Why patch `End F → C/B` anyway?** Patching prevents falling so far behind that a Late Surger sits behind your End debuffer, **or** focus **`Dirt C`** + **`600 Pow`** on Dirt debuffers (`CM26`) — only bother patching `End` sparks if convenient; **prioritize inheriting `564 Escapades` + white debuff sparks first!**
   - *Exception:* **`Nice Nature` MUST stay `Late Surger A`** when running `All-Seeing Eyes` (fails if registered End Closer!).
3. **One-Star Distance Patches for Versatile Budget Aces:**
   - `Grass Wonder` `Med B → A` (`1★`), `King Halo` `Mile/Med B → A` (`1★`), `Vodka` / `Daiwa` / `El Condor Pasa` / `Tachyon` `Long B → A` (`1★` — widens CM24 & parent G1 routes!), `Gold Ship` `Mile C → A` (`4★`), `Air Groove` `Sprint C → A` (`4★`).
4. **Live Spark-Fixing Event (`Agnes Tachyon's Sparks for Science`, Global Dec 20–29, 2026; recurring ~every 2–3 mo):**
   - Filling the Research Gauge grants **3 Spark Research Reports** (plus `900` carats, `1` Rainbow Crystal Shard, `1` Gold Crystal Shard!). Each Report adds **`+1★` to ANY existing Blue, Pink, or Green spark (up to `3★`)** — even on old Veterans! **Highest F2P value:** upgrade a `2★ → 3★` `Medium`/`Long`/`Mile`/`Dirt` pink spark on your best white-spark parent, or `2★ → 3★` Stam/Pow blue spark! *(Cannot upgrade White sparks or change spark type.)*

---

## 3. Asymmetric PvP Team Comps to Beat Whales

### 3.1 Why Debuffers Beat Whales in CM (and Destroy Your Score in LoH)

- **Champions Meeting (`3v3v3`):** **Winner-takes-all!** Finishing 1st/8th/9th scores identically to 1st/2nd/3rd. Sacrificing 1 or 2 slots to drag *all 6 enemy Umas* down by **1.0–2.5+ lengths** turns a whale's `+300` stat advantage into an even coin flip for your best F2P Ace.
- **League of Heroes (`12-runner`):** **NEVER bring debuffers!** Score depends on the *combined* placements of all 3 of your Umas (1st+2nd+3rd). Bringing even 1 debuffer throws away ~150+ points per race and ruins `Platinum 4`. Always run **3 Aces** (Front/Pace preferred) in LoH.

### 3.2 `1 Ace + 2 Speed Debuffers` vs `2 Aces + 1 Budget Debuffer`

| Comp | Lineup Blueprint | When to Run It | Key Advantage | Main Risk |
| --- | --- | --- | --- | --- |
| **1 Ace + 2 Speed Debuffers** | Best F2P Ace (`Oguri` / `Golshi` / `Daiwa` / `Creek`) + **`Grass Wonder` (End)** + **`Agnes Tachyon` (End)** *(or `Rudolf`)* | Lowest time/card investment; Medium CMs (CM23) & Long CMs (CM24) when facing whale lobbies | Stacks **`2× Dominator`** (`−0.25 m/s × 3s` base each) + **`2× Hesitant ×4`** = devastating wall-of-slow against *everyone* ahead | If your solo Ace late-starts or gets blocked, **zero backup win condition** |
| **2 Aces + 1 Budget Debuffer** | 2 Strong Aces (e.g., CM23 **`FFD` = 2 Front + 1 Debuffer**, `56.0% WR` on `uma.moe`!) + 1 `Grass`/`Tachyon` | Best overall EV once you have 2 real aces (especially Front+Front+Debuff or Pace+End+Debuff) | Redundancy against RNG/blocking while still taxing enemy Fronts/Paces | Slightly less total debuff stacking than double-Dom |
| **2 Stamina Debuffers (Niche)** | 1 High-Stam Ace + `Nice Nature` (Late: `Murmur` + `ASE`) + `Wed. Mayano Top Gun` | **CM24 Aries (3200m)** vs greedy low-stamina builds | Drains enemy HP into death-crawl (~−200–400 effective Stam equiv. on Med; lethal on 3200m!) | Feast-or-famine vs whales who overbuild 1250+ Stam + 2G; **only 1 free Stam debuffer** (`Nice Nature`) |

> **Rule — Never Mix 1 Speed + 1 Stamina Debuffer:** Half-draining stamina either kills the opponent or does **0.00L** (if they survive with 1 HP left!). Always commit to **2× Speed debuffers** (guaranteed value against *every* opponent) OR **2× Stamina debuffers** (if you own `Wed. Mayano`).

#### Exact Debuff Length Yield & Budget Math
- Using standard duration scaling `t = base_dur × (dist / 1000)` and `1 Length = 2.5 m`:
  - **`Dominator` (`−0.25 m/s`, `3.0s` base):** `0.60L` on 2000m (`6.0s`) | `0.72L` on 2400m (`7.2s`) | **`0.96L` on 3200m (`9.6s`)**!
  - **`Keen Eye` (`−0.20 m/s`, `3.0s` base, forced on Med via `564`):** `0.48L` on 2000m!
  - **`Hesitant` (`−0.10 m/s`, `3.0s` base, guaranteed proc!):** `0.24L` on 2000m | **`0.384L` on 3200m** per style!
  - **Double Speed Debuffer Total (2000m Med):** `2 × (0.60 + 0.48 + 0.24) =` **~2.64L** net drag on the target style (plus `−0.48L` from `2× Hesitant` on every *other* style)!

### 3.3 Exact Budget `564 Escapades` Debuffer Blueprint (Zero Gacha SSRs Needed!)

**Trainee:** `Grass Wonder` (1★) or `Agnes Tachyon` (1★) — register as **End Closer** in CM! *(Or `Nice Nature` 1★ registered **Late Surger** for Stamina-Killer CM24.)*

**Budget Deck (5 Owned SR/Welfares + 1 Borrow):**
1. **`Marvelous Sunday` SR Wit** (`marvelous_wit_sr`, MLB) — **`Hesitant Front` + `Hesitant Pace`** hints (`10% RB`, `HL2`)
2. **`Seiun Sky` SR Wit** (`seiun_wit_sr`, MLB) — **`Hesitant Late`** hints + strong Wit stats (`10% TE`)
3. **`Aoi Kiryuin` SR Pal** (`aoi_pal_sr`, MLB) — **`Hesitant End`** (`Gift of Words` after Finals w/ max bond!) + `Subdued Front` (Date 5) + `~232–270 SP`
4. **`Air Groove` SR Guts** (`air_groove_sr`, MLB) — backup **`Hesitant/Flustered End`** hints (`10% RB`, `HL2`)
5. **`Symboli Rudolf` SR Stam** (`rudolf_stam_sr`, MLB) — **`Subdued ×4` + `Tether`** *(or `Rice Shower Stam` 2LB+ for Pace drains; swap in `Nice Nature Wit SR` when training Grass/Tachyon)*
6. **Borrow (Medium CM):** **MLB `Gold City Speed [Run(my)way]`** (`30014`) — **ONLY way** to put `Keen Eye` on a `Dominator` Uma! (`HL4 / 60% HF`, `10% RB`, `+50` Chain En.)
   - **Borrow (Long CM24):** Drop `Gold City Spd`! Borrow `Symboli Rudolf Stam SSR` (or `MLB Ramonu` / `Fine Motion` to hit `1200 Wit` + SP faster).

**Guest Parent Borrow:** **`Summer Gold Ship [RUN! RUIN! LAUNCHER!]`** (3★+ w/ white debuff sparks like `Hesitant` / `Tether` / `Subdued`) for inherited **`564 Escapades`**.
- **Stat Goal:** **`1,000–1,200 Wit`** (`1000 → 1200 Wit` raises proc rate only `~91% → 92.5%`, so don't sweat perfection!), ~`600 Pow` + `650–850 Stam` just to stay alive and finish Career. Spam **Blue Wisdom** in Grandmasters for hint floods!

> **THREE IRON-CLAD DEBUFFER RULES (DO NOT VIOLATE):**
> 1. **ZERO Extra Golds:** Inherited `564 Escapades` fires **1 random unused Gold skill** ignoring *all* distance/position/vision conditions. Buying `Divine Speed`, `Swinging Maestro`, `Professor of Curvature`, or *any* non-debuff Gold **dilutes your RNG roll and ruins the debuffer!**
>    - **Medium (2000–2400m):** Buy **ONLY** `Dominator` + `Keen Eye` + `564 Escapades` (+ white debuffs).
>    - **Long (CM24 3200m):** **DROP `Keen Eye`!** Buy **ONLY** `Dominator` + `564 Escapades` so `564` has a **100% chance** to force `Dominator` ignoring its Medium-only condition!
> 2. **DO NOT EVOLVE `Dominator`:** `Grass Wonder` (`Yamato Nadeshiko`), `Agnes Tachyon` (`Latent One`), and `Symboli Rudolf` evolutions convert `Dominator` into a self-Speed skill and **remove the debuff** — click **DECLINE**! *(Same rule on `Wed. Mayano`'s `Mystifying Murmur` if running pure Stam-killer.)*
> 3. **SKIP `Frenzied` (Any Style):** Extends enemy `Rushed` by `+5s`, which actually **speeds up** whales who overbuilt Stamina (especially `Christmas Oguri`!).

---

### 3.4 Graded League Group B vs Open League: Carat & Effort EV Analysis

#### CM Finals Carat Rewards (Plus Round 1/2 Entry Payouts)

| League & Group | 1st Place | 2nd Place | 3rd Place | Participation / Format Notes |
| --- | ---: | ---: | ---: | --- |
| **Graded Group A** | **2,500** | **1,800** | **1,200** | Requires `3+ wins` in R1 AND `3+ wins` in R2 Group A |
| **Graded Group B** | **1,200** | **900** | **700** | Requires `≥1 win` in R2 (from either R2 Group A or B) |
| **Open Group A** | **1,000** | **850** | **700** | Rank-capped (historically B / B+ cap); same qualification rules |
| **Open Group B** | **700** | **600** | **500** | Lowest rewards, **still filled with calculator-min-maxed smurfs!** |

**Why Graded League (targeting Group B Finals + occasional Group A high-roll) wins EV for 95% of F2P players:**
1. **Graded B 1st (`1,200`) beats Open A 1st (`1,000`)** — and **`Graded B 3rd (700) = Open B 1st (700) = Open A 3rd (700)`!**
2. **Graded A 3rd (`1,200`) = Graded B 1st (`1,200`)** — so accidentally making Group A Finals is pure upside (`1,200` floor + `1,800–2,500` ceiling!).
3. **Zero wasted runs on cap-gimped Umas:** Open League requires dedicated grade-calculator runs to squeeze stats under the cap (and you can't reuse your normal UG/SS+/S+ Aces!). In Graded, **you enter the exact same Aces you train for Team Trials & LoH.**
4. **Always run all 4 daily entries in R1 & R2:** 3 entries are free (1 base + 2 daily mission tickets) and entry #4 costs `30 carats` — even a `3-2` entry refunds those 30 carats and adds extra statues/monies/pulls, *plus* gives you a 4th shot at hitting `3+` wins!
5. **Solo matchmaking tip:** Avoid queuing during the **first 2 hours** after CM round reset when sweaty whale rooms flood the queue.
6. **LoH EV Ceiling (`Platinum 4`):** `Plat 2 (23,000 pts) = 500 carats`, `Plat 3 (26,000) = 500`, **`Plat 4 (30,000) = 500`**, and every `2,000 pts` above `30,000` gives **only `+100 carats`** (theoretical cap `34,000`). **Do not burn carats or sanity chasing top-30,000 ranks** once you secure `Plat 4`!

---

## 4. Daily Borrow Parent-Bootstrapping Loop & Carat Roadmap

### 4.1 14-Day Parent-Bootstrapping Loop (`5` Daily Guest Borrows)

> **Global QoL Update:** Daily guest parent borrows were upgraded from **3 → 5 borrows/day** in Global (confirmed Jan 2026). That matches roughly a full day's natural TP (~4.8 runs/day without Toughness refills), letting every F2P player run borrowed parents *every single run*! *(Use `uma.pure-db.com/en-us/search` or `uma.guide` to filter `9★ Blue` + `Pink` + target `Green` unique + `White` sparks.)*

#### Exact Spark Odds (Why `SS+` / `1100+` + `30 TP` Reroll Changes Everything)

| Stat Tier | `1★` Blue | `2★` Blue | `3★` Blue | Per-Stat `3★` Chance (1/5 roll) |
| --- | ---: | ---: | ---: | ---: |
| **< 600** | 90% | 10% | **0%** | 0.0% |
| **600 – 1,099** | 50% | 45% | **5%** | 1.0% |
| **1,100+ (SS / SS+)** | **20%** | **70%** | **10%** | **2.0%** |

- **Blue Stat Bonus (Initial):** `1★ = +5`, `2★ = +12`, **`3★ = +21`** (`3` slots per lineage → **max `+63` from a `9★` single lineage**, or **`+126` total** across both `9★` parents + 4 grandparents; early own parents average `~15` vs `+63` from a borrowed `9★` lineage!).
- **White Spark Odds (per skill / G1 win / Scenario win):** `20%` (normal skill, G1, Scenario), `25%` (`◎`), **`40%` (Gold skill — passes down the *white* base version!)**; star weights `50% / 45% / 5%` (improved at `SS+`).
- **30 TP Spark Reroll (Global since July 1, 2026):** Whenever a great `20–24 G1` parent run finishes with a bricked `1★ Guts` blue spark, **always spend `30 TP` to reroll** — far cheaper than repeating a 30-minute run!

#### The 2-Week Bootstrapping Schedule (`5 Borrows/Day` → Self-Sufficient Lineage)

| Days | Phase | Guest Borrow Target (`uma.pure-db.com`) | Trainee & Goal | Output Kept |
| --- | --- | --- | --- | --- |
| **Days 1–3** | **Seed Grandparents** (15 runs) | `9★ Stam` or `9★ Pow` + target **Pink** (`Med`/`Long`/`Mile`/`Dirt`) + core **Green** (`Angling` Front / `Moving Past` Late-End / `Banquet` Pace) | **High-affinity 3★+ hubs** (`Oguri`, `El Condor Pasa`, `Gold Ship`, `Tachyon 3★`, `Ryan 3★`, `Daiwa`); aim **`1100+` Stam or Pow** + `15–24 G1` wins! | Best **`2★–3★` Blue** + **`2★–3★` Pink** + `8+` white sparks (use `30 TP` reroll on bricked Blues!) |
| **Days 4–7** | **Build Own Side-A Parent** (20 runs) | Same/complementary `9★` Blue + `Green` (`Iron!` or `Banquet` or `SFV`) | Pair your best **Day 1–3 Seed** (owned side) + **Guest `9★`** (borrowed side) on a *different* high-affinity `3★` hub (e.g., `Ryan` + `Tachyon` → train `Oguri` or `Rudolf`). | **Your own `6★–8★` Blue parent** with `◎` compatibility + `2×` core unique inherits + `URA/GM` whites! |
| **Days 8–11** | **Build Own Side-B Parent** (20 runs) | `9★` Blue + target **Pink** (e.g., `1★–3★ Dirt` for CM26, or `Long`/`Med` for `S` chases!) | Repeat with your **2nd best hub** paired with Guest `9★` (`564 Escapades` borrow for debuff/TT parents if needed!). | **2nd self-owned `6★–9★` parent** → you can now run **both** grandparents in-house OR keep borrowing a `9★` whale parent for free! |
| **Days 12–14** | **Ace Push + Research Reports** (15 runs) | Best **9★ Blue / target Pink / key Green** (`Angling`, `Moving Past`, `Banquet`, `SFV`, `Tarumae`) | Train your **3 CM/LoH Aces** using `Own 6–9★ Parent` + `Guest 9★ Parent` (`◎` compatibility!). Drop **`Sparks for Science` Research Reports** (`+1★` Blue/Pink/Green) on your best white-spark parent! | **3 CM-ready Aces** w/ target `S` Distance + inherited core accels |

> **Skip Traditional 4-Uma "Loop Breeding":** Both GameTora and competitive Global guides warn that strict 4-Uma loops take **~500 runs** and **do not increase `3★` spark odds**. Spend your 5 daily borrows feeding *real* `20–24 G1` parent runs with `◎` affinity (`GameTora Compatibility Calculator`).

---

### 4.2 F2P Carat Economy & Banner Roadmap (Dec 2026 – Apr 2027 → Project L'Arc)

#### Baseline Math
- **Spark Cost:** `1 Spark (200 pulls) = 30,000 carats` | `2 Sparks (400 pulls, ~50% MLB coin flip + 2 guarantees) = 60,000 carats` | **No pity carryover!**
- **Expected F2P Income:** Roughly **`15,000–20,000` carats/month** steady-state (~1 spark every **1.5–2 months** at Global's ~`1.35×` JP pace), **plus** seasonal spikes (e.g., 2nd Anni Dec 2026: up to `120` free scouts + `8,250` carats + free `Symboli Kris S`).
- **Low-Spender Best Value:** **Daily Carat Pack** (`500` paid immediately + `50/day × 30 = 1,500` free = `2,000` total; save the `500` paid solely for `50-paid` daily single pulls on target banners!).
- **Golden Rule:** **Support Cards > Umas** for every F2P/budget account. A single MLB meta Support Card buffs *every* CM for 6–12 months; a `30,000`-carat meta Uma only pays back `~600–1,300` extra carats per CM it wins (takes **20+ CM wins** to break even!).

#### Pull vs Skip Roadmap (Dates via GameTora Foresight Timeline, Dec 22, 2026 Est.)

| Window | Banner | Type | F2P Verdict | Rationale |
| --- | --- | :---: | :---: | --- |
| **Dec 1–25, 2026** *(Done)* | **Mejiro Ramonu (Wit) + Progenitors & Guides** *(Merged)* | Support | **MUST PULL** *(3LB–MLB Ramonu; 0LB+ Prog)* | 120 free pulls; Ramonu is #1 Wit card for ~1 yr (core #2 Wit even into L'Arc/beyond!). |
| **Dec 27, 2026** | **Nice Nature (Pow) + Mejiro McQueen (Stam)** | Support | **SKIP (Borrow!)** | McQueen Stam is #1 Long borrow for CM24 Aries; Nice Nature Pow is parent-loop borrow luxury. Save carats! |
| **Dec 27, 2026** | Ballroom Mejiro Ardan / Sakura Chiyono O | Uma | **SKIP** | Fun, not account-changing; save for Support Cards. |
| **Jan 2027** | **Sakura Laurel** / **Neo Universe** | Uma | **SKIP** *(Oshi exception: Neo)* | Both are SS-tier (`Laurel` CM24 Long, `Neo` Med + elite `+0.25` parent), **but borrowable as parents!** Only pull if sitting on `>90k` carats. |
| **Jan 2027** | **Mihono Bourbon (Wit)** + Sakura Laurel (Stam) | Support | **SKIP** *(Front-mains only)* | `Solid Prep` / `Groundwork` king, **0% RB** & lacks SP Bonus; skip unless hardcore Front main with spare sparks. |
| **Jan 2027** | Yamanin Zephyr + K.S. Miracle (Guts) | Support | **SKIP** | Niche Pace Guts (`Head-On`); free `Haru` + `Kris Guts` cover F2P Guts needs. |
| **Feb 2027** | **Jungle Pocket (Spd)** + Maruzensky (SR Wit) | Support | **SKIP** *(Hard Late/End mains: consider)* | Huge backliner Spd (`10% RB`, `+3 Spd` bonded), **but arrives right before `Pasa Spd`!** Skip if <`60k` carats. |
| **Feb 2027** | Camping Taiki Shuttle / TM Opera O (Wit) | Uma / Sup | **SKIP** | Luxury options before Mile CM25. |
| **Feb–Mar 2027*** | **Gold City (Guts) + Mejiro Palmer (Spd)** | Support | **BORROW (or 1 spark if Mile-obsessed)** | `High Voltage` (#1–5 Mile accel) dominates CM25 & CM26, **but `0LB` borrows fine** and `Pasa Spd` is ~1 month away! |
| **Mar 2027** | **Sirius Symboli** / Summer Tachyon / Cafe Wit | Uma / Sup | **SKIP (Borrow parents!)** | `Sirius` is a great 2400m parent borrow; save every carat! |
| **Apr 2027** | Copano Rickey / Hokko Tarumae *(CM26 Dirt)* | Uma | **SKIP** *(unless Dirt oshi)* | Great Dirt Aces, **but `El Condor Pasa` / `Oguri` (`1★ Dirt`) + `Tarumae` borrow** handle CM26 Group B/A! |
| **Apr 2027** | Maruzensky (Spd) + Mejiro Ramonu (Wit) Rerun | Support | **SKIP unless finishing 3LB Ramonu** | Only touch if you're 1 copy off MLB Ramonu and skipped Dec; still prefer crystals over rolling right before L'Arc. |
| **Apr 2027** | **PROJECT L'ARC: `El Condor Pasa (Speed)` + `Satake Mei (Friend)`** | **Support** | **ALL-IN (300–400 pulls / 45k–60k+ carats!)** | **#1 F2P Banner of 2027!** `Pasa Spd` (`+2 Spd / +1×4 / +2 SP` bonded, `HL3`, `TE10%`, `5% RB`) replaces Kitasan & lasts ~1 year; `Satake Mei` is Project L'Arc's scenario Friend tax card! |

*\*Note: [`src/data/mod.rs`](file:///home/antigravity/uma-gm-coach-rs/src/data/mod.rs#L563) tags `Gold City [Feb]`; GameTora's Dec 22, 2026 pace estimate (`1.35×` JP) projects early **Mar 2027**. Plan to have `45,000–60,000+` carats banked by **late March 2027** regardless of exact release week.*

**Projected F2P Bank (Dec 29 → Apr 2027, ~3.5 months):**
- Saving straight through Jan–Mar ≈ **`52,000 – 70,000` carats** (≈ `350–460` pulls!) + L'Arc launch free pulls → **guarantees `2 sparks` on `El Condor Pasa Speed + Satake Mei`!**

---

## 5. Quick-Start Checklists & Common F2P Account Traps

### 5.1 Actionable Checklists

#### Immediate / This Week Checklist (Late Dec 2026)
- [ ] Claim all 5 free copies of **`Symboli Kris S [Unyielding Resolve]`** (`2` Login until **Jan 4, 2027**; `3` Missions until **Jan 6, 2027**) and level to MLB.
- [ ] Clear **`Agnes Tachyon's Sparks for Science`** (before **Dec 29, 2026**, claim by **Jan 1, 2027**): grab all `3` Spark Research Reports, `900` carats, `1` Rainbow Crystal Shard, `1` Gold Crystal Shard.
- [ ] Dump `Friend Points` into **`Haru Urara` Guts SSR** until **MLB (50,000 FP)** *before* buying follow slots.
- [ ] Join an active Club (unlocked at Team Rank E3) and farm daily shoe donations (`200 CP/day`) toward **MLB `McQueen Stam`**, then **`2LB Rice Shower Stam`**.
- [ ] Build **one reusable `Grass Wonder` + one `Agnes Tachyon` Speed Debuffer** (`Marvelous Wit SR` + `Seiun Wit SR` + `Aoi Pal SR` + `Air Groove Guts SR` + `Rudolf Stam SR` + borrowed `Gold City Spd` + `564` parent) — lasts for *months* of Medium CMs!

#### Pre-CM Checklist (7–10 Days Before Race)
- [ ] Verify whether the event is **CM** (`1 Ace + 2 Debuffers` or `2 Aces + 1 Debuffer` viable) or **LoH** (**3 Aces, zero debuffers!**).
- [ ] Run **Graded League** (unless you *literally* lack >B-rank Veterans); queue all `4` daily entries (`3` free + `1× 30 carats`) outside the first 2 hours after reset.
- [ ] Slot **`Ramonu` in Slot #1** (descending Hint Level → Slot #5) and buy **5 Speed skills early** to activate `+20% TE`!
- [ ] Check **`prog` / `borrow` decision tree** (Section 1.1) before wasting daily borrows.
- [ ] Double-check **no `Divine Speed` / extra Golds** on `564` debuffers, and **DECLINE `Dominator` evolution**!

#### Weekly F2P Routine
- [ ] All daily missions (`30 carats/day`), `Team Trials` retention (Class 5–6 steady carats), `Daily Legend Races` (free `3★` Star Pieces for `Oguri`/`Ryan`/staples!).
- [ ] Use all **`5` daily guest borrows** (`2×` Ace runs + `3×` Parent runs when not in CM crunch).
- [ ] Story Events: use **`2× TP` Event Boost** (~20 boosted runs for 400k pts) to grab welfare SSRs, Rainbow Crystal Shards, and carats without burning out.
- [ ] Save **Rainbow Uncap Crystals** strictly for **`3LB → MLB`** meta card cliffs (`Ramonu`, `Kitasan`, or Apr 2027 `Pasa Spd`) — never spend them on `0LB → 1LB` filler!

---

### 5.2 Top 14 F2P Account Traps to Avoid

1. **Pulling on Uma banners without 2+ support decks finished:** Support Cards lift *every* Uma; meta Umas have short lifespans and lose `~20×` more carats than they return in CM wins.
2. **Snacking with <30,000 carats:** Exchange points (pity at `200`) **do not carry over** — spending 80 pulls on a random banner converts carats into Cleats and zero MLB cards.
3. **Slotting `0LB–2LB` stat SSRs over MLB SRs:** `0–2LB Kitasan` (`21.1% app`, `1.637–1.740×`) loses directly to MLB `Sweep Tosho` (`25.0%`, `1.830×`) and `Shinko Windy` (`23.1%`, `1.819×`, `10% RB`, `+1 Spd`); `0–2LB Creek` has **0 Init Bond**!
4. **Running `0LB–1LB` welfare SSRs:** `Haru Urara`, `Katsuragi Ace`, `Rice Shower Stam`, and `Symboli Kris S` **lock their Unique Effect at `2LB`** — useless below `2LB`.
5. **Spreading Club Points across 4 different Story SSRs:** Four `0LB–1LB` story cards are dead weight; **MLB one** (`McQueen Stam` first) to `6,000 CP`.
6. **Buying random Monies Shop items:** Save Monies strictly for **Alarm Clocks** and **card/potential upgrades** — Monies disappear fast at Lv45–50 (`149k–236k` per card!).
7. **Forgetting to upgrade `1★/2★` parent Umas to `3★`:** `Mejiro Ryan`, `El Condor Pasa`, `Agnes Tachyon`, and `Super Creek` **cannot drop Green Sparks** (cannot pass down their uniques) at `1★–2★`!
8. **Evolving `Dominator` on a Debuffer:** Turns `Dominator` into a self-Speed buff and **deletes the debuff**. Always decline!
9. **Buying `Divine Speed` / extra Golds on a `564` Debuffer:** Dilutes `564 Escapades`' 1-Gold RNG roll — and **drop `Keen Eye` on Long (CM24)** so `Dominator` procs 100%!
10. **Buying `Frenzied` debuffs:** Extending `Rushed` by `+5s` actually **accelerates** whales with surplus Stamina (especially `Christmas Oguri`).
11. **Bringing Debuffers to LoH (or mixing 1 Speed + 1 Stam debuffer in CM):** LoH scores *all 3 placements*; mixing Speed + Stam debuffs leaves whales surviving with 1 HP and wastes a slot.
12. **Entering Open League when you have S+/SS+/UG Aces:** `Graded Group B 1st (1,200)` beats `Open Group A 1st (1,000)` with zero wasted grade-capped training runs.
13. **Buying `Divine Speed` on `Christmas Oguri`:** Its `1.5%` heal at `≥50%` distance can prematurely trigger `Festive Miracle` and desync her accel!
14. **Combining `Team Sirius` Group card with locked members (or running strict 4-Uma "Loop Breeding"):** `Team Sirius` locks out 6 iconic characters (`Spec Week`, `Suzuka`, `McQueen`, `Rice`, `Brian`, `Ticket`); traditional 4-Uma loops burn ~500 runs without boosting `3★` odds.

---

## Sources & References

- **Local Repository (`uma-gm-coach-rs`):** [`src/data/mod.rs`](file:///home/antigravity/uma-gm-coach-rs/src/data/mod.rs) (48-card DB, `UMAS`, `TARGETS`, `STAMINA_MATRIX`, `UG_TRAPS`), [`src/data/card_stats.rs`](file:///home/antigravity/uma-gm-coach-rs/src/data/card_stats.rs) (`master.mdb` 0LB–MLB datamine), [`src/core/sim.rs`](file:///home/antigravity/uma-gm-coach-rs/src/core/sim.rs) (`effective_fb_mult`, `effective_te_pct`, appearance weights).
- **GameTora Databases & Timelines (accessed Dec 2026):**
  - [`King Halo (SR) Support Card`](https://gametora.com/umamusume/supports/20020-king-halo)
  - [`Aoi Kiryuin (SR) Support Card`](https://gametora.com/umamusume/supports/20021-aoi-kiryuin)
  - [`Haru Urara (SSR) Support Card`](https://gametora.com/umamusume/supports/30019-haru-urara)
  - [`Symboli Kris S (SSR) Support Card`](https://gametora.com/umamusume/supports/30136-symboli-kris-s)
  - [`Mejiro McQueen (SSR) Support Card`](https://gametora.com/umamusume/supports/30022-mejiro-mcqueen)
  - [`Rice Shower (SSR) Support Card`](https://gametora.com/umamusume/supports/30023-rice-shower)
  - [`Winning Ticket (SSR) Support Card`](https://gametora.com/umamusume/supports/30033-winning-ticket)
  - [`Gold City (SSR) Support Card`](https://gametora.com/umamusume/supports/30014-gold-city)
  - [`Foresight Timeline (Global 1.35× JP pace)`](https://gametora.com/umamusume/foresight-timeline)
  - [`Uma Musume Legacies`](https://gametora.com/umamusume/legacies) & [`Agnes Tachyon's Sparks for Science`](https://gametora.com/umamusume/events/sparks-for-science)
- **Wiki & Community Competitive References:**
  - [`umamusu.wiki/Game:Inspiration`](https://umamusu.wiki/Game:Inspiration) (Pink Spark `1/4/7/10★` formula, Blue/White/Green spark rules)
  - [`umamusu.wiki/Game:Champions_Meeting`](https://umamusu.wiki/Game:Champions_Meeting) & [`uma.guide — Champions Meeting Basics`](https://uma.guide/guides/beginners-cm)
  - [`IGN — All Umamusume Trainees`](https://www.ign.com/wikis/umamusume-pretty-derby/All_Umamusume_Trainees) (base rarity, growths, aptitudes for the 14 Umas)
  - [`Umamusume Wiki — SSR Team Sirius`](https://umamusume.fandom.com/wiki/Team_Sirius/Passing_the_Dream_On), [`SSR Narita Brian [Two Pieces]`](https://umamusume.fandom.com/wiki/Narita_Brian/Support_Card/Two_Pieces), [`SSR Special Week [Take Hold of Our Dreams!]`](https://umamusume.fandom.com/wiki/Special_Week/Support_Card/Take_Hold_of_Our_Dreams!)
  - [`NamuWiki — League of Heroes`](https://en.namu.wiki/w/%EC%9A%B0%EB%A7%88%EB%AC%B4%EC%8A%A4%EB%A9%94%20%ED%94%84%EB%A6%AC%ED%8B%B0%20%EB%8D%94%EB%B9%84/%EC%9D%B4%EB%B2%A4%ED%8A%B8/%EB%A6%AC%EA%B7%B8%20%EC%98%A4%EB%B8%8C%20%ED%9E%88%EC%96%B4%EB%A1%9C%EC%8A%A4) (Platinum 4 `30,000 pts`, `+100` carats / `2,000 pts` curve)
  - Global community strategy threads (`r/UmamusumeGame` Dec 2026 Ramonu/Progenitors & Debuffer guides; `uma.pure-db.com/en-us/search`; `Animon Life` Global 2nd Anniversary summary for free pull/Kris S deadlines).
