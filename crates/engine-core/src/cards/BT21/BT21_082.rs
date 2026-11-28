//! BT21-082 Takuya Kanbara（神原拓也） — Tamer / Red / play cost 3 / [Hero].
//! [Effect]
//!   [Security] Play this card without paying the cost.
//!   [Start of Your Main Phase] 1 of your Digimon or Tamers may digivolve into a Digimon card with the
//!     [Hybrid] or [Hero] trait in the hand. For each of your red Tamers with different names, reduce
//!     this effect's digivolution cost by 1.
//! [Inherited]
//!   [Your Turn] [Once Per Turn] When your opponent's security stack is removed from, you may play 1
//!     red Tamer card from your hand without paying the cost.
//! [Security] (the [Security] above)
//! Q&A: Q4595 — with only Takuya in play the cost is still reduced by 1 (Takuya itself is a red Tamer,
//!   counted among "your red Tamers with different names"). Q4596 — on a security check, [Security]
//!   effects take precedence over "when a card is removed from security" effects.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt21_082::DIGIVOLVE_GATE;
use crate::decision::prompt::catalog::bt21_082::PLAY_TAMER_GATE;
use crate::decision::prompt::catalog::bt21_082::SOURCE_PICK;
use crate::decision::prompt::catalog::bt21_082::TARGET_PICK;

fn hybrid_or_hero_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (crate::card_query::catalog::bt21_082::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::bt21_082::TRAIT_EXACT_2.matches(&d))
}

fn red_tamer(d: &impl CardFacts) -> bool {
    d.is_tamer_card() && d.has_color(Color::Red)
}

/// The number of the controller's battle-area red Tamers with DIFFERENT (printed) names.
fn distinct_named_red_tamers(ctx: &DigivolveDiscountCtx) -> u32 {
    let mut names: Vec<Vec<crate::NameIdentity<'_>>> = Vec::new();
    {
        for inst in ctx.game.battle(ctx.controller) {
            let Some(top) = top_card_def(ctx.game, ctx.registry, inst.iid()) else {
                continue;
            };
            if !red_tamer(&top) {
                continue;
            }
            // "different names": two Tamers sharing ANY current name count once (§2-3-1),
            // compared as name IDENTITIES — 完全同一名称 makes the two 「ハックモン」 different
            // names, so the key carries the card's family.
            let cur: Vec<crate::NameIdentity<'_>> =
                ctx.game.name_identities(ctx.registry, &inst.iid());
            if !cur.is_empty() && !names.iter().any(|g| g.iter().any(|n| cur.contains(n))) {
                names.push(cur);
            }
        }
    }
    names.len() as u32
}

