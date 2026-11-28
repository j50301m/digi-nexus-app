//! BT13-096 Homer Yushima（湯島浩） — Tamer / Blue / play 3
//! [Effect]
//!   [On Play] You may play 1 blue level 3 Digimon card from 1 of your Digimon's digivolution cards
//!     without paying the cost.
//!   [All Turns] When you play a blue Digimon, by suspending this Tamer, you may place 1 blue level 4
//!     or lower Digimon card as that Digimon's bottom digivolution card.
//! [Inherited] (none)
//! [Security] Play this card without paying the cost.
//!
//! References: Q2342.

use crate::cards::prelude::*;
use crate::decision::prompt::catalog::bt13_096::PLAYED_HOST_PICK;

use crate::decision::prompt::catalog::bt13_096::PLACE_GATE;
use crate::decision::prompt::catalog::bt13_096::PLACE_PICK;
use crate::decision::prompt::catalog::bt13_096::PLAY_UNDER_GATE;
use crate::decision::prompt::catalog::bt13_096::PLAY_UNDER_PICK;

fn blue_lv3(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_colors().contains(&Color::Blue)
        && d.printed_level().equal_to(3)
}
fn blue_le4(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_colors().contains(&Color::Blue)
        && d.printed_level().matches(|l| l <= 4)
}

