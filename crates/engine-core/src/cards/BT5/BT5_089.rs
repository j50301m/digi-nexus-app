//! BT5-089 Izzy Izumi & Mimi Tachikawa（泉光子郎＆太刀川ミミ） — Green Tamer, play cost 4.
//! Effect: [Start of Your Turn] If your opponent has a suspended Digimon in play, gain 2 memory.
//!         [Your Turn] When you attack with a level 5 green Digimon, you may suspend this Tamer to
//!           reveal 3 cards from the top of your deck. You may digivolve 1 green level 6 Digimon card
//!           among them onto the attacking Digimon without paying its memory cost. Place the
//!           remaining cards at the bottom of your deck in any order.
//! Inherited: (none)
//! Security: [Security] Play this card without paying its memory cost.
//!
//! Q1360: the start-of-turn condition precedes unsuspending. Q1361 permits declining the
//! revealed digivolution; Q1364 reveals as many cards as remain.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt5_089::DIGIVOLVE_PICK;
use crate::decision::prompt::catalog::bt5_089::SUSPEND_GATE;

fn start_of_turn(ctx: &Ctx) -> RunResult {
    if ctx
        .all_digimons(Filter::opponent_digimon().suspended(true))
        .is_empty()
    {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 2,
    }]))
}

fn green_lv6_digimon(d: &impl CardFacts) -> bool {
    d.is_digimon_card() && d.is_level(6) && d.printed_colors().contains(&Color::Green)
}

fn attack_trigger(ctx: &Ctx) -> bool {
    if ctx.game.turn() != ctx.controller {
        return false;
    }
    let Event::Attacking { iid: attacker, .. } = ctx.event.clone() else {
        return false;
    };
    top_card_def(ctx.game, ctx.registry, attacker)
        .is_some_and(|d| d.is_digimon() && d.is_level(5) && d.has_color(Color::Green))
}

