//! BT11-018 Shoutmon DX（シャウトモンDX） — digimon / red·blue / Lv.6 / DP 12000 / play 13 / Mega / Data / [Composite]·[Xros Heart]·[Blue Flare].
//! Digivolve: colors red; cost 4; level 5.
//! Digivolve: colors blue; cost 3; level 6.
//! Effect: このカード/デジモンの名称は「オメガシャウトモン」と「ジークグレイモン」としても扱う。≪マテリアルセーブ2≫【登場時】DP8000以下の相手のデジモン1体を消滅させる。次の相手のターン終了まで、相手のデジモン1体はアタックできない。【アタック終了時】このデジモンを消滅させることで、メモリー+1。
//! [特殊登場] デジクロス-3:「オメガシャウトモン」×「ジークグレイモン」登場するとき、手札/バトルエリアからこのカードの下に置ける。1枚ごとに登場コストをマイナスする
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

// §16-21 activation gate. The keyword's number is part of the keyword's printed name, not a
// promise about the board: the pick that follows is locked to min(x, matching), so a stack
// holding fewer still saves what it has.
use crate::decision::prompt::catalog::bt11_018::CANT_ATTACK_PICK;
use crate::decision::prompt::catalog::bt11_018::DELETE_PICK;
use crate::decision::prompt::catalog::bt11_018::EOA_GATE;
use crate::decision::prompt::catalog::bt11_018::MAT_SAVE_GATE;
use crate::decision::prompt::catalog::bt11_018::MAT_SAVE_PROMPT;

fn material_save_2(ctx: &ActivationCtx) -> RunResult {
    material_save(ctx, 2, &MAT_SAVE_GATE, &MAT_SAVE_PROMPT)
}

fn on_play(ctx: &Ctx) -> RunResult {
    match ctx.pick_digimon_prompt(
        Filter::opponent_digimon()
            .max_dp(CardNumber::new(8000_i32).plus(ctx.dp_deletion_cap_bonus())),
        false,
        &DELETE_PICK,
    )? {
        Some(iid) => Ok(Outcome::then_sequence(
            vec![Op::Delete { iid }],
            |ctx, _| restrict_opponent(ctx),
        )),
        None => restrict_opponent(ctx),
    }
}

fn restrict_opponent(ctx: &Ctx) -> RunResult {
    Ok(
        match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &CANT_ATTACK_PICK)? {
            Some(iid) => Outcome::Sequence(vec![Op::Restrict {
                iid,
                restriction: Restriction::Attack,
                duration: Duration::UntilNextTurn,
            }]),
            None => Outcome::Nothing,
        },
    )
}

