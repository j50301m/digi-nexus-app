//! BT5-111 Omnimon (X Antibody)（オメガモンX抗体） — White Digimon, Lv.7, DP 15000, play cost 15, Mega, [Holy Warrior]/
//! [Royal Knight]/[X-Antibody], Vaccine.
//! Digivolve: Red/Blue Lv.6: Cost 6.
//! Effect: Your Digimon with [Omnimon] in its name can digivolve into this card in your hand for a
//!           memory cost of 3, ignoring this card's digivolution requirements.
//!         [When Attacking] Delete 1 of your opponent's Digimon with DP less than or equal to this
//!           Digimon's DP.
//!         [Opponent's Turn] When your opponent's Digimon attacks, you may trash 2 of this Digimon's
//!           digivolution cards to end the attack.
//!         (ja) 【相手のターン】相手のデジモンがアタックしたとき、このデジモンの進化元を、選んで2枚
//!           破棄することで、そのアタックを終了する。 — the English Card List drops "choose".
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt5_111::END_GATE;

fn always(_: &crate::card_def::PersistentCtx) -> bool {
    true
}

fn when_attacking(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // The threshold is THIS Digimon's CURRENT effective DP (dynamic).
    let my_dp = ctx.dp(&me);
    match ctx.pick_digimon_prompt(
        Filter::opponent_digimon().max_dp(my_dp),
        false,
        &DELETE_PICK,
    )? {
        Some(iid) => Ok(Outcome::Sequence(vec![Op::Delete { iid }])),
        None => Ok(Outcome::Nothing),
    }
}

use crate::decision::prompt::catalog::bt5_111::DELETE_PICK;

static END_THE_ATTACK_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&END_GATE),
    payment: CostPlan::One(CostPart::TrashSelfDigivolution {
        count: 2,
        prompt: &crate::ctx::CHOSEN_TRASH_PICK,
    }),
    benefit: &EffectStage::Process(|_ctx, _| Ok(Outcome::Sequence(vec![Op::EndTheAttack]))),
});

