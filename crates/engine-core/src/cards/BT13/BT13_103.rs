//! BT13-103 Akihiro Kurata（倉田明宏）.

use crate::card_query::catalog::bt13_103 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt13_103::DELETE_PICK;
use crate::decision::prompt::catalog::bt13_103::PLACE_GATE;
use crate::decision::prompt::catalog::bt13_103::PLACE_HOST_PICK;
use crate::decision::prompt::catalog::bt13_103::REDUCE_GATE;
use crate::decision::prompt::catalog::bt13_103::REDUCE_PICK;

/// "a card with [Belphemon] in its name" being played BY YOU (the would-be-played card identity).
fn would_be_played_belphemon(ctx: &Ctx) -> bool {
    own_play_matches(ctx, None, |d| query::PRINTED_1.matches(&d))
}

static WHEN_BELPHEMON_PLAYED_REDUCE_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.game.turn() != ctx.controller || !would_be_played_belphemon(ctx) {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&REDUCE_GATE),
        payment: CostPlan::One(CostPart::DeleteField {
            may_decline: false,
            candidates: |ctx| {
                ctx.all_digimons(Filter::your_digimon())
                    .into_iter()
                    .filter(|iid| ctx.matches_name(iid, &query::NAME_CONTAINS_1))
                    .collect()
            },
            prompt: &REDUCE_PICK,
            read: Some(DeletedFactKind::PlayCost),
        }),
        benefit: &EffectStage::Process(|_ctx, input| {
            let Some(paid) = input.paid() else {
                return Ok(Outcome::Nothing);
            };
            let applied = paid.applied();
            let Some(iid) = applied.deleted_iids().next() else {
                return Ok(Outcome::Nothing);
            };

            // No play cost supplies no reduction amount (Q3796 analogy).
            let cost = applied.deleted_play_cost(iid);
            if !cost.exists() {
                return Ok(Outcome::Nothing);
            }
            Ok(Outcome::reduce_play_cost_amount(cost))
        }),
    }),
};

static DRAW_PLACE_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| ctx.game.turn() != ctx.controller && ctx.self_iid.clone().is_some(),
    then: &EffectStage::Then {
        run: |ctx, _| {
            Ok(vec![Op::Draw {
                player: ctx.controller,
                n: 1,
            }])
        },
        next: &EffectStage::Then {
            run: |ctx, _| trash_one_in_hand(ctx),
            next: &EffectStage::By(CostClause {
                clause: CostClauseId::By(0),
                offer: CostOffer::Optional(&PLACE_GATE),
                payment: CostPlan::One(CostPart::PlaceSelfUnderDigimon {
                    accept: |d| d.matches_name(&query::PRINTED_1),
                    prompt: &PLACE_HOST_PICK,
                }),
                benefit: &EffectStage::Process(|ctx, _| {
                    // §15-7-2: once the cost is paid, delete an opponent Lv.6 (optional pick by
                    // candidate presence; mandatory once a target exists).
                    let Some(target) = ctx.pick_digimon_prompt(
                        Filter::opponent_digimon().min_level(6).max_level(6),
                        false,
                        &DELETE_PICK,
                    )?
                    else {
                        return Ok(Outcome::Nothing);
                    };
                    Ok(Outcome::Sequence(vec![Op::Delete { iid: target }]))
                }),
            }),
        },
    },
};

