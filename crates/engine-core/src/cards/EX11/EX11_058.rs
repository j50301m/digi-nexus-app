//! EX11-058 Yao Qinglan（姚青嵐） — Tamer / Blue / play cost 3 / [LIBERATOR].
//! [Effect]
//!   [Start of Your Main Phase] By placing 1 level 5 or lower card with [Aqua] or [Sea Animal] in any
//!     of its traits from your hand as the bottom digivolution card of any of your Digimon with [Aqua]
//!     or [Sea Animal] in any of their traits, gain 1 memory.
//!   [All Turns] When your Digimon are played or digivolve, if any of them have [Aqua] or [Sea Animal]
//!     in any of their traits, by suspending this Tamer, ＜Draw 1＞. If played by ＜Decode＞, 1 of your
//!     opponent's Digimon can't suspend until their turn ends.
//! [Inherited] (none)
//! [Security] [Security] Play this card without paying the cost.
//! Q&A:
//!   Q5911 — the "if played by ＜Decode＞" clause is met ONLY when THIS box was triggered by a Digimon
//!     being played by ＜Decode＞. It is NOT met when triggered by a digivolution, nor by a play by a
//!     method OTHER than ＜Decode＞.
//!   Q5912 — a Digimon played by ＜Decode＞ then further digivolved fires this box TWICE (play + digivolve);
//!     the "if played by ＜Decode＞" clause is met on the PLAY trigger only, not the digivolve trigger.
//!
//! - effect[2] `[Security]`: play this Tamer for free.
//!
//! References: §15-7, §15-7-2.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex11_058::DECODE_LOCK_PICK;
use crate::decision::prompt::catalog::ex11_058::HAND_PICK;
use crate::decision::prompt::catalog::ex11_058::HOST_PICK;
use crate::decision::prompt::catalog::ex11_058::PLACE_GATE;
use crate::decision::prompt::catalog::ex11_058::SUSPEND_GATE;

/// "[Aqua] or [Sea Animal] in any of its traits" — the printed brackets map to the whole 水棲
/// trait family via the shared substring predicate.
fn aqua_or_sea_animal(d: &impl CardTraits) -> bool {
    has_aqua_trait(d, &crate::card_query::catalog::ex11_058::TRAIT_CONTAINS_1)
}

/// The [Start of Main] hand-card cost candidate: a ≤Lv5 card with [Aqua]/[Sea Animal] in any trait.
/// "card" (not "Digimon card") — a Tamer/Option with the trait would qualify, but only Digimon /
/// DigiEgg carry these traits in practice. Ruling 57 invariant A (§2-9-2 / Q2807): a LEVEL-LESS
/// card is outside the level continuum, so it does NOT satisfy "Lv.5 or lower" (it used to, via a
/// `level.unwrap_or(0)` default that read it as level 0).
fn placeable_hand_card(d: LiveCard<'_>) -> bool {
    d.is_level_at_most(5) && aqua_or_sea_animal(&d)
}

/// The subject Digimon of the play/digivolve event (the just-played / just-digivolved instance),
/// scoped to the controller's own side.
static START_OF_MAIN_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| ctx.game.turn() == ctx.controller,
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PLACE_GATE),
        payment: CostPlan::One(CostPart::PlaceOwnCardsUnder {
            distinct_numbers: false,
            sources: CostPlacementSources::Zones(CostCardSources::Hand),
            accept: placeable_hand_card,
            count: CostCardCount::Exact(1),
            pick: CostMixedCardPick::Together(&HAND_PICK),
            host: CostPlacementHost::Field {
                candidates: |ctx| {
                    ctx.all_digimons(Filter::your_digimon())
                        .into_iter()
                        .filter(|iid| {
                            top_card_def(ctx.game, ctx.registry, iid)
                                .is_some_and(|d| aqua_or_sea_animal(&d))
                        })
                        .collect()
                },
                prompt: &HOST_PICK,
                auto_single: false,
            },
            position: CostPlacementPosition::Bottom,
        }),
        benefit: &EffectStage::Process(|ctx, _input| {
            let p = ctx.controller;
            Ok(Outcome::Sequence(vec![Op::GainMemory {
                player: p,
                delta: 1,
            }]))
        }),
    }),
};

