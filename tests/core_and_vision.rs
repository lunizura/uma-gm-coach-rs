use uma_gm_coach::core::{
    analyze_tree, auto_build_deck, calc_parent_odds, deck_telemetry, discounted_sp, eff_stat,
    evaluate_turn, grade_run_checkpoint, race_reward, white_spark_loop_odds,
    white_spark_proc_2_aprils, RiskTag, TreeStatus,
};
use uma_gm_coach::data::{FragColor, FragType, Shard, CARDS};
use uma_gm_coach::state::{AppProfile, RectNorm};
use uma_gm_coach::vision::{
    classify_shard_bar, detect_energy_pct, match_card, match_event, match_skills, match_uma,
    parse_fail_pct, parse_lv_to_lb, parse_sparks, parse_stats_row, RgbaFrame,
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
