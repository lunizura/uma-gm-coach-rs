pub mod race;
pub use race::*;
pub mod sim;
pub use sim::*;

pub fn is_debuffer_target(target_id: &str) -> bool {
    target_id.starts_with("debuff_")
}

use std::collections::BTreeMap;

use crate::data::{
    card_lb_stats, CardInfo, CardType, FragColor, FragType, PhaseDef, Rarity, Shard, Style,
    TargetDef, UmaDef, CARDS, EN_RED_BY_LVL, GM_BASE_ENERGY, GM_CAPS, HINT_DISCOUNTS, PHASES,
    STAT_NAMES, STAT_SHORT, TARGETS, UMAS,
};
use crate::state::{ActiveWisdom, AppProfile};

pub fn eff_stat(raw: u32) -> u32 {
    if raw > 1200 {
        1200 + (raw - 1200) / 2
    } else {
        raw
    }
}

pub fn race_reward(base: u32, race_bonus_pct: u32, red_active: bool) -> u32 {
    let after_rb = (base as f64 * (1.0 + race_bonus_pct as f64 / 100.0)).floor();
    if red_active {
        (after_rb * 1.35).floor() as u32
    } else {
        after_rb as u32
    }
}

pub fn lb_label(lb: u8) -> String {
    if lb >= 4 {
        "MLB".to_string()
    } else {
        format!("{lb}LB")
    }
}

pub fn effective_card_lb(profile: &AppProfile, id: &str, is_borrow: bool) -> u8 {
    if is_borrow {
        return 4;
    }
    if let Some(&lb) = profile.owned.get(id) {
        return lb.min(4);
    }
    if let Some(c) = find_card(profile, id) {
        if c.rarity == Rarity::SR { 4 } else { 0 }
    } else {
        0
    }
}

pub fn all_cards(profile: &AppProfile) -> Vec<CardInfo> {
    let mut out: Vec<CardInfo> = CARDS.iter().map(CardInfo::from).collect();
    for c in &profile.custom_cards {
        out.push(CardInfo::from(c));
    }
    out
}

pub fn find_card(profile: &AppProfile, id: &str) -> Option<CardInfo> {
    all_cards(profile).into_iter().find(|c| c.id == id)
}

pub fn get_target(id: &str) -> &'static TargetDef {
    TARGETS.iter().find(|t| t.id == id).unwrap_or(&TARGETS[0])
}

pub fn get_uma(id: &str) -> &'static UmaDef {
    UMAS.iter().find(|u| u.id == id).unwrap_or(&UMAS[0])
}

pub fn get_phase(id: &str) -> &'static PhaseDef {
    PHASES.iter().find(|p| p.id == id).unwrap_or(&PHASES[4])
}

// ---------------- Insight Tree Engine ----------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TreeStatus {
    Open,
    Locked,
    Clinched,
    Decided,
    Tie,
    Race,
}

#[derive(Debug, Clone)]
pub struct TreeAnalysis {
    pub len: usize,
    pub c1: Option<FragColor>,
    pub c5: Option<FragColor>,
    pub counts_r: u8,
    pub counts_b: u8,
    pub counts_y: u8,
    pub passive_stat: u32,
    pub passive_sp: u32,
    pub status: TreeStatus,
    pub winner: Option<FragColor>,
    pub disq: Option<FragColor>,
    pub summary: String,
}

impl TreeAnalysis {
    pub fn count(&self, c: FragColor) -> u8 {
        match c {
            FragColor::R => self.counts_r,
            FragColor::B => self.counts_b,
            FragColor::Y => self.counts_y,
        }
    }
}

fn third_color(a: FragColor, b: FragColor) -> FragColor {
    for c in [FragColor::R, FragColor::B, FragColor::Y] {
        if c != a && c != b {
            return c;
        }
    }
    FragColor::Y
}

pub fn analyze_tree(frags: &[Shard]) -> TreeAnalysis {
    let len = frags.len();
    let mut passive_stat = 0u32;
    let mut passive_sp = 0u32;
    let mut add = |ft: FragType, val: u32| {
        if ft == FragType::Sp {
            passive_sp += val;
        } else {
            passive_stat += val;
        }
    };

    for f in frags {
        add(f.frag_type, 1);
    }
    let mut crystals: [Option<Shard>; 4] = [None; 4];
    for i in 0..4 {
        if let (Some(a), Some(b)) = (frags.get(i * 2), frags.get(i * 2 + 1)) {
            let bonus = if a.color == b.color { 2 } else { 3 };
            crystals[i] = Some(Shard { color: a.color, frag_type: a.frag_type });
            add(a.frag_type, bonus);
        }
    }
    for i in 0..2 {
        if let (Some(a), Some(b)) = (crystals[i * 2], crystals[i * 2 + 1]) {
            let bonus = if a.color == b.color { 2 } else { 3 };
            add(a.frag_type, bonus);
        }
    }

    let (mut cr, mut cb, mut cy) = (0u8, 0u8, 0u8);
    for f in frags {
        match f.color {
            FragColor::R => cr += 1,
            FragColor::B => cb += 1,
            FragColor::Y => cy += 1,
        }
    }
    let count_of = |c: FragColor| match c {
        FragColor::R => cr,
        FragColor::B => cb,
        FragColor::Y => cy,
    };

    let c1 = frags.first().map(|f| f.color);
    let c5 = frags.get(4).map(|f| f.color);

    let (status, winner, disq, summary) = if len == 0 {
        (TreeStatus::Open, None, None, "Slot #1 is OPEN — next shard locks candidate #1.".to_string())
    } else if len < 4 {
        let a = c1.unwrap();
        (TreeStatus::Open, None, None, format!("Slot #1 = {}. Slot #5 opens at 4 shards — put {} in #5 to lock 100%!", a.upper(), a.upper()))
    } else if len == 4 {
        let a = c1.unwrap();
        (TreeStatus::Open, None, None, format!("SLOT #5 IS OPEN! Put {} next to GUARANTEE {} Wisdom!", a.upper(), a.upper()))
    } else if c1 == c5 {
        let a = c1.unwrap();
        (TreeStatus::Locked, Some(a), None, format!("100% LOCKED: {} WISDOM (#1 = #5). Other 6 slots can be any color!", a.upper()))
    } else {
        let a = c1.unwrap();
        let b = c5.unwrap();
        let d = third_color(a, b);
        let na = count_of(a);
        let nb = count_of(b);
        let nd = count_of(d);
        let rem = (8usize.saturating_sub(len)) as u8;
        if len >= 8 {
            if na > nb {
                (TreeStatus::Decided, Some(a), Some(d), format!("100% {} ({na} vs {nb}; {}={nd} disqualified!).", a.upper(), d.upper()))
            } else if nb > na {
                (TreeStatus::Decided, Some(b), Some(d), format!("100% {} ({nb} vs {na}; {}={nd} disqualified!).", b.upper(), d.upper()))
            } else {
                (TreeStatus::Tie, None, Some(d), format!("50/50 COIN FLIP: {} ({na}) vs {} ({nb}). {} disqualified!", a.upper(), b.upper(), d.upper()))
            }
        } else if na > nb + rem {
            (TreeStatus::Clinched, Some(a), Some(d), format!("Clinched {} ({na} vs {nb}, {rem} left; {} disqualified).", a.upper(), d.upper()))
        } else if nb > na + rem {
            (TreeStatus::Clinched, Some(b), Some(d), format!("Clinched {} ({nb} vs {na}, {rem} left; {} disqualified).", b.upper(), d.upper()))
        } else {
            let need_a = (nb as i32 - na as i32 + 1).max(1);
            let need_b = (na as i32 - nb as i32 + 1).max(1);
            (TreeStatus::Race, None, Some(d), format!("Candidates: {}={na} vs {}={nb} ({rem} left; {} disqualified). Need +{need_a} {} or +{need_b} {}.", a.upper(), b.upper(), d.upper(), a.upper(), b.upper()))
        }
    };

    TreeAnalysis {
        len,
        c1,
        c5,
        counts_r: cr,
        counts_b: cb,
        counts_y: cy,
        passive_stat,
        passive_sp,
        status,
        winner,
        disq,
        summary,
    }
}

