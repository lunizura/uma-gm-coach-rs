use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::PathBuf;

use crate::data::{CustomCard, FragColor, FragType, Shard, Style};

pub const PROFILE_FILE: &str = "uma_gm_coach_profile.json";

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct RectNorm {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl RectNorm {
    pub fn clamped(self) -> Self {
        let x = self.x.clamp(0.0, 0.99);
        let y = self.y.clamp(0.0, 0.99);
        let w = self.w.clamp(0.01, 1.0 - x);
        let h = self.h.clamp(0.01, 1.0 - y);
        Self { x, y, w, h }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RoiPreset {
    Portrait9x16,
    LandscapeSteam16x9,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RoiSet {
    pub preset: RoiPreset,
    pub shard_bar: RectNorm,
    pub energy_bar: RectNorm,
    pub date_phase: RectNorm,
    pub mood_badge: RectNorm,
    pub stats_row: RectNorm,
    pub fail_pct: RectNorm,
    pub train_gains: RectNorm,
    pub event_title: RectNorm,
    pub card_title: RectNorm,
    pub uma_title: RectNorm,
    pub spark_area: RectNorm,
    pub skill_area: RectNorm,
}

impl RoiSet {
    pub fn portrait_9x16() -> Self {
        Self {
            preset: RoiPreset::Portrait9x16,
            shard_bar: RectNorm { x: 0.08, y: 0.145, w: 0.84, h: 0.055 },
            energy_bar: RectNorm { x: 0.34, y: 0.105, w: 0.42, h: 0.030 },
            date_phase: RectNorm { x: 0.06, y: 0.045, w: 0.45, h: 0.040 },
            mood_badge: RectNorm { x: 0.78, y: 0.095, w: 0.18, h: 0.045 },
            stats_row: RectNorm { x: 0.04, y: 0.675, w: 0.80, h: 0.065 },
            fail_pct: RectNorm { x: 0.68, y: 0.560, w: 0.25, h: 0.075 },
            train_gains: RectNorm { x: 0.05, y: 0.545, w: 0.62, h: 0.090 },
            event_title: RectNorm { x: 0.08, y: 0.190, w: 0.84, h: 0.070 },
            card_title: RectNorm { x: 0.08, y: 0.110, w: 0.84, h: 0.160 },
            uma_title: RectNorm { x: 0.08, y: 0.090, w: 0.84, h: 0.140 },
            spark_area: RectNorm { x: 0.06, y: 0.240, w: 0.88, h: 0.580 },
            skill_area: RectNorm { x: 0.05, y: 0.160, w: 0.90, h: 0.680 },
        }
    }

    pub fn landscape_steam_16x9() -> Self {
        Self {
            preset: RoiPreset::LandscapeSteam16x9,
            shard_bar: RectNorm { x: 0.29, y: 0.145, w: 0.42, h: 0.055 },
            energy_bar: RectNorm { x: 0.41, y: 0.105, w: 0.21, h: 0.030 },
            date_phase: RectNorm { x: 0.26, y: 0.040, w: 0.24, h: 0.042 },
            mood_badge: RectNorm { x: 0.63, y: 0.095, w: 0.10, h: 0.045 },
            stats_row: RectNorm { x: 0.27, y: 0.675, w: 0.40, h: 0.065 },
            fail_pct: RectNorm { x: 0.59, y: 0.560, w: 0.14, h: 0.075 },
            train_gains: RectNorm { x: 0.27, y: 0.545, w: 0.31, h: 0.090 },
            event_title: RectNorm { x: 0.28, y: 0.190, w: 0.44, h: 0.070 },
            card_title: RectNorm { x: 0.28, y: 0.110, w: 0.44, h: 0.160 },
            uma_title: RectNorm { x: 0.28, y: 0.090, w: 0.44, h: 0.140 },
            spark_area: RectNorm { x: 0.27, y: 0.240, w: 0.46, h: 0.580 },
            skill_area: RectNorm { x: 0.26, y: 0.160, w: 0.48, h: 0.680 },
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WhiteSparkEntry {
    pub name: String,
    pub n: u8,
    pub stars: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SavedParent {
    pub id: String,
    pub label: String,
    pub unique_id: String,
    pub green_stars: u8,
    pub blue_stars: [u8; 5],
    pub pink_apt: String,
    pub pink_stars: u8,
    pub whites: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParentSetup {
    pub p1_unique: String,
    pub p1_green_stars: u8,
    pub p2_unique: String,
    pub p2_green_stars: u8,
    pub blue_stars: [u8; 5],
    pub affinity: u32,
    pub target_pink: String,
    pub pink_slots: [u8; 6], // P1, GP1A, GP1B, P2, GP2A, GP2B
    pub white_sparks: Vec<WhiteSparkEntry>,
    pub saved_parents: Vec<SavedParent>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TurnOptionInput {
    pub on: bool,
    pub gain: u32,
    pub sp: u32,
    pub fail_pct: u8,
    pub color: FragColor,
    pub cnt: u8,
    pub is_sp_frag: bool,
    pub rainbow: bool,
    pub prog: bool,
    pub hint: bool,
    pub cards: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum ActiveWisdom {
    #[default]
    None,
    Red,
    Blue,
    Yellow,
}

impl ActiveWisdom {
    pub fn label(&self) -> &'static str {
        match self {
            ActiveWisdom::None => "None",
            ActiveWisdom::Red => "Red (Lv6!)",
            ActiveWisdom::Blue => "Blue (2× Frag)",
            ActiveWisdom::Yellow => "Yellow (All-Rb)",
        }
    }
}

fn default_facility_lvls() -> [u8; 5] {
    [1, 1, 1, 1, 1]
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RunState {
    pub phase_id: String,
    pub mood: String,
    pub energy: u8,
    pub stats: [u32; 5],
    pub raw_sp: u32,
    pub fans: u32,
    pub outings_done: u8,
    pub ramonu_skills: u8,
    pub neg_status: bool,
    pub obj_next: bool,
    pub outings_unlocked: bool,
    pub pure_passion: bool,
    pub godolphin_cleanse: bool,
    pub lvl_red: u8,
    pub lvl_blue: u8,
    pub lvl_yellow: u8,
    pub bursts: u8,
    pub frags: Vec<Shard>,
    pub tie_winner: FragColor,
    #[serde(default)]
    pub active_wisdom: ActiveWisdom,
    #[serde(default = "default_facility_lvls")]
    pub facility_lvls: [u8; 5],
    #[serde(default)]
    pub practice_perfect: bool,
    #[serde(default)]
    pub practice_poor: bool,
    pub facilities: [TurnOptionInput; 5],
    pub rest_on: bool,
    pub rest_color: FragColor,
    pub rest_cnt: u8,
    pub outing_on: bool,
    pub outing_kind: String,
    pub outing_color: FragColor,
    pub outing_cnt: u8,
    pub race_on: bool,
    pub race_color: FragColor,
    pub race_cnt: u8,
    pub infirmary_on: bool,
}

impl Default for RunState {
    fn default() -> Self {
        Self {
            phase_id: "cl_early".to_string(),
            mood: "Great".to_string(),
            energy: 70,
            stats: [520, 340, 440, 280, 410],
            raw_sp: 850,
            fans: 25_000,
            outings_done: 1,
            ramonu_skills: 3,
            neg_status: false,
            obj_next: false,
            outings_unlocked: true,
            pure_passion: false,
            godolphin_cleanse: true,
            lvl_red: 1,
            lvl_blue: 1,
            lvl_yellow: 1,
            bursts: 3,
            frags: Vec::new(),
            tie_winner: FragColor::R,
            active_wisdom: ActiveWisdom::None,
            facility_lvls: [2, 1, 2, 1, 2],
            practice_perfect: false,
            practice_poor: false,
            facilities: [
                TurnOptionInput { on: true, gain: 42, sp: 8, fail_pct: 0, color: FragColor::R, cnt: 2, is_sp_frag: false, rainbow: true, prog: false, hint: false, cards: 2 },
                TurnOptionInput { on: false, gain: 22, sp: 6, fail_pct: 0, color: FragColor::Y, cnt: 1, is_sp_frag: false, rainbow: false, prog: false, hint: false, cards: 1 },
                TurnOptionInput { on: true, gain: 38, sp: 8, fail_pct: 24, color: FragColor::B, cnt: 1, is_sp_frag: false, rainbow: false, prog: true, hint: true, cards: 3 },
                TurnOptionInput { on: false, gain: 28, sp: 7, fail_pct: 0, color: FragColor::Y, cnt: 1, is_sp_frag: false, rainbow: false, prog: false, hint: false, cards: 2 },
                TurnOptionInput { on: true, gain: 24, sp: 14, fail_pct: 0, color: FragColor::B, cnt: 1, is_sp_frag: true, rainbow: false, prog: false, hint: true, cards: 2 },
            ],
            rest_on: true,
            rest_color: FragColor::R,
            rest_cnt: 1,
            outing_on: true,
            outing_kind: "darley".to_string(),
            outing_color: FragColor::R,
            outing_cnt: 1,
            race_on: false,
            race_color: FragColor::R,
            race_cnt: 2,
            infirmary_on: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SkillPlanItem {
    pub id: String,
    pub name: String,
    pub base_sp: u32,
    pub hint: u8,
    pub buy: bool,
    pub tier: String,
    pub timing: String,
    pub is_trap: bool,
    pub note: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScanSettings {
    pub auto_scan: bool,
    pub interval_ms: u64,
    pub always_on_top: bool,
    pub compact_hud: bool,
    pub dark_mode: bool,
    pub target_window_title: String,
}

impl Default for ScanSettings {
    fn default() -> Self {
        Self {
            auto_scan: false,
            interval_ms: 800,
            always_on_top: true,
            compact_hud: false,
            dark_mode: true,
            target_window_title: String::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppProfile {
    pub target_id: String,
    pub trainee_id: String,
    pub style: Style,
    pub growth: [u8; 5],
    pub unique_is_speed: bool,
    pub owned: BTreeMap<String, u8>,
    pub custom_cards: Vec<CustomCard>,
    pub deck: [String; 6],
    pub parents: ParentSetup,
    pub run: RunState,
    pub fast_learner: bool,
    pub skills: Vec<SkillPlanItem>,
    pub rois: RoiSet,
    pub settings: ScanSettings,
}

impl Default for AppProfile {
    fn default() -> Self {
        let mut owned = BTreeMap::new();
        for (k, v) in [
            ("prog", 1u8),
            ("sweep_sr", 4),
            ("shinko_sr", 4),
            ("daiwa_wit_sr", 4),
            ("haru", 4),
            ("kris_guts", 4),
            ("air_groove_sr", 4),
            ("cafe_stam_sr", 4),
        ] {
            owned.insert(k.to_string(), v);
        }
        Self {
            target_id: "cm23".to_string(),
            trainee_id: "oguri".to_string(),
            style: Style::Pace,
            growth: [20, 0, 10, 0, 0],
            unique_is_speed: true,
            owned,
            custom_cards: Vec::new(),
            deck: [
                "sweep_sr".to_string(),
                "shinko_sr".to_string(),
                "daiwa_wit_sr".to_string(),
                "haru".to_string(),
                "prog".to_string(),
                "ramonu".to_string(),
            ],
            parents: ParentSetup {
                p1_unique: "banquet".to_string(),
                p1_green_stars: 2,
                p2_unique: "sfv".to_string(),
                p2_green_stars: 3,
                blue_stars: [6, 6, 3, 0, 3],
                affinity: 110,
                target_pink: "Medium".to_string(),
                pink_slots: [2, 2, 1, 3, 2, 0],
                white_sparks: vec![
                    WhiteSparkEntry { name: "Groundwork".to_string(), n: 3, stars: 2 },
                    WhiteSparkEntry { name: "Uma Stan".to_string(), n: 4, stars: 2 },
                    WhiteSparkEntry { name: "Nimble Navigator".to_string(), n: 3, stars: 2 },
                    WhiteSparkEntry { name: "Tail Held High".to_string(), n: 2, stars: 2 },
                    WhiteSparkEntry { name: "Straightaway Spurt".to_string(), n: 2, stars: 2 },
                    WhiteSparkEntry { name: "Racing Spirit: Stam".to_string(), n: 2, stars: 2 },
                    WhiteSparkEntry { name: "Grandmasters Scenario".to_string(), n: 2, stars: 2 },
                ],
                saved_parents: Vec::new(),
            },
            run: RunState::default(),
            fast_learner: false,
            skills: vec![
                SkillPlanItem { id: "sk_ds".into(), name: "Divine Speed".into(), base_sp: 200, hint: 3, buy: true, tier: "SS+".into(), timing: "Buy after Finals".into(), is_trap: false, note: "+0.35 Current Spd × 3.0s + 1.5% Heal (skip XOguri!)".into() },
                SkillPlanItem { id: "sk_fcm".into(), name: "Firm Course Menace".into(), base_sp: 130, hint: 1, buy: true, tier: "S+".into(), timing: "Buy after Finals".into(), is_trap: false, note: "+60 Spd / +60 Pow on Firm".into() },
                SkillPlanItem { id: "sk_sg".into(), name: "Superb Gait".into(), base_sp: 360, hint: 0, buy: true, tier: "S".into(), timing: "Buy after Finals".into(), is_trap: false, note: "Ramonu Chain 3".into() },
                SkillPlanItem { id: "sk_ibm".into(), name: "In Body and Mind".into(), base_sp: 180, hint: 1, buy: false, tier: "A".into(), timing: "Buy after Finals".into(), is_trap: false, note: "GR+WBC+SWBC".into() },
                SkillPlanItem { id: "sk_sun".into(), name: "Wisdom of the Sun".into(), base_sp: 200, hint: 1, buy: true, tier: "A/B+".into(), timing: "Buy after Finals".into(), is_trap: false, note: "Red Lv4+ (skip Runaway)".into() },
                SkillPlanItem { id: "sk_earth".into(), name: "Wisdom of the Earth".into(), base_sp: 200, hint: 1, buy: false, tier: "A/B+".into(), timing: "Buy after Finals".into(), is_trap: false, note: "Yellow Lv4+ (safe/2.4s)".into() },
                SkillPlanItem { id: "sk_sea".into(), name: "Wisdom of the Sea".into(), base_sp: 200, hint: 1, buy: false, tier: "C/D".into(), timing: "SKIP".into(), is_trap: true, note: "TRAP — random early accel!".into() },
                SkillPlanItem { id: "sk_hs".into(), name: "High Speed".into(), base_sp: 160, hint: 3, buy: true, tier: "B+".into(), timing: "BUY EARLY (Ramonu)".into(), is_trap: false, note: "White Divine Speed".into() },
            ],
            rois: RoiSet::landscape_steam_16x9(),
            settings: ScanSettings::default(),
        }
    }
}

impl AppProfile {
    pub fn profile_path() -> PathBuf {
        if let Ok(exe) = std::env::current_exe() {
            if let Some(dir) = exe.parent() {
                let candidate = dir.join(PROFILE_FILE);
                if candidate.exists() {
                    return candidate;
                }
            }
        }
        PathBuf::from(PROFILE_FILE)
    }

    pub fn load() -> Self {
        let p = Self::profile_path();
        if let Ok(text) = std::fs::read_to_string(&p) {
            if let Ok(prof) = serde_json::from_str::<Self>(&text) {
                return prof;
            }
        }
        Self::default()
    }

    pub fn save(&self) -> Result<(), String> {
        let text = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        std::fs::write(Self::profile_path(), text).map_err(|e| e.to_string())
    }

    pub fn load_f2p_preset(&mut self) {
        self.target_id = "cm23".into();
        self.trainee_id = "oguri".into();
        self.style = Style::Pace;
        self.growth = [20, 0, 10, 0, 0];
        self.unique_is_speed = true;
        self.owned.clear();
        for (k, v) in [("prog", 1u8), ("sweep_sr", 4), ("shinko_sr", 4), ("daiwa_wit_sr", 4), ("marvelous_wit_sr", 4), ("haru", 4), ("kris_guts", 4), ("air_groove_sr", 4), ("cafe_stam_sr", 4), ("katsuragi", 4)] {
            self.owned.insert(k.into(), v);
        }
        self.deck = ["sweep_sr".into(), "shinko_sr".into(), "daiwa_wit_sr".into(), "haru".into(), "prog".into(), "ramonu".into()];
    }

    pub fn load_whale_preset(&mut self) {
        self.target_id = "cm23".into();
        self.trainee_id = "ny_kitasan".into();
        self.style = Style::Front;
        self.growth = [20, 0, 0, 0, 10];
        self.unique_is_speed = true;
        self.owned.clear();
        for (k, v) in [("prog", 4u8), ("ramonu", 4), ("kitasan", 4), ("tachyon_spd", 4), ("maruzensky_spd", 4), ("finemo", 4), ("creek", 4), ("haru", 4), ("yaeno_guts", 4), ("ks_miracle", 4)] {
            self.owned.insert(k.into(), v);
        }
        self.deck = ["ramonu".into(), "maruzensky_spd".into(), "finemo".into(), "yaeno_guts".into(), "prog".into(), "haru".into()];
        self.parents.p1_unique = "angling".into();
        self.parents.p2_unique = "banquet".into();
    }

    pub fn load_debuffer_preset(&mut self) {
        self.target_id = "debuff_med".into();
        self.trainee_id = "grass".into();
        self.style = Style::End;
        self.growth = [20, 0, 10, 0, 0];
        self.unique_is_speed = false;
        self.parents.p2_unique = "goldship_564".into();
        self.owned.clear();
        for (k, v) in [
            ("prog", 1u8),
            ("marvelous_wit_sr", 4),
            ("rudolf_stam_sr", 4),
            ("seiun_wit_sr", 4),
            ("aoi_pal_sr", 4),
            ("air_groove_sr", 4),
            ("rice_stam_ssr", 4),
            ("daiwa_wit_sr", 4),
        ] {
            self.owned.insert(k.into(), v);
        }
        self.deck = crate::core::auto_build_deck(self).0;
    }

    pub fn sample_shard(color: FragColor, frag_type: FragType) -> Shard {
        Shard { color, frag_type }
    }
}
