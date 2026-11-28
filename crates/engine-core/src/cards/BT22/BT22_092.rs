//! BT22-092 Jimmy KEN（ジミィKEN） — Tamer / Purple / play cost 4 / [CS].
//! [Effect]
//!   [Start of Your Turn] If you have 2 or less memory, set it to 3.
//!   [Your Turn] When your Digimon are played or digivolve, if any of them have the [Flame] or [CS]
//!     trait, by suspending this Tamer, activate 1 of those Digimon's [Main] effects. If this activated
//!     any effect, gain 1 memory.
//! [Inherited] (none)
//! [Security] [Security] Play this card without paying the cost.
//! Q&A: Q4962 — activating BT22-010 Meramon's own printed top [Main] via this box is the common case
//!   (works). Q4963 — a [Main] [Once Per Turn] effect activated this way still can't activate again the
//!   same turn (the OPT throttle is on the invoked box, not this Tamer — intrinsic to the pending run).
//!   Q4961: the target's held Main effects include inherited and absorbed boxes; the shared
//!   invocation collector uses the same ownership surfaces as ordinary triggers.
//!
//! References: §15-7-2, §15-7-5.

use crate::cards::prelude::*;
use crate::decision::prompt::catalog::bt22_092::INVOKE_PICK;

use crate::decision::prompt::catalog::bt22_092::ACTIVATE_GATE;

/// A [Flame]- or [CS]-trait field Digimon (the play/digivolve trigger predicate).
fn flame_or_cs(d: &FieldCard<'_>) -> bool {
    d.is_digimon()
        && (crate::card_query::catalog::bt22_092::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::bt22_092::TRAIT_EXACT_2.matches(&d))
}

/// The shared body for both timings: by suspending this Tamer, activate `target`'s [Main] effect and
/// gain 1 memory.
static SUSPEND_ACTIVATE_MAIN: Capture<(), Vec<Iid>> = Capture::new(
    |ctx, _| {
        if ctx.game.turn() != ctx.controller {
            return Ok(None);
        }
        let subjects: Vec<_> = match ctx.event.clone() {
            Event::Digivolved { iid, .. } => vec![iid],
            _ => ctx
                .event
                .digimon_plays()
                .filter(|play| play.player == ctx.controller)
                .map(|play| play.iid.clone())
                .collect(),
        };
        let subjects: Vec<_> = subjects
            .into_iter()
            .filter(|iid| {
                top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| flame_or_cs(&d))
            })
            .collect();
        Ok((!subjects.is_empty()).then_some(subjects))
    },
    &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&ACTIVATE_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, input| {
            let candidates = input
                .captured()
                .iter()
                .filter(|&iid| ctx.has_invocable_held_effect(iid, When::Main))
                .cloned()
                .collect();
            let Some(target) = pick_one_surviving_member(ctx, candidates, &INVOKE_PICK)? else {
                return Ok(Outcome::Nothing);
            };
            let p = ctx.controller;
            // "If this activated any effect, gain 1 memory." — judged by what the op REPORTED,
            // never by a second scan of the board it acted on.
            Ok(Outcome::then_sequence(
                vec![Op::ActivateEffectBox {
                    target_iid: target,
                    invocation: EffectInvocation {
                        as_this_effect: None,

                        all_boxes: false,
                        under_card: None,
                        optional: false,
                    },
                    when: When::Main,
                    include_under: false,
                    only_bottom: false,
                    only_top_under: false,
                }],
                move |_ctx, applied| {
                    if !applied.took_effect(0) {
                        return Ok(Outcome::Nothing);
                    }
                    Ok(Outcome::Sequence(vec![Op::GainMemory {
                        player: p,
                        delta: 1,
                    }]))
                },
            ))
        }),
    }),
);
static SUSPEND_ACTIVATE_MAIN_STAGES: EffectStage = SUSPEND_ACTIVATE_MAIN.stage();