// ---------------- Deck Builder & Hint Pruning ----------------

#[derive(Debug, Clone)]
pub struct DeckTelemetry {
    pub total_rb: u32,
    pub total_sp_bonus: u32,
    pub swbc_red_sp: u32,
    pub ramonu_target: u8,
    pub wit_count: usize,
    pub warnings: Vec<String>,
}

pub fn deck_telemetry(profile: &AppProfile) -> DeckTelemetry {
    let mut total_rb = 0u32;
    let mut total_sp_bonus = 0u32;
    let mut wit_count = 0usize;
    let mut warnings = Vec::new();
    let cards: Vec<Option<CardInfo>> = profile.deck.iter().map(|id| find_card(profile, id)).collect();

    let mut highest_hl_non_group: Option<(usize, u8, String)> = None;

    for (idx, maybe_c) in cards.iter().enumerate() {
        if let Some(c) = maybe_c {
            let lb = effective_card_lb(profile, &c.id, idx == 5);
            let (s, _, _) = card_lb_stats(c, lb);
            total_rb += s.race_bonus as u32;
            total_sp_bonus += (s.stat_bonus[5] + s.bonded_stat_bonus[5]) as u32;
            if c.card_type == CardType::Wit {
                wit_count += 1;
            }
            if s.init_bond == 0 {
                warnings.push(format!("{} ({}) has 0 initial bond — force early Blue bursts & hints!", c.name, lb_label(lb)));
            }
            if idx < 5 && c.rarity == Rarity::SSR && !matches!(c.card_type, CardType::Group | CardType::Pal) && lb <= 1 {
                warnings.push(format!("{} (Slot #{}) is only {}. Good MLB SRs usually beat 0–1LB stat SSRs!", c.name, idx + 1, lb_label(lb)));
            }
            if idx < 5 && !matches!(c.card_type, CardType::Group | CardType::Pal) && s.hint_lv >= 4 {
                if highest_hl_non_group.as_ref().map(|(_, h, _)| s.hint_lv > *h).unwrap_or(true) {
                    highest_hl_non_group = Some((idx, s.hint_lv, c.name.clone()));
                }
            }
        }
    }
    let is_debuff = is_debuffer_target(&profile.target_id);
    if is_debuff {
        let has_card = |cid: &str| profile.deck.iter().any(|x| x == cid);
        if profile.target_id == "debuff_med" && !has_card("gold_city_spd") {
            warnings.push("DEBUFF (Med): Missing Gold City (Run(my)way) SSR Speed for Keen Eye + 564 Escapades combo!".into());
        }
        if profile.target_id == "debuff_long" && has_card("gold_city_spd") {
            warnings.push("DEBUFF (Long): Drop Gold City SSR Speed on 3200m Long so 564 Escapades guarantees Dominator!".into());
        }
        if !has_card("marvelous_wit_sr") {
            warnings.push("DEBUFF: Missing Marvelous Sunday SR Wit (Hesitant Front + Pace — covers ~80% of CM winners)!".into());
        }
        warnings.push("DEBUFF RULE: DO NOT buy Divine Speed / extra Golds, and DO NOT evolve Dominator!".into());
    }
    if wit_count > 2 && !is_debuff {
        warnings.push(format!("Running {wit_count} Wit cards — >2 Wit cards is generally not recommended in GM."));
    }
    if let Some((pos, hl, name)) = highest_hl_non_group {
        if pos > 0 {
            warnings.push(format!("{name} (HL{hl}) is in Slot #{} instead of Slot #1! Click Re-Sort HL4→0 for Blue Wisdom hint pruning.", pos + 1));
        }
    }

    DeckTelemetry {
        total_rb,
        total_sp_bonus,
        swbc_red_sp: race_reward(70, total_rb, true),
        ramonu_target: if profile.unique_is_speed { 4 } else { 5 },
        wit_count,
        warnings,
    }
}

pub fn sort_slots_hint_pruning(profile: &AppProfile, five: &[String]) -> [String; 5] {
    let mut group = Vec::new();
    let mut rest = Vec::new();
    for id in five {
        if let Some(c) = find_card(profile, id) {
            if c.card_type == CardType::Group {
                group.push(id.clone());
            } else {
                rest.push(id.clone());
            }
        } else {
            rest.push(id.clone());
        }
    }
    let score_cache: BTreeMap<String, f32> = rest
        .iter()
        .filter_map(|id| {
            let c = find_card(profile, id)?;
            let lb = effective_card_lb(profile, id, false);
            Some((id.clone(), eval_card_single_lb(profile, &c, lb, &[]).total_score))
        })
        .collect();
    rest.sort_by(|a, b| {
        let ha = find_card(profile, a)
            .map(|c| card_lb_stats(&c, effective_card_lb(profile, a, false)).0.hint_lv)
            .unwrap_or(0);
        let hb = find_card(profile, b)
            .map(|c| card_lb_stats(&c, effective_card_lb(profile, b, false)).0.hint_lv)
            .unwrap_or(0);
        hb.cmp(&ha).then_with(|| {
            let sa = score_cache.get(a).copied().unwrap_or(0.0);
            let sb = score_cache.get(b).copied().unwrap_or(0.0);
            sb.partial_cmp(&sa).unwrap_or(std::cmp::Ordering::Equal)
        })
    });
    let mut out = Vec::with_capacity(5);
    if let Some(g) = group.first() {
        for x in rest.iter().take(4) {
            out.push(x.clone());
        }
        out.push(g.clone());
        for x in rest.iter().skip(4) {
            if out.len() < 5 {
                out.push(x.clone());
            }
        }
    } else {
        for x in rest.into_iter().take(5) {
            out.push(x);
        }
    }
    while out.len() < 5 {
        out.push("sweep_sr".to_string());
    }
    [out[0].clone(), out[1].clone(), out[2].clone(), out[3].clone(), out[4].clone()]
}

fn card_char_key(id: &str) -> Option<&'static str> {
    match id {
        "rudolf_stam_ssr" | "rudolf_stam_sr" => Some("rudolf"),
        "nature_pow" | "nature_wit_sr" => Some("nice_nature"),
        "marvelous_spd" | "marvelous_wit_sr" => Some("marvelous"),
        "gold_city" | "gold_city_spd" => Some("gold_city"),
        "yaeno_guts" | "yaeno_pow" => Some("yaeno"),
        "pocket_spd" | "pocket_sr" => Some("pocket"),
        "fuku_spd" | "fuku_wit_sr" => Some("fuku"),
        "oguri_wit" | "oguri_guts_sr" => Some("oguri"),
        "kris_stam" | "kris_guts" => Some("kris_s"),
        "el_pow" | "pasa_spd" => Some("el_condor"),
        "seiun_wit_sr" => Some("seiun"),
        "tachyon_spd" => Some("tachyon"),
        "mayano_stam_sr" => Some("mayano"),
        _ => None,
    }
}

