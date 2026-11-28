//! BT14-013 Tyrannomon（ティラノモン） — Digimon / Red,Green / Lv.4 / DP 5000 / play 5 / digivolve Red,Green 3 from
//!   Lv.3 / Champion / Data / [Dinosaur].
//! Effect: [Start of Your Main Phase] For the turn, when this Digimon would digivolve into a card
//!           with [Tyrannomon] in its name, or the [Dinosaur] or [Ceratopsian] trait, reduce the
//!           digivolution cost by 1.
//! Inherited: [End of Your Turn][Once Per Turn] If this Digimon has [Tyrannomon] in its name, or the
//!           [Dinosaur] or [Ceratopsian] trait, it may attack.
//! Security: (none)
//! Q&A: Q2375 — the reduction continues until the end of the turn, applying to EVERY qualifying
//!      digivolution that turn (so a Tyrannomon→Lv5→Lv6 chain reduces each step). Q2376 — the
//!      inherited may-attack does NOT let a suspended / can't-attack Digimon attack. Q2378 — with 2
//!      carriers, only the 1st attacks (the 2nd activation fails while the 1st is still attacking).
//!
//! - StartMain installs a ThisTurn WouldDigivolve effect on this instance. The grant survives
//!   burial and applies to every matching evolution this turn, without changing unrelated
//!   instances or granting a discount to a Tyrannomon that missed this timing.

use crate::card_query::catalog::bt14_013 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt14_013::EOT_ATTACK_GATE;

/// "[Tyrannomon] in its name, or the [Dinosaur] or [Ceratopsian] trait" — read off a `CardDef`.
fn tyrannomon_dino_cerato(d: &impl CardTraits) -> bool {
    d.matches_name(&query::PRINTED_1)
        || (crate::card_query::catalog::bt14_013::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::bt14_013::TRAIT_EXACT_2.matches(&d))
}

fn inherited_eot_may_attack(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "If this Digimon has [Tyrannomon] in its name, or the [Dinosaur] or [Ceratopsian] trait" —
    // read the carrier's effective name/traits (instance-aware).
    let qualifies =
        top_card_def(ctx.game, ctx.registry, &me).is_some_and(|d| tyrannomon_dino_cerato(&d));
    if !qualifies {
        return Ok(Outcome::Nothing);
    }
    // Pre-filter a carrier that can't attack so the gate is never a dead question (the op re-checks).
    // `played_this_turn` (§7-1-2-1 summoning sickness) is a PUBLIC `Instance` field — it carries
    // no card identity, so wall leaves it where it is.
    let Some(inst) = ctx.game.instance(&me) else {
        return Ok(Outcome::Nothing);
    };
    if inst.suspended()
        || (inst.played_this_turn() && !ctx.has_keyword(&me, Property::Rush))
        || ctx.restricted(&me, Restriction::Attack)
        || ctx.restricted(&me, Restriction::Suspend)
    {
        return Ok(Outcome::Nothing);
    }
    if !ctx.activation_gate(&EOT_ATTACK_GATE)? {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::EndOfTurnAttack {
        attacker: me,
        suspend: true,
    }]))
}

fn start_main_discount(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing);
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::GrantEffect {
        targets: vec![me],
        source: CARD.number.into(),
        effect_idx: 2,
        expires: Duration::ThisTurn,
    }]))
}

