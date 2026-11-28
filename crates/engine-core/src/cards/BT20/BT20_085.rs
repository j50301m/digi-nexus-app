//! BT20-085 Shoto Kazama（風真照人） — Tamer / Green / play cost 3 / [LIBERATOR].
//! [Effect]
//!   [Start of Your Main Phase] By returning this Tamer to the bottom of the deck, you may play 1
//!     [Shoto Kazama] from your hand without paying the cost. Then, if you don't have a Digimon, you
//!     may play 1 level 3 Digimon card with [Avian] or [Bird] in any of its traits from your trash
//!     without paying the cost.
//!   [End of Your Turn] By suspending this Tamer, suspend 1 of your opponent's Digimon and, until the
//!     end of their turn, 1 of your Digimon with the [Vortex Warriors] trait gets +2000 DP.
//! [Inherited] (none)
//! [Security] [Security] Play this card without paying the cost.
//!
//! References: Q5553, Q5554.

use crate::card_query::catalog::bt20_085 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt20_085::RETURN_GATE;

use crate::decision::prompt::catalog::bt20_085::EOT_SUSPEND_GATE;
use crate::decision::prompt::catalog::bt20_085::SUSPEND_OPP_PICK;
use crate::decision::prompt::catalog::bt20_085::VORTEX_PICK;

/// "1 [Shoto Kazama]" — by name (alias-aware).
fn is_shoto(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Tamer && query::NAME_EXACT_1.matches(&d)
}

/// 「特徴に「鳥」を含むLv.3のデジモンカード」.
fn lv3_avian_or_bird(d: &impl CardTraits) -> bool {
    d.is_digimon_card() && d.is_level(3) && d.matches_trait(&query::TRAIT_CONTAINS_AVIAN_BIRD)
}

/// "your Digimon with the [Vortex Warriors] trait".
fn vortex_warrior(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::bt20_085::TRAIT_EXACT_1.matches(&d)
}

const START_OF_MAIN_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.game.turn() != ctx.controller {
            return false; // [Start of YOUR Main Phase]
        }
        let Some(_me) = ctx.self_iid.clone() else {
            return false;
        };
        // Return prevention can stop this cost; Paid requires the actual departure.

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&RETURN_GATE),
        payment: CostPlan::One(CostPart::ReturnSelfToDeckBottom),
        benefit: &EffectStage::Process(|ctx, _input| {
            if let Some(play) = pick_free_play_from_zones_step(ctx, &[Zone::Hand], is_shoto)? {
                Ok(Outcome::then_sequence(vec![play], |ctx, _| play_bird(ctx)))
            } else {
                play_bird(ctx)
            }
        }),
    }),
};

fn play_bird(ctx: &Ctx) -> RunResult {
    if controls_field_digimon(ctx.game, ctx.registry, ctx.controller, |d| d.is_digimon()) {
        return Ok(Outcome::Nothing);
    }
    play_one_card_from_zones_step(ctx, &[Zone::Trash], |d| lv3_avian_or_bird(&d))
}

/// The controller's [Vortex Warriors] Digimon.
fn vortex_warriors(ctx: &Ctx) -> Vec<Iid> {
    ctx.all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|iid| top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| vortex_warrior(&d)))
        .collect()
}

const END_OF_TURN_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.game.turn() != ctx.controller {
            return false; // [End of YOUR Turn]
        }
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // §15-7 "by suspending this Tamer" (optional cost; fail-closed when suspended / restricted).
        if is_suspended(ctx.game, &me) || ctx.restricted(&me, Restriction::Suspend) {
            return false;
        }
        // §15-7-5: the two benefit pools (an opponent Digimon to suspend, a [Vortex Warriors] Digimon to
        // buff) are read in the continuation — an empty board does not withhold the offer.
        // "by suspending this Tamer" — the §15-7 cost gate (declining = no effect).

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&EOT_SUSPEND_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            if let Some(opp) =
                ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &SUSPEND_OPP_PICK)?
            {
                Ok(Outcome::then_sequence(
                    vec![Op::Suspend { iid: opp }],
                    |ctx, _| buff_vortex(ctx),
                ))
            } else {
                buff_vortex(ctx)
            }
        }),
    }),
};

