use crate::core::effective_card_lb;
use crate::data::{
    card_lb_stats, CardInfo, CardLbStats, CardType, Rarity, UniqueRule, EN_RED_BY_LVL,
    GM_BASE_ENERGY, GM_BASE_TRAINING, GM_CAPS, TE_BY_LVL,
};
use crate::state::{ActiveWisdom, AppProfile};

pub fn card_type_to_fac(ct: CardType) -> Option<usize> {
    match ct {
        CardType::Speed => Some(0),
        CardType::Stamina => Some(1),
        CardType::Power => Some(2),
        CardType::Guts => Some(3),
        CardType::Wit => Some(4),
        CardType::Group | CardType::Pal => None,
    }
}

pub fn fac_to_card_type(fac: usize) -> CardType {
    match fac {
        0 => CardType::Speed,
        1 => CardType::Stamina,
        2 => CardType::Power,
        3 => CardType::Guts,
        _ => CardType::Wit,
    }
}

pub fn mood_multiplier(mood: &str) -> f64 {
    match mood {
        "Great" => 0.2,
        "Good" => 0.1,
        "Normal" => 0.0,
        "Bad" => -0.1,
        "Awful" => -0.2,
        _ => 0.0,
    }
}

/// Returns `(p_specialty, p_off_each, p_absent)`.
pub fn appearance_probs(card_type: CardType, s: &CardLbStats, pure_passion: bool) -> (f64, f64, f64) {
    if card_type == CardType::Group {
        return if pure_passion {
            (0.18, 0.18, 0.10)
        } else {
            (0.16, 0.16, 0.20)
        };
    }
    if card_type == CardType::Pal {
        return (0.16, 0.16, 0.20);
    }
    let w_spec = (100.0 + s.sprio as f64) * (1.0 + s.unique_sprio as f64 / 100.0);
    let total = 450.0 + w_spec;
    (w_spec / total, 100.0 / total, 50.0 / total)
}

/// Returns multiplicative Friendship Bonus factor (e.g. Fine Motion MLB = 1.25 * 1.10 = 1.375).
pub fn effective_fb_mult(s: &CardLbStats, unique: UniqueRule) -> f64 {
    let base = (1.0 + s.fb as f64 / 100.0) * (1.0 + s.unique_fb as f64 / 100.0);
    if matches!(unique, UniqueRule::SiriusRampFb) {
        base * 1.09
    } else {
        base
    }
}

/// Returns effective Training Effectiveness in percentage points (e.g. 15.0 for +15%).
pub fn effective_te_pct(
    s: &CardLbStats,
    unique: UniqueRule,
    bonded: bool,
    facility_lvl: u8,
    ramonu_spd_skills: u8,
) -> f64 {
    let mut te = s.te as f64;
    if bonded {
        te += s.bonded_te as f64;
    }
    te += match unique {
        UniqueRule::RamonuSpeedSkills => (ramonu_spd_skills.min(5) as f64) * 4.0,
        UniqueRule::FacilityLevelTe { per_lvl } => (facility_lvl.clamp(1, 5) as f64) * (per_lvl as f64),
        _ => 0.0,
    };
    te
}

/// Applies >1200 halving and cap clamping, returning the actual delta added to `current`.
pub fn apply_stat_over_1200(current: u32, raw_gain: u32, cap: u32) -> u32 {
    if current >= cap || raw_gain == 0 {
        return 0;
    }
    if current >= 1200 {
        (raw_gain / 2).min(cap - current)
    } else {
        let below = 1200 - current;
        if raw_gain <= below {
            raw_gain.min(cap - current)
        } else {
            let rem = raw_gain - below;
            (below + rem / 2).min(cap - current)
        }
    }
}

/// Calibrated quadratic failure rate model (matches in-game curve across Wit & non-Wit facilities).
pub fn estimate_fail_pct(
    facility_idx: usize,
    pre_energy: u8,
    energy_delta: i32,
    practice_perfect: bool,
    practice_poor: bool,
    fail_prot_pct: f64,
) -> u8 {
    let raw = if facility_idx == 4 {
        if pre_energy >= 32 {
            0.0
        } else {
            let d = (32 - pre_energy) as f64;
            0.028 * d * d + 0.25 * d
        }
    } else {
        let post = pre_energy as i32 + energy_delta;
        if post >= 34 {
            0.0
        } else {
            let d = (34 - post) as f64;
            0.038 * d * d + 0.55 * d
        }
    };
    if raw <= 0.0 {
        return 0;
    }
    let mut pct = raw;
    if practice_perfect {
        pct -= 2.0;
    }
    if practice_poor {
        pct += 2.0;
    }
    pct *= 1.0 - fail_prot_pct.clamp(0.0, 90.0) / 100.0;
    pct.round().clamp(0.0, 99.0) as u8
}