fn trainee_char_key(trainee_id: &str) -> Option<&'static str> {
    match trainee_id {
        "rudolf" => Some("rudolf"),
        "nice_nature" => Some("nice_nature"),
        "seiun" => Some("seiun"),
        "tachyon" => Some("tachyon"),
        "wed_mayano" => Some("mayano"),
        _ => None,
    }
}

fn has_card_char_conflict(id: &str, borrow: &str, picked: &[String]) -> bool {
    let Some(k) = card_char_key(id) else {
        return false;
    };
    card_char_key(borrow) == Some(k) || picked.iter().any(|e| card_char_key(e) == Some(k))
}

pub fn auto_build_deck(profile: &AppProfile) -> ([String; 6], String) {
    let tgt = get_target(&profile.target_id);
    if is_debuffer_target(tgt.id) {
        let is_med = tgt.id == "debuff_med";
        let owns = |id: &str| profile.owned.contains_key(id);
        let conflicts_trainee = |id: &str| {
            matches!(
                (trainee_char_key(&profile.trainee_id), card_char_key(id)),
                (Some(a), Some(b)) if a == b
            )
        };
        let conflicts_with = |id: &str, picked: &[String], borrow: &str| {
            conflicts_trainee(id) || has_card_char_conflict(id, borrow, picked)
        };
        let borrow = if is_med && !owns("gold_city_spd") {
            "gold_city_spd".to_string()
        } else if !owns("prog") {
            "prog".to_string()
        } else if !owns("rudolf_stam_ssr") && !conflicts_trainee("rudolf_stam_ssr") {
            "rudolf_stam_ssr".to_string()
        } else if !owns("marvelous_wit_sr") {
            "marvelous_wit_sr".to_string()
        } else {
            "ramonu".to_string()
        };
        let mut picked: Vec<String> = Vec::new();
        let mut push_cand = |id: &str| {
            if picked.len() >= 5 || id == borrow || picked.iter().any(|x| x == id) {
                return;
            }
            if !is_med && id == "gold_city_spd" {
                return;
            }
            if conflicts_with(id, &picked, &borrow) {
                return;
            }
            if owns(id) {
                picked.push(id.to_string());
            }
        };
        // Prioritize Progenitors, core debuff hint cards, then Wit sticks
        let priority = [
            "prog",
            "marvelous_wit_sr",
            "rudolf_stam_ssr",
            "rudolf_stam_sr",
            "gold_city_spd",
            "yaeno_pow",
            "seiun_wit_sr",
            "nature_wit_sr",
            "aoi_pal_sr",
            "air_groove_sr",
            "rice_stam_ssr",
            "mr_cb",
            "ramonu",
            "finemo",
            "daiwa_wit_sr",
        ];
        for id in priority {
            push_cand(id);
        }
        // Fallback fill from any owned Wit/Stamina/etc. or classic debuff SRs
        for fb in ["marvelous_wit_sr", "rudolf_stam_sr", "seiun_wit_sr", "aoi_pal_sr", "air_groove_sr", "daiwa_wit_sr"] {
            if picked.len() >= 5 {
                break;
            }
            if fb != borrow && !conflicts_with(fb, &picked, &borrow) && !picked.iter().any(|x| x == fb) {
                picked.push(fb.to_string());
            }
        }
        let ordered5 = sort_slots_hint_pruning(profile, &picked);
        let deck = [
            ordered5[0].clone(),
            ordered5[1].clone(),
            ordered5[2].clone(),
            ordered5[3].clone(),
            ordered5[4].clone(),
            borrow.clone(),
        ];
        return (deck, borrow);
    }
    let is_long = tgt.dist == "Long";
    let is_sprint_mile = tgt.dist == "Sprint" || tgt.dist == "Mile";
    let owned_ids: Vec<String> = profile
        .owned
        .keys()
        .filter(|id| find_card(profile, id).is_some())
        .cloned()
        .collect();

    // Pick best borrow card using exact MLB EV (+ GM mandatory Progenitors / distance meta rules)
    let borrow = if !owned_ids.iter().any(|x| x == "prog") {
        "prog".to_string()
    } else {
        let borrow_candidates = [
            "ramonu",
            "mcqueen_stam",
            "kitasan",
            "gold_city",
            "bourbon_wit",
            "finemo",
            "creek",
            "tachyon_spd",
            "maruzensky_spd",
        ];
        let max_spd = if is_sprint_mile { 3u8 } else { 2u8 };
        // Pre-score owned cards once (without teammate context) to seed borrow evaluation
        let mut owned_scored: Vec<(String, CardInfo, u8, f32)> = owned_ids
            .iter()
            .filter_map(|id| {
                let c = find_card(profile, id)?;
                let lb = effective_card_lb(profile, id, false);
                let sc = eval_card_single_lb(profile, &c, lb, &[]).total_score;
                Some((id.clone(), c, lb, sc))
            })
            .collect();
        owned_scored.sort_by(|a, b| b.3.partial_cmp(&a.3).unwrap_or(std::cmp::Ordering::Equal));

        let mut best_b = "ramonu".to_string();
        let mut best_b_score = f32::NEG_INFINITY;
        for bid in borrow_candidates {
            // Skip borrowing a card already owned at MLB (or LB3+ for core stat SSRs)
            if let Some(&own_lb) = profile.owned.get(bid) {
                if own_lb >= 4 {
                    continue;
                }
            }
            let Some(bc) = find_card(profile, bid) else { continue; };
            let mut spd_cnt = if bc.card_type == CardType::Speed { 1u8 } else { 0u8 };
            let mut wit_cnt = if bc.card_type == CardType::Wit { 1u8 } else { 0u8 };
            let mut cand_fixed: Vec<(CardInfo, u8)> = Vec::with_capacity(4);
            for (oid, oc, olb, _) in &owned_scored {
                if cand_fixed.len() >= 4 {
                    break;
                }
                if oid == bid {
                    continue;
                }
                if oc.card_type == CardType::Speed && spd_cnt >= max_spd {
                    continue;
                }
                if oc.card_type == CardType::Wit && wit_cnt >= 2 {
                    continue;
                }
                if oc.card_type == CardType::Speed {
                    spd_cnt += 1;
                }
                if oc.card_type == CardType::Wit {
                    wit_cnt += 1;
                }
                cand_fixed.push((oc.clone(), *olb));
            }
            let mut sc = eval_card_single_lb(profile, &bc, 4, &cand_fixed).total_score;
            // Scenario / distance / style meta weights for key missing borrows
            if bid == "ramonu" && profile.owned.get("ramonu").copied().unwrap_or(0) <= 2 {
                sc += 220.0;
            }
            if bid == "mcqueen_stam" && is_long {
                sc += 200.0;
            }
            if bid == "gold_city" && tgt.id == "cm25" {
                sc += 180.0;
            }
            if bid == "bourbon_wit" && profile.style == Style::Front {
                sc += 140.0;
            }
            if bid == "kitasan" && profile.owned.get("kitasan").copied().unwrap_or(0) <= 1 {
                sc += 110.0;
            }
            if sc > best_b_score {
                best_b_score = sc;
                best_b = bid.to_string();
            }
        }
        best_b
    };

    let mut picked = Vec::new();
    let mut fixed_pairs: Vec<(CardInfo, u8)> = Vec::new();
    let mut counts: BTreeMap<CardType, u8> = BTreeMap::new();
    if let Some(bc) = find_card(profile, &borrow) {
        *counts.entry(bc.card_type).or_insert(0) += 1;
        fixed_pairs.push((bc, 4));
    }
    if owned_ids.iter().any(|x| x == "prog") && borrow != "prog" {
        if let Some(pc) = find_card(profile, "prog") {
            let lb = effective_card_lb(profile, "prog", false);
            picked.push("prog".to_string());
            fixed_pairs.push((pc, lb));
            *counts.entry(CardType::Group).or_insert(0) += 1;
        }
    }

    let max_spd = if is_sprint_mile { 3u8 } else { 2u8 };
    let need_stam = is_long && counts.get(&CardType::Stamina).copied().unwrap_or(0) == 0;

    // Greedy exact-EV selection against already-picked deck members
    let mut remaining: Vec<String> = owned_ids
        .into_iter()
        .filter(|id| id != &borrow && !picked.contains(id))
        .collect();

    while picked.len() < 5 && !remaining.is_empty() {
        let enforce_stam_now = need_stam
            && counts.get(&CardType::Stamina).copied().unwrap_or(0) == 0
            && remaining.iter().any(|id| {
                find_card(profile, id).map(|c| c.card_type == CardType::Stamina).unwrap_or(false)
            });

        let mut best_idx: Option<usize> = None;
        let mut best_score = f32::NEG_INFINITY;

        for (ri, id) in remaining.iter().enumerate() {
            let Some(c) = find_card(profile, id) else { continue; };
            if matches!(c.card_type, CardType::Group | CardType::Pal) {
                continue;
            }
            if has_card_char_conflict(id, &borrow, &picked) {
                continue;
            }
            if c.card_type == CardType::Wit && counts.get(&CardType::Wit).copied().unwrap_or(0) >= 2 {
                continue;
            }
            if c.card_type == CardType::Speed && counts.get(&CardType::Speed).copied().unwrap_or(0) >= max_spd {
                continue;
            }
            if c.card_type == CardType::Stamina && !is_long && counts.get(&CardType::Stamina).copied().unwrap_or(0) >= 1 {
                continue;
            }
            if enforce_stam_now && picked.len() == 4 && c.card_type != CardType::Stamina {
                continue;
            }
            let lb = effective_card_lb(profile, id, false);
            let mut sc = eval_card_single_lb(profile, &c, lb, &fixed_pairs).total_score;
            if is_long && c.card_type == CardType::Stamina {
                sc += 65.0;
            }
            if is_sprint_mile && c.card_type == CardType::Guts {
                sc += 35.0;
            }
            if profile.growth[4] >= 20 && c.card_type == CardType::Wit && c.id != "ramonu" {
                sc -= 45.0;
            }
            if sc > best_score {
                best_score = sc;
                best_idx = Some(ri);
            }
        }

        if let Some(bi) = best_idx {
            let id = remaining.remove(bi);
            if let Some(c) = find_card(profile, &id) {
                let lb = effective_card_lb(profile, &id, false);
                *counts.entry(c.card_type).or_insert(0) += 1;
                fixed_pairs.push((c, lb));
                picked.push(id);
            }
        } else {
            break;
        }
    }

    // Relax constraints if still under 5 slots
    for id in remaining {
        if picked.len() >= 5 {
            break;
        }
        if let Some(c) = find_card(profile, &id) {
            if !matches!(c.card_type, CardType::Group | CardType::Pal)
                && !picked.contains(&id)
                && !has_card_char_conflict(&id, &borrow, &picked)
            {
                picked.push(id);
            }
        }
    }
    for fb in ["sweep_sr", "shinko_sr", "daiwa_wit_sr", "haru", "cafe_stam_sr"] {
        if picked.len() >= 5 {
            break;
        }
        if !picked.iter().any(|x| x == fb) && borrow != fb {
            picked.push(fb.to_string());
        }
    }
    let ordered5 = sort_slots_hint_pruning(profile, &picked);
    let deck = [
        ordered5[0].clone(),
        ordered5[1].clone(),
        ordered5[2].clone(),
        ordered5[3].clone(),
        ordered5[4].clone(),
        borrow.clone(),
    ];
    (deck, borrow)
}

