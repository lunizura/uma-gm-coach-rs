# Uma GM Coach — Pro Knowledge Base & Engineering Blueprints

> **Meta Scope:** *Umamusume: Pretty Derby* Global — **Grandmasters: Legacies Immortal** (Dec 2026 – Apr 2027), bridging into **Project L'Arc**.  
> **Parent Project:** [← Back to Uma GM Coach README](../../README.md)

This directory contains five QA-verified, formula-grounded guides combining competitive JP/Global research (`umamusu.wiki`, GameTora, `uma.guide`, `uma.moe`, Kamigame, GameWith, Celery/Erzzy/Victoria Frontier resources) with concrete engineering specs anchored directly to the `uma-gm-coach-rs` codebase (`src/core/`, `src/data/`, `src/vision/`).

---

## Quick Navigation — Where to Start

| Your Goal | Start Here | Key Highlights |
| --- | --- | --- |
| **Limited roster / F2P / low-LB cards** | [**04 — Limited Roster & Budget / F2P Playbook**](04-limited-roster-and-budget-f2p-playbook.md) | `Progenitors` borrow decision tree, `0LB–2LB` SSR vs `MLB SR` cliffs, 2LB welfare locks, 14 accessible CM/LoH Umas + Pink Spark Dirt patching, `564` SR debuffer comps, 14-day parent bootstrapping & L'Arc carat roadmap |
| **Race physics & `Umalator` simulator blueprint** | [**01 — Umalator Race Mechanics**](01-umalator-race-mechanics.md) | Position Keep, Spot Struggle & *Oikurabe* Dueling, accel dead-zone overlap math, `Target` vs `Current` speed, exact downhill (`+0.3 + \|SlopePer\|/10`, `π_dh = p/(p+0.20)`), `Rushed`, `SLB` (`≥2101m`), `Conserve Power`, `564` dilution, and `dt = 1/15 s` Rust architecture |
| **Skill SP economy, 2nd-Anni Evos & OCR spec** | [**02 — Skill Scoring & SP Efficiency**](02-skill-scoring-and-sp-efficiency.md) | Exact SP-to-Lengths math, Hint `Lv0–5` + `Fast Learner`, `○` vs `◎` vs Gold traps, 2nd Anni Evo priorities & `DO NOT EVOLVE` debuffer rules, Ramonu 5-skill mid-run buying sequence, and live `!`-bubble / Skill-Shop OCR + 0/1 knapsack spec |
| **GM macro, turn EV & `master.mdb` sync** | [**03 — Pro GM Macro & Decision Theory**](03-pro-gm-macro-and-decision-theory.md) | Bellman multi-turn shadow prices vs 1-turn myopic EV, 8-slot Insight Tree (`#1/#5` lock/salvage, `+26` optimal 3-color tree, Objective Race Guard, Late Dec Red double-dip, Finale Turn 0 trap), Energy/Gamble break-even fail%, `SPrio` saturation, `35%/50%+` RB cliffs, `HL4→HL0` Hint Pruning & `master.mdb` auto-sync design |
| **Upcoming CM24, LoH, CM25–26 & Project L'Arc** | [**05 — Upcoming Global Meta Roadmap**](05-upcoming-global-meta-cm24-loh-larc.md) | CM23 recap & CM24 Aries (Kyoto 3200m) geometry/stamina/aces/debuffer pivot, LoH #1 (Tokyo 2400m) & LoH #2 (Nakayama 1200m) 12-runner scoring & anti-debuffer rules, CM25/CM26 Mile & Dirt Mile, Dec 2026 – Apr 2027 banner roadmap & Project L'Arc card shifts |

---

## Verified Codebase Discrepancies (Follow-Up Backlog)

No `src/` files were edited while authoring these guides. The following verified discrepancies between `src/` and live GameTora / `umamusu.wiki` data are logged here so future PRs can fix them directly without re-researching:

