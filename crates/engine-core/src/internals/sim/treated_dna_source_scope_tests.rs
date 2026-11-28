use crate::*;

fn stack(iid: Iid, card: &str) -> Instance {
    Instance::new(iid, vec![card.to_string()])
}

fn game_with_pair(a: &str, b: &str, target: &str) -> Game {
    let mut game = Game::new();
    game.turn = 0;
    game.phase = Phase::Main;
    game.memory = 10;
    game.players[0].battle = vec![stack(1, a), stack(2, b)];
    game.players[0].hand = vec![target.to_string().into()];
    game.players[0].trash = vec![target.to_string().into()];
    game
}

#[test]
fn ex3_level_treatment_requires_own_turn_and_hand_destination() {
    let reg = Registry::new(vec![
        &crate::cards::card_ex3_020::CARD,
        &crate::cards::card_ex3_041::CARD,
        &crate::cards::card_ex3_074::CARD,
    ]);
    let mut game = game_with_pair("EX3-020", "EX3-041", "EX3-074");
    {
        let sim = super::Sim::new(&mut game, &reg, &[]);
        assert_eq!(sim.reader().dna_cost_core(0, 0, [1, 2]), Some(0));
        assert_eq!(
            sim.reader().dna_cost_from_trash(0, 0, [1, 2]),
            None,
            "EX3 only grants its level treatment to Examon in hand"
        );
    }
    game.turn = 1;
    let sim = super::Sim::new(&mut game, &reg, &[]);
    assert_eq!(
        sim.reader().dna_cost_core(0, 0, [1, 2]),
        None,
        "effect-driven DNA on the opponent's turn cannot use the Your Turn treatment"
    );
}

#[test]
fn bt20_level_treatment_is_both_turns_and_does_not_limit_destination_zone() {
    let reg = Registry::new(vec![
        &crate::cards::card_bt20_025::CARD,
        &crate::cards::card_bt20_042::CARD,
        &crate::cards::card_ex3_074::CARD,
    ]);
    let mut game = game_with_pair("BT20-025", "BT20-042", "EX3-074");
    {
        let sim = super::Sim::new(&mut game, &reg, &[]);
        assert_eq!(sim.reader().dna_cost_core(0, 0, [1, 2]), Some(0));
        assert_eq!(sim.reader().dna_cost_from_trash(0, 0, [1, 2]), Some(0));
    }
    game.turn = 1;
    let sim = super::Sim::new(&mut game, &reg, &[]);
    assert_eq!(sim.reader().dna_cost_core(0, 0, [1, 2]), Some(0));
}

#[test]
fn q4314_and_q4359_hand_materials_do_not_receive_battle_effects() {
    let reg = Registry::new(vec![
        &crate::cards::card_bt20_025::CARD,
        &crate::cards::card_bt20_042::CARD,
        &crate::cards::card_bt20_045::CARD,
        &crate::cards::card_ex3_024::CARD,
        &crate::cards::card_ex3_044::CARD,
    ]);
    for (field, hand, expected) in [
        ("EX3-044", "BT20-025", false),
        ("EX3-024", "BT20-042", false),
        ("BT20-025", "EX3-044", true),
        ("BT20-042", "EX3-024", true),
    ] {
        let mut game = Game::new();
        game.turn = 1;
        game.phase = Phase::Main;
        game.players[0].battle = vec![stack(1, field)];
        game.players[0].hand = vec!["BT20-045".into(), hand.into()];
        let sim = super::Sim::new(&mut game, &reg, &[]);
        assert_eq!(
            super::blast_dna_digivolve_sources(sim.reader().board, &reg, 0, "BT20-045"),
            expected,
            "field={field}, hand={hand}: only a battle-area material receives its treatment"
        );
        assert_eq!(
            sim.reader().hand_counter_options(0).contains(&0),
            expected,
            "the Counter menu must not substitute the ordinary digivolution line for Blast DNA"
        );
    }
}

#[test]
fn treatment_target_name_is_exact_and_ordinary_dna_reads_treated_names() {
    static NAMED_EXAMON: CardDef = CardDef {
        number: "T-S438-NAMED-EXAMON",
        name: "エグザモン",
        card_type: CardType::Digimon,
        dna: &[DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Green),
                level: Some(6),
            },
            right: DnaSourceSpec {
                color: Some(Color::Blue),
                level: Some(6),
            },
            cost: 0,
        }],
        dna_card_reqs: &[[
            Some(DnaCardReq::Is("ブレイクドラモン")),
            Some(DnaCardReq::Is("スレイヤードラモン")),
        ]],
        ..CardDef::EMPTY
    };
    static EXAMON_X: CardDef = CardDef {
        number: "T-S438-EXAMON-X",
        name: "エグザモンX抗体",
        card_type: CardType::Digimon,
        dna: NAMED_EXAMON.dna,
        ..CardDef::EMPTY
    };
    let reg = Registry::new(vec![
        &NAMED_EXAMON,
        &EXAMON_X,
        &crate::cards::card_bt20_025::CARD,
        &crate::cards::card_bt20_042::CARD,
    ]);
    let mut game = game_with_pair("BT20-025", "BT20-042", NAMED_EXAMON.number);
    game.players[0].hand.push(EXAMON_X.number.into());
    let sim = super::Sim::new(&mut game, &reg, &[]);
    assert_eq!(
        sim.reader().dna_cost_core(0, 0, [1, 2]),
        Some(0),
        "treated names belong to DNA material matching, not just the Blast picker"
    );
    assert_eq!(
        sim.reader().dna_cost_core(0, 1, [1, 2]),
        None,
        "an Examon-containing result is not exactly Examon"
    );
}

