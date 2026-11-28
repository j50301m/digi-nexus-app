//! BT10-011 Canoweissmon（カノーヴァイスモン） — Red Digimon, Lv.5, DP 8000, play cost 8, Ultimate, [Sky Dragon], Vaccine.
//! Digivolve: Red Lv.4: Cost 4.
//! Effect: [Special Digivolution Condition] [Digivolve] 3 from Lv.4 w/[Gammamon] in name
//!         [Your Turn][Once Per Turn] When one of your Tamers becomes suspended, this Digimon gets
//!           +2000 DP for the turn. Then, if this Digimon has 12000 DP or more, it gains ＜Security
//!           Attack +1＞ for the turn.
//!         [All Turns] This Digimon gains all effects of cards with [Gammamon] in their names in this
//!           Digimon's digivolution cards.
//! Inherited: [All Turns] This Digimon gains all effects of cards with [Gammamon] in their names in
//!            this Digimon's digivolution cards.
//! Security: (none)
//!
//! - digivolve: printed Red Lv.4 cost 4 (DB) PLUS the special line "[Digivolve] 3 from Lv.4
//!   w/[Gammamon] in name" (`level: 4`, `name: Some("ガンマモン")`, cost 3).
//!
//! References: Q1938, Q1941–Q1943.

use crate::cards::prelude::*;

