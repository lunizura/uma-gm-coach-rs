use uma_gm_coach::core::{
    analyze_tree, appearance_probs, auto_build_deck, calc_parent_odds, conserve_power_accel_bonus,
    course_preset_for_target, deck_telemetry, discounted_sp, eff_stat, effective_fb_mult,
    evaluate_card_gm, evaluate_race_physics, evaluate_turn, find_card, grade_run_checkpoint,
    race_reward, rushed_chance_pct, simulate_deck_gm, simulate_training_gain,
    stamina_limit_break_bonus, white_spark_loop_odds, white_spark_proc_2_aprils,
    wit_skill_proc_pct, DistProf, PresentCard, RaceSimInput, RiskTag, TrainingSimInput,
    TreeStatus,
};
use uma_gm_coach::data::{
    card_lb_stats, FragColor, FragType, Rarity, Shard, Style, CARD_DATAMINE, CARDS,
};
use uma_gm_coach::state::{ActiveWisdom, AppProfile, RectNorm, RunState};
use uma_gm_coach::vision::{
    classify_shard_bar, detect_energy_pct, match_card, match_event, match_skills, match_uma,
    parse_fail_pct, parse_lv_to_lb, parse_lv_to_lb_for_rarity, parse_sparks, parse_stats_row,
    RgbaFrame,
};

fn shard(c: FragColor) -> Shard {
    Shard { color: c, frag_type: FragType::Stat }
}

#[test]
fn test_eff_stat_and_swbc_formula() {
    assert_eq!(eff_stat(1199), 1199);
    assert_eq!(eff_stat(1200), 1200);
    assert_eq!(eff_stat(1500), 1350);
    assert_eq!(race_reward(70, 25, true), 117);
    assert_eq!(race_reward(70, 40, true), 132);
}

#[test]
fn test_insight_tree_rules() {
    // Case A: #1 = #5 = Red -> 100% locked even with 6 Yellows
    let a = [FragColor::R, FragColor::Y, FragColor::Y, FragColor::Y, FragColor::R, FragColor::Y, FragColor::Y, FragColor::Y]
        .map(shard);
    let ta = analyze_tree(&a);
    assert_eq!(ta.status, TreeStatus::Locked);
    assert_eq!(ta.winner, Some(FragColor::R));

    // Case B: #1=Red, #5=Blue, 5 Yellows disqualified -> Blue 2 vs Red 1
    let b = [FragColor::R, FragColor::Y, FragColor::Y, FragColor::Y, FragColor::B, FragColor::Y, FragColor::Y, FragColor::B]
        .map(shard);
    let tb = analyze_tree(&b);
    assert_eq!(tb.status, TreeStatus::Decided);
    assert_eq!(tb.winner, Some(FragColor::B));
    assert_eq!(tb.disq, Some(FragColor::Y));
    assert_eq!(tb.passive_stat, 8 + 3 + 2 + 3 + 3 + 3 + 3); // 8 base + 4 crystals (diff,same,diff,diff) + 2 merged (diff,diff)

    // 7/8 cap tie detection
    let tie = [FragColor::R, FragColor::Y, FragColor::Y, FragColor::Y, FragColor::B, FragColor::Y, FragColor::Y, FragColor::R]
        .map(shard);
    let tt = analyze_tree(&tie);
    assert_eq!(tt.status, TreeStatus::Decided);
    assert_eq!(tt.winner, Some(FragColor::R));
}

#[test]
fn test_deck_auto_build_and_hint_pruning() {
    let mut prof = AppProfile::default();
    prof.load_whale_preset();
    let (deck, _borrow) = auto_build_deck(&prof);
    assert_eq!(deck[0], "ramonu", "Expected Ramonu (HL4) in Slot #1, got {:?}", deck);
    assert_eq!(deck[4], "prog", "Expected Progenitors in Slot #5, got {:?}", deck);
    let tel = deck_telemetry(&prof);
    assert!(tel.total_rb >= 30);

    // Low-LB SSR should lose to MLB SR
    let mut f2p = AppProfile::default();
    f2p.owned.clear();
    f2p.owned.insert("prog".into(), 1);
    f2p.owned.insert("kitasan".into(), 0);
    f2p.owned.insert("shinko_sr".into(), 4);
    f2p.owned.insert("sweep_sr".into(), 4);
    f2p.owned.insert("daiwa_wit_sr".into(), 4);
    f2p.owned.insert("haru".into(), 4);
    let (d2, b2) = auto_build_deck(&f2p);
    assert!(d2.contains(&"shinko_sr".to_string()));
    assert_eq!(b2, "ramonu");
}