// ---------------- Parenting & Spark Math ----------------

#[derive(Debug, Clone)]
pub struct ParentOdds {
    pub pink_s_pct: f64,
    pub pink_stars_total: u32,
    pub p1_green_pct: f64,
    pub p2_green_pct: f64,
    pub affinity_mult: f64,
    pub audits: Vec<String>,
}

pub fn white_spark_proc_2_aprils(n: u8, stars: u8, affinity: u32) -> f64 {
    if n == 0 {
        return 0.0;
    }
    let base = match stars {
        1 => 0.03,
        2 => 0.06,
        _ => 0.09,
    };
    let mult = 1.0 + affinity as f64 / 100.0;
    let p = (base * mult).min(1.0);
    (1.0 - (1.0 - p).powi(2 * n as i32)) * 100.0
}

pub fn white_spark_loop_odds(n: u8) -> (f64, f64, f64) {
    let f = 1.1_f64.powi(n as i32);
    ((20.0 * f).min(100.0), (25.0 * f).min(100.0), (40.0 * f).min(100.0))
}

pub fn calc_parent_odds(profile: &AppProfile) -> ParentOdds {
    let p = &profile.parents;
    let mult = 1.0 + p.affinity as f64 / 100.0;
    let pink_base = |s: u8| match s {
        1 => 0.02,
        2 => 0.03,
        3 => 0.05,
        _ => 0.0,
    };
    let green_base = |s: u8| match s {
        1 => 0.05,
        2 => 0.10,
        _ => 0.15,
    };
    let mut miss_pink = 1.0;
    let mut pink_stars_total = 0u32;
    for &s in &p.pink_slots {
        pink_stars_total += s as u32;
        let prob = (pink_base(s) * mult).min(1.0);
        miss_pink *= (1.0 - prob).powi(2);
    }
    let p1_g = (1.0 - (1.0 - (green_base(p.p1_green_stars) * mult).min(1.0)).powi(2)) * 100.0;
    let p2_g = (1.0 - (1.0 - (green_base(p.p2_green_stars) * mult).min(1.0)).powi(2)) * 100.0;

    let has = |id: &str| p.p1_unique == id || p.p2_unique == id;
    let mut audits = Vec::new();
    let tgt = get_target(&profile.target_id);
    if is_debuffer_target(tgt.id) {
        if !has("goldship_564") {
            audits.push("WARN: Debuffer missing Summer Gold Ship (564 Escapades) inherit — required for Keen Eye / Dominator backup!".into());
        } else {
            audits.push("OK: Summer Gold Ship (564 Escapades) equipped — keep ZERO extra Golds to avoid diluting 564!".into());
        }
    } else {
        if profile.style == Style::Front && tgt.id != "tt" && !has("angling") {
            audits.push("WARN: Front Runner missing Seiun Sky (Angling and Scheming) — #1 Front accel!".into());
        }
        if tgt.id == "cm23" && profile.style == Style::Pace && has("dober") {
            audits.push("TRAP: CM23 Pace Chaser should NOT run Moving Past — fight for Top 3 w/ Banquet!".into());
        }
        if tgt.id == "cm23" && matches!(profile.style, Style::Front | Style::Pace) && has("banquet") {
            audits.push("OK: NY Kitasan (Bring on the Banquet!) works inside CM23 Accel Zone.".into());
        }
        if matches!(profile.style, Style::Late | Style::End) && !has("dober") && !has("iron") {
            audits.push("TIP: Consider Mejiro Dober (Moving Past) and/or Mejiro Ryan (Iron!) for Corner 3 accel.".into());
        }
        if tgt.id == "tt" && !has("goldship_564") {
            audits.push("TIP: Summer Gold Ship (564 Escapades) is the #1 Team Trials scoring inherit!".into());
        }
        if tgt.id == "cm26" && !has("tarumae") {
            audits.push("TIP: Hokko Tarumae (Shine On, Tomakomai!) is the premier Dirt Mile inherit.".into());
        }
    }
    if audits.is_empty() {
        audits.push("OK: Parent uniques look well-aligned with your active goal & style.".into());
    }

    ParentOdds {
        pink_s_pct: (1.0 - miss_pink) * 100.0,
        pink_stars_total,
        p1_green_pct: p1_g,
        p2_green_pct: p2_g,
        affinity_mult: mult,
        audits,
    }
}