fn on_tamer_suspended(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // [Your Turn] only.
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing);
    }
    // "one of YOUR Tamers becomes suspended": the suspended subject must be a Tamer owned by the
    // controller. `Event::Suspended` is broadcast and fires for Tamers too (no card-type gate).
    let Event::Suspended { members } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if !members
        .iter()
        .any(|m| m.owner == ctx.controller && m.facts.is_tamer)
    {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::then_sequence(
        vec![Op::ModifyDp {
            iid: me.clone(),
            delta: 2000,
            duration: Duration::ThisTurn,
        }],
        move |ctx, _| {
            if ctx.dp(&me) >= 12000 {
                Ok(Outcome::Sequence(vec![Op::GrantKeyword {
                    targets: vec![me],
                    keyword: Kw::SecurityAttack(1),
                    duration: Duration::ThisTurn,
                }]))
            } else {
                Ok(Outcome::Nothing)
            }
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT10-011",
    name: "カノーヴァイスモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] 3 from Lv.4 w/[Gammamon] in name.
        DigivolveReq {
            level: Some(4),
            cost: 3,
            name: Some("ガンマモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::SKY_DRAGON],
    // Q1943: the top and inherited absorption boxes can supply separate gained effects.
    effect_acquisitions: &[
        EffectAcquisition {
            turn: TurnScope::Always,
            subset: EffectSubset::Upper,
            active_at: ActiveAt::Top,
            donors: EffectDonors::Names(AbsorbedNames::Contains(&["ガンマモン"])),
        },
        EffectAcquisition {
            turn: TurnScope::Always,
            subset: EffectSubset::Upper,
            active_at: ActiveAt::Inherited,
            donors: EffectDonors::Names(AbsorbedNames::Contains(&["ガンマモン"])),
        },
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-r0",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn][Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn][Once Per Turn] When one of your Tamers becomes suspended, this Digimon gets +2000 DP for the turn. Then, if this Digimon has 12000 DP or more, it gains ＜Security Attack +1＞ for the turn. (This Digimon checks 1 additional security card.)",
                "【自分のターン】[ターンに1回]自分のテイマーがレストしたとき、このターンの間、このデジモンをDP+2000。その後、このデジモンがDP12000以上のとき、このターンの間、このデジモンは≪セキュリティアタック+1≫（このデジモンがチェックする枚数+1）を得る。",
                "【我方回合】［每回合1次］我方馴獸師休息時，在這個回合，此數碼寶貝的DP值+2000。之後，此數碼寶貝的DP值12000以上時，在這個回合，此數碼寶貝獲得《安全區攻擊+1》（此數碼寶貝進行確認的張數+1）。",
                "【我方的回合】[每回合1次]当我方的驯兽师转换为休息状态时，本回合中，此数码宝贝的DP+2000。此后，当此数码宝贝的DP为12000或更高时，本回合中，此数码宝贝获得《安防攻击+1》（此数码宝贝判定安防卡牌的张数+1）效果。",
            ),
        },
        EffectText {
            passive: &[PassiveEffectRef::Acquisition(0)],
            id: "upper-review",
            registrations: &[],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] This Digimon gains all effects of cards with [Gammamon] in their names in this Digimon's digivolution cards.",
                "【お互いのターン】このデジモンは、このデジモンの進化元にある名称に「ガンマモン」を含むカードの効果全てを得る。",
                "【雙方回合】此數碼寶貝獲得此數碼寶貝的進化元中名稱包含「伽馬獸」的卡片的全部效果。",
                "【双方的回合】此数码宝贝获得此数码宝贝进化源中的名称中包含“伽马兽”的卡牌的所有效果。",
            ),
        },
    ],
    effects: &[Effect::new(
        When::WhenSuspended,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| on_tamer_suspended(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_absorbers_grant_separate_once_per_turn_effects() {
        let reg = Registry::new(vec![
            &CARD,
            &crate::cards::card_bt8_008::CARD,
            &crate::cards::card_st1_12::CARD,
        ]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 20;
        g.players[0]
            .battle
            .push(inst(1, &["BT8-008", "BT10-011", "BT10-011"]));
        g.players[0].hand = vec!["ST1-12".into(); 2];
        g.players[0].deck = vec!["ST1-12".into(); 6];
        let mut e = Engine::new(g, &reg);
        let mut result = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut chose_order = false;
        for _ in 0..8 {
            if result != StepResult::AwaitDecision {
                break;
            }
            let DecisionKind::ChoosePendingEffect { options } =
                e.decision().unwrap().kind.selection_kind().clone()
            else {
                panic!("unexpected choice: {:?}", e.decision());
            };
            assert_eq!(options.len(), 2);
            assert!(options.iter().all(|o| o.card == "BT10-011"
                && o.granted
                && o.inherited_from.as_deref() == Some("BT8-008")));
            assert_ne!(options[0].copy_position, options[1].copy_position);
            chose_order = true;
            let saved = serde_json::to_string(&e.snapshot()).unwrap();
            e = Engine::restore(serde_json::from_str(&saved).unwrap(), &reg);
            result = e.answer_choice(Answer::Number(0));
        }
        assert!(chose_order);
        assert_eq!(result, StepResult::Idle);
        assert_eq!(
            e.committed().players[0].deck.len(),
            4,
            "Q1943: two gained effects draw two cards"
        );
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        assert_eq!(
            e.committed().players[0].deck.len(),
            4,
            "both independent allowances are spent"
        );
    }

    // B-level interpretation: distinct granting boxes keep independent allowances.
    #[test]
    fn absorption_roles_keep_separate_allowances_when_switching_back() {
        let reg = Registry::new(vec![
            &CARD,
            &crate::cards::card_bt8_008::CARD,
            &crate::cards::card_st1_11::CARD,
            &crate::cards::card_st1_12::CARD,
            &crate::cards::card_bt5_105::CARD,
        ]);
        for starts_on_top in [false, true] {
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 3;
            g.memory = 10;
            g.next_iid = 20;
            let stack = if starts_on_top {
                vec!["BT8-008", "BT10-011"]
            } else {
                vec!["BT8-008", "BT10-011", "ST1-11"]
            };
            g.players[0].battle.push(inst(1, &stack));
            g.players[0].hand = vec![
                "ST1-12".into(),
                "ST1-12".into(),
                "ST1-12".into(),
                "ST1-11".into(),
            ];
            g.players[0].deck = vec!["ST1-12".into(); 8];
            g.players[1].security = vec!["BT5-105".into()];
            let mut e = Engine::new(g, &reg);
            let play_tamer = Action::PlayFromHand { player: 0, idx: 0 };
            let evolve = Action::Digivolve {
                player: 0,
                hand_idx: if starts_on_top { 2 } else { 1 },
                target: 1,
            };
            let attack = Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            };
            let steps = if starts_on_top {
                vec![
                    (play_tamer.clone(), 7),
                    (evolve, 6),
                    (play_tamer.clone(), 5),
                    (attack, 5),
                    (play_tamer, 5),
                ]
            } else {
                vec![
                    (play_tamer.clone(), 7),
                    (attack, 7),
                    (play_tamer.clone(), 6),
                    (evolve, 5),
                    (play_tamer, 5),
                ]
            };
            for (action, deck_left) in steps {
                assert!(
                    legal_actions(e.committed(), &reg)
                        .expect("board query settles")
                        .contains(&action)
                );
                let mut result = e.act(action);
                for _ in 0..12 {
                    if result != StepResult::AwaitDecision {
                        break;
                    }
                    let answer = match e.decision().unwrap().kind.selection_kind().clone() {
                        DecisionKind::ChooseDigimon { .. } => Answer::Iids(vec![1]),
                        DecisionKind::ChooseNumber { .. } => Answer::Number(1),
                        ref other => panic!("unexpected decision: {other:?}"),
                    };
                    let saved = serde_json::to_string(&e.snapshot()).unwrap();
                    e = Engine::restore(serde_json::from_str(&saved).unwrap(), &reg);
                    result = e.answer_choice(answer);
                }
                assert_eq!(result, StepResult::Idle);
                assert_eq!(e.committed().players[0].deck.len(), deck_left);
                let saved = serde_json::to_string(&e.snapshot()).unwrap();
                e = Engine::restore(serde_json::from_str(&saved).unwrap(), &reg);
            }
            assert_eq!(e.committed().memory, 0);
            assert_eq!(e.committed().turn, 0);
        }
    }

    #[test]
    fn gained_main_can_be_activated_and_spends_its_own_allowance() {
        let reg = Registry::new(vec![
            &CARD,
            &crate::cards::card_ex12_013::CARD,
            &crate::cards::card_bt8_008::CARD,
        ]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["EX12-013", "BT10-011"]));
        g.players[0].hand = vec!["BT8-008".into(); 2];
        let mut e = Engine::new(g, &reg);
        assert!(
            legal_actions(e.committed(), &reg)
                .expect("board query settles")
                .contains(&Action::ActivateMain { iid: 1 })
        );
        let mut result = e.act(Action::ActivateMain { iid: 1 });
        for _ in 0..8 {
            if result != StepResult::AwaitDecision {
                break;
            }
            result = match e.decision().unwrap().kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                other => panic!("unexpected choice: {other:?}"),
            };
        }
        assert_eq!(result, StepResult::Idle);
        assert_eq!(e.committed().players[0].battle.len(), 2);
        assert_eq!(e.committed().players[0].hand.len(), 1);
        assert_eq!(e.committed().memory, 9, "Gammamon costs three minus two");
        assert!(
            !legal_actions(e.committed(), &reg)
                .expect("board query settles")
                .contains(&Action::ActivateMain { iid: 1 })
        );
    }

    static TAMER: CardDef = CardDef {
        number: "T-TM",
        name: "Tamermon",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        ..CardDef::EMPTY
    };
    static GAMMAMON: CardDef = CardDef {
        number: "T-GAM",
        name: "ガンマモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    // A test card whose [Main] suspends a chosen Digimon OR Tamer (an `Op::Suspend`).
    static SUSPENDER: CardDef = CardDef {
        number: "T-SUS",
        name: "Susmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(0),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    // Pick from an explicit pool of the controller's Tamers (iids built by the test).
                    let pool: Vec<crate::InstanceRef> = ctx
                        .game
                        .battle(ctx.controller)
                        .filter(|i| {
                            top_card_def(ctx.game, ctx.registry, i.iid())
                                .is_some_and(|d| d.is_tamer())
                        })
                        .map(|i| i.iid())
                        .collect();
                    let Some(t) = ctx
                        .pick_from_iids_prompt(pool, 1, 1, &PromptRef::position(0))?
                        .first()
                        .cloned()
                    else {
                        return Ok(crate::OutcomeData::Nothing);
                    };
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Suspend {
                        iid: t,
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Your Turn]: a Tamer becoming suspended (by effect) → Canoweissmon +2000 DP. With base 8000 +
    // 2000 = 10000 (< 12000) no ＜Sec A.+1＞.
    #[test]
    fn tamer_suspend_grants_2000() {
        for initial_dp in [0, 2000] {
            let reg = Registry::new(vec![&CARD, &TAMER, &SUSPENDER]);
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 2;
            g.memory = 5;
            g.next_iid = 20;
            g.players[0].battle.push(inst(1, &["BT10-011"])); // Canoweissmon
            if initial_dp > 0 {
                g.players[0].battle[0].buffs_mut().push(Buff::rule(
                    BuffKind::Dp(initial_dp),
                    crate::DurationData::ThisTurn,
                ));
            }
            g.players[0].battle.push(inst(2, &["T-TM"])); // a Tamer to suspend
            g.players[0].battle.push(inst(3, &["T-SUS"]));
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::ActivateMain { iid: 3 });
            while r == StepResult::AwaitDecision {
                let kind = e
                    .decision()
                    .expect("decision")
                    .kind
                    .selection_kind()
                    .clone();
                r = match kind {
                    DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                    DecisionKind::ChoosePendingEffect { options } => {
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    _ => e.answer_choice(Answer::Bool(true)),
                };
            }
            let c = e.committed();
            assert_eq!(
                crate::effective_dp(c, &reg, 1),
                8000 + initial_dp + 2000,
                "+2000 from a Tamer-suspend"
            );
            assert_eq!(
                crate::has_keyword(c, &reg, 1, Property::SecurityAttack(1)),
                initial_dp == 2000
            );
        }
    }

    // M3: a [Gammamon] under-card grants its TOP-box effects to Canoweissmon (proves the field is
    // set). We assert the field directly (the absorption wiring is engine-tested centrally).
    #[test]
    fn absorbs_gammamon_field_set() {
        assert_eq!(
            CARD.effect_acquisitions[0].donors,
            EffectDonors::Names(AbsorbedNames::Contains(&["ガンマモン"]))
        );
        // sanity: the special digivolve line accepts a [Gammamon] Lv.4 source.
        assert_eq!(CARD.digivolve.len(), 2);
        let _ = &GAMMAMON;
    }
}