fn start_main_digivolve(ctx: &ActivationCtx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing);
    }
    let p = ctx.controller;
    // Hand [Hybrid]/[Hero] Digimon targets.
    let hand_targets: Vec<(usize, CardId)> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(hybrid_or_hero_digimon))
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if hand_targets.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let payment = ctx.live_digivolve_payment(distinct_named_red_tamers);
    // Sources: your battle-area Digimon OR Tamers that can digivolve into ≥1 hand target.
    let sources: Vec<Iid> = ctx
        .game
        .battle(p)
        .map(|i| i.iid())
        .filter(|src| {
            hand_targets
                .iter()
                .any(|(index, _)| ctx.hand_digivolution_payment_allows(src, *index, &payment))
        })
        .collect();
    // "1 of your Digimon or Tamers MAY digivolve" — optional (labeled gate).
    if sources.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let pairs: Vec<_> = hand_targets
        .iter()
        .enumerate()
        .flat_map(|(index, (hand_index, _))| {
            let payment = &payment;
            sources
                .iter()
                .filter(move |&source| {
                    ctx.hand_digivolution_payment_allows(source, *hand_index, payment)
                })
                .cloned()
                .map(move |source| (index, source))
        })
        .collect();
    ctx.activate_selection(&DIGIVOLVE_GATE, |ctx| {
        let Some((pos, source)) = ctx.pick_card_host_pair_prompt(
            hand_targets.iter().map(|(_, card)| card.clone()).collect(),
            CardZone::Hand,
            &pairs,
            &TARGET_PICK,
            &SOURCE_PICK,
        )?
        else {
            return Ok(Outcome::Nothing);
        };
        let Some(&(hand_index, _)) = hand_targets.get(pos) else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
            controller: p,
            target: source,
            hand_index,
            payment,
            requirements: crate::effect_evolution::catalog::bt21_082::RESPECT.mode(),
            lines: LineScope::StandardActionRoutes,
            line_cost_cap: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

fn inherited_opp_security_removed(ctx: &ActivationCtx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Event::SecurityRemoved { ref players, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !players.contains(&(1 - ctx.controller)) {
        return Ok(Outcome::Nothing); // "your OPPONENT's security stack"
    }
    play_one_card_from_zones_gated(
        ctx,
        &[Zone::Hand],
        |card| (red_tamer)(&card),
        &PLAY_TAMER_GATE,
    )
}

pub static CARD: CardDef = CardDef {
    number: "BT21-082",
    name: "神原拓也",
    card_type: CardType::Tamer,
    colors: &[Color::Red],
    play_cost: CardNumber::new(3),
    traits: &[crate::TypeTrait::HERO],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-play",
            registrations: &[0],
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
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Your Turn] [Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn] [Once Per Turn] When your opponent's security stack is removed from, you may play 1 red Tamer card from your hand without paying the cost.",
                "【自分のターン】[ターンに1回]相手のセキュリティが減ったとき、自分の手札から、赤のテイマーカード1枚をコストを支払わずに登場できる。",
                "【我方回合】［每回合1次］對方安全區卡片減少時，從我方手牌中，1張紅色馴獸師卡不需耗費消耗值即可登場。",
                "【我方的回合】[每回合1次]当对方的安防卡牌减少时，可以从我方的手牌中，不支付费用登场1张红色驯兽师卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Main Phase]",
                "【自分のメインフェイズ開始時】",
                "【我方主要階段開始時】",
                "【我方的主要阶段开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] 1 of your Digimon or Tamers may digivolve into a Digimon card with the [Hybrid] or [Hero] trait in the hand. For each of your red Tamers with different names, reduce this effect's digivolution cost by 1.",
                "【自分のメインフェイズ開始時】自分のデジモン/テイマー1体を手札の特徴に「ハイブリッド体」/「ヒーロー」を持つデジモンカードに進化できる。名称の異なる赤の自分のテイマー1体ごとに、この効果で支払う進化コスト-1。",
                "【我方主要階段開始時】我方1隻數碼寶貝/馴獸師可以進化成手牌中擁有「混合體」/「英雄」特徵的數碼寶貝卡。我方每有1隻名稱不同的紅色馴獸師，以此效果耗費進化消耗值-1。",
                "【我方的主要阶段开始时】可以将我方1只数码宝贝/驯兽师进化成手牌中拥有“混合体”/“HERO”特征的数码宝贝卡牌。我方场上每存在1张名称不同的红色驯兽师，通过此效果需支付的进化费用-1。",
            ),
        },
    ],
    effects: &[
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
        Effect::new(
            When::StartOf(Phase::Main),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| start_main_digivolve(ctx),
            },
        ),
        Effect::new(
            When::WhenSecurityRemoved,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_opp_security_removed(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A red Hybrid (spirit) hand target: onto a red Tamer, treated as a Lv.3 red Digimon.
    static HYBRID: CardDef = CardDef {
        number: "T-HYB",
        name: "アグニモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[],
        form: Form::Hybrid,
        digivolve_onto_tamer: &[SpiritEvolution {
            method: TamerEvolutionMethod::Requirement {
                printed_cost_level: 3,
            },
            color: Some(Color::Red),

            cost: SpiritCost::Memory(2),
            ..SpiritEvolution::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };
    static RED_TAMER2: CardDef = CardDef {
        number: "T-RT2",
        name: "源輝二",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // S2: a red Tamer source spirit-evolves into a [Hybrid] hand card; with 2 distinct red Tamers the
    // spirit cost (Memory 2) is reduced by 2 → free.
    #[test]
    fn start_main_spirit_evolves_tamer_source_discounted() {
        // Synthetic immediate processing makes the count change after the card's own choice.
        static CHANGER: CardDef = CardDef {
            number: "T-LIVE-CHANGER",
            name: "Changer",
            card_type: CardType::Tamer,
            effects: &[Effect::new(
                When::WouldDigivolve,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                            iid: ctx.game.test_reference(1),
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        for immediate in [false, true] {
            let mut defs: Vec<&'static CardDef> = vec![&CARD, &HYBRID, &RED_TAMER2, &PLAIN];
            if immediate {
                defs.push(&CHANGER);
            }
            let reg = Registry::new(defs);
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Breeding; // advancing into Main fires [Start of Your Main Phase]
            g.turn_count = 5;
            g.memory = 6;
            g.next_iid = 30;
            g.players[0].battle.push(inst(1, &["BT21-082"], false)); // Takuya (a red Tamer, distinct name #1)
            g.players[0].battle.push(inst(2, &["T-RT2"], false)); // Koji (distinct name #2) — the source
            g.players[0].hand = vec!["T-HYB".into()];
            g.players[0].deck = vec!["T-PLAIN".into(); 3];
            let mem_before = g.memory;
            if immediate {
                g.players[0]
                    .battle
                    .push(Instance::new(29, vec![CHANGER.number.into()]));
            }
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::AdvancePhase);
            let mut guard = 0;
            while r == StepResult::AwaitDecision && guard < 25 {
                guard += 1;
                r = match e.decision().expect("d").kind.selection_kind().clone() {
                    DecisionKind::YesNo | DecisionKind::Confirm => {
                        e.answer_choice(Answer::Bool(true))
                    }
                    DecisionKind::ChooseGrouped { locations, .. } => {
                        let source = locations
                            .iter()
                            .position(|location| {
                                location.as_ref().is_some_and(|location| location.iid == 2)
                            })
                            .unwrap();
                        e.answer_choice(Answer::Indices(vec![0, source]))
                    }
                    DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                    DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                    DecisionKind::ChoosePendingEffect { options } => {
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    _ => e.answer_choice(Answer::Bool(false)),
                };
            }
            let c = e.committed();
            let source = c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .expect("source survives");
            assert_eq!(
                source.stack_top().map(String::as_str),
                Some("T-HYB"),
                "Koji spirit-evolved into the Hybrid"
            );
            // 2 distinct red Tamers → discount 2, spirit cost Memory(2) → 0 paid.
            assert_eq!(
                c.memory,
                mem_before - i32::from(immediate),
                "spirit cost 2 reduced by 2 (two distinct red Tamers) → free"
            );
        }
    }

    // Regression: the Spirit-Evolution colour gate ("onto a red Tamer") and "your red
    // Tamers with different names" both read the Tamer's CURRENT colour. A printed-blue Tamer an
    // effect made red (§2-2 gained colour, Q1728) IS a legal spirit source AND the second distinct
    // red Tamer ⇒ it evolves for free. (The printed read answered "blue": not a source at all.)
    #[test]
    fn a_tamer_that_is_red_only_by_effect_is_a_spirit_source_and_counts_for_the_discount() {
        static BLUE_TAMER: CardDef = CardDef {
            number: "T-BT",
            name: "源輝二",
            card_type: CardType::Tamer,
            colors: &[Color::Blue],
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &HYBRID, &BLUE_TAMER, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 5;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT21-082"], false)); // Takuya (distinct name #1)
        let mut koji = inst(2, &["T-BT"], false); // printed BLUE
        koji.buffs_mut().push(Buff::rule(
            BuffKind::AddColor(Color::Red),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(koji);
        g.players[0].hand = vec!["T-HYB".into()];
        g.players[0].deck = vec!["T-PLAIN".into(); 3];
        let mem_before = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseGrouped { locations, .. } => {
                    let source = locations
                        .iter()
                        .position(|location| {
                            location.as_ref().is_some_and(|location| location.iid == 2)
                        })
                        .unwrap();
                    e.answer_choice(Answer::Indices(vec![0, source]))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .map(|i| i.stack_top().cloned()),
            Some(Some("T-HYB".to_string())),
            "the Tamer is red NOW ⇒ a legal spirit source ⇒ it evolved"
        );
        assert_eq!(
            c.memory, mem_before,
            "two distinct red Tamers NOW ⇒ spirit cost 2 reduced by 2 → free"
        );
    }

    // Inherited [Your Turn][OPT]: BT21-082 buried under an attacker; the attacker checks the
    // OPPONENT's security (removing a card) on the controller's own turn → optionally play a red
    // Tamer from hand for free.
    #[test]
    fn inherited_plays_red_tamer_on_opponent_security_removed() {
        static ATTACKER: CardDef = CardDef {
            number: "T-ATTK",
            name: "Attackmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(5),
            dp: CardNumber::new(9000),
            play_cost: CardNumber::new(7),
            ..CardDef::EMPTY
        };
        static SEC_TARGET: CardDef = CardDef {
            number: "T-SECT",
            name: "Sectargetmon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &ATTACKER, &SEC_TARGET, &RED_TAMER2]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0]
            .battle
            .push(inst(1, &["BT21-082", "T-ATTK"], false)); // BT21-082 buried under the attacker
        g.players[0].hand = vec!["T-RT2".into()];
        g.players[1].security = vec!["T-SECT".into()];
        let hand_before = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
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
        assert_eq!(
            c.players[0].hand.len(),
            hand_before - 1,
            "the red Tamer left the hand"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-RT2")),
            "the red Tamer was played free"
        );
    }

    // [Security]: play the Tamer for free.
    #[test]
    fn security_plays_tamer_free() {
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, &["T-PLAIN"], false));
        g.players[0].security = vec!["BT21-082".into()];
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
                .any(|i| i.stack_top().map(String::as_str) == Some("BT21-082")),
            "Takuya played from security for free"
        );
    }

    #[test]
    fn normal_spirit_initial_pool_requires_actual_payment_and_preserves_parent_may() {
        static COST_GATE: PromptRef = PromptRef::new(
            "Suspend this source?",
            "このカードをレストさせる？",
            "使此卡休息？",
            "使此卡休息？",
        );
        static SOURCE: CardDef = CardDef {
            number: "T-BT21-NORMAL-SPIRIT-SOURCE",
            name: "源輝二",
            card_type: CardType::Tamer,
            colors: &[Color::Red],
            play_cost: CardNumber::new(3),
            effects: &[Effect::new(
                When::WouldDigivolve,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: Some(EffectCondition::AtActivation(|ctx| {
                        ctx.event.subject() == ctx.self_iid.clone()
                    })),
                    run: |ctx| {
                        Ok(if ctx.pick_yesno_prompt(&COST_GATE)? {
                            crate::OutcomeData::Prevent(crate::PendingReplacementData {
                                cost_sequence: vec![crate::OpData::Suspend {
                                    iid: ctx.self_iid.clone().unwrap(),
                                }],
                                replace: crate::ReplaceData::ReduceDigivolveCost(2),
                            })
                        } else {
                            crate::OutcomeData::Nothing
                        })
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        static INTO: CardDef = CardDef {
            number: "T-BT21-NORMAL-SPIRIT-INTO14",
            name: "Hybrid result",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            traits: &[],
            form: Form::Hybrid,
            digivolve_onto_tamer: &[SpiritEvolution {
                method: TamerEvolutionMethod::Requirement {
                    printed_cost_level: 3,
                },
                color: Some(Color::Red),

                cost: SpiritCost::Memory(14),
                ..SpiritEvolution::EMPTY
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SOURCE, &INTO, &PLAIN]);
        for available in [false, true] {
            let mut g = Game::new();
            g.phase = Phase::Breeding;
            g.turn_count = 5;
            g.memory = 0;
            g.next_iid = 10;
            g.players[0].battle = vec![
                inst(1, &[CARD.number], false),
                inst(2, &[SOURCE.number], !available),
            ];
            g.players[0].hand = vec![INTO.number.into()];
            g.players[0].deck = vec![PLAIN.number.into(); 2];
            assert!(!crate::sim::test_digivolve_line_accepts(
                crate::Board::full(&g, g.turn),
                &reg,
                2,
                INTO.number
            ));
            let mut e = Engine::new(g, &reg);
            let step = e.act(Action::AdvancePhase);
            if !available {
                assert_eq!(step, StepResult::Idle);
                assert_eq!(e.committed().players[0].hand, [INTO.number]);
                assert_eq!(e.committed().players[0].battle[1].stack(), &[SOURCE.number]);
                assert_eq!(e.committed().memory, 0);
                continue;
            }
            assert_eq!(step, StepResult::AwaitDecision);
            assert_eq!(
                e.decision().unwrap().prompt.processing_label.as_ref().or(e
                    .decision()
                    .unwrap()
                    .prompt
                    .label
                    .as_ref()),
                Some(DIGIVOLVE_GATE.text())
            );
            assert_eq!(e.decision().unwrap().prompt.unavailable_bool_answer, None);
            let mut declined = Engine::restore(e.snapshot(), &reg);
            assert_eq!(
                declined.answer_choice(Answer::Bool(false)),
                StepResult::Idle
            );
            assert!(!declined.committed().players[0].battle[1].suspended);
            assert_eq!(declined.committed().memory, 0);
            let DecisionKind::ChooseGrouped {
                options, locations, ..
            } = e.decision().unwrap().kind.selection_kind()
            else {
                panic!("expected the payable Spirit source and compatible hand card together");
            };
            assert_eq!(options, &[INTO.number, SOURCE.number]);
            assert_eq!(locations[1].as_ref().unwrap().iid, 2);
            assert_eq!(
                e.answer_choice(Answer::Indices(vec![0])),
                StepResult::AwaitDecision,
                "a hand card without its source is not an accepted decision"
            );
            let mut restored = Engine::restore(e.snapshot(), &reg);
            for engine in [&mut e, &mut restored] {
                // This selected payment requires the reduction, so the sole Yes executes.
                assert_eq!(
                    engine.answer_choice(Answer::Indices(vec![0, 1])),
                    StepResult::Idle,
                    "accepted pair should execute the sole payable reduction: {:?}",
                    engine.decision()
                );
                assert_eq!(
                    engine.committed().players[0].battle[1]
                        .stack()
                        .last()
                        .map(String::as_str),
                    Some(INTO.number)
                );
                assert!(engine.committed().players[0].battle[1].suspended);
                assert_eq!(engine.committed().memory, -10);
                assert_eq!(engine.committed().next_digivolve_discount, 0);
            }
            assert_eq!(
                serde_json::to_value(e.committed()).unwrap(),
                serde_json::to_value(restored.committed()).unwrap()
            );
        }
    }
}
