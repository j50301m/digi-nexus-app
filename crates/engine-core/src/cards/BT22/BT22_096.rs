//! BT22-096 Unique Emblem: Poseidia Lagoon（ユニークエンブレム：海神の楽園） — Option / Blue / play cost 3 / [LIBERATOR].
//! [Effect]
//!   [Main] You may play 1 [Sangomon] or [Yao Qinglan] from your hand or trash without paying the cost.
//!     Then, place this card in the battle area.
//!   [Your Turn] When any of your [Yao Qinglan] suspend, ＜Delay＞.
//!     ・1 of your Digimon with [Aqua] or [Sea Animal] in any of its traits may digivolve into an
//!       [Aquatic] and [LIBERATOR] trait Digimon card in the hand with the digivolution cost reduced by 3.
//! [Inherited] (none — Options have no inherited box)
//! [Security] [Security] Activate this card's [Main] effects.
//! Q&A: Q4966 — the digivolve target must have BOTH the [Aquatic] AND [LIBERATOR] traits (not either).
//!
//! References: §16-17.

use crate::card_query::catalog::bt22_096 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt22_096::DELAY_GATE;
use crate::decision::prompt::catalog::bt22_096::DELAY_SOURCE;
use crate::decision::prompt::catalog::bt22_096::DELAY_TARGET;
use crate::decision::prompt::catalog::bt22_096::PLAY_GATE;

/// "1 [Sangomon] or [Yao Qinglan]" — the [Main] play target (any card type).
fn sangomon_or_yao(d: LiveCard<'_>) -> bool {
    query::NAME_EXACT_1.matches(&d) || query::PRINTED_1.matches(&d)
}

/// "a Digimon with [Aqua] or [Sea Animal] in any of its traits" — the digivolve SOURCE predicate.
fn aqua_or_sea_animal(d: &FieldCard<'_>) -> bool {
    d.is_digimon() && has_aqua_trait(d, &crate::card_query::catalog::bt22_096::TRAIT_CONTAINS_1)
}

/// "an [Aquatic] and [LIBERATOR] trait Digimon card" — the digivolve TARGET in hand (BOTH traits, Q4966).
fn aquatic_and_liberator(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && crate::card_query::catalog::bt22_096::TRAIT_EXACT_1.matches(&d)
        && crate::card_query::catalog::bt22_096::TRAIT_EXACT_2.matches(&d)
}

/// effect[0] `[Main]` / effect[2] `[Security]`: optionally play 1 [Sangomon]/[Yao Qinglan] from hand or
/// trash for free, then place this Option in battle.
fn main_play_place(ctx: &ActivationCtx) -> RunResult {
    let mut ops = match play_one_card_from_zones_gated(
        ctx,
        &[Zone::Hand, Zone::Trash],
        sangomon_or_yao,
        &PLAY_GATE,
    )? {
        Outcome::Sequence(v) => v,
        _ => Vec::new(),
    };
    ops.push(Op::PlaceThisOptionInBattle);
    Ok(Outcome::Sequence(ops))
}

/// The controller's [Aqua]/[Sea Animal] Digimon — the ＜Delay＞ digivolve sources.
fn aqua_sources(ctx: &Ctx) -> Vec<Iid> {
    ctx.all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|s| top_card_def(ctx.game, ctx.registry, s).is_some_and(|d| aqua_or_sea_animal(&d)))
        .collect()
}

/// `(hand index, card)` for each [Aquatic]&[LIBERATOR] hand card some source can actually pay to digivolve into.
fn delay_hand_targets(ctx: &Ctx) -> Vec<(usize, CardId)> {
    let sources = aqua_sources(ctx);
    if sources.is_empty() {
        return Vec::new();
    }
    ctx.game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(index, c)| {
            ctx.registry.get(c).is_some_and(aquatic_and_liberator)
                && sources.iter().any(|source| {
                    ctx.hand_digivolution_payment_allows(
                        source,
                        *index,
                        &Payment::PrintedCost { discount: 3 },
                    )
                })
        })
        .map(|(i, c)| (i, c.clone()))
        .collect()
}

