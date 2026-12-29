//! Exact Cygames race physics, HP/stamina survival, Wit/Rushed, Stamina Limit Break,
//! Conserve Power, and debuff impact math (sourced from `umamusu.wiki/Game:Mechanics`).

use crate::core::eff_stat;
use crate::data::Style;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GroundCond {
    Firm,
    Good,
    Soft,
    Heavy,
}

impl GroundCond {
    pub const ALL: [GroundCond; 4] = [
        GroundCond::Firm,
        GroundCond::Good,
        GroundCond::Soft,
        GroundCond::Heavy,
    ];

    pub fn label(&self) -> &'static str {
        match self {
            GroundCond::Firm => "Firm",
            GroundCond::Good => "Good",
            GroundCond::Soft => "Soft",
            GroundCond::Heavy => "Heavy",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DistProf {
    S,
    A,
    B,
}

impl DistProf {
    pub const ALL: [DistProf; 3] = [DistProf::S, DistProf::A, DistProf::B];

    pub fn label(&self) -> &'static str {
        match self {
            DistProf::S => "S",
            DistProf::A => "A",
            DistProf::B => "B",
        }
    }

    pub fn spd_coef(&self) -> f64 {
        match self {
            DistProf::S => 1.05,
            DistProf::A => 1.0,
            DistProf::B => 0.9,
        }
    }
}

#[derive(Debug, Clone)]
pub struct RaceSimInput {
    pub dist_m: u32,
    pub is_dirt: bool,
    pub ground: GroundCond,
    pub style: Style,
    pub dist_prof: DistProf,
    pub mood: String,
    pub raw_stats: [u32; 5], // [Spd, Stam, Pow, Guts, Wit]
    pub gold_recs: u8,
    pub white_recs: u8,
    pub has_divine_speed: bool,
    pub has_restraint: bool,
    pub downhill_m: u32,
    pub enemy_murmurs: u8,
    pub enemy_eyes: u8,
    pub enemy_white_hp_debuffs: u8,
    pub enemy_dominators: u8,
    pub enemy_keen_eyes: u8,
    pub enemy_hesitants: u8,
}

#[derive(Debug, Clone)]
pub struct RacePhysicsReport {
    pub base_speed: f64,
    pub max_spurt_speed: f64,
    pub skill_proc_pct: f64,
    pub rushed_chance_pct: f64,
    pub guts_hp_mult: f64,
    pub stam_limit_break_mps: f64,
    pub conserve_power_accel: f64,
    pub max_hp: f64,
    pub hp_avail_after_debuffs: f64,
    pub hp_needed_clean: f64,
    pub hp_needed_rushed: f64,
    pub hp_margin_clean: f64,
    pub hp_margin_rushed_debuffed: f64,
    pub req_stam_clean: u32,
    pub req_stam_rushed: u32,
    pub req_stam_debuffed: u32,
    pub speed_debuff_lengths_lost: f64,
    pub survives_clean: bool,
    pub survives_rushed_and_debuffs: bool,
}

pub fn mood_stat_coef(mood: &str) -> f64 {
    match mood {
        "Great" => 1.04,
        "Good" => 1.02,
        "Normal" => 1.0,
        "Bad" => 0.98,
        "Awful" => 0.96,
        _ => 1.0,
    }
}

/// Exact skill activation check: `max(100 - 9000 / BaseWit, 20)%`.
pub fn wit_skill_proc_pct(base_wit: f64) -> f64 {
    (100.0 - 9000.0 / base_wit.max(1.0)).max(20.0)
}

/// Exact Rushed (Kakari) chance: `(6.5 / log10(0.1 * BaseWit + 1))^2%` (-3% with Restraint).
pub fn rushed_chance_pct(base_wit: f64, has_restraint: bool) -> f64 {
    let denom = (0.1 * base_wit + 1.0).max(1.01).log10();
    let raw = (6.5 / denom).powi(2);
    (raw - if has_restraint { 3.0 } else { 0.0 }).max(0.0)
}

/// Exact Stamina Limit Break speed bonus (raw Stamina > 1200, distances >= 2101m).
pub fn stamina_limit_break_bonus(raw_stam: u32, dist_m: u32) -> f64 {
    if raw_stam <= 1200 || dist_m < 2101 {
        return 0.0;
    }
    let dist_factor = if dist_m < 2201 {
        0.5
    } else if dist_m < 2401 {
        1.0
    } else if dist_m < 2601 {
        1.2
    } else {
        1.5
    };
    ((raw_stam - 1200) as f64).sqrt() * 0.0085 * dist_factor
}

/// Exact Conserve Power/Release acceleration bonus (raw Power > 1200).
pub fn conserve_power_accel_bonus(raw_pow: u32, style: Style, dist_m: u32) -> f64 {
    if raw_pow <= 1200 {
        return 0.0;
    }
    let d_idx = if dist_m <= 1400 {
        0
    } else if dist_m <= 1800 {
        1
    } else if dist_m <= 2400 {
        2
    } else {
        3
    };
    let coef = match style {
        Style::Front => [1.0, 1.0, 1.0, 1.0][d_idx],
        Style::Pace => [0.7, 0.8, 0.8, 0.8][d_idx],
        Style::Late => [0.75, 0.7, 0.875, 1.0][d_idx],
        Style::End => [0.7, 0.75, 0.86, 0.9][d_idx],
    };
    (((raw_pow - 1200) as f64) * 130.0).sqrt() * 0.001 * coef
}

/// Returns `(dist_m, is_dirt, ground, downhill_m)` preset for a target ID.
pub fn course_preset_for_target(target_id: &str) -> (u32, bool, GroundCond, u32) {
    match target_id {
        "cm23" | "debuff_med" => (2000, false, GroundCond::Firm, 400),
        "cm24" | "debuff_long" => (3200, false, GroundCond::Firm, 300),
        "loh1" => (2400, false, GroundCond::Good, 0),
        "cm25" => (1600, false, GroundCond::Firm, 0),
        "loh2" => (1200, false, GroundCond::Firm, 400),
        "cm26" => (1600, true, GroundCond::Firm, 0),
        _ => (2000, false, GroundCond::Firm, 200),
    }
}

fn invert_eff_to_raw(eff_needed: f64) -> u32 {
    let clamped = eff_needed.max(0.0);
    let raw = if clamped <= 1200.0 {
        clamped
    } else {
        1200.0 + (clamped - 1200.0) * 2.0
    };
    raw.ceil() as u32
}

pub fn evaluate_race_physics(inp: &RaceSimInput) -> RacePhysicsReport {
    let dist = inp.dist_m.max(1000) as f64;
    let mood_coef = mood_stat_coef(&inp.mood);

    // Raw stats >1200 are halved before applying mood multiplier.
    let base_spd = eff_stat(inp.raw_stats[0]) as f64 * mood_coef;
    let base_stam = eff_stat(inp.raw_stats[1]) as f64 * mood_coef;
    let base_pow = eff_stat(inp.raw_stats[2]) as f64 * mood_coef;
    let base_guts = eff_stat(inp.raw_stats[3]) as f64 * mood_coef;
    let base_wit = eff_stat(inp.raw_stats[4]) as f64 * mood_coef;

    let ground_spd_mod = match inp.ground {
        GroundCond::Heavy => -50.0,
        _ => 0.0,
    };
    let ground_pow_mod = if inp.is_dirt {
        match inp.ground {
            GroundCond::Firm => -100.0,
            GroundCond::Good => -50.0,
            GroundCond::Soft | GroundCond::Heavy => -100.0,
        }
    } else {
        match inp.ground {
            GroundCond::Firm => 0.0,
            GroundCond::Good | GroundCond::Soft | GroundCond::Heavy => -50.0,
        }
    };
    let ground_hp_coef = if inp.is_dirt {
        match inp.ground {
            GroundCond::Firm | GroundCond::Good => 1.0,
            GroundCond::Soft => 1.01,
            GroundCond::Heavy => 1.02,
        }
    } else {
        match inp.ground {
            GroundCond::Firm | GroundCond::Good => 1.0,
            GroundCond::Soft | GroundCond::Heavy => 1.02,
        }
    };

    let adj_spd = (base_spd + ground_spd_mod).clamp(1.0, 2000.0);
    let adj_stam = base_stam.clamp(1.0, 2000.0);
    let _adj_pow = (base_pow + ground_pow_mod).clamp(1.0, 2000.0);
    let adj_guts = base_guts.clamp(1.0, 2000.0);

    let base_speed = 20.0 - (dist - 2000.0) / 1000.0;
    let (c0, c1, c2, style_hp_coef) = match inp.style {
        Style::Front => (1.0, 0.98, 0.962, 0.95),
        Style::Pace => (0.978, 0.991, 0.975, 0.89),
        Style::Late => (0.93, 0.998, 0.994, 1.0),
        Style::End => (0.931, 1.0, 1.02, 0.995),
    };

    let dist_mod = inp.dist_prof.spd_coef();
    let spd_term = (500.0 * adj_spd).sqrt() * dist_mod * 0.002;
    let guts_spurt = (450.0 * adj_guts).powf(0.597) * 0.0001;
    let stam_limit_break_mps = stamina_limit_break_bonus(inp.raw_stats[1], inp.dist_m);
    let conserve_power_accel = conserve_power_accel_bonus(inp.raw_stats[2], inp.style, inp.dist_m);

    let v0 = base_speed * c0;
    let v1 = base_speed * c1;
    let base_t2 = base_speed * c2 + spd_term;
    let max_spurt_speed = (base_t2 + 0.01 * base_speed) * 1.05 + spd_term + guts_spurt + stam_limit_break_mps;

    let guts_hp_mult = 1.0 + 200.0 / (600.0 * adj_guts).sqrt();
    let max_hp = 0.8 * style_hp_coef * adj_stam + dist;

    let hp_rate = |v: f64| -> f64 {
        20.0 * (v - base_speed + 12.0).powi(2) / 144.0 * ground_hp_coef
    };

    // Phase 0 (Opening Leg: 1/6), Phase 1 (Middle Leg: 1/2), Phase 2+3 (Final Leg + Last Spurt: 1/3)
    let d0 = dist / 6.0;
    let d1 = dist / 2.0;
    let d23 = dist / 3.0;

    let drain0 = (d0 / v0) * hp_rate(v0);

    let dh = (inp.downhill_m as f64).min(d1);
    let downhill_cov = (base_wit / 1200.0).clamp(0.15, 0.85);
    let dh_eff = dh * downhill_cov;
    let drain1 = ((d1 - dh_eff) / v1) * hp_rate(v1) + (dh_eff / v1) * hp_rate(v1) * 0.4;

    let accel_m = 60.0_f64.min(d23);
    let v_acc = 0.5 * (v1 + max_spurt_speed);
    let drain23 = ((accel_m / v_acc) * hp_rate(v_acc)
        + ((d23 - accel_m) / max_spurt_speed) * hp_rate(max_spurt_speed))
        * guts_hp_mult;

    let hp_needed_clean = drain0 + drain1 + drain23;
    let rushed_extra = 0.6 * hp_rate(v1) * 6.0; // ~6s average Rushed at +0.6x extra HP drain
    let hp_needed_rushed = hp_needed_clean + rushed_extra;

    let white_total = inp.white_recs as f64 + if inp.has_divine_speed { 1.0 } else { 0.0 };
    let rec_mult = 1.0 + 0.055 * (inp.gold_recs as f64) + 0.015 * white_total;
    let debuff_hp_frac = 0.03 * ((inp.enemy_murmurs + inp.enemy_eyes) as f64)
        + 0.01 * (inp.enemy_white_hp_debuffs as f64);

    let hp_avail_clean = max_hp * rec_mult;
    let hp_avail_after_debuffs = max_hp * (rec_mult - debuff_hp_frac);

    let solve_req_stam = |need_hp: f64, eff_rec: f64| -> u32 {
        let adj_needed = ((need_hp / eff_rec.max(0.2)) - dist).max(0.0) / (0.8 * style_hp_coef);
        invert_eff_to_raw(adj_needed / mood_coef)
    };

    let req_stam_clean = solve_req_stam(hp_needed_clean, rec_mult);
    let req_stam_rushed = solve_req_stam(hp_needed_rushed, rec_mult);
    let req_stam_debuffed = solve_req_stam(hp_needed_rushed, rec_mult - debuff_hp_frac);

    let dur = 3.0 * (dist / 1000.0);
    let meters_lost = (0.25 * (inp.enemy_dominators as f64)
        + 0.20 * (inp.enemy_keen_eyes as f64)
        + 0.10 * (inp.enemy_hesitants as f64))
        * dur;
    let speed_debuff_lengths_lost = meters_lost / 2.5;

    RacePhysicsReport {
        base_speed,
        max_spurt_speed,
        skill_proc_pct: wit_skill_proc_pct(base_wit),
        rushed_chance_pct: rushed_chance_pct(base_wit, inp.has_restraint),
        guts_hp_mult,
        stam_limit_break_mps,
        conserve_power_accel,
        max_hp,
        hp_avail_after_debuffs,
        hp_needed_clean,
        hp_needed_rushed,
        hp_margin_clean: hp_avail_clean - hp_needed_clean,
        hp_margin_rushed_debuffed: hp_avail_after_debuffs - hp_needed_rushed,
        req_stam_clean,
        req_stam_rushed,
        req_stam_debuffed,
        speed_debuff_lengths_lost,
        survives_clean: hp_avail_clean >= hp_needed_clean,
        survives_rushed_and_debuffs: hp_avail_after_debuffs >= hp_needed_rushed,
    }
}
