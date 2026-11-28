//! Rule-isolating fixtures use no matching colors; real-card effects still run through Engine.
use crate::*;

const fn body(number: &'static str) -> CardDef {
    CardDef {
        number,
        name: number,
        card_type: CardType::Digimon,
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    }
}
static FILL: CardDef = body("T556-FILL");
static APP: CardDef = CardDef {
    traits: &[TypeTrait::APPMON],
    ..body("T556-APP")
};
static AURA: CardDef = CardDef {
    card_type: CardType::Tamer,
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::YourInstanceMatching(|card, _| card.is_digimon()),
        turn: TurnScope::Always,
        apply: PersistentApply::DpAndKeyword(|_| vec![Modifier::AddTrait("アプモン")]),
    }],
    ..body("T556-AURA")
};
static USER: CardDef = CardDef {
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                assert_eq!(
                    ctx.option_usable_free(0, "BT25-098"),
                    ctx.game.breeding(0).count() == 1
                );
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::UseOptionFree {
                        player: 0,
                        source: crate::OptionUseSourceData::Trash(0),
                        payment: Payment::WithoutPaying,
                        waive_color: false,
                        used_to_security: false,
                    },
                ]))
            },
        },
    )],
    ..body("T556-USER")
};

fn setup() -> (Game, Registry) {
    let mut defs = cards::all_cards();
    defs.extend([&FILL, &APP, &AURA, &USER]);
    let mut g = Game::new();
    g.phase = Phase::Main;
    g.turn_count = 3;
    g.memory = 10;
    g.next_iid = 100;
    for p in &mut g.players {
        p.deck = vec![FILL.number.into(); 8];
        p.security = vec![SecCard::down(FILL.number.into()); 3];
    }
    (g, Registry::new(defs))
}
fn action() -> Action {
    Action::UseOption {
        player: 0,
        hand_idx: 0,
    }
}
fn offered(g: &Game, r: &Registry) -> bool {
    legal_actions(g, r)
        .expect("board query settles")
        .contains(&action())
}

fn finish<'r>(e: &mut Engine<'r>, r: &'r Registry, mut step: StepResult) {
    for _ in 0..40 {
        if step != StepResult::AwaitDecision {
            break;
        }
        let kind = &e.decision().unwrap().kind;
        let answer = match kind.selection_kind() {
            DecisionKind::OrderCards { selected, .. } => Answer::Indices(selected.clone()),
            DecisionKind::ChoosePendingEffect { options } => Answer::Number(options.len() as i32),
            _ => crate::card_test_choices::first_complete_selection(kind),
        };
        let answer = kind.selected_answer(answer);
        let saved = serde_json::from_value(serde_json::to_value(e.snapshot()).unwrap()).unwrap();
        *e = Engine::restore(saved, r);
        step = e.resume(answer);
    }
    assert_eq!(step, StepResult::Idle, "{:?}", e.decision());
}