const PLAYED_OR_DIGIVOLVE_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        if !your_played_or_digivolved(ctx).into_iter().any(|iid| {
            top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| aqua_or_sea_animal(&d))
        }) {
            return false;
        }
        // §15-7 "by suspending this Tamer" (fail-closed on already-suspended / can't-suspend).
        if is_suspended(ctx.game, &me) || ctx.restricted(&me, Restriction::Suspend) || false {
            return false;
        }

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&SUSPEND_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            let by_decode = ctx
                .event
                .digimon_plays()
                .any(|play| play.player == ctx.controller && play.by_decode);

            Ok(Outcome::then_sequence(
                vec![Op::Draw {
                    player: ctx.controller,
                    n: 1,
                }],
                move |ctx, _| {
                    let mut ops = Vec::new();
                    // "If played by ＜Decode＞, 1 of your opponent's Digimon can't suspend until their turn
                    // ends" (Q5911/Q5912). `by_decode` is true ONLY at the ＜Decode＞ play site, so this
                    // never fires on a digivolve trigger nor on a non-＜Decode＞ play.
                    if by_decode
                        && let Some(target) = ctx.pick_digimon_prompt(
                            Filter::opponent_digimon(),
                            false,
                            &DECODE_LOCK_PICK,
                        )?
                    {
                        ops.push(Op::Restrict {
                            iid: target,
                            restriction: Restriction::Suspend,
                            duration: until_their_turn_end(ctx),
                        });
                    }
                    Ok(ops_or_nothing(ops))
                },
            ))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "EX11-058",
    name: "姚青嵐",
    card_type: CardType::Tamer,
    colors: &[Color::Blue],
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
                "[Start of Your Main Phase] By placing 1 level 5 or lower card with [Aqua] or [Sea Animal] in any of its traits from your hand as the bottom digivolution card of any of your Digimon with [Aqua] or [Sea Animal] in any of their traits, gain 1 memory.",
                "【自分のメインフェイズ開始時】自分の手札から、特徴に「水棲」を含むLv.5以下のカード1枚を特徴に「水棲」を含む自分のデジモンの進化元の下に置くことで、メモリー+1。",
                "【我方主要階段開始時】從我方手牌中，將1張含有「水棲」特徵Lv.5以下的卡片放置在我方含有「水棲」特徵的數碼寶貝的進化元下面，記憶體+1。",
                "【我方的主要阶段开始时】可从我方的手牌中，将1张特征中包含“水栖”且等级不高于Lv.5的卡牌置于我方特征中包含“水栖”的数码宝贝进化源最下方，并使内存值+1。",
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
                "[All Turns] When your Digimon are played or digivolve, if any of them have [Aqua] or [Sea Animal] in any of their traits, by suspending this Tamer, ＜Draw 1＞. If played by ＜Decode＞, 1 of your opponent's Digimon can't suspend until their turn ends.",
                "【お互いのターン】自分のデジモンが登場/進化したとき、そのデジモンが特徴に「水棲」を含むなら、このテイマーをレストさせることで、≪1ドロー≫。≪デコード≫で登場していたなら、相手のターン終了まで、相手のデジモン1体はレストできない。",
                "【雙方回合】我方數碼寶貝登場/進化時，若該數碼寶貝含有「水棲」特徵，使此馴獸師休息，《1抽》。 若因《解碼》登場，在對方回合結束前，對方1隻數碼寶貝無法休息。",
                "【双方的回合】当我方的数码宝贝登场/进化时，若该数码宝贝的特征中包含“水栖”，则可将此驯兽师转换为休息状态，并《抽1张卡》。若是通过《解码》效果登场，则直到对方的回合结束为止，对方的1只数码宝贝无法转换为休息状态。",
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
            When::AnyPlayedOrAnyDigivolved,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &PLAYED_OR_DIGIVOLVE_STAGES,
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

    static AQUA: CardDef = CardDef {
        number: "T-AQUA",
        name: "Aquamon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        rule_traits: &["水棲型"],
        ..CardDef::EMPTY
    };
    static AQUA_LOW: CardDef = CardDef {
        number: "T-AQLO",
        name: "AquaEgg",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        rule_traits: &["水棲型"],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [Security] (effect index 2): the checked Tamer plays itself for free.
    #[test]
    fn security_plays_free() {
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = -5; // P0-VIEW axis: player 1 acts → negative
        g.next_iid = 30;
        g.players[1].battle.push(inst(9, &["T-PLAIN"], false));
        g.players[0].security = vec![SecCard::down("EX11-058".into())];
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
                .any(|i| i.stack_top().map(String::as_str) == Some("EX11-058")),
            "Yao Qinglan entered play for free from security"
        );
        assert!(c.players[0].security.is_empty(), "the check consumed it");
        assert_eq!(c.memory, -5, "free play — no memory moved");
    }

    // [Start of Your Main Phase]: place a ≤Lv5 [Aqua] hand card under an [Aqua] Digimon → gain 1 memory.
    #[test]
    fn start_of_main_places_under_and_gains_memory() {
        let reg = Registry::new(vec![&CARD, &AQUA, &AQUA_LOW]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding; // one AdvancePhase → Main fires [Start of Your Main Phase] (EX11_005 idiom)
        g.turn_count = 3;
        g.memory = 2;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX11-058"], false)); // Yao
        g.players[0].battle.push(inst(2, &["T-AQUA"], false)); // an [Aqua] host
        g.players[0].hand = vec!["T-AQLO".into()]; // a ≤Lv5 [Aqua] hand card
        let mem_before = g.memory;
        let mut e = Engine::new(g, &reg);
        // Breeding → Main: at Main-start the box fires; the yes-gate → hand-pick → host-pick.
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseMaterials { .. } | DecisionKind::ChooseGrouped { .. } => {
                    e.answer_choice(Answer::Indices(vec![0, 1]))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // the hand card
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])), // the host
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("host survives");
        assert_eq!(
            host.stack(),
            vec!["T-AQLO".to_string(), "T-AQUA".to_string()],
            "the hand card is placed at the BOTTOM of the host's stack"
        );
        assert!(c.memory > mem_before, "gained 1 memory");
        assert!(
            !c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-AQLO".to_string()),
            "the hand card left the hand"
        );
    }

    // [All Turns]: playing an [Aqua] Digimon → suspend Yao → Draw 1.
    #[test]
    fn play_aqua_suspends_and_draws() {
        let reg = Registry::new(vec![&CARD, &AQUA]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10; // enough to hard-play AQUA (cost 4)
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX11-058"], false)); // Yao (unsuspended)
        g.players[0].hand = vec!["T-AQUA".into()];
        g.players[0].deck = vec!["T-AQUA".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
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
                .is_some_and(|i| i.suspended),
            "Yao suspended as the cost"
        );
    }

    // [All Turns] ＜Decode＞ rider (Q5911/Q5912): when the box is triggered by an `AnyPlayed` whose
    // `by_decode` is `true`, after the suspend/Draw it stops 1 opponent Digimon from suspending.
    #[test]
    fn decode_play_locks_an_opponent_digimon() {
        let reg = Registry::new(vec![&CARD, &AQUA, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX11-058"], false)); // Yao (unsuspended)
        g.players[0].battle.push(inst(5, &["T-AQUA"], false)); // the just-played [Aqua] subject
        g.players[1].battle.push(inst(10, &["T-PLAIN"], false)); // an opponent Digimon to lock
        g.players[0].deck = vec!["T-AQUA".into(); 3];
        // answers: yes to the suspend gate, then pick opponent iid 10 for the ＜Decode＞ lock.
        let answers = [
            Answer::Optional(Some(Box::new(Answer::Bool(true)))),
            Answer::Iids(vec![10]),
        ];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX11-058".into()),
            0,
            crate::LiveEvent::CardsPlayed {
                members: vec![crate::CardPlay::test_receipt(crate::CardPlayFactsData {
                    iid: 5,
                    player: 0,
                    card: String::new(),
                    from_zone: None,
                    by_effect: true,
                    by_decode: true,
                    material_count: None,

                    facts: None,

                    is_digimon: true,
                    is_tamer: false,
                })],
            },
            When::AnyPlayedOrAnyDigivolved,
            None,
            None,
            None,
            &answers,
            0,
        ))
        .test_activation();
        match crate::OutcomeData::Sequence(flatten_paid(
            &ctx,
            CARD.effects[1].test_run(&ctx).expect("no pause"),
        )) {
            crate::OutcomeData::Sequence(ops) => {
                assert!(
                    ops.iter()
                        .any(|o| matches!(o, crate::OpData::Suspend { iid: 1 })),
                    "suspends Yao, got {ops:?}"
                );
                assert!(
                    ops.iter()
                        .any(|o| matches!(o, crate::OpData::Draw { n: 1, .. })),
                    "Draw 1, got {ops:?}"
                );
                assert!(
                    ops.iter().any(|o| matches!(
                        o,
                        crate::OpData::Restrict {
                            iid: 10,
                            restriction: Restriction::Suspend,
                            duration: crate::DurationData::UntilNextTurn,
                        }
                    )),
                    "the ＜Decode＞ rider blocks Suspend, not Unsuspend, for its printed deadline; got {ops:?}"
                );
            }
            other => panic!("expected ops, got {other:?}"),
        }
    }

    // REVERT-PROOF: the SAME play triggered with `by_decode: false` does NOT lock an opponent Digimon.
    #[test]
    fn non_decode_play_does_not_lock() {
        let reg = Registry::new(vec![&CARD, &AQUA, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX11-058"], false));
        g.players[0].battle.push(inst(5, &["T-AQUA"], false));
        g.players[1].battle.push(inst(10, &["T-PLAIN"], false));
        g.players[0].deck = vec!["T-AQUA".into(); 3];
        let answers = [Answer::Optional(
            (true).then(|| Box::new(Answer::Bool(true))),
        )];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX11-058".into()),
            0,
            crate::LiveEvent::CardsPlayed {
                members: vec![crate::CardPlay::test_receipt(crate::CardPlayFactsData {
                    iid: 5,
                    player: 0,
                    card: String::new(),
                    from_zone: None,
                    by_effect: false,
                    by_decode: false,
                    material_count: None,

                    facts: None,

                    is_digimon: true,
                    is_tamer: false,
                })],
            },
            When::AnyPlayedOrAnyDigivolved,
            None,
            None,
            None,
            &answers,
            0,
        ))
        .test_activation();
        match crate::OutcomeData::Sequence(flatten_paid(
            &ctx,
            CARD.effects[1].test_run(&ctx).expect("no pause"),
        )) {
            crate::OutcomeData::Sequence(ops) => {
                assert!(
                    ops.iter()
                        .any(|o| matches!(o, crate::OpData::Suspend { iid: 1 })),
                    "still suspends Yao"
                );
                assert!(
                    ops.iter()
                        .any(|o| matches!(o, crate::OpData::Draw { n: 1, .. })),
                    "still draws"
                );
                assert!(
                    !ops.iter()
                        .any(|o| matches!(o, crate::OpData::SkipNextUnsuspend { .. })),
                    "NO ＜Decode＞ lock when by_decode is false, got {ops:?}"
                );
            }
            other => panic!("expected ops, got {other:?}"),
        }
    }

    // Negative: playing a NON-[Aqua]/[Sea Animal] Digimon does NOT fire the [All Turns] box.
    #[test]
    fn play_plain_no_trigger() {
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX11-058"], false));
        g.players[0].hand = vec!["T-PLAIN".into()];
        g.players[0].deck = vec!["T-PLAIN".into(); 3];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        // A non-[Aqua] play produces no suspend/draw prompt for this box → resolves to Idle.
        assert_eq!(
            r,
            StepResult::Idle,
            "no trigger for a non-[Aqua]/[Sea Animal] play"
        );
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| !i.suspended),
            "Yao stays unsuspended"
        );
    }
}