// ---------------- Exact Training Gain Simulator ----------------

#[derive(Debug, Clone)]
pub struct PresentCard {
    pub card_type: CardType,
    pub stats: CardLbStats,
    pub unique: UniqueRule,
    pub is_bonded: bool,
    pub pure_passion: bool,
}

#[derive(Debug, Clone)]
pub struct TrainingSimInput {
    pub facility_idx: usize, // 0..5
    pub facility_lvl: u8,    // 1..=5
    pub is_summer: bool,
    pub active_wisdom: ActiveWisdom,
    pub mood: String,
    pub growth: [u8; 5],
    pub current_stats: [u32; 5],
    pub pre_energy: u8,
    pub lvl_red: u8,
    pub lvl_blue: u8,
    pub lvl_yellow: u8,
    pub passive_bonus: [u32; 6], // Fragment + Crystal bonus per stat/SP
    pub ramonu_spd_skills: u8,
    pub practice_perfect: bool,
    pub practice_poor: bool,
    pub present: Vec<PresentCard>,
}

#[derive(Debug, Clone)]
pub struct TrainingSimResult {
    pub eff_lvl: u8,
    pub pure_uncapped: [u32; 6],
    pub pure_gains: [u32; 6],
    pub red_bonus_gains: [u32; 6],
    pub total_gains: [u32; 6],
    pub hit_100_cap: [bool; 5],
    pub blue_extra_sp: u32,
    pub blue_extra_stat_est: u32,
    pub energy_delta: i32,
    pub est_fail_pct: u8,
    pub fb_mult: f64,
    pub te_pct: f64,
    pub mood_mult: f64,
    pub goddess_te_pct: u32,
    pub rainbow_count: usize,
    pub has_group: bool,
}

