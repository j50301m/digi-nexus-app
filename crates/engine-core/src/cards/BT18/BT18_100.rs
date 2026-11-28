//! BT18-100 Gospel of the Fallen Angel（堕ちたる天使の福音） — Option / Purple / play cost 5 / [Seven Great Demon Lords].
//! Effect: [Main] Your Digimon in the breeding area may digivolve into [Lucemon] in your trash without
//!           paying the cost. Then, place this card in the battle area.
//!         [Main] ＜Delay＞
//!           ・By digivolving 1 of your Digimon with [Lucemon] in its name into a Digimon card with
//!             [Lucemon] in its name in the trash with the digivolution cost reduced by 3, trash 1 of
//!             your opponent's Option cards in the battle area.
//! Inherited: (none)
//! Security: [Security] Place this card in the battle area.
//! Q&A: Q3052 — "trash 1 Option card in your opponent's battle area" trashes an Option placed by a
//!   "place this card in the battle area" effect (a battle-area Option instance).

use crate::card_query::catalog::bt18_100 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt18_100::DELAY_GATE;
use crate::decision::prompt::catalog::bt18_100::DIGIV_SOURCE_PICK;
use crate::decision::prompt::catalog::bt18_100::DIGIV_TARGET_PICK;
use crate::decision::prompt::catalog::bt18_100::DIGIVOLVE_GATE;
use crate::decision::prompt::catalog::bt18_100::TRASH_OPT_PICK;

fn has_lucemon_in_name(d: &impl CardFacts) -> bool {
    d.matches_name(&query::PRINTED_1)
}

use crate::decision::prompt::catalog::bt18_100::BREED_DIGIV_GATE;
use crate::decision::prompt::catalog::bt18_100::BREED_DIGIV_PICK;

/// Step-1 candidate: a Digimon card named exactly [Lucemon] (bare bracket §2-3-1-2, alias-aware).
fn is_lucemon_exact(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon && query::PRINTED_2.matches(&d)
}

// Declining the breeding digivolution still places this Option.
fn main_on_use(ctx: &ActivationCtx) -> RunResult {
    let mut ops: Vec<Op> = Vec::new();
    breeding_digivolve_free_gated(
        ctx,
        &mut ops,
        &[Zone::Trash],
        is_lucemon_exact,
        &BREED_DIGIV_GATE,
        &BREED_DIGIV_PICK,
        &crate::effect_evolution::catalog::bt18_100::RESPECT,
    )?;
    // Step 2 — "Then, place this card in the battle area." (unconditional).
    ops.push(Op::PlaceThisOptionInBattle);
    Ok(Outcome::Sequence(ops))
}

// The Delay cost is independent of whether its following By can be paid.
const DELAY_MAIN_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(_self_iid) = ctx.self_iid.clone() else {
            return false;
        };

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::Delay,
        offer: CostOffer::Optional(&DELAY_GATE),
        payment: CostPlan::One(CostPart::TrashSelfOption),
        benefit: &DELAY_DIGIVOLVE_STAGES,
    }),
};

