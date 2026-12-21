use serde::{Deserialize, Serialize};
use strsim::jaro_winkler;

use crate::data::{CardInfo, EventDef, FragColor, Rarity, SkillDef, UmaDef, EVENTS, SKILLS, UMAS};
use crate::state::RectNorm;

#[derive(Debug, Clone)]
pub struct RgbaFrame {
    pub width: u32,
    pub height: u32,
    pub data: Vec<u8>, // width * height * 4 RGBA
}

impl RgbaFrame {
    pub fn is_all_black(&self) -> bool {
        if self.data.is_empty() {
            return true;
        }
        let step = (self.data.len() / 4 / 200).max(1);
        let mut idx = 0usize;
        while idx + 3 < self.data.len() {
            if self.data[idx] > 4 || self.data[idx + 1] > 4 || self.data[idx + 2] > 4 {
                return false;
            }
            idx += step * 4;
        }
        true
    }

    pub fn pixel(&self, x: u32, y: u32) -> [u8; 4] {
        let cx = x.min(self.width.saturating_sub(1));
        let cy = y.min(self.height.saturating_sub(1));
        let i = ((cy * self.width + cx) * 4) as usize;
        [self.data[i], self.data[i + 1], self.data[i + 2], self.data[i + 3]]
    }
}

pub fn load_image_file(path: &std::path::Path) -> Result<RgbaFrame, String> {
    let img = image::open(path).map_err(|e| format!("Failed to open image: {e}"))?.to_rgba8();
    let (width, height) = img.dimensions();
    Ok(RgbaFrame { width, height, data: img.into_raw() })
}

pub fn rect_to_px(frame: &RgbaFrame, r: &RectNorm) -> (u32, u32, u32, u32) {
    let c = r.clamped();
    let x0 = (c.x * frame.width as f32).round() as u32;
    let y0 = (c.y * frame.height as f32).round() as u32;
    let w = (c.w * frame.width as f32).round().max(1.0) as u32;
    let h = (c.h * frame.height as f32).round().max(1.0) as u32;
    let cw = w.min(frame.width.saturating_sub(x0)).max(1);
    let ch = h.min(frame.height.saturating_sub(y0)).max(1);
    (x0, y0, cw, ch)
}

/// Crop region, convert RGBA -> BGRA, and upscale by `scale` (nearest-neighbor crispness for UI fonts).
pub fn crop_bgra_upscaled(frame: &RgbaFrame, r: &RectNorm, scale: u32) -> (u32, u32, Vec<u8>) {
    let (x0, y0, cw, ch) = rect_to_px(frame, r);
    let s = scale.max(1);
    let ow = cw * s;
    let oh = ch * s;
    let mut out = vec![0u8; (ow * oh * 4) as usize];
    for sy in 0..ch {
        for sx in 0..cw {
            let [rr, gg, bb, aa] = frame.pixel(x0 + sx, y0 + sy);
            for dy in 0..s {
                let oy = sy * s + dy;
                for dx in 0..s {
                    let ox = sx * s + dx;
                    let oi = ((oy * ow + ox) * 4) as usize;
                    out[oi] = bb;
                    out[oi + 1] = gg;
                    out[oi + 2] = rr;
                    out[oi + 3] = aa;
                }
            }
        }
    }
    (ow, oh, out)
}

pub fn rgb_to_hsv(r: u8, g: u8, b: u8) -> (f32, f32, f32) {
    let rf = r as f32 / 255.0;
    let gf = g as f32 / 255.0;
    let bf = b as f32 / 255.0;
    let max = rf.max(gf).max(bf);
    let min = rf.min(gf).min(bf);
    let delta = max - min;
    let v = max;
    let s = if max <= 1e-6 { 0.0 } else { delta / max };
    let h = if delta <= 1e-6 {
        0.0
    } else if (max - rf).abs() <= 1e-6 {
        60.0 * (((gf - bf) / delta).rem_euclid(6.0))
    } else if (max - gf).abs() <= 1e-6 {
        60.0 * (((bf - rf) / delta) + 2.0)
    } else {
        60.0 * (((rf - gf) / delta) + 4.0)
    };
    (h, s, v)
}