// [On Play]: you may play a blue Lv.3 from one of your Digimon's digivolution cards (battle host).
fn on_play_under(ctx: &ActivationCtx) -> RunResult {
    let mut cands: Vec<(Iid, usize, CardId)> = Vec::new();
    for inst in digimon_instances(ctx, Filter::your_digimon()) {
        for (i, source_id, d) in inst.under_cards_with_ids(ctx.registry) {
            if blue_lv3(d) {
                cands.push((inst.iid(), i, source_id.to_string()));
            }
        }
    }
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY_UNDER_GATE, |ctx| {
        let Some(selected) = ctx
            .for_play(
                ctx.controller,
                CardZone::Under,
                ctx.choose_under_locations_prompt(
                    &cands
                        .iter()
                        .map(|&(ref host, position, _)| (host.clone(), position))
                        .collect::<Vec<_>>(),
                    (1, 1),
                    &PLAY_UNDER_PICK,
                ),
            )?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::PlayUnderCardAsDigimon {
            card: selected,
            payment: Payment::WithoutPaying,
            trigger_on_play: true,
            then_grant: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

// [All Turns] when you play a blue Digimon: by suspending this Tamer, you may place a blue Lv≤4 from
// hand under that Digimon (bottom).
fn when_play_blue_trigger(ctx: &Ctx) -> bool {
    ctx.event.digimon_plays().any(|play| {
        let CardPlayFacts {
            iid,
            player,
            ref card,
            ..
        } = play.receipt().clone();
        if player != ctx.controller {
            return false; // "when YOU play"
        }
        // Q2342: the box triggers even when the played Digimon was deleted at the same instant it was
        // played, so the colour is read off the card that ENTERED — not off an instance that may
        // already be gone. A vanished host simply makes the place a no-op.
        let blue = if ctx.game.instance(&iid).is_some() {
            ctx.game
                .effective_colors(ctx.registry, &iid)
                .contains(&Color::Blue)
        } else {
            ctx.registry
                .get(card)
                .is_some_and(|d| d.printed_colors().contains(&Color::Blue))
        };
        if !blue {
            return false;
        }
        true
    })
}

const WHEN_PLAY_BLUE_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };

        // "by suspending this Tamer" — fail-closed if it can't suspend.
        if is_suspended(ctx.game, &me) || ctx.restricted(&me, Restriction::Suspend) {
            return false;
        }
        // §15-7-5: only the suspend cost decides whether to ask — an empty hand of blue Lv≤4 Digimon
        // does not withhold the offer; the post-cost board simply finds nothing to place.

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PLACE_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            let subjects: Vec<Iid> = ctx
                .event
                .digimon_plays()
                .filter(|play| {
                    play.player == ctx.controller
                        && play
                            .facts
                            .as_ref()
                            .is_some_and(|facts| facts.colors.contains(&Color::Blue))
                })
                .map(|play| play.iid.clone())
                .collect();

            // §15-8-3-7: the hand is read after the suspend was paid.
            let hand_cands: Vec<usize> = ctx
                .game
                .own_hand()
                .iter()
                .enumerate()
                .filter(|(_, c)| ctx.registry.get(c).is_some_and(blue_le4))
                .map(|(i, _)| i)
                .collect();
            let opts: Vec<CardId> = hand_cands
                .iter()
                .filter_map(|&i| ctx.game.own_hand().get(i).cloned())
                .collect();
            let Some(&pos) = ctx.pick_from_cards_prompt(opts, 0, 1, &PLACE_PICK)?.first() else {
                return Ok(Outcome::Nothing);
            };
            let Some(&hand_index) = hand_cands.get(pos) else {
                return Ok(Outcome::Nothing);
            };
            let Some(iid) = pick_one_surviving_member(ctx, subjects, &PLAYED_HOST_PICK)? else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![
                Op::PlaceHandCardUnderAsDigivolution {
                    host: iid,
                    hand_index,
                    bottom: true,
                },
            ]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT13-096",
    name: "湯島浩",
    card_type: CardType::Tamer,
    colors: &[Color::Blue],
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
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] You may play 1 blue level 3 Digimon card from 1 of your Digimon's digivolution cards without paying the cost.",
                "【登場時】自分のデジモン1体の進化元から、青のLv.3のデジモンカード1枚をコストを支払わずに登場できる。",
                "【登場時】從我方1隻數碼寶貝的進化元中，1張藍色Lv.3的數碼寶貝卡不需耗費消耗值即可登場。",
                "【登场时】可以从我方1只数码宝贝的进化源中，不支付费用登场1张Lv.3的蓝色数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When you play a blue Digimon, by suspending this Tamer, you may place 1 blue level 4 or lower Digimon card as that Digimon's bottom digivolution card.",
                "【お互いのターン】青の自分のデジモンが登場したとき、このテイマーをレストさせることで、自分の手札から、青のLv.4以下のデジモンカード1枚をそのデジモンの進化元の下に置ける。",
                "【雙方回合】我方藍色數碼寶貝登場時，使此馴獸師休息，從我方手牌中，1張藍色Lv.4以下的數碼寶貝卡可以放置在該數碼寶貝的進化元下面。",
                "【双方的回合】当我方的蓝色数码宝贝登场时，可将此驯兽师转换为休息状态，并可以从我方的手牌中，将1张等级不高于Lv.4的蓝色数码宝贝卡牌置于该数码宝贝的进化源最下方。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_under(ctx),
            },
        ),
        Effect::staged(
            When::WhenPlayed,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtTrigger(when_play_blue_trigger)),
                stages: &WHEN_PLAY_BLUE_STAGES,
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

    static BLUE5: CardDef = CardDef {
        number: "T-B5",
        name: "Bluefivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static BLUE3_UNDER: CardDef = CardDef {
        number: "T-B3",
        name: "Bluethreemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static BLUE4: CardDef = CardDef {
        number: "T-B4",
        name: "Bluefourmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: play a blue Lv.3 from a Digimon's digivolution cards for free.
    #[test]
    fn on_play_plays_blue_lv3_from_under() {
        let reg = Registry::new(vec![&CARD, &BLUE5, &BLUE3_UNDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 50;
        g.players[0].battle.push(inst(2, &["T-B3", "T-B5"])); // host with a blue Lv.3 under-card
        g.players[0].hand = vec!["BT13-096".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        // Note: playing the blue Lv.3 also fires the [All Turns] reactor — decline the place there.
        guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-B3".to_string()]),
            "the blue Lv.3 under-card was played as a fresh Digimon"
        );
    }

    // [All Turns]: playing a blue Digimon → suspend Homer, place a blue Lv≤4 under it (bottom).
    #[test]
    fn playing_blue_places_under() {
        let reg = Registry::new(vec![&CARD, &BLUE5, &BLUE4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT13-096"])); // Homer
        g.players[0].hand = vec!["T-B5".into(), "T-B4".into()]; // play the Lv.5, place the Lv.4 under it
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 }); // play the blue Lv.5
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // The played Lv.5 now has the Lv.4 as its bottom digivolution card.
        let played = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("T-B5"))
            .expect("the blue Lv.5 was played");
        assert_eq!(
            played.stack_bottom().map(String::as_str),
            Some("T-B4"),
            "blue Lv.4 placed at bottom"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "Homer suspended"
        );
    }

    /// Q2342: a blue Digimon that is deleted at the same instant it is played STILL triggers this
    /// box — the controller is still owed the choice of whether to suspend for it (the place then
    /// has no host and simply does nothing).
    #[test]
    fn a_blue_digimon_deleted_as_it_enters_still_offers_the_suspend() {
        // The opponent's board-wide DP debuff: the blue Lv.5 (7000 DP) enters at 0 and the §17 rule
        // check deletes it immediately.
        static CRUSHER: CardDef = CardDef {
            number: "T-CRUSH",
            name: "Crushmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(6),
            dp: CardNumber::new(12000),
            play_cost: CardNumber::new(12),
            persistent: &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::OpponentInstanceMatching(|_, _| true),
                turn: TurnScope::Always,
                apply: PersistentApply::DpAndKeyword(|_| vec![Modifier::Dp(-9000)]),
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &BLUE5, &BLUE4, &CRUSHER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT13-096"])); // Homer
        g.players[0].hand = vec!["T-B5".into(), "T-B4".into()];
        g.players[1].battle.push(inst(2, &["T-CRUSH"])); // -9000 DP to every p0 Digimon
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut offered_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            if crate::card_test_choices::has_offered_selection(&e) {
                offered_gate = true;
            }
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    offered_gate = true;
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            offered_gate,
            "the box triggered and the suspend was offered (Q2342)"
        );
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-B5")),
            "control: the played blue Digimon was deleted as it entered"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "Homer really suspended — the cost was paid"
        );
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack().iter().any(|x| x == "T-B4")),
            "the placed card did not survive on the board — the host was gone"
        );
    }

    // §15-7-5: the "by suspending this Tamer" cost is payable, so the gate is offered with no blue
    // Lv≤4 Digimon in hand — Homer really suspends and nothing is placed.
    #[test]
    fn the_suspend_gate_is_offered_with_no_blue_le4_in_hand() {
        let reg = Registry::new(vec![&CARD, &BLUE5, &BLUE4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT13-096"])); // Homer
        g.players[0].hand = vec!["T-B5".into()]; // the blue Lv.5 to play; nothing left to place
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision,
            "the suspend cost is payable, so the gate is asked"
        );
        let d = e.decision().expect("the gate");
        assert!(matches!(d.kind, DecisionKind::Optional { .. }));
        assert_eq!(d.prompt.intent, PickIntent::MayActivate);
        let mut r = e.answer_choice(Answer::Bool(true));
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "the suspend cost really was paid"
        );
        let played = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("T-B5"))
            .expect("the blue Lv.5 was played");
        assert_eq!(played.stack().len(), 1, "nothing was placed under it");
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was executed — no §15-7-2 line"
        );
    }

    static OPP_ATTACKER: CardDef = CardDef {
        number: "T-OPP2",
        name: "Oppattacker",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    // box2 [Security]: revealed on security, played for free.
    #[test]
    fn security_plays_for_free() {
        let reg = Registry::new(vec![&CARD, &OPP_ATTACKER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-OPP2"])); // attacker
        g.players[1].security = vec!["BT13-096".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["BT13-096".to_string()]),
            "the Tamer entered p1's battle area for free"
        );
        assert!(c.players[1].security.is_empty());
    }
}