pub static CARD: CardDef = CardDef {
    number: "BT5-111",
    name: "オメガモンX抗体",
    card_type: CardType::Digimon,
    colors: &[Color::White],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(7),
    dp: CardNumber::new(15000),
    play_cost: CardNumber::new(15),
    // X-Antibody convention (§2-3-4-4 / Q1848 family): counts as having [Omnimon] IN ITS NAME
    // (the printed name already contains it); never satisfies an exact-name [Omnimon] read.
    // Official "RedBlue 6 from Lv.6" = a [Red] Lv.6 OR a [Blue] Lv.6 source (two ALTERNATIVE
    // single-colour lines, per BT3-112 Omnimon's `[red,black]`=OR convention) — NOT one source
    // that must be BOTH (`colors: &[Red, Blue]` in ONE req means AND).
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(6),
            cost: 6,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(6),
            cost: 6,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
    ],
    traits: &[
        crate::TypeTrait::HOLY_WARRIOR,
        crate::TypeTrait::ROYAL_KNIGHT,
        crate::TypeTrait::X_ANTIBODY,
    ],
    conditional_digivolve_from: &[ConditionalDigivolveFrom {
        kind: DigivolveLineKind::EffectBox,
        from_name: None,
        from_name_contains: Some("オメガモン"),
        from_pred: None,
        cost: 3,
        condition: always,
    }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] Delete 1 of your opponent's Digimon with DP less than or equal to this Digimon's DP.",
                "【アタック時】このデジモンのDP以下の相手のデジモン1体を消滅させる。",
                "【攻擊時】消滅對方1隻DP值低於此數碼寶貝的數碼寶貝。",
                "【攻击时】消灭对方1只DP不高于此数码宝贝DP的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Opponent's Turn]",
                "【相手のターン】",
                "【對方回合】",
                "【对方的回合】",
            )),
            text: PromptText::new(
                "[Opponent's Turn] When your opponent's Digimon attacks, you may trash 2 of this Digimon's digivolution cards to end the attack.",
                "【相手のターン】相手のデジモンがアタックしたとき、このデジモンの進化元を、選んで2枚破棄することで、そのアタックを終了する。",
                "【對方回合】對方的數碼寶貝攻擊時，選擇並廢除2張此數碼寶貝的進化元卡，使該攻擊結束。",
                "【对方的回合】当对方的数码宝贝进行攻击时，可选择并丢弃此数码宝贝的2张进化源，结束该次攻击。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_attacking(ctx),
            },
        ),
        Effect::staged(
            When::WhenOpponentAttacks,
            StagedEffectBox {
                turn: TurnScope::OpponentTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &END_THE_ATTACK_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::Reader;

    static OMNI_ZWART: CardDef = CardDef {
        number: "T-OZ",
        name: "オメガモン ズワルト",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(6),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(13),
        ..CardDef::EMPTY
    };
    // A non-Omnimon Lv.6 that is NEITHER Red NOR Blue → fails the standard "Red/Blue Lv.6" line
    // too, so this isolates the box1 conditional (name-contains-"Omnimon") digivolution.
    static OTHER6: CardDef = CardDef {
        number: "T-O6",
        name: "Othersix",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static SMALL: CardDef = CardDef {
        number: "T-SM",
        name: "Smallmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static BIG: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(7),
        dp: CardNumber::new(16000),
        play_cost: CardNumber::new(15),
        ..CardDef::EMPTY
    };
    static BASE: CardDef = CardDef {
        number: "T-BASE",
        name: "Basemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }
    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // box1 (M11 substring): an "Omnimon Zwart"-named source can digivolve into this card; a
    // non-Omnimon source can't.
    #[test]
    fn from_name_contains_omnimon_can_digivolve() {
        // The printed name already holds 「オメガモン」, so the substring read answers without any
        // granted alias — and §2-3-1-2 still says this is not the card NAMED 「オメガモン」.
        assert!(
            crate::test_name_contains(&CARD, "オメガモン")
                && !crate::test_name_is(&CARD, "オメガモン")
        );
        let reg = Registry::new(vec![&CARD, &OMNI_ZWART, &OTHER6]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.players[0].battle.push(on_field(1, "T-OZ")); // name contains "Omnimon"
        g.players[0].battle.push(on_field(2, "T-O6")); // no "Omnimon"
        g.players[0].hand = vec!["BT5-111".into()];
        let sim = Reader::new(&g, &reg);
        assert!(
            sim.can_digivolve(0, 0, 1),
            "an Omnimon-named source qualifies"
        );
        assert!(!sim.can_digivolve(0, 0, 2), "a non-Omnimon source does not");
    }

    // box2: [When Attacking] deletes an opponent Digimon with DP ≤ this Digimon's DP.
    #[test]
    fn when_attacking_deletes_le_own_dp() {
        let reg = Registry::new(vec![&CARD, &SMALL, &BIG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        let mut atk = on_field(1, "BT5-111"); // 15000 DP
        atk.entered_turn = 0;
        g.players[0].battle.push(atk);
        g.players[1].battle.push(on_field(10, "T-SM")); // 5000 ≤ 15000 (eligible)
        g.players[1].battle.push(on_field(11, "T-BIG")); // 16000 > 15000 (NOT eligible)
        g.players[1].security = vec!["T-SM".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut decision_steps = 0;
        while r == StepResult::AwaitDecision {
            decision_steps += 1;
            assert!(decision_steps <= 32, "decision loop did not advance");
            let d = e.decision().expect("d");
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&10) && !options.contains(&11),
                        "only ≤ own DP"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert!(
            !e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "deleted the ≤DP target"
        );
    }

    // box3 (M5): the defender trashes 2 digivolution cards to end the opponent's attack — no security.
    #[test]
    fn opponent_attack_ended_by_trashing_two() {
        let reg = Registry::new(vec![&CARD, &BASE]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn — p1 attacks
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 0;
        // p0's Omnimon X over 2 digivolution cards (the payable cost).
        g.players[0]
            .battle
            .push(stack_of(1, &["T-BASE", "T-BASE", "BT5-111"]));
        g.players[0].security = vec!["T-BASE".into(), "T-BASE".into()];
        let mut atk = on_field(10, "T-BASE");
        atk.entered_turn = 0;
        g.players[1].battle.push(atk);
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Player,
        });
        assert_eq!(r, StepResult::AwaitDecision); // the WhenOpponentAttacks gate
        let r = e.answer_choice(Answer::Indices(vec![0, 1])); // end the attack
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0].security.len(),
            2,
            "ending the attack skipped the security check"
        );
        let omni = c.players[0].battle.iter().find(|i| i.iid == 1).unwrap();
        assert_eq!(
            omni.stack(),
            vec!["BT5-111".to_string()],
            "2 digivolution cards trashed"
        );
    }

    // 「選んで2枚」: with three digivolution cards the player chooses which two go — here the bottom
    // two — and the card directly below the top stays.
    #[test]
    fn the_player_chooses_which_two_digivolution_cards_pay() {
        static KEEP: CardDef = CardDef {
            number: "T-KEEP",
            name: "Keepmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(6),
            dp: CardNumber::new(9000),
            play_cost: CardNumber::new(9),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &BASE, &KEEP]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 0;
        g.players[0]
            .battle
            .push(stack_of(1, &["T-BASE", "T-BASE", "T-KEEP", "BT5-111"]));
        g.players[0].security = vec!["T-BASE".into(), "T-BASE".into()];
        let mut atk = on_field(10, "T-BASE");
        atk.entered_turn = 0;
        g.players[1].battle.push(atk);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Player,
        });
        let mut chose = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseMaterials {
                    constraints, min, ..
                } => {
                    let answer = Answer::Indices(
                        constraints
                            .complete_selection(&[0], min.max(1))
                            .expect("pay with the first available material"),
                    );
                    e.answer_choice(answer)
                }
                kind @ DecisionKind::ChooseGrouped { .. } => {
                    let answer = crate::card_test_choices::first_complete_selection(&kind);
                    e.answer_choice(answer)
                }
                DecisionKind::ChooseCards { options, .. } => {
                    chose = true;
                    let bottoms: Vec<usize> = (0..options.len())
                        .filter(|&k| options.get(k).is_some_and(|c| c == "T-BASE"))
                        .take(2)
                        .collect();
                    e.answer_choice(Answer::Indices(bottoms))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(chose, "the player was asked which two cards pay");
        let c = e.committed();
        assert_eq!(c.players[0].security.len(), 2, "the attack was ended");
        let omni = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("still there");
        assert_eq!(
            omni.stack(),
            vec!["T-KEEP".to_string(), "BT5-111".to_string()],
            "the chosen two went, the card below the top stayed"
        );
    }

    // §4-7-9 / §15-7-3: one face-up card plus a face-down one cannot pay "trash 2" — the gate is
    // not offered, the attack goes through the security check.
    // A face-down digivolution card pays "trash 2 of this Digimon's digivolution cards" like any
    // other (§4-3-2); with exactly two the pick is forced and no question is asked.
    #[test]
    fn a_face_down_digivolution_card_pays_the_end_of_attack_cost() {
        let reg = Registry::new(vec![&CARD, &BASE]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 0;
        g.players[0].battle.push(
            stack_of(1, &["T-BASE", "BT5-111"]).with_facedown_digivolution(vec!["T-BASE".into()]),
        );
        g.players[0].security = vec!["T-BASE".into(), "T-BASE".into()];
        let mut atk = on_field(10, "T-BASE");
        atk.entered_turn = 0;
        g.players[1].battle.push(atk);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Player,
        });
        let mut gated = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            if crate::card_test_choices::has_offered_selection(&e) {
                gated = true;
            }
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    gated = true;
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseMaterials {
                    constraints, min, ..
                } => {
                    let answer = Answer::Indices(
                        constraints
                            .complete_selection(&[0], min.max(1))
                            .expect("pay with the first available material"),
                    );
                    e.answer_choice(answer)
                }
                kind @ DecisionKind::ChooseGrouped { .. } => {
                    let answer = crate::card_test_choices::first_complete_selection(&kind);
                    e.answer_choice(answer)
                }
                DecisionKind::ChooseCards { min, max, .. } => {
                    assert_eq!((min, max), (2, 2));
                    e.answer_choice(Answer::Indices(vec![0, 1]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(gated, "the cost is payable, so the gate is offered");
        let c = e.committed();
        assert_eq!(c.players[0].security.len(), 2, "the attack was ended");
        let omni = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("still there");
        assert_eq!(
            omni.stack(),
            vec!["BT5-111".to_string()],
            "both digivolution cards went"
        );
        assert_eq!(
            c.players[0].trash,
            vec!["T-BASE".to_string(), "T-BASE".to_string()],
            "the face-down card is in the trash face up"
        );
    }

    // `conditional_digivolve_from`, actually taken: the alternate line is a claim about a real
    // digivolution, so it is proved by completing one. The source deliberately FAILS every printed
    // requirement, so the line that got paid can only be this one.
    #[test]
    fn conditional_line_completes_a_digivolution() {
        static COND_SRC: CardDef = CardDef {
            number: "T-CSRC",
            name: "オメガモン",
            card_type: CardType::Digimon,
            colors: &[Color::White],
            level: CardNumber::new(6),
            dp: CardNumber::new(6000),
            play_cost: CardNumber::new(5),
            traits: &[],
            ..CardDef::EMPTY
        };
        static COND_FILL: CardDef = CardDef {
            number: "T-CFILL",
            name: "Fillmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(2),
            dp: CardNumber::new(1000),
            play_cost: CardNumber::new(2),
            ..CardDef::EMPTY
        };
        fn field(iid: crate::Iid, card: &str) -> Instance {
            Instance::new(iid, vec![card.to_string()])
        }
        let reg = Registry::new(vec![&CARD, &COND_SRC, &COND_FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 100;
        g.players[0].battle.push(field(1, "T-CSRC"));
        g.players[0].hand = vec!["BT5-111".into()];
        g.players[0].deck = vec!["T-CFILL".into(); 6]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[],
        );
        let c = e.committed();
        assert_eq!(c.memory, 10 - 3, "the cost-3 conditional line was paid");
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("BT5-111"),
            "digivolved onto the source"
        );
    }
}
