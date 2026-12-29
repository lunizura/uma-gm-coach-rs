//! Exact per-LB (0LB..MLB) datamined support card stats sourced from
//! `master.mdb` via Euophrys/umamusume-tierlist, jechto/Tachyons-lab, and GameTora,
//! with verified fixes for conditional/unique effects (Ramonu, Maruzensky, Oguri Wit, 2LB welfares).

use super::{CardInfo, CardType, Rarity};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UniqueRule {
    None,
    /// Mejiro Ramonu (Wit): +4% TE per Speed-increasing skill (max +20% at 5).
    RamonuSpeedSkills,
    /// Maruzensky (Speed): +5% TE per current facility level (max +25% at Lv5).
    FacilityLevelTe { per_lvl: u8 },
    /// Oguri Cap (Wit): +5 initial bond to all deck cards.
    TeamInitBond { per_card: u8 },
    /// Mihono Bourbon (Wit): +10 initial stat matching card type per deck card.
    TeamTypeInitStat { per_card: u8 },
    /// Sirius Symboli (Wit): ramping Friendship Bonus (+3% per rainbow, max +15%).
    SiriusRampFb,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CardLbStats {
    pub fb: u8,
    pub unique_fb: u8,
    pub te: u8,
    pub bonded_te: u8,
    pub mood_eff: u8,
    pub bonded_mood_eff: u8,
    pub sprio: u8,
    pub unique_sprio: u8,
    pub stat_bonus: [u8; 6],
    pub bonded_stat_bonus: [u8; 6],
    pub init_stats: [u8; 5],
    pub init_bond: u8,
    pub race_bonus: u8,
    pub hint_lv: u8,
    pub hint_freq: u8,
    pub wit_rec: u8,
    pub energy_disc: u8,
    pub fail_prot: u8,
    pub event_eff: u8,
    pub event_rec: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CardEventStats {
    pub stats: [i16; 6], // Spd, Stam, Pow, Guts, Wit, SP
    pub energy: i16,
    pub bond: i16,
}

#[derive(Debug, Clone, Copy)]
pub struct CardDatamine {
    pub id: &'static str,
    pub card_id: u32,
    pub unique: UniqueRule,
    pub events: CardEventStats,
    pub lbs: [CardLbStats; 5],
}

pub const CARD_DATAMINE: &[CardDatamine] = &[
    CardDatamine {
        id: "prog",
        card_id: 30137,
        unique: UniqueRule::None,
        events: CardEventStats { stats: [48, 59, 55, 55, 44, 183], energy: 112, bond: 10 },
        lbs: [
            CardLbStats { fb: 15, unique_fb: 10, te: 0, bonded_te: 0, mood_eff: 0, bonded_mood_eff: 15, sprio: 0, unique_sprio: 0, stat_bonus: [1, 0, 1, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 1], init_stats: [0, 0, 25, 0, 0], init_bond: 15, race_bonus: 0, hint_lv: 0, hint_freq: 0, wit_rec: 1, energy_disc: 0, fail_prot: 0, event_eff: 15, event_rec: 20 },
            CardLbStats { fb: 16, unique_fb: 10, te: 0, bonded_te: 0, mood_eff: 0, bonded_mood_eff: 15, sprio: 0, unique_sprio: 0, stat_bonus: [1, 1, 1, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 1], init_stats: [0, 0, 27, 0, 0], init_bond: 16, race_bonus: 0, hint_lv: 0, hint_freq: 0, wit_rec: 1, energy_disc: 0, fail_prot: 0, event_eff: 16, event_rec: 23 },
            CardLbStats { fb: 18, unique_fb: 10, te: 0, bonded_te: 0, mood_eff: 0, bonded_mood_eff: 15, sprio: 0, unique_sprio: 0, stat_bonus: [1, 1, 1, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 1], init_stats: [0, 0, 30, 0, 0], init_bond: 18, race_bonus: 0, hint_lv: 0, hint_freq: 0, wit_rec: 1, energy_disc: 0, fail_prot: 0, event_eff: 18, event_rec: 26 },
            CardLbStats { fb: 20, unique_fb: 10, te: 5, bonded_te: 0, mood_eff: 0, bonded_mood_eff: 15, sprio: 0, unique_sprio: 0, stat_bonus: [1, 1, 1, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 1], init_stats: [0, 0, 32, 0, 0], init_bond: 20, race_bonus: 0, hint_lv: 0, hint_freq: 0, wit_rec: 2, energy_disc: 0, fail_prot: 0, event_eff: 20, event_rec: 30 },
            CardLbStats { fb: 20, unique_fb: 10, te: 10, bonded_te: 0, mood_eff: 0, bonded_mood_eff: 15, sprio: 0, unique_sprio: 0, stat_bonus: [1, 1, 1, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 1], init_stats: [0, 0, 35, 0, 0], init_bond: 20, race_bonus: 0, hint_lv: 0, hint_freq: 0, wit_rec: 2, energy_disc: 0, fail_prot: 0, event_eff: 20, event_rec: 30 },
        ],
    },
    CardDatamine {
        id: "ramonu",
        card_id: 30134,
        unique: UniqueRule::RamonuSpeedSkills,
        events: CardEventStats { stats: [17, 12, 0, 0, 15, 15], energy: 15, bond: 5 },
        lbs: [
            CardLbStats { fb: 25, unique_fb: 0, te: 0, bonded_te: 0, mood_eff: 0, bonded_mood_eff: 0, sprio: 35, unique_sprio: 0, stat_bonus: [0, 0, 0, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 0, 0], init_bond: 15, race_bonus: 1, hint_lv: 2, hint_freq: 40, wit_rec: 3, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 27, unique_fb: 0, te: 0, bonded_te: 0, mood_eff: 0, bonded_mood_eff: 0, sprio: 40, unique_sprio: 0, stat_bonus: [0, 0, 0, 0, 0, 1], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 0, 0], init_bond: 16, race_bonus: 2, hint_lv: 2, hint_freq: 45, wit_rec: 3, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 30, unique_fb: 0, te: 0, bonded_te: 0, mood_eff: 0, bonded_mood_eff: 0, sprio: 45, unique_sprio: 0, stat_bonus: [0, 0, 0, 0, 0, 1], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 0, 0], init_bond: 18, race_bonus: 3, hint_lv: 3, hint_freq: 50, wit_rec: 4, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 32, unique_fb: 0, te: 0, bonded_te: 0, mood_eff: 0, bonded_mood_eff: 0, sprio: 50, unique_sprio: 0, stat_bonus: [0, 0, 0, 0, 1, 1], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 0, 0], init_bond: 20, race_bonus: 5, hint_lv: 3, hint_freq: 55, wit_rec: 4, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 35, unique_fb: 0, te: 0, bonded_te: 0, mood_eff: 0, bonded_mood_eff: 0, sprio: 50, unique_sprio: 0, stat_bonus: [0, 0, 0, 0, 2, 1], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 0, 0], init_bond: 20, race_bonus: 5, hint_lv: 4, hint_freq: 60, wit_rec: 5, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
        ],
    },
    CardDatamine {
        id: "kitasan",
        card_id: 30028,
        unique: UniqueRule::None,
        events: CardEventStats { stats: [12, 0, 12, 0, 2, 10], energy: 0, bond: 5 },
        lbs: [
            CardLbStats { fb: 20, unique_fb: 0, te: 10, bonded_te: 0, mood_eff: 20, bonded_mood_eff: 0, sprio: 0, unique_sprio: 20, stat_bonus: [0, 0, 0, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 0, 0], init_bond: 25, race_bonus: 5, hint_lv: 1, hint_freq: 20, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 21, unique_fb: 0, te: 11, bonded_te: 0, mood_eff: 23, bonded_mood_eff: 0, sprio: 0, unique_sprio: 20, stat_bonus: [0, 0, 1, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 0, 0], init_bond: 27, race_bonus: 5, hint_lv: 1, hint_freq: 23, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 23, unique_fb: 0, te: 13, bonded_te: 0, mood_eff: 26, bonded_mood_eff: 0, sprio: 0, unique_sprio: 20, stat_bonus: [0, 0, 1, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 0, 0], init_bond: 30, race_bonus: 5, hint_lv: 1, hint_freq: 26, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 25, unique_fb: 0, te: 15, bonded_te: 0, mood_eff: 30, bonded_mood_eff: 0, sprio: 40, unique_sprio: 20, stat_bonus: [0, 0, 1, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 0, 0], init_bond: 32, race_bonus: 5, hint_lv: 2, hint_freq: 30, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 25, unique_fb: 0, te: 15, bonded_te: 0, mood_eff: 30, bonded_mood_eff: 0, sprio: 80, unique_sprio: 20, stat_bonus: [0, 0, 1, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 0, 0], init_bond: 35, race_bonus: 5, hint_lv: 2, hint_freq: 30, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
        ],
    },
    CardDatamine {
        id: "tachyon_spd",
        card_id: 30101,
        unique: UniqueRule::None,
        events: CardEventStats { stats: [10, 10, 0, 0, 10, 10], energy: 40, bond: 5 },
        lbs: [
            CardLbStats { fb: 15, unique_fb: 20, te: 5, bonded_te: 0, mood_eff: 0, bonded_mood_eff: 0, sprio: 50, unique_sprio: 0, stat_bonus: [0, 0, 0, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [25, 0, 0, 0, 0], init_bond: 15, race_bonus: 0, hint_lv: 2, hint_freq: 40, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 16, unique_fb: 20, te: 5, bonded_te: 0, mood_eff: 0, bonded_mood_eff: 0, sprio: 57, unique_sprio: 0, stat_bonus: [1, 0, 0, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [27, 0, 0, 0, 0], init_bond: 16, race_bonus: 0, hint_lv: 2, hint_freq: 42, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 18, unique_fb: 20, te: 5, bonded_te: 0, mood_eff: 0, bonded_mood_eff: 0, sprio: 65, unique_sprio: 0, stat_bonus: [1, 0, 0, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [30, 0, 0, 0, 0], init_bond: 18, race_bonus: 0, hint_lv: 2, hint_freq: 45, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 20, unique_fb: 20, te: 5, bonded_te: 0, mood_eff: 0, bonded_mood_eff: 0, sprio: 72, unique_sprio: 0, stat_bonus: [1, 0, 0, 0, 0, 1], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [32, 0, 0, 0, 0], init_bond: 20, race_bonus: 0, hint_lv: 2, hint_freq: 47, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 20, unique_fb: 20, te: 5, bonded_te: 0, mood_eff: 0, bonded_mood_eff: 0, sprio: 80, unique_sprio: 0, stat_bonus: [1, 0, 0, 0, 0, 2], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [35, 0, 0, 0, 0], init_bond: 20, race_bonus: 0, hint_lv: 3, hint_freq: 50, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
        ],
    },
    CardDatamine {
        id: "maruzensky_spd",
        card_id: 30107,
        unique: UniqueRule::FacilityLevelTe { per_lvl: 5 },
        events: CardEventStats { stats: [60, 0, 5, 0, 15, 0], energy: 0, bond: 15 },
        lbs: [
            CardLbStats { fb: 20, unique_fb: 0, te: 0, bonded_te: 0, mood_eff: 0, bonded_mood_eff: 0, sprio: 20, unique_sprio: 0, stat_bonus: [1, 0, 0, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 0, 0], init_bond: 25, race_bonus: 1, hint_lv: 1, hint_freq: 20, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 21, unique_fb: 0, te: 0, bonded_te: 0, mood_eff: 0, bonded_mood_eff: 0, sprio: 25, unique_sprio: 0, stat_bonus: [1, 0, 1, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 0, 0], init_bond: 26, race_bonus: 2, hint_lv: 1, hint_freq: 23, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 23, unique_fb: 0, te: 0, bonded_te: 0, mood_eff: 0, bonded_mood_eff: 0, sprio: 30, unique_sprio: 0, stat_bonus: [1, 0, 1, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 0, 0], init_bond: 27, race_bonus: 3, hint_lv: 1, hint_freq: 26, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 25, unique_fb: 0, te: 0, bonded_te: 0, mood_eff: 15, bonded_mood_eff: 0, sprio: 35, unique_sprio: 0, stat_bonus: [1, 0, 1, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 0, 0], init_bond: 28, race_bonus: 5, hint_lv: 2, hint_freq: 30, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 25, unique_fb: 0, te: 0, bonded_te: 0, mood_eff: 30, bonded_mood_eff: 0, sprio: 35, unique_sprio: 0, stat_bonus: [1, 0, 1, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 0, 0], init_bond: 30, race_bonus: 5, hint_lv: 2, hint_freq: 30, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
        ],
    },
    CardDatamine {
        id: "fuku_spd",
        card_id: 30078,
        unique: UniqueRule::None,
        events: CardEventStats { stats: [21, 21, 21, 21, 21, 0], energy: 7, bond: 7 },
        lbs: [
            CardLbStats { fb: 15, unique_fb: 0, te: 0, bonded_te: 0, mood_eff: 35, bonded_mood_eff: 0, sprio: 0, unique_sprio: 0, stat_bonus: [0, 0, 0, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [10, 10, 10, 10, 10], init_bond: 15, race_bonus: 0, hint_lv: 0, hint_freq: 0, wit_rec: 0, energy_disc: 5, fail_prot: 10, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 16, unique_fb: 0, te: 5, bonded_te: 0, mood_eff: 38, bonded_mood_eff: 0, sprio: 0, unique_sprio: 0, stat_bonus: [0, 0, 0, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [15, 15, 15, 15, 15], init_bond: 16, race_bonus: 0, hint_lv: 0, hint_freq: 0, wit_rec: 0, energy_disc: 6, fail_prot: 10, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 18, unique_fb: 0, te: 10, bonded_te: 0, mood_eff: 41, bonded_mood_eff: 0, sprio: 0, unique_sprio: 0, stat_bonus: [0, 0, 0, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [20, 20, 20, 20, 20], init_bond: 18, race_bonus: 0, hint_lv: 0, hint_freq: 0, wit_rec: 0, energy_disc: 8, fail_prot: 10, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 20, unique_fb: 0, te: 10, bonded_te: 0, mood_eff: 45, bonded_mood_eff: 0, sprio: 0, unique_sprio: 0, stat_bonus: [0, 0, 0, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [25, 25, 25, 25, 25], init_bond: 20, race_bonus: 5, hint_lv: 0, hint_freq: 0, wit_rec: 0, energy_disc: 10, fail_prot: 10, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 20, unique_fb: 0, te: 10, bonded_te: 0, mood_eff: 45, bonded_mood_eff: 0, sprio: 0, unique_sprio: 0, stat_bonus: [0, 0, 0, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [30, 30, 30, 30, 30], init_bond: 20, race_bonus: 10, hint_lv: 0, hint_freq: 0, wit_rec: 0, energy_disc: 10, fail_prot: 10, event_eff: 0, event_rec: 0 },
        ],
    },
    CardDatamine {
        id: "eishin_spd",
        card_id: 30122,
        unique: UniqueRule::None,
        events: CardEventStats { stats: [5, 0, 10, 0, 0, 50], energy: 15, bond: 5 },
        lbs: [
            CardLbStats { fb: 15, unique_fb: 0, te: 5, bonded_te: 0, mood_eff: 0, bonded_mood_eff: 0, sprio: 50, unique_sprio: 0, stat_bonus: [0, 0, 0, 0, 0, 0], bonded_stat_bonus: [0, 0, 1, 0, 0, 1], init_stats: [15, 0, 15, 0, 0], init_bond: 25, race_bonus: 0, hint_lv: 2, hint_freq: 30, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 16, unique_fb: 0, te: 6, bonded_te: 0, mood_eff: 0, bonded_mood_eff: 0, sprio: 53, unique_sprio: 0, stat_bonus: [0, 0, 1, 0, 0, 0], bonded_stat_bonus: [0, 0, 1, 0, 0, 1], init_stats: [16, 0, 16, 0, 0], init_bond: 26, race_bonus: 0, hint_lv: 2, hint_freq: 33, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 18, unique_fb: 0, te: 8, bonded_te: 0, mood_eff: 0, bonded_mood_eff: 0, sprio: 57, unique_sprio: 0, stat_bonus: [0, 0, 1, 0, 0, 0], bonded_stat_bonus: [0, 0, 1, 0, 0, 1], init_stats: [18, 0, 18, 0, 0], init_bond: 27, race_bonus: 0, hint_lv: 2, hint_freq: 36, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 20, unique_fb: 0, te: 10, bonded_te: 0, mood_eff: 0, bonded_mood_eff: 0, sprio: 61, unique_sprio: 0, stat_bonus: [1, 0, 1, 0, 0, 0], bonded_stat_bonus: [0, 0, 1, 0, 0, 1], init_stats: [20, 0, 20, 0, 0], init_bond: 28, race_bonus: 0, hint_lv: 2, hint_freq: 40, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 20, unique_fb: 0, te: 10, bonded_te: 0, mood_eff: 0, bonded_mood_eff: 0, sprio: 65, unique_sprio: 0, stat_bonus: [2, 0, 1, 0, 0, 0], bonded_stat_bonus: [0, 0, 1, 0, 0, 1], init_stats: [20, 0, 20, 0, 0], init_bond: 30, race_bonus: 0, hint_lv: 2, hint_freq: 40, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
        ],
    },
    CardDatamine {
        id: "marvelous_spd",
        card_id: 30131,
        unique: UniqueRule::None,
        events: CardEventStats { stats: [17, 17, 17, 7, 7, 0], energy: 10, bond: 5 },
        lbs: [
            CardLbStats { fb: 20, unique_fb: 0, te: 0, bonded_te: 15, mood_eff: 0, bonded_mood_eff: 0, sprio: 50, unique_sprio: 0, stat_bonus: [1, 0, 1, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 0, 0], init_bond: 15, race_bonus: 1, hint_lv: 2, hint_freq: 40, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 21, unique_fb: 0, te: 0, bonded_te: 15, mood_eff: 0, bonded_mood_eff: 0, sprio: 53, unique_sprio: 0, stat_bonus: [1, 0, 1, 0, 0, 1], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 0, 0], init_bond: 16, race_bonus: 2, hint_lv: 2, hint_freq: 42, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 23, unique_fb: 0, te: 0, bonded_te: 15, mood_eff: 0, bonded_mood_eff: 0, sprio: 57, unique_sprio: 0, stat_bonus: [1, 0, 1, 0, 0, 1], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 0, 0], init_bond: 18, race_bonus: 3, hint_lv: 2, hint_freq: 45, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 25, unique_fb: 0, te: 0, bonded_te: 15, mood_eff: 15, bonded_mood_eff: 0, sprio: 61, unique_sprio: 0, stat_bonus: [1, 0, 1, 0, 0, 1], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 0, 0], init_bond: 20, race_bonus: 5, hint_lv: 2, hint_freq: 47, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 25, unique_fb: 0, te: 0, bonded_te: 15, mood_eff: 30, bonded_mood_eff: 0, sprio: 65, unique_sprio: 0, stat_bonus: [1, 0, 1, 0, 0, 1], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 0, 0], init_bond: 20, race_bonus: 5, hint_lv: 3, hint_freq: 50, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
        ],
    },
    CardDatamine {
        id: "pocket_spd",
        card_id: 30147,
        unique: UniqueRule::None,
        events: CardEventStats { stats: [45, 25, 0, 0, 0, 0], energy: 0, bond: 15 },
        lbs: [
            CardLbStats { fb: 25, unique_fb: 0, te: 0, bonded_te: 0, mood_eff: 0, bonded_mood_eff: 0, sprio: 50, unique_sprio: 0, stat_bonus: [0, 0, 0, 0, 0, 1], bonded_stat_bonus: [3, 0, 0, 0, 0, 0], init_stats: [0, 0, 25, 0, 0], init_bond: 25, race_bonus: 5, hint_lv: 1, hint_freq: 30, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 26, unique_fb: 0, te: 0, bonded_te: 0, mood_eff: 0, bonded_mood_eff: 0, sprio: 53, unique_sprio: 0, stat_bonus: [0, 0, 1, 0, 0, 1], bonded_stat_bonus: [3, 0, 0, 0, 0, 0], init_stats: [0, 0, 27, 0, 0], init_bond: 26, race_bonus: 6, hint_lv: 1, hint_freq: 33, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 27, unique_fb: 0, te: 0, bonded_te: 0, mood_eff: 0, bonded_mood_eff: 0, sprio: 57, unique_sprio: 0, stat_bonus: [0, 0, 1, 0, 0, 1], bonded_stat_bonus: [3, 0, 0, 0, 0, 0], init_stats: [0, 0, 30, 0, 0], init_bond: 27, race_bonus: 7, hint_lv: 1, hint_freq: 36, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 28, unique_fb: 0, te: 5, bonded_te: 0, mood_eff: 0, bonded_mood_eff: 0, sprio: 61, unique_sprio: 0, stat_bonus: [0, 0, 1, 0, 0, 1], bonded_stat_bonus: [3, 0, 0, 0, 0, 0], init_stats: [0, 0, 32, 0, 0], init_bond: 28, race_bonus: 8, hint_lv: 2, hint_freq: 40, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 30, unique_fb: 0, te: 10, bonded_te: 0, mood_eff: 0, bonded_mood_eff: 0, sprio: 65, unique_sprio: 0, stat_bonus: [0, 0, 1, 0, 0, 1], bonded_stat_bonus: [3, 0, 0, 0, 0, 0], init_stats: [0, 0, 35, 0, 0], init_bond: 30, race_bonus: 10, hint_lv: 2, hint_freq: 40, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
        ],
    },
    CardDatamine {
        id: "sweep_sr",
        card_id: 20023,
        unique: UniqueRule::None,
        events: CardEventStats { stats: [15, 0, 0, 0, 0, 0], energy: 30, bond: 5 },
        lbs: [
            CardLbStats { fb: 25, unique_fb: 0, te: 5, bonded_te: 0, mood_eff: 30, bonded_mood_eff: 0, sprio: 35, unique_sprio: 0, stat_bonus: [0, 0, 0, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 0, 0], init_bond: 20, race_bonus: 5, hint_lv: 0, hint_freq: 20, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 26, unique_fb: 0, te: 6, bonded_te: 0, mood_eff: 32, bonded_mood_eff: 0, sprio: 38, unique_sprio: 0, stat_bonus: [0, 0, 0, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 0, 0], init_bond: 21, race_bonus: 5, hint_lv: 0, hint_freq: 20, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 27, unique_fb: 0, te: 8, bonded_te: 0, mood_eff: 35, bonded_mood_eff: 0, sprio: 42, unique_sprio: 0, stat_bonus: [0, 0, 0, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 0, 0], init_bond: 22, race_bonus: 5, hint_lv: 0, hint_freq: 20, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 28, unique_fb: 0, te: 10, bonded_te: 0, mood_eff: 37, bonded_mood_eff: 0, sprio: 46, unique_sprio: 0, stat_bonus: [0, 0, 0, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 0, 0], init_bond: 23, race_bonus: 5, hint_lv: 0, hint_freq: 20, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 30, unique_fb: 0, te: 10, bonded_te: 0, mood_eff: 40, bonded_mood_eff: 0, sprio: 50, unique_sprio: 0, stat_bonus: [0, 0, 0, 0, 0, 1], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 0, 0], init_bond: 25, race_bonus: 5, hint_lv: 0, hint_freq: 20, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
        ],
    },
    CardDatamine {
        id: "shinko_sr",
        card_id: 20031,
        unique: UniqueRule::None,
        events: CardEventStats { stats: [20, 0, 0, 0, 0, 0], energy: 15, bond: 5 },
        lbs: [
            CardLbStats { fb: 20, unique_fb: 10, te: 0, bonded_te: 0, mood_eff: 20, bonded_mood_eff: 0, sprio: 20, unique_sprio: 0, stat_bonus: [0, 0, 0, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [20, 0, 0, 0, 0], init_bond: 15, race_bonus: 5, hint_lv: 0, hint_freq: 0, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 21, unique_fb: 10, te: 1, bonded_te: 0, mood_eff: 23, bonded_mood_eff: 0, sprio: 25, unique_sprio: 0, stat_bonus: [0, 0, 0, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [21, 0, 0, 0, 0], init_bond: 15, race_bonus: 6, hint_lv: 0, hint_freq: 0, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 22, unique_fb: 10, te: 3, bonded_te: 0, mood_eff: 26, bonded_mood_eff: 0, sprio: 30, unique_sprio: 0, stat_bonus: [0, 0, 0, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [22, 0, 0, 0, 0], init_bond: 15, race_bonus: 7, hint_lv: 0, hint_freq: 0, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 23, unique_fb: 10, te: 5, bonded_te: 0, mood_eff: 30, bonded_mood_eff: 0, sprio: 35, unique_sprio: 0, stat_bonus: [0, 0, 0, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [23, 0, 0, 0, 0], init_bond: 15, race_bonus: 8, hint_lv: 0, hint_freq: 0, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 25, unique_fb: 10, te: 5, bonded_te: 0, mood_eff: 30, bonded_mood_eff: 0, sprio: 35, unique_sprio: 0, stat_bonus: [1, 0, 0, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [25, 0, 0, 0, 0], init_bond: 15, race_bonus: 10, hint_lv: 0, hint_freq: 0, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
        ],
    },
    CardDatamine {
        id: "pocket_sr",
        card_id: 20056,
        unique: UniqueRule::None,
        events: CardEventStats { stats: [7, 0, 7, 0, 0, 20], energy: 0, bond: 5 },
        lbs: [
            CardLbStats { fb: 20, unique_fb: 10, te: 0, bonded_te: 0, mood_eff: 0, bonded_mood_eff: 0, sprio: 20, unique_sprio: 0, stat_bonus: [0, 0, 0, 0, 0, 1], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 0, 0], init_bond: 25, race_bonus: 1, hint_lv: 1, hint_freq: 20, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 21, unique_fb: 10, te: 0, bonded_te: 0, mood_eff: 10, bonded_mood_eff: 0, sprio: 25, unique_sprio: 0, stat_bonus: [0, 0, 0, 0, 0, 1], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 0, 0], init_bond: 26, race_bonus: 2, hint_lv: 1, hint_freq: 23, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 22, unique_fb: 10, te: 0, bonded_te: 0, mood_eff: 15, bonded_mood_eff: 0, sprio: 30, unique_sprio: 0, stat_bonus: [0, 0, 0, 0, 0, 1], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 0, 0], init_bond: 27, race_bonus: 3, hint_lv: 1, hint_freq: 26, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 23, unique_fb: 10, te: 0, bonded_te: 0, mood_eff: 20, bonded_mood_eff: 0, sprio: 35, unique_sprio: 0, stat_bonus: [0, 0, 0, 0, 0, 1], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 0, 0], init_bond: 28, race_bonus: 5, hint_lv: 2, hint_freq: 30, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 25, unique_fb: 10, te: 0, bonded_te: 0, mood_eff: 20, bonded_mood_eff: 0, sprio: 35, unique_sprio: 0, stat_bonus: [0, 0, 1, 0, 0, 1], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 0, 0], init_bond: 30, race_bonus: 5, hint_lv: 2, hint_freq: 30, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
        ],
    },
    CardDatamine {
        id: "katsuragi",
        card_id: 30135,
        unique: UniqueRule::None,
        events: CardEventStats { stats: [20, 0, 0, 10, 0, 0], energy: 20, bond: 5 },
        lbs: [
            CardLbStats { fb: 20, unique_fb: 0, te: 0, bonded_te: 0, mood_eff: 0, bonded_mood_eff: 0, sprio: 20, unique_sprio: 0, stat_bonus: [0, 0, 0, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 0, 0], init_bond: 15, race_bonus: 1, hint_lv: 1, hint_freq: 20, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 21, unique_fb: 0, te: 0, bonded_te: 0, mood_eff: 0, bonded_mood_eff: 0, sprio: 25, unique_sprio: 0, stat_bonus: [0, 0, 0, 0, 0, 1], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 0, 0], init_bond: 16, race_bonus: 2, hint_lv: 1, hint_freq: 20, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 23, unique_fb: 0, te: 0, bonded_te: 0, mood_eff: 0, bonded_mood_eff: 0, sprio: 30, unique_sprio: 0, stat_bonus: [0, 0, 0, 0, 0, 1], bonded_stat_bonus: [2, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 0, 0], init_bond: 18, race_bonus: 3, hint_lv: 1, hint_freq: 20, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 25, unique_fb: 0, te: 0, bonded_te: 0, mood_eff: 15, bonded_mood_eff: 0, sprio: 35, unique_sprio: 0, stat_bonus: [0, 0, 0, 0, 0, 1], bonded_stat_bonus: [2, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 0, 0], init_bond: 20, race_bonus: 5, hint_lv: 1, hint_freq: 20, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 25, unique_fb: 0, te: 0, bonded_te: 0, mood_eff: 30, bonded_mood_eff: 0, sprio: 35, unique_sprio: 0, stat_bonus: [0, 0, 0, 0, 0, 1], bonded_stat_bonus: [2, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 0, 0], init_bond: 20, race_bonus: 5, hint_lv: 1, hint_freq: 20, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
        ],
    },
    CardDatamine {
        id: "finemo",
        card_id: 30010,
        unique: UniqueRule::None,
        events: CardEventStats { stats: [0, 0, 0, 5, 15, -10], energy: 45, bond: 5 },
        lbs: [
            CardLbStats { fb: 20, unique_fb: 10, te: 10, bonded_te: 0, mood_eff: 0, bonded_mood_eff: 0, sprio: 20, unique_sprio: 0, stat_bonus: [0, 0, 0, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 0, 25], init_bond: 15, race_bonus: 5, hint_lv: 0, hint_freq: 0, wit_rec: 3, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 21, unique_fb: 10, te: 11, bonded_te: 0, mood_eff: 0, bonded_mood_eff: 0, sprio: 25, unique_sprio: 0, stat_bonus: [0, 0, 0, 0, 1, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 0, 27], init_bond: 15, race_bonus: 6, hint_lv: 0, hint_freq: 0, wit_rec: 3, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 23, unique_fb: 10, te: 12, bonded_te: 0, mood_eff: 0, bonded_mood_eff: 0, sprio: 30, unique_sprio: 0, stat_bonus: [0, 0, 0, 0, 1, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 0, 30], init_bond: 15, race_bonus: 7, hint_lv: 0, hint_freq: 0, wit_rec: 4, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 25, unique_fb: 10, te: 13, bonded_te: 0, mood_eff: 15, bonded_mood_eff: 0, sprio: 35, unique_sprio: 0, stat_bonus: [0, 0, 0, 0, 1, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 0, 32], init_bond: 15, race_bonus: 8, hint_lv: 0, hint_freq: 0, wit_rec: 4, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 25, unique_fb: 10, te: 15, bonded_te: 0, mood_eff: 30, bonded_mood_eff: 0, sprio: 35, unique_sprio: 0, stat_bonus: [0, 0, 0, 0, 1, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 0, 35], init_bond: 15, race_bonus: 10, hint_lv: 0, hint_freq: 0, wit_rec: 5, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
        ],
    },
    CardDatamine {
        id: "mr_cb",
        card_id: 30097,
        unique: UniqueRule::None,
        events: CardEventStats { stats: [0, 0, 10, 0, 30, 20], energy: 10, bond: 5 },
        lbs: [
            CardLbStats { fb: 25, unique_fb: 0, te: 5, bonded_te: 0, mood_eff: 0, bonded_mood_eff: 0, sprio: 35, unique_sprio: 0, stat_bonus: [1, 0, 0, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 1, 1], init_stats: [0, 0, 0, 0, 0], init_bond: 15, race_bonus: 5, hint_lv: 2, hint_freq: 30, wit_rec: 3, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 26, unique_fb: 0, te: 5, bonded_te: 0, mood_eff: 0, bonded_mood_eff: 0, sprio: 40, unique_sprio: 0, stat_bonus: [1, 0, 0, 0, 1, 0], bonded_stat_bonus: [0, 0, 0, 0, 1, 1], init_stats: [0, 0, 0, 0, 0], init_bond: 16, race_bonus: 5, hint_lv: 2, hint_freq: 33, wit_rec: 3, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 27, unique_fb: 0, te: 5, bonded_te: 0, mood_eff: 0, bonded_mood_eff: 0, sprio: 45, unique_sprio: 0, stat_bonus: [1, 0, 0, 0, 1, 0], bonded_stat_bonus: [0, 0, 0, 0, 1, 1], init_stats: [0, 0, 0, 0, 0], init_bond: 18, race_bonus: 5, hint_lv: 2, hint_freq: 36, wit_rec: 4, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 28, unique_fb: 0, te: 5, bonded_te: 0, mood_eff: 15, bonded_mood_eff: 0, sprio: 50, unique_sprio: 0, stat_bonus: [1, 0, 0, 0, 1, 0], bonded_stat_bonus: [0, 0, 0, 0, 1, 1], init_stats: [0, 0, 0, 0, 0], init_bond: 20, race_bonus: 5, hint_lv: 2, hint_freq: 40, wit_rec: 4, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 30, unique_fb: 0, te: 5, bonded_te: 0, mood_eff: 30, bonded_mood_eff: 0, sprio: 50, unique_sprio: 0, stat_bonus: [1, 0, 0, 0, 1, 0], bonded_stat_bonus: [0, 0, 0, 0, 1, 1], init_stats: [0, 0, 0, 0, 0], init_bond: 20, race_bonus: 5, hint_lv: 2, hint_freq: 40, wit_rec: 5, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
        ],
    },
    CardDatamine {
        id: "oguri_wit",
        card_id: 30146,
        unique: UniqueRule::TeamInitBond { per_card: 5 },
        events: CardEventStats { stats: [20, 0, 0, 0, 10, 30], energy: 50, bond: 5 },
        lbs: [
            CardLbStats { fb: 25, unique_fb: 0, te: 5, bonded_te: 0, mood_eff: 0, bonded_mood_eff: 0, sprio: 35, unique_sprio: 0, stat_bonus: [0, 0, 0, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 0, 0], init_bond: 10, race_bonus: 1, hint_lv: 1, hint_freq: 20, wit_rec: 3, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 27, unique_fb: 0, te: 6, bonded_te: 0, mood_eff: 0, bonded_mood_eff: 0, sprio: 40, unique_sprio: 0, stat_bonus: [1, 0, 0, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 0, 0], init_bond: 11, race_bonus: 2, hint_lv: 1, hint_freq: 23, wit_rec: 3, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 30, unique_fb: 0, te: 8, bonded_te: 0, mood_eff: 0, bonded_mood_eff: 0, sprio: 45, unique_sprio: 0, stat_bonus: [1, 0, 0, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 0, 0], init_bond: 13, race_bonus: 3, hint_lv: 1, hint_freq: 26, wit_rec: 4, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 32, unique_fb: 0, te: 10, bonded_te: 0, mood_eff: 0, bonded_mood_eff: 0, sprio: 50, unique_sprio: 0, stat_bonus: [1, 0, 0, 0, 1, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 0, 0], init_bond: 15, race_bonus: 5, hint_lv: 2, hint_freq: 30, wit_rec: 4, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 35, unique_fb: 0, te: 10, bonded_te: 0, mood_eff: 0, bonded_mood_eff: 0, sprio: 50, unique_sprio: 0, stat_bonus: [1, 0, 0, 0, 2, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 0, 0], init_bond: 15, race_bonus: 5, hint_lv: 2, hint_freq: 30, wit_rec: 5, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
        ],
    },
    CardDatamine {
        id: "sirius_wit",
        card_id: 30091,
        unique: UniqueRule::SiriusRampFb,
        events: CardEventStats { stats: [10, 0, 0, 0, 40, 15], energy: 0, bond: 5 },
        lbs: [
            CardLbStats { fb: 15, unique_fb: 0, te: 0, bonded_te: 0, mood_eff: 40, bonded_mood_eff: 0, sprio: 35, unique_sprio: 0, stat_bonus: [1, 0, 0, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 0, 0], init_bond: 10, race_bonus: 0, hint_lv: 1, hint_freq: 10, wit_rec: 3, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 16, unique_fb: 0, te: 0, bonded_te: 0, mood_eff: 45, bonded_mood_eff: 0, sprio: 40, unique_sprio: 0, stat_bonus: [1, 0, 0, 0, 1, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 0, 0], init_bond: 11, race_bonus: 0, hint_lv: 1, hint_freq: 10, wit_rec: 3, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 18, unique_fb: 0, te: 0, bonded_te: 0, mood_eff: 50, bonded_mood_eff: 0, sprio: 45, unique_sprio: 0, stat_bonus: [1, 0, 0, 0, 1, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 0, 0], init_bond: 13, race_bonus: 0, hint_lv: 1, hint_freq: 10, wit_rec: 4, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 20, unique_fb: 0, te: 0, bonded_te: 0, mood_eff: 55, bonded_mood_eff: 0, sprio: 50, unique_sprio: 0, stat_bonus: [1, 0, 0, 0, 1, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 0, 0], init_bond: 15, race_bonus: 5, hint_lv: 1, hint_freq: 10, wit_rec: 4, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 20, unique_fb: 0, te: 0, bonded_te: 0, mood_eff: 60, bonded_mood_eff: 0, sprio: 50, unique_sprio: 0, stat_bonus: [1, 0, 0, 0, 1, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 0, 0], init_bond: 15, race_bonus: 10, hint_lv: 1, hint_freq: 10, wit_rec: 5, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
        ],
    },
    CardDatamine {
        id: "bourbon_wit",
        card_id: 30141,
        unique: UniqueRule::TeamTypeInitStat { per_card: 10 },
        events: CardEventStats { stats: [10, 0, 10, 0, 30, 10], energy: 10, bond: 10 },
        lbs: [
            CardLbStats { fb: 25, unique_fb: 0, te: 10, bonded_te: 0, mood_eff: 0, bonded_mood_eff: 0, sprio: 50, unique_sprio: 0, stat_bonus: [0, 0, 0, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 0, 0], init_bond: 25, race_bonus: 0, hint_lv: 1, hint_freq: 30, wit_rec: 3, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 26, unique_fb: 0, te: 11, bonded_te: 0, mood_eff: 0, bonded_mood_eff: 0, sprio: 53, unique_sprio: 0, stat_bonus: [1, 0, 0, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 0, 0], init_bond: 26, race_bonus: 0, hint_lv: 1, hint_freq: 33, wit_rec: 3, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 27, unique_fb: 0, te: 12, bonded_te: 0, mood_eff: 0, bonded_mood_eff: 0, sprio: 57, unique_sprio: 0, stat_bonus: [1, 0, 0, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 0, 0], init_bond: 27, race_bonus: 0, hint_lv: 1, hint_freq: 36, wit_rec: 4, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 28, unique_fb: 0, te: 13, bonded_te: 0, mood_eff: 0, bonded_mood_eff: 0, sprio: 61, unique_sprio: 0, stat_bonus: [1, 0, 0, 0, 1, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 0, 0], init_bond: 28, race_bonus: 0, hint_lv: 2, hint_freq: 40, wit_rec: 4, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 30, unique_fb: 0, te: 15, bonded_te: 0, mood_eff: 0, bonded_mood_eff: 0, sprio: 65, unique_sprio: 0, stat_bonus: [1, 0, 0, 0, 2, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 0, 0], init_bond: 30, race_bonus: 0, hint_lv: 2, hint_freq: 40, wit_rec: 5, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
        ],
    },
    CardDatamine {
        id: "daiwa_wit_sr",
        card_id: 20002,
        unique: UniqueRule::None,
        events: CardEventStats { stats: [0, 0, 0, 0, 15, 15], energy: 0, bond: 5 },
        lbs: [
            CardLbStats { fb: 25, unique_fb: 0, te: 0, bonded_te: 0, mood_eff: 45, bonded_mood_eff: 0, sprio: 35, unique_sprio: 0, stat_bonus: [0, 0, 0, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 0, 0], init_bond: 35, race_bonus: 5, hint_lv: 0, hint_freq: 0, wit_rec: 3, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 26, unique_fb: 0, te: 0, bonded_te: 0, mood_eff: 47, bonded_mood_eff: 0, sprio: 38, unique_sprio: 0, stat_bonus: [0, 0, 0, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 0, 0], init_bond: 36, race_bonus: 5, hint_lv: 1, hint_freq: 20, wit_rec: 3, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 27, unique_fb: 0, te: 0, bonded_te: 0, mood_eff: 50, bonded_mood_eff: 0, sprio: 42, unique_sprio: 0, stat_bonus: [0, 0, 0, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 0, 0], init_bond: 37, race_bonus: 5, hint_lv: 1, hint_freq: 25, wit_rec: 3, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 28, unique_fb: 0, te: 0, bonded_te: 0, mood_eff: 52, bonded_mood_eff: 0, sprio: 46, unique_sprio: 0, stat_bonus: [0, 0, 0, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 0, 0], init_bond: 38, race_bonus: 5, hint_lv: 2, hint_freq: 30, wit_rec: 3, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 30, unique_fb: 0, te: 0, bonded_te: 0, mood_eff: 55, bonded_mood_eff: 0, sprio: 50, unique_sprio: 0, stat_bonus: [0, 0, 0, 0, 1, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 0, 0], init_bond: 40, race_bonus: 5, hint_lv: 2, hint_freq: 30, wit_rec: 4, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
        ],
    },
    CardDatamine {
        id: "marvelous_wit_sr",
        card_id: 20015,
        unique: UniqueRule::None,
        events: CardEventStats { stats: [0, 0, 0, 20, 20, 0], energy: 0, bond: 0 },
        lbs: [
            CardLbStats { fb: 15, unique_fb: 0, te: 0, bonded_te: 0, mood_eff: 45, bonded_mood_eff: 0, sprio: 35, unique_sprio: 0, stat_bonus: [0, 0, 0, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 0, 35], init_bond: 20, race_bonus: 5, hint_lv: 0, hint_freq: 0, wit_rec: 3, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 16, unique_fb: 0, te: 0, bonded_te: 0, mood_eff: 47, bonded_mood_eff: 0, sprio: 38, unique_sprio: 0, stat_bonus: [0, 0, 0, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 0, 36], init_bond: 21, race_bonus: 6, hint_lv: 1, hint_freq: 20, wit_rec: 3, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 18, unique_fb: 0, te: 0, bonded_te: 0, mood_eff: 50, bonded_mood_eff: 0, sprio: 42, unique_sprio: 0, stat_bonus: [0, 0, 0, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 0, 38], init_bond: 22, race_bonus: 7, hint_lv: 1, hint_freq: 25, wit_rec: 3, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 20, unique_fb: 0, te: 0, bonded_te: 0, mood_eff: 52, bonded_mood_eff: 0, sprio: 46, unique_sprio: 0, stat_bonus: [0, 0, 0, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 0, 40], init_bond: 23, race_bonus: 8, hint_lv: 2, hint_freq: 30, wit_rec: 3, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 20, unique_fb: 0, te: 0, bonded_te: 0, mood_eff: 55, bonded_mood_eff: 0, sprio: 50, unique_sprio: 0, stat_bonus: [0, 0, 0, 0, 1, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 0, 40], init_bond: 25, race_bonus: 10, hint_lv: 2, hint_freq: 30, wit_rec: 4, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
        ],
    },
    CardDatamine {
        id: "fuku_wit_sr",
        card_id: 20016,
        unique: UniqueRule::None,
        events: CardEventStats { stats: [0, 0, 0, 0, 0, 5], energy: 60, bond: 5 },
        lbs: [
            CardLbStats { fb: 15, unique_fb: 10, te: 0, bonded_te: 0, mood_eff: 40, bonded_mood_eff: 0, sprio: 20, unique_sprio: 0, stat_bonus: [0, 0, 0, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 0, 0], init_bond: 35, race_bonus: 0, hint_lv: 2, hint_freq: 30, wit_rec: 3, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 16, unique_fb: 10, te: 1, bonded_te: 0, mood_eff: 42, bonded_mood_eff: 0, sprio: 25, unique_sprio: 0, stat_bonus: [0, 0, 0, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 0, 0], init_bond: 36, race_bonus: 0, hint_lv: 2, hint_freq: 32, wit_rec: 3, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 18, unique_fb: 10, te: 3, bonded_te: 0, mood_eff: 45, bonded_mood_eff: 0, sprio: 30, unique_sprio: 0, stat_bonus: [0, 0, 0, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 0, 0], init_bond: 37, race_bonus: 0, hint_lv: 2, hint_freq: 35, wit_rec: 3, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 20, unique_fb: 10, te: 5, bonded_te: 0, mood_eff: 47, bonded_mood_eff: 0, sprio: 35, unique_sprio: 0, stat_bonus: [0, 0, 0, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 0, 0], init_bond: 38, race_bonus: 0, hint_lv: 2, hint_freq: 37, wit_rec: 3, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 20, unique_fb: 10, te: 5, bonded_te: 0, mood_eff: 50, bonded_mood_eff: 0, sprio: 35, unique_sprio: 0, stat_bonus: [0, 0, 0, 0, 1, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 0, 0], init_bond: 40, race_bonus: 0, hint_lv: 2, hint_freq: 40, wit_rec: 4, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
        ],
    },
    CardDatamine {
        id: "creek",
        card_id: 30016,
        unique: UniqueRule::None,
        events: CardEventStats { stats: [0, 20, 10, 0, 0, 10], energy: 0, bond: 0 },
        lbs: [
            CardLbStats { fb: 20, unique_fb: 10, te: 10, bonded_te: 0, mood_eff: 0, bonded_mood_eff: 0, sprio: 20, unique_sprio: 20, stat_bonus: [0, 0, 0, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 25, 0, 0, 0], init_bond: 0, race_bonus: 5, hint_lv: 0, hint_freq: 0, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 21, unique_fb: 10, te: 11, bonded_te: 0, mood_eff: 0, bonded_mood_eff: 0, sprio: 25, unique_sprio: 20, stat_bonus: [0, 1, 0, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 27, 0, 0, 0], init_bond: 0, race_bonus: 6, hint_lv: 0, hint_freq: 0, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 23, unique_fb: 10, te: 12, bonded_te: 0, mood_eff: 0, bonded_mood_eff: 0, sprio: 30, unique_sprio: 20, stat_bonus: [0, 1, 0, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 30, 0, 0, 0], init_bond: 0, race_bonus: 7, hint_lv: 0, hint_freq: 0, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 25, unique_fb: 10, te: 13, bonded_te: 0, mood_eff: 0, bonded_mood_eff: 0, sprio: 35, unique_sprio: 20, stat_bonus: [0, 1, 0, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 32, 0, 0, 0], init_bond: 15, race_bonus: 8, hint_lv: 0, hint_freq: 0, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 25, unique_fb: 10, te: 15, bonded_te: 0, mood_eff: 0, bonded_mood_eff: 0, sprio: 35, unique_sprio: 20, stat_bonus: [0, 1, 0, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 35, 0, 0, 0], init_bond: 30, race_bonus: 10, hint_lv: 0, hint_freq: 0, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
        ],
    },
    CardDatamine {
        id: "mcqueen_stam",
        card_id: 30139,
        unique: UniqueRule::None,
        events: CardEventStats { stats: [0, 37, 0, 17, 0, 10], energy: 35, bond: 5 },
        lbs: [
            CardLbStats { fb: 25, unique_fb: 0, te: 0, bonded_te: 0, mood_eff: 0, bonded_mood_eff: 0, sprio: 50, unique_sprio: 0, stat_bonus: [0, 0, 0, 0, 0, 0], bonded_stat_bonus: [0, 3, 0, 0, 0, 0], init_stats: [0, 0, 0, 0, 0], init_bond: 15, race_bonus: 5, hint_lv: 1, hint_freq: 20, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 27, unique_fb: 0, te: 0, bonded_te: 0, mood_eff: 0, bonded_mood_eff: 0, sprio: 57, unique_sprio: 0, stat_bonus: [0, 0, 0, 0, 0, 1], bonded_stat_bonus: [0, 3, 0, 0, 0, 0], init_stats: [0, 0, 0, 0, 0], init_bond: 16, race_bonus: 5, hint_lv: 1, hint_freq: 20, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 30, unique_fb: 0, te: 0, bonded_te: 0, mood_eff: 0, bonded_mood_eff: 0, sprio: 65, unique_sprio: 0, stat_bonus: [0, 0, 0, 0, 0, 1], bonded_stat_bonus: [0, 3, 0, 0, 0, 0], init_stats: [0, 0, 0, 0, 0], init_bond: 18, race_bonus: 5, hint_lv: 1, hint_freq: 20, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 32, unique_fb: 0, te: 0, bonded_te: 0, mood_eff: 0, bonded_mood_eff: 0, sprio: 72, unique_sprio: 0, stat_bonus: [0, 0, 0, 1, 0, 1], bonded_stat_bonus: [0, 3, 0, 0, 0, 0], init_stats: [0, 0, 0, 0, 0], init_bond: 20, race_bonus: 5, hint_lv: 1, hint_freq: 20, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 35, unique_fb: 0, te: 0, bonded_te: 0, mood_eff: 0, bonded_mood_eff: 0, sprio: 80, unique_sprio: 0, stat_bonus: [0, 0, 0, 2, 0, 1], bonded_stat_bonus: [0, 3, 0, 0, 0, 0], init_stats: [0, 0, 0, 0, 0], init_bond: 20, race_bonus: 5, hint_lv: 1, hint_freq: 20, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
        ],
    },
    CardDatamine {
        id: "palmer_stam",
        card_id: 30115,
        unique: UniqueRule::None,
        events: CardEventStats { stats: [30, 15, 0, 0, 0, 0], energy: 30, bond: 5 },
        lbs: [
            CardLbStats { fb: 25, unique_fb: 0, te: 15, bonded_te: 0, mood_eff: 0, bonded_mood_eff: 0, sprio: 50, unique_sprio: 0, stat_bonus: [0, 0, 0, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 25, 0, 0, 0], init_bond: 10, race_bonus: 0, hint_lv: 1, hint_freq: 20, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 27, unique_fb: 0, te: 15, bonded_te: 0, mood_eff: 0, bonded_mood_eff: 0, sprio: 57, unique_sprio: 0, stat_bonus: [0, 0, 0, 0, 0, 1], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 26, 0, 0, 0], init_bond: 11, race_bonus: 0, hint_lv: 1, hint_freq: 23, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 30, unique_fb: 0, te: 15, bonded_te: 0, mood_eff: 0, bonded_mood_eff: 0, sprio: 65, unique_sprio: 0, stat_bonus: [0, 0, 0, 0, 0, 1], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 27, 0, 0, 0], init_bond: 13, race_bonus: 0, hint_lv: 1, hint_freq: 26, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 32, unique_fb: 0, te: 15, bonded_te: 0, mood_eff: 0, bonded_mood_eff: 0, sprio: 72, unique_sprio: 0, stat_bonus: [0, 0, 0, 0, 0, 1], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 28, 0, 15, 0], init_bond: 15, race_bonus: 0, hint_lv: 2, hint_freq: 30, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 35, unique_fb: 0, te: 15, bonded_te: 0, mood_eff: 0, bonded_mood_eff: 0, sprio: 80, unique_sprio: 0, stat_bonus: [0, 0, 0, 0, 0, 1], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 30, 0, 30, 0], init_bond: 15, race_bonus: 0, hint_lv: 2, hint_freq: 30, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
        ],
    },
    CardDatamine {
        id: "kris_stam",
        card_id: 30118,
        unique: UniqueRule::None,
        events: CardEventStats { stats: [0, 22, 7, 32, 0, 15], energy: 10, bond: 5 },
        lbs: [
            CardLbStats { fb: 25, unique_fb: 0, te: 5, bonded_te: 0, mood_eff: 0, bonded_mood_eff: 0, sprio: 35, unique_sprio: 0, stat_bonus: [0, 0, 0, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 2, 0, 0], init_stats: [0, 0, 0, 0, 0], init_bond: 25, race_bonus: 1, hint_lv: 1, hint_freq: 20, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 26, unique_fb: 0, te: 5, bonded_te: 0, mood_eff: 0, bonded_mood_eff: 0, sprio: 40, unique_sprio: 0, stat_bonus: [0, 0, 0, 0, 0, 1], bonded_stat_bonus: [0, 0, 0, 2, 0, 0], init_stats: [0, 0, 0, 0, 0], init_bond: 26, race_bonus: 2, hint_lv: 1, hint_freq: 23, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 27, unique_fb: 0, te: 5, bonded_te: 0, mood_eff: 0, bonded_mood_eff: 0, sprio: 45, unique_sprio: 0, stat_bonus: [0, 0, 0, 0, 0, 1], bonded_stat_bonus: [0, 0, 0, 2, 0, 0], init_stats: [0, 0, 0, 0, 0], init_bond: 27, race_bonus: 3, hint_lv: 1, hint_freq: 26, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 28, unique_fb: 0, te: 5, bonded_te: 0, mood_eff: 15, bonded_mood_eff: 0, sprio: 50, unique_sprio: 0, stat_bonus: [0, 0, 0, 0, 0, 1], bonded_stat_bonus: [0, 0, 0, 2, 0, 0], init_stats: [0, 0, 0, 0, 0], init_bond: 28, race_bonus: 5, hint_lv: 2, hint_freq: 30, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 30, unique_fb: 0, te: 5, bonded_te: 0, mood_eff: 30, bonded_mood_eff: 0, sprio: 50, unique_sprio: 0, stat_bonus: [0, 0, 0, 0, 0, 1], bonded_stat_bonus: [0, 0, 0, 2, 0, 0], init_stats: [0, 0, 0, 0, 0], init_bond: 30, race_bonus: 5, hint_lv: 2, hint_freq: 30, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
        ],
    },
    CardDatamine {
        id: "cafe_stam_sr",
        card_id: 20008,
        unique: UniqueRule::None,
        events: CardEventStats { stats: [0, 15, 0, 0, 0, 15], energy: 15, bond: 0 },
        lbs: [
            CardLbStats { fb: 15, unique_fb: 0, te: 5, bonded_te: 0, mood_eff: 30, bonded_mood_eff: 0, sprio: 35, unique_sprio: 20, stat_bonus: [0, 0, 0, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 15, 0, 0, 0], init_bond: 20, race_bonus: 5, hint_lv: 0, hint_freq: 0, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 16, unique_fb: 0, te: 5, bonded_te: 0, mood_eff: 32, bonded_mood_eff: 0, sprio: 38, unique_sprio: 20, stat_bonus: [0, 0, 0, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 16, 0, 0, 0], init_bond: 21, race_bonus: 6, hint_lv: 1, hint_freq: 20, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 18, unique_fb: 0, te: 5, bonded_te: 0, mood_eff: 35, bonded_mood_eff: 0, sprio: 42, unique_sprio: 20, stat_bonus: [0, 0, 0, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 18, 0, 0, 0], init_bond: 22, race_bonus: 7, hint_lv: 1, hint_freq: 25, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 20, unique_fb: 0, te: 5, bonded_te: 0, mood_eff: 37, bonded_mood_eff: 0, sprio: 46, unique_sprio: 20, stat_bonus: [0, 0, 0, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 20, 0, 0, 0], init_bond: 23, race_bonus: 8, hint_lv: 2, hint_freq: 30, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 20, unique_fb: 0, te: 5, bonded_te: 0, mood_eff: 40, bonded_mood_eff: 0, sprio: 50, unique_sprio: 20, stat_bonus: [0, 1, 0, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 20, 0, 0, 0], init_bond: 25, race_bonus: 10, hint_lv: 2, hint_freq: 30, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
        ],
    },
    CardDatamine {
        id: "mayano_stam_sr",
        card_id: 20007,
        unique: UniqueRule::None,
        events: CardEventStats { stats: [0, 10, 0, 0, 0, 0], energy: 45, bond: 5 },
        lbs: [
            CardLbStats { fb: 20, unique_fb: 10, te: 5, bonded_te: 0, mood_eff: 0, bonded_mood_eff: 0, sprio: 20, unique_sprio: 20, stat_bonus: [0, 0, 0, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 25, 0, 0, 0], init_bond: 0, race_bonus: 5, hint_lv: 0, hint_freq: 0, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 21, unique_fb: 10, te: 6, bonded_te: 0, mood_eff: 10, bonded_mood_eff: 0, sprio: 25, unique_sprio: 20, stat_bonus: [0, 0, 0, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 26, 0, 0, 0], init_bond: 0, race_bonus: 5, hint_lv: 0, hint_freq: 0, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 22, unique_fb: 10, te: 7, bonded_te: 0, mood_eff: 15, bonded_mood_eff: 0, sprio: 30, unique_sprio: 20, stat_bonus: [0, 0, 0, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 27, 0, 0, 0], init_bond: 0, race_bonus: 5, hint_lv: 0, hint_freq: 0, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 23, unique_fb: 10, te: 8, bonded_te: 0, mood_eff: 20, bonded_mood_eff: 0, sprio: 35, unique_sprio: 20, stat_bonus: [0, 0, 0, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 28, 0, 0, 0], init_bond: 0, race_bonus: 5, hint_lv: 0, hint_freq: 0, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 25, unique_fb: 10, te: 10, bonded_te: 0, mood_eff: 20, bonded_mood_eff: 0, sprio: 35, unique_sprio: 20, stat_bonus: [0, 0, 0, 0, 0, 1], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 30, 0, 0, 0], init_bond: 0, race_bonus: 5, hint_lv: 0, hint_freq: 0, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
        ],
    },
    CardDatamine {
        id: "haru",
        card_id: 30019,
        unique: UniqueRule::None,
        events: CardEventStats { stats: [0, 0, 0, 0, 0, 45], energy: 0, bond: 0 },
        lbs: [
            CardLbStats { fb: 15, unique_fb: 0, te: 10, bonded_te: 0, mood_eff: 0, bonded_mood_eff: 0, sprio: 35, unique_sprio: 0, stat_bonus: [0, 0, 0, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 25, 0], init_bond: 0, race_bonus: 1, hint_lv: 0, hint_freq: 0, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 16, unique_fb: 0, te: 11, bonded_te: 0, mood_eff: 0, bonded_mood_eff: 0, sprio: 40, unique_sprio: 0, stat_bonus: [0, 0, 0, 0, 0, 1], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 27, 0], init_bond: 0, race_bonus: 2, hint_lv: 0, hint_freq: 0, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 18, unique_fb: 10, te: 12, bonded_te: 0, mood_eff: 0, bonded_mood_eff: 0, sprio: 45, unique_sprio: 0, stat_bonus: [0, 0, 0, 0, 0, 1], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 30, 0], init_bond: 0, race_bonus: 8, hint_lv: 0, hint_freq: 0, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 20, unique_fb: 10, te: 13, bonded_te: 0, mood_eff: 15, bonded_mood_eff: 0, sprio: 50, unique_sprio: 0, stat_bonus: [0, 0, 0, 0, 0, 1], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 32, 0], init_bond: 0, race_bonus: 10, hint_lv: 0, hint_freq: 0, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 20, unique_fb: 10, te: 15, bonded_te: 0, mood_eff: 30, bonded_mood_eff: 0, sprio: 50, unique_sprio: 0, stat_bonus: [0, 0, 0, 0, 0, 1], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 35, 0], init_bond: 0, race_bonus: 10, hint_lv: 0, hint_freq: 0, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
        ],
    },
    CardDatamine {
        id: "kris_guts",
        card_id: 30136,
        unique: UniqueRule::None,
        events: CardEventStats { stats: [0, 14, 0, 14, 0, 10], energy: 10, bond: 5 },
        lbs: [
            CardLbStats { fb: 15, unique_fb: 0, te: 0, bonded_te: 0, mood_eff: 0, bonded_mood_eff: 0, sprio: 50, unique_sprio: 0, stat_bonus: [0, 0, 0, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 25, 0], init_bond: 25, race_bonus: 0, hint_lv: 2, hint_freq: 30, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 16, unique_fb: 0, te: 0, bonded_te: 0, mood_eff: 0, bonded_mood_eff: 0, sprio: 53, unique_sprio: 0, stat_bonus: [0, 0, 0, 0, 0, 1], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 26, 0], init_bond: 26, race_bonus: 0, hint_lv: 2, hint_freq: 33, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 18, unique_fb: 0, te: 0, bonded_te: 0, mood_eff: 0, bonded_mood_eff: 0, sprio: 57, unique_sprio: 0, stat_bonus: [0, 0, 0, 0, 0, 1], bonded_stat_bonus: [0, 0, 0, 2, 0, 0], init_stats: [0, 0, 0, 27, 0], init_bond: 27, race_bonus: 0, hint_lv: 2, hint_freq: 36, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 20, unique_fb: 0, te: 5, bonded_te: 0, mood_eff: 0, bonded_mood_eff: 0, sprio: 61, unique_sprio: 0, stat_bonus: [0, 0, 0, 0, 0, 1], bonded_stat_bonus: [0, 0, 0, 2, 0, 0], init_stats: [0, 0, 0, 28, 0], init_bond: 28, race_bonus: 0, hint_lv: 2, hint_freq: 40, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 20, unique_fb: 0, te: 10, bonded_te: 0, mood_eff: 0, bonded_mood_eff: 0, sprio: 65, unique_sprio: 0, stat_bonus: [0, 0, 0, 0, 0, 1], bonded_stat_bonus: [0, 0, 0, 2, 0, 0], init_stats: [0, 0, 0, 30, 0], init_bond: 30, race_bonus: 0, hint_lv: 2, hint_freq: 40, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
        ],
    },
    CardDatamine {
        id: "ks_miracle",
        card_id: 30130,
        unique: UniqueRule::None,
        events: CardEventStats { stats: [17, 0, 7, 17, 0, 15], energy: 15, bond: 5 },
        lbs: [
            CardLbStats { fb: 25, unique_fb: 0, te: 0, bonded_te: 0, mood_eff: 40, bonded_mood_eff: 0, sprio: 50, unique_sprio: 0, stat_bonus: [0, 0, 0, 0, 0, 0], bonded_stat_bonus: [0, 0, 2, 0, 0, 0], init_stats: [0, 0, 0, 0, 0], init_bond: 15, race_bonus: 5, hint_lv: 2, hint_freq: 30, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 26, unique_fb: 0, te: 0, bonded_te: 0, mood_eff: 42, bonded_mood_eff: 0, sprio: 53, unique_sprio: 0, stat_bonus: [0, 0, 0, 1, 0, 0], bonded_stat_bonus: [0, 0, 2, 0, 0, 0], init_stats: [0, 0, 0, 0, 0], init_bond: 16, race_bonus: 5, hint_lv: 2, hint_freq: 33, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 27, unique_fb: 0, te: 0, bonded_te: 0, mood_eff: 45, bonded_mood_eff: 0, sprio: 57, unique_sprio: 0, stat_bonus: [0, 0, 0, 1, 0, 0], bonded_stat_bonus: [0, 0, 2, 0, 0, 0], init_stats: [0, 0, 0, 0, 0], init_bond: 18, race_bonus: 5, hint_lv: 2, hint_freq: 36, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 28, unique_fb: 0, te: 0, bonded_te: 0, mood_eff: 47, bonded_mood_eff: 0, sprio: 61, unique_sprio: 0, stat_bonus: [0, 0, 0, 1, 0, 0], bonded_stat_bonus: [0, 0, 2, 0, 0, 0], init_stats: [0, 0, 15, 0, 0], init_bond: 20, race_bonus: 5, hint_lv: 2, hint_freq: 40, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 30, unique_fb: 0, te: 0, bonded_te: 0, mood_eff: 50, bonded_mood_eff: 0, sprio: 65, unique_sprio: 0, stat_bonus: [0, 0, 0, 1, 0, 0], bonded_stat_bonus: [0, 0, 2, 0, 0, 0], init_stats: [0, 0, 30, 0, 0], init_bond: 20, race_bonus: 5, hint_lv: 2, hint_freq: 40, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
        ],
    },
    CardDatamine {
        id: "yaeno_guts",
        card_id: 30120,
        unique: UniqueRule::None,
        events: CardEventStats { stats: [17, 0, 17, 17, 0, 0], energy: 55, bond: 5 },
        lbs: [
            CardLbStats { fb: 15, unique_fb: 0, te: 0, bonded_te: 0, mood_eff: 0, bonded_mood_eff: 0, sprio: 0, unique_sprio: 0, stat_bonus: [0, 0, 0, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 3, 0, 0], init_stats: [15, 0, 15, 25, 0], init_bond: 25, race_bonus: 1, hint_lv: 1, hint_freq: 20, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 16, unique_fb: 0, te: 0, bonded_te: 0, mood_eff: 0, bonded_mood_eff: 0, sprio: 0, unique_sprio: 0, stat_bonus: [0, 0, 0, 0, 0, 1], bonded_stat_bonus: [0, 0, 0, 3, 0, 0], init_stats: [16, 0, 16, 26, 0], init_bond: 27, race_bonus: 2, hint_lv: 1, hint_freq: 23, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 18, unique_fb: 0, te: 0, bonded_te: 0, mood_eff: 0, bonded_mood_eff: 0, sprio: 0, unique_sprio: 0, stat_bonus: [0, 0, 0, 0, 0, 1], bonded_stat_bonus: [0, 0, 0, 3, 0, 0], init_stats: [18, 0, 18, 27, 0], init_bond: 30, race_bonus: 3, hint_lv: 1, hint_freq: 26, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 20, unique_fb: 0, te: 5, bonded_te: 0, mood_eff: 0, bonded_mood_eff: 0, sprio: 0, unique_sprio: 0, stat_bonus: [0, 0, 0, 0, 0, 1], bonded_stat_bonus: [0, 0, 0, 3, 0, 0], init_stats: [20, 0, 20, 28, 0], init_bond: 32, race_bonus: 5, hint_lv: 2, hint_freq: 30, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 20, unique_fb: 0, te: 10, bonded_te: 0, mood_eff: 0, bonded_mood_eff: 0, sprio: 0, unique_sprio: 0, stat_bonus: [0, 0, 0, 0, 0, 1], bonded_stat_bonus: [0, 0, 0, 3, 0, 0], init_stats: [20, 0, 20, 30, 0], init_bond: 35, race_bonus: 5, hint_lv: 2, hint_freq: 30, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
        ],
    },
    CardDatamine {
        id: "ines_guts",
        card_id: 30011,
        unique: UniqueRule::None,
        events: CardEventStats { stats: [5, 5, 0, 40, 5, -30], energy: 30, bond: 0 },
        lbs: [
            CardLbStats { fb: 15, unique_fb: 0, te: 10, bonded_te: 0, mood_eff: 20, bonded_mood_eff: 0, sprio: 0, unique_sprio: 0, stat_bonus: [0, 0, 0, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 20, 0], init_bond: 25, race_bonus: 5, hint_lv: 2, hint_freq: 40, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 16, unique_fb: 0, te: 11, bonded_te: 0, mood_eff: 23, bonded_mood_eff: 0, sprio: 0, unique_sprio: 0, stat_bonus: [1, 0, 0, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 20, 0], init_bond: 27, race_bonus: 5, hint_lv: 2, hint_freq: 42, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 18, unique_fb: 0, te: 13, bonded_te: 0, mood_eff: 26, bonded_mood_eff: 0, sprio: 0, unique_sprio: 0, stat_bonus: [1, 0, 0, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 20, 0], init_bond: 30, race_bonus: 5, hint_lv: 2, hint_freq: 45, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 20, unique_fb: 0, te: 15, bonded_te: 0, mood_eff: 30, bonded_mood_eff: 0, sprio: 40, unique_sprio: 0, stat_bonus: [1, 0, 0, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 20, 0], init_bond: 32, race_bonus: 5, hint_lv: 2, hint_freq: 47, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 20, unique_fb: 0, te: 15, bonded_te: 0, mood_eff: 30, bonded_mood_eff: 0, sprio: 80, unique_sprio: 0, stat_bonus: [1, 0, 0, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 20, 0], init_bond: 35, race_bonus: 5, hint_lv: 3, hint_freq: 50, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
        ],
    },
    CardDatamine {
        id: "ticket_guts",
        card_id: 30012,
        unique: UniqueRule::None,
        events: CardEventStats { stats: [0, 5, 0, 50, 0, 0], energy: 0, bond: 5 },
        lbs: [
            CardLbStats { fb: 15, unique_fb: 10, te: 0, bonded_te: 0, mood_eff: 30, bonded_mood_eff: 0, sprio: 35, unique_sprio: 0, stat_bonus: [0, 0, 0, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 15, 0], init_bond: 20, race_bonus: 5, hint_lv: 0, hint_freq: 20, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 16, unique_fb: 10, te: 0, bonded_te: 0, mood_eff: 33, bonded_mood_eff: 0, sprio: 40, unique_sprio: 0, stat_bonus: [0, 0, 0, 1, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 16, 0], init_bond: 21, race_bonus: 6, hint_lv: 0, hint_freq: 20, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 18, unique_fb: 10, te: 0, bonded_te: 0, mood_eff: 36, bonded_mood_eff: 0, sprio: 45, unique_sprio: 0, stat_bonus: [0, 0, 0, 1, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 18, 0], init_bond: 23, race_bonus: 7, hint_lv: 0, hint_freq: 20, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 20, unique_fb: 10, te: 0, bonded_te: 0, mood_eff: 40, bonded_mood_eff: 0, sprio: 50, unique_sprio: 0, stat_bonus: [0, 0, 0, 1, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 20, 0], init_bond: 25, race_bonus: 8, hint_lv: 2, hint_freq: 50, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 20, unique_fb: 10, te: 0, bonded_te: 0, mood_eff: 40, bonded_mood_eff: 0, sprio: 50, unique_sprio: 0, stat_bonus: [0, 0, 0, 1, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 20, 0], init_bond: 25, race_bonus: 10, hint_lv: 3, hint_freq: 60, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
        ],
    },
    CardDatamine {
        id: "gold_city",
        card_id: 30153,
        unique: UniqueRule::None,
        events: CardEventStats { stats: [10, 0, 10, 20, 0, 0], energy: 25, bond: 5 },
        lbs: [
            CardLbStats { fb: 25, unique_fb: 0, te: 5, bonded_te: 0, mood_eff: 20, bonded_mood_eff: 0, sprio: 35, unique_sprio: 0, stat_bonus: [0, 0, 0, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 3, 0, 0], init_stats: [15, 0, 0, 0, 0], init_bond: 25, race_bonus: 1, hint_lv: 1, hint_freq: 0, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 26, unique_fb: 0, te: 5, bonded_te: 0, mood_eff: 23, bonded_mood_eff: 0, sprio: 40, unique_sprio: 0, stat_bonus: [0, 0, 1, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 3, 0, 0], init_stats: [16, 0, 0, 0, 0], init_bond: 27, race_bonus: 2, hint_lv: 1, hint_freq: 0, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 27, unique_fb: 0, te: 5, bonded_te: 0, mood_eff: 26, bonded_mood_eff: 0, sprio: 45, unique_sprio: 0, stat_bonus: [0, 0, 1, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 3, 0, 0], init_stats: [18, 0, 0, 0, 0], init_bond: 30, race_bonus: 3, hint_lv: 2, hint_freq: 0, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 28, unique_fb: 0, te: 5, bonded_te: 0, mood_eff: 30, bonded_mood_eff: 0, sprio: 50, unique_sprio: 0, stat_bonus: [0, 0, 1, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 3, 0, 0], init_stats: [20, 0, 0, 0, 0], init_bond: 32, race_bonus: 5, hint_lv: 2, hint_freq: 30, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 30, unique_fb: 0, te: 5, bonded_te: 0, mood_eff: 30, bonded_mood_eff: 0, sprio: 50, unique_sprio: 0, stat_bonus: [0, 0, 1, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 3, 0, 0], init_stats: [20, 0, 0, 0, 0], init_bond: 35, race_bonus: 5, hint_lv: 2, hint_freq: 40, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
        ],
    },
    CardDatamine {
        id: "air_groove_sr",
        card_id: 20004,
        unique: UniqueRule::None,
        events: CardEventStats { stats: [0, 5, 10, 15, 0, -10], energy: 0, bond: 0 },
        lbs: [
            CardLbStats { fb: 15, unique_fb: 0, te: 5, bonded_te: 0, mood_eff: 35, bonded_mood_eff: 0, sprio: 0, unique_sprio: 0, stat_bonus: [0, 0, 0, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 0, 0], init_bond: 25, race_bonus: 10, hint_lv: 2, hint_freq: 30, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 16, unique_fb: 0, te: 6, bonded_te: 0, mood_eff: 38, bonded_mood_eff: 0, sprio: 30, unique_sprio: 0, stat_bonus: [0, 0, 0, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 0, 0], init_bond: 26, race_bonus: 10, hint_lv: 2, hint_freq: 32, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 18, unique_fb: 0, te: 7, bonded_te: 0, mood_eff: 41, bonded_mood_eff: 0, sprio: 45, unique_sprio: 0, stat_bonus: [0, 0, 0, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 0, 0], init_bond: 27, race_bonus: 10, hint_lv: 2, hint_freq: 35, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 20, unique_fb: 0, te: 8, bonded_te: 0, mood_eff: 45, bonded_mood_eff: 0, sprio: 60, unique_sprio: 0, stat_bonus: [0, 0, 0, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 0, 0], init_bond: 28, race_bonus: 10, hint_lv: 2, hint_freq: 37, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 20, unique_fb: 0, te: 10, bonded_te: 0, mood_eff: 45, bonded_mood_eff: 0, sprio: 60, unique_sprio: 0, stat_bonus: [0, 0, 0, 1, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 0, 0], init_bond: 30, race_bonus: 10, hint_lv: 2, hint_freq: 40, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
        ],
    },
    CardDatamine {
        id: "oguri_guts_sr",
        card_id: 20048,
        unique: UniqueRule::None,
        events: CardEventStats { stats: [0, 0, 7, 7, 0, 0], energy: 10, bond: 15 },
        lbs: [
            CardLbStats { fb: 25, unique_fb: 0, te: 5, bonded_te: 0, mood_eff: 0, bonded_mood_eff: 0, sprio: 35, unique_sprio: 0, stat_bonus: [0, 0, 1, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 0, 0], init_bond: 0, race_bonus: 6, hint_lv: 2, hint_freq: 30, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 26, unique_fb: 0, te: 5, bonded_te: 0, mood_eff: 0, bonded_mood_eff: 0, sprio: 38, unique_sprio: 0, stat_bonus: [0, 0, 1, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 0, 0], init_bond: 10, race_bonus: 7, hint_lv: 2, hint_freq: 32, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 27, unique_fb: 0, te: 5, bonded_te: 0, mood_eff: 0, bonded_mood_eff: 0, sprio: 42, unique_sprio: 0, stat_bonus: [0, 0, 1, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 0, 0], init_bond: 15, race_bonus: 8, hint_lv: 2, hint_freq: 35, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 28, unique_fb: 0, te: 5, bonded_te: 0, mood_eff: 0, bonded_mood_eff: 0, sprio: 46, unique_sprio: 0, stat_bonus: [0, 0, 1, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 0, 0], init_bond: 20, race_bonus: 10, hint_lv: 2, hint_freq: 37, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 30, unique_fb: 0, te: 5, bonded_te: 0, mood_eff: 0, bonded_mood_eff: 0, sprio: 50, unique_sprio: 0, stat_bonus: [1, 0, 1, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 0, 0], init_bond: 20, race_bonus: 10, hint_lv: 2, hint_freq: 40, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
        ],
    },
    CardDatamine {
        id: "ruby_pow",
        card_id: 30114,
        unique: UniqueRule::None,
        events: CardEventStats { stats: [0, 0, 40, 0, 0, 10], energy: 25, bond: 5 },
        lbs: [
            CardLbStats { fb: 25, unique_fb: 0, te: 5, bonded_te: 0, mood_eff: 0, bonded_mood_eff: 0, sprio: 50, unique_sprio: 0, stat_bonus: [0, 0, 0, 0, 0, 0], bonded_stat_bonus: [0, 0, 2, 0, 0, 0], init_stats: [0, 0, 25, 0, 0], init_bond: 25, race_bonus: 0, hint_lv: 0, hint_freq: 0, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 26, unique_fb: 0, te: 5, bonded_te: 0, mood_eff: 0, bonded_mood_eff: 0, sprio: 57, unique_sprio: 0, stat_bonus: [0, 0, 0, 0, 0, 1], bonded_stat_bonus: [0, 0, 2, 0, 0, 0], init_stats: [0, 0, 26, 0, 0], init_bond: 27, race_bonus: 0, hint_lv: 0, hint_freq: 0, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 27, unique_fb: 0, te: 5, bonded_te: 0, mood_eff: 0, bonded_mood_eff: 0, sprio: 65, unique_sprio: 0, stat_bonus: [0, 0, 0, 0, 0, 1], bonded_stat_bonus: [0, 0, 2, 0, 0, 0], init_stats: [0, 0, 27, 0, 0], init_bond: 30, race_bonus: 0, hint_lv: 0, hint_freq: 0, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 28, unique_fb: 0, te: 5, bonded_te: 0, mood_eff: 0, bonded_mood_eff: 0, sprio: 72, unique_sprio: 0, stat_bonus: [0, 0, 0, 0, 0, 1], bonded_stat_bonus: [0, 0, 2, 0, 0, 0], init_stats: [0, 0, 28, 15, 0], init_bond: 32, race_bonus: 0, hint_lv: 0, hint_freq: 0, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 30, unique_fb: 0, te: 5, bonded_te: 0, mood_eff: 0, bonded_mood_eff: 0, sprio: 80, unique_sprio: 0, stat_bonus: [0, 0, 0, 0, 0, 1], bonded_stat_bonus: [0, 0, 2, 0, 0, 0], init_stats: [0, 0, 30, 30, 0], init_bond: 35, race_bonus: 0, hint_lv: 0, hint_freq: 0, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
        ],
    },
    CardDatamine {
        id: "el_pow",
        card_id: 30007,
        unique: UniqueRule::None,
        events: CardEventStats { stats: [0, 0, 25, 10, 0, 30], energy: 0, bond: 5 },
        lbs: [
            CardLbStats { fb: 15, unique_fb: 10, te: 0, bonded_te: 0, mood_eff: 30, bonded_mood_eff: 0, sprio: 35, unique_sprio: 20, stat_bonus: [0, 0, 0, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 15, 0, 0], init_bond: 20, race_bonus: 5, hint_lv: 0, hint_freq: 0, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 16, unique_fb: 10, te: 0, bonded_te: 0, mood_eff: 33, bonded_mood_eff: 0, sprio: 40, unique_sprio: 20, stat_bonus: [0, 0, 1, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 16, 0, 0], init_bond: 21, race_bonus: 6, hint_lv: 0, hint_freq: 0, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 18, unique_fb: 10, te: 0, bonded_te: 0, mood_eff: 36, bonded_mood_eff: 0, sprio: 45, unique_sprio: 20, stat_bonus: [0, 0, 1, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 18, 0, 0], init_bond: 23, race_bonus: 7, hint_lv: 0, hint_freq: 0, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 20, unique_fb: 10, te: 5, bonded_te: 0, mood_eff: 40, bonded_mood_eff: 0, sprio: 50, unique_sprio: 20, stat_bonus: [0, 0, 1, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 20, 0, 0], init_bond: 25, race_bonus: 8, hint_lv: 0, hint_freq: 0, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 20, unique_fb: 10, te: 10, bonded_te: 0, mood_eff: 40, bonded_mood_eff: 0, sprio: 50, unique_sprio: 20, stat_bonus: [0, 0, 1, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 20, 0, 0], init_bond: 25, race_bonus: 10, hint_lv: 0, hint_freq: 0, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
        ],
    },
    CardDatamine {
        id: "nature_pow",
        card_id: 30138,
        unique: UniqueRule::None,
        events: CardEventStats { stats: [0, 27, 27, 0, 0, 0], energy: 0, bond: 5 },
        lbs: [
            CardLbStats { fb: 25, unique_fb: 0, te: 0, bonded_te: 0, mood_eff: 0, bonded_mood_eff: 0, sprio: 35, unique_sprio: 0, stat_bonus: [0, 0, 0, 0, 0, 1], bonded_stat_bonus: [0, 0, 3, 0, 0, 0], init_stats: [0, 0, 15, 0, 0], init_bond: 25, race_bonus: 5, hint_lv: 2, hint_freq: 40, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 26, unique_fb: 0, te: 0, bonded_te: 0, mood_eff: 0, bonded_mood_eff: 0, sprio: 40, unique_sprio: 0, stat_bonus: [0, 1, 0, 0, 0, 1], bonded_stat_bonus: [0, 0, 3, 0, 0, 0], init_stats: [0, 0, 16, 0, 0], init_bond: 26, race_bonus: 5, hint_lv: 2, hint_freq: 42, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 27, unique_fb: 0, te: 0, bonded_te: 0, mood_eff: 0, bonded_mood_eff: 0, sprio: 45, unique_sprio: 0, stat_bonus: [0, 1, 0, 0, 0, 1], bonded_stat_bonus: [0, 0, 3, 0, 0, 0], init_stats: [0, 0, 18, 0, 0], init_bond: 27, race_bonus: 5, hint_lv: 2, hint_freq: 45, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 28, unique_fb: 0, te: 0, bonded_te: 0, mood_eff: 15, bonded_mood_eff: 0, sprio: 50, unique_sprio: 0, stat_bonus: [0, 1, 0, 0, 0, 1], bonded_stat_bonus: [0, 0, 3, 0, 0, 0], init_stats: [0, 0, 20, 0, 0], init_bond: 28, race_bonus: 5, hint_lv: 3, hint_freq: 47, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 30, unique_fb: 0, te: 0, bonded_te: 0, mood_eff: 30, bonded_mood_eff: 0, sprio: 50, unique_sprio: 0, stat_bonus: [0, 1, 0, 0, 0, 1], bonded_stat_bonus: [0, 0, 3, 0, 0, 0], init_stats: [0, 0, 20, 0, 0], init_bond: 30, race_bonus: 5, hint_lv: 3, hint_freq: 50, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
        ],
    },
    CardDatamine {
        id: "pasa_spd",
        card_id: 30161,
        unique: UniqueRule::None,
        events: CardEventStats { stats: [25, 10, 0, 0, 0, 20], energy: 10, bond: 15 },
        lbs: [
            CardLbStats { fb: 15, unique_fb: 0, te: 0, bonded_te: 0, mood_eff: 30, bonded_mood_eff: 0, sprio: 50, unique_sprio: 0, stat_bonus: [1, 0, 0, 0, 0, 0], bonded_stat_bonus: [1, 1, 1, 1, 1, 1], init_stats: [0, 0, 20, 0, 0], init_bond: 25, race_bonus: 1, hint_lv: 2, hint_freq: 40, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 16, unique_fb: 0, te: 0, bonded_te: 0, mood_eff: 33, bonded_mood_eff: 0, sprio: 53, unique_sprio: 0, stat_bonus: [1, 0, 0, 0, 0, 1], bonded_stat_bonus: [1, 1, 1, 1, 1, 1], init_stats: [0, 0, 21, 0, 0], init_bond: 26, race_bonus: 2, hint_lv: 2, hint_freq: 42, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 18, unique_fb: 0, te: 0, bonded_te: 0, mood_eff: 36, bonded_mood_eff: 0, sprio: 57, unique_sprio: 0, stat_bonus: [1, 0, 0, 0, 0, 1], bonded_stat_bonus: [1, 1, 1, 1, 1, 1], init_stats: [0, 0, 23, 0, 0], init_bond: 27, race_bonus: 3, hint_lv: 2, hint_freq: 45, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 20, unique_fb: 0, te: 5, bonded_te: 0, mood_eff: 40, bonded_mood_eff: 0, sprio: 61, unique_sprio: 0, stat_bonus: [1, 0, 0, 0, 0, 1], bonded_stat_bonus: [1, 1, 1, 1, 1, 1], init_stats: [0, 0, 25, 0, 0], init_bond: 28, race_bonus: 5, hint_lv: 3, hint_freq: 47, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 20, unique_fb: 0, te: 10, bonded_te: 0, mood_eff: 40, bonded_mood_eff: 0, sprio: 65, unique_sprio: 0, stat_bonus: [1, 0, 0, 0, 0, 1], bonded_stat_bonus: [1, 1, 1, 1, 1, 1], init_stats: [0, 0, 25, 0, 0], init_bond: 30, race_bonus: 5, hint_lv: 3, hint_freq: 50, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
        ],
    },
    CardDatamine {
        id: "gold_city_spd",
        card_id: 30014,
        unique: UniqueRule::None,
        events: CardEventStats { stats: [20, 20, 0, 0, 0, 50], energy: 0, bond: 5 },
        lbs: [
            CardLbStats { fb: 15, unique_fb: 0, te: 5, bonded_te: 0, mood_eff: 20, bonded_mood_eff: 0, sprio: 0, unique_sprio: 0, stat_bonus: [1, 0, 0, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [20, 0, 0, 0, 0], init_bond: 20, race_bonus: 0, hint_lv: 2, hint_freq: 40, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 16, unique_fb: 0, te: 5, bonded_te: 0, mood_eff: 23, bonded_mood_eff: 0, sprio: 0, unique_sprio: 0, stat_bonus: [1, 0, 1, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [20, 0, 0, 0, 0], init_bond: 21, race_bonus: 0, hint_lv: 2, hint_freq: 45, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 18, unique_fb: 0, te: 5, bonded_te: 0, mood_eff: 26, bonded_mood_eff: 0, sprio: 0, unique_sprio: 0, stat_bonus: [1, 0, 1, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [20, 0, 0, 0, 0], init_bond: 23, race_bonus: 0, hint_lv: 3, hint_freq: 50, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 20, unique_fb: 0, te: 5, bonded_te: 0, mood_eff: 30, bonded_mood_eff: 0, sprio: 0, unique_sprio: 0, stat_bonus: [1, 0, 1, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [20, 0, 0, 0, 0], init_bond: 25, race_bonus: 5, hint_lv: 3, hint_freq: 55, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 20, unique_fb: 0, te: 5, bonded_te: 0, mood_eff: 30, bonded_mood_eff: 0, sprio: 0, unique_sprio: 0, stat_bonus: [1, 0, 1, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [20, 0, 0, 0, 0], init_bond: 25, race_bonus: 10, hint_lv: 4, hint_freq: 60, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
        ],
    },
    CardDatamine {
        id: "rudolf_stam_ssr",
        card_id: 30090,
        unique: UniqueRule::None,
        events: CardEventStats { stats: [0, 20, 0, 0, 0, 10], energy: 50, bond: 5 },
        lbs: [
            CardLbStats { fb: 20, unique_fb: 0, te: 5, bonded_te: 0, mood_eff: 0, bonded_mood_eff: 0, sprio: 20, unique_sprio: 0, stat_bonus: [0, 0, 0, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 0, 0], init_bond: 15, race_bonus: 0, hint_lv: 2, hint_freq: 40, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 21, unique_fb: 0, te: 6, bonded_te: 0, mood_eff: 0, bonded_mood_eff: 0, sprio: 25, unique_sprio: 0, stat_bonus: [0, 0, 0, 1, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 0, 0], init_bond: 16, race_bonus: 0, hint_lv: 2, hint_freq: 42, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 23, unique_fb: 0, te: 8, bonded_te: 0, mood_eff: 0, bonded_mood_eff: 0, sprio: 30, unique_sprio: 0, stat_bonus: [0, 0, 0, 1, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 0, 0], init_bond: 18, race_bonus: 0, hint_lv: 2, hint_freq: 45, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 25, unique_fb: 0, te: 10, bonded_te: 0, mood_eff: 0, bonded_mood_eff: 0, sprio: 35, unique_sprio: 0, stat_bonus: [0, 0, 0, 1, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 0, 0], init_bond: 20, race_bonus: 5, hint_lv: 2, hint_freq: 47, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 25, unique_fb: 0, te: 10, bonded_te: 0, mood_eff: 0, bonded_mood_eff: 0, sprio: 35, unique_sprio: 0, stat_bonus: [0, 0, 0, 1, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 0, 0], init_bond: 20, race_bonus: 10, hint_lv: 3, hint_freq: 50, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
        ],
    },
    CardDatamine {
        id: "rudolf_stam_sr",
        card_id: 20058,
        unique: UniqueRule::None,
        events: CardEventStats { stats: [0, 30, 0, 0, 0, 0], energy: 0, bond: 5 },
        lbs: [
            CardLbStats { fb: 15, unique_fb: 10, te: 5, bonded_te: 0, mood_eff: 0, bonded_mood_eff: 0, sprio: 50, unique_sprio: 0, stat_bonus: [0, 1, 0, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 25, 0, 0, 0], init_bond: 15, race_bonus: 0, hint_lv: 2, hint_freq: 30, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 16, unique_fb: 10, te: 5, bonded_te: 0, mood_eff: 0, bonded_mood_eff: 0, sprio: 53, unique_sprio: 0, stat_bonus: [0, 1, 0, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 26, 0, 0, 0], init_bond: 16, race_bonus: 1, hint_lv: 2, hint_freq: 32, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 18, unique_fb: 10, te: 5, bonded_te: 0, mood_eff: 0, bonded_mood_eff: 0, sprio: 57, unique_sprio: 0, stat_bonus: [0, 1, 0, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 27, 0, 0, 0], init_bond: 18, race_bonus: 3, hint_lv: 2, hint_freq: 35, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 20, unique_fb: 10, te: 5, bonded_te: 0, mood_eff: 0, bonded_mood_eff: 0, sprio: 61, unique_sprio: 0, stat_bonus: [0, 1, 0, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 28, 0, 0, 0], init_bond: 20, race_bonus: 5, hint_lv: 2, hint_freq: 37, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 20, unique_fb: 10, te: 5, bonded_te: 0, mood_eff: 0, bonded_mood_eff: 0, sprio: 65, unique_sprio: 0, stat_bonus: [0, 1, 0, 0, 0, 1], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 30, 0, 0, 0], init_bond: 20, race_bonus: 5, hint_lv: 2, hint_freq: 40, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
        ],
    },
    CardDatamine {
        id: "seiun_wit_sr",
        card_id: 20050,
        unique: UniqueRule::None,
        events: CardEventStats { stats: [15, 25, 0, 0, 0, 0], energy: 0, bond: 5 },
        lbs: [
            CardLbStats { fb: 15, unique_fb: 0, te: 10, bonded_te: 0, mood_eff: 40, bonded_mood_eff: 0, sprio: 35, unique_sprio: 0, stat_bonus: [0, 0, 0, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 0, 0], init_bond: 25, race_bonus: 5, hint_lv: 0, hint_freq: 0, wit_rec: 3, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 16, unique_fb: 0, te: 10, bonded_te: 0, mood_eff: 42, bonded_mood_eff: 0, sprio: 38, unique_sprio: 0, stat_bonus: [0, 0, 0, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 0, 0], init_bond: 26, race_bonus: 5, hint_lv: 1, hint_freq: 20, wit_rec: 3, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 18, unique_fb: 0, te: 10, bonded_te: 0, mood_eff: 45, bonded_mood_eff: 0, sprio: 42, unique_sprio: 0, stat_bonus: [0, 0, 0, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 0, 0], init_bond: 27, race_bonus: 5, hint_lv: 1, hint_freq: 25, wit_rec: 3, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 20, unique_fb: 0, te: 10, bonded_te: 0, mood_eff: 47, bonded_mood_eff: 0, sprio: 46, unique_sprio: 0, stat_bonus: [0, 0, 0, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 0, 0], init_bond: 28, race_bonus: 5, hint_lv: 2, hint_freq: 30, wit_rec: 3, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 20, unique_fb: 0, te: 10, bonded_te: 0, mood_eff: 50, bonded_mood_eff: 0, sprio: 50, unique_sprio: 0, stat_bonus: [0, 0, 0, 0, 0, 1], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 0, 0], init_bond: 30, race_bonus: 5, hint_lv: 2, hint_freq: 30, wit_rec: 4, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
        ],
    },
    CardDatamine {
        id: "nature_wit_sr",
        card_id: 20026,
        unique: UniqueRule::None,
        events: CardEventStats { stats: [0, 0, 0, 0, 8, 15], energy: 0, bond: 20 },
        lbs: [
            CardLbStats { fb: 15, unique_fb: 0, te: 5, bonded_te: 0, mood_eff: 20, bonded_mood_eff: 0, sprio: 0, unique_sprio: 0, stat_bonus: [0, 0, 0, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 0, 0], init_bond: 25, race_bonus: 5, hint_lv: 0, hint_freq: 0, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 16, unique_fb: 0, te: 6, bonded_te: 0, mood_eff: 23, bonded_mood_eff: 0, sprio: 0, unique_sprio: 0, stat_bonus: [0, 0, 0, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 0, 0], init_bond: 26, race_bonus: 5, hint_lv: 0, hint_freq: 0, wit_rec: 1, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 18, unique_fb: 0, te: 12, bonded_te: 0, mood_eff: 26, bonded_mood_eff: 0, sprio: 0, unique_sprio: 0, stat_bonus: [0, 0, 0, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 0, 20], init_bond: 27, race_bonus: 5, hint_lv: 0, hint_freq: 0, wit_rec: 3, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 20, unique_fb: 0, te: 13, bonded_te: 0, mood_eff: 30, bonded_mood_eff: 0, sprio: 0, unique_sprio: 0, stat_bonus: [0, 0, 0, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 0, 20], init_bond: 28, race_bonus: 5, hint_lv: 0, hint_freq: 0, wit_rec: 3, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 20, unique_fb: 0, te: 15, bonded_te: 0, mood_eff: 30, bonded_mood_eff: 0, sprio: 0, unique_sprio: 0, stat_bonus: [0, 0, 0, 0, 1, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 0, 20], init_bond: 30, race_bonus: 5, hint_lv: 0, hint_freq: 0, wit_rec: 3, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
        ],
    },
    CardDatamine {
        id: "aoi_pal_sr",
        card_id: 20021,
        unique: UniqueRule::None,
        events: CardEventStats { stats: [10, 10, 20, 10, 20, 65], energy: 240, bond: 10 },
        lbs: [
            CardLbStats { fb: 0, unique_fb: 0, te: 0, bonded_te: 0, mood_eff: 0, bonded_mood_eff: 0, sprio: 0, unique_sprio: 0, stat_bonus: [0, 0, 0, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 0, 0], init_bond: 20, race_bonus: 0, hint_lv: 0, hint_freq: 0, wit_rec: 0, energy_disc: 20, fail_prot: 30, event_eff: 25, event_rec: 40 },
            CardLbStats { fb: 0, unique_fb: 0, te: 0, bonded_te: 0, mood_eff: 0, bonded_mood_eff: 0, sprio: 0, unique_sprio: 0, stat_bonus: [0, 0, 0, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 0, 10], init_bond: 21, race_bonus: 0, hint_lv: 0, hint_freq: 0, wit_rec: 0, energy_disc: 21, fail_prot: 31, event_eff: 26, event_rec: 42 },
            CardLbStats { fb: 0, unique_fb: 0, te: 0, bonded_te: 0, mood_eff: 0, bonded_mood_eff: 0, sprio: 0, unique_sprio: 0, stat_bonus: [0, 0, 0, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 0, 15], init_bond: 22, race_bonus: 0, hint_lv: 0, hint_freq: 0, wit_rec: 0, energy_disc: 22, fail_prot: 32, event_eff: 27, event_rec: 45 },
            CardLbStats { fb: 0, unique_fb: 0, te: 0, bonded_te: 0, mood_eff: 0, bonded_mood_eff: 0, sprio: 0, unique_sprio: 0, stat_bonus: [0, 0, 0, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 0, 20], init_bond: 23, race_bonus: 0, hint_lv: 0, hint_freq: 0, wit_rec: 0, energy_disc: 23, fail_prot: 33, event_eff: 28, event_rec: 47 },
            CardLbStats { fb: 0, unique_fb: 0, te: 5, bonded_te: 0, mood_eff: 0, bonded_mood_eff: 0, sprio: 0, unique_sprio: 0, stat_bonus: [0, 0, 0, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 0, 20], init_bond: 25, race_bonus: 0, hint_lv: 0, hint_freq: 0, wit_rec: 0, energy_disc: 25, fail_prot: 35, event_eff: 30, event_rec: 50 },
        ],
    },
    CardDatamine {
        id: "rice_stam_ssr",
        card_id: 30023,
        unique: UniqueRule::None,
        events: CardEventStats { stats: [0, 10, 0, 10, 0, -10], energy: 0, bond: 5 },
        lbs: [
            CardLbStats { fb: 15, unique_fb: 0, te: 0, bonded_te: 0, mood_eff: 40, bonded_mood_eff: 0, sprio: 20, unique_sprio: 0, stat_bonus: [0, 0, 0, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 0, 0], init_bond: 12, race_bonus: 0, hint_lv: 2, hint_freq: 30, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 16, unique_fb: 0, te: 0, bonded_te: 0, mood_eff: 42, bonded_mood_eff: 0, sprio: 25, unique_sprio: 0, stat_bonus: [0, 0, 0, 1, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 0, 0], init_bond: 13, race_bonus: 0, hint_lv: 2, hint_freq: 33, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 18, unique_fb: 10, te: 0, bonded_te: 0, mood_eff: 45, bonded_mood_eff: 0, sprio: 30, unique_sprio: 0, stat_bonus: [0, 0, 0, 1, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 0, 0], init_bond: 15, race_bonus: 0, hint_lv: 2, hint_freq: 56, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 20, unique_fb: 10, te: 0, bonded_te: 0, mood_eff: 47, bonded_mood_eff: 0, sprio: 35, unique_sprio: 0, stat_bonus: [0, 0, 0, 1, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 0, 0], init_bond: 15, race_bonus: 1, hint_lv: 2, hint_freq: 60, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 20, unique_fb: 10, te: 0, bonded_te: 0, mood_eff: 50, bonded_mood_eff: 0, sprio: 35, unique_sprio: 0, stat_bonus: [0, 0, 0, 1, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 0, 0], init_bond: 15, race_bonus: 5, hint_lv: 2, hint_freq: 60, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
        ],
    },
    CardDatamine {
        id: "yaeno_pow",
        card_id: 30032,
        unique: UniqueRule::None,
        events: CardEventStats { stats: [15, 10, 25, 0, 0, 10], energy: 40, bond: 0 },
        lbs: [
            CardLbStats { fb: 15, unique_fb: 0, te: 10, bonded_te: 0, mood_eff: 30, bonded_mood_eff: 0, sprio: 0, unique_sprio: 20, stat_bonus: [0, 0, 0, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 0, 0], init_bond: 15, race_bonus: 0, hint_lv: 2, hint_freq: 40, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 16, unique_fb: 0, te: 10, bonded_te: 0, mood_eff: 33, bonded_mood_eff: 0, sprio: 0, unique_sprio: 20, stat_bonus: [0, 0, 1, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 0, 0], init_bond: 16, race_bonus: 0, hint_lv: 2, hint_freq: 45, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 18, unique_fb: 0, te: 10, bonded_te: 0, mood_eff: 36, bonded_mood_eff: 0, sprio: 0, unique_sprio: 20, stat_bonus: [0, 0, 1, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 0, 0], init_bond: 18, race_bonus: 0, hint_lv: 3, hint_freq: 50, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 20, unique_fb: 0, te: 10, bonded_te: 0, mood_eff: 40, bonded_mood_eff: 0, sprio: 0, unique_sprio: 20, stat_bonus: [0, 0, 1, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 0, 0], init_bond: 20, race_bonus: 5, hint_lv: 3, hint_freq: 55, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
            CardLbStats { fb: 20, unique_fb: 0, te: 10, bonded_te: 0, mood_eff: 40, bonded_mood_eff: 0, sprio: 0, unique_sprio: 20, stat_bonus: [0, 0, 1, 0, 0, 0], bonded_stat_bonus: [0, 0, 0, 0, 0, 0], init_stats: [0, 0, 0, 0, 0], init_bond: 20, race_bonus: 10, hint_lv: 4, hint_freq: 60, wit_rec: 0, energy_disc: 0, fail_prot: 0, event_eff: 0, event_rec: 0 },
        ],
    },
];

pub fn get_card_datamine(id: &str) -> Option<&'static CardDatamine> {
    CARD_DATAMINE.iter().find(|c| c.id == id)
}

pub fn card_lb_stats(card: &CardInfo, lb: u8) -> (CardLbStats, CardEventStats, UniqueRule) {
    let idx = lb.min(4) as usize;
    if let Some(dm) = get_card_datamine(&card.id) {
        return (dm.lbs[idx], dm.events, dm.unique);
    }
    // Custom card fallback scaled gently by LB
    let scale = 0.72 + (idx as f32) * 0.07;
    let stat_bonus = match card.card_type {
        CardType::Speed => [1, 0, 0, 0, 0, card.sp_bonus],
        CardType::Stamina => [0, 1, 0, 0, 0, card.sp_bonus],
        CardType::Power => [0, 0, 1, 0, 0, card.sp_bonus],
        CardType::Guts => [0, 0, 0, 1, 0, card.sp_bonus],
        CardType::Wit => [0, 0, 0, 0, 1, card.sp_bonus],
        CardType::Group => [0, 0, 0, 0, 0, card.sp_bonus],
        CardType::Pal => [0, 0, 0, 0, 0, card.sp_bonus],
    };
    let base_fb = if card.fb > 0 { card.fb } else if card.rarity == Rarity::SSR { 25 } else { 20 };
    let base_te = card.te;
    let base_me = card.mood_eff;
    let base_sprio = card.sprio;
    let base_ib = card.init_bond;
    let s = CardLbStats {
        fb: (base_fb as f32 * scale).round() as u8,
        unique_fb: 0,
        te: (base_te as f32 * scale).round() as u8,
        bonded_te: 0,
        mood_eff: (base_me as f32 * scale).round() as u8,
        bonded_mood_eff: 0,
        sprio: (base_sprio as f32 * scale).round() as u8,
        unique_sprio: 0,
        stat_bonus,
        bonded_stat_bonus: [0; 6],
        init_stats: [0; 5],
        init_bond: (base_ib as f32 * scale).round() as u8,
        race_bonus: card.rb,
        hint_lv: card.hl,
        hint_freq: 20,
        wit_rec: if card.card_type == CardType::Wit { 4 } else { 0 },
        energy_disc: 0,
        fail_prot: 0,
        event_eff: 0,
        event_rec: 0,
    };
    let ev = CardEventStats {
        stats: [8, 8, 8, 8, 8, 10],
        energy: 15,
        bond: 5,
    };
    (s, ev, UniqueRule::None)
}