pub fn simulate_training_gain(inp: &TrainingSimInput) -> TrainingSimResult {
    let fac = inp.facility_idx.min(4);
    let fac_card_type = fac_to_card_type(fac);
    let eff_lvl: u8 = if inp.active_wisdom == ActiveWisdom::Red {
        6
    } else if inp.is_summer {
        5
    } else {
        inp.facility_lvl.clamp(1, 5)
    };
    let lvl_idx = (eff_lvl - 1) as usize;
    let m = mood_multiplier(&inp.mood);
    let headcount_mult = 1.0 + 0.05 * (inp.present.len() as f64);
    let goddess_te_pct = TE_BY_LVL[inp.lvl_red.min(5) as usize]
        + TE_BY_LVL[inp.lvl_blue.min(5) as usize]
        + TE_BY_LVL[inp.lvl_yellow.min(5) as usize];
    let goddess_te = goddess_te_pct as f64 / 100.0;

    let mut fb_prod = 1.0_f64;
    let mut te_sum = 0.0_f64;
    let mut mood_eff_sum = 0.0_f64;
    let mut stat_bonuses = [0u32; 6];
    let mut wit_rec_sum = 0u32;
    let mut energy_disc_sum = 0.0_f64;
    let mut fail_prot_sum = 0.0_f64;
    let mut rainbow_count = 0usize;
    let mut has_group = false;
    let mut non_group_count = 0usize;

    for c in &inp.present {
        if c.card_type == CardType::Group {
            has_group = true;
        } else if c.card_type != CardType::Pal {
            non_group_count += 1;
        }
        let is_rainbow = (c.card_type == fac_card_type && c.is_bonded)
            || inp.active_wisdom == ActiveWisdom::Yellow
            || (c.card_type == CardType::Group && c.pure_passion);

        if is_rainbow {
            rainbow_count += 1;
            fb_prod *= effective_fb_mult(&c.stats, c.unique);
        }
        te_sum += effective_te_pct(&c.stats, c.unique, c.is_bonded || is_rainbow, eff_lvl.min(5), inp.ramonu_spd_skills);
        mood_eff_sum += c.stats.mood_eff as f64 + if c.is_bonded || is_rainbow { c.stats.bonded_mood_eff as f64 } else { 0.0 };

        for s in 0..6 {
            stat_bonuses[s] += c.stats.stat_bonus[s] as u32;
            if c.is_bonded || is_rainbow {
                stat_bonuses[s] += c.stats.bonded_stat_bonus[s] as u32;
            }
        }
        if fac == 4 && is_rainbow {
            wit_rec_sum += c.stats.wit_rec as u32;
        }
        energy_disc_sum += c.stats.energy_disc as f64;
        fail_prot_sum += c.stats.fail_prot as f64;
    }

    let mood_factor = 1.0 + m * (1.0 + mood_eff_sum / 100.0);
    let te_factor = 1.0 + te_sum / 100.0;

    let mut pure_uncapped = [0u32; 6];
    let mut pure_gains = [0u32; 6];
    let mut red_bonus_gains = [0u32; 6];
    let mut total_gains = [0u32; 6];
    let mut hit_100_cap = [false; 5];

    for s in 0..6 {
        let raw_base = GM_BASE_TRAINING[fac][lvl_idx][s];
        if raw_base == 0 {
            continue;
        }
        let base = raw_base as f64 + stat_bonuses[s] as f64;
        let growth = if s < 5 { 1.0 + inp.growth[s] as f64 / 100.0 } else { 1.0 };
        let val = (base * fb_prod * mood_factor * te_factor * headcount_mult * growth)
            .floor()
            .max(0.0) as u32;
        pure_uncapped[s] = val;

        let pure_capped = if s < 5 {
            if val > 100 {
                hit_100_cap[s] = true;
            }
            val.min(100)
        } else {
            val
        };

        let frag_b = inp.passive_bonus[s];
        let after_goddess = ((pure_capped as f64 + frag_b as f64) * (1.0 + goddess_te)).floor() as u32;
        let red_bonus_raw = after_goddess.saturating_sub(pure_capped);

        if s < 5 {
            let pure_eff = apply_stat_over_1200(inp.current_stats[s], pure_capped, GM_CAPS[s]);
            let red_eff = apply_stat_over_1200(inp.current_stats[s] + pure_eff, red_bonus_raw, GM_CAPS[s]);
            pure_gains[s] = pure_eff;
            red_bonus_gains[s] = red_eff;
            total_gains[s] = pure_eff + red_eff;
        } else {
            pure_gains[5] = pure_capped;
            red_bonus_gains[5] = red_bonus_raw;
            total_gains[5] = pure_capped + red_bonus_raw;
        }
    }

    let (blue_extra_sp, blue_extra_stat_est) = if inp.active_wisdom == ActiveWisdom::Blue {
        (
            non_group_count as u32 * 20,
            non_group_count as u32 * (6 + inp.passive_bonus[fac]),
        )
    } else {
        (0, 0)
    };

    let energy_delta = if fac == 4 {
        5 + wit_rec_sum as i32
    } else {
        let raw_cost = (-GM_BASE_ENERGY[fac][lvl_idx]) as f64;
        let after_card = raw_cost * (1.0 - (energy_disc_sum / 100.0).min(0.6));
        let red_disc = EN_RED_BY_LVL[inp.lvl_red.min(5) as usize] as f64 / 100.0;
        -((after_card * (1.0 - red_disc)).ceil() as i32)
    };

    let est_fail_pct = estimate_fail_pct(
        fac,
        inp.pre_energy,
        energy_delta,
        inp.practice_perfect,
        inp.practice_poor,
        fail_prot_sum,
    );

    TrainingSimResult {
        eff_lvl,
        pure_uncapped,
        pure_gains,
        red_bonus_gains,
        total_gains,
        hit_100_cap,
        blue_extra_sp,
        blue_extra_stat_est,
        energy_delta,
        est_fail_pct,
        fb_mult: fb_prod,
        te_pct: te_sum,
        mood_mult: mood_factor,
        goddess_te_pct,
        rainbow_count,
        has_group,
    }
}

// ---------------- Multi-Card Combinatorics Card & Deck EV Engine ----------------

#[derive(Debug, Clone)]
pub struct CardEvalResult {
    pub card_id: String,
    pub card_name: String,
    pub card_type: CardType,
    pub rarity: Rarity,
    pub lb: u8,
    pub total_score: f32,
    pub spec_pct: f32,
    pub off_pct: f32,
    pub eff_fb_pct: f32,
    pub eff_te_pct: f32,
    pub turns_to_bond: f32,
    pub marginal_stats: [f32; 6],
    pub energy_value: f32,
    pub race_sp_gain: f32,
    pub frag_accel_value: f32,
    pub hint_value: f32,
    pub lb_scores: [f32; 5],
}

#[derive(Debug, Clone)]
pub struct DeckProjection {
    pub projected_raw: [u32; 6],
    pub projected_eff: [u32; 5],
    pub rainbow_1plus_pct: [f32; 5],
    pub rainbow_2plus_pct: [f32; 5],
    pub est_rests: f32,
    pub net_energy: f32,
    pub total_deck_score: f32,
    pub slot_scores: Vec<(String, u8, f32, f32)>, // (name, lb, score, spec_pct)
}

#[derive(Clone)]
struct EvalCard {
    card_type: CardType,
    stats: CardLbStats,
    unique: UniqueRule,
    p_spec: f64,
    p_off: f64,
    fb_mult: f64,
    te_frac: f64,
    mood_eff_frac: f64,
    bonded_mood_eff_frac: f64,
    bonded_te_frac: f64,
}