fn granted_discount(ctx: &Ctx) -> RunResult {
    let Event::WouldDigivolve { iid, ref into, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if ctx.self_iid.clone() != Some(iid)
        || !ctx
            .registry
            .get(into)
            .is_some_and(|d| tyrannomon_dino_cerato(&d))
    {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::replace(Replace::ReduceDigivolveCost(1)))
}

pub static CARD: CardDef = CardDef {
    number: "BT14-013",
    name: "ティラノモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Green],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::DINOSAUR],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[0],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[End of Your Turn][Once Per Turn]",
                "【自分のターン終了時】［ターンに1回］",
                "【我方回合結束時】［每回合1次］",
                "【我方的回合结束时】[每回合1次]",
            )),
            text: PromptText::new(
                "[End of Your Turn][Once Per Turn] If this Digimon has [Tyrannomon] in its name, or the [Dinosaur] or [Ceratopsian] trait, it may attack.",
                "【自分のターン終了時】［ターンに1回］このデジモンが名称に「ティラノモン」を含むか特徴に「恐竜型」/「角竜型」を持つなら、このデジモンでアタックできる。",
                "【我方回合結束時】［每回合1次］若此數碼寶貝名稱包含「巨龍獸」或擁有「恐龍型」/「角龍型」特徵，可使用此數碼寶貝進行攻擊。",
                "【我方的回合结束时】[每回合1次]若此数码宝贝的名称中包含“巨龙兽”或拥有“恐龙型”/“角龙型”特征，则可以用此数码宝贝进行攻击。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Main Phase]",
                "【自分のメインフェイズ開始時】",
                "【我方主要階段開始時】",
                "【我方的主要阶段开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] For the turn, when this Digimon would digivolve into a card with [Tyrannomon] in its name, or the [Dinosaur] or [Ceratopsian] trait, reduce the digivolution cost by 1.",
                "【自分のメインフェイズ開始時】ターン終了まで、このデジモンが名称に「ティラノモン」を含むか特徴に「恐竜型」/「角竜型」を持つカードに進化するとき、支払う進化コスト-1。",
                "【我方主要階段開始時】在回合結束前，此數碼寶貝進化成名稱包含「巨龍獸」或擁有「恐龍型」/「角龍型」特徵的卡片時，耗費進化消耗值-1。",
                "【我方的主要阶段开始时】直到回合结束为止，当此数码宝贝将要进化成名称中包含“巨龙兽”或拥有“恐龙型”/“角龙型”特征的卡牌时，需支付的进化费用-1。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::EndOfTurn,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_eot_may_attack(ctx),
            },
        ),
        Effect::new(
            When::StartOf(Phase::Main),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| start_main_discount(ctx),
            },
        ),
        Effect::new(
            When::WouldDigivolve,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Granted,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| granted_discount(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC3: CardDef = CardDef {
        number: "T-S3",
        name: "Base3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red, Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A Lv.5 [Dinosaur] that digivolves from a Red/Green Lv.4 for cost 4.
    static DINO5: CardDef = CardDef {
        number: "T-D5",
        name: "Dino5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::DINOSAUR],
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // [Your Turn] digivolving the Tyrannomon top into a [Dinosaur] Lv.5 → cost reduced by 1 (4 → 3).
    #[test]
    fn reduces_digivolve_into_dinosaur_by_1() {
        let reg = Registry::new(vec![&CARD, &SRC3, &DINO5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0]
            .battle
            .push(inst(1, &["T-S3", "BT14-013"], false)); // Tyrannomon on top
        g.players[0].hand = vec!["T-D5".into()];
        g.players[0].deck = vec!["T-S3".into()]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        // No cost decision because reduction is flat (no "may").
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(e.committed().memory, 5 - 3, "cost 4 reduced by 1 → paid 3");
    }

    // inherited [End of Your Turn]: a [Dinosaur]-trait carrier may attack at end of turn.
    #[test]
    fn inherited_eot_attacks_when_dinosaur() {
        let reg = Registry::new(vec![&CARD, &DINO5, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 0; // Pass with memory ≤0 hands over the turn → [End of Your Turn] fires first
        g.next_iid = 30;
        // Tyrannomon buried under a [Dinosaur] Lv.5 top (carrier qualifies: [Dinosaur] trait).
        g.players[0]
            .battle
            .push(inst(1, &["BT14-013", "T-D5"], false));
        g.players[1].battle.push(inst(10, &["T-OPP"], true)); // a suspended target to attack
        let mut e = Engine::new(g, &reg);
        // Pass → [End of Your Turn] inherited may-attack fires before handover.
        let mut r = e.act(Action::Pass);
        let mut guard = 0;
        let mut gated = false;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            if crate::card_test_choices::has_offered_selection(&e) {
                gated = true;
            }
            r = match kind {
                // our own labeled yes/no gate → accept
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    gated = true;
                    e.answer_choice(Answer::Bool(true))
                }
                // Op::EndOfTurnAttack target pick (decline / player / Digimon) → attack the Digimon (idx 2)
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(2)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(gated, "the [End of Your Turn] may-attack gate was offered");
        let c = e.committed();
        // The attack happened: the suspended opp lost the 7000-vs-2000 battle (deleted).
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the carrier attacked and beat the 2000 opponent at end of turn"
        );
    }
    #[test]
    fn being_tyrannomon_in_main_does_not_acquire_the_discount() {
        let reg = Registry::new(vec![&CARD, &SRC3, &DINO5]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.players[0]
            .battle
            .push(inst(1, &[SRC3.number, CARD.number], false));
        g.players[0].hand = vec![DINO5.number.into()];
        g.players[0].deck = vec![SRC3.number.into(); 3];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1
            }),
            StepResult::Idle
        );
        assert_eq!(e.game().memory, 1, "no StartMain acquisition: pay printed4");
    }

    static DINO6: CardDef = CardDef {
        number: "T-D6",
        name: "Dino6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        traits: &[crate::TypeTrait::DINOSAUR],
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };

    static DINO7: CardDef = CardDef {
        number: "T-D7",
        name: "Dino7mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(7),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(14),
        traits: &[crate::TypeTrait::DINOSAUR],
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(6),
            cost: 5,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };

    fn decline_turn_end(e: &mut Engine<'_>, mut result: StepResult) {
        for _ in 0..15 {
            if result != StepResult::AwaitDecision {
                break;
            }
            result = match e.decision().unwrap().kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected turn-end decision {other:?}"),
            };
        }
        assert_eq!(result, StepResult::Idle);
    }

    #[test]
    fn start_main_discount_repeats_after_burial_and_restore() {
        let reg = Registry::new(vec![&CARD, &SRC3, &DINO5, &DINO6, &DINO7]);
        let mut g = Game::new();
        g.phase = Phase::Breeding;
        g.turn_count = 5;
        g.memory = 10;
        g.players[0]
            .battle
            .push(inst(1, &[SRC3.number, CARD.number], false));
        g.players[0].hand = vec![
            DINO5.number.into(),
            DINO6.number.into(),
            DINO7.number.into(),
        ];
        g.players[0].deck = vec![SRC3.number.into(); 4];
        g.players[1].deck = vec![SRC3.number.into(); 4];
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        e = Engine::restore(e.snapshot(), &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1
            }),
            StepResult::Idle
        );
        assert_eq!(e.game().memory, 7);
        e = Engine::restore(e.snapshot(), &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1
            }),
            StepResult::Idle
        );
        assert_eq!(
            e.game().memory,
            3,
            "the second evolution also receives its one discount"
        );
        assert_eq!(
            e.game().players[0].battle[0].stack_top().unwrap(),
            DINO6.number
        );
        assert_eq!(e.game().players[0].deck.len(), 2);
        let result = e.act(Action::Pass);
        decline_turn_end(&mut e, result);
        assert_eq!(e.game().turn, 1);
        assert_eq!(e.game().phase, Phase::Main);
        let result = e.act(Action::Pass);
        decline_turn_end(&mut e, result);
        assert_eq!(e.game().phase, Phase::Main);
        assert_eq!(e.game().turn, 0);
        assert_eq!(e.game().memory, 3);
        let result = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        decline_turn_end(&mut e, result);
        assert_eq!(
            e.game().memory,
            -2,
            "the expired grant is not reacquired by a buried Tyrannomon"
        );
        assert_eq!(
            e.game().players[0].battle[0].stack_top().unwrap(),
            DINO7.number
        );
    }
}
