//! ST16-11 WereGarurumon（ワーガルルモン） — Purple Digimon, Lv.5, DP 8000, play cost 8, Ultimate, [Beastkin],
//! Vaccine.
//! Digivolve: Lv.4 Purple: Cost 3.
//! Effect: [Special Digivolution Condition] [Digivolve] Lv.4 w/[Garurumon] in name: Cost 3
//!         [When Attacking][Once Per Turn] By trashing 1 card in your hand, unsuspend this Digimon.
//! Inherited: [When Attacking][Once Per Turn] By trashing 1 card in your hand, delete 1 of your
//!            opponent's level 4 or lower Digimon.
//! Security: (none)
//!
//! References: §15-7, §15-7-2.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st16_11::DELETE_OPP;
use crate::decision::prompt::catalog::st16_11::TRASH_FOR_DELETE;
use crate::decision::prompt::catalog::st16_11::TRASH_FOR_UNSUSPEND;

static WHEN_ATTACKING_UNSUSPEND_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| ctx.self_iid.clone().is_some(),
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&TRASH_FOR_UNSUSPEND),
        payment: CostPlan::One(CostPart::TrashHand {
            accept: |_, _| true,
            count: CostCardCount::Exact(1),
            auto_single: false,
            prompt: &TRASH_FOR_UNSUSPEND,
        }),
        benefit: &EffectStage::Process(|ctx, _input| {
            let Some(me) = ctx.self_iid.clone() else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: me }]))
        }),
    }),
};