/// Sub-1ms HSV classifier for the 8 Grandmasters Insight Fragment slots left-to-right.
pub fn classify_shard_bar(frame: &RgbaFrame, roi: &RectNorm) -> [Option<FragColor>; 8] {
    let mut out = [None; 8];
    if frame.width < 8 || frame.height < 2 {
        return out;
    }
    let (x0, y0, cw, ch) = rect_to_px(frame, roi);
    let slot_w = cw as f32 / 8.0;
    for i in 0..8 {
        let sx0 = (x0 as f32 + i as f32 * slot_w + slot_w * 0.15) as u32;
        let sx1 = (x0 as f32 + (i + 1) as f32 * slot_w - slot_w * 0.15) as u32;
        let sy0 = y0 + ch / 5;
        let sy1 = y0 + (ch * 4) / 5;
        let (mut cr, mut cb, mut cy, mut total) = (0u32, 0u32, 0u32, 0u32);
        let step_x = ((sx1.saturating_sub(sx0)) / 12).max(1);
        let step_y = ((sy1.saturating_sub(sy0)) / 10).max(1);
        let mut y = sy0;
        while y < sy1 {
            let mut x = sx0;
            while x < sx1 {
                let [rr, gg, bb, _] = frame.pixel(x, y);
                let (h, s, v) = rgb_to_hsv(rr, gg, bb);
                total += 1;
                if (h < 18.0 || h > 335.0) && s > 0.38 && v > 0.35 {
                    cr += 1;
                } else if (190.0..=250.0).contains(&h) && s > 0.35 && v > 0.30 {
                    cb += 1;
                } else if (32.0..=68.0).contains(&h) && s > 0.38 && v > 0.40 {
                    cy += 1;
                }
                x += step_x;
            }
            y += step_y;
        }
        if total == 0 {
            continue;
        }
        let thresh = (total / 5).max(1);
        let max_c = cr.max(cb).max(cy);
        if max_c >= thresh {
            out[i] = if max_c == cr {
                Some(FragColor::R)
            } else if max_c == cb {
                Some(FragColor::B)
            } else {
                Some(FragColor::Y)
            };
        }
    }
    out
}

/// Sub-1ms horizontal pixel fill ratio along the Energy bar.
pub fn detect_energy_pct(frame: &RgbaFrame, roi: &RectNorm) -> Option<u8> {
    if frame.width < 10 || frame.height < 2 {
        return None;
    }
    let (x0, y0, cw, ch) = rect_to_px(frame, roi);
    let cy = y0 + ch / 2;
    let mut filled = 0u32;
    let mut any_sat = false;
    for dx in 0..cw {
        let mut col_filled = false;
        let sample_ys = [cy.saturating_sub(ch / 5), cy, (cy + ch / 5).min(frame.height - 1)];
        for sy in sample_ys {
            let [rr, gg, bb, _] = frame.pixel(x0 + dx, sy);
            let (h, s, v) = rgb_to_hsv(rr, gg, bb);
            // Active Umamusume energy bar ranges from bright green -> lime -> cyan -> yellow -> orange
            if s > 0.30 && v > 0.42 && (h < 210.0 || h > 340.0) {
                col_filled = true;
                any_sat = true;
                break;
            }
        }
        if col_filled {
            filled += 1;
        }
    }
    if !any_sat {
        return None;
    }
    Some(((filled as f32 / cw as f32) * 100.0).round().clamp(0.0, 100.0) as u8)
}

// ---------------- Text Normalization & Parsers ----------------

pub fn norm_text(s: &str) -> String {
    s.to_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == ' ' { c } else { ' ' })
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn fuzzy_score(query: &str, candidate: &str) -> f64 {
    let q = norm_text(query);
    let c = norm_text(candidate);
    if q.is_empty() || c.is_empty() {
        return 0.0;
    }
    if q == c {
        return 1.0;
    }
    if q.contains(&c) || c.contains(&q) {
        let min_len = q.len().min(c.len()) as f64;
        let max_len = q.len().max(c.len()) as f64;
        return 0.80 + 0.19 * (min_len / max_len);
    }
    let jw = jaro_winkler(&q, &c);
    // Token overlap boost for noisy OCR lines
    let qt: Vec<&str> = q.split(' ').filter(|t| t.len() >= 2).collect();
    let ct: Vec<&str> = c.split(' ').filter(|t| t.len() >= 2).collect();
    if !ct.is_empty() && !qt.is_empty() {
        let hits = ct.iter().filter(|tok| qt.iter().any(|qtok| jaro_winkler(qtok, tok) >= 0.84)).count();
        let tok_score = hits as f64 / ct.len() as f64;
        jw.max(tok_score * 0.94)
    } else {
        jw
    }
}