#[test]
fn test_parent_odds_and_looping() {
    let mut prof = AppProfile::default();
    prof.parents.affinity = 100;
    prof.parents.pink_slots = [3, 3, 2, 2, 0, 0];
    let odds = calc_parent_odds(&prof);
    let expected = (1.0 - (0.9_f64.powi(4) * 0.94_f64.powi(4))) * 100.0;
    assert!((odds.pink_s_pct - expected).abs() < 0.05, "got {}", odds.pink_s_pct);

    let (w, d, g) = white_spark_loop_odds(6);
    assert!((w - 35.43).abs() < 0.05);
    assert!((d - 44.29).abs() < 0.05);
    assert!((g - 70.86).abs() < 0.05);

    let proc2 = white_spark_proc_2_aprils(6, 2, 100);
    assert!((proc2 - 78.4).abs() < 0.2);
}

#[test]
fn test_turn_ev_cleanse_and_sp_discount() {
    let mut prof = AppProfile::default();
    prof.run.neg_status = true;
    prof.run.godolphin_cleanse = true;
    prof.run.outings_unlocked = true;
    prof.run.outing_on = true;
    prof.run.outing_kind = "godolphin".into();
    prof.run.infirmary_on = true;
    prof.run.facilities[2].fail_pct = 28;
    let ev = evaluate_turn(&prof);
    assert_eq!(ev.rows[0].id, "outing", "Godolphin cleanse should beat Infirmary!");
    assert!(ev.alerts.iter().any(|a| a.contains("Godolphin")));

    let pow = ev.rows.iter().find(|r| r.id == "pow").unwrap();
    assert_eq!(pow.tag, RiskTag::NegativeTrap);
    assert!(pow.break_even_fail.is_some());

    assert_eq!(discounted_sp(200, 3, true), 120); // 200 * (1 - 0.30 - 0.10)
    let g = grade_run_checkpoint(&prof);
    assert!(!g.checks.is_empty());
}

#[test]
fn test_synthetic_shard_bar_and_energy_bar() {
    // 800x100 frame
    let (w, h) = (800u32, 100u32);
    let mut data = vec![20u8; (w * h * 4) as usize];
    for px in data.chunks_exact_mut(4) { px[3] = 255; }

    let colors = [
        (230u8, 45u8, 40u8),   // R
        (240, 200, 35),        // Y
        (240, 200, 35),        // Y
        (240, 200, 35),        // Y
        (35, 110, 235),        // B
        (240, 200, 35),        // Y
        (240, 200, 35),        // Y
        (35, 110, 235),        // B
    ];
    for (slot, &(rr, gg, bb)) in colors.iter().enumerate() {
        let sx0 = slot as u32 * 100 + 10;
        let sx1 = slot as u32 * 100 + 90;
        for y in 15..85 {
            for x in sx0..sx1 {
                let i = ((y * w + x) * 4) as usize;
                data[i] = rr; data[i + 1] = gg; data[i + 2] = bb; data[i + 3] = 255;
            }
        }
    }
    let frame = RgbaFrame { width: w, height: h, data };
    let roi = RectNorm { x: 0.0, y: 0.0, w: 1.0, h: 1.0 };
    let res = classify_shard_bar(&frame, &roi);
    assert_eq!(res, [
        Some(FragColor::R), Some(FragColor::Y), Some(FragColor::Y), Some(FragColor::Y),
        Some(FragColor::B), Some(FragColor::Y), Some(FragColor::Y), Some(FragColor::B),
    ]);

    // Synthetic 68% filled energy bar
    let (ew, eh) = (200u32, 20u32);
    let mut ed = vec![35u8; (ew * eh * 4) as usize];
    for y in 4..16 {
        for x in 0..136 { // 68%
            let i = ((y * ew + x) * 4) as usize;
            ed[i] = 70; ed[i + 1] = 220; ed[i + 2] = 95; ed[i + 3] = 255;
        }
    }
    let ef = RgbaFrame { width: ew, height: eh, data: ed };
    let ep = detect_energy_pct(&ef, &roi).unwrap();
    assert!((ep as i32 - 68).abs() <= 2, "got {ep}%");
}

