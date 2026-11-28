//! BT15-102 Apocalymon（アポカリモン） — White Digimon, Lv.7, DP 15000, play cost 15, Mega, [Unidentified], Unknown.
//! Digivolve: Blue+Green+Black+Purple Lv.6: Cost 6 — a colour list in ONE requirement slot is an OR
//!   (Q2965), so this is FOUR single-colour Lv.6 cost-6 lines, not one 4-colour AND.
//! Effect:
//!   When this card would be played, by placing up to 3 [Dark Masters] trait cards with different
//!     names from your battle area or trash under it, reduce the play cost by 4 for each one.
//!   [End of Your Turn] [Once Per Turn] By placing 1 level 6 or lower card from your trash as this
//!     Digimon's bottom digivolution card, activate 1 [On Play] effect on that card as an effect of
//!     this Digimon. Then, trash the top 2 cards of your opponent's deck for each of this Digimon's
//!     level 6 digivolution cards.
//! Inherited: (none)   Security: (none)
//!
//! References: Q2599, Q2600, §15-7.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt15_102::EOT_GATE;
use crate::decision::prompt::catalog::bt15_102::EOT_PICK;
use crate::decision::prompt::catalog::bt15_102::WOULD_PLAY_PICK;

fn is_dark_masters(def: &impl CardTraits) -> bool {
    crate::card_query::catalog::bt15_102::TRAIT_EXACT_1.matches(&def)
}

/// `When::WouldBePlayed`: place up to 3 different-named [Dark Masters] cards (battle top cards / trash)
/// under Apocalymon → -4 cost each. Sequential optional picks, excluding already-chosen names.
static WOULD_PLAY_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Required,
    payment: CostPlan::One(CostPart::StageDistinctFieldOrTrash {
        accept: |d| is_dark_masters(d),
        max: 3,
        prompt: &WOULD_PLAY_PICK,
    }),
    benefit: &EffectStage::Replace(|_, input| {
        Replace::ReducePlayCost(4 * input.paid().map_or(0, |paid| paid.applied().count(0)) as i32)
    }),
});

/// `[End of Your Turn][Once Per Turn]` (M2): place a level≤6 trash card as the bottom digivolution
/// card, activate its `[On Play]` as Apocalymon's effect, then mill 2 × level-6-under-count off the
/// opponent's deck.
static END_OF_YOUR_TURN_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&EOT_GATE),
    payment: CostPlan::One(CostPart::PlaceOwnTrashUnder {
        host: CostPlacementHost::This,
        accept: |d| d.printed_level().matches(|l| l <= 6),
        count: CostCardCount::Exact(1),
        auto_all: false,
        prompt: &EOT_PICK,
        below_top: false,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        let p = ctx.controller;
        let Some(me) = ctx.self_iid.clone() else {
            return Ok(Outcome::Nothing);
        };
        {
            Ok(Outcome::then_sequence(
                vec![Op::ActivateEffectBox {
                    target_iid: me.clone(),
                    invocation: EffectInvocation {
                        as_this_effect: Some(me.clone()),

                        all_boxes: false,
                        under_card: None,
                        optional: false,
                    },
                    when: When::OnPlay,
                    include_under: false,
                    only_bottom: true,
                    only_top_under: false,
                }],
                move |ctx, _| {
                    // The invoked effect may change the host or its sources.
                    let lv6 = ctx.game.instance(&me).map_or(0, |i| {
                        i.under_cards(ctx.registry)
                            .filter(|(_, d)| d.printed_level().equal_to(6))
                            .count()
                    });
                    Ok(Outcome::Sequence(if lv6 == 0 {
                        Vec::new()
                    } else {
                        vec![Op::TrashTopDeck {
                            player: 1 - p,
                            n: (2 * lv6).min(u8::MAX as usize) as u8,
                        }]
                    }))
                },
            ))
        }
    }),
});