pub fn parse_fail_pct(text: &str) -> Option<u8> {
    let s = text.replace('O', "0").replace('o', "0").replace('l', "1").replace('I', "1");
    let bytes = s.as_bytes();
    for i in 0..bytes.len() {
        if bytes[i] == b'%' {
            let mut end = i;
            while end > 0 && bytes[end - 1] == b' ' {
                end -= 1;
            }
            let mut start = end;
            while start > 0 && bytes[start - 1].is_ascii_digit() {
                start -= 1;
            }
            if let Ok(v) = s[start..end].parse::<u8>() {
                if v <= 99 {
                    return Some(v);
                }
            }
        }
    }
    // Fallback: standalone 1-2 digit number after "fail"
    let low = s.to_lowercase();
    if let Some(pos) = low.find("fail") {
        let rest = &s[pos + 4..];
        let mut cur = String::new();
        for ch in rest.chars() {
            if ch.is_ascii_digit() {
                cur.push(ch);
            } else if !cur.is_empty() {
                break;
            }
        }
        if let Ok(v) = cur.parse::<u8>() {
            if v <= 99 {
                return Some(v);
            }
        }
    }
    None
}

pub fn parse_numbers(text: &str) -> Vec<u32> {
    let cleaned = text.replace(',', "").replace('O', "0").replace('o', "0");
    let mut out = Vec::new();
    let mut cur = String::new();
    for ch in cleaned.chars() {
        if ch.is_ascii_digit() {
            cur.push(ch);
        } else if !cur.is_empty() {
            if let Ok(v) = cur.parse::<u32>() {
                out.push(v);
            }
            cur.clear();
        }
    }
    if !cur.is_empty() {
        if let Ok(v) = cur.parse::<u32>() {
            out.push(v);
        }
    }
    out
}

pub fn parse_stats_row(text: &str) -> Option<[u32; 5]> {
    let nums: Vec<u32> = parse_numbers(text).into_iter().filter(|&n| (50..=1650).contains(&n)).collect();
    if nums.len() >= 5 {
        Some([nums[0], nums[1], nums[2], nums[3], nums[4]])
    } else {
        None
    }
}

pub fn parse_train_gain(text: &str) -> Option<(u32, u32)> {
    let nums = parse_numbers(text);
    if nums.is_empty() {
        return None;
    }
    let total_stat: u32 = nums.iter().copied().filter(|&n| n <= 180).take(3).sum();
    let sp = if nums.len() >= 2 { nums.last().copied().unwrap_or(0).min(120) } else { 0 };
    if total_stat > 0 { Some((total_stat, sp)) } else { None }
}

pub fn parse_mood(text: &str) -> Option<&'static str> {
    let t = text.to_lowercase();
    if t.contains("great") { Some("Great") }
    else if t.contains("good") { Some("Good") }
    else if t.contains("normal") { Some("Normal") }
    else if t.contains("awful") { Some("Awful") }
    else if t.contains("bad") { Some("Bad") }
    else { None }
}

pub fn parse_phase_date(text: &str) -> Option<&'static str> {
    let t = text.to_lowercase();
    if t.contains("finale") || t.contains("grandmaster") {
        return Some("fin_t0");
    }
    if t.contains("junior") || t.contains("jr") {
        if t.contains("dec") { return Some("jr_dec"); }
        if t.contains("pre") || t.contains("debut") || t.contains("jul") || t.contains("aug") { return Some("jr_pre"); }
        return Some("jr_fall");
    }
    if t.contains("classic") || t.contains("cl") {
        if t.contains("jul") || t.contains("aug") { return Some("cl_sum"); }
        if t.contains("dec") { return Some("cl_dec"); }
        if t.contains("sep") || t.contains("oct") || t.contains("nov") { return Some("cl_red"); }
        if t.contains("jan") || t.contains("feb") || t.contains("mar") { return Some("cl_early"); }
        return Some("cl_pre");
    }
    if t.contains("senior") || t.contains("sr") {
        if t.contains("jul") || t.contains("aug") { return Some("sr_sum"); }
        if t.contains("dec") { return Some("sr_dec"); }
        if t.contains("sep") || t.contains("oct") || t.contains("nov") { return Some("sr_red"); }
        return Some("sr_early");
    }
    None
}

pub fn parse_lv_to_lb_for_rarity(text: &str, rarity: Rarity) -> Option<u8> {
    let low = text.to_lowercase();
    if let Some(pos) = low.find("lv") {
        let rest = &low[pos + 2..];
        let digits: String = rest
            .chars()
            .skip_while(|c| !c.is_ascii_digit())
            .take_while(|c| c.is_ascii_digit())
            .collect();
        if let Ok(lv) = digits.parse::<u8>() {
            return Some(match rarity {
                Rarity::SSR => match lv {
                    48..=50 => 4,
                    43..=47 => 3,
                    38..=42 => 2,
                    33..=37 => 1,
                    _ => 0,
                },
                Rarity::SR => match lv {
                    43..=45 => 4,
                    38..=42 => 3,
                    33..=37 => 2,
                    28..=32 => 1,
                    _ => 0,
                },
            });
        }
    }
    None
}

pub fn parse_lv_to_lb(text: &str) -> Option<u8> {
    parse_lv_to_lb_for_rarity(text, Rarity::SSR)
}

