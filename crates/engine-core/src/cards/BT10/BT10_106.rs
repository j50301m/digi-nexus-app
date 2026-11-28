//! BT10-106 Justice Kick（ジャスティスキック） — Black Option, play cost 12.
//! Effect: When you would use this card, reduce its cost by 1 for each Tamer you have in play.
//!         [Main] You may play 1 Digimon card with [Justimon] in its name from your hand without
//!         paying its play cost. If you do, delete 1 of your opponent's Digimon with a play cost less
//!         than or equal to the Digimon you played.
//! Inherited: (none)
//! Security: [Security] You may play 1 black Tamer card from your hand without paying its play cost.
//!           Then, add this card to its owner's hand.
//!
//! Whole-card ownership. Boxes:

use crate::card_query::catalog::bt10_106 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt10_106::DELETE_PICK;
use crate::decision::prompt::catalog::bt10_106::PLAY_JUSTIMON_GATE;
use crate::decision::prompt::catalog::bt10_106::PLAY_JUSTIMON_PICK;

/// `play_cost_mods`: −1 for each Tamer the controller has in play (a count-scaled reduction).
fn cost_reduction(pctx: &PersistentCtx) -> i32 {
    pctx.game
        .battle(pctx.controller)
        .filter(|inst| {
            top_card_def(pctx.game, pctx.registry, inst.iid()).is_some_and(|d| d.is_tamer())
        })
        .count() as i32
}

/// "a Digimon card with [Justimon] in its name" (alias-aware).
fn justimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon && query::NAME_CONTAINS_1.matches(&d)
}