pub static CARD: CardDef = CardDef {
    number: "BT22-092",
    name: "ジミィKEN",
    card_type: CardType::Tamer,
    colors: &[Color::Purple],
    play_cost: CardNumber::new(4),
    traits: &[crate::TypeTrait::CS],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-play",
            registrations: &[3],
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
                "[Start of Your Turn]",
                "【自分のターン開始時】",
                "【我方回合開始時】",
                "【我方的回合开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Turn] If you have 2 or less memory, set it to 3.",
                "【自分のターン開始時】メモリーが2以下なら、3にする。",
                "【我方回合開始時】記憶體在2以下時，會變成3。",
                "【我方的回合开始时】若内存值不多于2，则将内存值变为3。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[2, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When your Digimon are played or digivolve, if any of them have the [Flame] or [CS] trait, by suspending this Tamer, activate 1 of those Digimon's [Main] effects. If this activated any effect, gain 1 memory.",
                "【自分のターン】自分のデジモンが登場/進化したとき、そのデジモンが特徴に「火炎型」/「CS」を持つなら、このテイマーをレストさせることで、そのデジモンの【メイン】効果1つを発揮する。この効果で発揮したなら、メモリー+1。",
                "【我方回合】我方數碼寶貝登場/進化時，若該數碼寶貝擁有「火焰型」/「CS」特徵，使此馴獸師休息，並發揮該數碼寶貝1項【主要】效果。若以此效果發揮，記憶體+1。",
                "【我方的回合】当我方的数码宝贝登场/进化时，若该数码宝贝拥有“火炎型”/“CS”特征，则可将此驯兽师转换为休息状态，并发动该数码宝贝的1个【主要】效果。若通过此效果发动，则内存值+1。",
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
                run: |ctx| {
                    if ctx.memory_for(ctx.controller) > 2 {
                        return Ok(Outcome::Nothing);
                    }
                    Ok(Outcome::Sequence(vec![Op::SetMemory {
                        player: ctx.controller,
                        value: 3,
                    }]))
                },
            },
        ),
        Effect::staged(
            When::WhenPlayed,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &SUSPEND_ACTIVATE_MAIN_STAGES,
            },
        ),
        Effect::staged(
            When::WhenYouDigivolve,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &SUSPEND_ACTIVATE_MAIN_STAGES,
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

    // A [Flame] Digimon with a [Main] effect that gains 1 memory (so we can see the activation happen).
    static FLAME: CardDef = CardDef {
        number: "T-FLM",
        name: "フレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(0),
        traits: &[crate::TypeTrait::FLAME],
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::GainMemory {
                            player: ctx.controller,
                            delta: 2,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    // A [Flame] Digimon with NO [Main] box — activating it gains nothing, so no suspend/no memory.
    static PLAIN_FLAME: CardDef = CardDef {
        number: "T-PF",
        name: "PlainFlame",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(0),
        traits: &[crate::TypeTrait::FLAME],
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

    // Playing a [Flame] Digimon with a [Main] box → suspend Jimmy, activate that [Main], gain 1 memory.
    #[test]
    fn play_flame_activates_main_and_gains_memory() {
        let reg = Registry::new(vec![&CARD, &FLAME, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT22-092"])); // Jimmy unsuspended
        g.players[0].hand = vec!["T-FLM".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mem_before = 5;
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "Jimmy suspended as the cost"
        );
        // +2 from the activated [Main] AND +1 from "activated any effect".
        assert_eq!(
            crate::memory_from(c, 0),
            mem_before + 2 + 1,
            "activated [Main] (+2) and the +1 memory"
        );
    }

    // §15-7-5: a [Flame] Digimon with NO [Main] box leaves the benefit empty, but the suspend is
    // still offered and still paid — and "if this activated any effect" then withholds the memory.
    #[test]
    fn the_activate_gate_is_offered_without_a_main_box() {
        let reg = Registry::new(vec![&CARD, &PLAIN_FLAME, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT22-092"]));
        g.players[0].hand = vec!["T-PF".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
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
                    == Some(&ACTIVATE_GATE)
                && d.prompt.intent == PickIntent::MayActivate
            {
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&ACTIVATE_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(
            saw_gate,
            "the gate was offered with no [Main] box to activate"
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "the cost was really paid — Jimmy suspended"
        );
        assert_eq!(
            crate::memory_from(c, 0),
            5,
            "nothing was activated, so no memory was gained"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was performed, so nothing reports an unmet processing condition"
        );
    }

    // "If this activated any effect, gain 1 memory." — both directions of the ACTIVATION REPORT
    // (`applied.took_effect`), in one place: a target with a [Main] box activates it (+2 from that
    // box, +1 from this clause); one without it activates nothing and gains nothing.
    #[test]
    fn memory_follows_the_activation_report() {
        for (target, expect_gain) in [("T-FLM", 3), ("T-PF", 0)] {
            let reg = Registry::new(vec![&CARD, &FLAME, &PLAIN_FLAME, &FILLER]);
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 6;
            g.memory = 5;
            g.next_iid = 40;
            g.players[0].battle.push(inst(1, &["BT22-092"]));
            g.players[0].hand = vec![target.into()];
            g.players[0].deck = vec!["T-FILL".into(); 3];
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
            let mut guard = 0;
            while r == StepResult::AwaitDecision && guard < 20 {
                guard += 1;
                r = e.answer_choice(Answer::Bool(true));
            }
            let c = e.committed();
            assert!(
                c.players[0]
                    .battle
                    .iter()
                    .find(|i| i.iid == 1)
                    .is_some_and(|i| i.suspended),
                "the cost was paid either way ({target})"
            );
            assert_eq!(
                crate::memory_from(c, 0),
                5 + expect_gain,
                "the memory follows what the activation reported ({target})"
            );
        }
    }

    // [Start of Your Turn] (effect index 0) with low memory: set to 3.
    #[test]
    fn start_of_turn_sets_memory_three() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Unsuspend;
        g.turn_count = 4;
        g.memory = 1;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT22-092"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::AdvancePhase, &[]);
        assert_eq!(e.committed().memory, 3);
    }

    // [Your Turn] `WhenYouDigivolve` (effect index 2): digivolving into a [Flame] Digimon with a
    // [Main] box → suspend Jimmy, activate that [Main], gain 1 memory.
    #[test]
    fn digivolve_into_flame_activates_main_and_gains_memory() {
        static FLAME_DGV: CardDef = CardDef {
            number: "T-FLD",
            name: "FlameDgvmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            traits: &[crate::TypeTrait::FLAME],
            digivolve: &[DigivolveReq {
                colors: &[Color::Red],
                level: Some(3),
                cost: 3,
                ..DigivolveReq::EMPTY
            }],
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::GainMemory {
                                player: ctx.controller,
                                delta: 2,
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        static RED3: CardDef = CardDef {
            number: "T-RD3",
            name: "Red3mon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &FLAME_DGV, &RED3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT22-092"])); // Jimmy, unsuspended
        g.players[0].battle.push(inst(2, &["T-RD3"])); // Red Lv.3 digivolve source
        g.players[0].hand = vec!["T-FLD".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 2,
            },
            &[Answer::Bool(true)],
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "Jimmy suspended as the cost"
        );
        assert_eq!(
            crate::memory_from(c, 0),
            5 - 3 + 2 + 1,
            "paid digivolve cost 3, activated [Main] (+2), and the +1 memory"
        );
    }

    // [Security] (effect index 3): a checked Jimmy is played to the field for free.
    #[test]
    fn security_plays_the_tamer_free() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 1; // p1 attacks p0 (the security owner)
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        g.players[1].battle.push(inst(1, &["T-FILL"])); // attacker
        g.players[0].security = vec!["BT22-092".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[],
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["BT22-092".to_string()]),
            "Jimmy entered the field as a Tamer from security"
        );
    }
}