pub fn match_event(text: &str) -> Option<(&'static EventDef, f64)> {
    let mut best: Option<(&'static EventDef, f64)> = None;
    for ev in EVENTS {
        let s = fuzzy_score(text, ev.name);
        if s >= 0.64 && best.map(|(_, bs)| s > bs).unwrap_or(true) {
            best = Some((ev, s));
        }
    }
    best
}

pub fn match_card(text: &str, catalog: &[CardInfo]) -> Option<(CardInfo, f64)> {
    let mut best: Option<(CardInfo, f64)> = None;
    for c in catalog {
        let mut s = fuzzy_score(text, &c.name);
        for a in &c.aliases {
            s = s.max(fuzzy_score(text, a));
        }
        if s >= 0.62 && best.as_ref().map(|(_, bs)| s > *bs).unwrap_or(true) {
            best = Some((c.clone(), s));
        }
    }
    best
}

pub fn match_uma(text: &str) -> Option<(&'static UmaDef, f64)> {
    let mut best: Option<(&'static UmaDef, f64)> = None;
    for u in UMAS {
        let s = fuzzy_score(text, u.name);
        if s >= 0.62 && best.map(|(_, bs)| s > bs).unwrap_or(true) {
            best = Some((u, s));
        }
    }
    best
}

pub fn match_skills(text: &str) -> Vec<&'static SkillDef> {
    let n = norm_text(text);
    if n.is_empty() {
        return Vec::new();
    }
    let mut hits = Vec::new();
    for sk in SKILLS {
        let sn = norm_text(sk.name);
        if sn.len() >= 4 && (n.contains(&sn) || fuzzy_score(&n, &sn) >= 0.80) {
            hits.push(sk);
        } else {
            // Check sliding word window for multi-line OCR text blocks
            let words: Vec<&str> = n.split(' ').collect();
            let sw = sn.split(' ').count();
            if words.len() >= sw && sw >= 2 {
                let mut found = false;
                for win in words.windows(sw) {
                    let cand = win.join(" ");
                    if jaro_winkler(&cand, &sn) >= 0.86 {
                        found = true;
                        break;
                    }
                }
                if found {
                    hits.push(sk);
                }
            }
        }
    }
    hits
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ParsedSparks {
    pub blue_stars: [u8; 5],
    pub pink_apt: Option<String>,
    pub pink_stars: u8,
    pub whites: Vec<String>,
    pub raw_text: String,
}

pub fn parse_sparks(text: &str) -> ParsedSparks {
    let mut ps = ParsedSparks { raw_text: text.to_string(), ..Default::default() };
    let low = text.to_lowercase();
    let star_near = |slice: &str| -> u8 {
        let star_cnt = slice.chars().filter(|&c| c == '★' || c == '*' || c == '☆').count() as u8;
        if star_cnt > 0 { return star_cnt.min(3); }
        let nums = parse_numbers(slice);
        nums.first().copied().unwrap_or(2).min(3) as u8
    };
    for (idx, kw) in ["speed", "stamina", "power", "guts", "wit"].iter().enumerate() {
        if let Some(pos) = low.find(kw) {
            let end = (pos + kw.len() + 10).min(low.len());
            ps.blue_stars[idx] = star_near(&text[pos..end]).max(1);
        }
    }
    for apt in ["Medium", "Long", "Mile", "Sprint", "Dirt", "Turf"] {
        let al = apt.to_lowercase();
        if let Some(pos) = low.find(&al) {
            let end = (pos + al.len() + 10).min(low.len());
            ps.pink_apt = Some(apt.to_string());
            ps.pink_stars = star_near(&text[pos..end]).max(1);
            break;
        }
    }
    for sk in match_skills(text) {
        ps.whites.push(sk.name.to_string());
    }
    ps
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ScanMode {
    TrainingOrEvent,
    Card,
    Uma,
    Sparks,
    Skills,
}

#[derive(Debug, Clone, Default)]
pub struct ScanSummary {
    pub mode: Option<ScanMode>,
    pub latency_ms: f32,
    pub shards: [Option<FragColor>; 8],
    pub energy_pct: Option<u8>,
    pub phase_id: Option<String>,
    pub mood: Option<String>,
    pub stats: Option<[u32; 5]>,
    pub fail_pct: Option<u8>,
    pub gain_est: Option<(u32, u32)>,
    pub event_id: Option<String>,
    pub event_conf: f64,
    pub card_match: Option<(CardInfo, f64, Option<u8>)>,
    pub uma_id: Option<String>,
    pub uma_conf: f64,
    pub skills_found: Vec<String>,
    pub sparks_found: Option<ParsedSparks>,
    pub raw_debug: Vec<(String, String)>,
    pub status_msg: String,
}