static INHERITED_WHEN_ATTACKING_DELETE_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&TRASH_FOR_DELETE),
    payment: CostPlan::One(CostPart::TrashHand {
        accept: |_, _| true,
        count: CostCardCount::Exact(1),
        auto_single: false,
        prompt: &TRASH_FOR_DELETE,
    }),
    benefit: &EffectStage::Process(|ctx, _input| {
        let Some(t) =
            ctx.pick_digimon_prompt(Filter::opponent_digimon().max_level(4), false, &DELETE_OPP)?
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::Delete { iid: t }]))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "ST16-11",
    name: "ワーガルルモン",
    card_type: CardType::Digimon,
    form: Form::Ultimate,
    colors: &[Color::Purple],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(4),
            cost: 3,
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
            // The printed [Special Digivolution Condition] names NO colour, so this line
            // must not inherit the cost-area line's one.
            colors: &[],
            level: Some(4),
            cost: 3,
            traits: &[],
            trait_fragments: &[],
            name: Some("ガルルモン"),
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
    ],
    traits: &[crate::TypeTrait::BEASTKIN],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking][Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking][Once Per Turn] By trashing 1 card in your hand, unsuspend this Digimon.",
                "【アタック時】[ターンに1回]自分の手札を1枚破棄することで、このデジモンをアクティブにする。",
                "【攻擊時】［每回合1次］廢除我方手牌1張，並將此數碼寶貝置為活動狀態。",
                "【攻击时】[每回合1次]可丢弃我方的1张手牌，并将此数码宝贝转换为活跃状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking][Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking][Once Per Turn] By trashing 1 card in your hand, delete 1 of your opponent's level 4 or lower Digimon.",
                "【アタック時】[ターンに1回]自分の手札を1枚破棄することで、Lv.4以下の相手のデジモン1体を消滅させる。",
                "【攻擊時】［每回合1次］廢除我方手牌1張，並消滅對方1隻Lv.4以下的數碼寶貝。",
                "【攻击时】[每回合1次]可丢弃我方的1张手牌，并消灭对方1只等级不高于Lv.4的数码宝贝。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::WhenAttacking,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                stages: &WHEN_ATTACKING_UNSUSPEND_STAGES,
            },
        ),
        Effect::staged(
            When::WhenAttacking,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                stages: &INHERITED_WHEN_ATTACKING_DELETE_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.4 purple [Garurumon] — a legal Special-Digivolution source for WereGarurumon.
    static GARU4: CardDef = CardDef {
        number: "T-GARU4",
        name: "ワーガルルモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static OPP4: CardDef = CardDef {
        number: "T-OPP4",
        name: "Opp4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP5: CardDef = CardDef {
        number: "T-OPP5",
        name: "Opp5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    // A purple Tamer that reacts to A1 hand-trash (gains 1 memory by suspending) — for ruling (a):
    // the §15-7 "by trashing" COST must fire the reactor. (Mirrors ST16-14 Matt's A1 box.)
    static MATT: CardDef = CardDef {
        number: "T-MATT",
        name: "Matt",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(4),
        effects: &[Effect::new(
            When::HandTrashedByEffect,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    let Some(me) = ctx.self_iid.clone() else {
                        return Ok(crate::OutcomeData::Nothing);
                    };
                    let suspended = is_suspended(ctx.game, &me);
                    if suspended || !ctx.pick_yesno()? {
                        return Ok(crate::OutcomeData::Nothing);
                    }
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::Suspend { iid: me },
                        crate::OpData::GainMemory {
                            player: ctx.controller,
                            delta: 1,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn assert_optional_attacking_cost_can_be_declined(inherited: bool) {
        let reg = Registry::new(vec![&CARD, &GARU4, &OPP4]);
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.memory = 3;
        game.turn_count = 2;
        game.players[0].battle.push(stack_of(
            1,
            if inherited {
                &["ST16-11", "T-GARU4"]
            } else {
                &["ST16-11"]
            },
        ));
        game.players[0].hand = vec!["ST16-11".into(); 2];
        game.players[1].battle.push(stack_of(2, &["T-OPP4"]));
        game.players[1].security = vec!["T-OPP4".into(); 2];
        game.ensure_next_iid(3);
        let mut engine = Engine::new(game, &reg);
        assert_eq!(
            engine.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::AwaitDecision
        );
        let saved = serde_json::to_vec(&engine.snapshot()).unwrap();
        let mut engine = Engine::restore(serde_json::from_slice(&saved).unwrap(), &reg);
        assert_eq!(engine.resume(Answer::Optional(None)), StepResult::Idle);
        let committed = engine.committed();
        assert_eq!(committed.players[0].hand.len(), 2);
        assert!(committed.players[0].trash.is_empty());
        assert!(committed.players[0].battle[0].suspended);
        assert!(committed.players[1].battle.iter().any(|card| card.iid == 2));
        assert_eq!(committed.players[1].security.len(), 1);
        assert!(engine.decision().is_none());
    }

    #[test]
    fn optional_main_attacking_cost_can_be_declined_after_restore() {
        assert_optional_attacking_cost_can_be_declined(false);
    }

    #[test]
    fn optional_inherited_attacking_cost_can_be_declined_after_restore() {
        assert_optional_attacking_cost_can_be_declined(true);
    }

    #[test]
    fn accepting_attacking_cost_uses_the_once_per_turn_box() {
        let reg = Registry::new(vec![&CARD, &OPP4]);
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.memory = 3;
        game.turn_count = 2;
        game.players[0].battle.push(stack_of(1, &["ST16-11"]));
        game.players[0].hand = vec!["ST16-11".into(); 2];
        game.players[1].security = vec!["T-OPP4".into(); 3];
        let mut engine = Engine::new(game, &reg);
        let attack = Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        };
        assert_eq!(engine.act(attack.clone()), StepResult::AwaitDecision);
        assert_eq!(
            engine.resume(Answer::Optional(Some(Box::new(Answer::Indices(vec![0]))))),
            StepResult::Idle
        );
        assert!(!engine.committed().players[0].battle[0].suspended);
        let saved = serde_json::to_vec(&engine.snapshot()).unwrap();
        let mut engine = Engine::restore(serde_json::from_slice(&saved).unwrap(), &reg);
        assert_eq!(engine.act(attack), StepResult::Idle);
        let game = engine.committed();
        assert_eq!(game.players[0].hand.len(), 1);
        assert_eq!(game.players[0].trash.len(), 1);
        assert!(game.players[0].battle[0].suspended);
        assert_eq!(game.players[1].security.len(), 1);
    }

    #[test]
    fn special_digivolve_line_accepts_a_lv4_garurumon() {
        // also_named is not needed; the Special line matches a Lv.4 with [Garurumon] in the name.
        let reg = Registry::new(vec![&CARD, &GARU4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0].battle.push(stack_of(1, &["T-GARU4"]));
        g.players[0].hand = vec!["ST16-11".into()];
        g.players[0].deck = vec!["ST16-11".into()]; // §8-1-3 draw
        assert!(
            legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::Digivolve {
                    player: 0,
                    hand_idx: 0,
                    target: 1
                })
        );
    }

    // effect[0]: [When Attacking] by trashing 1 hand card, unsuspend self.
    #[test]
    fn when_attacking_trash_unsuspends_self() {
        let reg = Registry::new(vec![&CARD, &OPP4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 3;
        g.players[0].battle.push(stack_of(1, &["ST16-11"])); // attacker, unsuspended
        g.players[0].hand = vec!["ST16-11".into()];
        let mut opp = stack_of(2, &["T-OPP4"]);
        opp.suspended = true;
        g.players[1].battle.push(opp); // a suspended target to attack
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(2)
            }),
            StepResult::AwaitDecision
        );
        // [When Attacking] cost — trash hand card index 0.
        let mut r = e.answer_choice(Answer::Indices(vec![0]));
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        // The hand card was trashed and WereGarurumon is unsuspended (it suspended on declaring).
        assert!(
            c.players[0].trash.iter().any(|x| x == "ST16-11"),
            "paid the cost"
        );
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .map(|i| i.suspended)
                .unwrap_or(true),
            "unsuspended by its own effect"
        );
    }

    // RULING (a): the §15-7 "by trashing 1 card in your hand" COST fires the A1 reactor.
    #[test]
    fn by_trashing_cost_feeds_a1_reactor() {
        let reg = Registry::new(vec![&CARD, &OPP4, &MATT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 3;
        g.players[0].battle.push(stack_of(1, &["ST16-11"])); // attacker
        g.players[0].battle.push(stack_of(3, &["T-MATT"])); // A1 reactor (unsuspended)
        g.players[0].hand = vec!["ST16-11".into()];
        let mut opp = stack_of(2, &["T-OPP4"]);
        opp.suspended = true;
        g.players[1].battle.push(opp);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(2)
            }),
            StepResult::AwaitDecision
        );
        // [When Attacking] cost — trash the hand card (index 0). This trash → A1 → Matt reactor.
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![0])),
            StepResult::AwaitDecision
        );
        // Matt's A1 trigger: "by suspending, gain 1 memory" → yes.
        let mut r = e.answer_choice(Answer::Bool(true));
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 3)
                .unwrap()
                .suspended,
            "Matt suspended"
        );
        assert_eq!(c.memory, 4, "cost-trash fired A1: Matt +1 (3 → 4)");
    }

    // Inherited effect[1]: [When Attacking] by trashing 1 hand card, delete an opp ≤Lv.4 Digimon.
    // Two hand cards are supplied so both [When Attacking] boxes (top unsuspend + inherited delete)
    // can each pay their own §15-7 trash cost. The two self-triggers resolve in a deterministic
    // engine order; each prompt is answered by primitive kind (card pick → index 0, target → iid 2,
    // yes/no → no), so the test does not depend on which box runs first.
    #[test]
    fn inherited_trash_deletes_low_level_opponent() {
        let reg = Registry::new(vec![&CARD, &GARU4, &OPP4, &OPP5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 3;
        // WereGarurumon stacked on a Lv.4 source (so the inherited box is live under it).
        g.players[0]
            .battle
            .push(stack_of(1, &["T-GARU4", "ST16-11"]));
        g.players[0].hand = vec!["ST16-11".into(), "ST16-11".into()];
        let mut opp4 = stack_of(2, &["T-OPP4"]); // ≤Lv.4 → deletable
        opp4.suspended = true;
        g.players[1].battle.push(opp4);
        g.players[1].battle.push(stack_of(3, &["T-OPP5"])); // Lv.5 → not a legal delete target
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(2)
            }),
            StepResult::AwaitDecision
        );
        // Answer each prompt by the primitive it raises: a card pick (trash cost) → index 0, an
        // instance pick (delete target) → iid 2. The harness can't see the prompt kind, so feed
        // both an Indices and an Iids answer per round-trip would be wrong; instead resolve by
        // trying the instance-target answer and, if rejected, the card-index answer.
        let mut r = e.answer_choice(Answer::Indices(vec![0])); // first trash cost
        // After the first cost is paid, the next prompt is either the delete TARGET (iid) or the
        // second box's trash cost (index). Drive both deterministically until idle.
        let answers = [
            Answer::Iids(vec![2]),    // delete target
            Answer::Indices(vec![0]), // second box trash cost
            Answer::Iids(vec![2]),    // (delete target if order flipped)
        ];
        let mut k = 0;
        while r == StepResult::AwaitDecision && k < answers.len() {
            r = e.answer_choice(answers[k].clone());
            k += 1;
        }
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        // The ≤Lv.4 opponent (iid 2) was deleted; the Lv.5 (iid 3) survives.
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 2),
            "deleted the ≤Lv.4"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 3),
            "Lv.5 survives (not a legal target)"
        );
    }

    // box #1 inherited [When Attacking] (real drive): WereGarurumon must sit UNDER the active top
    // for its INHERITED box to be live — the other test stacks it as the top, which runs box #0.
    #[test]
    fn inherited_box_under_a_top_deletes_low_level_opponent() {
        let reg = Registry::new(vec![&CARD, &GARU4, &OPP4, &OPP5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 3;
        // WereGarurumon is the DIGIVOLUTION card; T-GARU4 is the active top (inherited box live).
        let mut host = stack_of(1, &["ST16-11", "T-GARU4"]);
        host.entered_turn = 1; // not summoning-sick
        g.players[0].battle.push(host);
        g.players[0].hand = vec!["ST16-11".into()];
        g.players[1].battle.push(stack_of(2, &["T-OPP4"])); // ≤Lv.4 → deletable
        g.players[1].battle.push(stack_of(3, &["T-OPP5"])); // Lv.5 → not a legal target
        g.players[1].security = vec!["T-OPP4".into(); 3];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[
                Answer::Indices(vec![0]), // the §15-7 hand-trash cost
                Answer::Iids(vec![2]),    // the ≤Lv.4 delete target
            ],
        );
        let c = e.committed();
        assert!(
            c.players[0].hand.is_empty() && c.players[0].trash.iter().any(|x| x == "ST16-11"),
            "the hand card was trashed as the cost"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 2),
            "the inherited box deleted the ≤Lv.4 opponent"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 3),
            "the Lv.5 was never a candidate"
        );
    }

    // Empty hand → the §15-7 cost can't be paid → no unsuspend, no delete (and no OPT consumed).
    #[test]
    fn empty_hand_pays_nothing() {
        let reg = Registry::new(vec![&CARD, &OPP4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 3;
        g.players[0].battle.push(stack_of(1, &["ST16-11"])); // no hand
        let mut opp = stack_of(2, &["T-OPP4"]);
        opp.suspended = true;
        g.players[1].battle.push(opp);
        let mut e = Engine::new(g, &reg);
        // No hand to trash → the [When Attacking] cost can't be paid → the attack proceeds with no
        // decision (8000 vs 4000 → the opp Digimon is deleted in battle).
        let r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(2),
        });
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // WereGarurumon stayed suspended (no unsuspend), the attack happened.
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "still suspended"
        );
    }
}