#[test]
fn test_ocr_parsers_and_fuzzy_matchers() {
    assert_eq!(parse_fail_pct("Failure 28%"), Some(28));
    assert_eq!(parse_fail_pct("Fail 1O%"), Some(10));
    assert_eq!(parse_stats_row("1250 740 1180 610 1090"), Some([1250, 740, 1180, 610, 1090]));
    assert_eq!(parse_lv_to_lb("Lv 50 / 50"), Some(4));
    assert_eq!(parse_lv_to_lb("Lv 35"), Some(1));

    let (ev, _) = match_event("A Change of Pace w1th the Goddesses").unwrap();
    assert_eq!(ev.id, "prog_cop");

    let catalog: Vec<_> = CARDS.iter().map(uma_gm_coach::data::CardInfo::from).collect();
    let (card, _) = match_card("Mejiro Ramonu SSR Radiant Lv 50", &catalog).unwrap();
    assert_eq!(card.id, "ramonu");

    let (uma, _) = match_uma("Narita Taishin").unwrap();
    assert_eq!(uma.id, "taishin");

    let sks = match_skills("Divine Speed 200  Firm Course Menace 130");
    assert!(sks.iter().any(|s| s.id == "sk_ds"));
    assert!(sks.iter().any(|s| s.id == "sk_fcm"));

    let sp = parse_sparks("Speed *** Stamina ** Medium *** Groundwork Uma Stan");
    assert_eq!(sp.blue_stars[0], 3);
    assert_eq!(sp.blue_stars[1], 2);
    assert_eq!(sp.pink_apt.as_deref(), Some("Medium"));
    assert_eq!(sp.pink_stars, 3);
    assert!(sp.whites.iter().any(|w| w == "Groundwork"));
}