pub static CARD: CardDef = CardDef {
    number: "BT15-102",
    name: "アポカリモン",
    card_type: CardType::Digimon,
    colors: &[Color::White],
    attribute: Attribute::Unknown,
    form: Form::Mega,
    level: CardNumber::new(7),
    dp: CardNumber::new(15000),
    play_cost: CardNumber::new(15),
    traits: &[crate::TypeTrait::UNIDENTIFIED],
    digivolve: &[
        // Printed cost-area line "Blue+Green+Black+Purple Lv.6: Cost 6". A colour list in ONE
        // requirement slot is an OR (Q2965,), so it is four lines, not one `colors: &[..]`
        // AND — any ONE of the four colours, Lv.6, qualifies.
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(6),
            cost: 6,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(6),
            cost: 6,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(6),
            cost: 6,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(6),
            cost: 6,
            ..DigivolveReq::EMPTY
        },
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Your Turn] [Once Per Turn]",
                "【自分のターン終了時】［ターンに1回］",
                "【我方回合結束時】［每回合1次］",
                "【我方的回合结束时】[每回合1次]",
            )),
            text: PromptText::new(
                "[End of Your Turn] [Once Per Turn] By placing 1 level 6 or lower card from your trash as this Digimon's bottom digivolution card, activate 1 [On Play] effect on that card as an effect of this Digimon. Then, trash the top 2 cards of your opponent's deck for each of this Digimon's level 6 digivolution cards.",
                "【自分のターン終了時】［ターンに1回］自分のトラッシュから、Lv.6以下のカード1枚をこのデジモンの進化元の下に置くことで、置いたカードの【登場時】効果1つをこのデジモンの効果として発揮する。その後、このデジモンの進化元のLv.6のカード1枚ごとに、相手のデッキの上から2枚破棄する。",
                "【我方回合結束時】［每回合1次］從我方廢卡區中，將1張Lv.6以下的卡片放置在此數碼寶貝的進化元下面，放置的卡片中1項【登場時】效果將作為此數碼寶貝的效果發揮。之後，此數碼寶貝的進化元中每有1張Lv.6的卡片，從對方卡組最上面廢除2張卡片。",
                "【我方的回合结束时】[每回合1次]可从我方的废弃区中，将1张等级不高于Lv.6的卡牌置于此数码宝贝的进化源最下方，并将被放置卡牌的1个【登场时】效果作为此数码宝贝的效果发动。此后，此数码宝贝的进化源中每有1张Lv.6的卡牌，丢弃对方卡组最上方的2张卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-registration-0",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "When this card would be played, by placing up to 3 [Dark Masters] trait cards with different names from your battle area or trash under it, reduce the play cost by 4 for each one.",
                "このカードが登場するとき、自分のバトルエリア/トラッシュの特徴に「ダークマスターズ」を持ち、名称の異なるカード3枚までをこのカードの下に置くことで、置いた1枚ごとに、支払う登場コスト-4。",
                "這張卡片登場時，將我方戰鬥區/廢卡區中至多3張擁有「黑暗四天王」特徵、名稱不同的卡片放置在這張卡片下面，每放置1張，耗費登場消耗值-4。",
                "当此卡牌将要登场时，可将我方战斗区/废弃区中最多3张拥有“黑暗四天王”特征且名称不同的卡牌置于此卡牌的下方，每放置1张，需支付的登场费用-4。",
            ),
        },
    ],
    effects: &[
        Effect::staged_hand(
            HandTiming::WouldBePlayed,
            StagedProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                stages: &WOULD_PLAY_STAGES,
            },
        ),
        Effect::staged(
            When::EndOfTurn,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                stages: &END_OF_YOUR_TURN_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Dark Masters] Lv.6 with an [On Play] that gains 1 memory (to test the M2 activate).
    static DM_A: CardDef = CardDef {
        number: "T-DMA",
        name: "DarkMasterA",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        traits: &[crate::TypeTrait::DARK_MASTERS],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        effects: &[Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::GainMemory {
                            player: ctx.controller,
                            delta: 1,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static DM_B: CardDef = CardDef {
        number: "T-DMB",
        name: "DarkMasterB",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        traits: &[crate::TypeTrait::DARK_MASTERS],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    // A plain level-5 trash card whose [On Play] DRAWS 1 (a turn-flip-durable observable: the drawn
    // card persists in the controller's hand, so the test can prove the [On Play] actually fired —
    // unlike memory, which resets when `Action::Pass` flips the turn).
    static LV5: CardDef = CardDef {
        number: "T-L5",
        name: "Lv5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        effects: &[Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                        player: ctx.controller,
                        n: 1,
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    static BLUE_L6: CardDef = CardDef {
        number: "T-BL6",
        name: "Blue6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static GREEN_L6: CardDef = CardDef {
        number: "T-GR6",
        name: "Green6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static BLACK_L6: CardDef = CardDef {
        number: "T-BK6",
        name: "Black6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static PURPLE_L6: CardDef = CardDef {
        number: "T-PU6",
        name: "Purple6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static RED_L6: CardDef = CardDef {
        number: "T-RD6",
        name: "Red6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };

    // (Q2965): a colour list in ONE requirement slot is an OR, so a mono-Blue, -Green,
    // -Black, or -Purple Lv.6 source EACH satisfy the printed line on their own; a Lv.6 source with
    // none of the four colours (Red) does not.
    #[test]
    fn multi_color_digivolve_is_an_or_any_of_the_four_colours_qualifies() {
        let reg = Registry::new(vec![
            &CARD, &BLUE_L6, &GREEN_L6, &BLACK_L6, &PURPLE_L6, &RED_L6,
        ]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.players[0].battle.push(inst(1, &["T-BL6"]));
        g.players[0].battle.push(inst(2, &["T-GR6"]));
        g.players[0].battle.push(inst(3, &["T-BK6"]));
        g.players[0].battle.push(inst(4, &["T-PU6"]));
        g.players[0].battle.push(inst(5, &["T-RD6"]));
        g.players[0].hand = vec!["BT15-102".into()];
        let sim = crate::sim::Reader::new(&g, &reg);
        assert!(
            sim.can_digivolve(0, 0, 1),
            "blue-only Lv.6 source qualifies on its own (OR, Q2965)"
        );
        assert!(
            sim.can_digivolve(0, 0, 2),
            "green-only Lv.6 source qualifies on its own (OR, Q2965)"
        );
        assert!(
            sim.can_digivolve(0, 0, 3),
            "black-only Lv.6 source qualifies on its own (OR, Q2965)"
        );
        assert!(
            sim.can_digivolve(0, 0, 4),
            "purple-only Lv.6 source qualifies on its own (OR, Q2965)"
        );
        assert!(
            !sim.can_digivolve(0, 0, 5),
            "a source with none of the four listed colours does not qualify"
        );
    }

    // effect[0]: play Apocalymon, placing 1 battle [Dark Masters] + 1 trash [Dark Masters] (different
    // names) under it → cost reduced by 8 (15 → 7); both become digivolution cards.
    #[test]
    fn would_be_played_reduces_cost_by_4_each() {
        let reg = Registry::new(vec![&CARD, &DM_A, &DM_B]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT15-102".into()];
        g.players[0].deck = vec!["T-DMA".into()];
        g.players[0].battle.push(inst(5, &["T-DMA"])); // battle [Dark Masters]
        g.players[0].trash = vec!["T-DMB".into()]; // trash [Dark Masters], different name
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                // each staging pick: choose the first offered candidate.
                DecisionKind::OrderCards { selected, .. } => {
                    e.answer_choice(Answer::Indices(selected))
                }
                DecisionKind::ChooseCards { options, max, .. } => e.answer_choice(Answer::Indices(
                    (0..options.len().min(usize::from(max))).collect(),
                )),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let apoc = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("BT15-102"))
            .expect("Apocalymon in play");
        assert_eq!(
            apoc.stack().len(),
            3,
            "2 Dark Masters staged as digivolution cards + Apocalymon"
        );
        assert!(
            apoc.stack().contains(&"T-DMA".to_string())
                && apoc.stack().contains(&"T-DMB".to_string())
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 5),
            "battle Dark Masters left the field"
        );
        assert_eq!(crate::memory_from(c, 0), 3, "cost 15 - 8 = 7 paid (10 → 3)");
    }

    // effect[1] M2: EOT places a level≤6 trash card as the bottom digivolution card, activates its
    // [On Play] (gain 1 memory) as Apocalymon's effect, and mills 2 per level-6 digivolution card.
    #[test]
    fn eot_places_activates_on_play_and_mills() {
        let reg = Registry::new(vec![&CARD, &DM_A, &LV5]);
        let mut g = Game::new();
        g.turn = 0; // p0's turn ending → [End of Your Turn]
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 0; // p0 passes → turn ends
        g.next_iid = 30;
        // Apocalymon with one Lv.6 [Dark Masters] digivolution card already under it.
        g.players[0].battle.push(inst(1, &["T-DMA", "BT15-102"]));
        g.players[0].trash = vec!["T-L5".into()]; // a level-5 card with an [On Play] (draws 1)
        g.players[0].deck = vec!["D1".into()]; // the [On Play] draw source — proves the box fired
        g.players[1].deck = vec!["X1".into(), "X2".into(), "X3".into(), "X4".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass);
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
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let apoc = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("Apocalymon alive");
        // The placed level-5 card is now the BOTTOM digivolution card.
        assert_eq!(
            apoc.stack_bottom().map(String::as_str),
            Some("T-L5"),
            "placed at the bottom"
        );
        assert_eq!(apoc.stack().len(), 3, "DM_A + placed Lv5 + Apocalymon");
        assert!(
            c.players[0].trash.is_empty(),
            "the placed card left the trash"
        );
        // `only_bottom` discriminator (revert-proof): the BOTTOM card's [On Play] ran AS Apocalymon's
        // effect (drew "D1" into p0's hand). With `only_bottom: false` + `include_under: false` the op
        // would scan only the top (Apocalymon, no [On Play]) and the draw would NOT happen — so this
        // assertion fails if `only_bottom` is reverted.
        assert!(
            c.players[0].hand.iter().any(|x| x == "D1"),
            "the just-placed bottom card's [On Play] (draw 1) activated as Apocalymon's effect"
        );
        // Mill: only DM_A (Lv.6) is a level-6 digivolution card → 2 cards milled (the placed Lv5 is
        // not level 6). Assert via the opponent's trash (deck.len() also shifts from the opponent's
        // turn-start draw once `Action::Pass` flips the turn, so it is not a clean witness).
        assert_eq!(
            c.players[1].trash.len(),
            2,
            "trashed top 2 of the opponent's deck (one level-6 digivolution card → 2×1)"
        );
    }
}
