//! EX4-070 Tarnished Hero（汚れた英雄） — Option / Purple / play cost 3.
//! [Effect]
//!   While you have a green Digimon or Tamer in play, you may use this card without meeting its color
//!     requirements.
//!   [Main] Delete 1 of your opponent's level 3 Digimon. Then place this card in your battle area.
//!   [Main] ＜Delay＞ (After this card is placed, by trashing it the next turn or later, activate the
//!     effect below.)
//!   ・Your opponent may trash 1 Option card in their hand. If they do not trash a card, gain 2 memory.
//! [Security] [Security] Place this card in its owner's battle area.
//! Q&A: Q3513 — with no opponent Lv.3 Digimon, you may STILL place this card. Q3514 — if the
//!   opponent does not trash an Option, YOU (the controller) gain 2 memory.
//!
//! - effect[2] `[Security]`: place this card in the battle area.
//!
//! References: §16-17.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex4_070::DELETE_PICK;
use crate::decision::prompt::catalog::ex4_070::OPP_TRASH;

fn green_digimon_or_tamer(d: &FieldCard<'_>) -> bool {
    (d.is_digimon() || d.is_tamer()) && d.has_color(Color::Green)
}

fn waiver(pctx: &PersistentCtx) -> bool {
    controls_field_card(pctx.game, pctx.registry, pctx.controller, |d| {
        green_digimon_or_tamer(d)
    })
}

fn main_delete_then_place(ctx: &Ctx) -> RunResult {
    let mut ops: Vec<Op> = Vec::new();
    if let Some(iid) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().min_level(3).max_level(3),
        false,
        &DELETE_PICK,
    )? {
        ops.push(Op::Delete { iid });
    }
    ops.push(Op::PlaceThisOptionInBattle);
    Ok(Outcome::Sequence(ops))
}

use crate::decision::prompt::catalog::ex4_070::DELAY_GATE;