#[test]
fn test_exact_training_gain_and_caps() {
    let prof = AppProfile::default();
    let fm = find_card(&prof, "finemo").unwrap();
    let (fm_s, _, fm_u) = card_lb_stats(&fm, 4);
    assert!((effective_fb_mult(&fm_s, fm_u) - 1.375).abs() < 1e-6);

    let kita = find_card(&prof, "kitasan").unwrap();
    let (k_s, _, k_u) = card_lb_stats(&kita, 4);
    let (p_spec, p_off, p_abs) = appearance_probs(kita.card_type, &k_s, false);
    assert!((p_spec - 216.0 / 666.0).abs() < 1e-6);
    assert!((p_off - 100.0 / 666.0).abs() < 1e-6);
    assert!((p_abs - 50.0 / 666.0).abs() < 1e-6);

    let ramonu = find_card(&prof, "ramonu").unwrap();
    let (r_s, _, r_u) = card_lb_stats(&ramonu, 4);
    assert_eq!(r_s.stat_bonus, [0, 0, 0, 0, 2, 1]); // Fixed Euophrys type-116 +3 SP bug
    assert_eq!(r_s.te, 0);

    let maru = find_card(&prof, "maruzensky_spd").unwrap();
    let (m_s, _, m_u) = card_lb_stats(&maru, 4);
    assert_eq!(m_s.te, 0);

    // Check Awful negative mood penalty vs Great mood
    let sim_mood = |mood: &str| {
        simulate_training_gain(&TrainingSimInput {
            facility_idx: 0,
            facility_lvl: 5,
            is_summer: false,
            active_wisdom: ActiveWisdom::None,
            mood: mood.into(),
            growth: [0; 5],
            current_stats: [500; 5],
            pre_energy: 80,
            lvl_red: 0,
            lvl_blue: 0,
            lvl_yellow: 0,
            passive_bonus: [0; 6],
            ramonu_spd_skills: 5,
            practice_perfect: false,
            practice_poor: false,
            present: vec![PresentCard {
                card_type: kita.card_type,
                stats: k_s,
                unique: k_u,
                is_bonded: false,
                pure_passion: false,
            }],
        })
    };
    assert!(sim_mood("Awful").mood_mult < 0.75);
    assert!(sim_mood("Great").total_gains[0] > sim_mood("Awful").total_gains[0]);

    // Check Ramonu dynamic TE (+20% at 5 speed skills) and Maruzensky (+25% at Lv5)
    let ram_res = simulate_training_gain(&TrainingSimInput {
        facility_idx: 4,
        facility_lvl: 5,
        is_summer: false,
        active_wisdom: ActiveWisdom::None,
        mood: "Great".into(),
        growth: [0; 5],
        current_stats: [500; 5],
        pre_energy: 80,
        lvl_red: 0,
        lvl_blue: 0,
        lvl_yellow: 0,
        passive_bonus: [0; 6],
        ramonu_spd_skills: 5,
        practice_perfect: false,
        practice_poor: false,
        present: vec![PresentCard {
            card_type: ramonu.card_type,
            stats: r_s,
            unique: r_u,
            is_bonded: true,
            pure_passion: false,
        }],
    });
    assert!((ram_res.te_pct - 20.0).abs() < 1e-6);
    assert_eq!(ram_res.energy_delta, 10); // +5 base +5 Wit Friendship Recovery

    let maru_res = simulate_training_gain(&TrainingSimInput {
        facility_idx: 0,
        facility_lvl: 5,
        is_summer: false,
        active_wisdom: ActiveWisdom::None,
        mood: "Great".into(),
        growth: [0; 5],
        current_stats: [500; 5],
        pre_energy: 80,
        lvl_red: 0,
        lvl_blue: 0,
        lvl_yellow: 0,
        passive_bonus: [0; 6],
        ramonu_spd_skills: 0,
        practice_perfect: false,
        practice_poor: false,
        present: vec![PresentCard {
            card_type: maru.card_type,
            stats: m_s,
            unique: m_u,
            is_bonded: true,
            pure_passion: false,
        }],
    });
    assert!((maru_res.te_pct - 25.0).abs() < 1e-6);

    // Massive triple-rainbow Speed Lv6 (Red Wisdom) hits 100 pure cap, adds GM Red bonus separately,
    // and halves separately past 1200!
    let tachyon = find_card(&prof, "tachyon_spd").unwrap();
    let (t_s, _, t_u) = card_lb_stats(&tachyon, 4);
    let cap_res = simulate_training_gain(&TrainingSimInput {
        facility_idx: 0,
        facility_lvl: 5,
        is_summer: false,
        active_wisdom: ActiveWisdom::Yellow, // force all rainbow
        mood: "Great".into(),
        growth: [20, 0, 10, 0, 0],
        current_stats: [1250, 500, 500, 500, 500],
        pre_energy: 80,
        lvl_red: 5,
        lvl_blue: 5,
        lvl_yellow: 5,
        passive_bonus: [10, 0, 10, 0, 0, 5],
        ramonu_spd_skills: 5,
        practice_perfect: false,
        practice_poor: false,
        present: vec![
            PresentCard { card_type: kita.card_type, stats: k_s, unique: k_u, is_bonded: true, pure_passion: false },
            PresentCard { card_type: maru.card_type, stats: m_s, unique: m_u, is_bonded: true, pure_passion: false },
            PresentCard { card_type: tachyon.card_type, stats: t_s, unique: t_u, is_bonded: true, pure_passion: false },
            PresentCard { card_type: fm.card_type, stats: fm_s, unique: fm_u, is_bonded: false, pure_passion: false },
        ],
    });
    assert!(cap_res.hit_100_cap[0], "Expected pure Speed gain > 100");
    assert_eq!(cap_res.rainbow_count, 4, "Yellow Wisdom must force all 4 cards to rainbow");
    assert_eq!(cap_res.pure_gains[0], 50, "100 pure cap halved above 1200 -> 50");
    assert!(cap_res.red_bonus_gains[0] > 0, "GM Red Bonus should be added on top of 100 cap");
    assert_eq!(cap_res.total_gains[0], cap_res.pure_gains[0] + cap_res.red_bonus_gains[0]);

    // Blue Wisdom double-dip check
    let blue_res = simulate_training_gain(&TrainingSimInput {
        facility_idx: 0,
        facility_lvl: 4,
        is_summer: false,
        active_wisdom: ActiveWisdom::Blue,
        mood: "Great".into(),
        growth: [0; 5],
        current_stats: [500; 5],
        pre_energy: 80,
        lvl_red: 2,
        lvl_blue: 2,
        lvl_yellow: 2,
        passive_bonus: [8, 0, 8, 0, 0, 4],
        ramonu_spd_skills: 5,
        practice_perfect: false,
        practice_poor: false,
        present: vec![
            PresentCard { card_type: kita.card_type, stats: k_s, unique: k_u, is_bonded: true, pure_passion: false },
            PresentCard { card_type: fm.card_type, stats: fm_s, unique: fm_u, is_bonded: false, pure_passion: false },
        ],
    });
    assert_eq!(blue_res.blue_extra_sp, 40);
    assert_eq!(blue_res.blue_extra_stat_est, 2 * (6 + 8));

    // Bonded off-specialty TE check (Marvelous Sunday Speed on Wit keeps +15% bonded TE)
    let marv = find_card(&prof, "marvelous_spd").unwrap();
    let (mv_s, _, mv_u) = card_lb_stats(&marv, 4);
    let marv_off = simulate_training_gain(&TrainingSimInput {
        facility_idx: 4,
        facility_lvl: 3,
        is_summer: false,
        active_wisdom: ActiveWisdom::None,
        mood: "Great".into(),
        growth: [0; 5],
        current_stats: [500; 5],
        pre_energy: 80,
        lvl_red: 0,
        lvl_blue: 0,
        lvl_yellow: 0,
        passive_bonus: [0; 6],
        ramonu_spd_skills: 0,
        practice_perfect: false,
        practice_poor: false,
        present: vec![PresentCard {
            card_type: marv.card_type,
            stats: mv_s,
            unique: mv_u,
            is_bonded: true,
            pure_passion: false,
        }],
    });
    assert!(marv_off.te_pct >= 15.0, "Expected bonded off-specialty TE >= 15%, got {}", marv_off.te_pct);
}