fn buff_vortex(ctx: &Ctx) -> RunResult {
    Ok(
        match ctx
            .pick_from_iids_prompt(vortex_warriors(ctx), 1, 1, &VORTEX_PICK)?
            .first()
        {
            Some(iid) => Outcome::Sequence(vec![Op::ModifyDp {
                iid: iid.clone(),
                delta: 2000,
                duration: until_their_turn_end(ctx),
            }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "BT20-085",
    name: "風真照人",
    card_type: CardType::Tamer,
    colors: &[Color::Green],
    play_cost: CardNumber::new(3),
    traits: &[crate::TypeTrait::LIBERATOR],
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
                "[Start of Your Main Phase]",
                "【自分のメインフェイズ開始時】",
                "【我方主要階段開始時】",
                "【我方的主要阶段开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] By returning this Tamer to the bottom of the deck, you may play 1 [Shoto Kazama] from your hand without paying the cost. Then, if you don't have a Digimon, you may play 1 level 3 Digimon card with [Avian] or [Bird] in any of its traits from your trash without paying the cost.",
                "【自分のメインフェイズ開始時】このテイマーをデッキの下に戻すことで、自分の手札から、「風真照人」1枚をコストを支払わずに登場できる。その後、自分のデジモンがいないなら、自分のトラッシュから、特徴に「鳥」を含むLv.3のデジモンカード1枚をコストを支払わずに登場できる。",
                "【我方主要階段開始時】將此馴獸師放回卡組下面，從我方手牌中，1張「風真照人」不需耗費消耗值即可登場。之後，若場上不存在我方數碼寶貝，從我方廢卡區中，1張含有「鳥」特徵Lv.3的數碼寶貝卡不需耗費消耗值即可登場。",
                "【我方的主要阶段开始时】可将此驯兽师放回到卡组最下方，并可以从我方的手牌中，不支付费用登场1张“风真照人”。此后，若我方的场上不存在数码宝贝，则可以从我方的废弃区中，不支付费用登场1张特征中包含“鸟”的Lv.3数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Your Turn]",
                "【自分のターン終了時】",
                "【我方回合結束時】",
                "【我方的回合结束时】",
            )),
            text: PromptText::new(
                "[End of Your Turn] By suspending this Tamer, suspend 1 of your opponent's Digimon and, until the end of their turn, 1 of your Digimon with the [Vortex Warriors] trait gets +2000 DP.",
                "【自分のターン終了時】このテイマーをレストさせることで、相手のデジモン1体をレストさせ、相手のターン終了まで、特徴に「ヴォルテクスウォリアー」を持つ自分のデジモン1体をDP+2000。",
                "【我方回合結束時】使此馴獸師休息，並使對方1隻數碼寶貝休息，在對方回合結束前，我方1隻擁有「渦旋戰士」特徵的數碼寶貝的DP值+2000。",
                "【我方的回合结束时】可将此驯兽师转换为休息状态，并将对方的1只数码宝贝转换为休息状态，且直到对方的回合结束为止，我方1只拥有“旋风战士”特征的数码宝贝DP+2000。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::StartOf(Phase::Main),
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &START_OF_MAIN_STAGES,
            },
        ),
        Effect::staged(
            When::EndOfTurn,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &END_OF_TURN_STAGES,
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

    // A Lv.3 [Bird]-trait Digimon (the trash play candidate).
    static BIRD3: CardDef = CardDef {
        number: "T-BIRD3",
        name: "Birdmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::BIRD],
        ..CardDef::EMPTY
    };
    // A [Vortex Warriors] Digimon (the +2000 DP recipient).
    static VORTEX: CardDef = CardDef {
        number: "T-VTX",
        name: "Vortexmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        traits: &[crate::TypeTrait::VORTEX_WARRIORS],
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [Start of Your Main Phase]: pay the return cost, play [Shoto Kazama] from hand, then (no Digimon)
    // play a Lv.3 [Bird] from trash.
    #[test]
    fn returns_self_plays_shoto_then_bird_from_trash() {
        let reg = Registry::new(vec![&CARD, &BIRD3, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding; // advance into Main → StartOf(Main) fires
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT20-085"], false)); // this Tamer
        g.players[0].hand = vec!["BT20-085".into()]; // a [Shoto Kazama] to play
        g.players[0].trash = vec!["T-BIRD3".into()]; // a Lv.3 [Bird] to play
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let d = e.decision().expect("decision");
            if matches!(&d.kind, DecisionKind::ChooseCards { zones, .. } if zones.contains(&CardZone::Trash))
            {
                assert!(!e.game().players[0].battle.iter().any(|i| i.iid == 1));
                assert_eq!(
                    e.game().players[0].deck.first().map(|card| card.as_str()),
                    Some("BT20-085")
                );
                assert!(e.game().players[0].hand.is_empty());
                assert!(
                    e.game().players[0]
                        .battle
                        .iter()
                        .any(|i| i.iid == 30
                            && i.stack_top().map(String::as_str) == Some("BT20-085"))
                );
                assert_eq!(e.game().players[0].trash, ["T-BIRD3"]);
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // The original Tamer (iid 1) was returned to the deck bottom.
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the original Tamer left the field"
        );
        assert_eq!(
            c.players[0].deck.last().map(|card| card.as_str()),
            Some("BT20-085"),
            "returned to deck bottom"
        );
        // A new [Shoto Kazama] played from hand + a [Bird] played from trash.
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT20-085")),
            "[Shoto Kazama] played from hand"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-BIRD3")),
            "the Lv.3 [Bird] played from trash"
        );
    }

    // REVERT-PROOF: declining the return cost → no return, no plays (Q5553).
    #[test]
    fn declining_return_cost_does_nothing() {
        let reg = Registry::new(vec![&CARD, &BIRD3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT20-085"], false));
        g.players[0].hand = vec!["BT20-085".into()];
        g.players[0].trash = vec!["T-BIRD3".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false)); // decline the return gate
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "the Tamer stayed (cost not paid)"
        );
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-BIRD3")),
            "no trash play"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-BIRD3"),
            "the [Bird] stayed in trash"
        );
    }

    // [Start of Your Main Phase]: if you DO have a Digimon, the "then play a [Bird] from trash" is skipped.
    #[test]
    fn bird_play_skipped_when_you_have_a_digimon() {
        let reg = Registry::new(vec![&CARD, &BIRD3, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT20-085"], false)); // the Tamer
        g.players[0].battle.push(inst(2, &["T-PLAIN"], false)); // a Digimon → blocks the trash play
        g.players[0].hand = vec![];
        g.players[0].trash = vec!["T-BIRD3".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true)); // pay return; no [Shoto] in hand, Digimon present → no Bird
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-BIRD3"),
            "the [Bird] stayed (you control a Digimon)"
        );
    }

    // [End of Your Turn]: by suspending the Tamer, suspend an opponent Digimon + buff a [Vortex Warriors].
    #[test]
    fn end_of_turn_suspends_opponent_and_buffs_vortex() {
        let reg = Registry::new(vec![&CARD, &VORTEX, &OPP, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT20-085"], false)); // the Tamer (unsuspended)
        g.players[0].battle.push(inst(2, &["T-VTX"], false)); // a [Vortex Warriors] Digimon
        g.players[1].battle.push(inst(9, &["T-OPP"], false)); // an opponent Digimon (unsuspended)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass);
        // `Pass` ends p0's turn: the [End of Your Turn] effect fires, THEN handover auto-advances into
        // p1's turn (its Unsuspend phase). The effect's opponent-suspend lands on p1's Digimon, which
        // p1's own §6-2-1 unsuspend then clears — so the suspend is observable in the EVENT LOG (it
        // happened), not in the final committed board state. The Tamer's self-suspend (cost) persists
        // because p1's unsuspend touches only p1's cards.
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("decision");
            if d.prompt.label.as_ref() == Some(&VORTEX_PICK) {
                assert!(
                    e.game().players[0]
                        .battle
                        .iter()
                        .any(|i| i.iid == 1 && i.suspended)
                );
                assert!(
                    e.game().players[1]
                        .battle
                        .iter()
                        .any(|i| i.iid == 9 && i.suspended)
                );
                assert_eq!(crate::effective_dp(e.game(), &reg, 2), 8000);
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&9) => {
                    e.answer_choice(Answer::Iids(vec![9]))
                }
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(vec![options[0]]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        // The effect issued the opponent-suspend on iid 9 (then p1's unsuspend cleared it at handover).
        assert!(
            e.events().iter().any(|ev| matches!(
                ev,
                ClientEvent::SuspendChanged { card, suspended: true } if card.iid == Some(9)
            )),
            "the opponent's Digimon was suspended by the effect"
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "the Tamer suspended as the cost (p1's unsuspend doesn't touch p0's cards)"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 2),
            8000 + 2000,
            "the [Vortex Warriors] Digimon got +2000 DP (until the opponent's turn ends)"
        );
    }

    // §15-7-5: with no opponent Digimon and no [Vortex Warriors] Digimon the gate is still offered,
    // and saying yes really suspends this Tamer.
    #[test]
    fn the_eot_gate_is_offered_with_no_target_and_no_vortex() {
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT20-085"], false)); // the Tamer alone
        // No opponent Digimon and no [Vortex Warriors] Digimon → both benefits are empty.
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass);
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("decision").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && d.prompt.processing_label.as_ref().or(d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref()))
                    == Some(&EOT_SUSPEND_GATE)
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
                        == Some(&EOT_SUSPEND_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(true))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(saw_gate, "the suspend gate was offered with empty benefits");
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "the cost was really paid"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was paid, so no processing-condition-unmet"
        );
    }

    // [Security]: play this Tamer for free.
    #[test]
    fn security_plays_tamer_free() {
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, &["T-PLAIN"], false));
        g.players[0].security = vec!["BT20-085".into()];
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
                .any(|i| i.stack_top().map(String::as_str) == Some("BT20-085")),
            "Shoto Kazama played from security for free"
        );
    }
    #[test]
    fn declined_or_absent_shoto_still_offers_optional_bird_after_payment() {
        for shoto_in_hand in [false, true] {
            for play_bird in [false, true] {
                let reg = Registry::new(vec![&CARD, &BIRD3]);
                let mut g = Game::new();
                g.turn = 0;
                g.phase = Phase::Breeding;
                g.turn_count = 4;
                g.memory = 5;
                g.next_iid = 30;
                g.players[0].battle.push(inst(1, &["BT20-085"], false));
                if shoto_in_hand {
                    g.players[0].hand.push("BT20-085".into());
                }
                g.players[0].trash.push("T-BIRD3".into());
                let mut e = Engine::new(g, &reg);
                let mut r = e.act(Action::AdvancePhase);
                let mut bird_gates = 0;
                for _ in 0..20 {
                    if r != StepResult::AwaitDecision {
                        break;
                    }
                    let d = e.decision().expect("decision").clone();
                    r = match d.kind.selection_kind().clone() {
                        DecisionKind::ChooseCards { options, .. } => {
                            let yes = if options.iter().any(|card| card == "T-BIRD3") {
                                bird_gates += 1;
                                assert!(e.game().players[0].battle.is_empty());
                                assert_eq!(
                                    e.game().players[0].deck.first().map(|card| card.as_str()),
                                    Some("BT20-085")
                                );
                                play_bird
                            } else {
                                d.prompt
                                    .processing_label
                                    .as_ref()
                                    .or(d.prompt.label.as_ref())
                                    == Some(&RETURN_GATE)
                            };
                            e.answer_choice(Answer::Indices(if yes { vec![0] } else { vec![] }))
                        }
                        DecisionKind::YesNo | DecisionKind::Confirm => {
                            e.answer_choice(Answer::Bool(true))
                        }
                        DecisionKind::ChoosePendingEffect { options } => {
                            e.answer_choice(Answer::Number(options.len() as i32))
                        }
                        other => panic!("unexpected decision: {other:?}"),
                    };
                }
                assert_eq!(r, StepResult::Idle);
                assert_eq!(bird_gates, 1);
                let c = e.committed();
                assert_eq!(c.memory, 5);
                assert_eq!(c.players[0].hand.len(), usize::from(shoto_in_hand));
                assert_eq!(c.players[0].battle.len(), usize::from(play_bird));
                assert_eq!(c.players[0].trash.len(), usize::from(!play_bird));
            }
        }
    }
}