static DELAY_DIGIVOLVE_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&DIGIVOLVE_GATE),
    payment: CostPlan::One(CostPart::Digivolve {
        host: CostPlacementHost::Field {
            candidates: |ctx| {
                ctx.game
                    .battle(ctx.controller)
                    .filter(|inst| {
                        ctx.game
                            .live_top(ctx.registry, &inst.iid())
                            .is_some_and(|d| d.is_digimon() && has_lucemon_in_name(&d))
                    })
                    .map(|inst| inst.iid())
                    .collect()
            },
            prompt: &DIGIV_SOURCE_PICK,
            auto_single: false,
        },
        card: CostEvolutionCard::Trash(CostTrashCard {
            accept: |d| d.printed_card_type() == CardType::Digimon && has_lucemon_in_name(&d),
            prompt: &DIGIV_TARGET_PICK,
            auto_single: false,
        }),
        payment: &Payment::PrintedCost { discount: 3 },
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        let p = ctx.controller;
        // "trash 1 of your opponent's Option cards in the battle area" (Q3052 — a
        // placed-in-battle Option).
        let opp_options: Vec<Iid> = ctx
            .game
            .battle(1 - p)
            .filter(|i| ctx.game.is_battle_option(ctx.registry, &i.iid()))
            .map(|i| i.iid())
            .collect();
        if opp_options.is_empty() {
            return Ok(Outcome::Nothing);
        }
        let Some(opt) = ctx
            .pick_from_iids_prompt(opp_options, 1, 1, &TRASH_OPT_PICK)?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::TrashOptionInBattle {
            iid: opt,
        }]))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "BT18-100",
    name: "堕ちたる天使の福音",
    card_type: CardType::Option,
    colors: &[Color::Purple],
    play_cost: CardNumber::new(5),
    traits: &[crate::TypeTrait::SEVEN_GREAT_DEMON_LORDS],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-place",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Place this card in the battle area.",
                "【セキュリティ】このカードをバトルエリアに置く。",
                "【安全區】將這張卡片放置在戰鬥區。",
                "【安防】将此卡牌置于战斗区。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] Your Digimon in the breeding area may digivolve into [Lucemon] in your trash without paying the cost. Then, place this card in the battle area.",
                "【メイン】育成エリアの自分のデジモンをトラッシュの「ルーチェモン」にコストを支払わずに進化できる。その後、このカードをバトルエリアに置く。",
                "【主要】我方育成區數碼寶貝不需耗費消耗值即可進化成廢卡區中的「光明獸」。之後，將這張卡片放置在戰鬥區。",
                "【主要】可以不支付费用将我方养成区中的数码宝贝进化成废弃区中的“光明兽”。此后，将此卡牌置于战斗区。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] ＜Delay＞・By digivolving 1 of your Digimon with [Lucemon] in its name into a Digimon card with [Lucemon] in its name in the trash with the digivolution cost reduced by 3, trash 1 of your opponent's Option cards in the battle area.",
                "【メイン】≪ディレイ≫・名称に「ルーチェモン」を含む自分のデジモン1体をトラッシュの名称に「ルーチェモン」を含むデジモンカードに支払う進化コスト-3で進化させることで、バトルエリアの相手のオプションカード1枚を破棄する。",
                "【主要】《延遲》・我方1隻名稱包含「光明獸」的數碼寶貝耗費進化消耗值-3進化成廢卡區中名稱包含「光明獸」的數碼寶貝卡，並廢除對方1張戰鬥區的行動卡。",
                "【主要】《延迟》\n·可将我方1只名称中包含“光明兽”的数码宝贝以需支付的进化费用-3进化成废弃区中的名称中包含“光明兽”的数码宝贝卡牌，并丢弃对方战斗区中的1张选项卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_on_use(ctx),
        }),
        Effect::staged(
            When::Main,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &DELAY_MAIN_STAGES,
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::PlaceThisOptionInBattle])),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static LUCEMON6: CardDef = CardDef {
        number: "T-L6",
        name: "ルーチェモン：フォールダウンモード",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static LUCEMON7: CardDef = CardDef {
        number: "T-L7",
        name: "ルーチェモン：サタンモード",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(7),
        dp: CardNumber::new(16000),
        play_cost: CardNumber::new(16),
        digivolve: &[DigivolveReq {
            colors: &[Color::Purple],
            level: Some(6),
            cost: 6,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static OPP_OPTION: CardDef = CardDef {
        number: "T-OPT",
        name: "OppOption",
        card_type: CardType::Option,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn main_free_printed_trash_slot_preserves_option_tail_and_restores() {
        static SOURCE: CardDef = CardDef {
            number: "T-GOSPEL-BREED",
            name: "Breeding source",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            ..CardDef::EMPTY
        };
        static VALID: CardDef = CardDef {
            number: "T-GOSPEL-FREE",
            name: "ルーチェモン",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            digivolve: &[DigivolveReq {
                colors: &[Color::Purple],
                level: Some(3),
                cost: 11,
                ..DigivolveReq::EMPTY
            }],
            effects: &[Effect::new(
                When::WhenDigivolving,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::GainMemory {
                                player: ctx.controller,
                                delta: 7,
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        static BAD: CardDef = CardDef {
            number: "T-GOSPEL-MISMATCH",
            name: "ルーチェモン",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            digivolve: &[DigivolveReq {
                colors: &[Color::Blue],
                level: Some(3),
                cost: 0,
                ..DigivolveReq::EMPTY
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SOURCE, &VALID, &BAD, &LUCEMON6]);
        for accept in [false, true] {
            let mut g = Game::new();
            g.phase = Phase::Main;
            g.turn_count = 8;
            g.memory = 5;
            g.next_iid = 40;
            g.next_digivolve_discount = 4;
            g.players[0].battle.push(inst(1, &[LUCEMON6.number]));
            g.players[0].breeding.push(inst(9, &[SOURCE.number]));
            g.players[0].hand = vec![CARD.number.into()];
            g.players[0].trash = vec![BAD.number.into(), VALID.number.into()];
            g.players[0].deck = vec![SOURCE.number.into(); 3];
            let mut e = Engine::new(g, &reg);
            assert_eq!(
                e.act(Action::UseOption {
                    player: 0,
                    hand_idx: 0
                }),
                StepResult::AwaitDecision
            );
            assert_eq!(
                e.decision().unwrap().prompt.processing_label.as_ref().or(e
                    .decision()
                    .unwrap()
                    .prompt
                    .label
                    .as_ref()),
                Some(BREED_DIGIV_GATE.text())
            );
            e = Engine::restore(e.snapshot(), &reg);
            assert_eq!(
                e.decision().unwrap().prompt.label.as_ref(),
                Some(BREED_DIGIV_PICK.text())
            );
            match e.decision().unwrap().kind.selection_kind() {
                DecisionKind::ChooseCards { options, .. } => assert_eq!(options, &[VALID.number]),
                other => panic!("unexpected decision {other:?}"),
            }
            let answer = if accept {
                Answer::Indices(vec![0])
            } else {
                Answer::Bool(false)
            };
            assert_eq!(e.answer_choice(answer), StepResult::Idle);
            let g = e.committed();
            assert_eq!(g.players[0].breeding[0].iid, 9);
            assert_eq!(
                g.players[0].breeding[0].stack_top().unwrap(),
                if accept { VALID.number } else { SOURCE.number }
            );
            assert_eq!(
                g.players[0]
                    .trash
                    .iter()
                    .any(|card| card.number() == VALID.number),
                !accept
            );
            assert!(
                g.players[0]
                    .trash
                    .iter()
                    .any(|card| card.number() == BAD.number)
            );
            assert!(
                g.players[0]
                    .battle
                    .iter()
                    .any(|i| i.stack_top().map(String::as_str) == Some(CARD.number))
            );
            assert_eq!(
                g.memory, 0,
                "native Option cost paid; breeding digivolution pays nothing and cannot trigger"
            );
            assert_eq!(
                g.next_digivolve_discount, 4,
                "a waiver does not spend a price discount"
            );
        }
    }

    // Without a breeding source, the independent placement still happens.
    #[test]
    fn main_places_option_in_battle() {
        let reg = Registry::new(vec![&CARD, &LUCEMON6]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT18-100".into()];
        // A Purple controller Digimon meets the Option's §4-22 colour requirement.
        g.players[0].battle.push(inst(1, &["T-L6"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT18-100")),
            "the Option was placed in the battle area"
        );
    }

    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Attackmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    // effect[2] [Security]: places this card in the battle area.
    #[test]
    fn security_places_option_in_battle() {
        let reg = Registry::new(vec![&CARD, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, &["T-ATK"]));
        g.players[0].security = vec!["BT18-100".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT18-100")),
            "the Option was placed in the battle area from security"
        );
    }

    // In-battle [Main]＜Delay＞: digivolve a battle Lucemon: Chaos Mode into a trash Lucemon: Satan Mode
    // (reqs met, cost −3 = 6−3 = 3 paid), then trash an opponent battle-area Option.
    #[test]
    fn delay_digivolves_lucemon_and_trashes_opp_option() {
        let reg = Registry::new(vec![&CARD, &LUCEMON6, &LUCEMON7, &OPP_OPTION]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 6;
        g.next_iid = 30;
        // The placed Option (entered a PRIOR turn so the §16-17 same-turn lock is clear).
        let mut opt = inst(1, &["BT18-100"]).with_effect_placement();
        opt.entered_turn = 6;
        opt.played_this_turn = false;
        g.players[0].battle.push(opt);
        // A battle Lucemon: Chaos Mode (the digivolve source).
        g.players[0].battle.push(inst(2, &["T-L6"]));
        // Lucemon: Satan Mode in the trash (the [Lucemon]-name target; line = Purple Lv.6 cost 6).
        g.players[0].trash = vec!["T-L7".into()];
        g.players[0].deck = vec!["T-L6".into()];
        // An opponent battle-area Option to trash.
        g.players[1]
            .battle
            .push(inst(20, &["T-OPT"]).with_effect_placement());
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&2) => {
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&20) => {
                    e.answer_choice(Answer::Iids(vec![20]))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                // Use the default pending order, retaining each gate.
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(crate::card_test_choices::first_complete_selection(
                    &e.decision().unwrap().kind,
                )),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            e.game().memory,
            3,
            "the actual normal price is 6 minus this effect's 3"
        );
        assert_eq!(e.game().players[0].hand, vec![LUCEMON6.number.to_string()]);
        assert!(e.game().players[0].deck.is_empty());
        let c = e.committed();
        // The source digivolved into Lucemon: Satan Mode.
        let src = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("source");
        assert_eq!(
            src.stack_top().map(String::as_str),
            Some("T-L7"),
            "battle Lucemon digivolved into the trash Lucemon: Satan Mode"
        );
        // The placed Gospel Option was trashed (the §16-17 ＜Delay＞ cost).
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Gospel trashed (＜Delay＞ cost)"
        );
        // The opponent's battle-area Option was trashed.
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 20),
            "opponent battle Option trashed (Q3052)"
        );
    }

    // The outer Delay remains payable without any inner digivolution candidate.
    #[test]
    fn delay_without_a_lucemon_still_pays_its_outer_cost() {
        let reg = Registry::new(vec![&CARD, &LUCEMON6, &LUCEMON7]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["BT18-100"]).with_effect_placement());
        g.players[0].battle.push(inst(2, &["T-L6"]));
        assert!(
            crate::legal_actions(&g, &reg)
                .expect("board query settles")
                .iter()
                .any(|a| matches!(a, Action::ActivateMain { iid: 1 }))
        );
        let mut e = Engine::new(g.clone(), &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle);
        assert!(!e.game().players[0].battle.iter().any(|i| i.iid == 1));
        assert_eq!(e.game().players[0].trash, vec![CARD.number.to_string()]);
        assert_eq!(e.game().memory, 5);
        assert_eq!(
            e.game().players[0].battle[0].stack(),
            &[LUCEMON6.number.to_string()]
        );
        g.players[0].trash = vec!["T-L7".into()];
        assert!(
            crate::legal_actions(&g, &reg)
                .expect("board query settles")
                .iter()
                .any(|a| matches!(a, Action::ActivateMain { iid: 1 }))
        );
    }

    // §15-7-4: declining the ＜Delay＞ gate trashes nothing and digivolves nothing.
    #[test]
    fn declining_the_delay_gate_pays_nothing() {
        let reg = Registry::new(vec![&CARD, &LUCEMON6, &LUCEMON7, &OPP_OPTION]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 6;
        g.next_iid = 30;
        let mut opt = inst(1, &["BT18-100"]).with_effect_placement();
        opt.entered_turn = 6;
        opt.played_this_turn = false;
        g.players[0].battle.push(opt);
        g.players[0].battle.push(inst(2, &["T-L6"]));
        g.players[0].trash = vec!["T-L7".into()];
        g.players[1]
            .battle
            .push(inst(20, &["T-OPT"]).with_effect_placement());
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "the Option is still in the battle area"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .and_then(|i| i.stack_top().map(String::as_str)),
            Some("T-L6"),
            "nothing digivolved"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 20),
            "the opponent's Option was not trashed"
        );
        assert!(
            crate::legal_actions(c, &reg)
                .expect("board query settles")
                .contains(&Action::ActivateMain { iid: 1 }),
            "declining is not an activation — the ＜Delay＞ is still declarable"
        );
    }
    #[test]
    fn inner_decline_keeps_the_paid_delay_and_does_not_spend_its_discount() {
        let reg = Registry::new(vec![&CARD, &LUCEMON6, &LUCEMON7, &OPP_OPTION]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 6;
        g.players[0].battle = vec![
            inst(1, &[CARD.number]).with_effect_placement(),
            inst(2, &[LUCEMON6.number]),
        ];
        g.players[0].trash = vec![LUCEMON7.number.into()];
        g.players[0].deck = vec![LUCEMON6.number.into()];
        g.players[1]
            .battle
            .push(inst(20, &[OPP_OPTION.number]).with_effect_placement());
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Bool(true)),
            StepResult::AwaitDecision
        );
        assert!(!e.game().players[0].battle.iter().any(|i| i.iid == 1));
        assert_eq!(
            e.game().players[0].trash,
            vec![LUCEMON7.number.to_string(), CARD.number.to_string()]
        );
        assert_eq!(
            e.decision().unwrap().prompt.source.as_deref(),
            Some(CARD.number)
        );
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle);
        assert_eq!(e.game().memory, 6);
        assert_eq!(
            e.game().players[0].battle[0].stack(),
            &[LUCEMON6.number.to_string()]
        );
        assert_eq!(e.game().players[0].deck.len(), 1);
        assert!(e.game().players[1].battle.iter().any(|i| i.iid == 20));
        assert!(e.game().players[0].hand.is_empty());
    }
}