const DELAY_PAYLOAD_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(_me) = ctx.self_iid.clone() else {
            return false;
        };

        // §15-7-4: paying the ＜Delay＞ trash is the player's choice — the gate is the run's first
        // question.

        // §16-17: trashing this Option is the ＜Delay＞ activation cost.
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::Delay,
        offer: CostOffer::Optional(&DELAY_GATE),
        payment: CostPlan::One(CostPart::TrashSelfOption),
        benefit: &EffectStage::Process(|ctx, _| {
            let opp = 1 - ctx.controller;

            let chosen = ctx.optional_hand_trash_pick(opp, &[CardType::Option], &OPP_TRASH)?;
            let Some(idx) = chosen else {
                return Ok(Outcome::Sequence(vec![Op::GainMemory {
                    player: ctx.controller,
                    delta: 2,
                }]));
            };
            Ok(Outcome::then_sequence(
                vec![Op::TrashFromHand {
                    player: opp,
                    indices: vec![idx],
                }],
                |ctx, applied| {
                    if applied.count(0) == 0 {
                        Ok(Outcome::Sequence(vec![Op::GainMemory {
                            player: ctx.controller,
                            delta: 2,
                        }]))
                    } else {
                        Ok(Outcome::Nothing)
                    }
                },
            ))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "EX4-070",
    name: "汚れた英雄",
    card_type: CardType::Option,
    colors: &[Color::Purple],
    play_cost: CardNumber::new(3),
    color_waiver: Some(waiver),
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
                "[Security] Place this card in its owner's battle area.",
                "【セキュリティ】このカードをバトルエリアに置く。",
                "【安全區】將此卡片放置在戰鬥區。",
                "【安防】此卡牌置于战斗区。",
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
                "[Main] Delete 1 of your opponent's level 3 Digimon. Then place this card in your battle area.",
                "【メイン】Lv.3の相手のデジモン1体を消滅させる。その後、このカードをバトルエリアに置く。",
                "【主要】消滅對方1隻Lv.3的數碼寶貝。之後，將此卡片放置在戰鬥區。",
                "【主要】消灭对方1只Lv.3的数码宝贝。此后，此卡牌置于战斗区。",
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
                "[Main] ＜Delay＞ (After this card is placed, by trashing it the next turn or later, activate the effect below.) ・Your opponent may trash 1 Option card in their hand. If they do not trash a card, gain 2 memory.",
                "【メイン】≪ディレイ≫（置いた次のターン以降にこのカードを破棄することで、効果を発揮する）・相手は相手の手札からオプションカード1枚を選んで破棄できる。破棄しなかったなら、メモリー+2。",
                "【主要】《延遲》（在放置後的下一個回合之後廢除此張卡片，即可發揮的效果）・對方可從對方手牌中選擇並廢除1張行動卡。若沒有廢除卡片，記憶體+2。",
                "【主要】《延迟》（在放置的下个回合或之后，可丢弃此卡牌，并发动效果）\n・对方可以选择其手牌中的1张选项卡牌丢弃。若没有丢弃，则我方内存值+2。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_delete_then_place(ctx),
        }),
        Effect::staged(
            When::Main,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &DELAY_PAYLOAD_STAGES,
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

    static GREEN_TAMER: CardDef = CardDef {
        number: "T-GTAM",
        name: "GreenTamer",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP3: CardDef = CardDef {
        number: "T-O3",
        name: "Opp3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static SOME_OPTION: CardDef = CardDef {
        number: "T-OPT",
        name: "SomeOption",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    // On-use [Main]: delete an opponent Lv.3, then place this Option in the battle area (waiver via
    // a green Tamer, so the purple card is usable on a non-purple board).
    // [Security] (effect index 2): the checked Option is PLACED in the battle area instead of
    // resolving its [Main] body.
    #[test]
    fn security_places_the_option_in_battle() {
        let reg = Registry::new(vec![&CARD, &GREEN_TAMER, &OPP3, &SOME_OPTION]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -5; // P0-VIEW axis: player 1 acts → negative
        g.next_iid = 60;
        g.players[1].battle.push(inst(9, "T-O3"));
        g.players[1].deck = vec!["T-O3".into(); 3];
        g.players[0].security = vec![SecCard::down("EX4-070".into())];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 9,
                target: crate::AttackTargetData::Player,
            },
            &[],
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("EX4-070")),
            "the checked Option was placed in the battle area"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "EX4-070"),
            "…placed, not trashed"
        );
    }

    #[test]
    fn use_deletes_lv3_and_places() {
        let reg = Registry::new(vec![&CARD, &GREEN_TAMER, &OPP3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].hand = vec!["EX4-070".into()];
        g.players[0].battle.push(inst(1, "T-GTAM")); // green Tamer → waiver
        g.players[1].battle.push(inst(10, "T-O3"));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![10]));
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the Lv.3 was deleted"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("EX4-070")),
            "the Option was placed in the battle area"
        );
    }

    // Regression: the waiver's "a green Digimon or Tamer in play" is the card's CURRENT
    // colour. A printed-red Tamer an effect made green (§2-2 gained colour, Q1728) IS green — the
    // purple Option is usable with no purple source at all. (The printed read answered "red": no
    // waiver, unusable.)
    #[test]
    fn color_waived_by_a_tamer_that_is_green_only_by_effect() {
        static RED_TAMER: CardDef = CardDef {
            number: "T-RTAM",
            name: "RedTamer",
            card_type: CardType::Tamer,
            colors: &[Color::Red],
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &RED_TAMER, &OPP3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].hand = vec!["EX4-070".into()];
        let mut tamer = inst(1, "T-RTAM"); // printed RED
        tamer.buffs_mut().push(Buff::rule(
            BuffKind::AddColor(Color::Green),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(tamer);
        g.players[1].battle.push(inst(10, "T-O3"));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::UseOption {
                player: 0,
                hand_idx: 0,
            },
            &[Answer::Iids(vec![10])],
        );
        assert!(
            !e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "the Tamer is green NOW ⇒ the waiver admits the use ⇒ the Lv.3 was deleted"
        );
    }

    // ＜Delay＞ (from a prior turn): opponent has no Option → the controller gains 2 memory (Q3514).
    #[test]
    fn delay_no_option_gains_two_memory() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 1;
        g.next_iid = 20;
        let mut opt = inst(1, "EX4-070").with_effect_placement();
        opt.entered_turn = 2; // placed a prior turn (§16-17 lock cleared)
        g.players[0].battle.push(opt);
        // p1 has no Option in hand → they can't trash one.
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone()
            {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // the ＜Delay＞ gate
                _ => e.answer_choice(Answer::Indices(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the Option was trashed (the cost)"
        );
        assert_eq!(c.memory, 3, "gained 2 memory (opponent trashed no Option)");
    }

    // ＜Delay＞: opponent trashes an Option → no memory gain.
    #[test]
    fn delay_opponent_trashes_option_no_memory() {
        let reg = Registry::new(vec![&CARD, &SOME_OPTION]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 1;
        g.next_iid = 20;
        let mut opt = inst(1, "EX4-070").with_effect_placement();
        opt.entered_turn = 2;
        g.players[0].battle.push(opt);
        g.players[1].hand = vec!["T-OPT".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone()
            {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // the ＜Delay＞ gate
                _ => e.answer_choice(Answer::Indices(vec![0])), // opponent trashes their Option
            };
        }
        let c = e.committed();
        assert!(
            c.players[1].trash.iter().any(|x| x == "T-OPT"),
            "the opponent trashed their Option"
        );
        assert_eq!(c.memory, 1, "no memory gain (an Option was trashed)");
    }

    // The discriminating branch: the opponent picks a NON-Option out of a hand that also holds an
    // Option. The effect reads what they NAMED (§3-1-2-2-1 — their hand is not readable), so
    // nothing is trashed and the controller still gains 2.
    #[test]
    fn a_wrong_type_pick_trashes_nothing_and_still_gains() {
        let reg = Registry::new(vec![&CARD, &SOME_OPTION, &OPP3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 1;
        g.next_iid = 20;
        let mut opt = inst(1, "EX4-070").with_effect_placement();
        opt.entered_turn = 2;
        g.players[0].battle.push(opt);
        g.players[1].hand = vec!["T-O3".into(), "T-OPT".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone()
            {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // the ＜Delay＞ gate
                _ => e.answer_choice(Answer::Indices(vec![0])), // the Digimon, not the Option
            };
        }
        let c = e.committed();
        assert!(c.players[1].trash.is_empty(), "nothing was trashed");
        assert_eq!(c.memory, 3, "gained 2 memory (no Option trashed)");
    }

    // §15-7-4: declining the gate leaves the Option in the battle area and pays nothing.
    #[test]
    fn declining_the_delay_gate_pays_nothing() {
        let reg = Registry::new(vec![&CARD, &SOME_OPTION]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 1;
        g.next_iid = 20;
        let mut opt = inst(1, "EX4-070").with_effect_placement();
        opt.entered_turn = 2;
        g.players[0].battle.push(opt);
        g.players[1].hand = vec!["T-OPT".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle); // decline the gate
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "the Option stayed in the battle area"
        );
        assert!(
            c.players[1].trash.is_empty(),
            "the opponent was never asked"
        );
        assert_eq!(c.memory, 1, "no memory gained");
        assert!(
            legal_actions(c, &reg)
                .expect("board query settles")
                .contains(&Action::ActivateMain { iid: 1 }),
            "declining is not an activation — the ＜Delay＞ can still be declared"
        );
    }
}