#[test]
fn test_per_lb_card_efficiency_and_cliffs() {
    let prof = AppProfile::default();
    let prog = find_card(&prof, "prog").unwrap();
    let (prog_s, _, _) = card_lb_stats(&prog, 4);
    assert_eq!(prog_s.race_bonus, 0);

    let haru = find_card(&prof, "haru").unwrap();
    let (h0, _, _) = card_lb_stats(&haru, 0);
    let (h1, _, _) = card_lb_stats(&haru, 1);
    let (h2, _, _) = card_lb_stats(&haru, 2);
    let (h4, _, _) = card_lb_stats(&haru, 4);
    assert_eq!(h0.stat_bonus[5], 0);
    assert_eq!(h0.unique_fb, 0);
    assert_eq!(h0.race_bonus, 1);
    assert_eq!(h0.init_bond, 0);
    assert_eq!(h1.stat_bonus[5], 1);
    assert_eq!(h1.unique_fb, 0);
    assert_eq!(h2.unique_fb, 10);
    assert_eq!(h2.race_bonus, 8);
    assert_eq!(h4.stat_bonus[5], 1);
    assert_eq!(h4.init_bond, 0);
    assert_eq!(h4.race_bonus, 10);

    let creek = find_card(&prof, "creek").unwrap();
    assert_eq!(card_lb_stats(&creek, 0).0.init_bond, 0);
    assert_eq!(card_lb_stats(&creek, 2).0.init_bond, 0);
    assert_eq!(card_lb_stats(&creek, 4).0.init_bond, 30);

    // Per-LB EV comparison: 0LB Kitasan < MLB Shinko & MLB Sweep; MLB Kitasan > both
    let k_card = find_card(&prof, "kitasan").unwrap();
    let sh_card = find_card(&prof, "shinko_sr").unwrap();
    let sw_card = find_card(&prof, "sweep_sr").unwrap();
    let r_card = find_card(&prof, "ramonu").unwrap();

    let k_ev = evaluate_card_gm(&prof, &k_card, 0, &[]);
    let sh_ev = evaluate_card_gm(&prof, &sh_card, 4, &[]);
    let sw_ev = evaluate_card_gm(&prof, &sw_card, 4, &[]);
    let r_ev = evaluate_card_gm(&prof, &r_card, 4, &[]);

    assert!(
        k_ev.lb_scores[0] < sh_ev.total_score && k_ev.lb_scores[0] < sw_ev.total_score,
        "Expected 0LB Kitasan ({:.1}) < MLB Shinko ({:.1}) & MLB Sweep ({:.1})",
        k_ev.lb_scores[0], sh_ev.total_score, sw_ev.total_score
    );
    assert!(
        k_ev.lb_scores[4] > sh_ev.total_score && k_ev.lb_scores[4] > sw_ev.total_score,
        "Expected MLB Kitasan ({:.1}) > MLB Shinko ({:.1}) & MLB Sweep ({:.1})",
        k_ev.lb_scores[4], sh_ev.total_score, sw_ev.total_score
    );
    assert!(k_ev.lb_scores[4] > k_ev.lb_scores[2] + 50.0, "Expected strong Kitasan LB3/MLB cliff");
    assert!(r_ev.lb_scores[4] > r_ev.lb_scores[0] + 40.0, "Expected strong Ramonu 0LB->MLB cliff");
}