// ---------------- Turn EV Advisor ----------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RiskTag {
    Safe,
    PositiveGamble,
    NegativeTrap,
}

impl RiskTag {
    pub fn as_str(&self) -> &'static str {
        match self {
            RiskTag::Safe => "Safe",
            RiskTag::PositiveGamble => "Positive-EV Gamble",
            RiskTag::NegativeTrap => "Negative-EV Trap",
        }
    }
}

#[derive(Debug, Clone)]
pub struct TurnEvalRow {
    pub id: String,
    pub label: String,
    pub net_ev: f32,
    pub is_safe: bool,
    pub fail_pct: u8,
    pub break_even_fail: Option<u8>,
    pub tag: RiskTag,
    pub tree_note: String,
    pub reason: String,
}

#[derive(Debug, Clone)]
pub struct TurnEvaluation {
    pub rows: Vec<TurnEvalRow>,
    pub alerts: Vec<String>,
    pub tree: TreeAnalysis,
}

pub fn evaluate_turn(profile: &AppProfile) -> TurnEvaluation {
    let run = &profile.run;
    let phase = get_phase(&run.phase_id);
    let tgt = get_target(&profile.target_id);
    let tel = deck_telemetry(profile);
    let tree = analyze_tree(&run.frags);
    let len = run.frags.len();

    let is_debuff = is_debuffer_target(&profile.target_id);
    let target_color = if is_debuff {
        if matches!(phase.special_race, Some("WBC") | Some("SWBC")) {
            FragColor::R
        } else {
            FragColor::B
        }
    } else if phase.is_red_setup || matches!(phase.special_race, Some("WBC") | Some("SWBC")) || phase.is_finale_t0 {
        FragColor::R
    } else if phase.stage == "jr" && run.lvl_blue < 1 {
        FragColor::B
    } else if run.lvl_red < 3 && run.lvl_blue >= 2 {
        FragColor::R
    } else if run.lvl_blue <= run.lvl_yellow {
        FragColor::B
    } else {
        FragColor::Y
    };

    let stat_weight = |i: usize| -> f32 {
        let cur = run.stats[i];
        let t = tgt.stats[i].max(1);
        let deficit = t.saturating_sub(cur) as f32;
        let cap_factor = if cur >= GM_CAPS[i] { 0.1 } else if cur >= 1200 { 0.52 } else { 1.0 };
        (1.0 + (deficit / 800.0).min(0.65)) * cap_factor
    };
    let avg_w: f32 = (0..5).map(stat_weight).sum::<f32>() / 5.0;

    let sim_tree = |color: FragColor, cnt: u8| -> (f32, String) {
        if phase.no_shards {
            return (0.0, "No shards before Turn 3.".into());
        }
        if len >= 8 {
            return (-35.0, "8/8 FULL — shard WASTED! Absorb first!".into());
        }
        let actual = if len == 7 { 1 } else { (cnt as usize).min(8 - len) };
        let wasted_double = len == 7 && cnt >= 2;
        let mut sim = run.frags.clone();
        for _ in 0..actual {
            sim.push(Shard { color, frag_type: FragType::Stat });
        }
        let after = analyze_tree(&sim);
        let mut bonus = actual as f32 * 11.0;
        let mut notes = Vec::new();
        if wasted_double {
            bonus -= 14.0;
            notes.push("Wastes 2× at 7/8 shards!".to_string());
        }
        if len == 0 {
            if color == target_color {
                bonus += 24.0;
                notes.push(format!("Sets {} in Slot #1!", color.upper()));
            } else {
                bonus -= 6.0;
                notes.push(format!("Puts {} in #1 (want {})", color.upper(), target_color.upper()));
            }
        } else if len == 4 {
            if Some(color) == tree.c1 && color == target_color {
                bonus += 32.0;
                notes.push(format!("LOCKS 100% {} (#1=#5)!", color.upper()));
            } else if color == target_color && tree.c1 != Some(target_color) {
                bonus += 22.0;
                notes.push(format!("Opens {} salvage in #5!", target_color.upper()));
            } else if Some(color) != tree.c1 && tree.c1 == Some(target_color) {
                bonus -= 18.0;
                notes.push(format!("Breaks {} #1 lock!", target_color.upper()));
            } else {
                notes.push(format!("Sets #5 = {}", color.upper()));
            }
        } else if let (Some(a), Some(b)) = (tree.c1, tree.c5) {
            if a != b {
                if Some(color) == tree.disq {
                    bonus -= 4.0;
                    notes.push(format!("{} disqualified in tiebreak", color.label()));
                } else if color == target_color {
                    bonus += 16.0;
                    notes.push(format!("Adds {} vote in tiebreak!", color.label()));
                }
                if matches!(after.status, TreeStatus::Clinched | TreeStatus::Decided) {
                    if let Some(w) = after.winner {
                        notes.push(format!("Clinches {}!", w.upper()));
                    }
                }
            } else if len < 8 {
                notes.push(format!("Safe filler ({} locked)", a.upper()));
            }
        }
        if after.len == 8 && notes.iter().all(|n| !n.contains("LOCK") && !n.contains("Clinch")) {
            if let Some(w) = after.winner {
                notes.push(format!("Completes {} Wisdom!", w.upper()));
            } else {
                notes.push("Completes 50/50 tie Wisdom!".to_string());
            }
        }
        if actual == 2 && len != 4 && len != 0 {
            bonus += 6.0;
        }
        (bonus, if notes.is_empty() { format!("+{actual} {}", color.label()) } else { notes.join(" ") })
    };

    let mut alerts = Vec::new();
    if run.neg_status && run.godolphin_cleanse && run.outings_unlocked {
        alerts.push("PRIORITY: Negative Status active & Godolphin Cleanse ready — take Outing (Almost like Magic) over Infirmary!".into());
    }
    if let Some(sr) = phase.special_race {
        if len == 8 && tree.winner == Some(FragColor::R) {
            let base_sp = match sr { "GR" => 50, "WBC" => 60, _ => 70 };
            let sp = race_reward(base_sp, tel.total_rb, true);
            alerts.push(format!("LATE DEC {sr}: ABSORB RED WISDOM NOW before racing! Projected SP = +{sp} SP ({}% RB × 1.35 Red).", tel.total_rb));
        }
    }
    if phase.is_finale_extra && len == 8 && tree.winner == Some(FragColor::R) {
        alerts.push("FINALE TRAP: Absorbing Red on Extra Turns 1–5 EXPIRES before the GM Finale! Save for Turn 0 (+7 All / +28 SP) or pop for a massive rainbow.".into());
    }
    if phase.is_finale_t0 {
        alerts.push("Finale Turn 0 Math: Red gives only +7 All Stats & +28 SP (+35% of +20 All / +80 SP).".into());
    }
    if is_debuff && (phase.is_finale_extra || phase.is_finale_t0) {
        alerts.push("DEBUFF FINAL CHECK: DO NOT evolve Dominator (removes debuff!) and DO NOT buy Divine Speed / extra Golds (dilutes 564!).".into());
    }
    let obj_guard = run.obj_next && (len == 0 || len == 4) && phase.is_red_setup;
    if obj_guard {
        alerts.push(format!("OBJECTIVE RACE GUARD: At {len}/8 shards w/ forced 2× Objective Race next turn — take a 1-shard turn first!"));
    }
    if run.energy < 45 && !phase.is_finale_t0 {
        alerts.push("Energy <45%: Check Break-Even Fail % vs Wit, Outing, or ×2 Rest before gambling.".into());
    }

    let fail_stage_mult = match phase.stage { "jr" => 0.85_f32, "cl" => 1.0_f32, _ => 1.12_f32 };
    let red_disc = EN_RED_BY_LVL[run.lvl_red.min(5) as usize] as f32 / 100.0;
    let mut raw_rows: Vec<(TurnEvalRow, f32, f32)> = Vec::new();

    for i in 0..5 {
        let o = &run.facilities[i];
        if !o.on {
            continue;
        }
        let eff_lvl: u8 = if run.active_wisdom == ActiveWisdom::Red {
            6
        } else if phase.is_summer {
            5
        } else {
            run.facility_lvls[i].clamp(1, 5)
        };
        let base_en = GM_BASE_ENERGY[i][(eff_lvl - 1) as usize];
        let real_en_cost = if i == 4 {
            0.0_f32
        } else {
            ((-base_en) as f32 * (1.0 - red_disc)).ceil()
        };

        let fail_p = (o.fail_pct.min(99) as f32) / 100.0;
        let w = stat_weight(i);
        let stat_ev = o.gain as f32 * (w * 0.72 + avg_w * 0.28);
        let sp_ev = o.sp as f32 * 0.48;
        let rainbow_ev = if o.rainbow { 8.0 } else { 0.0 };
        let prog_ev = if o.prog {
            if !run.outings_unlocked { 28.0 } else if run.pure_passion { 22.0 } else { 12.0 }
        } else {
            0.0
        };
        let hint_ev = if o.hint { if is_debuff { 28.0 } else if phase.stage == "jr" { 11.0 } else { 7.0 } } else { 0.0 };
        let bond_ev = o.cards as f32 * if phase.stage == "jr" { 6.5 } else { 2.0 };
        let wit_en_ev = if i == 4 {
            if run.energy < 60 { 18.0 } else { 9.0 }
        } else {
            let cost_pen = if run.energy < 40 { real_en_cost * 0.52 } else { real_en_cost * 0.12 };
            -cost_pen
        };
        let wisdom_ev = match run.active_wisdom {
            ActiveWisdom::Blue => {
                let non_group = o.cards.saturating_sub(if o.prog { 1 } else { 0 }) as f32;
                non_group * (14.0 + tree.passive_stat as f32 * 0.35)
            }
            ActiveWisdom::Yellow => o.cards as f32 * 10.0,
            _ => 0.0,
        };
        let sp_shard_ev = if !phase.no_shards && o.is_sp_frag { o.cnt as f32 * 3.0 } else { 0.0 };
        let (tree_b, tree_note) = sim_tree(o.color, o.cnt);
        let guard_mod = if obj_guard && o.cnt == 1 && len == 4 { 10.0 } else { 0.0 };

        let success = stat_ev + sp_ev + rainbow_ev + prog_ev + hint_ev + bond_ev + wit_en_ev + wisdom_ev + sp_shard_ev + tree_b + guard_mod;
        // Tiered failure cost model: Wit has no stat/mood loss; non-Wit blends Normal (~74) & Severe (~155)
        let fail_cost = if i == 4 {
            32.0 * fail_stage_mult
        } else {
            let severe_prob = ((fail_p - 0.15) / 0.45).clamp(0.0, 1.0);
            ((1.0 - severe_prob) * 74.0 + severe_prob * 155.0) * fail_stage_mult
        };
        let net_ev = (1.0 - fail_p) * success - fail_p * fail_cost;

        let mut reasons = Vec::new();
        if o.rainbow { reasons.push("Rainbow 2×".to_string()); }
        if run.active_wisdom == ActiveWisdom::Blue && o.cards > 0 { reasons.push("Blue 2× Frag".into()); }
        if run.active_wisdom == ActiveWisdom::Yellow && o.cards > 0 { reasons.push("Yellow All-Rb".into()); }
        if run.active_wisdom == ActiveWisdom::Red { reasons.push("Red Lv6".into()); }
        if o.prog { reasons.push(if !run.outings_unlocked { "Prog unlock!".into() } else if run.pure_passion { "Pure Passion (+3!)".into() } else { "Prog bond/Passion".into() }); }
        if o.hint { reasons.push("Key hint!".into()); }
        if i == 4 && run.energy < 60 { reasons.push("Wit energy save".into()); }
        if o.gain >= 60 { reasons.push("Huge raw stats!".into()); }
        if o.fail_pct > 0 { reasons.push(format!("{}% fail risk", o.fail_pct)); }
        if run.stats[i] >= GM_CAPS[i] { reasons.push(format!("At {} cap!", GM_CAPS[i])); }

        raw_rows.push((
            TurnEvalRow {
                id: STAT_SHORT[i].to_lowercase(),
                label: format!("{} Training (Lv{eff_lvl})", STAT_NAMES[i]),
                net_ev,
                is_safe: o.fail_pct <= 5,
                fail_pct: o.fail_pct,
                break_even_fail: None,
                tag: RiskTag::Safe,
                tree_note,
                reason: if reasons.is_empty() { "Standard click".into() } else { reasons.join(" • ") },
            },
            success,
            fail_cost,
        ));
    }

    if run.rest_on {
        let (tb, tn) = sim_tree(run.rest_color, run.rest_cnt);
        let need = if run.energy < 35 { 62.0 } else if run.energy < 50 { 44.0 } else if run.energy < 65 { 20.0 } else { -5.0 };
        let sum_pen = if phase.is_summer { -28.0 } else { 0.0 };
        let net = need + tb + sum_pen + if run.rest_cnt >= 2 { 12.0 } else { 0.0 };
        raw_rows.push((
            TurnEvalRow {
                id: "rest".into(), label: "Rest (+50 En)".into(), net_ev: net, is_safe: true, fail_pct: 0, break_even_fail: None, tag: RiskTag::Safe, tree_note: tn,
                reason: if phase.is_summer { "Avoid Rest in Summer unless dead + x2!".into() } else if run.rest_cnt >= 2 { "x2 Rest shard catch-up!".into() } else if run.energy < 50 { "Energy <50% floor".into() } else { "Energy already healthy".into() },
            },
            net, 0.0,
        ));
    }

    if run.outing_on {
        let (tb, tn) = sim_tree(run.outing_color, run.outing_cnt);
        let (val, reason) = if !run.outings_unlocked {
            (-40.0, "LOCKED — rush Progenitors bond to 60 first!")
        } else if run.outing_kind == "godolphin" && run.neg_status && run.godolphin_cleanse {
            (160.0, "PRIORITY CLEANSE! Saves Infirmary turn + En/Mood!")
        } else if run.outing_kind == "godolphin" && !run.neg_status {
            (18.0, "Hold Godolphin Barb as emergency status cleanse!")
        } else if run.outing_kind == "final5" {
            (if phase.is_finale_extra || phase.is_summer { 105.0 } else { 42.0 }, "5th Outing: Divine Speed Lv3 + Pure Passion!")
        } else {
            let mut v = 30.0;
            if run.energy < 55 { v += 30.0; }
            if run.mood != "Great" { v += 22.0; }
            (v, if run.outing_kind == "darley" { "Darley #1 early: En+45, Mood+1, SP+24" } else { "Byerley early: Max En+4, En+32, Mood+1" })
        };
        let net = val + tb;
        raw_rows.push((
            TurnEvalRow {
                id: "outing".into(), label: format!("Prog. Outing ({})", run.outing_kind), net_ev: net, is_safe: true, fail_pct: 0, break_even_fail: None, tag: RiskTag::Safe, tree_note: tn, reason: reason.into(),
            },
            net, 0.0,
        ));
    }

    if run.race_on {
        let (tb, tn) = sim_tree(run.race_color, run.race_cnt);
        let red_active = run.active_wisdom == ActiveWisdom::Red;
        let sp_est = race_reward(55, tel.total_rb, red_active) as f32;
        let rb_b = if tel.total_rb >= 25 { 20.0 } else { 6.0 };
        let red_b = if red_active { 14.0 } else { 0.0 };
        let dead_b = if phase.is_red_setup { 12.0 } else { 0.0 };
        let net = 26.0 + sp_est * 0.45 + rb_b + red_b + dead_b + tb - if run.energy < 25 { 10.0 } else { 0.0 };
        raw_rows.push((
            TurnEvalRow {
                id: "race".into(), label: "Optional G1 Race".into(), net_ev: net, is_safe: true, fail_pct: 0, break_even_fail: None, tag: RiskTag::Safe, tree_note: tn,
                reason: format!("Est. ~{sp_est:.0} SP ({}% RB{})", tel.total_rb, if red_active { " × 1.35 Red" } else { "" }),
            },
            net, 0.0,
        ));
    }

    if run.infirmary_on {
        let net = if run.neg_status { if run.godolphin_cleanse && run.outings_unlocked { 25.0 } else { 95.0 } } else { -30.0 };
        raw_rows.push((
            TurnEvalRow {
                id: "infirmary".into(), label: "Infirmary".into(), net_ev: net, is_safe: true, fail_pct: 0, break_even_fail: None, tag: RiskTag::Safe, tree_note: "0 fragments gained!".into(),
                reason: if run.neg_status { if run.godolphin_cleanse && run.outings_unlocked { "Use Godolphin Cleanse Outing instead!".into() } else { "Clear debuff.".into() } } else { "No negative status.".into() },
            },
            net, 0.0,
        ));
    }

    let safe_baseline = raw_rows.iter().filter(|(r, _, _)| r.is_safe).map(|(r, _, _)| r.net_ev).fold(0.0_f32, f32::max);
    for (r, success, fail_cost) in &mut raw_rows {
        if !r.is_safe {
            let denom = (*success + *fail_cost).max(1.0);
            let be = if *success <= safe_baseline { 0 } else { (((*success - safe_baseline) / denom) * 100.0).clamp(0.0, 99.0).round() as u8 };
            r.break_even_fail = Some(be);
            r.tag = if r.net_ev >= safe_baseline {
                if r.fail_pct >= 10 { RiskTag::PositiveGamble } else { RiskTag::Safe }
            } else {
                RiskTag::NegativeTrap
            };
        }
    }

    raw_rows.sort_by(|a, b| b.0.net_ev.partial_cmp(&a.0.net_ev).unwrap_or(std::cmp::Ordering::Equal));
    TurnEvaluation {
        rows: raw_rows.into_iter().map(|(r, _, _)| r).collect(),
        alerts,
        tree,
    }
}