/// effect[1] `[Your Turn]` triggered ＜Delay＞: when your [Yao Qinglan] suspends, trash this Option then
/// digivolve 1 of your [Aqua]/[Sea Animal] Digimon into an [Aquatic]&[LIBERATOR] hand card, cost -3.
const DELAY_DIGIVOLVE_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.game.turn() != ctx.controller {
            return false; // [Your Turn]
        }
        let Event::Suspended { members } = &ctx.event else {
            return false;
        };
        if !members
            .iter()
            .any(|m| m.owner == ctx.controller && m.facts.matches_name(&query::PRINTED_1))
        {
            return false;
        }
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // §16-17 ＜Delay＞ same-turn lock.
        if ctx
            .game
            .instance(&me)
            .is_none_or(|__i| __i.entered_turn() == ctx.game.turn_count())
        {
            return false;
        }

        // §16-17's trash cost is always payable; §15-7-5 leaves the source/hand-target pool to the
        // continuation.

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::Delay,
        offer: CostOffer::Optional(&DELAY_GATE),
        payment: CostPlan::One(CostPart::TrashSelfOption),
        benefit: &EffectStage::Process(|ctx, _| {
            let p = ctx.controller;

            // §15-7-2 / §15-8-3-7: the sources and hand targets are read, and chosen, on the board
            // this Option's own trash left behind.
            let cands = delay_hand_targets(ctx);
            if cands.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
            // Declining the may benefit retains the Option already trashed by Delay.
            let Some((hand_index, _target_card)) = ctx
                .pick_from_cards_prompt(opts, 0, 1, &DELAY_TARGET)?
                .first()
                .and_then(|&j| cands.get(j).cloned())
            else {
                return Ok(Outcome::Nothing);
            };
            let valid_sources: Vec<Iid> = aqua_sources(ctx)
                .into_iter()
                .filter(|source| {
                    ctx.hand_digivolution_payment_allows(
                        source,
                        hand_index,
                        &Payment::PrintedCost { discount: 3 },
                    )
                })
                .collect();
            let Some(source) = ctx
                .pick_from_iids_prompt(valid_sources, 1, 1, &DELAY_SOURCE)?
                .first()
                .cloned()
            else {
                return Ok(Outcome::Nothing);
            };

            Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
                controller: p,
                target: source,
                hand_index,
                payment: Payment::PrintedCost { discount: 3 },
                requirements: crate::effect_evolution::catalog::bt22_096::RESPECT.mode(),
                lines: LineScope::StandardActionRoutes,
                line_cost_cap: None,
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT22-096",
    name: "ユニークエンブレム：海神の楽園",
    card_type: CardType::Option,
    colors: &[Color::Blue],
    play_cost: CardNumber::new(3),
    traits: &[crate::TypeTrait::LIBERATOR],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-main",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Activate this card's [Main] effects.",
                "【セキュリティ】このカードの【メイン】効果を発揮する。",
                "【安全區】發揮這張卡片的【主要】效果。",
                "【安防】发动此卡牌的【主要】效果。",
            ),
        },
        EffectText {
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
                "[Main] You may play 1 [Sangomon] or [Yao Qinglan] from your hand or trash without paying the cost. Then, place this card in the battle area.",
                "【メイン】自分の手札/トラッシュから、「サンゴモン」/「姚青嵐」1枚をコストを支払わずに登場できる。その後、このカードをバトルエリアに置く。",
                "【主要】從我方手牌/廢卡區中，1張「珊瑚獸」/「姚青嵐」不需耗費消耗值即可登場。之後，將這張卡片放置在戰鬥區。",
                "【主要】可以从我方的手牌/废弃区中，不支付费用登场1张“珊瑚兽”/“姚青岚”。此后，将此卡牌置于战斗区。",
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
                "[Your Turn] When any of your [Yao Qinglan] suspend, ＜Delay＞.・1 of your Digimon with [Aqua] or [Sea Animal] in any of its traits may digivolve into an [Aquatic] and [LIBERATOR] trait Digimon card in the hand with the digivolution cost reduced by 3.",
                "【自分のターン】自分の「姚青嵐」がレストしたとき、≪ディレイ≫。・特徴に「水棲」を含む自分のデジモン1体を手札の特徴に「水棲型」と「リベレイター」を持つデジモンカードに支払う進化コスト-3で進化できる。",
                "【我方回合】我方的「姚青嵐」休息時，《延遲》。・我方1隻含有「水棲」特徵的數碼寶貝可以耗費進化消耗值-3進化成手牌中擁有「水棲型」和「界放者」特徵的數碼寶貝卡。",
                "【我方的回合】当我方的“姚青岚”转换为休息状态时，《延迟》。\n·可以将我方1只特征中包含“水栖”的数码宝贝以需支付的进化费用-3进化成手牌中拥有“水栖型”和“界放者”特征的数码宝贝卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_play_place(ctx),
        }),
        Effect::staged(
            When::WhenSuspended,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &DELAY_DIGIVOLVE_STAGES,
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| main_play_place(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SANGOMON: CardDef = CardDef {
        number: "T-SAN",
        name: "サンゴモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::AQUATIC, crate::TypeTrait::LIBERATOR],
        ..CardDef::EMPTY
    };
    static YAO: CardDef = CardDef {
        number: "T-YAO",
        name: "姚青嵐",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::LIBERATOR],
        ..CardDef::EMPTY
    };
    // A field [Sea Animal] Lv.4 source.
    static SEA4: CardDef = CardDef {
        number: "T-SEA4",
        name: "Sea4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::SEA_ANIMAL],
        ..CardDef::EMPTY
    };
    // A hand [Aquatic]&[LIBERATOR] Lv.5 target (digivolves from a Lv.4 blue, cost 5).
    static AQUA_LIB: CardDef = CardDef {
        number: "T-AL",
        name: "AquaLibmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::AQUATIC, crate::TypeTrait::LIBERATOR],
        digivolve: &[DigivolveReq {
            colors: &[Color::Blue],
            level: Some(4),
            cost: 5,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Main]: play [Sangomon] from hand for free, then place the Option in battle.
    #[test]
    fn main_plays_sangomon_and_places() {
        let reg = Registry::new(vec![&CARD, &SANGOMON, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-FILL"])); // blue §4-22 field card
        g.players[0].hand = vec!["BT22-096".into(), "T-SAN".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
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
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-SAN")),
            "Sangomon played"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT22-096")),
            "the Option placed in battle"
        );
    }

    // [Your Turn] ＜Delay＞: your Yao Qinglan (Tamer) suspends → trash the Option, digivolve a [Sea Animal]
    // Digimon into the [Aquatic]&[LIBERATOR] hand card with cost -3 (5 - 3 = 2 paid).
    #[test]
    fn delay_digivolves_on_yao_suspend() {
        // A helper whose [Main] suspends the Yao Qinglan at iid 3.
        static SUSP: CardDef = CardDef {
            number: "T-SUSP",
            name: "Suspmon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(0),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Suspend {
                            iid: ctx.game.test_reference(3),
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SEA4, &YAO, &AQUA_LIB, &SUSP, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["BT22-096"]).with_effect_placement()); // placed a previous turn (lock clear)
        g.players[0].battle.push(inst(2, &["T-SEA4"])); // the [Sea Animal] source
        g.players[0].battle.push(inst(3, &["T-YAO"])); // Yao Qinglan (a Tamer)
        g.players[0].battle.push(inst(7, &["T-SUSP"])); // the suspender
        g.players[0].hand = vec!["T-AL".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 7 });
        let mut saw_gate = false;
        let mut saw_no_benefit = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            if e.decision().unwrap().prompt.label.as_ref() == Some(&DELAY_TARGET) {
                saw_no_benefit = true;
                let mut declined = Engine::restore(e.snapshot(), &reg);
                assert_eq!(
                    declined.answer_choice(Answer::Indices(vec![])),
                    StepResult::Idle
                );
                let g = declined.committed();
                assert!(!g.players[0].battle.iter().any(|i| i.iid == 1));
                assert!(g.players[0].trash.iter().any(|card| card == CARD.number));
                assert_eq!(
                    g.players[0]
                        .battle
                        .iter()
                        .find(|i| i.iid == 2)
                        .unwrap()
                        .stack()
                        .last()
                        .map(String::as_str),
                    Some("T-SEA4")
                );
                assert!(
                    g.players[0]
                        .battle
                        .iter()
                        .any(|i| i.iid == 3 && i.suspended)
                );
                assert_eq!(g.memory, 10);
                assert_eq!(g.next_digivolve_discount, 0);
            }
            let d = e.decision().expect("d");
            if crate::card_test_choices::has_offered_selection(&e)
                && (d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref())
                    == Some(&DELAY_GATE))
            {
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&DELAY_GATE) =>
                {
                    saw_gate = true;
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert!(
            saw_gate,
            "the ＜Delay＞ gate was offered on the Yao suspend"
        );
        assert!(
            saw_no_benefit,
            "fresh may benefit was exercised after its actual cost"
        );
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.next_digivolve_discount, 0);
        let src = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("source survives");
        assert_eq!(
            src.stack_top().map(String::as_str),
            Some("T-AL"),
            "digivolved into the [Aquatic]&[LIBERATOR] card"
        );
        assert_eq!(
            c.memory,
            10 - (5 - 3),
            "digivolve cost 5 reduced by 3 → 2 paid"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the ＜Delay＞ trashed the Option"
        );
    }

    // §15-7-5: with no [Aquatic]&[LIBERATOR] card in hand the digivolve cannot happen, but §16-17's
    // trash cost is still offered and still paid — clearing the Option off the board is worth doing.
    #[test]
    fn the_delay_gate_is_offered_with_no_hand_target() {
        static SUSP2: CardDef = CardDef {
            number: "T-SUSP",
            name: "Suspmon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(0),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Suspend {
                            iid: ctx.game.test_reference(3),
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SEA4, &YAO, &AQUA_LIB, &SUSP2, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["BT22-096"]).with_effect_placement());
        g.players[0].battle.push(inst(2, &["T-SEA4"]));
        g.players[0].battle.push(inst(3, &["T-YAO"]));
        g.players[0].battle.push(inst(7, &["T-SUSP"]));
        g.players[0].hand = vec!["T-FILL".into()]; // no [Aquatic]&[LIBERATOR] target
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 7 });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && d.prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref())
                    == Some(&DELAY_GATE)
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
                        == Some(&DELAY_GATE)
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
            "the ＜Delay＞ gate was offered with no hand target"
        );
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the cost was really paid — the Option was trashed"
        );
        assert_eq!(c.memory, 10, "and no digivolve happened");
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was performed, so nothing reports an unmet processing condition"
        );
    }

    // [Security] (effect index 2): a checked Option is placed in the battle area.
    #[test]
    fn security_places_option_in_battle() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 1; // p1 attacks p0 (the security owner)
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        g.players[1].battle.push(inst(1, &["T-FILL"])); // attacker
        g.players[0].security = vec!["BT22-096".into()];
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
                .any(|i| i.stack() == vec!["BT22-096".to_string()]),
            "the Option entered the battle area from security"
        );
    }
}
