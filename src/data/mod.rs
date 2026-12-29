pub mod card_stats;
pub use card_stats::*;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum CardType {
    Group,
    Pal,
    Speed,
    Wit,
    Stamina,
    Guts,
    Power,
}

impl CardType {
    pub fn as_str(&self) -> &'static str {
        match self {
            CardType::Group => "Group",
            CardType::Pal => "Pal",
            CardType::Speed => "Speed",
            CardType::Wit => "Wit",
            CardType::Stamina => "Stamina",
            CardType::Guts => "Guts",
            CardType::Power => "Power",
        }
    }
    pub const ALL: [CardType; 7] = [
        CardType::Group,
        CardType::Pal,
        CardType::Speed,
        CardType::Wit,
        CardType::Stamina,
        CardType::Guts,
        CardType::Power,
    ];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Rarity {
    SSR,
    SR,
}

impl Rarity {
    pub fn as_str(&self) -> &'static str {
        match self {
            Rarity::SSR => "SSR",
            Rarity::SR => "SR",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Style {
    Front,
    Pace,
    Late,
    End,
}

impl Style {
    pub fn as_str(&self) -> &'static str {
        match self {
            Style::Front => "Front",
            Style::Pace => "Pace",
            Style::Late => "Late",
            Style::End => "End",
        }
    }
    pub const ALL: [Style; 4] = [Style::Front, Style::Pace, Style::Late, Style::End];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum FragColor {
    R,
    B,
    Y,
}

impl FragColor {
    pub fn label(&self) -> &'static str {
        match self {
            FragColor::R => "Red",
            FragColor::B => "Blue",
            FragColor::Y => "Yellow",
        }
    }
    pub fn upper(&self) -> &'static str {
        match self {
            FragColor::R => "RED",
            FragColor::B => "BLUE",
            FragColor::Y => "YELLOW",
        }
    }
    pub fn short(&self) -> &'static str {
        match self {
            FragColor::R => "R",
            FragColor::B => "B",
            FragColor::Y => "Y",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FragType {
    Stat,
    Sp,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Shard {
    pub color: FragColor,
    pub frag_type: FragType,
}

#[derive(Debug, Clone)]
pub struct CardDef {
    pub id: &'static str,
    pub name: &'static str,
    pub aliases: &'static [&'static str],
    pub card_type: CardType,
    pub rarity: Rarity,
    pub hl: u8,
    pub rb: u8,
    pub sp_bonus: u8,
    pub power: f32,
    pub zero_bond: bool,
    pub gold_skill: &'static str,
    pub tier: &'static str,
    pub pull_verdict: &'static str,
    pub note: &'static str,
}

fn default_custom_fb() -> u8 { 25 }
fn default_custom_te() -> u8 { 5 }
fn default_custom_me() -> u8 { 20 }
fn default_custom_sprio() -> u8 { 35 }
fn default_custom_ib() -> u8 { 20 }

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CustomCard {
    pub id: String,
    pub name: String,
    pub card_type: CardType,
    pub rarity: Rarity,
    pub hl: u8,
    pub rb: u8,
    pub sp_bonus: u8,
    pub power: f32,
    #[serde(default = "default_custom_fb")]
    pub fb: u8,
    #[serde(default = "default_custom_te")]
    pub te: u8,
    #[serde(default = "default_custom_me")]
    pub mood_eff: u8,
    #[serde(default = "default_custom_sprio")]
    pub sprio: u8,
    #[serde(default = "default_custom_ib")]
    pub init_bond: u8,
    pub note: String,
}

#[derive(Debug, Clone)]
pub struct CardInfo {
    pub id: String,
    pub name: String,
    pub aliases: Vec<String>,
    pub card_type: CardType,
    pub rarity: Rarity,
    pub hl: u8,
    pub rb: u8,
    pub sp_bonus: u8,
    pub power: f32,
    pub zero_bond: bool,
    pub fb: u8,
    pub te: u8,
    pub mood_eff: u8,
    pub sprio: u8,
    pub init_bond: u8,
    pub gold_skill: String,
    pub tier: String,
    pub pull_verdict: String,
    pub note: String,
}

impl From<&CardDef> for CardInfo {
    fn from(c: &CardDef) -> Self {
        Self {
            id: c.id.to_string(),
            name: c.name.to_string(),
            aliases: c.aliases.iter().map(|s| s.to_string()).collect(),
            card_type: c.card_type,
            rarity: c.rarity,
            hl: c.hl,
            rb: c.rb,
            sp_bonus: c.sp_bonus,
            power: c.power,
            zero_bond: c.zero_bond,
            fb: 0,
            te: 0,
            mood_eff: 0,
            sprio: 0,
            init_bond: 0,
            gold_skill: c.gold_skill.to_string(),
            tier: c.tier.to_string(),
            pull_verdict: c.pull_verdict.to_string(),
            note: c.note.to_string(),
        }
    }
}

impl From<&CustomCard> for CardInfo {
    fn from(c: &CustomCard) -> Self {
        Self {
            id: c.id.clone(),
            name: c.name.clone(),
            aliases: vec![],
            card_type: c.card_type,
            rarity: c.rarity,
            hl: c.hl,
            rb: c.rb,
            sp_bonus: c.sp_bonus,
            power: c.power,
            zero_bond: c.init_bond == 0,
            fb: c.fb,
            te: c.te,
            mood_eff: c.mood_eff,
            sprio: c.sprio,
            init_bond: c.init_bond,
            gold_skill: String::new(),
            tier: "Custom".to_string(),
            pull_verdict: "Owned".to_string(),
            note: c.note.clone(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct UmaDef {
    pub id: &'static str,
    pub name: &'static str,
    pub style: Style,
    pub growth: [u8; 5], // Spd, Stam, Pow, Guts, Wit
    pub unique_is_speed: bool,
    pub best_dists: &'static str,
    pub evo_tier: &'static str,
    pub evo_skills: &'static str,
    pub schedule_alert: &'static str,
    pub recommended_inherits: &'static str,
}

#[derive(Debug, Clone)]
pub struct EventChoice {
    pub label: &'static str,
    pub effects: &'static str,
    pub advice: &'static str,
}

#[derive(Debug, Clone)]
pub struct EventDef {
    pub id: &'static str,
    pub category: &'static str,
    pub name: &'static str,
    pub trigger: &'static str,
    pub choices: &'static [EventChoice],
}

#[derive(Debug, Clone)]
pub struct SkillDef {
    pub id: &'static str,
    pub name: &'static str,
    pub base_sp: u32,
    pub tier: &'static str,
    pub timing: &'static str,
    pub verdict: &'static str,
    pub is_trap: bool,
    pub note: &'static str,
}

#[derive(Debug, Clone)]
pub struct TargetDef {
    pub id: &'static str,
    pub label: &'static str,
    pub short: &'static str,
    pub window: &'static str,
    pub track: &'static str,
    pub dist: &'static str,
    pub surf: &'static str,
    pub firm: bool,
    pub is_loh: bool,
    pub stats: [u32; 5],
    pub pink: &'static str,
    pub mech: &'static str,
    pub top_umas: &'static str,
    pub notes: &'static str,
}

#[derive(Debug, Clone)]
pub struct UniqueInheritDef {
    pub id: &'static str,
    pub name: &'static str,
    pub style: &'static str,
    pub note: &'static str,
}

#[derive(Debug, Clone)]
pub struct PhaseDef {
    pub id: &'static str,
    pub label: &'static str,
    pub stage: &'static str, // "jr", "cl", "sr", "fin"
    pub goal_bursts: u8,
    pub no_shards: bool,
    pub is_summer: bool,
    pub is_red_setup: bool,
    pub special_race: Option<&'static str>,
    pub is_finale_extra: bool,
    pub is_finale_t0: bool,
}

#[derive(Debug, Clone)]
pub struct StaminaRow {
    pub track: &'static str,
    pub g0: &'static str,
    pub g1: &'static str,
    pub g2: &'static str,
    pub adj: &'static str,
}

pub const TE_BY_LVL: [u32; 6] = [0, 5, 8, 11, 13, 15];
pub const EN_RED_BY_LVL: [u32; 6] = [0, 10, 15, 18, 20, 23];
pub const HINT_FREQ_BY_LVL: [u32; 6] = [0, 20, 25, 30, 33, 35];
pub const EVT_GAIN_BY_LVL: [u32; 6] = [0, 10, 15, 20, 23, 25];
pub const GM_CAPS: [u32; 5] = [1500, 1400, 1500, 1300, 1300];
pub const HINT_DISCOUNTS: [f32; 6] = [0.0, 0.10, 0.20, 0.30, 0.35, 0.40];
pub const STAT_NAMES: [&str; 5] = ["Speed", "Stamina", "Power", "Guts", "Wit"];
pub const STAT_SHORT: [&str; 5] = ["Spd", "Stam", "Pow", "Guts", "Wit"];

/// [facility 0..5][level 0..6 (Lv1..Lv5, index 5 = Red Wisdom Lv6)][Spd, Stam, Pow, Guts, Wit, SP]
pub const GM_BASE_TRAINING: [[[u8; 6]; 6]; 5] = [
    // Speed
    [[10,0,3,0,0,5],[11,0,3,0,0,5],[12,0,3,0,0,5],[13,0,4,0,0,5],[14,0,5,0,0,5],[15,0,6,0,0,5]],
    // Stamina
    [[0,8,0,6,0,5],[0,9,0,6,0,5],[0,10,0,6,0,5],[0,11,0,7,0,5],[0,12,0,8,0,5],[0,13,0,9,0,5]],
    // Power
    [[0,4,9,0,0,5],[0,4,10,0,0,5],[0,4,11,0,0,5],[0,5,12,0,0,5],[0,6,13,0,0,5],[0,7,14,0,0,5]],
    // Guts
    [[2,0,3,9,0,5],[2,0,3,10,0,5],[2,0,3,11,0,5],[3,0,3,12,0,5],[3,0,4,13,0,5],[4,0,5,14,0,5]],
    // Wit
    [[2,0,0,0,8,5],[2,0,0,0,9,5],[2,0,0,0,10,5],[3,0,0,0,11,5],[4,0,0,0,12,5],[5,0,0,0,13,5]],
];

/// Base energy delta [facility 0..5][level 0..6]
pub const GM_BASE_ENERGY: [[i8; 6]; 5] = [
    [-19, -20, -21, -23, -25, -25],
    [-20, -21, -22, -24, -26, -26],
    [-20, -21, -22, -24, -26, -26],
    [-20, -21, -22, -24, -26, -26],
    [  5,   5,   5,   5,   5,   5],
];

pub const CARDS: &[CardDef] = &[
    CardDef {
        id: "prog", name: "Progenitors & Guides", aliases: &["progenitors", "ancestors", "guides", "three goddesses", "chasing eternal glory"],
        card_type: CardType::Group, rarity: Rarity::SSR, hl: 0, rb: 0, sp_bonus: 1, power: 100.0, zero_bond: false,
        gold_skill: "Divine Speed", tier: "SS (MUST)", pull_verdict: "MUST PULL (Merged Dec 1–25)",
        note: "Mandatory Scenario Link! 0% RB, +1 Spd/Stam/Pow at 1LB+, +1 SP in Pure Passion. 0LB usable; LB1+ ideal.",
    },
    CardDef {
        id: "ramonu", name: "Mejiro Ramonu", aliases: &["ramonu", "radiant"],
        card_type: CardType::Wit, rarity: Rarity::SSR, hl: 4, rb: 5, sp_bonus: 1, power: 98.0, zero_bond: false,
        gold_skill: "Superb Gait", tier: "SS (MUST)", pull_verdict: "MUST PULL MLB (Merged Dec 1–25)",
        note: "Slot #1 HL4 queen! +4% TE per Speed skill (max +20% at 5). +2 Wit / +1 SP Bonus at MLB.",
    },
    CardDef {
        id: "kitasan", name: "Kitasan Black", aliases: &["kitasan", "fire at my heels"],
        card_type: CardType::Speed, rarity: Rarity::SSR, hl: 2, rb: 5, sp_bonus: 0, power: 92.0, zero_bond: false,
        gold_skill: "Professor of Curvature", tier: "SS", pull_verdict: "Core (LB3+/MLB)",
        note: "Universal Speed stat king (116 eff SPrio, 15% TE, 30% Mood). Needs LB3+/MLB to beat top SRs.",
    },
    CardDef {
        id: "tachyon_spd", name: "Agnes Tachyon", aliases: &["tachyon speed", "q≠0", "agnes tachyon ssr"],
        card_type: CardType::Speed, rarity: Rarity::SSR, hl: 3, rb: 0, sp_bonus: 2, power: 90.0, zero_bond: false,
        gold_skill: "Pace Chaser Corners", tier: "SS", pull_verdict: "Strong Pace/Med",
        note: "Top Pace/Med Speed card: 44% eff FB, 80 SPrio, +1 Spd / +2 SP Bonus, HL3 hints (0% RB).",
    },
    CardDef {
        id: "maruzensky_spd", name: "Maruzensky", aliases: &["maruzensky speed", "maru speed"],
        card_type: CardType::Speed, rarity: Rarity::SSR, hl: 2, rb: 5, sp_bonus: 0, power: 91.0, zero_bond: false,
        gold_skill: "Top Runner", tier: "SS", pull_verdict: "Front Core (Rerun Mar)",
        note: "Front Runner Speed king: +5% TE per facility level (up to +25% at Lv5), +1 Spd / +1 Pow.",
    },
    CardDef {
        id: "fuku_spd", name: "Matikanefukukitaru", aliases: &["fukukitaru speed", "fuku speed"],
        card_type: CardType::Speed, rarity: Rarity::SSR, hl: 0, rb: 10, sp_bonus: 0, power: 83.0, zero_bond: false,
        gold_skill: "Right-Handed", tier: "S", pull_verdict: "Luxury High-Roll",
        note: "High-roll luxury: +30 all init stats, 10% RB, −10% En/Fail.",
    },
    CardDef {
        id: "eishin_spd", name: "Eishin Flash", aliases: &["eishin speed"],
        card_type: CardType::Speed, rarity: Rarity::SSR, hl: 2, rb: 0, sp_bonus: 1, power: 82.0, zero_bond: false,
        gold_skill: "Take the Chance", tier: "S", pull_verdict: "Late/Med Option",
        note: "Late/Med Speed; +2 Spd / +2 Pow / +1 SP Bonus when bonded (0% RB).",
    },
    CardDef {
        id: "marvelous_spd", name: "Marvelous Sunday", aliases: &["marvelous speed"],
        card_type: CardType::Speed, rarity: Rarity::SSR, hl: 3, rb: 5, sp_bonus: 1, power: 82.0, zero_bond: false,
        gold_skill: "Take the Chance", tier: "S", pull_verdict: "Late/End Option",
        note: "Late/End Speed; 5% RB, +15% TE when bonded, HL3.",
    },
    CardDef {
        id: "pocket_spd", name: "Jungle Pocket [Jan]", aliases: &["jungle pocket ssr", "pocket speed"],
        card_type: CardType::Speed, rarity: Rarity::SSR, hl: 2, rb: 10, sp_bonus: 1, power: 90.0, zero_bond: false,
        gold_skill: "Rising Pulse", tier: "SS (Jan)", pull_verdict: "BACKLINER (Skip if saving Pasa)",
        note: "Upcoming Jan 2027! Strongest backliner Speed card (10% RB, +3 Spd bonded, +1 Pow/+1 SP).",
    },
    CardDef {
        id: "sweep_sr", name: "Sweep Tosho", aliases: &["sweep", "tosho sr"],
        card_type: CardType::Speed, rarity: Rarity::SR, hl: 0, rb: 5, sp_bonus: 1, power: 75.0, zero_bond: false,
        gold_skill: "—", tier: "F2P S", pull_verdict: "Top Budget SR",
        note: "Top F2P Speed stat stick (30% FB, 10% TE, 40% Mood, 50 SPrio, +1 SP at MLB).",
    },
    CardDef {
        id: "shinko_sr", name: "Shinko Windy", aliases: &["shinko", "windy sr"],
        card_type: CardType::Speed, rarity: Rarity::SR, hl: 0, rb: 10, sp_bonus: 0, power: 76.0, zero_bond: false,
        gold_skill: "—", tier: "F2P S", pull_verdict: "Top Budget SR",
        note: "Beats 0–1LB Kitasan! 37.5% eff FB, 10% RB, +1 Spd Bonus at MLB.",
    },
    CardDef {
        id: "pocket_sr", name: "Jungle Pocket", aliases: &["pocket sr"],
        card_type: CardType::Speed, rarity: Rarity::SR, hl: 2, rb: 5, sp_bonus: 1, power: 72.0, zero_bond: false,
        gold_skill: "—", tier: "F2P A", pull_verdict: "Budget End SR",
        note: "Budget Straightaway Spurt hint source (37.5% eff FB, +1 Pow/+1 SP).",
    },
    CardDef {
        id: "katsuragi", name: "Katsuragi Ace (Free)", aliases: &["katsuragi ace"],
        card_type: CardType::Speed, rarity: Rarity::SSR, hl: 1, rb: 5, sp_bonus: 1, power: 68.0, zero_bond: false,
        gold_skill: "Unyielding", tier: "Welfare B", pull_verdict: "FREE GM Event",
        note: "Free GM event welfare (2LB+ unique: +2 Spd when bonded); Front/Med filler.",
    },
    CardDef {
        id: "finemo", name: "Fine Motion", aliases: &["fine motion", "finemo"],
        card_type: CardType::Wit, rarity: Rarity::SSR, hl: 0, rb: 10, sp_bonus: 0, power: 88.0, zero_bond: false,
        gold_skill: "Speed Star", tier: "S", pull_verdict: "Core #2 Wit",
        note: "Universal #2 Wit (15% TE, 37.5% eff FB, 10% RB at MLB).",
    },
    CardDef {
        id: "mr_cb", name: "Mr. C.B.", aliases: &["mr cb", "mr. c.b."],
        card_type: CardType::Wit, rarity: Rarity::SSR, hl: 2, rb: 5, sp_bonus: 1, power: 86.0, zero_bond: false,
        gold_skill: "Encroaching Shadow", tier: "S", pull_verdict: "End Closer Queen",
        note: "End Closer queen (Encroaching Shadow / Straightaway Spurt / Intense Gaze for End debuffers); +1 Spd/+2 Wit/+1 SP bonded.",
    },
    CardDef {
        id: "oguri_wit", name: "Oguri Cap", aliases: &["oguri wit"],
        card_type: CardType::Wit, rarity: Rarity::SSR, hl: 2, rb: 5, sp_bonus: 0, power: 84.0, zero_bond: false,
        gold_skill: "Unstoppable", tier: "S", pull_verdict: "Pace/Med Option",
        note: "Pace/Med Wit; +5 initial bond to all deck cards (35% FB, 10% TE, +1 Spd/+2 Wit).",
    },
    CardDef {
        id: "sirius_wit", name: "Sirius Symboli", aliases: &["sirius wit"],
        card_type: CardType::Wit, rarity: Rarity::SSR, hl: 1, rb: 10, sp_bonus: 0, power: 82.0, zero_bond: false,
        gold_skill: "From the Brink", tier: "S", pull_verdict: "Late/Med Option",
        note: "Late/Med Wit; From the Brink, 60% Mood, 10% RB, ramping FB (+3%..+15%).",
    },
    CardDef {
        id: "bourbon_wit", name: "Mihono Bourbon [Jan]", aliases: &["bourbon wit", "mihono bourbon ssr"],
        card_type: CardType::Wit, rarity: Rarity::SSR, hl: 2, rb: 0, sp_bonus: 0, power: 92.0, zero_bond: false,
        gold_skill: "Solid Preparation", tier: "SS (Jan)", pull_verdict: "FRONT MUST-PULL (Jan 2027)",
        note: "Upcoming Jan 2027! Front Must-Pull (Solid Preparation / Groundwork + 15% TE, +1 Spd/+2 Wit).",
    },
    CardDef {
        id: "daiwa_wit_sr", name: "Daiwa Scarlet", aliases: &["daiwa wit sr"],
        card_type: CardType::Wit, rarity: Rarity::SR, hl: 2, rb: 5, sp_bonus: 0, power: 74.0, zero_bond: false,
        gold_skill: "—", tier: "F2P S", pull_verdict: "Top Budget Wit",
        note: "Top F2P Wit stat stick (40 init bond, 55% Mood, 50 SPrio).",
    },
    CardDef {
        id: "marvelous_wit_sr", name: "Marvelous Sunday", aliases: &["marvelous wit sr"],
        card_type: CardType::Wit, rarity: Rarity::SR, hl: 2, rb: 10, sp_bonus: 0, power: 73.0, zero_bond: false,
        gold_skill: "—", tier: "F2P A / Debuff SS", pull_verdict: "Budget Wit / Debuff MVP",
        note: "CM Debuffer MVP: Hesitant Front Runners + Hesitant Pace Chasers hints! 10% RB, 55% Mood, HL2.",
    },
    CardDef {
        id: "fuku_wit_sr", name: "Matikanefukukitaru", aliases: &["fuku wit sr"],
        card_type: CardType::Wit, rarity: Rarity::SR, hl: 2, rb: 0, sp_bonus: 0, power: 70.0, zero_bond: false,
        gold_skill: "—", tier: "F2P A", pull_verdict: "Budget Wit",
        note: "Good hints & energy (40 init bond, 32% eff FB, 50% Mood, HL2).",
    },
    CardDef {
        id: "creek", name: "Super Creek", aliases: &["super creek", "creek"],
        card_type: CardType::Stamina, rarity: Rarity::SSR, hl: 0, rb: 10, sp_bonus: 0, power: 88.0, zero_bond: false,
        gold_skill: "Swinging Maestro", tier: "SS", pull_verdict: "Universal Stam",
        note: "Universal Stamina; Swinging Maestro. 0 init bond at 0–2LB; 15/30 at 3LB/MLB!",
    },
    CardDef {
        id: "mcqueen_stam", name: "Mejiro McQueen [Dec 27]", aliases: &["mcqueen stam", "mejiro mcqueen ssr"],
        card_type: CardType::Stamina, rarity: Rarity::SSR, hl: 1, rb: 5, sp_bonus: 1, power: 92.0, zero_bond: false,
        gold_skill: "Light-Footed as a Hare", tier: "SS (Dec 27)", pull_verdict: "BORROW #1 LONG (Dec 27)",
        note: "#1 Long Stamina borrow for CM24 Kyoto 3200m! +3 Stam bonded, 80 SPrio, 35% FB.",
    },
    CardDef {
        id: "palmer_stam", name: "Mejiro Palmer", aliases: &["palmer stam"],
        card_type: CardType::Stamina, rarity: Rarity::SSR, hl: 2, rb: 0, sp_bonus: 1, power: 80.0, zero_bond: false,
        gold_skill: "Taking the Lead", tier: "S", pull_verdict: "Front Stam",
        note: "Front Runner; Taking the Lead (15% TE, 80 SPrio, +1 SP Bonus, 0% RB).",
    },
    CardDef {
        id: "kris_stam", name: "Symboli Kris S", aliases: &["kris s stam"],
        card_type: CardType::Stamina, rarity: Rarity::SSR, hl: 2, rb: 5, sp_bonus: 1, power: 82.0, zero_bond: false,
        gold_skill: "No Stopping Me / Claw", tier: "S", pull_verdict: "Long Late",
        note: "Long Late; No Stopping Me / Claw Forward (+2 Guts bonded, +1 SP Bonus).",
    },
    CardDef {
        id: "cafe_stam_sr", name: "Manhattan Cafe", aliases: &["cafe sr"],
        card_type: CardType::Stamina, rarity: Rarity::SR, hl: 2, rb: 10, sp_bonus: 0, power: 73.0, zero_bond: false,
        gold_skill: "—", tier: "F2P A", pull_verdict: "Best F2P Stam",
        note: "Best F2P Long Stamina card (80 eff SPrio, 10% RB, +1 Stam Bonus).",
    },
    CardDef {
        id: "mayano_stam_sr", name: "Mayano Top Gun", aliases: &["mayano sr"],
        card_type: CardType::Stamina, rarity: Rarity::SR, hl: 0, rb: 5, sp_bonus: 1, power: 71.0, zero_bond: true,
        gold_skill: "—", tier: "F2P A", pull_verdict: "Budget Stam",
        note: "High output (37.5% eff FB, 10% TE, +1 SP) but 0 init bond!",
    },
    CardDef {
        id: "haru", name: "Haru Urara (FP Shop)", aliases: &["haru urara", "haru guts"],
        card_type: CardType::Guts, rarity: Rarity::SSR, hl: 0, rb: 10, sp_bonus: 1, power: 90.0, zero_bond: true,
        gold_skill: "Indomitable", tier: "SS (FREE)", pull_verdict: "FREE FP SHOP MLB",
        note: "FREE FP Shop! 10% RB, +1 SP Bonus, 15% TE, 32% eff FB, 30% Mood. 0 init bond — force early Blue!",
    },
    CardDef {
        id: "kris_guts", name: "Symboli Kris S (Free)", aliases: &["kris guts", "unyielding resolve"],
        card_type: CardType::Guts, rarity: Rarity::SSR, hl: 2, rb: 0, sp_bonus: 1, power: 82.0, zero_bond: false,
        gold_skill: "Burning Soul", tier: "S (FREE)", pull_verdict: "FREE 2nd Anni MLB",
        note: "FREE 2nd Anni MLB! +2 Guts bonded (2LB+ unique) / +1 SP, 10% TE, 65 SPrio, 0% RB.",
    },
    CardDef {
        id: "ks_miracle", name: "K.S. Miracle", aliases: &["ks miracle", "k.s. miracle"],
        card_type: CardType::Guts, rarity: Rarity::SSR, hl: 2, rb: 5, sp_bonus: 0, power: 85.0, zero_bond: false,
        gold_skill: "Head-On", tier: "S", pull_verdict: "Pace Guts",
        note: "Pace Chaser Guts; Head-On (+2 Pow bonded, +1 Guts, 50% Mood).",
    },
    CardDef {
        id: "yaeno_guts", name: "Yaeno Muteki", aliases: &["yaeno"],
        card_type: CardType::Guts, rarity: Rarity::SSR, hl: 2, rb: 5, sp_bonus: 1, power: 84.0, zero_bond: false,
        gold_skill: "Playtime's Over!", tier: "S", pull_verdict: "Front/Pace Guts",
        note: "Front/Pace mid-race Guts (+3 Guts bonded, +1 SP, 10% TE, 0 SPrio roamer).",
    },
    CardDef {
        id: "ines_guts", name: "Ines Fujin", aliases: &["ines guts"],
        card_type: CardType::Guts, rarity: Rarity::SSR, hl: 3, rb: 5, sp_bonus: 0, power: 82.0, zero_bond: false,
        gold_skill: "Top Gear", tier: "S", pull_verdict: "Front Stat Stick",
        note: "Front stat-stick Guts (15% TE, 80 SPrio, +1 Spd Bonus, HL3).",
    },
    CardDef {
        id: "ticket_guts", name: "Winning Ticket", aliases: &["winning ticket", "ticket guts"],
        card_type: CardType::Guts, rarity: Rarity::SSR, hl: 3, rb: 10, sp_bonus: 0, power: 82.0, zero_bond: false,
        gold_skill: "On Your Left!", tier: "S", pull_verdict: "Late Guts",
        note: "Late Surger Guts (32% eff FB, 10% RB, 40% Mood, HL3).",
    },
    CardDef {
        id: "gold_city", name: "Gold City [Feb]", aliases: &["gold city guts", "high voltage"],
        card_type: CardType::Guts, rarity: Rarity::SSR, hl: 2, rb: 5, sp_bonus: 0, power: 92.0, zero_bond: false,
        gold_skill: "High Voltage", tier: "SS (Feb)", pull_verdict: "BORROW / MILE MUST (Feb 2027)",
        note: "Upcoming Feb 2027! Mile High Voltage (#1–5 accel), +3 Guts bonded, +1 Pow.",
    },
    CardDef {
        id: "air_groove_sr", name: "Air Groove", aliases: &["air groove sr"],
        card_type: CardType::Guts, rarity: Rarity::SR, hl: 2, rb: 10, sp_bonus: 0, power: 75.0, zero_bond: false,
        gold_skill: "—", tier: "F2P S", pull_verdict: "Best Budget Guts",
        note: "10% TE, 10% RB, 45% Mood, 60 SPrio — also gives Hesitant/Flustered End Closers debuffs!",
    },
    CardDef {
        id: "oguri_guts_sr", name: "Oguri Cap", aliases: &["oguri guts sr"],
        card_type: CardType::Guts, rarity: Rarity::SR, hl: 2, rb: 10, sp_bonus: 0, power: 74.0, zero_bond: false,
        gold_skill: "—", tier: "F2P A", pull_verdict: "Budget Guts",
        note: "+1 Spd / +1 Pow Bonus, 30% FB, 10% RB budget Guts.",
    },
    CardDef {
        id: "ruby_pow", name: "Daiichi Ruby", aliases: &["daiichi ruby power", "ruby ssr"],
        card_type: CardType::Power, rarity: Rarity::SSR, hl: 0, rb: 0, sp_bonus: 1, power: 84.0, zero_bond: false,
        gold_skill: "Lightning Surge", tier: "S", pull_verdict: "Sprint/Mile Niche",
        note: "Sprint/Mile Lightning Surge (+2 Pow bonded, +1 SP Bonus, 80 SPrio, 0% RB).",
    },
    CardDef {
        id: "el_pow", name: "El Condor Pasa", aliases: &["el condor power"],
        card_type: CardType::Power, rarity: Rarity::SSR, hl: 0, rb: 10, sp_bonus: 0, power: 81.0, zero_bond: false,
        gold_skill: "Killer Tunes", tier: "S", pull_verdict: "10% RB Power",
        note: "10% RB, 80 eff SPrio, 32% eff FB, Killer Tunes. (Save 300+ pulls for Apr 2027 Pasa Speed!)",
    },
    CardDef {
        id: "nature_pow", name: "Nice Nature [Dec 27]", aliases: &["nice nature power", "nature ssr"],
        card_type: CardType::Power, rarity: Rarity::SSR, hl: 3, rb: 5, sp_bonus: 1, power: 85.0, zero_bond: false,
        gold_skill: "Perfect Spot!", tier: "Parent SS", pull_verdict: "BORROW / PARENT (Dec 27)",
        note: "Parent loop god! +3 Pow bonded, +1 Stam/+1 SP, HL3 Nimble Nav / Tail Held High / Slipstream.",
    },
    CardDef {
        id: "pasa_spd", name: "El Condor Pasa Speed [Apr 27]", aliases: &["pasa speed", "l'arc pasa"],
        card_type: CardType::Speed, rarity: Rarity::SSR, hl: 3, rb: 5, sp_bonus: 2, power: 99.0, zero_bond: false,
        gold_skill: "Project L'Arc Meta", tier: "FUTURE SS+", pull_verdict: "SAVE 300+ PULLS (Apr 2027!)",
        note: "Every account's #1 future target! +1 all stats/SP bonded, +1 Spd/+1 SP, HL3. Lasts ~1 year!",
    },
    CardDef {
        id: "gold_city_spd", name: "Gold City (Run(my)way)", aliases: &["gold city speed", "run my way", "keen eye"],
        card_type: CardType::Speed, rarity: Rarity::SSR, hl: 4, rb: 10, sp_bonus: 0, power: 72.0, zero_bond: false,
        gold_skill: "Keen Eye", tier: "Debuff SS", pull_verdict: "DEBUFF BORROW (Med 564+Dom)",
        note: "Required for Keen Eye on Dominator + 564 Escapades Med debuffers! HL4, 10% RB, +50 En; skip on Long.",
    },
    CardDef {
        id: "rudolf_stam_ssr", name: "Symboli Rudolf", aliases: &["rudolf stam ssr", "symboli rudolf ssr"],
        card_type: CardType::Stamina, rarity: Rarity::SSR, hl: 3, rb: 10, sp_bonus: 0, power: 75.0, zero_bond: false,
        gold_skill: "Tether / Subdued ×4", tier: "Debuff SS", pull_verdict: "Best Debuff Stam",
        note: "Best Subdued ×4 + Tether hint card (HL3, 10% RB, 50% HF). Prefer over R Wit Rudolf!",
    },
    CardDef {
        id: "rudolf_stam_sr", name: "Symboli Rudolf", aliases: &["rudolf stam sr", "symboli rudolf sr"],
        card_type: CardType::Stamina, rarity: Rarity::SR, hl: 2, rb: 5, sp_bonus: 1, power: 70.0, zero_bond: false,
        gold_skill: "—", tier: "Debuff S (F2P)", pull_verdict: "Budget Subdued + Tether",
        note: "Budget Subdued + Tether hints (HL2, 40% HF, +1 SP Bonus). Better than R Wit Rudolf!",
    },
    CardDef {
        id: "seiun_wit_sr", name: "Seiun Sky", aliases: &["seiun wit sr", "seiun sky wit"],
        card_type: CardType::Wit, rarity: Rarity::SR, hl: 2, rb: 5, sp_bonus: 1, power: 72.0, zero_bond: false,
        gold_skill: "—", tier: "Debuff S (F2P)", pull_verdict: "Hesitant Late Wit",
        note: "Hesitant Late Surgers hints + strong F2P Wit (10% TE, 50% Mood, +1 SP Bonus, HL2).",
    },
    CardDef {
        id: "nature_wit_sr", name: "Nice Nature", aliases: &["nice nature wit sr", "nature wit sr"],
        card_type: CardType::Wit, rarity: Rarity::SR, hl: 0, rb: 5, sp_bonus: 0, power: 70.0, zero_bond: false,
        gold_skill: "—", tier: "Debuff A (F2P)", pull_verdict: "Debuff Wit Flex",
        note: "Hesitant Late / Sharp Gaze / Murmur hints + 15% TE (cannot use when training Nice Nature).",
    },
    CardDef {
        id: "aoi_pal_sr", name: "Aoi Kiryuin", aliases: &["aoi kiryuin", "aoi pal"],
        card_type: CardType::Pal, rarity: Rarity::SR, hl: 0, rb: 0, sp_bonus: 0, power: 70.0, zero_bond: false,
        gold_skill: "—", tier: "Debuff S (F2P)", pull_verdict: "Hesitant End + 240 SP",
        note: "Pal card: Hesitant End Closers + Subdued Front Runners + ~240 event SP & −25% En / −35% Fail!",
    },
    CardDef {
        id: "rice_stam_ssr", name: "Rice Shower (Story)", aliases: &["rice shower story", "rice stam ssr"],
        card_type: CardType::Stamina, rarity: Rarity::SSR, hl: 2, rb: 5, sp_bonus: 0, power: 70.0, zero_bond: false,
        gold_skill: "—", tier: "Debuff A (FREE)", pull_verdict: "FREE Story Welfare",
        note: "Subdued/Flustered Pace Chasers hints! 2LB+ unique unlocks +10% FB & +20% Hint Freq.",
    },
    CardDef {
        id: "yaeno_pow", name: "Yaeno Muteki", aliases: &["yaeno power", "yaeno muteki pow"],
        card_type: CardType::Power, rarity: Rarity::SSR, hl: 4, rb: 10, sp_bonus: 0, power: 82.0, zero_bond: false,
        gold_skill: "Playtime / Late Debuffs", tier: "Debuff S", pull_verdict: "Event 1: Late Debuffs",
        note: "Event 1 GUARANTEES Hesitant Late Surgers + Subdued Late Surgers! HL4, 60% HF, 10% RB, 10% TE.",
    },
];

pub const UMAS: &[UmaDef] = &[
    UmaDef { id: "oguri", name: "Oguri Cap (OG)", style: Style::Pace, growth: [20, 0, 10, 0, 0], unique_is_speed: true, best_dists: "Sprint/Mile/Med/Dirt", evo_tier: "A", evo_skills: "Gourmand / Triumphant Pulse", schedule_alert: "", recommended_inherits: "Banquet / Shooting Star / SFV" },
    UmaDef { id: "ny_kitasan", name: "NY Kitasan Black", style: Style::Front, growth: [20, 0, 0, 0, 10], unique_is_speed: true, best_dists: "Med/Long", evo_tier: "S", evo_skills: "Bring on the Banquet! (Current Spd)", schedule_alert: "CM23 #1 threat! Current Speed unique works inside Nakayama 2000m Accel Zone.", recommended_inherits: "Angling and Scheming / Red Shift" },
    UmaDef { id: "xoguri", name: "Xmas Oguri Cap", style: Style::Pace, growth: [15, 15, 0, 0, 0], unique_is_speed: true, best_dists: "Med/Dirt", evo_tier: "S", evo_skills: "Festive Miracle (Triple 7s)", schedule_alert: "TRAP: Divine Speed's 1.5% heal can prematurely trigger Festive Miracle and desync her accel! Run standard Pace Chaser w/ 3 rec if buying.", recommended_inherits: "Banquet / SFV / U=ma2" },
    UmaDef { id: "mr_cb", name: "Mr. C.B.", style: Style::End, growth: [10, 10, 0, 0, 10], unique_is_speed: true, best_dists: "Long/Med", evo_tier: "S", evo_skills: "Encroaching Shadow + Beautiful Form", schedule_alert: "Classic Arima Kinen secret event aligns directly with Classic Late Dec Red Burst!", recommended_inherits: "Moving Past / Iron!" },
    UmaDef { id: "taishin", name: "Narita Taishin", style: Style::End, growth: [10, 0, 0, 20, 0], unique_is_speed: true, best_dists: "Long/Med", evo_tier: "S", evo_skills: "Encroaching Shadow", schedule_alert: "Nikkei Sho secret (+25 All, +80 SP, Practice Perfect ◎) + scripted −2 Mood / Practice Poor! Hit Cl Late Dec Red then dash 5 turns. SAVE Godolphin Cleanse!", recommended_inherits: "Moving Past / Iron!" },
    UmaDef { id: "kitasan", name: "Kitasan Black (OG)", style: Style::Front, growth: [20, 10, 0, 0, 0], unique_is_speed: true, best_dists: "Med/Long", evo_tier: "A", evo_skills: "Triple Crown secret", schedule_alert: "Crowded Autumn objective races before Arima Kinen! Avoid 0 or 4 shards before forced 2× races.", recommended_inherits: "Angling / Banquet" },
    UmaDef { id: "satono", name: "Satono Diamond", style: Style::Late, growth: [0, 15, 0, 0, 15], unique_is_speed: true, best_dists: "Long/Med", evo_tier: "A", evo_skills: "Autumn Triple Crown", schedule_alert: "Back-to-back Senior October objective races! Set Red Slot #1 no later than Early September!", recommended_inherits: "Moving Past / Iron! / Claw" },
    UmaDef { id: "ardan", name: "Mejiro Ardan", style: Style::Pace, growth: [10, 0, 0, 0, 20], unique_is_speed: true, best_dists: "Med/Mile", evo_tier: "A", evo_skills: "Ballroom/OG Med Pace", schedule_alert: "Senior Mainichi Okan → Tenno Sho Aut. back-to-back! Set Red #1 in Early September. +20% Wit lets you drop 2nd Wit card.", recommended_inherits: "Banquet / Shooting Star" },
    UmaDef { id: "daiwa", name: "Daiwa Scarlet", style: Style::Front, growth: [10, 0, 0, 20, 0], unique_is_speed: true, best_dists: "Med/Mile", evo_tier: "A", evo_skills: "Head-On / NN secret", schedule_alert: "Senior Late Dec secret (+15 All, +50 SP, Head-On/NN) triple-dips w/ Arima + SWBC + Red!", recommended_inherits: "Angling / Banquet" },
    UmaDef { id: "machan", name: "Aston Machan", style: Style::Front, growth: [20, 0, 10, 0, 0], unique_is_speed: true, best_dists: "Sprint", evo_tier: "S", evo_skills: "Raise the Pitch (1.2→4.0s!) + Leave a Footprint", schedule_alert: "S-tier 2nd Anni Evo winner! Crushes Sprint starts & LoH #2.", recommended_inherits: "Angling / Blossom" },
    UmaDef { id: "helios", name: "Daitaku Helios", style: Style::Front, growth: [10, 0, 20, 0, 0], unique_is_speed: true, best_dists: "Mile", evo_tier: "A", evo_skills: "LOL I'm on FIRE! + DW I'm on It! (both 2.4→4.0s!)", schedule_alert: "Clean schedule for learning GM! Top Mile powerhouse.", recommended_inherits: "Angling / SFV / Blossom" },
    UmaDef { id: "wed_air", name: "Air Groove (Wedding)", style: Style::Pace, growth: [10, 0, 10, 0, 10], unique_is_speed: true, best_dists: "Mile/Med", evo_tier: "S", evo_skills: "Dignified Empress (2.4→4.0s) + Moonlight Sommelier", schedule_alert: "Fixes Corner Connoisseur gamble w/ guaranteed floor!", recommended_inherits: "SFV / Blossom / Banquet" },
    UmaDef { id: "val_eishin", name: "Eishin Flash (Val.)", style: Style::Late, growth: [10, 0, 10, 0, 10], unique_is_speed: true, best_dists: "Med", evo_tier: "S", evo_skills: "Recipe for Victory + Dark Flash (Dominator → 4s Current Spd!)", schedule_alert: "S-tier Evo rework — turns useless debuff into 4s +0.35 m/s Current Speed nuke!", recommended_inherits: "Moving Past / Iron! / Shooting Star" },
    UmaDef { id: "og_eishin", name: "Eishin Flash (OG)", style: Style::Late, growth: [10, 0, 10, 0, 10], unique_is_speed: true, best_dists: "Med/Mile", evo_tier: "A", evo_skills: "Blinding Magia (0.25 Current) + On My Honor", schedule_alert: "Synergizes strongly with In Body and Mind from GR+WBC+SWBC.", recommended_inherits: "Moving Past / Iron!" },
    UmaDef { id: "ines", name: "Ines Fujin (OG)", style: Style::Front, growth: [10, 0, 0, 20, 0], unique_is_speed: true, best_dists: "Med (2400m)", evo_tier: "S", evo_skills: "Stubborn Sis + Wind God's Wrath", schedule_alert: "#1 on Tokyo 2400m Derby / LoH #1!", recommended_inherits: "Angling / Banquet / Red Shift" },
    UmaDef { id: "copano", name: "Copano Rickey", style: Style::Front, growth: [10, 10, 0, 0, 10], unique_is_speed: true, best_dists: "Dirt Mile/Med", evo_tier: "S", evo_skills: "Green-skill stacking (5–6 greens!)", schedule_alert: "Eternal Dirt Queen! Firm Course Menace counts toward her green stack. Dirt fans: 40k/60k/80k.", recommended_inherits: "Angling / Tarumae / SFV" },
    UmaDef { id: "falco", name: "Smart Falcon", style: Style::Front, growth: [20, 0, 10, 0, 0], unique_is_speed: true, best_dists: "Dirt", evo_tier: "A", evo_skills: "Parade/OG Front Dirt", schedule_alert: "Dirt fan checks: 40k/60k/80k.", recommended_inherits: "Angling / Tarumae" },
    UmaDef { id: "digital", name: "Agnes Digital", style: Style::Late, growth: [10, 0, 20, 0, 0], unique_is_speed: true, best_dists: "Dirt/Mile", evo_tier: "A", evo_skills: "OG & Halloween Dirt Threat", schedule_alert: "Dirt fan checks: 40k/60k/80k.", recommended_inherits: "Moving Past / Tarumae" },
    UmaDef { id: "tarumae", name: "Hokko Tarumae", style: Style::Pace, growth: [10, 10, 0, 0, 10], unique_is_speed: true, best_dists: "Dirt Mile", evo_tier: "A", evo_skills: "Shine On, Tomakomai!", schedule_alert: "10 Dirt G1 secret loves Race Bonus decks! Dirt fans: 40k/60k/80k.", recommended_inherits: "SFV / Blossom" },
    UmaDef { id: "teio", name: "Tokai Teio (OG)", style: Style::Pace, growth: [20, 10, 0, 0, 0], unique_is_speed: true, best_dists: "Med", evo_tier: "A", evo_skills: "Spring Triple Crown secret", schedule_alert: "Consider Red on Sr Takarazuka if healthy; skip if Kikuka/TSS drains stats.", recommended_inherits: "Banquet / Shooting Star" },
    UmaDef { id: "bakushin", name: "Sakura Bakushin O", style: Style::Front, growth: [20, 0, 0, 0, 10], unique_is_speed: true, best_dists: "Sprint", evo_tier: "A", evo_skills: "Sprinters Stakes ×2 secret", schedule_alert: "Very easy Autumn gap to set Red; double Sprinters S. win = +15 Spd, +45 SP, Hot Topic.", recommended_inherits: "Angling / Blossom" },
    UmaDef { id: "kris_s", name: "Symboli Kris S", style: Style::Late, growth: [0, 15, 0, 0, 15], unique_is_speed: true, best_dists: "Long/Med", evo_tier: "A", evo_skills: "Claw Forward (Dec 20)", schedule_alert: "Win 8 G1s (Corner Adept ○) + 9th G1 (Nimble Navigator!). Good dead-turn G1 excuse.", recommended_inherits: "Moving Past / Iron! / Laurel" },
    UmaDef { id: "grass", name: "Grass Wonder", style: Style::Late, growth: [20, 0, 10, 0, 0], unique_is_speed: true, best_dists: "Mile/Med • Debuff", evo_tier: "B", evo_skills: "Innate Dominator (starter-friendly)", schedule_alert: "DO NOT EVOLVE Dominator on Speed Debuffer (Yamato Nadeshiko removes debuff)! Register as End Closer.", recommended_inherits: "564 Escapades (Debuff) / Moving Past" },
    UmaDef { id: "bamboo", name: "Bamboo Memory", style: Style::Late, growth: [10, 0, 10, 10, 0], unique_is_speed: true, best_dists: "Mile/Sprint", evo_tier: "A", evo_skills: "Ready for a Red-Hot Tech! + Peak Disc.", schedule_alert: "Adds Accel to Full of Vigor & Rising Dragon on Final Corner!", recommended_inherits: "Moving Past / Iron!" },
    UmaDef { id: "hishi_ama", name: "Hishi Amazon (OG)", style: Style::End, growth: [0, 0, 20, 10, 0], unique_is_speed: true, best_dists: "Mile/Med", evo_tier: "A", evo_skills: "Cry of Victory + Pororoca Roar", schedule_alert: "Fixes broken Unyielding trigger for End Closers!", recommended_inherits: "Moving Past / Iron!" },
    UmaDef { id: "akebono", name: "Hishi Akebono", style: Style::Pace, growth: [10, 0, 20, 0, 0], unique_is_speed: true, best_dists: "Sprint", evo_tier: "A", evo_skills: "Full Tank! (+4s 0.15 m/s) + Always Hungry", schedule_alert: "Strong Sprint/LoH #2 Pace threat.", recommended_inherits: "Blossom / SFV" },
    UmaDef { id: "urara_ny", name: "Haru Urara (NY)", style: Style::Late, growth: [0, 0, 10, 20, 0], unique_is_speed: true, best_dists: "Dirt/Sprint", evo_tier: "A", evo_skills: "I'll Do My Very Best! + Look, Look!", schedule_alert: "Reworks Hard Worker into early Pace-Down breaker + Accel.", recommended_inherits: "Moving Past / Tarumae" },
    UmaDef { id: "seiun", name: "Seiun Sky", style: Style::Front, growth: [0, 10, 0, 0, 20], unique_is_speed: false, best_dists: "Med/Long", evo_tier: "A", evo_skills: "Angling and Scheming (Accel only — buy 5 Spd skills!)", schedule_alert: "Note: Angling & Scheming is NOT a Speed skill — buy 5 Speed skills for Ramonu +20% TE!", recommended_inherits: "Banquet / Red Shift" },
    UmaDef { id: "maru", name: "Maruzensky (Summer)", style: Style::Front, growth: [15, 0, 0, 0, 15], unique_is_speed: true, best_dists: "Mile/Med", evo_tier: "A", evo_skills: "Geysir / Mid-race Queen", schedule_alert: "Strong Front across Mile/Med.", recommended_inherits: "Angling / SFV" },
    UmaDef { id: "dober", name: "Mejiro Dober", style: Style::Late, growth: [0, 10, 0, 0, 20], unique_is_speed: false, best_dists: "Med/Mile", evo_tier: "A", evo_skills: "Moving Past, and Beyond (#1 backliner parent)", schedule_alert: "Note: Unique is Accel — buy 5 Speed skills for Ramonu!", recommended_inherits: "Iron! / Shooting Star" },
    UmaDef { id: "neo", name: "Neo Universe [Jan]", style: Style::Pace, growth: [10, 10, 0, 0, 10], unique_is_speed: true, best_dists: "Med", evo_tier: "SS (Jan)", evo_skills: "Luminescence Current Speed + 0.25 inherit!", schedule_alert: "Upcoming Jan 2027 Medium Queen & elite parent!", recommended_inherits: "Banquet / Shooting Star" },
    UmaDef { id: "laurel", name: "Sakura Laurel [Jan]", style: Style::Late, growth: [0, 20, 10, 0, 0], unique_is_speed: false, best_dists: "Long", evo_tier: "SS (Jan)", evo_skills: "Powercrept Long Recovery + secret Claw Forward!", schedule_alert: "Upcoming Jan 2027 Long Late Queen (CM24 Aries!).", recommended_inherits: "Moving Past / Iron!" },
    UmaDef { id: "sirius", name: "Sirius Symboli [Mar]", style: Style::Pace, growth: [10, 10, 0, 0, 10], unique_is_speed: true, best_dists: "Med (2400m)", evo_tier: "S (Mar)", evo_skills: "+0.30 accel 2400m inherit", schedule_alert: "Upcoming Mar 2027 2400m specialist & parent.", recommended_inherits: "Banquet / Shooting Star" },
    UmaDef { id: "tachyon", name: "Agnes Tachyon (OG)", style: Style::Pace, growth: [20, 0, 0, 0, 10], unique_is_speed: false, best_dists: "Med • Debuff", evo_tier: "B (Debuff S)", evo_skills: "Innate Dominator + Race Planner", schedule_alert: "#2 CM23 Dominator debuffer — DO NOT EVOLVE Dominator into Latent One! Register as End Closer.", recommended_inherits: "564 Escapades (Debuff)" },
    UmaDef { id: "rudolf", name: "Symboli Rudolf (OG)", style: Style::End, growth: [0, 20, 0, 10, 0], unique_is_speed: true, best_dists: "Med/Long • Debuff", evo_tier: "B (Debuff S)", evo_skills: "Innate Dominator + Emperor's Divine Might", schedule_alert: "Innate Dominator debuffer — DO NOT EVOLVE Dominator! Register as End Closer.", recommended_inherits: "564 Escapades (Debuff)" },
    UmaDef { id: "nice_nature", name: "Nice Nature (OG)", style: Style::Late, growth: [0, 0, 20, 0, 10], unique_is_speed: true, best_dists: "Med/Long • Debuff", evo_tier: "Debuff S", evo_skills: "Mystifying Murmur + All-Seeing Eyes", schedule_alert: "#1 Stamina Debuffer (Mystifying Murmur + All-Seeing Eyes as Late Surger)! Great in Long / 1+2 Debuff.", recommended_inherits: "564 Escapades (Debuff)" },
    UmaDef { id: "wed_mayano", name: "Mayano Top Gun (Wed.)", style: Style::Pace, growth: [10, 10, 0, 0, 10], unique_is_speed: true, best_dists: "Med/Long • Debuff", evo_tier: "Debuff A", evo_skills: "Mystifying Murmur (Soft White Whisper)", schedule_alert: "Mystifying Murmur Stamina Debuffer / Med-Long ace! Do not evolve Murmur if pure stam-killer.", recommended_inherits: "564 Escapades / Banquet" },
    UmaDef { id: "goldship_summer", name: "Gold Ship (Summer)", style: Style::End, growth: [0, 20, 10, 0, 0], unique_is_speed: true, best_dists: "Med/Long • Parent", evo_tier: "B (Parent SS)", evo_skills: "564 Escapades (triggers 2 random Golds!)", schedule_alert: "#1 Debuffer & TT Parent! Inherited 564 Escapades forces 1 unused Gold ignoring all conditions.", recommended_inherits: "Moving Past / Iron!" },
];

pub const EVENTS: &[EventDef] = &[
    EventDef {
        id: "prog_cop", category: "Progenitors", name: "A Change of Pace with the Goddesses", trigger: "After-training (repeatable)",
        choices: &[
            EventChoice { label: "Top: Land of magic!", effects: "SP +4 (Passion: +9*), Bond +5, 1 Red Frag, Pure Passion†", advice: "Default / Need Red" },
            EventChoice { label: "Mid: Animal grassland!", effects: "Spd +4 (+SP +4 Passion), Bond +5, 1 Blue Frag, Pure Passion†", advice: "Need Blue / Spd" },
            EventChoice { label: "Bot: Conquer dungeon!", effects: "Stam +4 (+SP +4 Passion), Bond +5, 1 Yellow Frag, Pure Passion†", advice: "Need Yellow / Stam" },
        ],
    },
    EventDef {
        id: "prog_darley", category: "Progenitors", name: "A Journey with Greatness", trigger: "Outing: Darley Arabian",
        choices: &[EventChoice { label: "Fixed", effects: "En +45, Mood +1, SP +24, Straightaway Adept +1, Uma Stan +1, Bond +5", advice: "Take 1st / early!" }],
    },
    EventDef {
        id: "prog_godolphin", category: "Progenitors", name: "Almost like Magic", trigger: "Outing: Godolphin Barb",
        choices: &[EventChoice { label: "Fixed", effects: "En +32, Mood +1, Spd +12, Wit +12, Productive Plan +1, Countermeasure +1, HEAL ALL NEGATIVE STATUSES", advice: "HOLD as Cleanse!" }],
    },
    EventDef {
        id: "prog_byerley", category: "Progenitors", name: "The Cyclone's Strength", trigger: "Outing: Byerley Turk",
        choices: &[EventChoice { label: "Fixed", effects: "Max En +4, En +32, Mood +1, Stam/Pow/Guts +8, Deep Breaths +1, All I've Got +1, Bond +5", advice: "Take 1st / early!" }],
    },
    EventDef {
        id: "prog_o4", category: "Progenitors", name: "From Goddesses to Students", trigger: "Outing #4 (after 3 Goddesses)",
        choices: &[
            EventChoice { label: "Top", effects: "En +45, Mood +1, All Stats +9, Bond +5", advice: "Balanced / Rating" },
            EventChoice { label: "Mid", effects: "En +45, Mood +1, Spd +24, Wit +24, Bond +5", advice: "Low Spd/Wit" },
            EventChoice { label: "Bot", effects: "En +45, Mood +1, Stam/Pow/Guts +15, Bond +5", advice: "Long / Low Stam" },
        ],
    },
    EventDef {
        id: "prog_o5", category: "Progenitors", name: "From Students to You", trigger: "Outing #5 (Final)",
        choices: &[EventChoice { label: "Fixed", effects: "En +52, Mood +1, All +9, SP +36, Divine Speed +3, Get Pure Passion!, Bond +5", advice: "Save for Sum 2 / Finale T1!" }],
    },
    EventDef {
        id: "prog_unlock", category: "Progenitors", name: "Goddess See, Goddess Do", trigger: "Unlock Outings (Random)",
        choices: &[EventChoice { label: "Fixed", effects: "All +6, SP +12, Pure Passion, Bond +5 — Unlocks Outings!", advice: "Rush bond to 60 in Jr!" }],
    },
    EventDef {
        id: "prog_ny", category: "Progenitors", name: "The Goddesses' Day Off", trigger: "Classic NY (if unlocked Jr)",
        choices: &[EventChoice { label: "Fixed", effects: "En +19, SP +36, Triple 7s +1, High Speed +3, Bond +5", advice: "Huge Jr unlock payoff!" }],
    },
    EventDef {
        id: "prog_rmn", category: "Progenitors", name: "Running with Mother Nature", trigger: "Random",
        choices: &[
            EventChoice { label: "Top", effects: "All +3, Bond +5", advice: "Skip" },
            EventChoice { label: "Bot", effects: "SP +36, Bond +5", advice: "PICK Bot (SP!)" },
        ],
    },
    EventDef {
        id: "prog_mnt", category: "Progenitors", name: "Mother Nature's Teachings", trigger: "Random",
        choices: &[
            EventChoice { label: "Top", effects: "Ramp Up +1, Bond +5", advice: "If need hint" },
            EventChoice { label: "Bot", effects: "En +19, Bond +5", advice: "Default (Energy)" },
        ],
    },
    EventDef {
        id: "prog_sea", category: "Progenitors", name: "A Goddess's Love, Vast as the Sea", trigger: "Random",
        choices: &[
            EventChoice { label: "Top", effects: "Spd +9, Wit +9, Bond +5", advice: "If Great mood" },
            EventChoice { label: "Bot", effects: "Mood +2, Bond +5", advice: "If mood low" },
        ],
    },
    EventDef {
        id: "prog_stern", category: "Progenitors", name: "A Goddess's Love, Deep Yet Stern", trigger: "Random",
        choices: &[
            EventChoice { label: "Top", effects: "Sprint Corners ○ +1, Bond +5", advice: "Sprint only" },
            EventChoice { label: "Bot", effects: "En +13, Spd +12, Bond +5", advice: "Default (All)" },
        ],
    },
    EventDef {
        id: "prog_wcr", category: "Progenitors", name: "Watch Closely, Rookie", trigger: "Random",
        choices: &[
            EventChoice { label: "Top", effects: "Stam/Pow/Guts +6, Bond +5", advice: "Long/need Stam" },
            EventChoice { label: "Bot", effects: "En +13, SP +6, Bond +5", advice: "Default (En)" },
        ],
    },
    EventDef {
        id: "prog_cur", category: "Progenitors", name: "Chin Up, Rookie", trigger: "Random",
        choices: &[
            EventChoice { label: "Top", effects: "Long Straightaways ○ +1, Bond +5", advice: "Long only" },
            EventChoice { label: "Bot", effects: "Pow +12, SP +18, Bond +5", advice: "Default (All)" },
        ],
    },
    EventDef {
        id: "prog_two", category: "Progenitors", name: "The Two I Trust", trigger: "Random (scales w/ Y.Lv)",
        choices: &[
            EventChoice { label: "Top", effects: "SP +24, Corner Adept ○ +1, Bond +5", advice: "General / SP" },
            EventChoice { label: "Mid", effects: "Spd/Wit +12, Mile Corners ○ +1, Bond +5", advice: "Mile" },
            EventChoice { label: "Bot", effects: "Stam/Pow +12, Med Corners ○ +1, Bond +5", advice: "Medium / Long" },
        ],
    },
    EventDef {
        id: "ram_c1", category: "Ramonu", name: "Eyes of Tanzanite", trigger: "Ramonu Chain 1",
        choices: &[
            EventChoice { label: "Top", effects: "Mood +1, En +15, Spd +5, Bond +5", advice: "Low mood / En" },
            EventChoice { label: "Mid", effects: "SP +30, Unyielding Spirit +1, Fighting Spirit +1, Bond +5", advice: "Mile/Med hints!" },
            EventChoice { label: "Bot", effects: "RNG: Wit +15, Bond +15 OR Wit +10, Bond +5", advice: "Fast Jr bond gamble" },
        ],
    },
    EventDef {
        id: "ram_sg", category: "Ramonu", name: "A Single Glance", trigger: "Ramonu Random",
        choices: &[
            EventChoice { label: "Top", effects: "Mood +1, SP +10, Bond +5", advice: "If mood low" },
            EventChoice { label: "Bot", effects: "Wit +15, Bond +5", advice: "Default (Great mood)" },
        ],
    },
    EventDef {
        id: "ram_tbs", category: "Ramonu", name: "To Best Serve", trigger: "Ramonu Random",
        choices: &[
            EventChoice { label: "Top", effects: "Spd +10, Stam +5, Bond +5", advice: "Non-Med" },
            EventChoice { label: "Bot", effects: "Medium Corners ○ +1, Bond +5", advice: "Med aces!" },
        ],
    },
    EventDef {
        id: "ram_c23", category: "Ramonu", name: "Through the Crystalline Glass / Diamond-Adorned Turf", trigger: "Ramonu Chain 2 & 3",
        choices: &[EventChoice { label: "Fixed", effects: "C2: Spd/Stam/Wit +5, SP +15. C3: Wit +10, Spd +7, Stam +7, Superb Gait +1", advice: "Core Mile/Med gold!" }],
    },
    EventDef {
        id: "fin_twrb", category: "Finale & Universal", name: "Those Who Ran Before", trigger: "Fixed: 1 turn before GM Finale",
        choices: &[
            EventChoice { label: "Darley (Red)", effects: "Lv≤3: Sun's Blessing Lv1 | Lv4: Wisdom of the Sun + All +10, SP +40 | Lv5: BOTH", advice: "#1 General Pick (skip Runaway)" },
            EventChoice { label: "Byerley (Yellow)", effects: "Lv≤3: Earth's Blessing Lv1 | Lv4: Wisdom of the Earth + All +10, SP +40 | Lv5: BOTH", advice: "#1 Safe / Backline / if Red<4" },
            EventChoice { label: "Godolphin (Blue)", effects: "Lv≤3: Sea's Blessing Lv1 | Lv4+: Wisdom of the Sea + All +10, SP +40", advice: "SKIP (random early accel trap!)" },
        ],
    },
    EventDef {
        id: "uni_ny", category: "Finale & Universal", name: "New Year's Resolutions", trigger: "Classic / Senior Jan 1",
        choices: &[
            EventChoice { label: "Top", effects: "+25 Stat", advice: "Rarely" },
            EventChoice { label: "Mid", effects: "+20 Energy", advice: "If critical" },
            EventChoice { label: "Bot", effects: "+20 SP", advice: "DEFAULT in GM!" },
        ],
    },
    EventDef {
        id: "uni_camp", category: "Finale & Universal", name: "Summer Camp / Extra Training", trigger: "Jul–Aug / Post-Race",
        choices: &[EventChoice { label: "Situational", effects: "Camp uses Lv5 stats (0 facility leveling pts!). Never rest unless dead + x2.", advice: "Prefer Wit or Y/R bursts" }],
    },
    EventDef {
        id: "acu_win", category: "Acupuncturist", name: "Acupuncturist (Sasabari) — All 5 Chakras", trigger: "Random Career Event",
        choices: &[
            EventChoice { label: "1st: Winning Chakra", effects: "~50% for 2 Recovery skills (Corner/Straightaway Rec.). Fail = ZERO loss!", advice: "Safe gamble if heals help" },
            EventChoice { label: "2nd: Strength Chakra", effects: "+20 All stats vs −20 stats / Mood / Debuff", advice: "Generally SKIP" },
            EventChoice { label: "3rd: Vitality Chakra", effects: "Gamble for +12 Max En / +40 En", advice: "Avoid if run going well" },
            EventChoice { label: "4th: Charm Chakra", effects: "High odds for Charming ○ (insane in Jr!). Slight fail risk.", advice: "Great in Junior Year!" },
            EventChoice { label: "5th: Quit", effects: "Safe +15 Energy, zero risk.", advice: "Best late career / safe" },
        ],
    },
    EventDef {
        id: "sec_taishin", category: "Uma Secrets", name: "Narita Taishin — Nikkei Sho", trigger: "Classic/Sr Spring",
        choices: &[EventChoice { label: "Secret Timing", effects: "+25 All, +80 SP, Practice Perfect ◎ + scripted −2 Mood / Practice Poor", advice: "Save Blue Cleanse! Burst Red!" }],
    },
    EventDef {
        id: "sec_kitasan", category: "Uma Secrets", name: "Kitasan Black — Triple Crown", trigger: "Autumn Goals",
        choices: &[EventChoice { label: "Schedule Trap", effects: "+13 All, +54 SP; crowded Autumn before Arima", advice: "Guard 0/4 shards before forced 2×" }],
    },
    EventDef {
        id: "sec_satono", category: "Uma Secrets", name: "Satono Diamond — Autumn TC", trigger: "Senior Oct",
        choices: &[EventChoice { label: "Schedule Trap", effects: "Back-to-back Senior October objective races", advice: "Set Red #1 by Early September!" }],
    },
    EventDef {
        id: "sec_ardan", category: "Uma Secrets", name: "Mejiro Ardan — Oct Goals", trigger: "Senior Oct",
        choices: &[EventChoice { label: "Schedule Trap", effects: "Mainichi Okan → Tenno Sho Aut. back-to-back", advice: "Set Red #1 in Early September!" }],
    },
    EventDef {
        id: "sec_cb_daiwa", category: "Uma Secrets", name: "Mr. C.B. / Daiwa Scarlet", trigger: "Late Dec Arima",
        choices: &[EventChoice { label: "Triple-Dip", effects: "C.B. (Cl Arima) / Daiwa (Sr: +15 All, +50 SP, Head-On/NN)", advice: "Aligns naturally w/ Late Dec Red!" }],
    },
    EventDef {
        id: "sec_teio_rob", category: "Uma Secrets", name: "Tokai Teio / Zenno Rob Roy", trigger: "Triple Crowns",
        choices: &[EventChoice { label: "Timing", effects: "Teio: Sr Takarazuka Red? Rob Roy: Sr Late Dec all 3 TC", advice: "Rob Roy naturally hits Sr Dec Red" }],
    },
    EventDef {
        id: "sec_bakushin", category: "Uma Secrets", name: "Sakura Bakushin O — Sprinters Stakes", trigger: "Classic & Senior Oct",
        choices: &[EventChoice { label: "Easy Window", effects: "+15 Spd, +45 SP, Hot Topic, +3 Mood", advice: "Easy Autumn Red setup" }],
    },
    EventDef {
        id: "sec_tarumae", category: "Uma Secrets", name: "Hokko Tarumae / Nishino Flower", trigger: "10 Dirt G1 / Mile",
        choices: &[EventChoice { label: "Timing", effects: "Tarumae loves RB decks; Nishino misses SWBC", advice: "Don't force Nishino over Dec Red" }],
    },
    EventDef {
        id: "sec_kris", category: "Uma Secrets", name: "Symboli Kris S — 8–9 G1 Wins", trigger: "Optional G1",
        choices: &[EventChoice { label: "Payoff", effects: "8 G1: Corner Adept ○ | 9th G1: Nimble Navigator!", advice: "Weave 1 extra dead-turn G1" }],
    },
    EventDef {
        id: "card_kitasan", category: "Staple Cards", name: "Kitasan Black — Paying It Forward", trigger: "Kitasan SSR Random",
        choices: &[
            EventChoice { label: "Top", effects: "Pow +10, Bond +5", advice: "Need Power" },
            EventChoice { label: "Bot", effects: "Practice Perfect ○ + Energy/Mood", advice: "Early Jr/Classic!" },
        ],
    },
    EventDef {
        id: "card_creek", category: "Staple Cards", name: "Super Creek — Chain / Swinging Maestro", trigger: "Super Creek SSR",
        choices: &[EventChoice { label: "Chain 3", effects: "Swinging Maestro (Gold corner rec.)", advice: "Mandatory on Kyoto 3200m!" }],
    },
    EventDef {
        id: "card_finemo", category: "Staple Cards", name: "Fine Motion — Chain / Practice Perfect", trigger: "Fine Motion SSR",
        choices: &[EventChoice { label: "Random Top", effects: "Practice Perfect ○ (if early)", advice: "Great early!" }],
    },
];

pub const SKILLS: &[SkillDef] = &[
    SkillDef { id: "sk_ds", name: "Divine Speed", base_sp: 200, tier: "SS+", timing: "Buy after Finals", verdict: "MUST-BUY (skip on XOguri!)", is_trap: false, note: "+0.35 m/s Current Spd × 3.0s + 1.5% Heal (dist ≥50%)" },
    SkillDef { id: "sk_fcm", name: "Firm Course Menace", base_sp: 130, tier: "S+", timing: "Buy after Finals", verdict: "Auto-buy Firm CM; skip LoH!", is_trap: false, note: "+60 Spd / +60 Pow permanent on Firm" },
    SkillDef { id: "sk_sg", name: "Superb Gait", base_sp: 360, tier: "S", timing: "Buy after Finals", verdict: "Core Mile/Med ace buy", is_trap: false, note: "+0.35 Target Spd × 2.4s mid-race (Ramonu C3)" },
    SkillDef { id: "sk_ibm", name: "In Body and Mind", base_sp: 180, tier: "A", timing: "Buy after Finals", verdict: "Strong finisher (GR+WBC+SWBC)", is_trap: false, note: "+0.35 Target Spd × 2.4s Last Spurt" },
    SkillDef { id: "sk_sun", name: "Wisdom of the Sun", base_sp: 200, tier: "A/B+", timing: "Buy after Finals", verdict: "#1 Wisdom gold (skip Runaway)", is_trap: false, note: "+0.35 Target Spd × 1.8s when dueling (Red Lv4+)" },
    SkillDef { id: "sk_earth", name: "Wisdom of the Earth", base_sp: 200, tier: "A/B+", timing: "Buy after Finals", verdict: "Safe / longer (2.4s) backline", is_trap: false, note: "+0.35 Target Spd × 2.4s late-race (Yel Lv4+)" },
    SkillDef { id: "sk_sea", name: "Wisdom of the Sea", base_sp: 200, tier: "C/D", timing: "SKIP", verdict: "TRAP — random early accel!", is_trap: true, note: "+0.40 m/s² × 1.5s random 1st half (≠ Groundwork!)" },
    SkillDef { id: "sk_hs", name: "High Speed", base_sp: 160, tier: "B+", timing: "BUY EARLY (Ramonu)", verdict: "Trigger Ramonu 5-Spd early!", is_trap: false, note: "White Divine Speed (+0.15 Current + minor heal)" },
    SkillDef { id: "sk_ang", name: "Angling and Scheming", base_sp: 200, tier: "SS (FR)", timing: "Buy after Finals", verdict: "Mandatory Front accel inherit", is_trap: false, note: "+0.20 accel in 1st on late-race corner" },
    SkillDef { id: "sk_banq", name: "Bring on the Banquet!", base_sp: 200, tier: "SS", timing: "Buy after Finals", verdict: "Core CM23/Long Current Spd", is_trap: false, note: "Works inside Nakayama 2000m Accel Zone!" },
    SkillDef { id: "sk_dober", name: "Moving Past, and Beyond", base_sp: 200, tier: "SS (Back)", timing: "Buy after Finals", verdict: "Late/End Corner 3 (skip CM23 Pace!)", is_trap: false, note: "5th–6th, Calm/no rush" },
    SkillDef { id: "sk_iron", name: "Let's Pump Some Iron!", base_sp: 200, tier: "S (Back)", timing: "Buy after Finals", verdict: "Extends Dober combo from 6th", is_trap: false, note: "Late/End Corner 3 accel" },
    SkillDef { id: "sk_sfv", name: "Shooting for Victory!", base_sp: 200, tier: "S (Mile)", timing: "Buy after Finals", verdict: "Core Front/Pace Mile accel", is_trap: false, note: "Final-Corner Mile/Short accel" },
    SkillDef { id: "sk_gw", name: "Groundwork", base_sp: 130, tier: "SS (FR)", timing: "Buy after Finals", verdict: "Mandatory Front (+3 greens!)", is_trap: false, note: "Instant start accel w/ 3 greens" },
    SkillDef { id: "sk_spurt", name: "Straightaway Spurt", base_sp: 160, tier: "S (End)", timing: "Buy after Finals", verdict: "Mandatory End on straight spurt", is_trap: false, note: "Encroaching Shadow white version" },
    SkillDef { id: "sk_enc", name: "Encroaching Shadow", base_sp: 170, tier: "SS (End)", timing: "Buy after Finals", verdict: "CM24 Aries #1 End accel!", is_trap: false, note: "Gold Straightaway Spurt" },
    SkillDef { id: "sk_hv", name: "High Voltage", base_sp: 200, tier: "SS (Mile)", timing: "Buy after Finals", verdict: "CM25/CM26 Mile #1–5 accel (N/A Sprint!)", is_trap: false, note: "Gold City Guts SSR [Feb 2027]" },
    SkillDef { id: "sk_uma", name: "Uma Stan", base_sp: 120, tier: "A+", timing: "Mid/End", verdict: "Strong universal speed/position", is_trap: false, note: "Darley Outing gives hint +1!" },
    SkillDef { id: "sk_nn", name: "Nimble Navigator", base_sp: 160, tier: "A+", timing: "Buy after Finals", verdict: "Core Pace/Late/End accel", is_trap: false, note: "White No Stopping Me!" },
    SkillDef { id: "sk_thh", name: "Tail Held High", base_sp: 120, tier: "A+", timing: "Buy after Finals", verdict: "Top mid-race velocity", is_trap: false, note: "Pairs well w/ skill-dense GM builds" },
    SkillDef { id: "sk_conc", name: "Concentration", base_sp: 160, tier: "S (LoH)", timing: "Buy after Finals", verdict: "Core LoH anti-late-start!", is_trap: false, note: "Prevents losing 200pt 1-2-3 LoH finishes" },
    SkillDef { id: "sk_iw", name: "Iron Will", base_sp: 180, tier: "D", timing: "SKIP", verdict: "TRAP — unreliable recovery!", is_trap: true, note: "Avoid spending SP" },
    SkillDef { id: "sk_dom", name: "Dominator", base_sp: 200, tier: "SS (Debuff)", timing: "Buy after Finals", verdict: "DO NOT EVOLVE on Debuffer!", is_trap: false, note: "−0.25 m/s × 3s late-race (Med, pos 6–9). Evolving converts it to self-Speed!" },
    SkillDef { id: "sk_keen", name: "Keen Eye", base_sp: 200, tier: "S (Debuff)", timing: "Buy after Finals", verdict: "564 Med only (skip Long!)", is_trap: false, note: "−0.20 m/s × 3s (Mile normally; forced via 564 Escapades on Med). Gold City SSR Spd." },
    SkillDef { id: "sk_564", name: "564 Escapades", base_sp: 200, tier: "SS (Debuff/TT)", timing: "Buy after Finals", verdict: "Mandatory on Debuffers & TT!", is_trap: false, note: "Inherited Summer Golshi unique: triggers 1 random unused Gold ignoring conditions." },
    SkillDef { id: "sk_mm", name: "Mystifying Murmur", base_sp: 200, tier: "A (Debuff)", timing: "Buy after Finals", verdict: "Stam-killer / 1+2 Debuff", is_trap: false, note: "Med mid-race HP drain (−3%, requires blocked ≥1s). Nice Nature / Wed. Mayano." },
    SkillDef { id: "sk_ase", name: "All-Seeing Eyes", base_sp: 200, tier: "A (Debuff)", timing: "Buy after Finals", verdict: "Late Surger only!", is_trap: false, note: "Nice Nature Late Surger HP drain in FoV (skip if running End Closer)." },
    SkillDef { id: "sk_hf", name: "Hesitant Front Runners", base_sp: 130, tier: "S (Debuff)", timing: "Buy after Finals", verdict: "#1 white debuff in CM23!", is_trap: false, note: "−0.10 m/s × 3s vs Fronts (guaranteed trigger). Marvelous Sunday SR Wit." },
    SkillDef { id: "sk_hp", name: "Hesitant Pace Chasers", base_sp: 130, tier: "S (Debuff)", timing: "Buy after Finals", verdict: "#2 white debuff in CM23!", is_trap: false, note: "−0.10 m/s × 3s vs Pace (guaranteed trigger). Marvelous Sunday SR Wit." },
    SkillDef { id: "sk_hl", name: "Hesitant Late Surgers", base_sp: 130, tier: "A (Debuff)", timing: "Buy after Finals", verdict: "Core white speed debuff", is_trap: false, note: "−0.10 m/s × 3s vs Late. Seiun Sky SR Wit / Yaeno Muteki SSR Pow Event 1." },
    SkillDef { id: "sk_he", name: "Hesitant End Closers", base_sp: 130, tier: "A (Debuff)", timing: "Buy after Finals", verdict: "Core white speed debuff", is_trap: false, note: "−0.10 m/s × 3s vs End. Aoi Kiryuin SR Pal / Air Groove SR Guts." },
    SkillDef { id: "sk_sfp", name: "Subdued Front / Pace", base_sp: 130, tier: "B+ (Debuff)", timing: "Buy after Finals", verdict: "Early-race HP drain", is_trap: false, note: "Symboli Rudolf SR/SSR Stam (or Aoi SR Front). Pressures greedy 700-Stam builds." },
    SkillDef { id: "sk_frz", name: "Frenzied (Any Style)", base_sp: 130, tier: "D (TRAP)", timing: "SKIP", verdict: "TRAP — boosts enemy if they survive!", is_trap: true, note: "Extends Rushed by +5s, increasing opponent speed if they have enough stamina!" },
];

pub const TARGETS: &[TargetDef] = &[
    TargetDef { id: "cm23", label: "CM #23 Pisces (Nakayama 2000m • Med • Firm)", short: "CM #23 Pisces", window: "DEC 18–24", track: "Nakayama 2000m • Turf Med Right • Spring/Sunny/Firm", dist: "Medium", surf: "Turf", firm: true, is_loh: false, stats: [1500, 700, 1200, 600, 1200], pink: "Medium", mech: "Angling+Banquet (FR), Banquet+Head-On+NN (Pace), Dober+NN+Shooting Star+Brink (Late/End)", top_umas: "NY Kitasan (#1), Ines, Bourbon, Xmas Oguri*, Teio, Oguri, Tamamo, Doto, Eishin", notes: "uma.moe live meta: FFD (2 Front + 1 Debuffer) = 56.0% WR! >1000 Wit unlocks 400m downhill stamina save." },
    TargetDef { id: "cm24", label: "CM #24 Aries (Kyoto 3200m • Long • Firm)", short: "CM #24 Aries", window: "JAN 8, 2027", track: "Kyoto 3200m • Turf Long Right (Tenno Sho Spr)", dist: "Long", surf: "Turf", firm: true, is_loh: false, stats: [1500, 1250, 1100, 600, 1100], pink: "Long", mech: "Encroaching Shadow (End), Claw Forward (Late), Monster (Pace). Borrow McQueen Stam!", top_umas: "Mr. C.B., Sakura Laurel, NY Kitasan, Taishin, NY Diamond, Kris S, Gold Ship", notes: "Mandatory 2 Gold Recoveries + McQueen/Creek Stam card! Stamina debuffers deadly on 3200m." },
    TargetDef { id: "loh1", label: "LoH #1 (Tokyo 2400m • Med • Random)", short: "LoH #1 (Debut)", window: "JAN/FEB 2027", track: "Tokyo 2400m • Turf Med Left • Random weather/ground", dist: "Medium", surf: "Turf", firm: false, is_loh: true, stats: [1500, 1000, 1200, 600, 1200], pink: "Medium", mech: "12 runners w/ NPCs! Front/Pace dodge traffic; Concentration prevents late starts.", top_umas: "Ines Fujin OG, NY Kitasan, Val. Bourbon, Neo Universe, Tanino Gimlet, Sirius", notes: "+1 Rec safe vs Heavy; skip Firm-only greens; value Concentration." },
    TargetDef { id: "cm25", label: "CM #25 Mile (Tokyo 1600m • Mile • Firm)", short: "CM #25 Mile", window: "FEB 2027", track: "Tokyo 1600m • Turf Mile Left (Victoria/Yasuda)", dist: "Mile", surf: "Turf", firm: true, is_loh: false, stats: [1500, 650, 1300, 700, 1200], pink: "Mile", mech: "High Voltage (Gold City Guts #1–5) + SFV / Moving Past / Lightning Surge / Str. Spurt", top_umas: "Daitaku Helios, Wed. Air Groove, Daiichi Ruby, Camp Taiki, Oguri, Bamboo", notes: "0 Gold Rec needed. High Voltage is #1 accel!" },
    TargetDef { id: "loh2", label: "LoH #2 (Nakayama 1200m • Sprint • Random)", short: "LoH #2 Sprint", window: "MAR 2027", track: "Nakayama 1200m • Turf Sprint Right • Random", dist: "Sprint", surf: "Turf", firm: false, is_loh: true, stats: [1500, 500, 1350, 800, 1200], pink: "Sprint", mech: "Fast Front/Pace breakaway; Raise the Pitch, TTL, Concentration; HV N/A on Sprint.", top_umas: "Aston Machan, Sports Fest Bakushin, Hishi Akebono, Oguri Cap, Pearl, Ruby", notes: "Guts decks thrive!" },
    TargetDef { id: "cm26", label: "CM #26 Dirt (Funabashi 1600m • Dirt Mile)", short: "CM #26 Dirt", window: "APR 2027", track: "Funabashi 1600m • Dirt Mile Left", dist: "Mile", surf: "Dirt", firm: false, is_loh: false, stats: [1500, 650, 1300, 700, 1200], pink: "Dirt", mech: "Stack 5–6 greens on Copano Rickey! Shine On, Tomakomai!, High Voltage, SFV", top_umas: "Copano Rickey (#1), Smart Falcon, Agnes Digital, Hokko Tarumae, Wonder Acute", notes: "Dirt fan checks: 40k/60k/80k." },
    TargetDef { id: "debuff_med", label: "CM Debuffer — Speed/Hybrid (Med • 564+Dom+Keen Eye)", short: "Debuffer (Med)", window: "EVERGREEN", track: "Medium CM (2000–2400m) • Register End Closer", dist: "Medium", surf: "Turf", firm: true, is_loh: false, stats: [750, 650, 650, 400, 1200], pink: "Medium", mech: "Dominator + Keen Eye (Gold City Spd) + 564 Escapades + Hesitant ×4. ZERO other Golds!", top_umas: "Grass Wonder (OG), Agnes Tachyon (OG), Symboli Rudolf (OG); Nice Nature (Late)", notes: "Spam Blue Wisdom in GM for hint floods! NEVER evolve Dominator or buy Divine Speed." },
    TargetDef { id: "debuff_long", label: "CM Debuffer — 564 Dom / Stam Killer (Long 3200m)", short: "Debuffer (Long)", window: "CM24 ARIES", track: "Long CM (3200m) • End Closer (or Late for ASE)", dist: "Long", surf: "Turf", firm: true, is_loh: false, stats: [750, 850, 650, 400, 1200], pink: "Long", mech: "Dominator + 564 ONLY (skip Keen Eye!) or Stam-killer Subdued/Flustered + Siphon/ASE.", top_umas: "Grass Wonder, Symboli Rudolf, Agnes Tachyon, Nice Nature (Late), Wed. Mayano", notes: "Drop Keen Eye so 564 guarantees Dominator! Spam Blue Wisdom in GM for red hints." },
    TargetDef { id: "tt", label: "Team Trials / High Rating (UF–UE Push)", short: "Team Trials", window: "EVERGREEN", track: "Class 6 • All distances", dist: "Medium", surf: "Turf", firm: false, is_loh: false, stats: [1500, 800, 1300, 900, 1250], pink: "Medium", mech: "1200 Wit + cheap universal skills + Summer Gold Ship inherit (564 Escapades).", top_umas: "3 different Running Styles per distance", notes: "Maximize total triggered skills + rating." },
    TargetDef { id: "parent", label: "Parent / Spark Run (24-G1 + SS+ Rank)", short: "Parent Run", window: "EVERGREEN", track: "Tiara / Crown 24-G1 route", dist: "Medium", surf: "Turf", firm: false, is_loh: false, stats: [1150, 800, 1150, 650, 1100], pink: "Medium", mech: "SS+ Rank shifts stars 20/70/10% (vs <SS 45/50/5%)!", top_umas: "Any 3★+ target inherit parent", notes: "Use 30 TP Spark Reroll if great run rolls bad 1★ Blue!" },
];

pub const UNIQUE_INHERITS: &[UniqueInheritDef] = &[
    UniqueInheritDef { id: "none", name: "— None / Other —", style: "Any", note: "" },
    UniqueInheritDef { id: "angling", name: "Seiun Sky — Angling and Scheming", style: "Front", note: "Eternal #1 Front accel (+0.20 in 1st late-race corner)." },
    UniqueInheritDef { id: "banquet", name: "NY Kitasan — Bring on the Banquet!", style: "Front/Pace", note: "Current Speed inherit; works inside CM23 Accel Zone." },
    UniqueInheritDef { id: "dober", name: "Mejiro Dober — Moving Past, and Beyond", style: "Late/End", note: "Staple 3rd-corner backliner accel (5th–6th, Calm)." },
    UniqueInheritDef { id: "iron", name: "Mejiro Ryan — Let's Pump Some Iron!", style: "Late/End", note: "Extends Dober combo from 6th." },
    UniqueInheritDef { id: "sfv", name: "Taiki Shuttle — Shooting for Victory!", style: "Front/Pace", note: "Core Final-Corner Mile/Short accel." },
    UniqueInheritDef { id: "blossom", name: "Nishino Flower — Budding Blossom", style: "Front/Pace", note: "Core Final-Corner Mile/Short accel." },
    UniqueInheritDef { id: "redshift", name: "Maruzensky — Red Shift / LP1211-M", style: "Any", note: "Versatile Final-Corner accel." },
    UniqueInheritDef { id: "shooting_star", name: "Special Week — Shooting Star", style: "Any", note: "Current Speed accel extender." },
    UniqueInheritDef { id: "pulse", name: "Oguri Cap — Triumphant Pulse", style: "Any", note: "Huge 200m finish velocity." },
    UniqueInheritDef { id: "osole", name: "NY TM Opera O — O Sole Suo!", style: "Any", note: "Strong late velocity on Med/Long." },
    UniqueInheritDef { id: "goldship_564", name: "Summer Gold Ship — 564 Escapades", style: "Debuff/TT", note: "#1 Debuffer (triggers Keen Eye/Dominator via 564) & Team Trials inherit!" },
    UniqueInheritDef { id: "tarumae", name: "Hokko Tarumae — Shine On, Tomakomai!", style: "Pace/Late", note: "Premier Dirt Mile accel/carryover." },
    UniqueInheritDef { id: "neo", name: "Neo Universe [Jan] — Mid Velocity", style: "Pace/Late", note: "Powercrept +0.25 m/s mid-race velocity." },
    UniqueInheritDef { id: "laurel", name: "Sakura Laurel [Jan] — Long Recovery", style: "Non-Front", note: "Powercrept Long stamina recovery." },
    UniqueInheritDef { id: "sirius", name: "Sirius Symboli [Mar] — 2400m Accel", style: "Pace/Late", note: "Massive +0.30 accel on 2400m." },
];

pub const PHASES: &[PhaseDef] = &[
    PhaseDef { id: "jr_t1", label: "Jr Turns 1–2 (No Shards)", stage: "jr", goal_bursts: 0, no_shards: true, is_summer: false, is_red_setup: false, special_race: None, is_finale_extra: false, is_finale_t0: false },
    PhaseDef { id: "jr_pre", label: "Jr Pre-Debut (T3–Debut)", stage: "jr", goal_bursts: 1, no_shards: false, is_summer: false, is_red_setup: false, special_race: None, is_finale_extra: false, is_finale_t0: false },
    PhaseDef { id: "jr_fall", label: "Jr Post-Debut (Sep–E.Dec)", stage: "jr", goal_bursts: 2, no_shards: false, is_summer: false, is_red_setup: false, special_race: None, is_finale_extra: false, is_finale_t0: false },
    PhaseDef { id: "jr_dec", label: "Jr Late Dec — GR", stage: "jr", goal_bursts: 3, no_shards: false, is_summer: false, is_red_setup: false, special_race: Some("GR"), is_finale_extra: false, is_finale_t0: false },
    PhaseDef { id: "cl_early", label: "Classic Jan–Mar (Insp. 1)", stage: "cl", goal_bursts: 4, no_shards: false, is_summer: false, is_red_setup: false, special_race: None, is_finale_extra: false, is_finale_t0: false },
    PhaseDef { id: "cl_pre", label: "Classic Apr–Jun", stage: "cl", goal_bursts: 5, no_shards: false, is_summer: false, is_red_setup: false, special_race: None, is_finale_extra: false, is_finale_t0: false },
    PhaseDef { id: "cl_sum", label: "Classic Summer 1 (Lv5!)", stage: "cl", goal_bursts: 6, no_shards: false, is_summer: true, is_red_setup: false, special_race: None, is_finale_extra: false, is_finale_t0: false },
    PhaseDef { id: "cl_red", label: "Classic Red Setup (Sep–E.Dec)", stage: "cl", goal_bursts: 6, no_shards: false, is_summer: false, is_red_setup: true, special_race: None, is_finale_extra: false, is_finale_t0: false },
    PhaseDef { id: "cl_dec", label: "Classic Late Dec — WBC", stage: "cl", goal_bursts: 7, no_shards: false, is_summer: false, is_red_setup: false, special_race: Some("WBC"), is_finale_extra: false, is_finale_t0: false },
    PhaseDef { id: "sr_early", label: "Senior Jan–Jun", stage: "sr", goal_bursts: 8, no_shards: false, is_summer: false, is_red_setup: false, special_race: None, is_finale_extra: false, is_finale_t0: false },
    PhaseDef { id: "sr_sum", label: "Senior Summer 2 (Lv5!)", stage: "sr", goal_bursts: 9, no_shards: false, is_summer: true, is_red_setup: false, special_race: None, is_finale_extra: false, is_finale_t0: false },
    PhaseDef { id: "sr_red", label: "Senior Red Setup (Sep–E.Dec)", stage: "sr", goal_bursts: 10, no_shards: false, is_summer: false, is_red_setup: true, special_race: None, is_finale_extra: false, is_finale_t0: false },
    PhaseDef { id: "sr_dec", label: "Senior Late Dec — SWBC!", stage: "sr", goal_bursts: 11, no_shards: false, is_summer: false, is_red_setup: false, special_race: Some("SWBC"), is_finale_extra: false, is_finale_t0: false },
    PhaseDef { id: "fin_15", label: "Finale Extra Turns 1–5", stage: "fin", goal_bursts: 12, no_shards: false, is_summer: false, is_red_setup: false, special_race: None, is_finale_extra: true, is_finale_t0: false },
    PhaseDef { id: "fin_t0", label: "Finale Turn 0 (GM Race!)", stage: "fin", goal_bursts: 12, no_shards: false, is_summer: false, is_red_setup: false, special_race: None, is_finale_extra: false, is_finale_t0: true },
];

pub const STAMINA_MATRIX: &[StaminaRow] = &[
    StaminaRow { track: "Chukyo 1200m (Sprint)", g0: "300 / 400", g1: "—", g2: "—", adj: "0 Stam cards; run Guts deck!" },
    StaminaRow { track: "Tokyo 1600m (Mile)", g0: "600 / 500", g1: "500 / 500", g2: "—", adj: "0 Stam cards (sparks + crystals)." },
    StaminaRow { track: "Oi 2000m (Medium)*", g0: "850 / 600", g1: "700 / 500", g2: "800 / 500", adj: "4–9★ Stam sparks (or Divine Speed)." },
    StaminaRow { track: "Hanshin 2200m (Med)", g0: "900 / 600", g1: "750 / 600", g2: "850 / 600", adj: "Sparks + Yellow burst or 1 Stam card." },
    StaminaRow { track: "Nakayama 2500m (Long)", g0: "1050 / 700", g1: "950 / 650", g2: "—", adj: "1 Stam card (Creek) + Stam sparks." },
    StaminaRow { track: "Kyoto 3200m (Long)†", g0: "1600 / 1200", g1: "1500 / 1000", g2: "~1200+ w/ 2 Golds", adj: "Mandatory McQueen/Creek Stam + 2 Gold Rec!" },
];

pub const UG_TRAPS: &[(&str, &str)] = &[
    ("1. Forgetting Ramonu's 5 Speed Skills", "Leaves up to +20% TE unused all career!"),
    ("2. Random Deck Slot Order", "Put MLB Ramonu (HL4) in Slot #1, descending HL → Slot #5."),
    ("3. Tunnel-Visioning Speed/Wit", "GM rewards balanced Spd/Pow/Stam/Guts/Wit + Haru/Guts flex."),
    ("4. Holding Bursts Way Too Long", "Stalls TE levels & wastes shards at 7–8 capacity!"),
    ("5. Forcing Colors Over 100+ Rainbows", "Fix color via Slot #5 / Progenitors / dead-turn races."),
    ("6. Missing Late Dec Red (or Early Click)", "Burst ON Late Dec itself to ×1.35 Arima + WBC/SWBC."),
    ("7. Absorbing Finale Red on Turns 1–5", "Buff expires before GM Race! Only Turn 0 boosts Finale (+7 All/+28 SP)."),
    ("8. Overvaluing Yellow vs Red/Blue", "Keep Yellow ≥Lv3 for SWBC, push extras into Red & Blue."),
    ("9. Wasting Blue Outing Early", "Hold Godolphin Barb (Almost like Magic) as emergency cleanse!"),
    ("10. Running Under-Uncapped SSRs", "Use MLB SRs over 0–1LB stat SSRs (except 0LB Progenitors)."),
    ("11. Ignoring White Sparks & Race Bonus", "Leaves −500+ Effective SP & key accels off the table."),
    ("12. Buying Wisdom of the Sea / Bad Evos", "Random early accel ≠ Groundwork! Always buy Divine Speed & FCM."),
    ("13. Evolving Dominator on a Debuffer", "Grass/Tachyon/Rudolf Evos turn Dominator into a self-Speed skill — DECLINE evolution!"),
    ("14. Buying Extra Golds / Divine Speed on a 564 Debuffer", "Every non-debuff Gold dilutes 564 Escapades' random pick (skip Divine Speed & Maestro!)."),
];