pub fn apply_turn_choice(profile: &mut AppProfile, choice_id: &str) {
    let phase = get_phase(&profile.run.phase_id);
    let en_red = EN_RED_BY_LVL[profile.run.lvl_red.min(5) as usize] as f32 / 100.0;
    let red_active = profile.run.active_wisdom == ActiveWisdom::Red;
    let push_frags = |run: &mut crate::state::RunState, color: FragColor, cnt: u8, ft: FragType| {
        if !phase.no_shards && run.frags.len() < 8 {
            let n = if run.frags.len() == 7 { 1 } else { (cnt as usize).min(8 - run.frags.len()) };
            for _ in 0..n {
                run.frags.push(Shard { color, frag_type: ft });
            }
        }
    };
    if let Some(idx) = STAT_SHORT.iter().position(|s| s.eq_ignore_ascii_case(choice_id)) {
        let o = profile.run.facilities[idx].clone();
        let eff_lvl: u8 = if red_active {
            6
        } else if phase.is_summer {
            5
        } else {
            profile.run.facility_lvls[idx].clamp(1, 5)
        };
        let primary_raw = ((o.gain as f32) * 0.78).round() as u32;
        profile.run.stats[idx] += apply_stat_over_1200(profile.run.stats[idx], primary_raw, GM_CAPS[idx]);
        // Apply remaining secondary stat split (approx)
        let sec_idx = match idx { 0 => 2, 1 => 3, 2 => 1, 3 => 0, _ => 0 };
        let sec_raw = o.gain.saturating_sub(primary_raw);
        profile.run.stats[sec_idx] += apply_stat_over_1200(profile.run.stats[sec_idx], sec_raw, GM_CAPS[sec_idx]);
        profile.run.raw_sp += o.sp;
        let base_en = GM_BASE_ENERGY[idx][(eff_lvl - 1) as usize];
        if idx == 4 {
            profile.run.energy = (profile.run.energy + base_en.max(0) as u8).min(100);
        } else {
            let cost = ((-base_en) as f32 * (1.0 - en_red)).ceil() as u8;
            profile.run.energy = profile.run.energy.saturating_sub(cost);
        }
        push_frags(&mut profile.run, o.color, o.cnt, if o.is_sp_frag { FragType::Sp } else { FragType::Stat });
    } else if choice_id == "rest" {
        profile.run.energy = (profile.run.energy + 50).min(100);
        let (c, n) = (profile.run.rest_color, profile.run.rest_cnt);
        push_frags(&mut profile.run, c, n, FragType::Stat);
    } else if choice_id == "outing" {
        let kind = profile.run.outing_kind.clone();
        let bonus = match kind.as_str() { "final5" => 52, "darley" => 45, _ => 32 };
        profile.run.energy = (profile.run.energy + bonus).min(100);
        if kind == "godolphin" {
            profile.run.neg_status = false;
            profile.run.godolphin_cleanse = false;
        }
        if kind == "final5" {
            profile.run.pure_passion = true;
        }
        profile.run.outings_done = (profile.run.outings_done + 1).min(5);
        let mood_order = ["Awful", "Bad", "Normal", "Good", "Great"];
        if let Some(pos) = mood_order.iter().position(|m| *m == profile.run.mood) {
            profile.run.mood = mood_order[(pos + 1).min(4)].to_string();
        }
        let (c, n) = (profile.run.outing_color, profile.run.outing_cnt);
        push_frags(&mut profile.run, c, n, FragType::Stat);
    } else if choice_id == "race" {
        let rb = deck_telemetry(profile).total_rb;
        profile.run.raw_sp += race_reward(55, rb, red_active);
        profile.run.fans += 12_000;
        profile.run.energy = profile.run.energy.saturating_sub(15);
        let (c, n) = (profile.run.race_color, profile.run.race_cnt);
        push_frags(&mut profile.run, c, n, FragType::Stat);
    } else if choice_id == "infirmary" {
        profile.run.neg_status = false;
        profile.run.energy = (profile.run.energy + 20).min(100);
    }
    // Single-turn Wisdom effect is consumed on any turn action
    profile.run.active_wisdom = ActiveWisdom::None;
}