#[test]
fn test_deck_projection_and_auto_build_ev() {
    let mut prof = AppProfile::default();
    prof.load_whale_preset();
    let proj = simulate_deck_gm(&prof);
    assert!(proj.projected_raw[0] >= 1100, "Expected strong Speed projection, got {}", proj.projected_raw[0]);
    assert!(proj.projected_raw[5] >= 1500, "Expected high GM SP projection, got {}", proj.projected_raw[5]);
    assert!(proj.rainbow_1plus_pct[0] > 15.0 && proj.rainbow_1plus_pct[4] > 15.0);
    assert!(proj.total_deck_score > 1000.0);

    // 0LB Kitasan should be passed over for MLB Shinko & MLB Sweep in auto_build_deck
    let mut f2p = AppProfile::default();
    f2p.owned.clear();
    f2p.owned.insert("prog".into(), 1);
    f2p.owned.insert("kitasan".into(), 0);
    f2p.owned.insert("shinko_sr".into(), 4);
    f2p.owned.insert("sweep_sr".into(), 4);
    f2p.owned.insert("daiwa_wit_sr".into(), 4);
    f2p.owned.insert("haru".into(), 4);
    let (deck, _) = auto_build_deck(&f2p);
    assert!(deck.contains(&"shinko_sr".to_string()));
    assert!(deck.contains(&"sweep_sr".to_string()));
}

#[test]
fn test_sr_vs_ssr_lv_to_lb_and_profile_compat() {
    assert_eq!(parse_lv_to_lb_for_rarity("Lv 45 / 45", Rarity::SR), Some(4));
    assert_eq!(parse_lv_to_lb_for_rarity("Lv 45 / 50", Rarity::SSR), Some(3));
    assert_eq!(parse_lv_to_lb_for_rarity("Lv 35 / 45", Rarity::SR), Some(2));
    assert_eq!(parse_lv_to_lb_for_rarity("Lv 35 / 50", Rarity::SSR), Some(1));

    // Deserialize a v0.1.0 RunState JSON missing active_wisdom, facility_lvls, practice_perfect, practice_poor
    let mut v = serde_json::to_value(RunState::default()).unwrap();
    let obj = v.as_object_mut().unwrap();
    obj.remove("active_wisdom");
    obj.remove("facility_lvls");
    obj.remove("practice_perfect");
    obj.remove("practice_poor");
    let loaded: RunState = serde_json::from_value(v).expect("v0.1.0 RunState JSON should deserialize cleanly");
    assert_eq!(loaded.active_wisdom, ActiveWisdom::None);
    assert_eq!(loaded.facility_lvls, [1, 1, 1, 1, 1]);
    assert!(!loaded.practice_perfect);
    assert!(!loaded.practice_poor);
}