| Area | File & Location | Current Codebase Value | Verified Live Value | Guide Reference |
| --- | --- | --- | --- | --- |
| **Track downhill presets** | [`src/core/race.rs:172-175`](../../src/core/race.rs#L172-L175) | `cm24`/`debuff_long`: `300`; `loh1`: `0`; `cm25`: `0`; `loh2`: `400` | `cm24`: `150m` Phase-1 + `150m` Phase-2; `loh1`/`cm25`: `250m` Phase-1; `loh2`: `200m` Phase-0 (`0m` Phase-1) | [05 §4.4](05-upcoming-global-meta-cm24-loh-larc.md#44-codebase-alignment--discrepancies-found) |
| **Race physics model** | [`src/core/race.rs:269-272`](../../src/core/race.rs#L269-L272) | `downhill_cov` linear clamp (`0.15..0.85`), `Rushed` `6.0s`, no Spot Struggle / Conserve Power / per-phase SLB | `π_dh = p/(p+0.20)`, `0.3 + \|SlopePer\|/10` downhill speed, `E[T]=5.23s` Rushed, Spot Struggle (`1.4×/3.6×/3.5×/7.7×`), `Conserve Power`, tick-by-tick `dt = 1/15 s` | [01 §5.1](01-umalator-race-mechanics.md#51-audit-of-current-srccoreracers-gaps) |
| **Skill base SP costs** | [`src/data/mod.rs`](../../src/data/mod.rs) (`SKILLS`) | Legacy estimates (`Uma Stan 120`, `Tail Held High 120`, `Groundwork 130`, `Nimble Nav 160`, `Str. Spurt 160`, `High Speed 160`, etc.) | GameTora / `umamusu.wiki` exact base costs (`Uma Stan 160`, `Tail Held High 100`, `Groundwork 100`, `Nimble Nav 150`, `Str. Spurt 180`, `High Speed 200`, etc.) | [02 §2.3](02-skill-scoring-and-sp-efficiency.md#23-skill-cost-reconciliation-srcdatamodrs-vs-gametora--umamusuwiki) |
| **`discounted_sp` float rounding** | [`src/core/mod.rs:1226-1227`](../../src/core/mod.rs#L1226-L1227) | `f32` multiply/floor (`Lv4` no-FL: `180 → 116`, `360 → 233`) | Integer basis-point math gives `117` / `234` (`0` drift at `Lv3` in `f32`; drift occurs at `Lv4` no-FL) | [02 §2.1](02-skill-scoring-and-sp-efficiency.md#21-exact-hint-level--fast-learner-discount-table) |
| **`Gold City` Guts (`30153`) Hint Lv** | [`src/data/card_stats.rs:502`](../../src/data/card_stats.rs#L502) & [`src/data/mod.rs:564`](../../src/data/mod.rs#L564) | `hint_lv: 2` / `hl: 2` | GameTora `30153` MLB = **`Lv 3 Hint Levels`** (`3`) | [04 §1.2](04-limited-roster-and-budget-f2p-playbook.md#12-exact-lb-cliffs-0lb2lb-ssr-vs-mlb-sr-crossover) · [05 §4.4](05-upcoming-global-meta-cm24-loh-larc.md#44-codebase-alignment--discrepancies-found) |
| **Swapped card event fields** | [`src/data/card_stats.rs:587`](../../src/data/card_stats.rs#L587) & [`src/data/card_stats.rs:652`](../../src/data/card_stats.rs#L652) | `gold_city_spd`: `stats[5]=50, energy=0`; `aoi_pal_sr`: `energy=240, stats[5]=65` | GameTora: `gold_city_spd` grants **`+50` Energy**; `aoi_pal_sr` grants **`~232–270` SP** & `+134–164` Energy | [04 §1.2](04-limited-roster-and-budget-f2p-playbook.md#12-exact-lb-cliffs-0lb2lb-ssr-vs-mlb-sr-crossover) |
| **Uma growth rates** | [`src/data/mod.rs:685`](../../src/data/mod.rs#L685) & [`src/data/mod.rs:687`](../../src/data/mod.rs#L687) | `neo`: `[10, 10, 0, 0, 10]`; `sirius`: `[10, 10, 0, 0, 10]` | GameTora: `neo` (`110501`) = **`[0, 0, 0, 0, 30]`**; `sirius` (`107001`) = **`[0, 0, 10, 0, 20]`** | [05 §4.4](05-upcoming-global-meta-cm24-loh-larc.md#44-codebase-alignment--discrepancies-found) |
| **Blue Spark odds wording** | [`src/data/mod.rs:941`](../../src/data/mod.rs#L941) | `"SS+ Rank shifts stars 20/70/10% (vs <SS 45/50/5%)"` | `umamusu.wiki/Game:Inspiration`: **per rolled stat** (`<600`: `~90/10/0%`, `600–1099`: `~50/45/~6%`, `1100+`: `~20/70/10%`) | [03 §3.4](03-pro-gm-macro-and-decision-theory.md#34-glue-vs-pivot-to-parent-run-decision-checklist) · [05 §4.4](05-upcoming-global-meta-cm24-loh-larc.md#44-codebase-alignment--discrepancies-found) |
| **Goddess level print order** | [`src/core/mod.rs:1263`](../../src/core/mod.rs#L1263) | Prints `{lvl_red}/{lvl_blue}/{lvl_yellow}` (`R/B/Y`) | In-game UI & community shorthand `3/5/3` = **Yellow / Red / Blue** (`Y/R/B`) | [03 Baseline](03-pro-gm-macro-and-decision-theory.md#codebase-baseline--notation-alignment) |
| **`master.mdb` sync gaps** | [`src/data/card_stats.rs`](../../src/data/card_stats.rs) | Manual table maintenance (48 cards; omits `King Halo SR 20020` noted in Doc 04) | Automated CLI reading `support_card_data`, `support_card_effect_table` (incl. `effect_type=17` Hint Lv!), and `unique_effect_id` join | [03 §4.5](03-pro-gm-macro-and-decision-theory.md#45-automated-mastermdb-banner-sync-architecture) |

---

[← Back to Uma GM Coach README](../../README.md)