static END_OF_ATTACK_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(_me) = ctx.self_iid.clone() else {
            return false;
        };
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&EOA_GATE),
        payment: CostPlan::One(CostPart::DeleteSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            let p = ctx.controller;

            Ok(Outcome::Sequence(vec![Op::GainMemory {
                player: p,
                delta: 1,
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT11-018",
    name: "シャウトモンDX",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Blue],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(13),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(6),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::COMPOSITE,
        crate::TypeTrait::XROS_HEART,
        crate::TypeTrait::BLUE_FLARE,
    ],
    also_named: &["オメガシャウトモン", "ジークグレイモン"],
    properties: &[Property::MaterialSave(2)],
    // DigiXros -3: [OmniShoutmon] × [ZeigGreymon] — two named max-1 slots.
    digixros: &[XrosReq {
        materials: &[
            XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["オメガシャウトモン"]),
                ..XrosMaterialSpec::EMPTY
            },
            XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["ジークグレイモン"]),
                ..XrosMaterialSpec::EMPTY
            },
        ],
        cost_reduction: 3,
        distinct_numbers: false,
        distinct_names: false,
    }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Attack]",
                "【アタック終了時】",
                "【攻擊結束時】",
                "【攻击结束时】",
            )),
            text: PromptText::new(
                "[End of Attack] By deleting this Digimon, gain 1 memory.",
                "【アタック終了時】このデジモンを消滅させることで、メモリー+1。",
                "【攻擊結束時】消滅此數碼寶貝，記憶體+1。",
                "【攻击结束时】可消灭此数码宝贝，并使内存值+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] Delete 1 of your opponent's Digimon with 8000 DP or less. 1 of your opponent's Digimon can't attack until the end of their turn.",
                "【登場時】DP8000以下の相手のデジモン1体を消滅させる。次の相手のターン終了まで、相手のデジモン1体はアタックできない。",
                "【登場時】消滅對方1隻DP值8000以下的數碼寶貝。在下一個對方回合結束前，對方1隻數碼寶貝無法攻擊。",
                "【登场时】消灭对方1只DP不高于8000的数码宝贝。直到下个对方的回合结束为止，对方的1只数码宝贝无法进行攻击。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-r0",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "＜Material Save 2＞",
                "≪マテリアルセーブ2≫",
                "《儲存資料2》",
                "《素材保存2》",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WouldBeDeletedSelf,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| material_save_2(ctx),
            },
        ),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play(ctx),
            },
        ),
        Effect::staged(
            When::EndOfAttack,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &END_OF_ATTACK_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OMNI: CardDef = CardDef {
        number: "T-OMNI",
        name: "オメガシャウトモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        traits: &[crate::TypeTrait::XROS_HEART],
        ..CardDef::EMPTY
    };
    static ZEIG: CardDef = CardDef {
        number: "T-ZEIG",
        name: "ジークグレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        traits: &[crate::TypeTrait::BLUE_FLARE],
        ..CardDef::EMPTY
    };
    static OPP_BIG: CardDef = CardDef {
        number: "T-OB",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    static OPP_SMALL: CardDef = CardDef {
        number: "T-OS",
        name: "Smallmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    #[test]
    fn alias_names() {
        assert!(
            crate::test_name_is(&CARD, "オメガシャウトモン"),
            "alias [OmniShoutmon]"
        );
        assert!(
            crate::test_name_is(&CARD, "ジークグレイモン"),
            "alias [ZeigGreymon]"
        );
        assert!(
            crate::test_name_is(&CARD, "シャウトモンDX"),
            "printed name still matches"
        );
    }

    // DigiXros -3 with both materials → cost 13 − 6 = 7; [On Play] deletes a ≤8000 + silences another.
    #[test]
    fn digixros_then_on_play_deletes_and_silences() {
        let reg = Registry::new(vec![&CARD, &OMNI, &ZEIG, &OPP_BIG, &OPP_SMALL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT11-018".into()];
        g.players[0].battle.push(inst(1, &["T-OMNI"], false));
        g.players[0].battle.push(inst(2, &["T-ZEIG"], false));
        g.players[1].battle.push(inst(10, &["T-OB"], false)); // ≤8000 → deletable
        g.players[1].battle.push(inst(11, &["T-OS"], false)); // the can't-attack target
        let before = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::DigiXros {
            player: 0,
            hand_idx: 0,
            materials: vec![
                crate::XrosMaterialData::Battle(1),
                crate::XrosMaterialData::Battle(2),
            ],
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10])) // delete the ≤8000
                }
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&11) => {
                    e.answer_choice(Answer::Iids(vec![11])) // silence the other
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(before - c.memory, 7, "DigiXros -3 ×2: 13 − 6 = 7 paid");
        assert!(
            c.players[1].battle.iter().all(|i| i.iid != 10),
            "the ≤8000 opponent was deleted"
        );
        let mods = crate::collect_modifiers(c, &reg, 11);
        assert!(
            mods.contains(&Modifier::Restrict(Restriction::Attack)),
            "the other opponent can't attack"
        );
    }

    // [End of Attack]: opt in → delete self, gain 1 memory.
    #[test]
    fn end_of_attack_self_delete_gains_memory() {
        let reg = Registry::new(vec![&CARD, &OPP_SMALL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 0;
        g.next_iid = 30;
        // Shoutmon DX on the field, unsuspended, attacks a suspended opponent.
        g.players[0].battle.push(inst(1, &["BT11-018"], false));
        g.players[1].battle.push(inst(10, &["T-OS"], true));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // opt into the [EoA] self-delete
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().all(|i| i.iid != 1),
            "Shoutmon DX deleted itself"
        );
        assert_eq!(c.memory, 1, "gained 1 memory");
    }

    // §15-7-2: this Digimon can't be deleted by effects ⇒ the "by deleting this Digimon"
    // cost was not executed ⇒ NO memory is gained.
    #[test]
    fn an_undeletable_self_withholds_the_memory() {
        let reg = Registry::new(vec![&CARD, &OPP_SMALL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 0;
        g.next_iid = 30;
        let mut me = inst(1, &["BT11-018"], false);
        me.buffs_mut().push(Buff::rule(
            BuffKind::Immune(Immunity::DeletionByEffects),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(me);
        g.players[1].battle.push(inst(10, &["T-OS"], true));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(guard < 20, "decision loop did not settle");
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "the self-delete cost was blocked"
        );
        assert_eq!(
            c.memory, 0,
            "§15-7-2: the cost was not executed ⇒ no memory"
        );
    }

    static TAMER18: CardDef = CardDef {
        number: "T-TM18",
        name: "Tamermon18",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static DELETER18: CardDef = CardDef {
        number: "T-DEL18",
        name: "Deletermon18",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(1),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    // <Material Save 2>: WouldBeDeletedSelf — with both DigiXros materials underneath and a Tamer
    // in play, deleting this Digimon offers saving up to 2 materials under the Tamer.
    #[test]
    fn material_save_places_digixros_materials_under_tamer() {
        let reg = Registry::new(vec![&CARD, &OMNI, &ZEIG, &TAMER18, &DELETER18]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["T-OMNI", "T-ZEIG", "BT11-018"], false));
        g.players[0].battle.push(inst(2, &["T-TM18"], false));
        g.players[0].battle.push(inst(3, &["T-DEL18"], false));
        let mut e = Engine::new(g, &reg);
        let mut r =
            crate::cards::common::act_with_placement_order(&mut e, Action::ActivateMain { iid: 3 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseCards { .. } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices(vec![0, 1]),
                    )
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Number(options.len() as i32),
                    )
                }
                _ => {
                    let answer = crate::card_test_choices::first_complete_selection(
                        &e.decision().unwrap().kind,
                    );
                    crate::cards::common::resume_with_placement_order(&mut e, answer)
                }
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(!c.players[0].battle.iter().any(|i| i.iid == 1));
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("tamer");
        assert!(
            tamer.stack().iter().any(|x| x == "T-OMNI")
                && tamer.stack().iter().any(|x| x == "T-ZEIG"),
            "both DigiXros materials saved under the Tamer"
        );
    }
    // Synthetic deletion prohibition: the chosen victim survives and remains a legal
    // recipient of the following attack restriction.
    #[test]
    fn prevented_delete_still_offers_the_surviving_victim_for_restriction() {
        let reg = Registry::new(vec![&CARD, &OPP_SMALL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT11-018".into()];
        let mut foe = inst(10, &["T-OS"], false);
        foe.buffs_mut().push(Buff::rule(
            BuffKind::Immune(Immunity::DeletionByEffects),
            crate::DurationData::ThisTurn,
        ));
        g.players[1].battle.push(foe);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut picks = 0;
        for _ in 0..20 {
            if r != StepResult::AwaitDecision {
                break;
            }
            r = match e.decision().unwrap().kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(options, vec![10]);
                    picks += 1;
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(picks, 2);
        assert!(e.committed().players[1].battle.iter().any(|i| i.iid == 10));
        assert!(
            crate::collect_modifiers(e.committed(), &reg, 10)
                .contains(&Modifier::Restrict(Restriction::Attack))
        );
    }
}
