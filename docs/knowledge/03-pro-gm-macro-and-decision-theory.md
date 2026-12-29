# Pro Grandmasters Macro, Decision Theory & `master.mdb` Sync Architecture

> **Scope:** *Umamusume: Pretty Derby* Global — **Grandmasters: Legacies Immortal** (Dec 2026 – Apr 2027).  
> **Codebase Anchor:** Built directly on [`sim.rs`](file:///home/antigravity/uma-gm-coach-rs/src/core/sim.rs), [`core/mod.rs`](file:///home/antigravity/uma-gm-coach-rs/src/core/mod.rs) ([`evaluate_turn`](file:///home/antigravity/uma-gm-coach-rs/src/core/mod.rs#L833-L1148), [`analyze_tree`](file:///home/antigravity/uma-gm-coach-rs/src/core/mod.rs#L129-L228), [`sort_slots_hint_pruning`](file:///home/antigravity/uma-gm-coach-rs/src/core/mod.rs#L306-L361)), [`data/mod.rs`](file:///home/antigravity/uma-gm-coach-rs/src/data/mod.rs), and [`card_stats.rs`](file:///home/antigravity/uma-gm-coach-rs/src/data/card_stats.rs).

---

## Codebase Baseline & Notation Alignment

Before optimizing macro decisions, note how `uma-gm-coach-rs` currently models Grandmasters and two minor conventions to keep straight:

| Subsystem | Already Modeled in Repo | Gap Addressed Here |
| --- | --- | --- |
| Training gain & caps | Exact multiplicative stack, `100` pure cap before fragment + Goddess TE, `>1200` halving ([`simulate_training_gain`](file:///home/antigravity/uma-gm-coach-rs/src/core/sim.rs#L195-L346)) | Blue Wisdom exact per-card Stats-item payout (incl. 2× item when hints are exhausted) |
| Deck evaluation | Exact `2^n` subset combinatorics over 5 teammates ([`eval_subset_marginal`](file:///home/antigravity/uma-gm-coach-rs/src/core/sim.rs#L519-L557), [`simulate_deck_gm`](file:///home/antigravity/uma-gm-coach-rs/src/core/sim.rs#L751-L927)) | `master.mdb` auto-sync for new banners + `card_events` sidecar |
| Insight Tree | Exact `#1`/`#5` lock, tiebreak disqualification, `+1/+2/+3` passive bonuses ([`analyze_tree`](file:///home/antigravity/uma-gm-coach-rs/src/core/mod.rs#L129-L228)) | Multi-turn probability of hitting Red by Late Dec & heterogeneous `+26` crystal value |
| Turn advisor | 1-turn EV + static tree/bond/energy heuristics ([`evaluate_turn`](file:///home/antigravity/uma-gm-coach-rs/src/core/mod.rs#L833-L1148)) | Bellman / Monte-Carlo lookahead continuation values (`V(s)`) |
| Hint pruning | Descending `hint_lv` sort + Group in Slot #5 ([`sort_slots_hint_pruning`](file:///home/antigravity/uma-gm-coach-rs/src/core/mod.rs#L306-L361)) | Sequential Slot `#1 → #6` mechanics & fixed-borrow constraints |

> [!WARNING]
> **Goddess Level Shorthand (`Y/R/B` vs `R/B/Y`):** In-game and in Global/JP pro guides (e.g., *r/UmamusumeGame* threads), a spread written `3/5/3` means **Yellow (Byerley) / Red (Darley) / Blue (Godolphin)** left-to-right as shown on the UI. Inside [`grade_run_checkpoint`](file:///home/antigravity/uma-gm-coach-rs/src/core/mod.rs#L1263), the repo prints `{lvl_red}/{lvl_blue}/{lvl_yellow}` (`R/B/Y`). Always label colors explicitly (e.g., `Y3 / R5 / B3`) when comparing telemetry against community guides.

---

## 1. Multi-Turn Lookahead Decision Theory vs. 1-Turn Myopic EV

Grandmasters is a **finite-horizon stochastic Markov Decision Process (MDP)** of ~78 playable turns (Junior Turns 1–2 with no shards, Junior T3 – Senior Late Dec, plus 5 Finale Extra Turns and Finale Turn 0). Unlike *Grand Live* (where clicking the biggest rainbow + key songs dominates) or *Trackblazer* (shop-item routing), GM couples every click to **five persistent state variables** whose returns materialize 3–45 turns later.

### 1.1 Formal Bellman Objective

Let the turn state be:

```text
s = (t, stats[5], sp, energy, max_en, mood, neg_status,
     bond[6], fac_lvl[5], fac_pts[5], queue[0..8],
     goddess_lvl[3], pure_passion, outings_done,
     godolphin_cleanse, ramonu_spd_skills, fans, practice_mod)
```

For an action `a` (one of 5 trainings, Rest, Outing, Optional Race, Infirmary, or optional pre-action `AbsorbWisdom`), the true optimal policy satisfies the **Bellman optimality equation**:

$$Q^*(s, a) = \mathbb{E}_{s' \sim P(\cdot \mid s, a)}\!\Big[\, r(s, a, s') + \gamma \, V^*(s') \,\Big], \qquad V^*(s) = \max_{a \in \mathcal{A}(s)} Q^*(s, a)$$

With terminal reward $V_T(s_T)$ scoring effective post-`1200` stats ($\lfloor 1200 + (\text{raw}-1200)/2 \rfloor$), Race-weighted SP, *Firm Course Menace* / *In Body and Mind* / Wisdom Gold hints, and (if parenting) `1100+` per-stat Blue Spark thresholds. Discount factor $\gamma = 1.0$ (finite career horizon; no real-time decay).

By contrast, [`evaluate_turn`](file:///home/antigravity/uma-gm-coach-rs/src/core/mod.rs#L833-L1148) computes a **1-turn myopic approximation**:

$$\widehat{Q}_{\text{myopic}}(s, a) = (1 - p_{\text{fail}})\,\big(r_{\text{stat+sp}} + \tilde{b}_{\text{static}}\big) - p_{\text{fail}}\,C_{\text{fail}}(p_{\text{fail}})$$

where $\tilde{b}_{\text{static}}$ uses fixed constants (`bond_ev = 6.5` in Jr / `2.0` after, `cost_pen = 0.52·ΔE` if `E<40` else `0.12·ΔE`, `sim_tree` bonuses `+24/+32/+16`, `prog_ev = 28/22/12`). That breaks down precisely where multi-turn coupling is strongest.

### 1.2 Marginal Value ($\Delta V$) of Each State Variable Across Career Phases

| State Variable | 1-Turn Myopic Blind Spot in [`evaluate_turn`](file:///home/antigravity/uma-gm-coach-rs/src/core/mod.rs#L833-L1148) | True Bellman Shadow Price $\partial V / \partial x$ by Phase |
| --- | --- | --- |
| **Energy (`E`)** | Linear kink at `E < 40` (`0.12 → 0.52`/En). Ignores pre-Summer, pre-Red burst, and `E > 100` truncation! | **Convex U-curve across phases:**<br>• **Jr (T1–T24):** ~`1.4–2.0` stat-eq/En; low facility levels cap opportunity cost. Burn down to `E=40–50` before resting.<br>• **Classic Pre-Summer (May–Jun):** Very high (~`2.8+`/En) if `E < 60` entering Summer Lv5 (saving a Summer Rest is worth ~`60–80` stats).<br>• **Pre-Red Wisdom (Late Dec / full Red queue):** **Near `0.0`/En** above `E=50`! Red grants `+50` En, so entering a Red burst at `80` En *wastes 30 En*.<br>• **Post-`E=100`:** `0.0` (hard-truncated at `max_en`, max `120`). |
| **Bond (`B_c`)** | Flat `6.5` (Jr) / `2.0` (post-Jr) per card regardless of whether bond is `20`, `75`, or `100`! | **Step-function, NOT linear:**<br>• **Stat cards (`target = 80` orange gauge):** Highest at `B_c ∈ [60, 79]` (one click flips a card from `1×` to `FB × 2×` shards for all remaining turns). Worth **`~15–22` pts/bond** in Jr, `~6–10` in Classic, **`0`** once `B_c ≥ 80`!<br>• **Progenitors (`target = 60` unlock):** Outing unlock roll per turn is **`~4%` (<40), `~7%` (40–59), `~23%` (≥60)** (`uma.guide`). Missing the Jr unlock forfeits *The Goddesses' Day Off* (`+19` En, `+36` SP, *Triple 7s* +1, *High Speed* +3 at Lv50) and delays *Pure Passion*. Worth **`~30–40+` pts/click** until unlocked, then jumps only to keep *Pure Passion* active / max `100` bond (`+12/+12` vs `+8` ending). |
| **Facility Level (`L_f`)** | Not credited at all (`evaluate_turn` gives `0` value for leveling progress toward next tier)! | **Exact 12-point threshold** (`uma.guide`): `+2` pts/training (`0` in Summer Camp), `+1` pt per matching stat fragment (any source; SP shards give `0`), `+1` extra pt every **5th** fragment of that stat, `+8` win / `+4` loss on all facilities per special race.<br>• Leveling Speed from Lv2→3 in Jr unlocks `~15–20` remaining Speed clicks × `~1–2` raw base gain × `~1.8–2.5×` rainbow/TE/mood multipliers = **`~35–60` total stat-eq** (worth `~2–4` EV per training click in Jr/Classic).<br>• In **Senior Fall / Finale**, remaining clicks `< 8`, so marginal `λ_L → 0`. |
| **8-Slot Fragment Queue** | Static `+24/+32/+16` regardless of calendar turns left to Late Dec or passive crystal `+3` bonus. | **Option value + deadline constraint:**<br>• Early/mid queue (`len = 0..4`): High option value (`#1`/`#5` flexibility); forcing a color costs future turns only when passing a huge rainbow.<br>• At `len = 6..7` with `≥1` non-Summer turn before Late Dec: a `2×` shard turn loses `1` shard at `len=7`, and holding an `8/8` queue wastes `1–3` shards/turn *minus* the passive bonus earned while held (**`+20` to `+26` raw** distributed across stats/SP!). |
| **Goddess Levels (`Y/R/B`)** | Flat target color rule (`lvl_red < 3 && lvl_blue >= 2`, etc.). Ignores threshold cliffs! | **Sharp piecewise step-function** (detailed in §1.3). |

### 1.3 Goddess Insight Level Value Cliffs (Bellman Step Function)

Permanent bonuses from absorbing Divine Wisdom (cumulative across all 3 Goddesses, `TE_BY_LVL = [0, 5, 8, 11, 13, 15]` in [`data/mod.rs`](file:///home/antigravity/uma-gm-coach-rs/src/data/mod.rs#L331)):

| Goddess | Permanent Effect | Lv1 | Lv2 | Lv3 | Lv4 | Lv5 | Notes |
| --- | --- | --- | --- | --- | --- | --- | --- |
| **Darley (Red)** | Energy Cost Reduction (non-Wit, rounded **up**) | `10%` | `15%` | `18%` | `20%` | `23%` | On Lv5 `-25` En: `-25→-23/-22/-21/-20/-20` (note Lv4 = Lv5 on Speed!) |
| **Darley (Red)** | Training Effectiveness | `+5%` | `+8%` | `+11%` | `+13%` | `+15%` | Stacks additively with other Goddesses (`max +45%` total) |
| **Godolphin (Blue)** | Hint Frequency | `+20%` | `+25%` | `+30%` | `+33%` | `+35%` | Multiplies card hint rolls |
| **Godolphin (Blue)** | Post-Training Event Freq. (Friend/Group) | `+20` | `+25` | `+30` | `+33` | `+35` | Lifts *A Change of Pace* from `~40%` → `~50%` at Lv2–4 (`uma.guide`) |
| **Godolphin (Blue)** | Training Effectiveness | `+5%` | `+8%` | `+11%` | `+13%` | `+15%` | Same curve; **Lv0→Lv1 (`+5%`) gives biggest marginal TE jump!** |
| **Byerley (Yellow)** | Support Event Param Gain (incl. Energy!) | `+10%` | `+15%` | `+20%` | `+23%` | `+25%` | Excludes Prog. Outings, NY, Finale, *Change of Pace* (`uma.guide`) |
| **Byerley (Yellow)** | Support Chain Event Freq. | `+20` | `+40` | `+60` | `+80` | `+90` | Community testing: *no measurable effect* on chain rate (`uma.guide`) |
| **Byerley (Yellow)** | Training Effectiveness | `+5%` | `+8%` | `+11%` | `+13%` | `+15%` | Biggest marginal TE jump is Lv0→Lv1 (`+5%`), then `+3/+3/+2/+2%` |

**Why the first level of every Goddess dominates:**
- Going `0/0/0 → 1/1/1` adds **`+15%` permanent TE** (equal to **one MLB Kitasan's TE permanently on every click for the rest of the run**), unlocks all 3 **GR (Lv1)** bonuses, `10%` energy discount, `+20%` hint rate, and `+10%` event energy/stats.
- Going `1/1/1 → 2/2/2` adds only `+9%` TE (`+3%` each) but secures **WBC (Lv2)** bonuses.
- Going `2/2/2 → 3/3/3` adds `+9%` TE, secures **SWBC (Lv3)** bonuses, and unlocks **Firm Course Menace** (`+60 Spd / +60 Pow` on Firm — massive CM value!).
- Pushing **Sum ≥ 12** (`Y4/R4/B4`, `Y3/R5/B4`, `Y2/R5/B5`, etc.) upgrades the Gold skill hint at *Those Who Ran Before* from **Lv1 → Lv3** (`+30%` discount; saves ~`60` SP). Pushing **chosen Goddess Lv4 → Lv5** adds the white sub-skill hint (`+1` Lv) on top of the Gold.

> [!TIP]
> **Target Burst Tempo:** Pro JP/Global consensus aims for **~11–12 bursts** without Progenitors or **12–14 bursts** with Progenitors (theoretical max `15`, GameTora). Note that *extra bursts on a Goddess already at Lv5 give ZERO permanent TE/bonus* — only her 1-turn active effect! Therefore, in Senior year, **stop forcing levels past `Y3 / R4–5 / B3` (Sum 12)** and shift to stat/SP maximization (as top *r/UmamusumeGame* players emphasize: imperfect `2/4/5` or `3/4/4` runs routinely hit UF–UE when stat balance is respected).

### 1.4 Concrete Lookahead Upgrade Blueprint for `uma-gm-coach-rs`

To move [`evaluate_turn`](file:///home/antigravity/uma-gm-coach-rs/src/core/mod.rs#L833-L1148) from 1-turn myopic EV to multi-turn lookahead within `<5 ms` per frame in Rust:

1. **Dynamic Shadow-Price Layer (immediate, zero RNG):** Replace hardcoded `bond_ev`, `cost_pen`, and `sim_tree` weights with phase-aware functions:
   - `energy_shadow_price(energy, turns_to_summer, turns_to_dec, red_queued)` — drops to `0.0` when Red is queued at `8/8` and `E ≥ 50`.
   - `bond_step_value(card_bond, target_bond, remaining_turns)` — peak at `target - 1..20`, `0` above target (except `prog` ending check).
   - `fac_lvl_value(fac_pts, fac_lvl, remaining_fac_clicks)` — rewards hitting `12`-pt level-up thresholds early.
2. **Truncated Monte-Carlo Rollout (`H = 6` turns, `N = 128` seeds):** For each candidate action `a`, simulate 6 future turns using exact deck appearance probabilities ([`appearance_probs`](file:///home/antigravity/uma-gm-coach-rs/src/core/sim.rs#L41-L55)), fixed objective race calendar, `2×` shard rolls, and a fast rollout policy (take biggest rainbow or `1`-shard lock fix if deadline ≤ 4 turns), then evaluate the terminal state $s_{t+6}$ with a calibrated linear value function `V_term(s)` encoding the exact step-functions from §1.2–1.3. Compute `EV(a)` and **`p_hit_red_late_dec(a)`** directly!

---

## 2. Advanced 8-Slot Insight Tree Manipulation

### 2.1 Exact Combination Rules & Heterogeneous Crystal Math

The Insight Tree is a fixed 3-tier binary reduction filled left-to-right (Slots `1..8`):

```text
Tier 3 (Wisdom):                 [W]                <- Winner: ONLY color(1) or color(5)
                              /       \                Most fragments among {c1, c5}; tie = 50/50
Tier 2 (Merged):         [M1]           [M2]        <- color = left child; type = 80% left / 20% right
                        /    \         /    \
Tier 1 (Crystal):     [C1]  [C2]     [C3]  [C4]     <- color = left child; type = 80% left / 20% right
                      /  \  /  \     /  \  /  \
Tier 0 (Shards):     [1][2][3][4]   [5][6][7][8]    <- +1 passive each; pair = +2 (same) / +3 (diff)
```

Verify against [`analyze_tree`](file:///home/antigravity/uma-gm-coach-rs/src/core/mod.rs#L129-L228) and `uma.guide`:
- **Passive bonus stacks across ALL tiers** (`Tier 0 + Tier 1 + Tier 2`):
  - Monochrome (`R-R-R-R-R-R-R-R`): `8×1 + 4×2 + 2×2` = **`+20` total passive bonus**.
  - Alternating 2-color (`R-B-R-B-R-B-R-B`): `8×1 + 4×3 + 2×2` = **`+24` total passive bonus**.
  - **Optimal 3-color locked Red (`R-B-Y-R-R-B-Y-B`):**
    - `C1=(R,B)→R(+3)`, `C2=(Y,R)→Y(+3)` → `M1=(R,Y)→R(+3)`
    - `C3=(R,B)→R(+3)`, `C4=(Y,B)→Y(+3)` → `M2=(R,Y)→R(+3)`
    - Total = `8×1 + 4×3 + 2×3` = **`+26` total passive bonus** (**+30% more raw passive value than monochrome**) while **100% guaranteeing Red Wisdom!**
- **SP Fragment quirk:** SP fragments add `+1` SP (or `+2/+3` as crystals) at **every** facility, including Wit, **but grant `0` Facility Level points** (`uma.guide`).
- **Over-cap waste:** Holding `7/8` disables `2×` drops (you only gain `1`); holding `8/8` discards all fragments until you press Absorb (you *can* still benefit from the held `+20..+26` passive bonuses during that turn).

### 2.2 Slot `#1` / `#5` Lock & Salvage Math

The 3rd color (`d ∉ {c1, c5}`) is **completely disqualified** from winning Wisdom, even if it holds 6 of 8 slots. Complete state table:

| State (`len`, `c1`, `c5`) | Status in [`analyze_tree`](file:///home/antigravity/uma-gm-coach-rs/src/core/mod.rs#L176-L212) | Exact Strategic Rule |
| --- | --- | --- |
| `len = 0` (`#1` OPEN) | `Open` | **Highest leverage single shard in the tree.** Setting `c1 = target` gives you **2 ways to win** (lock `#5 = target` OR win tiebreak) and immediately disqualifies 1 unwanted color. |
| `len = 1..3` | `Open` | Color barely matters! Click the **highest-stat rainbow** (preferably `2×`) to rush toward `len = 4`. Exception: avoid filling straight to `len = 5` via a `2×` drop at `len = 3` if the shard color is NOT your target (`len = 3 → 2× bad` skips `#5` and locks you out!). |
| `len = 4` (`#5` OPEN) | `Open` | **Second highest leverage shard.**<br>• If `c1 == target`: put `target` in `#5` to **LOCK 100%**. Once locked, Slots `#6–#8` are free filler — aim for *mixed colors* to hit `+26`!<br>• If `c1 != target`: put `target` in `#5` to **SALVAGE** (disqualifies the 3rd color!). You then enter a 2-way race with `3` slots left (`#6–#8`). |
| `len = 5..7`, `c1 == c5` | `Locked` | **100% guaranteed.** Never pass a huge rainbow for shard color; prefer `2×` or mismatched colors for `+3` crystals. |
| `len = 5..7`, `c1 != c5` | `Race` / `Clinched` | Count `n_a` vs `n_b` with `rem = 8 - len` slots left. Third color `d` is dead weight (actually *harmless* if you're ahead; bad only if it uses a slot you needed to pass `n_opp`). Clinch threshold: `n_target > n_opp + rem`. |
| `len = 8`, `n_a == n_b` | `Tie` | **50/50 coin flip** between `c1` and `c5` only. Avoid unless forced! |

**Salvage Probability Benchmark (`len = 4`, `c1 = B`, `c5 = R` after salvage, assuming ~25–40% natural Red offer rate per turn across options):**
- Best case (`B-Y-Y-Y-R`, `n_B=1, n_R=1, rem=3`): Just **1 more Red** (`2 vs 1`) wins unless Blue gets 2; `R` hits on 1–2 good turns (>80% salvage with Progenitors/optional races).
- Worst case (`B-B-B-B-R`, `n_B=4, n_R=1, rem=3`): **Mathematically DEAD** for Red! Even `R-R-R` gives `4 vs 4` (50/50 coin flip at best). **Do NOT waste turns chasing Red here** — take pure stats, burst Blue immediately, and restart a fresh tree targeting Red in Slot `#1`!

### 2.3 `2×` Alignment, Progenitors `3`-Shard Turns & Wit Trap

- **Normal non-rainbow training:** **Never** offers `2×` shards (`uma.guide`).
- **Non-Wit rainbow training:** Always `2×` identical shards.
- **Wit rainbow training:** Only **`50%` chance** of `2×` identical shards (otherwise `1` shard). Factor this in when racing a Late Dec deadline!
- **Rest / Recreation / Optional Race:** Randomly rolls `2×` (shown with `×2` icon on the action button). Taking a dead-turn `×2` Rest or `×2` Optional Race frequently beats a weak `1`-shard training by accelerating your entire Goddess burst schedule by 1 full turn (~`15–20` hidden TE/leveling EV).
- **Progenitors `3`-shard turn:** When *Pure Passion* is active (or Blue Wisdom guarantees the post-training event), clicking a facility with Progenitors + a rainbow (or Progenitors herself in *Pure Passion*) awards **`2` shards from training + `1` selectable-color shard from *A Change of Pace with the Goddesses*** = **`3` shards in 1 turn** (capped at `8/8`, so only click at `len ≤ 5` for full value!).

### 2.4 Objective Race Guard (Preventing Forced-`2×` Sabotage)

Every **Objective Race** forces a post-race event granting **`2×` identical random-color shards** (cannot be skipped or rerolled). Check [`evaluate_turn`](file:///home/antigravity/uma-gm-coach-rs/src/core/mod.rs#L961-L964):

| Current `len` with Objective Race Next Turn | Danger | Exact Play |
| --- | --- | --- |
| **`len = 0`** (`#1` open) | Objective Race will dump `2` identical non-Red shards into `#1` and `#2` (worst possible `2`-card start against Red!). | **Take a `1`-shard turn of your target color FIRST** (`len 0 → 1`) to lock `#1` before racing! |
| **`len = 3`** (`#4`–`#5` boundary) | Objective Race writes **`#4` AND `#5`**, letting RNG dictate your Slot `#5`! | Either take a **`2×` turn first** (`len 3 → 5` if target color hits `#5`), OR absorb/delay wisely — do NOT sit blindly at `3/8` if you need Red in `#5`. |
| **`len = 4`** (`#5` open) | Objective Race puts RNG color into `#5` and `#6`, **breaking a `#1 = Red` lock** `~67%` of the time! | **Always take a `1`-shard turn first** (`len 4 → 5`, ideally Red to lock `#5`!), so the forced Objective `2×` lands harmlessly in `#6–#7`! |
| **`len = 7`** | Objective Race **wastes 1 of its 2 forced shards** (capped at `8/8`). | Acceptable *only* if the tree is already locked/won for Red; otherwise complete on Turn `t` and start a fresh tree? (You can't absorb & gather same turn, so usually finish `7 → 8` right before Late Dec!) |

**Worked Example — Mejiro Ardan / Satono Diamond Senior October Trap** (back-to-back Objective G1s, e.g. Mainichi Okan → Tenno Sho Autumn):
1. **Late Aug (end of Summer):** Finish an `8/8` tree.
2. **Early Sep:** **Absorb** immediately so your tree resets cleanly to `0/8` (leaving **Late Sep** as your single controllable turn before October's 2 forced races).
3. **Late Sep (`len = 0`):** Click a **Red `1`-shard** (setting `#1 = R`). Now `2` back-to-back Objective G1s dump `4` forced shards into `#2..#5`:
   - **Best case (`1` or both races roll Red):** E.g., `R-B-B-R-R` (`#1=#5=R`, **100% locked!**) or `R-R-R-B-B` (`#1=R` count 3, `#5=B` count 2; `3` slots left — `+2 Red` guarantees `5R vs 2B`, `+1 Red` wins unless both remaining roll `B`).
   - **Split non-Red (`R-B-B-Y-Y`):** `#1=R (1)`, `#5=Y (2)`, and `B` is **disqualified**! With 3 open slots (`Early Nov, Late Nov, Early Dec`), grabbing `+2 Red` wins **as long as the 3rd slot isn't `Y`** (e.g., `3R vs 2Y` w/ `B` filler; `+2R +1Y` ties `3–3` for a 50/50 coin flip), and **`+3 Red`** guarantees `4R vs 2Y` — very salvageable with Progenitors!
   - **Worst case (`R-B-B-B-B`):** `#1=R (1)`, `#5=B (4)` — **mathematically lost** (even `R-R-R` ties `4–4` for a `50/50` coin flip). Pivot immediately to banking big stats and aim to salvage via a `50/50` only if Late Dec is low-cost.

### 2.5 Forcing Red on Late Dec GR / WBC / SWBC

**Exact reward formula** (`uma.guide` & [`race_reward`](file:///home/antigravity/uma-gm-coach-rs/src/core/mod.rs#L27-L34)):

$$\text{Reward} = \Big\lfloor \big\lfloor \text{Base} \times (1 + \text{RB}) \big\rfloor \times 1.35 \Big\rfloor$$

Each component (All Stats, Base SP, Darley SP bonus, Byerley random stat) is rounded down **separately**. Example at **25% RB** on SWBC base `70` SP: $\lfloor \lfloor 70 \times 1.25 \rfloor \times 1.35 \rfloor = \lfloor 87 \times 1.35 \rfloor = \mathbf{117\text{ SP}}$ (plus Darley Lv3 `+45` SP → `⌊⌊45×1.25⌋×1.35⌋ = 75` SP).

- **Late Dec Double-Dip Rule:** The Special Race (GR / WBC / SWBC) resolves **at the end of the Late December turn itself**. Therefore, **absorb Red Wisdom ON Late December** and **race an optional G1 (e.g., Arima Kinen / Hopeful Stakes) on that exact same turn**. Red's `+35%` multiplies **both** the G1 *and* the Special Race simultaneously (plus refills `+50` En and forces **Great** mood!).
- **Early Dec Trap:** Absorbing Red on *Early* December expires **before** the Special Race runs — you lose `+35%` on the entire GR/WBC/SWBC payout! If you finish Red in Early Dec, **HOLD it 1 turn** (even if it costs 1 shard).
- **September Red-Setup Pivot:** Start targeting Red in Slot `#1` by **Early–Mid September** (Classic/Senior) so you average `5–6` turns to collect `8` shards (`1–2` buffer turns to absorb/hold safely before Late Dec).

### 2.6 Blue vs. Yellow Wisdom Sequencing & Pop Early vs. Hold 1 Turn

| Dimension | Godolphin Barb (**Blue Wisdom**) | Byerley Turk (**Yellow Wisdom**) |
| --- | --- | --- |
| **1-Turn Effect** | Every non-Group card on the facility gives: **1 Hint + Stats item (2× if NO unmaxed skills left!) + `20` SP + `5` Bond**, *plus* **your Fragment bonus is paid a 2nd time** for every stat in those items (`uma.guide`). Group card gives nothing. | Every Stat & Group card on the facility triggers **Friendship Training** regardless of Bond gauge or facility type (`is_rainbow = true`). |
| **100-Cap Interaction** | **Bypasses the 100-cap!** Extra fragment payouts ride inside hint/Stats-item events (outside the base `pure_capped = min(val, 100)` clamp in [`sim.rs`](file:///home/antigravity/uma-gm-coach-rs/src/core/sim.rs#L279)). | **Slams into the 100-cap!** Example: 4-card Yellow Lv4 Speed (`Kita+Tachyon+Ramonu+FineMo`, 0% growth) generates `129` raw → **loses 29 to cap**; 5-card Lv5 generates `215` raw → **loses 115!** |
| **Best Turn Shape** | **3–4+ non-Group cards** on *any* facility (even Wit, for `0` En cost!), ideally with **high passive fragment bonuses (`+12..+20`)** and **Ramonu (HL4)** on the facility. | **2–3 cards** (avoid 5-card overcap stacks unless on **Wit** for energy/SP or secondary stats `<100`), especially **unbonded cards** (for huge bond-less rainbows) or **Summer Camp Lv5**. |
| **Optimal Timing** | **Jr Pre-Debut** (bonds!) + **Jan–Mar Classic & Senior** (bond catch-up + hint flooding + SP). | **Jr Sep**, **Classic/Senior Apr–Sep** (Summer Camp Lv5), **or whenever Blue is ≥Lv3 and Yellow <Lv3**. |
| **Hold Over Race?** | **YES** (except Late Dec forced emergencies) — Blue & Yellow give **zero** benefit on Race turns! | **YES** — never pop Yellow to click a Race, Rest, or Outing! |

**When to Pop Wisdom Immediately vs. Hold 1–2 Turns** (synthesizing `uma.guide` + pro *r/UmamusumeGame* play):
- **POP immediately when:**
  1. It is **Jr or Classic year** and you're still racing toward `Y3/R3/B3` (Sum 12) — *tempo loss of holding costs TE on all future turns*.
  2. You have **no stacked passive shards** on the stat you want to train (holding gains almost nothing).
  3. **Late Dec** with Red ready, or **2–3 turns before Summer Camp** with Yellow/Red ready.
  4. A **monster Blue/Yellow board** appears right now (e.g., 4 cards together for Blue, or 3+ cards on a needed stat for Yellow).
- **HOLD 1–2 turns (rarely longer) when:**
  1. Your current tree holds **`5+` passive fragments on a stat you are clicking right now** (hitting `100+` rainbow clicks back-to-back lets you milk `+10..+20` bonus per click — *don't break a hot streak*).
  2. You are **already at `80–100` Energy** with Red ready (wait until `E ≤ 50` or a Race turn so you don't discard `+50` En).
  3. Every facility on the board is weak (≤1 card) with Blue/Yellow ready — take a `Rest` or `Outing` or `Optional G1` first, then pop next turn!
  4. Early December with Red ready (**mandatory hold** until Late Dec!).

### 2.7 Finale Extra Turns 1–5 vs. Turn 0 Trap

After Senior Late Dec (SWBC), you receive **5 Extra Training Turns** (`fin_15`) followed by **Finale Turn 0** (`fin_t0`: the Grandmasters Race vs. the 3 Goddesses + Happy Meek, Bitter Glasse, Little Cocon).

- **THE TRAP:** Absorbing Red Wisdom on **Extra Turns 1–5** gives Lv6 training + `+50` En + Great Mood, **but the `+35%` Race buff expires before Turn 0!** Only absorb Red on Turns 1–5 if you have a **career-defining 100+ rainbow + low energy** AND know you cannot save it — otherwise **HOLD Red for Turn 0**.
- **Turn 0 Exact Red Math:** Base GM Finale win = **All Stats `+20`, SP `+80`**. Unlike GR/WBC/SWBC, **the Goddesses grant NO Lv-gated bonus on GM Finale**, and **Red adds `+35%` strictly on top of your Race-Bonus-adjusted reward**:
  - At `0%` RB: `⌊20×1.35⌋ = 27` (**`+7` All Stats**), `⌊80×1.35⌋ = 108` (**`+28` SP**).
  - At `35%` RB: `⌊⌊20×1.35⌋×1.35⌋ = 36` (**`+9` All Stats** vs `27`), `⌊⌊80×1.35⌋×1.35⌋ = 145` (**`+37` SP** vs `108`).
  - At `50%` RB: `⌊30×1.35⌋ = 40` (**`+10` All Stats**), `⌊120×1.35⌋ = 162` (**`+42` SP**).
- **Important Turn 0 Caveat:** Stats gained on Turn 0 still suffer `>1200` halving! If 3+ stats are already near cap, **popping Red on a Turn 1–5 training for two deficit stats (`+30–40` raw) can actually beat Turn 0's `+7–10` All Stats!** (Compare deficit value directly.)

***Those Who Ran Before* (1 turn before GM Finale):**

| Chosen Goddess | Insight Lv ≤ 3 | Insight Lv 4 | Insight Lv 5 | Skill Eval |
| --- | --- | --- | --- | --- |
| **Darley (Red)** | *Sun's Blessing* Lv1 | *Wisdom of the Sun* (Lv1, or **Lv3 if Sum ≥ 12**) + All `+10`, SP `+40` | **Both** Gold + White hints + All `+10`, SP `+40` | **#1 General Pick** (`+0.35 m/s × 1.8s` on duel; skip on Runaway). |
| **Byerley (Yellow)** | *Earth's Blessing* Lv1 | *Wisdom of the Earth* (Lv1 / **Lv3**) + All `+10`, SP `+40` | **Both** Gold + White hints + All `+10`, SP `+40` | **#1 Safe / Backliner** (`+0.35 m/s × 2.4s` late-race; take if Red < 4). |
| **Godolphin (Blue)** | *Sea's Blessing* Lv1 | *Wisdom of the Sea* (Lv1 / **Lv3**) + All `+10`, SP `+40` | **Both** Gold + White hints + All `+10`, SP `+40` | **SKIP (TRAP)** — random 1st-half accel (`≠ Groundwork`!). |

---

## 3. Pro Energy & Gamble Discipline

### 3.1 Wit vs. Rest vs. Progenitors Outings — Exact Choice Table

Note **Rest outcome distribution**: Community samples report `~59.6%` **+50 En**, `~23.0%` **+70 En** (*Well-Rested*, can cure *Night Owl* / *Skin Outbreak*), and `~17.4%` **+30 En** (*Sleep Deprived*, risks **Night Owl**; Belphegor 1,000-sample JP dataset; smaller 100-sample Kamigame dataset shows `66% / 12% / 22%`). Expected energy per Rest is **`~51–53` En**, *minus* expected Infirmary cost from *Night Owl* (`~0.1–0.15` turns lost).

**Progenitors & Guides (*Chasing Eternal Glory*, `30137`) — Exact Outing Table** (from GameTora at **Lv50 MLB**: `event_rec = +30%`, `event_eff = +20%`; base values in parentheses where verified):

| Outing # / Event Name | Goddess | Energy | Mood | Stats & SP (MLB Lv50) | Hints / Special Effect | Pro Timing Rule |
| --- | --- | --- | --- | --- | --- | --- |
| **1. *A Journey with Greatness*** | Darley | **`+45`** (base 35) | `+1` | SP `+24` (base 20), Bond `+5` | *Straightaway Adept* `+1`, ***Uma Stan*** `+1` | **Default #1 early** once unlocked (big En + *Uma Stan*!). |
| **2. *The Cyclone's Strength*** | Byerley | **`+32`** (base 25), **Max En `+4`** | `+1` | Stam/Pow/Guts `+8`, Bond `+5` | *Deep Breaths* `+1`, *All I've Got* `+1` | **Take early** to compound Max En `100 → 104` all run! |
| **3. *Almost like Magic*** | Godolphin | **`+32`** (base 25) | `+1` | Spd `+12`, Wit `+12`, Bond `+5` | *Productive Plan* `+1`, *Countermeasure* `+1`, **HEALS ALL NEGATIVE STATUS** | **HOLD as emergency cleanse!** Only burn early if no other En options & desperate. |
| **4. *From Goddesses to Students*** | Trio (choice) | **`+45`** (base 35) | `+1` | Top: All `+9` \| Mid: Spd/Wit `+24` \| Bot: Stam/Pow/Guts `+15`, Bond `+5` | Flexible stat fill | Best on dead turns in Classic/Senior or pre-Summer. |
| **5. *From Students to You*** | Finale | **`+52`** (base 40) | `+1` | All `+9`, SP `+36`, Bond `+5` | ***Divine Speed* `+3`**, **grants *Pure Passion*** | **Ideal in Summer 2 or Finale Extra Turns** to trigger 2–3× *Pure Passion* shard runs + huge SP discount! |

> [!NOTE]
> **Progenitors Group Mechanics (`uma.guide`):**
> - *A Change of Pace with the Goddesses* fires after **`~40%`** of trainings with her (`~50%` at Godolphin Lv2–4), **`100%`** under Blue Wisdom, and almost always while *Pure Passion* is active.
> - **Crucial bonus:** When *Pure Passion* is **off**, *Change of Pace* also **cures *Night Owl* and *Slacker***!
> - *Pure Passion* lasts **at least 2 turns**, then ends ~50%/turn (almost never passes 5 turns). Any Progenitors **Outing resets the counter**. Absence rate drops from **`20% → 10%`** while active.
> - Complete all 5 outings for ending event *An Endless Story* (`All +12, SP +12` at Lv50) vs *To You Buds Yet to Bloom* (`All +8`).

**Quick Decision Matrix (`E` = current Energy):**

| Situation | #1 Choice | #2 Choice | Avoid |
| --- | --- | --- | --- |
| `neg_status` active + Godolphin unused | **Progenitors Outing #3 (*Almost like Magic*)** | *Change of Pace* (only if *Night Owl*/*Slacker* & *Pure Passion* off) → Summer Rest+Rec → **Infirmary** | Ignored *Slacker* / *Slow Metabolism* / *Migraine* |
| `E ≥ 50`, great board | Click best training (`0–8%` fail) | Wit if saving for Summer next turn | Rest (wastes `+70` roll via overcap) |
| `E = 35–55`, weak board, Summer next turn | **Progenitors Outing (#1/#2/#4)** or **Wit** (`0%` fail) | **Rest** (only if `×2` shard needed & `E ≤ 45`) | Gambling `25%` on mediocre 1-rainbow |
| `E = 32–49`, `×2` Rest offered, dead board | **`×2` Rest** (if no Godolphin needed / target shard matches) | Outing (if target shard or Mood < Great) | `1`-shard solo training |
| `E < 32`, weak/normal board | **Rest** (maxes `+70` EV!) or **Outing** | **Wit** (if `E ≥ 20` and `≤ 7%` fail + rainbow Wit) | Non-Wit training (`>60%` fail!) |
| **Summer Camp (`Jul–Aug`)**, `E < 45` | **Wit** (even solo if needed) or **Red Wisdom** | **`×2` Rest+Rec** (only if dead + debuff cleanse needed) | Regular Rest (wastes Summer Lv5 turn!) |

### 3.2 Godolphin Cleanse Priority Ladder

Always execute negative-status recovery in this strict order:
1. **Progenitors Outing #3 (*Almost like Magic*)**: Zero wasted turn — grants `+32` En, `+1` Mood, `+12/+12` Spd/Wit, **a shard** (often selectable timing!), and **100% cleanse** (vs. Infirmary's failure chance and `0` shards!).
2. **Progenitors *A Change of Pace* (*Pure Passion* OFF)**: Free cleanse of *Night Owl* / *Slacker* while gaining a chosen-color shard!
3. **Summer Camp Rest & Recreation**: Automatically clears non-character-tied negative statuses *if* you are forced to rest in Summer.
4. **Infirmary**: Last resort (`+20` En, **`0` fragments**, can fail to cure!). Delay 1 turn *only* if *Practice Poor* (`+2%` fail) or *Dry Skin* won't hurt a safe Wit/Race turn.
   - **Special Case — Narita Taishin (*Nikkei Sho*):** A scripted event *before* *Nikkei Sho* inflicts `-2` Mood / *Practice Poor*. Cleanse *Practice Poor* **prior to** running *Nikkei Sho* to unlock the `+25 All / +80 SP / Practice Perfect ◎` (`-4%` fail) payoff ([`data/mod.rs`](file:///home/antigravity/uma-gm-coach-rs/src/data/mod.rs#L843-L845))!

### 3.3 Exact Break-Even Fail% Intuition & Gamble Math

Let `S` = total EV of success (stats + SP + rainbow + shard/lock + bond + facility lvl), `B_safe` = EV of the best safe alternative (`fail ≤ 5%`, typically `Rest ≈ 44` when `E<50`, `Wit ≈ 55–68`, or `Outing ≈ 60–82`), and `C_fail(p)` = expected failure penalty.

$$\text{EV}(\text{gamble}) = (1 - p) S - p\, C_{\text{fail}}(p) \ge B_{\text{safe}} \quad \Longleftrightarrow \quad p \le p_{\text{BE}} = \frac{S - B_{\text{safe}}}{S + C_{\text{fail}}(p)}$$

**Two distinct failure events (non-Wit, Erzzy / Global Ref Doc):**
- **Regular — *Get Well Soon!*:** Top choice = `-5` stat, `-1` Mood. Bottom = `-10` stat, `-1` Mood (chance of *Practice Poor*, OR small chance of no loss + *Practice Perfect ○*).
- **Severe — *Don't Overdo It!*:** Possible only once displayed fail% crosses **`~20%`**. Drops `-10` primary + `-10` to 2 random stats (`-30` total), **`-3` Mood** (`+10` En on Top, or small *Practice Perfect* gamble on Bottom), and high *Practice Poor* risk.
- Inside [`core/mod.rs`](file:///home/antigravity/uma-gm-coach-rs/src/core/mod.rs#L1024-L1030), `uma-gm-coach-rs` models this as `C_fail = ((1 - sev) × 74 + sev × 155) × stage_mult`, where `sev = clamp((p - 0.15)/0.45, 0, 1)` and `stage_mult = 0.85 (Jr) / 1.00 (Cl) / 1.12 (Sr)`. Wit failure has no stat/mood loss (`C_fail = 32 × stage_mult`).

**Calibrated Failure Rates ([`estimate_fail_pct`](file:///home/antigravity/uma-gm-coach-rs/src/core/sim.rs#L106-L142), Lv5 Speed `-25` En vs. Red Lv3 `-21` En vs. Wit):**

| Pre-Energy | Speed Lv5 (Red Lv0, `-25`) | Speed Lv5 (Red Lv3, `-21`) | Wit (`0%` ≥ 32 En) |
| --- | --- | --- | --- |
| `60` | `0%` | `0%` | `0%` |
| `55` | `3%` | `0%` | `0%` |
| `50` | `8%` | `4%` | `0%` |
| `45` | `15%` | `9%` | `0%` |
| `40` | `24%` | `17%` | `0%` |
| `35` | `35%` | `26%` | `0%` |
| `30` | `48%` | `38%` | `1%` |
| `25` | `63%` | `51%` | `3%` |
| `20` | `79%` | `66%` | `7%` |
| `15` | `98%` | `83%` | `12%` |

*(Modifiers: `Practice Perfect ○` = `-2%`, `◎` = `-4%`, `Practice Poor` = `+2%`, `Shining Brightly` = `-5%` before card `fail_prot` scaling.)*

**Exact Break-Even Fail% Matrix (`exact_BE` solving the nonlinear `sev(p)` equation; matches [`evaluate_turn`](file:///home/antigravity/uma-gm-coach-rs/src/core/mod.rs#L1131-L1133)):**

| Success EV `S` (Typical Scenario) | Stage | vs. Weak Rest (`B=44`) | vs. Good Wit / Outing (`B=62`) |
| --- | --- | --- | --- |
| **`S = 80`** (1-rainbow `~45` stats + `15` SP + shard) | Jr / Cl / Sr | `23% / 21% / 20%` | `12% / 11% / 11%` |
| **`S = 110`** (2-rainbow `~70` stats OR 1-rainbow + lock `#5`) | Jr / Cl / Sr | `32% / 31% / 29%` | `25% / 23% / 22%` |
| **`S = 140`** (2-rainbow + Red/Blue/SP + `2×` shard) | Jr / Cl / Sr | `39% / 37% / 36%` | `33% / 31% / 30%` |
| **`S = 180`** (3-rainbow / Summer Lv5 / Yellow `100` + lock) | Jr / Cl / Sr | `46% / 44% / 42%` | `41% / 39% / 38%` |
| **`S = 220`** (God-roll Blue `4`-card + Ramonu + `+20` frags) | Jr / Cl / Sr | `51% / 49% / 47%` | `47% / 45% / 43%` |

> [!TIP]
> **In-Head Pro Rules of Thumb (CM High-Roll Discipline):**
> - **Ordinary 1-rainbow (`S ≈ 80`):** **Do NOT gamble past `10–15%`** when a safe Wit/Outing exists.
> - **2-rainbow OR `#5` Red Lock for Late Dec (`S ≈ 110–140`):** Positive-EV up to **`25–30%`** (even higher in Jr!).
> - **3-rainbow / `100`-stat Summer / 4-card Blue burst (`S ≈ 180+`):** Positive-EV up to **`35–42%`** — remember *CM winners are built by taking `+EV` gambles across runs, NOT by avoiding every `25%` click!*
> - **Always choose TOP option on *Don't Overdo It!*** (`+10` En; community consensus: fishing Bottom for *Practice Perfect* loses too often). On *Get Well Soon!*, Bottom trades `-5` extra stat for a *Practice Perfect ○* shot when high-rolling.

### 3.4 "Glue vs. Pivot to Parent Run" Decision Checklist

Unlike *Grand Live* (where missing early songs forced instant glues), GM runs are **far more salvageable**. Evaluate at each hard checkpoint (aligning with [`grade_run_checkpoint`](file:///home/antigravity/uma-gm-coach-rs/src/core/mod.rs#L1246-L1329)):

| Checkpoint | **ON PACE (Ace Push)** | **SALVAGEABLE** | **PIVOT TO PARENT / GLUE** |
| --- | --- | --- | --- |
| **Jr Pre-Debut (T11)** | Progenitors bond `≥40–60` (or unlocked!), *Pure Passion* hit once | Prog bond `20–39`, `1` burst done | Prog still `<20` *and* `0` bursts *and* stuck w/ *Slacker/Slow Met* |
| **Jr Late Dec (GR)** | **Outings unlocked**, `Y1/R1/B1` (3 bursts), `≥2` Red GR win | `2` bursts, Outings unlocked by Early Jan | **Missed Jr unlock** + `<2` bursts + bad stats |
| **Classic Summer End** | `≥6` total bursts, Speed `≥800–950`, Ramonu `4–5` Spd skills | `4–5` bursts, Speed `600–799` | `<4` bursts + failed Summer + `<600` Speed |
| **Classic Late Dec (WBC)** | `Y2/R2/B2` (`Sum ≥ 6–7`), WBC won w/ Red | `Sum = 5`, still alive for `Y3/R3/B3` | `Sum ≤ 4` or **missed Distance S? (wait for Sr Apr)** |
| **Senior Apr (Final Insp.)** | **Distance S** hit + key inherit unique(s) + `Y3/R3/B3` live | Missing Dist S but insane stats (still TT/LoH!) | **Missed Distance S AND `Sum ≤ 7`** (dead CM ace!) |
| **Senior Late Dec (SWBC)** | `Y3/R3/B3` (*FCM*), `Sum ≥ 12` (Lv3 Gold), `≥2,600–3,000+` SP | `Sum = 10–11`, `≥1,800` SP | `Sum < 9` + missed *In Body and Mind* + bad skills |

**When to PIVOT to Parent Run instead of gluing (saves 30 TP!):**
1. **Trigger condition:** Run fails CM Ace check in **Classic Late Dec or Senior Apr** (e.g., missed Distance S or lost critical chain event like *Swinging Maestro* on CM24 3200m), **AND** trainee has a useful Parent Unique (*Angling*, *Dober*, *Iron!*, *564 Escapades*, *Tarumae*, *Banquet*) plus solid affinity.
2. **Immediate Pivot Actions:**
   - Stop chasing risky Ace rainbows. Shift to **running every G1 race** from Classic/Senior Fall onward (target **15–24 G1 wins**; since the July 1, 2026 Global QoL update, **only G1 races count toward parent affinity**!).
   - Buy **cheap, high-demand white skills** (*Groundwork*, *Uma Stan*, *Straightaway Spurt*, *Nimble Navigator*, *Tail Held High*, corners/straightaways) to maximize white-spark pool hits rather than Ace golds.
   - Push each target **rolled stat value** past **`1100+`** (NOT overall Uma rank!) — per [`umamusu.wiki/Game:Inspiration`](https://umamusu.wiki/Game:Inspiration), Blue Spark star odds scale **per rolled stat value**: `<600` = **`~90% / ~10% / 0%`** (1★/2★/3★), `600–1099` = **`~50% / ~45% / ~6%`**, and **`1100+`** = **`~20% / ~70% / ~10%`**. *(Note: [`data/mod.rs:941`](file:///home/antigravity/uma-gm-coach-rs/src/data/mod.rs#L941) summarizes this loosely as overall `"SS+ Rank (20/70/10% vs <SS 45/50/5%)"`, which is only an approximate shorthand.)*
   - At finish, if you hit great white sparks + G1 affinity but roll a bad 1★ Blue (e.g., 1★ Guts), **spend the `30 TP` Spark Reroll** (July 1, 2026 Global update) before gluing!

---

## 4. Pro Deck-Building & `master.mdb` Sync Architecture

### 4.1 Specialty Priority Saturation Curves

Exact appearance probability formula verified from JP wiki (*umamusume.wikiru.jp*) and [`appearance_probs`](file:///home/antigravity/uma-gm-coach-rs/src/core/sim.rs#L41-L55):

$$W_{\text{spec}} = (100 + \text{sprio}) \times \left(1 + \frac{\text{unique\_sprio}}{100}\right), \qquad p_{\text{spec}} = \frac{W_{\text{spec}}}{450 + W_{\text{spec}}}, \qquad p_{\text{off}} = \frac{100}{450 + W_{\text{spec}}}, \qquad p_{\text{absent}} = \frac{50}{450 + W_{\text{spec}}}$$

*(4 off-specialty facilities × weight `100` + absent weight `50` = `450`. Note that `unique_sprio` is **multiplicative** — e.g., Kitasan MLB: `(100 + 80) × 1.20 - 100 = 116` eff. SPrio! Group/Pal cards use fixed flat weights: `16%/16%/20%`, improving to `18%/18%/10%` under Pure Passion.)*

| Effective SPrio (`W - 100`) | Example Card(s) in [`card_stats.rs`](file:///home/antigravity/uma-gm-coach-rs/src/data/card_stats.rs) | `p_spec` | `p_off` (each) | `p_absent` | Marginal `Δp_spec` per `+20` SPrio |
| --- | --- | --- | --- | --- | --- |
| **`0`** | Fuku Spd, Yaeno Pow (`0` base), Progenitors | `18.18%` | `18.18%` | `9.09%` | — |
| **`20`** | 0LB FineMo, 0LB Creek, MLB Yaeno (`0` + `20%` uniq) | `21.05%` | `17.54%` | `8.77%` | **`+2.87%`** |
| **`35`** | MLB FineMo, MLB Maru Spd, 0LB Ramonu | `23.08%` | `17.09%` | `8.55%` | (`+2.68%` at `40`) |
| **`50`** | MLB Ramonu, MLB Sweep SR, MLB Mr. C.B. | `25.00%` | `16.67%` | `8.33%` | (`+2.50%` at `60`) |
| **`65`** | MLB Pocket Spd, MLB Bourbon Wit, MLB Eishin | `26.83%` | `16.26%` | `8.13%` | — |
| **`80`** | MLB Tachyon Spd, MLB McQueen Stam | `28.57%` | `15.87%` | `7.94%` | `+2.34%` |
| **`116`** | **MLB Kitasan Black** (`80` + `20%` uniq) | **`32.43%`** | `15.02%` | `7.51%` | (`+2.07%` at `120`) |
| **`150`** | Ultra-prio JP powercreep cards | `35.71%` | `14.29%` | `7.14%` | (`+1.84%` at `160`) |
| **`200`** | Extreme theoretical cap | `40.00%` | `13.33%` | `6.67%` | `+1.64%` |

**Saturation Takeaway:** Going from `0 → 80` SPrio adds **`+10.39%`** specialty hit rate; going from `80 → 160` adds only **`+8.05%`**, and `160 → 200` only **`+3.38%`**. More importantly, check **joint rainbow collision odds** (bonded, exact formula from [`simulate_deck_gm`](file:///home/antigravity/uma-gm-coach-rs/src/core/sim.rs#L766-L787)):

| Deck Slot Combination | `P(≥ 1 Rainbow)` | `P(≥ 2 Rainbows!)` |
| --- | --- | --- |
| 2× Spd: Sweep SR (`50`) + Shinko SR (`35`) | `42.31%` | `5.77%` |
| 2× Spd: Kitasan MLB (`116`) + Maru MLB (`35`) | `48.02%` | `7.48%` |
| 2× Spd: Kitasan MLB (`116`) + Tachyon MLB (`80`) | **`51.74%`** | **`9.27%`** |
| **3× Spd:** Kitasan + Tachyon + Pocket MLB (`65`) | **`64.69%`** | **`20.66%`** |
| 2× Wit: Ramonu MLB (`50`) + FineMo MLB (`35`) | `42.31%` | `5.77%` |
| 2× Wit: Ramonu MLB (`50`) + Bourbon MLB (`65`) | `45.12%` | `6.71%` |

**Key implication:** Moving from **2 → 3 Speed cards** more than **doubles** `2+` Speed rainbow turns (`9.27% → 20.66%`), which matters enormously in GM for `2×` shard tempo. Conversely, once you have **2 high-SPrio cards** on a stat (`≥ 50` SPrio), the 3rd card's *raw FB/TE* beats squeezing an extra `+20` SPrio!

### 4.2 Race Bonus Breakpoints (`35% / 50%+`)

Exact floor cliffs computed from `race_reward(base, rb, red)` across **GR (`10 / 50+20D`) + WBC (`15 / 60+30D`) + SWBC (`20 / 70+45D`) + GM Finale (`20 / 80`) + 8 Career Races (`3 / 45` each, no Red)**:

- **Exact Integer Floor Cliffs (before Red `1.35×`):**
  - Career Race stat (`base = 3`): jumps at **`34% → 4`**, `67% → 5`. *(Hitting `34–35%` literally adds `+1` to **every single stat** on **every** optional & objective race!)*
  - Special Race stat (`base = 15` WBC): jumps at `7% / 14% / 20% / 27% / `**`34% → 20`**` / 40% / 47% / 54% / 60% / 67%`.
  - Special Race stat (`base = 20` SWBC/GM): jumps every `5%` (`30%→26, `**`35%→27`**`, 40%→28, 45%→29, `**`50%→30`**`).

| Total Deck RB | SWBC 70 SP (w/ Red) | Darley 45 SP (w/ Red) | 1× G1 45 SP (no Red) | Per-Stat Total (All 5×) | Career SP (Base / +Darley) |
| --- | --- | --- | --- | --- | --- |
| **`0%`** | `94` | `60` | `45` | `111` (`555` sum) | `710` / `837` |
| **`20%`** | `113` | `72` | `54` | `128` (`640` sum) | `852` / `1,004` |
| **`25%`** | `117` | `75` | `56` | `130` (`650` sum) | `884` / `1,041` |
| **`30%`** | `122` | `78` | `58` | `136` (`680` sum) | `918` / `1,083` |
| **`35%` (Ace Cliff)** | **`126`** | **`81`** | **`60`** | **`148` (`740` sum!)** | **`950` / `1,121`** |
| **`40%`** | `132` | `83` | `62` | `152` (`760` sum) | `986` / `1,162` |
| **`50%` (Parent/Race)** | **`141`** | **`90`** | **`67`** | **`161` (`805` sum!)** | **`1,061` / `1,251`** |
| **`60%`** | `151` | `97` | `72` | `171` (`855` sum) | `1,136` / `1,340` |

**Why JP guides (*Kamigame*, *Note*) standardize on `35%` and `50%`:**
- **`35%` (Competitive Ace Floor):** Notice the jump from `30% → 35%` gives **`+60` total raw stats** (`+12` per stat — *double* a normal `5%` step!) because `34%` trips **both** `base=3` (all career races) and `base=15` (WBC) simultaneously! *Exception:* Don't tank raw training power for `35%` when running mandatory **`0%` RB** *Progenitors* + *Tachyon Spd* (`0%` RB) — in that case, `20–30%` is acceptable if SP crystals compensate.
- **`50%+` (Parent / 24-G1 / High-SP Ace):** Gains **`+351` more Base SP (`+414` w/ Darley)** and `+250` raw stats over `0%` RB (or **`+111` Base SP / `+130` w/ Darley** and `+65` raw stats over `35%` RB) *before* counting extra optional G1s (each extra G1 jumps from `45 → 67` SP, `+49%`!).

### 4.3 Hint Pruning (`HL4 → HL0`) & Deck Slot Ordering

**Hidden Game Mechanic** (confirmed Dec 2026 Global community testing + Seriru JP breakdown): When **Godolphin Barb (Blue Wisdom)** triggers multiple hint events on the same facility, hints resolve **sequentially in deck slot order** — **top row `#1 → #2 → #3`, bottom row `#4 → #5 → #6` (Borrow, currently fixed last in Global)**.

- **Why order matters:** A card with **`HL4`** (Hint Level `+4`, e.g., MLB **Mejiro Ramonu** `30134`, MLB **Yaeno Muteki** `30032`) delivers **Lv5 (MAX `40%` discount)** instantly! Once a skill reaches Lv5, **later cards in the deck CANNOT roll that skill**, forcing them to roll a *different* skill from their pool (*pruning* duplicates!).
- **Worked Overlap Example (Ramonu + Tachyon):** Both share *Medium Straightaways ○* / *Medium Corners ○*.
  - **Correct (`#1 Ramonu HL4 → #2 Tachyon HL3 → #3 Kitasan HL2 → #4 Creek HL0 → #5 Prog HL0 → #6 Borrow`):** Ramonu triggers *first* → instant Lv5 max → Tachyon is guaranteed to drop a **different** skill. Even better: once a card's *entire* hint pool hits Lv5, Blue Wisdom pays **2× Stats items** instead!
  - **Wrong (`#1 Tachyon HL3 → #2 Ramonu HL4`):** Tachyon gives `+4` (Lv4, *not* maxed), then Ramonu wastes her entire Lv5 roll giving the final **`+1` level**, throwing away ~`60–100` SP of effective discount!
- **Borrow-Slot Caveat:** Until Global receives the later 3rd/4th Anniv QoL allowing borrow slot repositioning, **any borrowed `HL4` card is locked to Slot `#6` (worst priority)** — one subtle hidden bonus of owning MLB Ramonu yourself! Matches [`sort_slots_hint_pruning`](file:///home/antigravity/uma-gm-coach-rs/src/core/mod.rs#L306-L361) (which places Group in `#5` because `HL0` + Group gets nothing from Blue Wisdom).

### 4.4 Off-Specialty `TE` / `MoodEff` Roamers

In [`simulate_training_gain`](file:///home/antigravity/uma-gm-coach-rs/src/core/sim.rs#L254-L255), **Training Effectiveness (`TE`)** and **Mood Effect (`ME`)** apply to *every* facility a card visits (even off-specialty!), inside **separate multiplicative brackets**:

$$\text{mood\_factor} = 1 + m \cdot \left(1 + \frac{\sum \text{ME}}{100}\right), \qquad \text{te\_factor} = 1 + \frac{\sum \text{TE}}{100}$$

At **Great mood (`m = 0.20`)** with zero prior sums:
- `+30% ME` → `1.26 / 1.20 = +5.00%` net multiplier (**exact equivalence: `ME ÷ 6 ≈ TE`**, *not* `÷ 5`, because `TE` also multiplies the `1.20` Great base!).
- `+50% ME` → `1.30 / 1.20 = +8.33%` TE-equivalent; `+60% ME` → `1.32 / 1.20 = +10.00%` TE-equivalent.
- **Subtle late-stack bonus:** When `∑TE` is already `+30–40%` (e.g., stacked Yellow Wisdom), an extra `1% ME` gains slightly *more* than `1/6% TE` marginally because `ME` multiplies a fresh bracket!

| Roamer Archetype (MLB Stats from [`card_stats.rs`](file:///home/antigravity/uma-gm-coach-rs/src/data/card_stats.rs)) | SPrio | TE% | ME% | Eff. Roam Value (`TE + ME/6`) | `p_off` (each) | RB% | GM Role |
| --- | --- | --- | --- | --- | --- | --- | --- |
| **Haru Urara** (Guts SSR `30019`, welfare) | `50` | `15` | `30` | **`20.0%`** | `16.67%` | `10` | #1 F2P universal roamer + `10%` RB + `+1` SP Bonus (`2LB` cliff: `8%` RB, uniq FB `+10`). |
| **Matikanefukukitaru** (Spd SSR `30078`) | `0` | `10` | `45` | **`17.5%`** | **`18.18%`** | `10` | High-roll roamer (`+30` all init stats, `-10%` En/Fail). Lands off-spec 72.7% of turns! |
| **Yaeno Muteki** (Pow SSR `30032`) | `20` eff | `10` | `40` | **`16.7%`** | `17.54%` | `10` | `HL4` + `60%` hint freq + `10%` RB; prime Slot #1 hint-pruner / *Hesitant Late* source. |
| **Fine Motion** (Wit SSR `30010`) | `35` | `15` | `30` | **`20.0%`** | `17.09%` | `10` | Hybrid Wit anchor / roamer; `0` hints (safe in Slot `#4/#5`!). |
| **Super Creek** (Stam SSR `30016`) | `62` eff | `15` | `0` | **`15.0%`** | `16.34%` | `10` | Long anchor + solid off-spec TE (`init_bond=0` at 0–2LB → jumps to `30` at MLB!). |
| **Progenitors & Guides** (Group `30137`) | N/A | `10` | `15` (b) | **`12.5%`** | `16–18%` | `0` | Mandatory Scenario Link (`2×–3×` shards, `+1` Spd/Stam/Pow/SP). |

Why roamers shine *more* in GM than in *Grand Live*: GM's balanced caps (`1500/1400/1500/1300/1300`) + **Yellow Wisdom** (converting off-specialty roamers into rainbows anywhere!) + `100`-cap on pure stats mean spreading `+15–20%` TE across Power, Stamina, and Guts yields huge **net effective stats** without overflowing Speed!

### 4.5 Automated `master.mdb` Banner Sync Architecture

To keep [`src/data/card_stats.rs`](file:///home/antigravity/uma-gm-coach-rs/src/data/card_stats.rs) synchronized with every Global banner patch (Dec 2026 – Apr 2027 and beyond) without manual transcription errors, build a deterministic CLI tool (`src/bin/sync_mdb.rs` or `tools/sync_mdb.py`) reading Cygames' local SQLite database:

- **Default DB paths:**
  - Windows (Steam/DMM): `%USERPROFILE%\AppData\LocalLow\Cygames\Umamusume\master\master.mdb`
  - Explicit override: `--db <path/to/master.mdb>`

#### Verified `master.mdb` Schema (per `Euophrys/umamusume-tierlist/db-convert.py`)

```sql
-- 1. Card catalog (join keys: effect_table_id = col 4, unique_effect_id = col 5)
SELECT id, chara_id, rarity, exchange_item_id, effect_table_id,
       unique_effect_id, command_type, command_id, support_card_type, skill_set_id
FROM support_card_data
WHERE rarity >= 2; -- 2 = SR, 3 = SSR (skip R = 1)

-- 2. Base stat table (cols: 0 id | 1 type | 2 init | 3 lv5 | ... | 12 lv50; -1 = interpolate!)
SELECT * FROM support_card_effect_table WHERE id = ?;

-- 3. Unique effect table (fix: join on data.unique_effect_id, NOT data.id!)
SELECT * FROM support_card_unique_effect WHERE id = ?;

-- 4. Localized character name (category id = 170; card title = check text_data id 75/76)
SELECT text FROM text_data WHERE id = 170 AND [index] = ?;
```

- **`command_id` → `CardType`:** `101 → Speed`, `102 → Power`, `103 → Guts`, `105 → Stamina`, `106 → Wit`, `0 → Group` (if `support_card_type == 3`) else `Pal`.
- **Linear Interpolation Across `-1` Sentinels (`GetValue(row, lb, rarity)`):**
  - Target column index: `idx = lb + rarity + 5` (for `lb ∈ 0..=4`; verify SR `rarity=2`: `0LB=Lv25`, `4LB=Lv45`; SSR `rarity=3`: `0LB=Lv30`→col `8`, `4LB=Lv50`→col `12`).
  - Walk left from `idx` to find nearest non-`-1` `(base_lb, base_val)` and right to find `(max_lb, max_val)`. If `base_val == -1`, return `0`. Else return `floor(base_val + (max_val - base_val) * (lb - base_lb) / (max_lb - base_lb))`.

#### Complete `effect_type` → [`CardLbStats`](file:///home/antigravity/uma-gm-coach-rs/src/data/card_stats.rs#L23-L44) Mapping Table

| `effect_type` | `master.mdb` Meaning | `CardLbStats` Field | Note / Critical Fix vs `db-convert.py` |
| --- | --- | --- | --- |
| `1` | Friendship Bonus | `fb` (or `unique_fb` if unique table) | **Multiplicative** across base vs unique (`(1+fb/100)*(1+unique_fb/100)`). |
| `2` | Mood Effect | `mood_eff` | Percentage points (`30` = `+30%`). |
| `3..=7` | Stat Bonus (Spd/Stam/Pow/Guts/Wit) | `stat_bonus[0..5]` | Additive to base facility gain. |
| `8` | Training Effectiveness | `te` | Percentage points. |
| `9..=13` | Initial Stats (Spd/Stam/Pow/Guts/Wit) | `init_stats[0..5]` | Added once at career start. |
| `14` | Initial Friendship Gauge | `init_bond` | Watch `0 → 15/30` LB3/MLB cliffs (e.g., Creek)! |
| `15` | Race Bonus | `race_bonus` | Percentage points. |
| `16` | Fan Bonus | *(ignored in GM)* | Optional for future fan-check alerts. |
| **`17`** | **Hint Levels** | **`hint_lv`** | **CRITICAL:** `db-convert.py` puts `17` in `IGNORE_EFFECTS`! GM **requires** `17` for `HL4→HL0` pruning. |
| `18` | Hint Frequency | `hint_freq` | Percentage points (`60` = `+60%`). |
| `19` | Specialty Priority | `sprio` (or `unique_sprio` if unique!) | Unique `19` multiplies `(100 + sprio)`. |
| `25` | Event Recovery | `event_rec` | Percentage points (Pal/Group). |
| `26` | Event Effectiveness | `event_eff` | Percentage points (Pal/Group). |
| `27` | Failure Protection | `fail_prot` | Percentage points. |
| `28` | Energy Cost Discount | `energy_disc` | Percentage points. |
| `30` | Skill Point Bonus | `stat_bonus[5]` | Stacks with SP Fragments! |
| `31` | Wit Friendship Recovery | `wit_rec` | Flat Energy per Wit rainbow. |
| `32` | Bonded Mood Effect | `bonded_mood_eff` | Conditional on bond ≥ 80 (or Group full). |
| `101` (unique) | Bond ≥ 80 dual bonus | `bonded_te` / `bonded_stat_bonus` / `unique_fb` | Unpacks 2 `(type, val)` pairs at cols `4+u..7+u` (`41` = all 5 stats!). |
| `105` (unique) | Team type init stat | `UniqueRule::TeamTypeInitStat { per_card: 10 }` | E.g., Bourbon Wit `30141`. |
| `106` (unique) | Ramping FB | `UniqueRule::SiriusRampFb` | E.g., Sirius Wit `30091` (`+3% × 5`). |
| `110` / `103` / `108+` | Future scenario uniques | Warn + map into `UniqueRule` enum | Emit CI warning for **any** unseen `type`! |

#### Proposed Sync Pipeline (Deterministic, Zero Drift)

```text
master.mdb (read-only) ──┐
data/card_ids.toml ──────┼──▶ tools/sync_mdb (Python/sqlite3 or Rust rusqlite)
data/card_events.toml ───┘          │
data/unique_overrides.toml          ├──▶ Diff check vs src/data/card_stats.rs (exit 1 in CI if stale)
                                    ├──▶ Codegen src/data/card_stats.rs (strict CardDatamine schema)
                                    └──▶ cargo test (asserts every CARDS[].id matches CARD_DATAMINE)
```

**Design Safeguards:**
1. **`data/card_ids.toml`:** Maps numeric `master.mdb` `card_id` (`30137`, `30134`, `30153`, …) ↔ repo slug (`"prog"`, `"ramonu"`, `"gold_city"`), so existing saved `AppProfile.owned` JSON keys never break on rename.
2. **`data/card_events.toml`:** Hand-curated sidecar storing `CardEventStats { stats, energy, bond }` because `master.mdb` does **not** store training-event choice outcomes (same constraint noted by `Euophrys/umamusume-tierlist`). Unknown new cards default safely to `[8,8,8,8,8,10], energy: 15, bond: 5` with a `TODO` lint tag.
3. **`data/unique_overrides.toml`:** Maps conditional uniques that need custom code hooks (`RamonuSpeedSkills`, `FacilityLevelTe { per_lvl: 5 }`, `TeamInitBond { per_card: 5 }`) and flags any newly added `unique_effect_type` (`>= 101`) so nothing silently drops to `UniqueRule::None`.
4. **Verification Test:** Add a unit test checking `CARDS` ⊆ `CARD_DATAMINE`, non-decreasing LB stats (`lbs[i] ≤ lbs[i+1]` for all core fields), and golden regression snapshots for `prog` (`30137`), `ramonu` (`30134`), `kitasan` (`30028`), `haru` (`30019`), and `creek` (`30016`).

---

## Sources & References

- **uma.guide — Grandmasters Guide (updated Dec 15, 2026):** https://uma.guide/guides/grand-masters (base gains, 12-pt facility leveling, fragment/crystal stacking, Blue double-pay, Progenitors probabilities, exact `floor(floor(Base×(1+RB))×1.35)` formula, *Those Who Ran Before*, Unique fan checks)
- **GameTora — Grandmasters Scenario (updated Dec 2, 2026):** https://gametora.com/umamusume/grand-masters (combination rules, Insight Levels, burst caps `11–12` / `12–14` / `15`, scenario races)
- **GameTora — Progenitors and Guides SSR (`30137`, updated Dec 26, 2026):** https://gametora.com/umamusume/supports/30137-ancestors-guides (exact Lv50 MLB outing rewards, *Almost like Magic* status cleanse, *The Goddesses' Day Off*, *Change of Pace*)
- **Euophrys/umamusume-tierlist — `db-convert.py`:** https://github.com/Euophrys/umamusume-tierlist/blob/main/db-convert.py (`master.mdb` table schema, `effect_type` IDs `1..=32` / `101..=120`, `-1` sentinel interpolation)
- **Umamusume Wiki — Conditions & Mechanics:** https://umamusu.wiki/Game:Conditions (`Practice Perfect ○/◎`, `Charming ○`, `Fast Learner`, `Shining Brightly`) & https://umamusu.wiki/Game:Mechanics
- **JP Wikis & Guides:**
  - *Kamigame* — Grandmasters decks & `35% / 50%` Race Bonus targets: https://kamigame.jp/umamusume/page/251718874821586120.html
  - *Kamigame* — Rest probabilities: https://kamigame.jp/umamusume/page/147307607101602682.html
  - *Belphegor729* — 1,000-sample JP Rest dataset (`59.6% +50 / 23.0% +70 / ~17.4% +30`): https://belphegor729.hatenablog.com/entry/2021/09/28/073000
  - *umamusume.wikiru.jp* — Multiplicative Specialty Priority formula (`135 × 1.4 - 100 = 89`): https://umamusume.wikiru.jp/?%E3%82%B5%E3%83%9D%E3%83%BC%E3%83%88%E5%8A%B9%E6%9E%9C%E4%B8%80%E8%A6%A7
  - *GameWith / Game8* — GM scenario & Progenitors mechanics: https://gamewith.jp/uma-musume/article/show/388788, https://game8.jp/umamusume/510269
- **Community Reference Docs & Pro Creator Compilations:**
  - Steam Umamusume Guides Collection (indexing Celery6305's GM/JP Scenario & Banner Guides, Erzzy's Global/JP Reference Docs): https://steamcommunity.com/sharedfiles/filedetails/?id=3540114219
  - Victoria Frontier — *The Minmaxxer's Guide to Grandmasters* (Dec 2026): https://www.youtube.com/watch?v=ANOWL_uf67g
  - *r/UmamusumeGame* — Deck Positioning & `HL4 → HL0` Hint Pruning (Dec 1, 2026, citing Seriru): https://www.reddit.com/r/UmamusumeGame/comments/1ya5li6/deck_positioning_matters_in_grandmaster/
  - *r/UmamusumeGame* — Adaptive GM Wisdom Holding & Ardan Sr Oct Walkthrough (Dec 9, 2026): https://www.reddit.com/r/UmamusumeGame/comments/1ygbcyc/i_finally_understand_grandmasters_and_im_here_to/
  - *r/UmaMusume* — Failed training events (*Get Well Soon!* vs *Don't Overdo It!* citing Erzzy Ref Doc): https://www.reddit.com/r/UmaMusume/comments/1o98kk0/how_does_the_failed_training_options_work/