#[test]
fn test_debuffer_mode_cards_deck_and_turn_ev() {
    assert_eq!(CARD_DATAMINE.len(), 48, "Expected 48 datamined cards in v0.3.0");

    let mut prof = AppProfile::default();
    let gc = find_card(&prof, "gold_city_spd").expect("gold_city_spd must exist");
    assert_eq!(gc.rarity, Rarity::SSR);

    // 2LB welfare unique cliffs: rice_stam_ssr (unique_fb) & nature_wit_sr (te / init Wit)
    let rice = find_card(&prof, "rice_stam_ssr").expect("rice_stam_ssr must exist");
    let (r1, _, _) = card_lb_stats(&rice, 1);
    let (r2, _, _) = card_lb_stats(&rice, 2);
    assert_eq!(r1.unique_fb, 0);
    assert_eq!(r2.unique_fb, 10);

    let nat_sr = find_card(&prof, "nature_wit_sr").expect("nature_wit_sr must exist");
    let (n1, _, _) = card_lb_stats(&nat_sr, 1);
    let (n2, _, _) = card_lb_stats(&nat_sr, 2);
    assert_eq!(n1.te, 6);
    assert_eq!(n2.te, 12); // +1 natural LB step + 5 from 2LB unique
    assert_eq!(n2.init_stats[4], n1.init_stats[4] + 20);

    // Preset loads debuff_med and borrows gold_city_spd; switching to debuff_long excludes it
    prof.load_debuffer_preset();
    assert_eq!(prof.target_id, "debuff_med");
    assert_eq!(prof.deck[5], "gold_city_spd");

    let mut long_prof = prof.clone();
    long_prof.target_id = "debuff_long".into();
    let (long_deck, long_borrow) = auto_build_deck(&long_prof);
    assert_ne!(long_borrow, "gold_city_spd");
    assert!(!long_deck.iter().any(|id| id == "gold_city_spd"));

    // Same-character conflict prevention: rudolf SSR/SR and nice_nature Power SSR/Wit SR
    let mut conflict_prof = prof.clone();
    conflict_prof.owned.insert("rudolf_stam_ssr".into(), 4);
    conflict_prof.owned.insert("rudolf_stam_sr".into(), 4);
    conflict_prof.owned.insert("nature_pow".into(), 4);
    conflict_prof.owned.insert("nature_wit_sr".into(), 4);
    let (c_deck, _) = auto_build_deck(&conflict_prof);
    assert!(
        !(c_deck.iter().any(|id| id == "rudolf_stam_ssr")
            && c_deck.iter().any(|id| id == "rudolf_stam_sr")),
        "Deck must not pair two Rudolf cards: {c_deck:?}"
    );
    assert!(
        !(c_deck.iter().any(|id| id == "nature_pow")
            && c_deck.iter().any(|id| id == "nature_wit_sr")),
        "Deck must not pair two Nice Nature cards: {c_deck:?}"
    );

    // Trainee conflict prevention: Rudolf trainee must exclude both Rudolf support cards
    let mut rudolf_trainee = prof.clone();
    rudolf_trainee.trainee_id = "rudolf".into();
    rudolf_trainee.owned.insert("rudolf_stam_ssr".into(), 4);
    rudolf_trainee.owned.insert("rudolf_stam_sr".into(), 4);
    let (r_deck, _) = auto_build_deck(&rudolf_trainee);
    assert!(
        !r_deck.iter().any(|id| id == "rudolf_stam_ssr" || id == "rudolf_stam_sr"),
        "Rudolf trainee deck must exclude Rudolf cards: {r_deck:?}"
    );

    // Parent audit warns if missing Summer Gold Ship (564 Escapades)
    let ok_odds = calc_parent_odds(&prof);
    assert!(ok_odds.audits.iter().any(|a| a.contains("564 Escapades") && a.starts_with("OK:")));
    let mut missing_564 = prof.clone();
    missing_564.parents.p1_unique = "angling".into();
    missing_564.parents.p2_unique = "banquet".into();
    let warn_odds = calc_parent_odds(&missing_564);
    assert!(warn_odds.audits.iter().any(|a| a.contains("564 Escapades") && a.starts_with("WARN:")));

    // evaluate_turn prefers Blue Wisdom shards & boosts hints in debuffer mode
    let mut t_prof = prof.clone();
    t_prof.run.frags.clear();
    t_prof.run.phase_id = "cl_1".into();
    t_prof.run.lvl_red = 0;
    t_prof.run.lvl_blue = 3;
    t_prof.run.lvl_yellow = 0;
    for i in 0..5 {
        t_prof.run.facilities[i].on = i < 2;
        t_prof.run.facilities[i].gain = 20;
        t_prof.run.facilities[i].sp = 10;
        t_prof.run.facilities[i].cards = 1;
        t_prof.run.facilities[i].fail_pct = 0;
        t_prof.run.facilities[i].cnt = 1;
        t_prof.run.facilities[i].rainbow = false;
        t_prof.run.facilities[i].prog = false;
        t_prof.run.facilities[i].hint = false;
    }
    t_prof.run.facilities[0].color = FragColor::B;
    t_prof.run.facilities[0].hint = true;
    t_prof.run.facilities[1].color = FragColor::R;
    let eval = evaluate_turn(&t_prof);
    let spd_row = eval.rows.iter().find(|r| r.id == "spd").unwrap();
    let stam_row = eval.rows.iter().find(|r| r.id == "stam").unwrap();
    assert!(
        spd_row.net_ev > stam_row.net_ev + 35.0,
        "Expected Blue+Hint ({:.1}) far above Red no-hint ({:.1}) in debuffer mode",
        spd_row.net_ev,
        stam_row.net_ev
    );
    assert!(spd_row.tree_note.contains("B"));

    // Finale check alert fires in debuffer mode
    let mut f_prof = t_prof.clone();
    f_prof.run.phase_id = "fin_t0".into();
    let fin_eval = evaluate_turn(&f_prof);
    assert!(fin_eval.alerts.iter().any(|a| a.contains("DO NOT evolve Dominator")));
}