#[test]
fn every_migrated_requirement_accepts_both_areas_and_rejects_options() {
    let cases: &[(&str, &'static [TypeTrait], &'static str, bool)] = &[
        ("BT21-090", &[], "ガンマモン", false),
        ("BT21-097", &[TypeTrait::APPMON], "T556-MATCH", false),
        ("BT22-097", &[TypeTrait::APPMON], "T556-MATCH", false),
        ("BT22-099", &[TypeTrait::CS], "T556-MATCH", false),
        ("BT23-091", &[TypeTrait::CS], "T556-MATCH", false),
        ("BT23-092", &[TypeTrait::CS], "T556-MATCH", false),
        ("BT23-093", &[TypeTrait::APPMON], "T556-MATCH", false),
        ("BT23-094", &[TypeTrait::CS], "T556-MATCH", false),
        ("BT23-095", &[TypeTrait::CS], "T556-MATCH", false),
        ("BT23-096", &[TypeTrait::CS], "T556-MATCH", false),
        ("BT23-099", &[], "ハックモン", true),
        ("BT23-100", &[TypeTrait::CS], "T556-MATCH", false),
        ("BT24-091", &[TypeTrait::TS], "T556-MATCH", false),
        ("BT24-092", &[TypeTrait::TS], "T556-MATCH", false),
        ("BT24-095", &[TypeTrait::TS], "T556-MATCH", false),
        ("BT24-097", &[TypeTrait::TS], "T556-MATCH", false),
        ("BT24-099", &[TypeTrait::APPMON], "T556-MATCH", false),
        ("BT24-100", &[TypeTrait::TS], "T556-MATCH", false),
        ("BT25-043", &[TypeTrait::GLOWING_DAWN], "T556-MATCH", false),
        ("BT25-057", &[TypeTrait::GLOWING_DAWN], "T556-MATCH", false),
        (
            "BT25-085",
            &[TypeTrait::THREE_MUSKETEERS],
            "T556-MATCH",
            false,
        ),
        ("BT25-093", &[TypeTrait::TS], "T556-MATCH", false),
        ("BT25-098", &[TypeTrait::APPMON], "T556-MATCH", false),
        ("BT25-100", &[TypeTrait::TS], "T556-MATCH", false),
        ("BT25-101", &[TypeTrait::TS], "T556-MATCH", false),
        ("BT25-104", &[TypeTrait::DATA_SQUAD], "T556-MATCH", false),
        ("BT26-031", &[TypeTrait::GLOWING_DAWN], "T556-MATCH", false),
        ("BT26-032", &[TypeTrait::TS], "T556-MATCH", false),
        ("BT26-033", &[TypeTrait::TS], "T556-MATCH", false),
        ("BT26-050", &[TypeTrait::DATA_SQUAD], "T556-MATCH", false),
        ("BT26-056", &[TypeTrait::TS], "T556-MATCH", false),
        ("BT26-057", &[TypeTrait::GLOWING_DAWN], "T556-MATCH", false),
        ("BT26-075", &[TypeTrait::GLOWING_DAWN], "T556-MATCH", false),
        ("BT26-080", &[TypeTrait::TS], "T556-MATCH", false),
        ("BT26-099", &[TypeTrait::DM], "T556-MATCH", false),
        ("BT26-101", &[TypeTrait::TS], "T556-MATCH", false),
        ("BT26-102", &[TypeTrait::SEVEN_CODE], "T556-MATCH", false),
        ("EX10-070", &[TypeTrait::APPMON], "T556-MATCH", false),
        ("EX10-071", &[], "ルーチェモン", true),
        ("EX12-018", &[TypeTrait::VB], "T556-MATCH", false),
        ("EX12-033", &[TypeTrait::DS], "T556-MATCH", false),
        ("EX12-052", &[TypeTrait::NSP], "T556-MATCH", false),
        ("EX12-069", &[TypeTrait::VB], "T556-MATCH", false),
        ("EX12-070", &[TypeTrait::TB], "T556-MATCH", false),
        ("EX12-071", &[TypeTrait::SW], "T556-MATCH", false),
        ("EX12-072", &[TypeTrait::ME], "T556-MATCH", false),
        ("EX12-073", &[TypeTrait::NSP], "T556-MATCH", false),
        ("EX12-074", &[TypeTrait::SHAMBALA], "T556-MATCH", false),
        ("EX12-075", &[TypeTrait::SHAMBALA], "T556-MATCH", false),
        ("EX9-070", &[TypeTrait::DM], "T556-MATCH", false),
        ("EX9-071", &[TypeTrait::DM], "T556-MATCH", false),
        ("P-235", &[TypeTrait::DATA_SQUAD], "T556-MATCH", false),
        ("P-236", &[TypeTrait::GLOWING_DAWN], "T556-MATCH", false),
        ("P-237", &[], "マキナモン", false),
        ("P-238", &[TypeTrait::CS], "T556-MATCH", false),
        ("P-243", &[TypeTrait::DM], "T556-MATCH", false),
        ("ST20-14", &[TypeTrait::ADVENTURE], "T556-MATCH", false),
        ("ST21-14", &[TypeTrait::ADVENTURE], "T556-MATCH", false),
        ("ST23-09", &[TypeTrait::BEATBREAK], "T556-MATCH", false),
        ("ST23-15", &[TypeTrait::BEATBREAK], "T556-MATCH", false),
        ("ST24-07", &[TypeTrait::DATA_SQUAD], "T556-MATCH", false),
        ("ST24-15", &[TypeTrait::DATA_SQUAD], "T556-MATCH", false),
    ];
    assert_eq!(
        cases.len(),
        cards::all_cards()
            .iter()
            .filter(|c| c.use_requirement.is_some())
            .count()
    );
    for &(number, traits, name, digimon_only) in cases {
        for card_type in [
            CardType::Digimon,
            CardType::DigiEgg,
            CardType::Tamer,
            CardType::Option,
        ] {
            let matching: &'static CardDef = Box::leak(Box::new(CardDef {
                name,
                card_type,
                traits,
                ..body("T556-MATCH")
            }));
            let mut defs = cards::all_cards();
            defs.extend([&FILL, matching]);
            let r = Registry::new(defs);
            for breeding in [false, true] {
                let (mut g, _) = setup();
                g.players[0].hand.push(number.into());
                let instance = Instance::new(1, vec![matching.number.into()]);
                if breeding {
                    g.players[0].breeding.push(instance);
                } else {
                    g.players[0].battle.push(instance);
                }
                let expected = card_type != CardType::Option
                    && !(digimon_only && card_type == CardType::Tamer);
                assert_eq!(
                    offered(&g, &r),
                    expected,
                    "{number} {card_type:?} breeding={breeding}"
                );
            }
        }
    }
}