fn main_justice(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    // Choose the incoming card; its actual field cost is read only after it enters.
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter_map(|(i, c)| {
            ctx.registry
                .get(c)
                .filter(|d| justimon(*d))
                .map(|_| (i, c.clone()))
        })
        .collect();
    // Optional "you may play 1": gate, then a mandatory labeled pick (candidate-empty → skip).
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY_JUSTIMON_GATE, |ctx| {
        let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
        let Some(&j) = ctx
            .for_play(
                ctx.controller,
                CardZone::Hand,
                ctx.pick_from_cards_prompt(opts, 1, 1, &PLAY_JUSTIMON_PICK),
            )?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some((hand_index, _)) = cands.get(j).cloned() else {
            return Ok(Outcome::Nothing);
        };
        let first = vec![Op::PlayCardFromZone {
            player: p,
            zone: Zone::Hand,
            index: hand_index,
            payment: Payment::WithoutPaying,
            trigger_on_play: true,
            then_grant: None,
            enters_suspended: false,
        }];
        Ok(Outcome::then_sequence(first, |ctx, applied| {
            let Some(iid) = applied.played().first().cloned() else {
                return Ok(Outcome::Nothing);
            };
            // Missing cost is not zero (ruling 57); neither choosing nor a failed play establishes it.
            let cap = ctx.game.effective_play_cost(ctx.registry, &iid);
            if !cap.exists() {
                return Ok(Outcome::Nothing);
            }
            if let Some(iid) = ctx.pick_digimon_prompt(
                Filter::opponent_digimon().max_play_cost(cap),
                false,
                &DELETE_PICK,
            )? {
                Ok(Outcome::Sequence(vec![Op::Delete { iid }]))
            } else {
                Ok(Outcome::Nothing)
            }
        }))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

fn security_play_tamer(ctx: &Ctx) -> RunResult {
    let first = pick_free_play_from_zones_step(ctx, &[Zone::Hand], |d| {
        d.printed_card_type() == CardType::Tamer && d.printed_colors().contains(&Color::Black)
    })?;
    if let Some(play) = first {
        Ok(Outcome::then_sequence(vec![play], |_, _| {
            Ok(Outcome::Sequence(vec![Op::ReturnThisSecurityCard]))
        }))
    } else {
        Ok(Outcome::Sequence(vec![Op::ReturnThisSecurityCard]))
    }
}

pub static CARD: CardDef = CardDef {
    number: "BT10-106",
    name: "ジャスティスキック",
    card_type: CardType::Option,
    colors: &[Color::Black],
    play_cost: CardNumber::new(12),
    play_cost_mods: &[PlayCostMod {
        reduction: cost_reduction,
    }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-1",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] You may play 1 black Tamer card from your hand without paying its play cost. Then, add this card to its owner's hand.",
                "【セキュリティ】自分の手札から、黒のテイマーカード1枚をコストを支払わずに登場できる。その後、このカードを手札に加える。",
                "【安全區】從我方手牌中，1張黑色馴獸師卡不需耗費消耗值即可登場。之後，將這張卡片加入手牌。",
                "【安防】可以从我方的手牌中，不支付费用登场1张黑色驯兽师卡牌。此后，此卡牌加入手牌。",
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
                "[Main] You may play 1 Digimon card with [Justimon] in its name from your hand without paying its play cost. If you do, delete 1 of your opponent's Digimon with a play cost less than or equal to the Digimon you played.",
                "【メイン】自分の手札から、名称に「ジャスティモン」を含むデジモンカード1枚をコストを支払わずに登場できる。そうしたとき、登場したデジモンの登場コスト以下の相手のデジモン1体を消滅させる。",
                "【主要】從我方手牌中，1張名稱包含「裁決獸」的數碼寶貝卡不需耗費消耗值即可登場。同時，消滅對方1隻登場消耗值低於登場數碼寶貝的數碼寶貝。",
                "【主要】可以从我方的手牌中，不支付费用登场1张名称中包含“正义兽”的数码宝贝卡牌。那样做时，消灭对方1只登场费用不高于所登场数码宝贝的数码宝贝。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_justice(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_play_tamer(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static TAMER: CardDef = CardDef {
        number: "T-TAM",
        name: "BlackTamer",
        card_type: CardType::Tamer,
        colors: &[Color::Black],
        ..CardDef::EMPTY
    };
    // A [Justimon] Digimon, play cost 6 (the delete cap source).
    static JUSTIMON: CardDef = CardDef {
        number: "T-JUST",
        name: "ジャスティモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static FOE6: CardDef = CardDef {
        number: "T-F6",
        name: "Foe6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static FOE7: CardDef = CardDef {
        number: "T-F7",
        name: "Foe7mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static BLK: CardDef = CardDef {
        number: "T-BLK",
        name: "Blackmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    // play_cost_mods: −1 for each Tamer in play.
    #[test]
    fn cost_reduced_per_tamer() {
        let reg = Registry::new(vec![&CARD, &TAMER]);
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, "T-TAM"));
        g.players[0].battle.push(inst(2, "T-TAM"));
        g.players[0].battle.push(inst(3, "T-TAM"));
        let pctx = PersistentCtx::test_unbudgeted(&g, &reg, crate::Iid::MAX, 0);
        assert_eq!(cost_reduction(&pctx), 3, "−1 per Tamer (3 Tamers → −3)");
    }

    // [Main]: play a [Justimon] (cost 6) free, then delete an opponent ≤6-cost Digimon (the cost-7 is
    // out of reach).
    #[test]
    fn main_plays_justimon_then_deletes_le_cost() {
        let reg = Registry::new(vec![&CARD, &TAMER, &JUSTIMON, &FOE6, &FOE7]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 100;
        g.players[0].hand = vec!["BT10-106".into(), "T-JUST".into()];
        g.players[0].battle.push(inst(1, "T-TAM")); // a Tamer (colour: option is black anyway)
        g.players[1].battle.push(inst(10, "T-F6")); // cost 6 → deletable
        g.players[1].battle.push(inst(11, "T-F7")); // cost 7 → not
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // the Justimon
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        e.game().players[0].battle.iter().any(|i| i
                            .stack()
                            .last()
                            .map(String::as_str)
                            == Some(JUSTIMON.number)),
                        "play before delete question"
                    );
                    assert!(
                        options.contains(&10) && !options.contains(&11),
                        "≤6 cost only"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-JUST")),
            "Justimon played free"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "≤6-cost opponent deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "cost-7 untouched"
        );
    }

    // [Main]: declining the play means no delete ("if you do").
    #[test]
    fn main_no_delete_when_play_declined() {
        let reg = Registry::new(vec![&CARD, &TAMER, &JUSTIMON, &FOE6]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 100;
        g.players[0].hand = vec!["BT10-106".into(), "T-JUST".into()];
        g.players[0].battle.push(inst(1, "T-TAM"));
        g.players[1].battle.push(inst(10, "T-F6"));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            if e.decision()
                .is_some_and(|d| matches!(d.kind, DecisionKind::Optional { .. }))
                && (true)
            {
                r = e.resume(Answer::Optional(None));
                continue;
            }
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)), // decline the play
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "no delete without a play"
        );
    }

    // [Security]: play a black Tamer free, then add this card to the owner's hand.
    #[test]
    fn security_plays_black_tamer_and_returns_self() {
        for accept in [true, false] {
            let reg = Registry::new(vec![&CARD, &TAMER, &BLK]);
            let mut g = Game::new();
            g.turn = 1;
            g.phase = Phase::Main;
            g.turn_count = 3;
            g.memory = 0;
            g.next_iid = 100;
            g.players[1].battle.push(inst(1, "T-BLK")); // p1 attacker
            g.players[0].security = vec!["BT10-106".into()];
            g.players[0].hand = vec!["T-TAM".into()]; // a black Tamer for p0 to play
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            });
            let mut guard = 0;
            while r == StepResult::AwaitDecision && guard < 30 {
                guard += 1;
                let kind = e
                    .decision()
                    .expect("decision")
                    .kind
                    .selection_kind()
                    .clone();
                r = match kind {
                    DecisionKind::YesNo | DecisionKind::Confirm => {
                        e.answer_choice(Answer::Bool(true))
                    }
                    DecisionKind::ChooseCards { min: 0, .. } => {
                        e.answer_choice(Answer::Indices(if accept { vec![0] } else { vec![] }))
                    }
                    DecisionKind::ChoosePendingEffect { options } => {
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    _ => e.answer_choice(Answer::Bool(false)),
                };
            }
            assert_eq!(r, StepResult::Idle);
            let c = e.committed();
            assert_eq!(
                c.players[0]
                    .battle
                    .iter()
                    .any(|i| i.stack_top().map(String::as_str) == Some("T-TAM")),
                accept,
                "black Tamer is played only on Yes"
            );
            assert!(
                c.players[0].hand.iter().any(|x| x == "BT10-106"),
                "the Option was added to the owner's hand"
            );
        }
    }

    #[test]
    fn prohibited_play_does_not_offer_deletion() {
        let reg = Registry::new(vec![&CARD, &TAMER, &JUSTIMON, &FOE6]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.players[0].hand = vec![CARD.number.into(), JUSTIMON.number.into()];
        g.players[0].battle.push(inst(1, TAMER.number));
        g.players[1].battle.push(inst(10, FOE6.number));
        g.cant_play_digimon_by_effect = Some(0);
        let action = Action::UseOption {
            player: 0,
            hand_idx: 0,
        };
        assert!(
            crate::legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&action)
        );
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(action), StepResult::AwaitDecision);

        assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle);
        assert_eq!(
            e.committed().players[0].hand,
            vec![JUSTIMON.number.to_string()]
        );
        assert!(e.committed().players[1].battle.iter().any(|i| i.iid == 10));
    }
}