#[test]
fn blast_requires_each_named_material_even_when_same_name_pair_fills_ordinary_dna() {
    let reg = Registry::new(vec![
        &crate::cards::card_bt20_060::CARD,
        &crate::cards::card_bt20_056::CARD,
        &crate::cards::card_bt20_018::CARD,
    ]);
    let mut game = game_with_pair("BT20-056", "BT20-056", "BT20-060");
    game.players[0].hand.push("BT20-056".into());
    {
        let sim = super::Sim::new(&mut game, &reg, &[]);
        assert_eq!(
            sim.reader().dna_cost_core(0, 0, [1, 2]),
            Some(0),
            "two black/yellow Lv.6 Alphamon satisfy the ordinary color-level DNA line"
        );
        assert!(
            !super::blast_dna_digivolve_sources(sim.reader().board, &reg, 0, "BT20-060"),
            "Blast also requires one Ouryumon, not just two cards from the allowed-name union"
        );
        assert!(
            sim.reader().hand_counter_options(0).is_empty(),
            "ordinary DNA or evolution eligibility does not authorize a Blast Counter"
        );
    }
    game.players[0].hand[1] = "BT20-018".into();
    let sim = super::Sim::new(&mut game, &reg, &[]);
    assert!(super::blast_dna_digivolve_sources(
        sim.reader().board,
        &reg,
        0,
        "BT20-060"
    ));
}

#[test]
fn blast_executor_checks_real_field_and_hand_treatments_and_named_pair() {
    let reg = Registry::new(vec![
        &crate::cards::card_bt20_025::CARD,
        &crate::cards::card_bt20_045::CARD,
        &crate::cards::card_ex3_024::CARD,
        &crate::cards::card_ex3_044::CARD,
    ]);
    for (field, hand, succeeds) in [
        ("EX3-044", "BT20-025", false),
        ("EX3-024", "EX3-024", false),
        ("BT20-025", "EX3-044", true),
        ("EX3-044", "EX3-024", true),
    ] {
        let mut game = Game::new();
        game.turn = 1;
        game.phase = Phase::Main;
        game.next_iid = 10;
        game.players[0].battle = vec![stack(1, field)];
        game.players[0].hand = vec!["BT20-045".into(), hand.into()];
        game.players[0].deck = vec!["EX3-024".into(); 3];
        let answers = [Answer::Indices(vec![0, 1])];
        let mut sim = super::Sim::new(&mut game, &reg, &answers);
        let result = sim
            .blast_dna_digivolve(0, 0, 1, 1, 0)
            .expect("Blast preparation");
        assert_eq!(result.is_some(), succeeds, "field={field}, hand={hand}");
        assert_eq!(sim.game.players[0].deck.len(), if succeeds { 2 } else { 3 });
        assert_eq!(sim.game.players[0].hand.len(), if succeeds { 1 } else { 2 });
        if succeeds {
            let top = &sim.game.players[0].battle[0];
            assert_eq!(top.stack_top().map(String::as_str), Some("BT20-045"));
            assert_eq!(top.stack().len(), 3);
        } else {
            assert_eq!(
                sim.game.players[0].battle[0]
                    .stack_top()
                    .map(String::as_str),
                Some(field)
            );
        }
    }
}

#[test]
fn blast_rechecks_names_after_would_even_if_ordinary_dna_still_matches() {
    static INTO: CardDef = CardDef {
        number: "T-S438-BLAST-WOULD",
        name: "アルファモン：王竜剣",
        card_type: CardType::Digimon,
        level: CardNumber::new(7),
        dp: CardNumber::new(15000),
        dna: crate::cards::card_bt20_060::CARD.dna,
        blast_dna: Some(["オウリュウモン", "アルファモン"]),
        effects: &[Effect::hand_digivolution(IncomingDigivolutionBox {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::DeDigivolve {
                        iid: ctx.game.test_reference(1),
                        max: 1,
                    },
                ]))
            },
        })],
        ..CardDef::EMPTY
    };
    let reg = Registry::new(vec![
        &INTO,
        &crate::cards::card_bt20_056::CARD,
        &crate::cards::card_bt20_018::CARD,
    ]);
    let mut game = Game::new();
    game.turn = 1;
    game.phase = Phase::Main;
    game.players[0].battle = vec![Instance::new(1, vec!["BT20-056".into(), "BT20-018".into()])];
    game.players[0].hand = vec![INTO.number.into(), "BT20-056".into()];
    game.players[0].deck = vec!["BT20-056".into(); 3];
    let mut sim = super::Sim::new(&mut game, &reg, &[]);
    assert!(
        sim.blast_dna_digivolve(0, 0, 1, 1, 0)
            .expect("Would revalidation")
            .is_none()
    );
    assert_eq!(
        sim.game.players[0].battle[0].stack(),
        &["BT20-056".to_string()]
    );
    assert_eq!(sim.game.players[0].trash, vec!["BT20-018".to_string()]);
    assert_eq!(
        sim.game.players[0].hand.len(),
        2,
        "only the incoming card is restored; Would remains"
    );
    assert_eq!(
        sim.game.players[0].deck.len(),
        3,
        "failed evolution has no bonus draw"
    );
    assert!(
        sim.reader().mixed_dna_from_hand_available(
            0,
            0,
            [
                crate::DnaSourceData::Field(1),
                crate::DnaSourceData::Hand(1)
            ]
        ),
        "the ordinary DNA line still matches, so only the Blast names reject the declaration"
    );
}