fn build_eval_card(
    card: &CardInfo,
    lb: u8,
    facility_lvl: u8,
    ramonu_spd_skills: u8,
) -> (EvalCard, crate::data::CardEventStats) {
    let (stats, ev, unique) = card_lb_stats(card, lb);
    let (p_spec, p_off, _) = appearance_probs(card.card_type, &stats, false);
    let fb_mult = effective_fb_mult(&stats, unique);
    let te_frac = effective_te_pct(&stats, unique, false, facility_lvl, ramonu_spd_skills) / 100.0;
    let bonded_te_frac = stats.bonded_te as f64 / 100.0;
    (
        EvalCard {
            card_type: card.card_type,
            stats,
            unique,
            p_spec,
            p_off,
            fb_mult,
            te_frac,
            mood_eff_frac: stats.mood_eff as f64 / 100.0,
            bonded_mood_eff_frac: stats.bonded_mood_eff as f64 / 100.0,
            bonded_te_frac,
        },
        ev,
    )
}

pub fn card_stat_weights_for_target(profile: &AppProfile) -> [f64; 6] {
    let tgt = crate::core::get_target(&profile.target_id);
    if tgt.id.starts_with("debuff_") {
        return [0.45, 0.70, 0.45, 0.25, 1.85, 0.85];
    }
    // [Spd, Stam, Pow, Guts, Wit, SP]
    let mut w = match tgt.dist {
        "Long" => [1.20, 1.35, 0.90, 0.65, 1.00, 0.52],
        "Sprint" => [1.30, 0.45, 1.15, 0.95, 1.05, 0.55],
        "Mile" => [1.25, 0.60, 1.15, 0.90, 1.05, 0.55],
        _ => [1.25, 0.85, 1.05, 0.72, 1.05, 0.54], // Medium / default
    };
    if tgt.id == "tt" {
        w[4] += 0.15;
        w[5] += 0.12;
    }
    if tgt.id == "parent" {
        w[5] += 0.15;
    }
    w
}

fn calc_combo_gains(
    base_row: &[u8; 6],
    insight_per_stat: f64,
    goddess_te: f64,
    mood_m: f64,
    growth: &[u8; 5],
    fac_ct: CardType,
    combo: &[&EvalCard],
    bonded_others: bool,
    extra: Option<(&EvalCard, bool, bool)>, // (candidate, candidate_is_bonded, candidate_is_rainbow)
) -> [f64; 6] {
    let mut n = combo.len();
    let mut fb_prod = 1.0_f64;
    let mut te_add = 0.0_f64;
    let mut mood_add = 0.0_f64;
    let mut stat_b = [0.0_f64; 6];

    for c in combo {
        let is_rb = bonded_others && c.card_type == fac_ct;
        if is_rb {
            fb_prod *= c.fb_mult;
        }
        te_add += c.te_frac;
        mood_add += c.mood_eff_frac;
        if bonded_others || is_rb {
            te_add += c.bonded_te_frac;
            mood_add += c.bonded_mood_eff_frac;
        }
        for s in 0..6 {
            stat_b[s] += c.stats.stat_bonus[s] as f64;
            if bonded_others || is_rb {
                stat_b[s] += c.stats.bonded_stat_bonus[s] as f64;
            }
        }
    }

    if let Some((cand, cand_bonded, cand_rb)) = extra {
        n += 1;
        if cand_rb {
            fb_prod *= cand.fb_mult;
        }
        te_add += cand.te_frac;
        mood_add += cand.mood_eff_frac;
        if cand_bonded || cand_rb {
            te_add += cand.bonded_te_frac;
            mood_add += cand.bonded_mood_eff_frac;
        }
        for s in 0..6 {
            stat_b[s] += cand.stats.stat_bonus[s] as f64;
            if cand_bonded || cand_rb {
                stat_b[s] += cand.stats.bonded_stat_bonus[s] as f64;
            }
        }
    }

    let head = 1.0 + 0.05 * n as f64;
    let mood_f = 1.0 + mood_m * (1.0 + mood_add);
    let te_f = 1.0 + te_add;
    let mut out = [0.0_f64; 6];
    for s in 0..6 {
        if base_row[s] == 0 {
            continue;
        }
        let g = if s < 5 { 1.0 + growth[s] as f64 / 100.0 } else { 1.0 };
        let pure = (base_row[s] as f64 + stat_b[s]) * fb_prod * mood_f * te_f * head * g;
        let pure_capped = if s < 5 { pure.min(100.0) } else { pure };
        // Average GM Insight Tree bonus + permanent Goddess TE
        out[s] = (pure_capped + insight_per_stat) * (1.0 + goddess_te);
    }
    out
}

