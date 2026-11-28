//! BT21-012 Flamemon（フレイモン） — Digimon / Red / Lv.3 / DP 1000 / play 3 / Hybrid / Variable / [Wizard].
//! Digivolve: Red Lv.2: Cost 0.
//! Effect: [Main] By suspending this Digimon, you may play 1 red Tamer card with inherited effects from
//!         your hand without paying the cost. If you did, place this Digimon under the played Tamer.
//! Inherited: [Your Turn] This Digimon gets +2000 DP.
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt21_012::PLAY_GATE;
use crate::decision::prompt::catalog::bt21_012::PLAY_PICK;

/// "a Tamer card with inherited effects" (Q2717 idiom): a Tamer carrying ≥1 INHERITED-scoped box; a
/// `[Security]`-only Tamer is excluded.
fn tamer_with_inherited(d: LiveCard<'_>) -> bool {
    d.is_tamer_card() && d.has_inherited_box()
}

/// "1 red Tamer card with inherited effects".
fn red_tamer_with_inherited(d: LiveCard<'_>) -> bool {
    d.printed_colors().contains(&Color::Red) && tamer_with_inherited(d)
}

const MAIN_PLAY_TAMER_UNDER_SELF_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // §15-7-2 fail-closed: "by suspending this Digimon" is unpayable if already suspended / restricted.
        if is_suspended(ctx.game, &me) || ctx.restricted(&me, Restriction::Suspend) {
            return false;
        }
        // §15-7-5: only the cost decides whether to offer — an empty hand of red Tamers is the benefit's
        // problem, so the candidates are read after the suspend is paid.

        // "the played Tamer" is read off the post-op board (`applied.played`). A Tamer play by
        // effect answers to BT20-020's `cant_play_tamer_by_effect` lock, and `next_iid` only climbs, so a
        // forecast would place this Digimon under whichever card really entered next.
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PLAY_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            let p = ctx.controller;
            let Some(me) = ctx.self_iid.clone() else {
                return Ok(Outcome::Nothing);
            };

            // §15-8-3-7: the red Tamer is chosen from the hand the cost left behind.
            let cands: Vec<usize> = ctx
                .game
                .own_hand()
                .iter()
                .enumerate()
                .filter(|(_, c)| ctx.registry.get(c).is_some_and(red_tamer_with_inherited))
                .map(|(i, _)| i)
                .collect();
            let opts: Vec<CardId> = cands
                .iter()
                .filter_map(|&i| ctx.game.own_hand().get(i).cloned())
                .collect();
            if opts.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let Some(&pos) = ctx
                .for_play(
                    p,
                    CardZone::Hand,
                    ctx.pick_from_cards_prompt(opts, 0, 1, &PLAY_PICK),
                )?
                .first()
            else {
                return Ok(Outcome::Nothing);
            };
            let Some(&hand_index) = cands.get(pos) else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::then_sequence(
                vec![Op::PlayCardFromZone {
                    player: p,
                    zone: Zone::Hand,
                    index: hand_index,
                    payment: Payment::WithoutPaying,
                    trigger_on_play: true,
                    then_grant: None,
                    enters_suspended: false,
                }],
                move |_ctx, applied| {
                    let Some(played_iid) = applied.played().first().cloned() else {
                        return Ok(Outcome::Nothing); // the play was blocked
                    };
                    // "place this Digimon under the played Tamer" (§4-4-2 bottom dv card).
                    Ok(Outcome::Sequence(vec![Op::PlaceUnderAsDigivolution {
                        source: me,
                        host: played_iid,
                    }]))
                },
            ))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT21-012",
    name: "フレイモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    form: Form::Hybrid,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::WIZARD],
    attribute: Attribute::Variable,
    effect_texts: &[EffectText {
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
            "[Main] By suspending this Digimon, you may play 1 red Tamer card with inherited effects from your hand without paying the cost. If you did, place this Digimon under the played Tamer.",
            "【メイン】このデジモンをレストさせることで、自分の手札から、進化元効果を持つ赤のテイマーカード1枚をコストを支払わずに登場できる。そうしたなら、このデジモンを登場したテイマーの下に置く。",
            "【主要】使此數碼寶貝休息，並從我方手牌中，1張持有進化元效果的紅色馴獸師卡不需耗費消耗值即可登場。若有進行此動作，將此數碼寶貝放置在登場的馴獸師下面。",
            "【主要】可将此数码宝贝转换为休息状态，并可以从我方的手牌中，不支付费用登场1张拥有进化源效果的红色驯兽师卡牌。若那样做的话，则将此数码宝贝置于登场的驯兽师下方。",
        ),
    }],
    effects: &[Effect::staged(
        When::Main,
        StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            // §15-8-4-4-1: an activation-type box may only be declared while its cost can be
            // performed — an already-suspended or suspend-locked source cannot pay.
            condition: Some(EffectCondition::AtActivation(|ctx| {
                ctx.self_iid.clone().is_some_and(|me| {
                    !is_suspended(ctx.game, &me) && !ctx.restricted(&me, Restriction::Suspend)
                })
            })),
            stages: &MAIN_PLAY_TAMER_UNDER_SELF_STAGES,
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Dp(2000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static RED_TAMER: CardDef = CardDef {
        number: "T-RT",
        name: "Redtamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        // an inherited box so it qualifies as "with inherited effects".
        persistent: &[Persistent {
            active_at: ActiveAt::Inherited,
            scope: Scope::This,
            turn: TurnScope::YourTurn,
            apply: PersistentApply::DpAndKeyword(|_| vec![Modifier::Dp(1000)]),
        }],
        ..CardDef::EMPTY
    };
    static SEC_ONLY_TAMER: CardDef = CardDef {
        number: "T-ST",
        name: "Sectamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        // [Security]-only — NOT "with inherited effects".
        effects: &[Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::PlayThisSecurityCard,
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // [Main]: suspend Flamemon → play the red Tamer with inherited free → Flamemon goes under it.
    #[test]
    fn plays_tamer_and_places_self_under() {
        let reg = Registry::new(vec![&CARD, &RED_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT21-012"], false));
        g.players[0].hand = vec!["T-RT".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        // Flamemon (iid 1) left the battle as a top card; the played Tamer (iid 30) now has Flamemon under it.
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Flamemon left as a top card"
        );
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 30)
            .expect("played Tamer");
        assert_eq!(
            tamer.stack_top().map(String::as_str),
            Some("T-RT"),
            "Tamer is the top"
        );
        assert!(
            tamer.stack().contains(&"BT21-012".to_string()),
            "Flamemon is now a digivolution card under it"
        );
        assert!(
            c.players[0].hand.is_empty(),
            "the Tamer was played from hand"
        );
    }

    // Already suspended → the cost is unpayable → no play.
    #[test]
    fn unpayable_when_suspended() {
        let reg = Registry::new(vec![&CARD, &RED_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT21-012"], true)); // already suspended
        g.players[0].hand = vec!["T-RT".into()];
        let mut e = Engine::new(g, &reg);
        if crate::legal_actions(e.committed(), &reg)
            .expect("board query settles")
            .iter()
            .any(|a| matches!(a, Action::ActivateMain { iid: 1 }))
        {
            let r = e.act(Action::ActivateMain { iid: 1 });
            assert_eq!(r, StepResult::Idle);
        }
        assert_eq!(
            e.committed().players[0].hand.len(),
            1,
            "no play (cost unpayable)"
        );
    }

    // §15-7-5: a [Security]-only Tamer is NOT "with inherited effects", so the benefit has no
    // candidate — but the suspend cost is still offered, and answering yes really pays it.
    #[test]
    fn the_suspend_gate_is_offered_with_only_a_security_only_tamer() {
        let reg = Registry::new(vec![&CARD, &SEC_ONLY_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT21-012"], false));
        g.players[0].hand = vec!["T-ST".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && d.prompt.processing_label.as_ref().or(d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref()))
                    == Some(&PLAY_GATE)
                && d.prompt.intent == PickIntent::MayActivate
            {
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&PLAY_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(true))
                }
                _ => e.answer_choice(Answer::Indices(vec![])),
            };
        }
        assert!(
            saw_gate,
            "the suspend gate was offered with an empty benefit"
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.iid == 1 && i.suspended),
            "the cost was really paid"
        );
        assert_eq!(c.players[0].hand.len(), 1, "the Tamer stays (not playable)");
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was paid, so no processing-condition-unmet"
        );
    }

    // The Tamer play is BLOCKED (BT20-020's `cant_play_tamer_by_effect` lock). The suspend
    // cost still resolves, but there is no "played Tamer", so this Digimon must not bury itself under
    // whichever instance took the number the blocked play left free.
    #[test]
    fn a_blocked_tamer_play_buries_this_digimon_under_nobody() {
        let reg = Registry::new(vec![&CARD, &RED_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.cant_play_tamer_by_effect = Some(0);
        g.players[0].battle.push(inst(1, &["BT21-012"], false));
        g.players[0].hand = vec!["T-RT".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-RT"),
            "the Tamer lock blocked the play — the Tamer stayed in hand"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.iid == 1 && i.stack_top().map(String::as_str) == Some("BT21-012")),
            "Flamemon is still its own top card — it was not placed under a stranger"
        );
    }

    fn suspend_locked(mut i: Instance) -> Instance {
        i.buffs_mut().push(Buff::rule(
            BuffKind::Restrict(Restriction::Suspend),
            crate::DurationData::ThisTurn,
        ));
        i
    }

    // §15-8-4-4-1: an activation-type box is not declarable while its cost cannot be performed.
    #[test]
    fn main_not_offered_while_suspend_locked() {
        let reg = Registry::new(vec![&CARD, &RED_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0]
            .battle
            .push(suspend_locked(inst(1, &["BT21-012"], false)));
        g.players[0].hand = vec!["T-RT".into()];
        let legal = crate::legal_actions(&g, &reg).expect("board query settles");
        assert!(
            !legal
                .iter()
                .any(|a| matches!(a, Action::ActivateMain { iid: 1 })),
            "a suspend-locked Digimon cannot declare the [Main]: {legal:?}"
        );
    }

    #[test]
    fn paid_cost_can_decline_benefit() {
        for seat in [0, 1] {
            let reg = Registry::new(vec![&CARD, &RED_TAMER]);
            let mut g = crate::cards::common::choice_obligation_game(5, 30);
            g.players[0].battle.push(inst(1, &["BT21-012"], false));
            g.players[0].hand = vec!["T-RT".into()];
            let mut e = Engine::new(crate::cards::common::choice_obligation_seat(g, seat), &reg);
            let first = crate::cards::common::act_with_placement_order(
                &mut e,
                Action::ActivateMain { iid: 1 },
            );
            let pending =
                crate::cards::common::choice_obligation_until(&mut e, first, PLAY_PICK.text());
            assert_eq!(pending, StepResult::AwaitDecision);
            assert_eq!(
                crate::cards::common::choice_obligation_decline(&mut e, &reg),
                StepResult::Idle
            );
            let c = e.committed();
            let source = c.players[seat]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .expect("source");
            assert!(source.suspended);
            assert_eq!(source.stack_top().map(String::as_str), Some("BT21-012"));
            assert!(c.players[seat].hand.iter().any(|v| v == "T-RT"));
            assert_eq!(c.players[seat].battle.len(), 1);
        }
    }
}