const WHEN_YOU_ATTACK_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        let Event::Attacking { iid: _attacker, .. } = ctx.event.clone() else {
            return false;
        };
        // §15-7 cost = suspend THIS Tamer.
        if is_suspended(ctx.game, me) || false {
            return false;
        }

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&SUSPEND_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            let Event::Attacking { iid: attacker, .. } = ctx.event.clone() else {
                return Ok(Outcome::Nothing);
            };
            let p = ctx.controller;

            Ok(Outcome::reveal(
                p,
                3,
                RevealRemainder::DeckBottom,
                move |ctx, batch| {
                    let reveal = ctx.revealed(&batch);
                    let selected = pick_cards_from_revealed_where(
                        ctx,
                        &reveal,
                        |d| {
                            green_lv6_digimon(d)
                                && ctx.revealed_digivolution_available(&attacker, d)
                        },
                        0,
                        1,
                        &DIGIVOLVE_PICK,
                    )?;
                    let rest = Op::ReturnRevealed {
                        batch: batch.clone(),
                        to_top_offsets: vec![],
                    };
                    let Some(offset) = selected.first().copied() else {
                        return Ok(Outcome::Sequence(vec![rest]));
                    };
                    Ok(Outcome::then_sequence(
                        vec![Op::DigivolveRevealed {
                            batch,
                            offset,
                            target: attacker,
                        }],
                        move |_, _| Ok(Outcome::Sequence(vec![rest.clone()])),
                    ))
                },
            ))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT5-089",
    name: "泉光子郎＆太刀川ミミ",
    card_type: CardType::Tamer,
    colors: &[Color::Green],
    play_cost: CardNumber::new(4),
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
                "[Security] Play this card without paying its memory cost.",
                "【セキュリティ】このカードをコストを支払わずに登場させる。",
                "【安全區】不需耗費消耗值即可登場。",
                "【安防】不支付费用登场此卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Turn]",
                "【自分のターン開始時】",
                "【我方回合開始時】",
                "【我方的回合开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Turn] If your opponent has a suspended Digimon in play, gain 2 memory.",
                "【自分のターン開始時】レスト状態の相手のデジモンがいるとき、メモリーを+2する。",
                "【我方回合開始時】場上存在對方休息狀態的數碼寶貝時，記憶體+2。",
                "【我方的回合开始时】当对方场上存在休息状态的数码宝贝时，内存值+2。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When you attack with a level 5 green Digimon, you may suspend this Tamer to reveal 3 cards from the top of your deck. You may digivolve 1 green level 6 Digimon card among them onto the attacking Digimon without paying its memory cost. Place the remaining cards at the bottom of your deck in any order.",
                "【自分のターン】緑のLv.5の自分のデジモンがアタックしたとき、このテイマーをレストさせることで、自分のデッキの上から3枚オープンする。その中の緑のLv.6のデジモンカード1枚に、アタックしたデジモンからコストを支払わずに進化できる。残ったカードは好きな順番でデッキの下に戻す。",
                "【我方回合】我方綠色Lv.5的數碼寶貝攻擊時，使此馴獸師休息，從我方卡組最上面翻開3張卡片。可將已進行攻擊的數碼寶貝進化成其中1張綠色Lv.6的數碼寶貝卡，不耗費消耗值。其餘卡片依任意順序放回卡組下面。",
                "【我方的回合】当我方Lv.5的绿色数码宝贝进行攻击时，可将此驯兽师转换为休息状态，并翻开我方卡组最上方的3张卡牌。进行攻击的数码宝贝可以不支付费用进化成其中1张Lv.6的绿色数码宝贝卡牌。剩余的卡牌可自选顺序放回到卡组最下方。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::StartOf(Phase::Unsuspend),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| start_of_turn(ctx),
            },
        ),
        Effect::staged(
            When::WhenYouAttack,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtTrigger(attack_trigger)),
                stages: &WHEN_YOU_ATTACK_STAGES,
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

    static GREEN5: CardDef = CardDef {
        number: "T-G5",
        name: "Green5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static GREEN6: CardDef = CardDef {
        number: "T-G6",
        name: "Green6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        // A green Lv.6 digivolve line from a green Lv.5 (so owned reveal routing accepts it).
        digivolve: &[DigivolveReq {
            colors: &[Color::Green],
            level: Some(5),
            cost: 4,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        }],
        ..CardDef::EMPTY
    };

    static SEC_OPT: CardDef = CardDef {
        number: "T-SOPT",
        name: "Secopt",
        card_type: CardType::Option,
        colors: &[Color::Green],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    // box2: attacking with a green Lv.5 suspends the Tamer and digivolves it into a revealed green Lv.6.
    #[test]
    fn attack_green_lv5_digivolves_into_revealed_green_lv6() {
        let reg = Registry::new(vec![&CARD, &GREEN5, &GREEN6]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 0;
        g.players[0].battle.push(on_field(1, "BT5-089")); // Tamer
        let mut atk = on_field(2, "T-G5"); // green Lv.5 attacker
        atk.entered_turn = 0;
        g.players[0].battle.push(atk);
        // Deck top (offset 0) = green Lv.6 to digivolve into.
        g.players[0].deck = vec!["B0".into(), "B1".into(), "T-G6".into()];
        g.players[1].security = vec!["T-G5".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // suspend
                DecisionKind::ChooseCards { .. } => {
                    assert!(
                        e.game().players[0]
                            .battle
                            .iter()
                            .find(|i| i.iid == 1)
                            .unwrap()
                            .suspended
                    );
                    assert!(e.events().iter().any(|event| matches!(event,
                        ClientEvent::Revealed { player: 0, cards } if cards.len() == 3)));
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "Tamer suspended"
        );
        assert!(
            c.players[0].hand.is_empty(),
            "public rest cannot supply the bonus draw"
        );
        assert_eq!(c.players[0].deck.len(), 2);
        let attacker = c.players[0].battle.iter().find(|i| i.iid == 2).unwrap();
        assert_eq!(
            attacker.stack_top().map(String::as_str),
            Some("T-G6"),
            "attacker digivolved into Lv.6"
        );
    }

    static RED5: CardDef = CardDef {
        number: "T-R5",
        name: "Red5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    // Regression: "attack with a level 5 green Digimon" is the attacker's CURRENT
    // colour. A printed-red Lv.5 an effect made green (§2-2 gained colour, Q1728) IS a green
    // Digimon — the gate is offered and the reveal-digivolve runs. (The printed read answered
    // "red" and stayed silent.)
    #[test]
    fn attack_with_a_lv5_that_is_green_only_by_effect_offers_the_cost() {
        let reg = Registry::new(vec![&CARD, &GREEN5, &GREEN6, &RED5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 0;
        g.players[0].battle.push(on_field(1, "BT5-089"));
        let mut atk = on_field(2, "T-R5"); // printed RED
        atk.buffs_mut().push(Buff::rule(
            BuffKind::AddColor(Color::Green),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(atk);
        g.players[0].deck = vec!["B0".into(), "B1".into(), "T-G6".into()];
        g.players[1].security = vec!["T-G5".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 2,
                target: crate::AttackTargetData::Player,
            },
            &[
                Answer::Bool(true),
                Answer::Indices(vec![0]),
                Answer::Indices(vec![0, 1]),
            ],
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .expect("tamer")
                .suspended,
            "the attacker is green NOW, so the Tamer's cost was offered and paid"
        );
        let attacker = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("atk");
        assert_eq!(attacker.stack_top().map(String::as_str), Some("T-G6"));
    }

    // box #0 [Start of Your Turn]: opponent has a suspended Digimon in play → gain 2 memory.
    #[test]
    fn start_of_turn_gains_memory_when_opponent_has_suspended() {
        let reg = Registry::new(vec![&CARD, &GREEN5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Unsuspend;
        g.turn_count = 3;
        g.memory = 0;
        let mut susp = on_field(10, "T-G5");
        susp.suspended = true;
        g.players[0].battle.push(on_field(1, "BT5-089"));
        g.players[1].battle.push(susp); // opponent's suspended Digimon
        g.players[0].deck = vec!["D".into()];
        let mut e = Engine::new(g, &reg);
        // §6-2-1-1: advancing the Unsuspend phase fires [Start of Your Turn] FIRST.
        let mut r = e.act(Action::AdvancePhase);
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(false));
        }
        assert!(
            crate::memory_from(e.committed(), 0) >= 2,
            "gained 2 memory (opponent has a suspended Digimon)"
        );
    }

    // box #2 [Security]: a checked Tamer is played to the field for free.
    #[test]
    fn security_plays_the_tamer_free() {
        let reg = Registry::new(vec![&CARD, &GREEN5]);
        let mut g = Game::new();
        g.turn = 1; // p1 attacks p0 (the security owner)
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        g.players[1].battle.push(on_field(1, "T-G5")); // attacker
        g.players[0].security = vec!["BT5-089".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["BT5-089".to_string()]),
            "the Tamer entered the field for free from security"
        );
    }

    fn suspend_locked(mut i: Instance) -> Instance {
        i.buffs_mut().push(Buff::rule(
            BuffKind::Restrict(Restriction::Suspend),
            crate::DurationData::ThisTurn,
        ));
        i
    }

    // §15-7-2: a Tamer that cannot be suspended pays nothing, so the attacker does not digivolve.
    #[test]
    fn a_suspend_locked_tamer_digivolves_nothing_cannot_be_chosen() {
        let reg = Registry::new(vec![&CARD, &GREEN5, &GREEN6, &SEC_OPT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 0;
        g.players[0]
            .battle
            .push(suspend_locked(on_field(1, "BT5-089")));
        let mut atk = on_field(2, "T-G5");
        atk.entered_turn = 0;
        g.players[0].battle.push(atk);
        g.players[0].deck = vec!["B0".into(), "B1".into(), "T-G6".into()];
        // An Option security card is checked and trashed, so no §14 battle hides the failure.
        g.players[1].security = vec!["T-SOPT".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            assert_ne!(
                e.decision().unwrap().prompt.source.as_deref(),
                Some(CARD.number),
                "an unavailable cost must not be offered"
            );
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .expect("Tamer")
                .suspended
        );
        let attacker = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("attacker");
        assert_eq!(
            attacker.stack_top().map(String::as_str),
            Some("T-G5"),
            "the attacker did not digivolve"
        );
        assert!(
            !e.events().iter().any(|ev| matches!(
                ev,
                ClientEvent::ProcessingConditionUnmet { source, owner: 0 }
                    if source.card.as_deref() == Some("BT5-089")
            )),
            "an unavailable cost is not attempted: {:?}",
            e.events()
        );
    }
}