// ---------------- SP Calculator ----------------

pub fn discounted_sp(base: u32, hint: u8, fast_learner: bool) -> u32 {
    let disc = HINT_DISCOUNTS[hint.min(5) as usize] + if fast_learner { 0.10 } else { 0.0 };
    (base as f32 * (1.0 - disc).max(0.1)).floor() as u32
}

// ---------------- Glue vs Salvage Checkpoint Grader ----------------

#[derive(Debug, Clone)]
pub struct CheckpointCheck {
    pub label: String,
    pub status: &'static str, // "PASS", "WARN", "RISK"
    pub detail: String,
}

#[derive(Debug, Clone)]
pub struct CheckpointGrade {
    pub verdict: &'static str,
    pub level: &'static str, // "good", "warn", "bad"
    pub checks: Vec<CheckpointCheck>,
}

pub fn grade_run_checkpoint(profile: &AppProfile) -> CheckpointGrade {
    let run = &profile.run;
    let phase = get_phase(&run.phase_id);
    let tel = deck_telemetry(profile);
    let g_sum = run.lvl_red + run.lvl_blue + run.lvl_yellow;
    let mut checks = Vec::new();

    match phase.stage {
        "jr" => {
            checks.push(CheckpointCheck {
                label: "Progenitors Outings Unlocked".into(),
                status: if run.outings_unlocked { "PASS" } else { "RISK" },
                detail: if run.outings_unlocked { "Yes — unlocks Classic NY High Speed Lv3!".into() } else { "Rush bond to 60 before Junior Late Dec!".into() },
            });
            checks.push(CheckpointCheck {
                label: "Junior Bursts (Goal: 3 / 1-1-1)".into(),
                status: if run.bursts >= 2 { "PASS" } else if run.bursts >= 1 { "WARN" } else { "RISK" },
                detail: format!("Current: {} ({}/{}/{})", run.bursts, run.lvl_red, run.lvl_blue, run.lvl_yellow),
            });
            checks.push(CheckpointCheck {
                label: "Energy Safety Floor".into(),
                status: if run.energy >= 45 { "PASS" } else { "WARN" },
                detail: format!("{}/100", run.energy),
            });
        }
        "cl" => {
            checks.push(CheckpointCheck {
                label: "Outings Unlocked".into(),
                status: if run.outings_unlocked { "PASS" } else { "RISK" },
                detail: if run.outings_unlocked { "Unlocked!".into() } else { "Missed Jr unlock — huge loss!".into() },
            });
            checks.push(CheckpointCheck {
                label: format!("Ramonu Speed Skills ({} for +20% TE)", tel.ramonu_target),
                status: if run.ramonu_skills >= tel.ramonu_target { "PASS" } else if run.ramonu_skills >= 3 { "WARN" } else { "RISK" },
                detail: format!("{}/{}", run.ramonu_skills, tel.ramonu_target),
            });
            checks.push(CheckpointCheck {
                label: "Classic Bursts (Goal: ~7 total)".into(),
                status: if run.bursts >= 6 { "PASS" } else if run.bursts >= 4 { "WARN" } else { "RISK" },
                detail: format!("Current: {} ({}/{}/{})", run.bursts, run.lvl_red, run.lvl_blue, run.lvl_yellow),
            });
            checks.push(CheckpointCheck {
                label: "Classic Speed Pace (Goal: 800–950+)".into(),
                status: if run.stats[0] >= 800 { "PASS" } else if run.stats[0] >= 600 { "WARN" } else { "RISK" },
                detail: format!("Speed: {}", run.stats[0]),
            });
        }
        _ => {
            let all3 = run.lvl_red >= 3 && run.lvl_blue >= 3 && run.lvl_yellow >= 3;
            checks.push(CheckpointCheck {
                label: "All 3 Goddesses ≥Lv3 (Firm Course Menace)".into(),
                status: if all3 { "PASS" } else if g_sum >= 7 { "WARN" } else { "RISK" },
                detail: format!("{}/{}/{} (Sum {g_sum})", run.lvl_red, run.lvl_blue, run.lvl_yellow),
            });
            checks.push(CheckpointCheck {
                label: "Finale Sum ≥12 (Lv3 Gold Hint)".into(),
                status: if g_sum >= 12 { "PASS" } else if g_sum >= 10 { "WARN" } else { "RISK" },
                detail: format!("Sum {g_sum}/12"),
            });
            checks.push(CheckpointCheck {
                label: "Raw SP Pace (Goal: 3,000+)".into(),
                status: if run.raw_sp >= 2600 { "PASS" } else if run.raw_sp >= 1800 { "WARN" } else { "RISK" },
                detail: format!("{} SP", run.raw_sp),
            });
            let fan_req = if get_target(&profile.target_id).surf == "Dirt" { 80_000 } else { 120_000 };
            checks.push(CheckpointCheck {
                label: "Unique Skill Fan Check (Sr Dec)".into(),
                status: if run.fans >= fan_req { "PASS" } else { "WARN" },
                detail: format!("{} / {} fans", run.fans, fan_req),
            });
        }
    }

    let risks = checks.iter().filter(|c| c.status == "RISK").count();
    let warns = checks.iter().filter(|c| c.status == "WARN").count();
    let (verdict, level) = if risks >= 2 {
        ("HIGH RISK — CONSIDER GLUE", "bad")
    } else if risks == 1 || warns >= 2 {
        ("SALVAGEABLE — PLAY ON", "warn")
    } else {
        ("ON PACE (UF–UE TRACK)", "good")
    };
    CheckpointGrade { verdict, level, checks }
}
