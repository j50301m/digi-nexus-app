//! EX6-018 Lucemon（ルーチェモン） — Digimon / Yellow / Lv.3 / DP 10000 / play cost 10 / Rookie / Vaccine / [Angel],
//!   rarity R.
//! Digivolve: [Special Digivolution Condition] [Digivolve] [Cupimon]: Cost 5.
//! [Effect]
//!   When this card would be played, if you don't have a level 5 or lower Digimon, reduce the play
//!     cost by 5.
//!   [Start of Your Main Phase] [On Play] Reveal the top 3 cards of your deck. Add 1 card with the
//!     [Angel], [Archangel], [Three Great Angels] or [Seven Great Demon Lords] trait among them to the
//!     hand. Trash the rest.
//!   [End of Your Turn] [Once Per Turn] By placing 1 of your level 6 Digimon on top of your security
//!     stack, this Digimon may digivolve into [Lucemon: Chaos Mode] in your trash without paying the
//!     cost.
//! [Inherited] (none)
//! [Security] (none)
//!
//! References: Q3714, Q3715, Q3716, Q6306, §15-7-2, §7-1.

use crate::card_query::catalog::ex6_018 as query;
use crate::cards::prelude::*;

/// The four traits any of which qualifies the [On Play] add.
fn angel_family(c: &impl CardTraits) -> bool {
    crate::card_query::catalog::ex6_018::TRAIT_EXACT_1.matches(&c)
        || crate::card_query::catalog::ex6_018::TRAIT_EXACT_2.matches(&c)
        || crate::card_query::catalog::ex6_018::TRAIT_EXACT_3.matches(&c)
        || crate::card_query::catalog::ex6_018::TRAIT_EXACT_4.matches(&c)
}

/// A trash digivolve-into target: a Digimon card named [Lucemon: Chaos Mode].
fn lucemon_chaos_mode(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon && query::NAME_EXACT_LUCEMON_CHAOS_MODE.matches(&d)
}

use crate::decision::prompt::catalog::ex6_018::PLACE_GATE;
use crate::decision::prompt::catalog::ex6_018::PLACE_PICK;

use crate::decision::prompt::catalog::ex6_018::DIGIVOLVE_TARGET;

/// `When::WouldBePlayed` (this card's own play window): if you have no Lv.5-or-lower Digimon, −5.
fn would_be_played_discount(ctx: &Ctx) -> RunResult {
    let Some((player, card)) = ctx.event.single_play() else {
        return Ok(Outcome::Nothing);
    };
    if *player != ctx.controller || card.as_str() != CARD.number {
        return Ok(Outcome::Nothing);
    }
    // "if you don't have a level 5 or lower Digimon" — your field Digimon whose top is Lv.≤5.
    let has_low = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .any(|iid| {
            top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| d.is_level_at_most(5))
        });
    if has_low {
        return Ok(Outcome::Nothing);
    }
    // No "by X" cost — a pure board-conditioned reduction (§16-10 stacks with other reducers).
    Ok(Outcome::replace(Replace::ReducePlayCost(5)))
}

/// `[Start of Your Main Phase]`/`[On Play]`: reveal top 3, add 1 Angel-family card, trash the rest.
fn reveal_add_angel(ctx: &Ctx) -> RunResult {
    reveal_add_one_trash_rest(ctx, 3, angel_family)
}