#[test]
fn wrong_owner_buried_card_and_placed_option_never_supply_requirement() {
    for zone in [0, 1, 2, 3] {
        let (mut g, r) = setup();
        g.players[0].hand.push("BT25-098".into());
        match zone {
            0 => g.players[1]
                .breeding
                .push(Instance::new(1, vec![APP.number.into()])),
            1 => g.players[1]
                .battle
                .push(Instance::new(1, vec![APP.number.into()])),
            2 => g.players[0].battle.push(Instance::new(
                1,
                vec![APP.number.into(), FILL.number.into()],
            )),
            _ => g.players[0]
                .battle
                .push(Instance::new(1, vec!["BT25-098".into()]).with_effect_placement()),
        }
        assert!(!offered(&g, &r));
        let mut e = Engine::new(g.clone(), &r);
        let _ = e.act(action());
        assert_eq!(
            e.committed().players[0]
                .hand
                .iter()
                .map(|card| card.as_str())
                .collect::<Vec<_>>(),
            vec!["BT25-098"]
        );
        assert_eq!(e.committed().memory, 10);
    }
}

#[test]
fn live_traits_apply_only_in_their_area() {
    let (mut g, r) = setup();
    g.players[0].hand.push("BT25-098".into());
    g.players[0]
        .battle
        .push(Instance::new(2, vec![AURA.number.into()]));
    g.players[0]
        .breeding
        .push(Instance::new(1, vec![FILL.number.into()]));
    assert!(!offered(&g, &r));
    let target = g.players[0].breeding.remove(0);
    g.players[0].battle.push(target);
    assert!(offered(&g, &r));
    g.players[0].battle.remove(0);
    assert!(!offered(&g, &r));
}

#[test]
fn normal_color_and_other_waivers_keep_their_rules() {
    let (mut g, r) = setup();
    g.players[0].hand.push("BT25-098".into());
    g.players[0]
        .breeding
        .push(Instance::new(1, vec!["ST3-01".into()]));
    assert!(offered(&g, &r));
    g.players[0].breeding.clear();
    g.players[0].hand[0] = "BT25-099".into();
    assert!(offered(&g, &r));
    g.players[0].security.push(SecCard::up("ST3-01".into()));
    assert!(!offered(&g, &r));
    g.players[0].hand[0] = "EX7-074".into();
    g.players[0]
        .breeding
        .push(Instance::new(1, vec!["ST18-04".into()]));
    assert!(!offered(&g, &r));
    let target = g.players[0].breeding.remove(0);
    g.players[0].battle.push(target);
    assert!(offered(&g, &r));
}

#[test]
fn breeding_use_pays_once_and_restores_revealed_selection() {
    let (mut g, r) = setup();
    g.players[0].hand.push("BT25-098".into());
    g.players[0]
        .breeding
        .push(Instance::new(1, vec![APP.number.into()]));
    g.players[0].deck.push(APP.number.into());
    assert!(offered(&g, &r));
    let mut e = Engine::new(g.clone(), &r);
    let step = e.act(action());
    assert_eq!(step, StepResult::AwaitDecision);
    finish(&mut e, &r, step);
    assert_eq!(e.committed().memory, 7);
    assert_eq!(e.committed().players[0].hand, vec![APP.number.to_string()]);
    assert!(
        e.committed().players[0]
            .battle
            .iter()
            .any(|i| i.stack_top().map(String::as_str) == Some("BT25-098"))
    );
    let mut replay = Engine::new(g, &r);
    let step = replay.act(action());
    finish(&mut replay, &r, step);
    assert_eq!(
        serde_json::to_value(e.committed()).unwrap(),
        serde_json::to_value(replay.committed()).unwrap()
    );
}

#[test]
fn effect_candidate_and_execution_use_same_requirement() {
    for breeding in [true, false] {
        let (mut g, r) = setup();
        g.players[0]
            .battle
            .push(Instance::new(2, vec![USER.number.into()]));
        g.players[0].trash.push("BT25-098".into());
        if breeding {
            g.players[0]
                .breeding
                .push(Instance::new(1, vec![APP.number.into()]));
        }
        let mut e = Engine::new(g, &r);
        let step = e.act(Action::ActivateMain { iid: 2 });
        finish(&mut e, &r, step);
        assert_eq!(
            e.committed().players[0]
                .trash
                .iter()
                .any(|n| n == "BT25-098"),
            !breeding
        );
        assert_eq!(e.committed().memory, 10);
    }
}