fn eval_subset_marginal(
    base_row: &[u8; 6],
    fac_ct: CardType,
    cand: &EvalCard,
    cand_bonded: bool,
    cand_rb: bool,
    bonded_others: bool,
    others: &[EvalCard],
    growth: &[u8; 5],
) -> [f64; 6] {
    // Average GM Insight Tree passive (+1.5/stat) & average Goddess TE (+18% across career)
    let insight_per_stat = 1.5;
    let goddess_te = 0.18;
    let mood_m = 0.2;

    let mut marginal = [0.0_f64; 6];
    let count = 1usize << others.len();
    let mut subset: Vec<&EvalCard> = Vec::with_capacity(others.len());

    for mask in 0..count {
        subset.clear();
        let mut prob = 1.0_f64;
        for (j, oc) in others.iter().enumerate() {
            let p_land = if oc.card_type == fac_ct { oc.p_spec } else { oc.p_off };
            if (mask & (1 << j)) != 0 {
                subset.push(oc);
                prob *= p_land;
            } else {
                prob *= 1.0 - p_land;
            }
        }
        let without = calc_combo_gains(base_row, insight_per_stat, goddess_te, mood_m, growth, fac_ct, &subset, bonded_others, None);
        let with = calc_combo_gains(base_row, insight_per_stat, goddess_te, mood_m, growth, fac_ct, &subset, bonded_others, Some((cand, cand_bonded, cand_rb)));
        for s in 0..6 {
            marginal[s] += (with[s] - without[s]) * prob;
        }
    }
    marginal
}