/// `[End of Your Turn][Once Per Turn]`: by placing 1 of your Lv.6 Digimon on top of your security
/// stack, this Digimon may digivolve into a trash [Lucemon: Chaos Mode] free (reqs respected).
static END_OF_TURN_PLACE_THEN_DIGIVOLVE_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| ctx.self_iid.clone().is_some() && ctx.game.turn() == ctx.controller,
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PLACE_GATE),
        payment: CostPlan::One(CostPart::FieldToSecurity {
            host: CostPlacementHost::Field {
                candidates: |ctx| {
                    ctx.all_digimons(Filter::your_digimon().min_level(6).max_level(6))
                },
                prompt: &PLACE_PICK,
                auto_single: false,
            },
            top: true,
            face_up: false,
        }),
        benefit: &EffectStage::Process(|ctx, input| {
            let Some(me) = ctx.self_iid.clone() else {
                return Ok(Outcome::Nothing);
            };
            let Some(placed) = input.paid().and_then(|paid| paid.field_target(0)) else {
                return Ok(Outcome::Nothing);
            };
            {
                let mut ops: Vec<Op> = Vec::new();
                // "this Digimon MAY digivolve into [Lucemon: Chaos Mode] in your trash without paying the cost"
                // (Q3716 optional; skipped when no trash target the digivolve line accepts). The placed Lv.6 may
                // itself be THIS Digimon's under-source — but "this Digimon" digivolves (me), so `me` must remain a
                // field Digimon; if the placed one WAS me it left the field, so re-guard.
                if crate::find_instance(ctx.game, &me).is_some() && placed != me {
                    let trash_targets: Vec<(usize, CardId)> = ctx
                        .effect_digivolve_candidates(
                            &me,
                            CardZone::Trash,
                            &crate::effect_evolution::catalog::ex6_018::RESPECT.mode(),
                            LineScope::PrintedRequirements,
                            None,
                            &|d| lucemon_chaos_mode(d),
                        )
                        .into_iter()
                        .filter_map(|i| {
                            ctx.game
                                .trash(ctx.controller)
                                .get(i)
                                .cloned()
                                .map(|c| (i, c))
                        })
                        .collect();
                    if !trash_targets.is_empty() {
                        let opts: Vec<CardId> =
                            trash_targets.iter().map(|(_, c)| c.clone()).collect();
                        if let Some((trash_index, _)) = ctx
                            .pick_from_cards_prompt(opts, 0, 1, &DIGIVOLVE_TARGET)?
                            .first()
                            .and_then(|&j| trash_targets.get(j))
                            .cloned()
                        {
                            ops.push(Op::EffectDigivolveFromTrash {
                                controller: ctx.controller,
                                target: me,
                                trash_index,
                                payment: Payment::WithoutPaying,
                                requirements: crate::effect_evolution::catalog::ex6_018::RESPECT
                                    .mode(),
                                lines: LineScope::PrintedRequirements,
                                line_cost_cap: None,
                            });
                        }
                    }
                }
                Ok(ops_or_nothing(ops))
            }
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "EX6-018",
    name: "ルーチェモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(10000),
    play_cost: CardNumber::new(10),
    digivolve: &[DigivolveReq {
        // [Special Digivolution Condition] [Digivolve] [Cupimon]: a bare-bracket name → `name_exact`
        // (alias-aware; NOT the "in its name" substring `name`). No colour/level constraint.
        cost: 5,
        name_exact: Some("キュピモン"),
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::ANGEL],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Main Phase] [On Play]",
                "【自分のメインフェイズ開始時】【登場時】",
                "【我方主要階段開始時】【登場時】",
                "【我方的主要阶段开始时】【登场时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] [On Play] Reveal the top 3 cards of your deck. Add 1 card with the [Angel], [Archangel], [Three Great Angels] or [Seven Great Demon Lords] trait among them to the hand. Trash the rest.",
                "【自分のメインフェイズ開始時】【登場時】自分のデッキの上から3枚オープンする。その中の特徴に「天使型」/「大天使型」/「三大天使」/「七大魔王」を持つカード1枚を手札に加える。残りは破棄する。",
                "【我方主要階段開始時】【登場時】從我方卡組最上面翻開3張卡片。將其中1張擁有「天使型」/「大天使型」/「三大天使」/「七大魔王」特徵的卡片加入手牌。廢除其餘卡片。",
                "【我方的主要阶段开始时】【登场时】翻开我方卡组最上方的3张卡牌。将其中1张拥有“天使型”/“大天使型”/“三大天使”/“七大魔王”特征的卡牌加入手牌。剩余的卡牌丢弃。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[3],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Your Turn] [Once Per Turn]",
                "【自分のターン終了時】[ターンに1回]",
                "【我方回合結束時】［每回合1次］",
                "【我方的回合结束时】[每回合1次]",
            )),
            text: PromptText::new(
                "[End of Your Turn] [Once Per Turn] By placing 1 of your level 6 Digimon on top of your security stack, this Digimon may digivolve into [Lucemon: Chaos Mode] in your trash without paying the cost.",
                "【自分のターン終了時】[ターンに1回]Lv.6の自分のデジモン1体を自分のセキュリティの上に置くことで、このデジモンをトラッシュの「ルーチェモン：フォールダウンモード」にコストを支払わずに進化できる。",
                "【我方回合結束時】［每回合1次］將我方1隻Lv.6的數碼寶貝放置在我方安全區上面，此數碼寶貝不需耗費消耗值即可進化成廢卡區中的「光明獸：墮落形態」。",
                "【我方的回合结束时】[每回合1次]可将我方1只Lv.6的数码宝贝置于我方安防区最上方，并可以不支付费用将此数码宝贝进化成废弃区中的“光明兽：堕落形态”。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "When this card would be played, if you don't have a level 5 or lower Digimon, reduce the play cost by 5.",
                "このカードが登場するとき、Lv.5以下の自分のデジモンがいないなら、支払う登場コスト-5。",
                "這張卡片登場時，若場上不存在我方Lv.5以下的數碼寶貝，耗費登場消耗值-5。",
                "当此卡牌将要登场时，若我方场上不存在等级不高于Lv.5的数码宝贝，则需支付的登场费用-5。",
            ),
        },
    ],
    effects: &[
        Effect::hand(
            HandTiming::WouldBePlayed,
            EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| would_be_played_discount(ctx),
            },
        ),
        Effect::new(
            When::StartOf(Phase::Main),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| reveal_add_angel(ctx),
            },
        ),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| reveal_add_angel(ctx),
            },
        ),
        Effect::staged(
            When::EndOfTurn,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                stages: &END_OF_TURN_PLACE_THEN_DIGIVOLVE_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // The [Special Digivolution Condition] source [Cupimon] (any level).
    static CUPIMON: CardDef = CardDef {
        number: "T-CUPI",
        name: "キュピモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(2),
        dp: CardNumber::new(2000),
        ..CardDef::EMPTY
    };
    static ANGEL_CARD: CardDef = CardDef {
        number: "T-ANGEL",
        name: "Angelmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::ARCHANGEL],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static LOW5: CardDef = CardDef {
        number: "T-LOW5",
        name: "Low5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static LV6: CardDef = CardDef {
        number: "T-LV6",
        name: "Sixmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    // A trash [Lucemon: Chaos Mode] Lv.5 that accepts a yellow Lv.3 source at cost 8 (like EX6-054).
    static LUCEMON_CM: CardDef = CardDef {
        number: "T-LCM",
        name: "ルーチェモン：フォールダウンモード",
        card_type: CardType::Digimon,
        colors: &[Color::Purple, Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        digivolve: &[DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 8,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 12;
        g.next_iid = 50;
        g
    }

    // [Start of Your Main Phase] (effect index 1): the same reveal-3 add fires at the phase change.
    #[test]
    fn start_of_main_reveals_and_adds_angel() {
        let reg = Registry::new(vec![&CARD, &ANGEL_CARD, &PLAIN, &CUPIMON]);
        let mut g = base();
        g.phase = Phase::Breeding; // AdvancePhase → Main fires [Start of Your Main Phase]
        g.players[0].battle.push(inst(1, &["EX6-018"]));
        // tail = top: the revealed top 3 are ANGEL_CARD, PLAIN, PLAIN.
        g.players[0].deck = vec!["T-PLN".into(), "T-PLN".into(), "T-ANGEL".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::AdvancePhase,
            &[Answer::Indices(vec![0])], // the [Archangel] card among the revealed 3
        );
        let c = e.committed();
        assert_eq!(c.phase, Phase::Main);
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-ANGEL".to_string()),
            "the [Archangel] card was added to the hand"
        );
        assert_eq!(c.players[0].deck.len(), 0, "the top 3 left the deck");
        assert_eq!(c.players[0].trash.len(), 2, "the rest were trashed");
    }

    // [On Play] reveal-add: reveals top 3, adds the Angel-family card to hand, trashes the rest.
    #[test]
    fn on_play_reveals_and_adds_angel() {
        let reg = Registry::new(vec![&CARD, &ANGEL_CARD, &PLAIN, &CUPIMON]);
        let mut g = base();
        // Digivolve Lucemon onto a [Cupimon] (special condition) so [On Play]-family is not the play
        // path we test — here just play it from hand for the [On Play] reveal.
        g.players[0].hand = vec!["EX6-018".into()];
        // deck top (tail) = the three revealed: [Archangel] Angelmon + two plains.
        g.players[0].deck = vec!["T-PLN".into(), "T-PLN".into(), "T-ANGEL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-ANGEL"),
            "the Angel-family card was added to hand"
        );
        assert_eq!(
            c.players[0].trash.iter().filter(|x| *x == "T-PLN").count(),
            2,
            "the other two were trashed"
        );
    }

    // WouldBePlayed −5: with NO Lv.5-or-lower Digimon of yours, playing Lucemon costs 10 − 5 = 5.
    #[test]
    fn would_be_played_reduces_by_five_with_no_low_digimon() {
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = base();
        g.memory = 10;
        g.players[0].hand = vec!["EX6-018".into()];
        g.players[0].deck = vec!["T-PLN".into(); 3]; // the [On Play] reveal fuel
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(
            e.committed().memory,
            5,
            "cost 10 − 5 = 5 (no Lv.5-or-lower Digimon)"
        );
    }

    // WouldBePlayed no-cut: with a Lv.5-or-lower Digimon of yours, the reduction condition fails →
    // full cost 10 paid. (Revert-sensitive against the `has_low` gate.)
    #[test]
    fn would_be_played_no_reduction_with_a_low_digimon() {
        let reg = Registry::new(vec![&CARD, &LOW5, &PLAIN]);
        let mut g = base();
        g.memory = 10;
        g.players[0].hand = vec!["EX6-018".into()];
        g.players[0].battle.push(inst(1, &["T-LOW5"])); // a Lv.5 Digimon → the condition fails
        g.players[0].deck = vec!["T-PLN".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(
            e.committed().memory,
            0,
            "full cost 10 paid (a Lv.5 Digimon blocks the −5)"
        );
    }

    // [End of Your Turn]: place a Lv.6 on top of security → digivolve Lucemon into the trash
    // [Lucemon: Chaos Mode] for free.
    #[test]
    fn end_of_turn_places_and_digivolves_into_chaos_mode() {
        let reg = Registry::new(vec![&CARD, &LV6, &LUCEMON_CM, &PLAIN]);
        let mut g = base();
        g.memory = 0; // §6-6-4: turn-end postponed so the digivolve result is observable
        g.players[0].battle.push(inst(1, &["EX6-018"])); // Lucemon (the digivolving Digimon)
        g.players[0].battle.push(inst(2, &["T-LV6"])); // the Lv.6 to place on security
        g.players[0].trash = vec!["T-LCM".into()]; // trash [Lucemon: Chaos Mode] target
        g.players[0].deck = vec!["T-PLN".into(); 3]; // §8-1-3 draw
        let sec_before = g.players[0].security.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        // The Lv.6 left the field for the top of p0's security (the "by placing" cost).
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the Lv.6 left the field (placed on security)"
        );
        assert_eq!(
            c.players[0].security.len(),
            sec_before + 1,
            "…placed on top of p0's security"
        );
        // Lucemon (iid 1) digivolved into the trash [Lucemon: Chaos Mode] free.
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.iid == 1 && i.stack_top().map(String::as_str) == Some("T-LCM")),
            "Lucemon digivolved into the trash [Lucemon: Chaos Mode]"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "T-LCM"),
            "the target left the trash"
        );
    }

    // [End of Your Turn] with no trash [Lucemon: Chaos Mode]: the place still resolves (Q3715), but no
    // digivolve gate is offered.
    #[test]
    fn end_of_turn_place_without_chaos_mode_target() {
        let reg = Registry::new(vec![&CARD, &LV6, &PLAIN]);
        let mut g = base();
        g.memory = 0;
        g.players[0].battle.push(inst(1, &["EX6-018"]));
        g.players[0].battle.push(inst(2, &["T-LV6"]));
        g.players[0].deck = vec!["T-PLN".into(); 3];
        let sec_before = g.players[0].security.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        let mut saw_digivolve_gate = false;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let d = e.decision().expect("d");
            if d.prompt.label.as_ref() == Some(&DIGIVOLVE_TARGET) {
                saw_digivolve_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(
            !saw_digivolve_gate,
            "no digivolve gate without a trash [Lucemon: Chaos Mode] (Q3715 place still allowed)"
        );
        let c = e.committed();
        assert_eq!(
            c.players[0].security.len(),
            sec_before + 1,
            "the Lv.6 was still placed on security"
        );
    }
}
