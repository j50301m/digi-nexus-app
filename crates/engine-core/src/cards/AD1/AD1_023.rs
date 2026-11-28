//! AD1-023 J.P., Koji, & Koichi（純平＆輝二＆輝一） — Tamer / Black·Yellow·Purple / play 5 / rarity R.
//! [Effect]
//!   [Security] Play this card without paying the cost.
//!   [Start of Your Main Phase] [On Play] You may place up to 2 [Hybrid] trait cards with different
//!     colors from your hand or trash under this Tamer. If this effect placed, ＜Draw 1＞. Then, if
//!     there are 4 or more [Hybrid] trait cards under this Tamer, gain 2 memory.
//!   (Rule) Name: Also treated as [J.P. Shibayama]/[Koji Minamoto]/[Koichi Kimura].
//! [Inherited Effect]
//!   [All Turns] [Once Per Turn] When this Digimon with the [Hybrid] or [Ten Warriors] trait would
//!     leave the battle area, by adding your top security card to the hand, it doesn't leave.
//! Q&A:
//!   Q6113 — "with different colors": each card may use ANY of its printed colours for the
//!     comparison, so two red/blue 2-colour cards ARE a legal pair; a pair is illegal ONLY when
//!     both cards are mono-colour of the SAME colour (= AD1-020's Q6099).
//!   Q6114 — the part after "Then" (the 4+ → gain 2 memory check) runs even if nothing was placed
//!     (= AD1-020's Q6100).
//!
//! References: §15-14-1, §15-7-2, §15-8-5, §2-3-4-3, §2-3-4-4.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ad1_023::PLACE_PICK;
use crate::decision::prompt::catalog::ad1_023::PREVENT_GATE;

/// A card with the [Hybrid] trait (`base_traits` folds the ＜Hybrid＞ form in —).
fn hybrid_card(d: LiveCard<'_>) -> bool {
    crate::card_query::catalog::ad1_023::TRAIT_EXACT_1.matches(&d)
}

/// Q6113: the pair has "different colors" iff SOME per-card colour assignment differs — illegal
/// ONLY when both cards are mono-colour of the same colour (two red/blue duals ARE legal).
fn pair_colors_can_differ(a: LiveCard<'_>, b: LiveCard<'_>) -> bool {
    match (a.printed_colors(), b.printed_colors()) {
        ([x], [y]) => x != y,
        _ => true,
    }
}

enum Src {
    Hand(usize),
    Trash(usize),
}

/// `[Start of Your Main Phase]`/`[On Play]` shared box: optionally place up to 2 [Hybrid] cards
/// with different colors (Q6113) from hand/trash under this Tamer; if placed, ＜Draw 1＞; then
/// (Q6114 — even with 0 placed) 4+ [Hybrid] under this Tamer → gain 2 memory.
fn main_box(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let p = ctx.controller;
    // Combined hand∪trash [Hybrid] candidate pool (hand first, then trash).
    let mut cands: Vec<(Src, CardId)> = Vec::new();
    for (i, c) in ctx.game.own_hand().iter().enumerate() {
        if ctx.registry.get(c).is_some_and(hybrid_card) {
            cands.push((Src::Hand(i), c.clone()));
        }
    }
    for (i, c) in ctx.game.trash(p).iter().enumerate() {
        if ctx.registry.get(c).is_some_and(hybrid_card) {
            cands.push((Src::Trash(i), c.clone()));
        }
    }
    // Q6099/Q6113: all legal one-card and different-color pairs share one decision.
    let options: Vec<_> = cands.iter().map(|(_, card)| card.clone()).collect();
    let zones = cands
        .iter()
        .map(|(source, _)| match source {
            Src::Hand(_) => CardZone::Hand,
            Src::Trash(_) => CardZone::Trash,
        })
        .collect();
    let mut combinations = vec![Vec::new()];
    for (left, (_, card)) in cands.iter().enumerate() {
        combinations.push(vec![left]);
        for (right, (_, other)) in cands.iter().enumerate().skip(left + 1) {
            if let (Some(a), Some(b)) = (ctx.registry.get(card), ctx.registry.get(other))
                && pair_colors_can_differ(a, b)
            {
                combinations.push(vec![left, right]);
            }
        }
    }
    let chosen = ctx.for_ordered_placement(
        ctx.pick_grouped_combinations_prompt(
            options,
            vec![PromptGroup::selection(
                &PLACE_PICK,
                (0..cands.len()).collect(),
                (0, 2),
            )],
            zones,
            combinations,
            &PLACE_PICK,
        ),
        &[],
    )?;
    let cards = chosen
        .iter()
        .filter_map(|&ci| match cands.get(ci) {
            Some((Src::Hand(index), _)) => Some(UnderCardPlacement::Hand {
                index: *index,
                bottom: true,
            }),
            Some((Src::Trash(index), _)) => Some(UnderCardPlacement::Trash {
                player: p,
                index: *index,
                bottom: true,
            }),
            None => None,
        })
        .collect();
    let ops = Simultaneous::PlaceCardsUnder {
        order: PlacementOrder::Selected,
        host: me.clone(),
        cards,
    }
    .into_ops();
    if ops.is_empty() {
        return memory_after_placement(ctx, me);
    }
    let count = ops.len();
    Ok(Outcome::then_sequence(ops, move |ctx, applied| {
        if (0..count).any(|i| applied.count(i) > 0) {
            Ok(Outcome::then_sequence(
                vec![Op::Draw { player: p, n: 1 }],
                move |ctx, _| memory_after_placement(ctx, me),
            ))
        } else {
            memory_after_placement(ctx, me)
        }
    }))
}