pub fn eval_card_single_lb(
    profile: &AppProfile,
    card: &CardInfo,
    lb: u8,
    fixed_deck: &[(CardInfo, u8)],
) -> CardEvalResult {
    let weights = card_stat_weights_for_target(profile);
    let ramonu_skills_career = if profile.unique_is_speed { 5 } else { 4 };
    let (cand, ev) = build_eval_card(card, lb, 4, ramonu_skills_career);

    // Filter teammates (exclude self, cap at 5)
    let others_raw: Vec<(CardInfo, u8)> = fixed_deck
        .iter()
        .filter(|(c, _)| c.id != card.id)
        .take(5)
        .cloned()
        .collect();
    let others: Vec<EvalCard> = others_raw
        .iter()
        .map(|(c, olb)| build_eval_card(c, *olb, 4, ramonu_skills_career).0)
        .collect();

    // Check team-wide initial bond boost (e.g., Oguri Cap Wit)
    let team_init_bond = others
        .iter()
        .chain(std::iter::once(&cand))
        .filter_map(|c| match c.unique {
            UniqueRule::TeamInitBond { per_card } => Some(per_card as f64),
            _ => None,
        })
        .sum::<f64>();

    let training_days: f64 = match card.card_type {
        CardType::Group => 51.0,
        CardType::Pal => 52.0,
        _ => 56.0,
    };
    let target_bond = match card.card_type {
        CardType::Group | CardType::Pal => 55.0,
        _ => 75.0,
    };
    let bond_needed = (target_bond - cand.stats.init_bond as f64 - ev.bond as f64 - team_init_bond).max(0.0);
    let days_to_bond = (bond_needed / 10.0).min(training_days);
    let rainbow_days = (training_days - days_to_bond).max(0.0);

    let mut marginal_stats = [0.0_f64; 6];
    let ev_eff = 1.0 + (cand.stats.event_eff as f64 / 100.0) + 0.10; // +10% average Byerley Insight
    let ev_rec = 1.0 + (cand.stats.event_rec as f64 / 100.0);

    // Initial stats & event stats
    for s in 0..5 {
        marginal_stats[s] += cand.stats.init_stats[s] as f64;
    }
    if let UniqueRule::TeamTypeInitStat { per_card } = cand.unique {
        if let Some(fac) = card_type_to_fac(card.card_type) {
            marginal_stats[fac] += per_card as f64 * (others.len() + 1) as f64;
        }
    }
    for s in 0..6 {
        marginal_stats[s] += ev.stats[s] as f64 * ev_eff;
    }

    let mut energy_saved = ev.energy as f64 * ev_rec;
    let mut frag_accel_value = 0.0_f64;

    let cand_fac = card_type_to_fac(card.card_type);
    for fac in 0..5 {
        let fac_ct = fac_to_card_type(fac);
        let unbonded_row = &GM_BASE_TRAINING[fac][1]; // Lv2 average early facility
        let bonded_row = &GM_BASE_TRAINING[fac][3];   // Lv4 average mid/late facility
        let summer_row = &GM_BASE_TRAINING[fac][4];   // Lv5 summer Camp

        if Some(fac) == cand_fac {
            // Bonding phase on specialty
            let d_unb = days_to_bond * cand.p_spec;
            let m_unb = eval_subset_marginal(unbonded_row, fac_ct, &cand, false, false, false, &others, &profile.growth);
            // Rainbow phase on specialty (split ~80% Lv4, ~20% Lv5 Summer)
            let d_rb = rainbow_days * cand.p_spec;
            let m_rb4 = eval_subset_marginal(bonded_row, fac_ct, &cand, true, true, true, &others, &profile.growth);
            let m_rb5 = eval_subset_marginal(summer_row, fac_ct, &cand, true, true, true, &others, &profile.growth);
            for s in 0..6 {
                marginal_stats[s] += m_unb[s] * d_unb + (m_rb4[s] * 0.8 + m_rb5[s] * 0.2) * d_rb;
            }
            if fac == 4 {
                energy_saved += d_rb * (5.0 + cand.stats.wit_rec as f64);
            } else {
                let avg_cost = (-GM_BASE_ENERGY[fac][3]) as f64;
                energy_saved += (d_unb + d_rb) * avg_cost * (cand.stats.energy_disc as f64 / 100.0);
            }
            // GM 2x Fragment acceleration from specialty rainbow trainings (all types including Wit)
            frag_accel_value += d_rb * 14.0;
        } else {
            // Off-specialty visits (bonding + rainbow phases)
            let d_unb = days_to_bond * cand.p_off;
            let d_rb = rainbow_days * cand.p_off;
            let is_group_passion = card.card_type == CardType::Group;
            let m_unb = eval_subset_marginal(unbonded_row, fac_ct, &cand, false, false, false, &others, &profile.growth);
            let m_rb = eval_subset_marginal(bonded_row, fac_ct, &cand, true, is_group_passion, true, &others, &profile.growth);
            for s in 0..6 {
                marginal_stats[s] += m_unb[s] * d_unb + m_rb[s] * d_rb;
            }
            if fac != 4 {
                let avg_cost = (-GM_BASE_ENERGY[fac][3]) as f64;
                energy_saved += (d_unb + d_rb) * avg_cost * (cand.stats.energy_disc as f64 / 100.0);
            }
        }
    }

    // Progenitors & Guides Scenario Link bonus: Pure Passion 2x fragments + Change of Pace + 5 Outings
    if card.id == "prog" {
        frag_accel_value += 165.0 + (lb as f64) * 14.0;
        energy_saved += 35.0;
    } else if card.card_type == CardType::Group {
        frag_accel_value += 80.0;
    }

    // Exact GM Race Bonus delta across GR + WBC + SWBC + Finale + 8 Career Races
    let rb = cand.stats.race_bonus as f64 / 100.0;
    let special_stat_each = 10.0 * 1.35 + 15.0 * 1.35 + 20.0 * 1.35 + 20.0 * 1.35; // 87.75
    let special_sp = (50.0 + 60.0 + 70.0 + 80.0) * 1.35; // 351.0
    let career_stat_each = 8.0 * 3.0;
    let career_sp = 8.0 * 45.0;
    let mut race_sp_gain = 0.0_f64;
    for s in 0..5 {
        marginal_stats[s] += (special_stat_each + career_stat_each) * rb;
    }
    let sp_from_rb = (special_sp + career_sp) * rb;
    marginal_stats[5] += sp_from_rb;
    race_sp_gain += sp_from_rb;

    // Hint value + GM HL4 Blue Wisdom Hint Pruning bonus
    let mut hint_value = cand.stats.hint_lv as f64 * (1.0 + cand.stats.hint_freq as f64 / 100.0) * 6.5;
    if cand.stats.hint_lv >= 4 {
        hint_value += 45.0;
    }
    let energy_value = energy_saved * 1.8;

    let mut stat_score = 0.0_f64;
    for s in 0..6 {
        stat_score += marginal_stats[s] * weights[s];
    }
    let total_score = (stat_score + energy_value + frag_accel_value + hint_value).max(0.0);

    let eff_fb_pct = (cand.fb_mult - 1.0) * 100.0;
    let eff_te_pct = (cand.te_frac + cand.bonded_te_frac) * 100.0;

    CardEvalResult {
        card_id: card.id.clone(),
        card_name: card.name.clone(),
        card_type: card.card_type,
        rarity: card.rarity,
        lb: lb.min(4),
        total_score: total_score as f32,
        spec_pct: (cand.p_spec * 100.0) as f32,
        off_pct: (cand.p_off * 100.0) as f32,
        eff_fb_pct: eff_fb_pct as f32,
        eff_te_pct: eff_te_pct as f32,
        turns_to_bond: days_to_bond as f32,
        marginal_stats: [
            marginal_stats[0] as f32,
            marginal_stats[1] as f32,
            marginal_stats[2] as f32,
            marginal_stats[3] as f32,
            marginal_stats[4] as f32,
            marginal_stats[5] as f32,
        ],
        energy_value: energy_value as f32,
        race_sp_gain: race_sp_gain as f32,
        frag_accel_value: frag_accel_value as f32,
        hint_value: hint_value as f32,
        lb_scores: [0.0; 5],
    }
}