#[test]
fn test_exact_race_physics_and_stamina_survival() {
    assert!((wit_skill_proc_pct(1200.0) - 92.5).abs() < 1e-6);
    assert!((wit_skill_proc_pct(900.0) - 90.0).abs() < 1e-6);
    assert!((rushed_chance_pct(1200.0, false) - 9.74).abs() < 0.05);
    assert!(
        (rushed_chance_pct(1200.0, true) - (rushed_chance_pct(1200.0, false) - 3.0)).abs() < 1e-6
    );

    assert!(stamina_limit_break_bonus(1400, 3200) > 0.0);
    assert_eq!(stamina_limit_break_bonus(1400, 2000), 0.0);
    assert_eq!(stamina_limit_break_bonus(1200, 3200), 0.0);
    assert!(conserve_power_accel_bonus(1400, Style::Front, 2000) > 0.0);
    assert_eq!(conserve_power_accel_bonus(1200, Style::Front, 2000), 0.0);

    let (d23, dirt23, g23, dh23) = course_preset_for_target("cm23");
    let (d24, dirt24, g24, dh24) = course_preset_for_target("cm24");
    let cm23_rep = evaluate_race_physics(&RaceSimInput {
        dist_m: d23,
        is_dirt: dirt23,
        ground: g23,
        style: Style::Front,
        dist_prof: DistProf::S,
        mood: "Great".into(),
        raw_stats: [1500, 850, 1200, 800, 1200],
        gold_recs: 0,
        white_recs: 0,
        has_divine_speed: true,
        has_restraint: false,
        downhill_m: dh23,
        enemy_murmurs: 0,
        enemy_eyes: 0,
        enemy_white_hp_debuffs: 0,
        enemy_dominators: 1,
        enemy_keen_eyes: 1,
        enemy_hesitants: 0,
    });
    let cm24_rep = evaluate_race_physics(&RaceSimInput {
        dist_m: d24,
        is_dirt: dirt24,
        ground: g24,
        style: Style::Front,
        dist_prof: DistProf::S,
        mood: "Great".into(),
        raw_stats: [1500, 850, 1200, 800, 1200],
        gold_recs: 0,
        white_recs: 0,
        has_divine_speed: true,
        has_restraint: false,
        downhill_m: dh24,
        enemy_murmurs: 1,
        enemy_eyes: 1,
        enemy_white_hp_debuffs: 0,
        enemy_dominators: 0,
        enemy_keen_eyes: 0,
        enemy_hesitants: 0,
    });
    assert!(cm23_rep.survives_clean, "850 Stam + Divine Speed should survive CM23 clean");
    assert!(!cm24_rep.survives_clean, "850 Stam 0G should die on Kyoto 3200m");
    assert!(cm24_rep.req_stam_debuffed > cm23_rep.req_stam_debuffed + 400);
    // 1 Dominator (0.25) + 1 Keen Eye (0.20) on 2000m (dur = 6.0s): (0.45 * 6.0) / 2.5 = 1.08 lengths
    assert!(
        (cm23_rep.speed_debuff_lengths_lost - 1.08).abs() < 1e-6,
        "Expected 1.08 lengths lost, got {}",
        cm23_rep.speed_debuff_lengths_lost
    );
}