fn memory_after_placement(ctx: &Ctx, me: Iid) -> RunResult {
    let count = ctx.game.instance(&me).map_or(0, |inst| {
        inst.under_cards(ctx.registry)
            .filter(|(_, d)| hybrid_card(*d))
            .count()
    });
    Ok(if count >= 4 {
        Outcome::Sequence(vec![Op::GainMemory {
            player: ctx.controller,
            delta: 2,
        }])
    } else {
        Outcome::Nothing
    })
}

/// inherited `[All Turns][Once Per Turn]` `When::WouldLeave` self-replacement: when the
/// [Hybrid]/[Ten Warriors] host would leave, by adding your TOP security card to the hand, it
/// doesn't leave (the ST19-11 prevent shape).
static INHERITED_PREVENT_LEAVE_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Event::WouldLeave { iid, .. } = ctx.event.clone() else {
            return false;
        };
        let Some(host) = ctx.self_iid.clone() else {
            return false;
        };
        // "When THIS Digimon would leave" — a SELF-replacement only. `When::WouldLeave` is also
        // dispatched to OTHER instances by the board-observer sweep; another card's leave must
        // neither prompt nor burn the `[Once Per Turn]` here (ST19-11).
        if iid != host {
            return false;
        }
        // "this Digimon with the [Hybrid] or [Ten Warriors] trait" — the HOST's traits gate the box.
        let trait_ok = top_card_def(ctx.game, ctx.registry, host).is_some_and(|d| {
            crate::card_query::catalog::ad1_023::TRAIT_EXACT_1.matches(&d)
                || crate::card_query::catalog::ad1_023::TRAIT_EXACT_2.matches(&d)
        });
        if !trait_ok {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PREVENT_GATE),
        payment: CostPlan::One(CostPart::AddOwnSecurityTopToHand),
        benefit: &EffectStage::Replace(|_, _| Replace::PreventLeave),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "AD1-023",
    name: "純平＆輝二＆輝一",
    card_type: CardType::Tamer,
    colors: &[Color::Black, Color::Yellow, Color::Purple],
    play_cost: CardNumber::new(5),
    also_named: &["柴山純平", "源輝二", "木村輝一"],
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
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Main Phase] [On Play]",
                "【自分のメインフェイズ開始時】【登場時】",
                "【我方主要階段開始時】【登場時】",
                "【我方的主要阶段开始时】【登场时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] [On Play] You may place up to 2 [Hybrid] trait cards with different colors from your hand or trash under this Tamer. If this effect placed, ＜Draw 1＞. Then, if there are 4 or more [Hybrid] trait cards under this Tamer, gain 2 memory.",
                "【自分のメインフェイズ開始時】【登場時】自分の手札/トラッシュから、特徴に「ハイブリッド体」を持つ色の異なるカード2枚までをこのテイマーの下に置ける。この効果で置いたなら、≪1ドロー≫。その後、このテイマーの下に特徴に「ハイブリッド体」を持つカードが4枚以上あるなら、メモリー+2。",
                "【我方主要階段開始時】【登場時】從我方手牌/廢卡區中，可將至多2張擁有「混合體」特徵顏色不同的卡片放置在此馴獸師下面。若以此效果放置卡片，《1抽》。之後，若此馴獸師下面擁有「混合體」特徵的卡片有4張以上，記憶體+2。",
                "【我方的主要阶段开始时】【登场时】可以从我方的手牌/废弃区中，将最多2张拥有“混合体”特征且颜色不同的卡牌置于此驯兽师下方。若通过此效果放置了卡牌，则《抽1张卡》。此后，若此驯兽师下方有4张或更多拥有“混合体”特征的卡牌，则内存值+2。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When this Digimon with the [Hybrid] or [Ten Warriors] trait would leave the battle area, by adding your top security card to the hand, it doesn't leave.",
                "【お互いのターン】[ターンに1回]特徴に「ハイブリッド体」/「十闘士」を持つこのデジモンがバトルエリアを離れるとき、自分のセキュリティを上から1枚手札に加えることで、離れない。",
                "【雙方回合】［每回合1次］擁有「混合體」/「十鬥士」特徵的此數碼寶貝即將離開戰鬥區時，從我方安全區最上面將1張卡片加入手牌，即不會離開。",
                "【双方的回合】[每回合1次]当拥有“混合体”/“十斗士”特征的此数码宝贝将要离开战斗区时，可将我方安防区最上方的1张卡牌加入手牌，并使此数码宝贝不会离开。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::StartOf(Phase::Main),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| main_box(ctx),
            },
        ),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| main_box(ctx),
            },
        ),
        Effect::staged(
            When::WouldLeave,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                stages: &INHERITED_PREVENT_LEAVE_STAGES,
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

    // Mono-colour [Hybrid] cards (the form supplies the trait —).
    static HYB_YELLOW: CardDef = CardDef {
        number: "T-HYB-Y",
        name: "HybYellowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        form: Form::Hybrid,
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static HYB_PURPLE: CardDef = CardDef {
        number: "T-HYB-P",
        name: "HybPurplemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        form: Form::Hybrid,
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A ＜Hybrid＞-form host carrying the buried Tamer (its inherited box is live).
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        form: Form::Hybrid,
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A trait-less host: the inherited gate must refuse it.
    static PLAIN_HOST: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A p0 [Main] Option that deletes battle iid 1 (the host), opening the would-leave window
    // (the EX10-044 deletion-driver fixture shape).
    static DEL: CardDef = CardDef {
        number: "T-DEL",
        name: "Deletemon",
        card_type: CardType::Option,
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                    iid: ctx.game.test_reference(1),
                }]))
            },
        })],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 100;
        g
    }

    #[test]
    fn data_lines() {
        assert_eq!(CARD.also_named, &["柴山純平", "源輝二", "木村輝一"]);
        assert_eq!(CARD.colors, &[Color::Black, Color::Yellow, Color::Purple]);
        assert_eq!(CARD.play_cost, 5);
        assert_eq!(CARD.effects.len(), 4);
        assert_eq!(CARD.effects[0].when, When::StartOf(Phase::Main));
        assert_eq!(CARD.effects[1].when, When::OnPlay);
        assert_eq!(CARD.effects[2].when, When::WouldLeave);
        assert_eq!(CARD.effects[2].active_at, ActiveAt::Inherited);
        assert!((CARD.effects[2].uses_per_turn == 1));
        assert_eq!(CARD.effects[3].when, When::Security);
    }

    // Main box (the AD1-020 twin): place 1 from hand + 1 from trash (different colors) → ＜Draw 1＞.
    #[test]
    fn places_hand_and_trash_and_draws() {
        let reg = Registry::new(vec![&CARD, &HYB_YELLOW, &HYB_PURPLE]);
        let mut g = base();
        g.players[0].battle.push(inst(5, &["AD1-023"]));
        g.players[0].hand = vec!["T-HYB-Y".into()];
        g.players[0].trash = vec!["T-HYB-P".into()];
        let answers = [
            Answer::Indices(vec![0, 1]), // hand and trash sources in one decision
        ];
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(5),
            Some("AD1-023".into()),
            0,
            crate::LiveEvent::InvokedOnPlay { iid: 5 },
            When::OnPlay,
            None,
            None,
            None,
            &answers,
            0,
        );
        match main_box(&ctx).expect("no pause") {
            crate::OutcomeData::ThenSequence { ops, .. } => {
                assert!(
                    matches!(&(ops.as_slice()), [crate::OpData::Simultaneous(crate::SimultaneousData::PlaceCardsUnder { host: expected_instance_0, cards , .. })] if expected_instance_0.eq(&ctx.game.test_reference(5)) && (cards == &vec![crate::UnderCardPlacementData::Hand { index: 0, bottom: true }, crate::UnderCardPlacementData::Trash { player: 0, index: 0, bottom: true }]))
                );
                assert!(
                    !ops.iter().any(|o| matches!(o, crate::OpData::Draw { .. })),
                    "draw waits for actual placement"
                );
                assert!(
                    !ops.iter()
                        .any(|o| matches!(o, crate::OpData::GainMemory { .. })),
                    "only 2 [Hybrid] under after placing — no memory gain"
                );
            }
            other => panic!("expected Then, got {other:?}"),
        }
    }

    // Inherited prevent: the host would be deleted → pay the TOP security card to the hand →
    // the host stays (security −1, hand +1). A SECOND leave the same turn is NOT prevented
    // (§15-14-1: acceptance burnt the OPT).
    #[test]
    fn inherited_prevent_pays_top_security_then_opt_burnt() {
        let reg = Registry::new(vec![&CARD, &HOST, &FILL, &DEL]);
        let mut g = base();
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["AD1-023", "T-HOST"]));
        g.players[0].security = vec![
            SecCard::down("T-FILL".into()),
            SecCard::down("T-FILL".into()),
        ];
        g.players[0].hand = vec!["T-DEL".into(), "T-DEL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true)); // accept the prevent gate
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "the leave was prevented — the host is still in the battle area"
        );
        assert_eq!(
            c.players[0].security.len(),
            1,
            "the TOP security card paid the cost"
        );
        assert!(
            c.players[0].hand.iter().any(|h| h == "T-FILL"),
            "the security card was added to the HAND (not trashed)"
        );
        // The second deletion the same turn: the OPT is burnt, so the host leaves.
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "[Once Per Turn] burnt — the second leave proceeds"
        );
        assert_eq!(c.players[0].security.len(), 1, "no second payment");
    }

    // Empty security ⇒ the cost is unpayable ⇒ the prevent is never offered — the host leaves
    // and no yes/no gate is raised.
    #[test]
    fn empty_security_no_offer_host_leaves() {
        let reg = Registry::new(vec![&CARD, &HOST, &DEL]);
        let mut g = base();
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["AD1-023", "T-HOST"]));
        g.players[0].hand = vec!["T-DEL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        let mut yesno_seen = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            if matches!(
                e.decision().map(|d| d.kind.selection_kind().clone()),
                Some(DecisionKind::YesNo)
            ) {
                yesno_seen += 1;
            }
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert_eq!(yesno_seen, 0, "no gate was offered with 0 security");
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the host left (nothing to pay with)"
        );
    }

    // Another instance's leave must neither prompt nor prevent (self-replacement scoping).
    #[test]
    fn other_instances_leave_not_prevented() {
        let reg = Registry::new(vec![&CARD, &HOST, &FILL]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["AD1-023", "T-HOST"]));
        g.players[0].security = vec![SecCard::down("T-FILL".into())];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("AD1-023".into()),
            0,
            crate::LiveEvent::WouldLeave {
                iid: 9,
                by_player: None,
                battle: false,
                kind: LeaveKind::Deleted,
            },
            When::WouldLeave,
            None,
            None,
            None,
            &[],
            0,
        ))
        .test_activation();
        assert!(
            matches!(
                CARD.effects[2].test_run(&ctx).expect("no pause"),
                crate::OutcomeData::Nothing
            ),
            "another card's leave is out of scope"
        );
    }

    // The inherited gate refuses a host without the [Hybrid]/[Ten Warriors] trait.
    #[test]
    fn inherited_requires_hybrid_or_ten_warriors_host() {
        let reg = Registry::new(vec![&CARD, &PLAIN_HOST, &FILL]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["AD1-023", "T-PLAIN"]));
        g.players[0].security = vec![SecCard::down("T-FILL".into())];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("AD1-023".into()),
            0,
            crate::LiveEvent::WouldLeave {
                iid: 1,
                by_player: None,
                battle: false,
                kind: LeaveKind::Deleted,
            },
            When::WouldLeave,
            None,
            None,
            None,
            &[],
            0,
        ))
        .test_activation();
        assert!(
            matches!(
                CARD.effects[2].test_run(&ctx).expect("no pause"),
                crate::OutcomeData::Nothing
            ),
            "a trait-less host must neither prompt nor prevent"
        );
    }

    // box1 [On Play], run through the ENGINE (the tests above call the pure handler directly):
    // playing from hand, place the hand yellow + trash purple [Hybrid] cards → ＜Draw 1＞.
    #[test]
    fn on_play_engine_places_hand_and_trash_draws() {
        let reg = Registry::new(vec![&CARD, &HYB_YELLOW, &HYB_PURPLE]);
        let mut g = base();
        g.players[0].hand = vec!["AD1-023".into(), "T-HYB-Y".into()];
        g.players[0].trash = vec!["T-HYB-P".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted_with_placement_order(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[
                Answer::Indices(vec![0, 1]), // hand and trash sources in one decision
            ],
        );
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack().contains(&"AD1-023".to_string()))
            .expect("Tamer landed");
        assert!(host.stack().contains(&"T-HYB-Y".to_string()));
        assert!(host.stack().contains(&"T-HYB-P".to_string()));
        assert!(
            c.players[0].hand.iter().any(|c| c == "T-FILL"),
            "＜Draw 1＞"
        );
        assert!(c.players[0].trash.is_empty(), "the trash card left");
    }

    // box0 [Start of Your Main Phase], run through the ENGINE: p1 passes, opening p0's Main
    // phase — the box fires there (not from a play), placing the sole hand [Hybrid] card.
    #[test]
    fn start_of_main_engine_places_hand_draws() {
        let reg = Registry::new(vec![&CARD, &HYB_YELLOW]);
        let mut g = base();
        g.turn = 1; // p1's turn — passing opens p0's turn
        g.memory = -3;
        g.players[0].battle.push(inst(5, &["AD1-023"]));
        g.players[0].hand = vec!["T-HYB-Y".into()];
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Pass,
            // The sole candidate is selected in the same window; no second-card question follows.
            &[Answer::Indices(vec![0])],
        );
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 5)
            .expect("Tamer still there");
        assert!(
            host.stack().contains(&"T-HYB-Y".to_string()),
            "the hand [Hybrid] was placed at the start of p0's Main phase"
        );
        assert!(
            !c.players[0].hand.iter().any(|c| c == "T-HYB-Y"),
            "the hand card left"
        );
    }

    // box3 [Security]: revealed off an attack, this Tamer plays itself for free.
    #[test]
    fn security_plays_itself_for_free() {
        let reg = Registry::new(vec![&CARD, &FILL]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-FILL"])); // a Purple attacker
        g.players[1].security = vec!["AD1-023".into()];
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
        assert!(c.players[1].security.is_empty(), "checked");
        assert!(
            c.players[1].trash.is_empty(),
            "NOT trashed — played instead"
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["AD1-023".to_string()]),
            "AD1-023 placed itself as a Tamer for free"
        );
    }
}