pub fn evaluate_card_gm(
    profile: &AppProfile,
    card: &CardInfo,
    lb: u8,
    fixed_deck: &[(CardInfo, u8)],
) -> CardEvalResult {
    let mut res = eval_card_single_lb(profile, card, lb, fixed_deck);
    for l in 0..5u8 {
        res.lb_scores[l as usize] = if l == lb.min(4) {
            res.total_score
        } else {
            eval_card_single_lb(profile, card, l, fixed_deck).total_score
        };
    }
    res
}

/// Evaluates the active 6-slot deck jointly: exact rainbow collision odds + projected career raw & effective stats.
pub fn simulate_deck_gm(profile: &AppProfile) -> DeckProjection {
    let ramonu_skills_career = if profile.unique_is_speed { 5 } else { 4 };
    let mut deck_cards: Vec<(CardInfo, u8, EvalCard, crate::data::CardEventStats)> = Vec::new();

    for (idx, id) in profile.deck.iter().enumerate() {
        if let Some(c) = crate::core::find_card(profile, id) {
            let lb = effective_card_lb(profile, id, idx == 5);
            let (ec, ev) = build_eval_card(&c, lb, 4, ramonu_skills_career);
            deck_cards.push((c, lb, ec, ev));
        }
    }

    // Exact 1+ and 2+ rainbow probabilities per facility (assuming bonded)
    let mut rainbow_1plus_pct = [0.0_f32; 5];
    let mut rainbow_2plus_pct = [0.0_f32; 5];
    for fac in 0..5 {
        let ct = fac_to_card_type(fac);
        let probs: Vec<f64> = deck_cards
            .iter()
            .filter(|(_, _, ec, _)| ec.card_type == ct)
            .map(|(_, _, ec, _)| ec.p_spec)
            .collect();
        if !probs.is_empty() {
            let p0: f64 = probs.iter().map(|p| 1.0 - p).product();
            let mut p1 = 0.0_f64;
            for i in 0..probs.len() {
                let others_miss: f64 = probs
                    .iter()
                    .enumerate()
                    .filter(|(j, _)| *j != i)
                    .map(|(_, p)| 1.0 - p)
                    .product();
                p1 += probs[i] * others_miss;
            }
            rainbow_1plus_pct[fac] = ((1.0 - p0) * 100.0) as f32;
            rainbow_2plus_pct[fac] = ((1.0 - p0 - p1).max(0.0) * 100.0) as f32;
        }
    }

    // Baseline career start + Parent blue sparks + Special races + Goddess/scenario bonuses
    let mut raw = [100.0_f64, 100.0, 100.0, 100.0, 100.0, 120.0];
    for s in 0..5 {
        // Parent blue spark estimate (~21 stats per star total across career start + 2 Aprils)
        raw[s] += profile.parents.blue_stars[s] as f64 * 21.0;
    }

    // Total deck RB & event/init contributions
    let mut total_rb = 0u32;
    let mut net_energy = 100.0_f64 + 120.0; // Initial + 3 Darley Red Wisdom usable energy
    let mut total_deck_score = 0.0_f32;
    let mut slot_scores = Vec::with_capacity(deck_cards.len());

    let pairs: Vec<(CardInfo, u8)> = deck_cards.iter().map(|(c, lb, _, _)| (c.clone(), *lb)).collect();
    for (i, (c, lb, ec, ev)) in deck_cards.iter().enumerate() {
        total_rb += ec.stats.race_bonus as u32;
        let ev_eff = 1.0 + ec.stats.event_eff as f64 / 100.0 + 0.10;
        let ev_rec = 1.0 + ec.stats.event_rec as f64 / 100.0;
        for s in 0..5 {
            raw[s] += ec.stats.init_stats[s] as f64;
        }
        if let UniqueRule::TeamTypeInitStat { per_card } = ec.unique {
            if let Some(fac) = card_type_to_fac(ec.card_type) {
                raw[fac] += per_card as f64 * deck_cards.len() as f64;
            }
        }
        for s in 0..6 {
            raw[s] += ev.stats[s] as f64 * ev_eff;
        }
        net_energy += ev.energy as f64 * ev_rec;

        let fixed: Vec<(CardInfo, u8)> = pairs.iter().enumerate().filter(|(j, _)| *j != i).map(|(_, p)| p.clone()).collect();
        let er = eval_card_single_lb(profile, c, *lb, &fixed);
        total_deck_score += er.total_score;
        slot_scores.push((c.name.clone(), *lb, er.total_score, er.spec_pct));
    }

    // Add career race rewards (GR + WBC + SWBC + Finale + 8 Career Races)
    let gr_wbc_swbc_fin_stat =
        crate::core::race_reward(10, total_rb, true)
        + crate::core::race_reward(15, total_rb, true)
        + crate::core::race_reward(20, total_rb, true)
        + crate::core::race_reward(20, total_rb, true);
    let gr_wbc_swbc_fin_sp =
        crate::core::race_reward(50, total_rb, true)
        + crate::core::race_reward(60, total_rb, true)
        + crate::core::race_reward(70, total_rb, true)
        + crate::core::race_reward(80, total_rb, true);
    for s in 0..5 {
        raw[s] += gr_wbc_swbc_fin_stat as f64 + (8 * crate::core::race_reward(3, total_rb, false)) as f64;
        // Scenario event/Byerley bonus (~35 all stats average across year-ends + finale events)
        raw[s] += 35.0;
    }
    raw[5] += gr_wbc_swbc_fin_sp as f64 + (8 * crate::core::race_reward(45, total_rb, false)) as f64 + 260.0;

    // Distribute 56 training turns proportional to deck specialty weights
    let mut fac_w = [0.22_f64; 5];
    for (_, _, ec, _) in &deck_cards {
        if let Some(fac) = card_type_to_fac(ec.card_type) {
            fac_w[fac] += 0.48 + ec.p_spec * 0.9;
        }
    }
    let w_sum: f64 = fac_w.iter().sum();
    let evals_only: Vec<EvalCard> = deck_cards.iter().map(|(_, _, ec, _)| ec.clone()).collect();
    let total_train_turns = 56.0_f64;

    for fac in 0..5 {
        let turns = total_train_turns * (fac_w[fac] / w_sum);
        let fac_ct = fac_to_card_type(fac);
        let avg_row = &GM_BASE_TRAINING[fac][3]; // Lv4 average facility across career
        let base_cost = GM_BASE_ENERGY[fac][3] as f64;

        // Expected per-turn training gain across all 2^n subsets of deck cards
        let count = 1usize << evals_only.len();
        let mut exp_turn = [0.0_f64; 6];
        let mut subset: Vec<&EvalCard> = Vec::with_capacity(evals_only.len());
        let mut best_gain_scale = 1.0_f64;
        if evals_only.iter().any(|c| c.card_type == fac_ct) {
            // Player selects good turns preferentially (~1.25× average combo boost)
            best_gain_scale = 1.24;
        }
        for mask in 0..count {
            subset.clear();
            let mut prob = 1.0_f64;
            for (j, oc) in evals_only.iter().enumerate() {
                let p_land = if oc.card_type == fac_ct { oc.p_spec } else { oc.p_off };
                if (mask & (1 << j)) != 0 {
                    subset.push(oc);
                    prob *= p_land;
                } else {
                    prob *= 1.0 - p_land;
                }
            }
            let g = calc_combo_gains(avg_row, 2.0, 0.22, 0.2, &profile.growth, fac_ct, &subset, true, None);
            for s in 0..6 {
                exp_turn[s] += g[s] * prob;
            }
            if fac == 4 {
                let wit_r: f64 = subset
                    .iter()
                    .filter(|c| c.card_type == fac_ct)
                    .map(|c| c.stats.wit_rec as f64)
                    .sum();
                net_energy += turns * prob * (5.0 + wit_r);
            }
        }
        if fac != 4 {
            let avg_disc: f64 = evals_only.iter().map(|c| c.stats.energy_disc as f64 / 100.0 * c.p_off).sum();
            net_energy += turns * base_cost * (1.0 - avg_disc.min(0.4)) * 0.85; // -15% avg Red Insight
        }
        for s in 0..6 {
            raw[s] += exp_turn[s] * turns * best_gain_scale;
        }
    }

    let mut projected_raw = [0u32; 6];
    let mut projected_eff = [0u32; 5];
    for s in 0..5 {
        let clamped = raw[s].round().clamp(0.0, GM_CAPS[s] as f64) as u32;
        projected_raw[s] = clamped;
        projected_eff[s] = crate::core::eff_stat(clamped);
    }
    projected_raw[5] = raw[5].round().max(0.0) as u32;

    let deficit = (-net_energy).max(0.0);
    let est_rests = (deficit / 50.0) as f32;

    DeckProjection {
        projected_raw,
        projected_eff,
        rainbow_1plus_pct,
        rainbow_2plus_pct,
        est_rests,
        net_energy: net_energy as f32,
        total_deck_score,
        slot_scores,
    }
}