pub static CARD: CardDef = CardDef {
    number: "BT13-103",
    name: "倉田明宏",
    card_type: CardType::Tamer,
    colors: &[Color::Purple],
    play_cost: CardNumber::new(3),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-play",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Play this card without paying the cost.",
                "【セキュリティ】このカードをコストを支払わずに登場させる。",
                "【安全區】不需耗費消耗值即可登場。",
                "【安防】不支付费用登场此卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Opponent’s Turn][Once Per Turn]",
                "【相手のターン終了時】[ターンに1回]",
                "【對方回合結束時】［每回合1次］",
                "【对方的回合结束时】［每回合1次］",
            )),
            text: PromptText::new(
                "[End of Opponent’s Turn][Once Per Turn] ＜Draw 1＞ and trash 1 card in your hand. Then, by placing this Tamer as the bottom digivolution card of 1 of your Digimon with [Belphemon] in its name, delete 1 of your opponent's level 6 Digimon.",
                "【相手のターン終了時】[ターンに1回]≪1ドロー≫し、自分の手札を1枚破棄する。その後、このテイマーを名称に「ベルフェモン」を含む自分のデジモン1体の進化元の下に置くことで、Lv.6の相手のデジモン1体を消滅させる。",
                "【對方回合結束時】［每回合1次］《1抽》，並廢除我方手牌1張。之後，將此馴獸師放置到我方1隻名稱包含「貝爾菲獸」的數碼寶貝的進化元下面，消滅對方1隻Lv.6的數碼寶貝。",
                "【对方的回合结束时】［每回合1次］《抽1张卡》，并丢弃我方的1张手牌。此后，可将此驯兽师置于我方1只名称中包含“贝尔菲兽”的数码宝贝进化源最下方，并消灭对方1只Lv.6的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-r0",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When a card with [Belphemon] in its name would be played, by deleting 1 of your Digimon with [Gizmon] in its name, reduce the play cost by the play cost of the deleted Digimon.",
                "【自分のターン】名称に「ベルフェモン」を含むカードが登場するとき、名称に「ギズモン」を含む自分のデジモン1体を消滅させることで、消滅したデジモンの登場コスト分、支払う登場コストをマイナスする。",
                "【我方回合】名稱包含「貝爾菲獸」的卡片登場時，消滅我方1隻名稱包含「基茲獸」的數碼寶貝，應耗費的登場消耗值即減去消滅的數碼寶貝的登場消耗值。",
                "【我方的回合】当名称中包含“贝尔菲兽”的卡牌将要登场时，可消灭我方1只名称中包含“基兹兽”的数码宝贝，并从需支付的登场费用中减少被消灭的数码宝贝的登场费用。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::WouldBePlayed,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &WHEN_BELPHEMON_PLAYED_REDUCE_STAGES,
            },
        ),
        Effect::staged(
            When::EndOfOpponentTurn,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                stages: &DRAW_PLACE_STAGES,
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::PlayThisSecurityCard])),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static GIZMON: CardDef = CardDef {
        number: "T-GIZ",
        name: "ギズモン：AT",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static BELPHEMON: CardDef = CardDef {
        number: "T-BELPH",
        name: "ベルフェモン：レイジモード",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(14),
        ..CardDef::EMPTY
    };
    static LV6_FOE: CardDef = CardDef {
        number: "T-L6",
        name: "Lv6foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Your Turn] WouldBePlayed([Belphemon]): delete a Gizmon (cost 6) → play cost reduced by 6.
    #[test]
    fn belphemon_play_reduced_by_deleted_gizmon_cost() {
        let reg = Registry::new(vec![&CARD, &GIZMON, &BELPHEMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, &["BT13-103"])); // the Tamer
        g.players[0].battle.push(inst(2, &["T-GIZ"])); // a Gizmon (cost 6) to delete
        g.players[0].hand = vec!["T-BELPH".into()];
        let mem_before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the Gizmon was deleted (cost)"
        );
        // Belphemon play cost 14 − 6 = 8 paid.
        assert_eq!(
            mem_before - crate::memory_from(c, 0),
            14 - 6,
            "play cost reduced by the deleted cost"
        );
    }

    // Regression: "the play cost of the deleted Digimon" is its CURRENT play cost (N2,
    // Q2647 — a `Modifier::PlayCost` on the instance folds in). A Gizmon printed 6 under a +3 buff
    // reduces by 9. (The printed read reduced by 6.)
    #[test]
    fn belphemon_play_reduced_by_the_deleted_gizmon_current_cost() {
        let reg = Registry::new(vec![&CARD, &GIZMON, &BELPHEMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, &["BT13-103"]));
        let mut giz = inst(2, &["T-GIZ"]); // printed 6
        giz.buffs_mut().push(Buff::rule(
            BuffKind::PlayCost(3),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(giz);
        g.players[0].hand = vec!["T-BELPH".into()];
        let mem_before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Optional(Some(Box::new(Answer::Iids(vec![2]))))],
        );
        assert_eq!(
            mem_before - crate::memory_from(e.committed(), 0),
            14 - 9,
            "the Gizmon costs 6 + 3 = 9 NOW ⇒ reduced by 9"
        );
    }

    // [End of Opponent's Turn]: draw 1, trash 1, place self under a Belphemon, delete an opp Lv.6.
    #[test]
    fn eot_places_self_and_deletes_opp_lv6() {
        let reg = Registry::new(vec![&CARD, &BELPHEMON, &LV6_FOE, &FILLER]);
        let mut g = Game::new();
        g.turn = 1; // the opponent's (p1's) turn — [End of Opponent's Turn] fires for p0
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = -5;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, &["BT13-103"])); // the Tamer (self)
        g.players[0].battle.push(inst(2, &["T-BELPH"])); // a Belphemon host
        g.players[0].hand = vec!["T-FILL".into()];
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into()];
        g.players[1].battle.push(inst(10, &["T-L6"])); // an opponent Lv.6
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase); // p1's Main → end of p1's turn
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
                    assert_eq!(
                        e.game().players[0].trash,
                        vec!["T-FILL".to_owned()],
                        "the mandatory discard completes before the placement cost"
                    );
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // trash 1
                DecisionKind::ChooseDigimon { options, .. } => {
                    // host pick (iid 2) then delete pick (iid 10).
                    let pick = if options.contains(&2) { 2 } else { 10 };
                    e.answer_choice(Answer::Iids(vec![pick]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        // The Tamer was placed under the Belphemon (it left the field as a top card).
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("the Belphemon host");
        assert!(
            host.stack().contains(&"BT13-103".to_string()),
            "the Tamer is now a digivolution card"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the opponent Lv.6 was deleted"
        );
    }

    #[test]
    fn security_plays_the_tamer_free() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 100;
        g.players[1].battle.push(inst(1, &["T-FILL"]));
        g.players[0].security = vec!["BT13-103".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT13-103")),
            "the Tamer played from security for free"
        );
    }

    #[test]
    fn reduction_uses_the_gizmon_cost_after_its_immediate_reaction() {
        static CHANGING: CardDef = CardDef {
            number: "T-CHANGING-GIZMON",
            name: "ギズモン：AT",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(4),
            dp: CardNumber::new(6000),
            play_cost: CardNumber::new(6),
            effects: &[Effect::new(
                When::WouldBeDeletedSelf,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::ModifyPlayCost {
                                iid: ctx.self_iid.clone().expect("subject"),
                                delta: 3,
                                duration: crate::DurationData::ThisTurn,
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &CHANGING, &BELPHEMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 100;
        g.players[0].battle = vec![inst(1, &["BT13-103"]), inst(2, &["T-CHANGING-GIZMON"])];
        g.players[0].hand = vec!["T-BELPH".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Optional(Some(Box::new(Answer::Iids(vec![2]))))],
        );
        assert!(!e.committed().players[0].battle.iter().any(|i| i.iid == 2));
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().is_some_and(|c| c == "T-BELPH"))
        );
        assert_eq!(e.committed().memory, 10 - (14 - 9));
    }
}
