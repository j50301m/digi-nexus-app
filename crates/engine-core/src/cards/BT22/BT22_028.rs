//! BT22-028 Ariemon（アリエモン） — Digimon / Blue / Lv.7 / DP 14000 / play 14 / Mega / Data /
//!   [Aquatic][LIBERATOR].
//! Digivolve: Blue Lv.6: Cost 4.
//!   [Special Digivolution Condition] [Digivolve] While you have [Yao Qinglan], [MarineBullmon]:
//!   Cost 6.
//! [Effect]
//!   ＜Decode (Lv.6 or lower w/[Aqua]/[Sea Animal] in any trait)＞
//!   [When Digivolving] You may play 1 each of level 3, level 4 and level 5 Digimon cards with [Aqua]
//!     or [Sea Animal] in any of their traits from this Digimon's digivolution cards without paying
//!     the costs.
//!   [When Digivolving] [When Attacking] By placing 1 of your other Digimon as this Digimon's bottom
//!     digivolution card, return 1 of your opponent's Digimon to the bottom of the deck and this
//!     Digimon unsuspends.
//! [Inherited] (none)
//! [Security] (none)
//!
//! References: Q4878, Q5213, §15-7.

use crate::card_query::catalog::bt22_028 as query;
use crate::cards::prelude::*;

static DEC: DecodeSpec = DecodeSpec {
    trait_fragments: &["水棲"],
    level: Some(6),
    level_or_lower: true,
    ..DecodeSpec::EMPTY
};

use crate::decision::prompt::catalog::bt22_028::PLACE_OTHER_GATE;
use crate::decision::prompt::catalog::bt22_028::PLACE_OTHER_PICK;
use crate::decision::prompt::catalog::bt22_028::PLAY_GATE;
use crate::decision::prompt::catalog::bt22_028::PLAY_PICK;
use crate::decision::prompt::catalog::bt22_028::RETURN_PICK;

fn have_yao(pctx: &PersistentCtx) -> bool {
    controls_field_card(pctx.game, pctx.registry, pctx.controller, |d| {
        d.matches_name(&query::PRINTED_1)
    })
}
fn aqua_sea_of_level(d: LiveCard<'_>, want: u8) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_level().equal_to(want)
        && has_aqua_trait(&d, &crate::card_query::catalog::bt22_028::TRAIT_CONTAINS_1)
}

/// `[When Digivolving]`: play 1 each of Lv.3/4/5 [Aquatic]/[Sea Animal] under-cards free (Q5213 —
/// all available levels).
fn play_one_each_level(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Some(inst) = ctx.game.instance(&me) else {
        return Ok(Outcome::Nothing);
    };
    // Candidate under-card stack indices per level (§4-3-3 digivolution cards = below the top).
    let cands_of = |want: u8| -> Vec<usize> {
        inst.under_cards(ctx.registry)
            .filter(|(_, d)| aqua_sea_of_level(*d, want))
            .map(|(i, _)| i)
            .collect()
    };
    // "You may play 1 each …" — a single labeled gate; skip entirely if no level has a candidate.
    if [3u8, 4, 5].iter().all(|&w| cands_of(w).is_empty()) {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY_GATE, |ctx| {
        // §15-7-1: when a level has MORE THAN ONE qualifying card, the player chooses which to play;
        // one candidate is forced (a card has a single level, so per-level pools never overlap).
        let mut chosen = Vec::new();
        for want in [3u8, 4, 5] {
            if let Some(card) = ctx.for_play(
                ctx.controller,
                CardZone::Under,
                ctx.choose_under_card_prompt(&me, |d| aqua_sea_of_level(d, want), &PLAY_PICK),
            )? {
                chosen.push(card);
            }
        }
        if chosen.is_empty() {
            return Ok(Outcome::Nothing);
        }
        // Emit in DESCENDING stack index so an earlier removal doesn't invalidate a later index.
        chosen.sort_unstable_by_key(|card| card.position());
        chosen.reverse();
        let ops = Simultaneous::PlayWithoutPaying {
            sources: chosen
                .into_iter()
                .map(|card| PlaySource::Under { card })
                .collect(),
            trigger_on_play: true,
            enters_suspended: false,
            then_grant: None,
        }
        .into_ops();
        Ok(Outcome::Sequence(ops))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// `[When Digivolving]/[When Attacking]`: place 1 of your other Digimon under this one, return 1
/// opponent Digimon to the deck bottom, and unsuspend this Digimon.
static PLACE_OTHER_RETURN_UNSUSPEND_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&PLACE_OTHER_GATE),
    payment: CostPlan::One(CostPart::PlaceFieldUnderSelf {
        candidates: |ctx| ctx.all_digimons(Filter::your_digimon()),
        prompt: &PLACE_OTHER_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _input| {
        let Some(me) = ctx.self_iid.clone() else {
            return Ok(Outcome::Nothing);
        };
        // §15-7-2 / §15-8-3-7: the opponent pool is read, and chosen from, on the post-cost board.
        // §15-6: the return and the unsuspend are two processes of one effect and do not need to
        // meet each other's conditions — an empty opponent board stops only the return.
        let mut ops: Vec<Op> = Vec::new();
        let opps = ctx.all_digimons(Filter::opponent_digimon());
        if !opps.is_empty()
            && let Some(target) = ctx
                .pick_from_iids_prompt(opps, 1, 1, &RETURN_PICK)?
                .first()
                .cloned()
        {
            ops.push(Op::ReturnToDeckBottom {
                iid: target,
                top: false,
            });
        }
        ops.push(Op::Unsuspend { iid: me });
        Ok(Outcome::Sequence(ops))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "BT22-028",
    name: "アリエモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(7),
    dp: CardNumber::new(14000),
    play_cost: CardNumber::new(14),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(6),
        cost: 4,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::AQUATIC, crate::TypeTrait::LIBERATOR],
    properties: &[Property::Decode { spec: &DEC }],
    conditional_digivolve_from: &[ConditionalDigivolveFrom {
        kind: DigivolveLineKind::Condition,
        from_name: Some("マリンブルモン"),
        from_name_contains: None,
        from_pred: None,
        cost: 6,
        condition: have_yao,
    }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving] [When Attacking]",
                "【進化時】【アタック時】[ターンに1回]",
                "【進化時】【攻擊時】［每回合1次］",
                "【进化时】【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Digivolving] [When Attacking] By placing 1 of your other Digimon as this Digimon's bottom digivolution card, return 1 of your opponent's Digimon to the bottom of the deck and this Digimon unsuspends.",
                "【進化時】【アタック時】[ターンに1回]他の自分のデジモン1体をこのデジモンの進化元の下に置くことで、相手のデジモン1体をデッキの下に戻し、このデジモンをアクティブにする。",
                "【進化時】【攻擊時】［每回合1次］將我方1隻其他的數碼寶貝放置在此數碼寶貝的進化元下面，並將對方1隻數碼寶貝放回卡組下面、將此數碼寶貝置為活動狀態。",
                "【进化时】【攻击时】[每回合1次]可将我方另1只数码宝贝置于此数码宝贝的进化源最下方，并将对方的1只数码宝贝放回到其卡组最下方，且将此数码宝贝转换为活跃状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] You may play 1 each of level 3, level 4 and level 5 Digimon cards with [Aqua] or [Sea Animal] in any of their traits from this Digimon's digivolution cards without paying the costs.",
                "【進化時】このデジモンの進化元から、特徴に「水棲」を含む、Lv.3とLv.4とLv.5のデジモンカード1枚ずつをコストを支払わずに登場できる。",
                "【進化時】從此數碼寶貝的進化元中，含有「水棲」特徵、Lv.3和Lv.4和Lv.5的數碼寶貝卡各1張不需耗費消耗值即可登場。",
                "【进化时】可以从此数码宝贝的进化源中，不支付费用登场1张特征中包含“水栖”的Lv.3数码宝贝卡牌、1张特征中包含“水栖”的Lv.4数码宝贝卡牌和1张特征中包含“水栖”的Lv.5数码宝贝卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| play_one_each_level(ctx),
            },
        ),
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &PLACE_OTHER_RETURN_UNSUSPEND_STAGES,
            },
        ),
        Effect::staged(
            When::WhenAttacking,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &PLACE_OTHER_RETURN_UNSUSPEND_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BL6: CardDef = CardDef {
        number: "T-BL6",
        name: "Bl6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static OTH: CardDef = CardDef {
        number: "T-OTH",
        name: "Othmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    // Two DIFFERENT Lv.3 [Aquatic] cards to sit under Ariemon so `play_one_each_level`'s Lv.3 pool
    // has >1 candidate (exercises the §15-7-1 player pick).
    static AQ3A: CardDef = CardDef {
        number: "T-AQ3A",
        name: "Aqua3Amon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        traits: &[crate::TypeTrait::AQUATIC],
        ..CardDef::EMPTY
    };
    static AQ3B: CardDef = CardDef {
        number: "T-AQ3B",
        name: "Aqua3Bmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        traits: &[crate::TypeTrait::AQUATIC],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // §15-7-1: with TWO Lv.3 [Aquatic] under-cards, `play_one_each_level` lets the player CHOOSE which
    // to play (not auto-take the first). Answering the pick with index 1 must play the SECOND candidate
    // (stack_index 1) — revert-proof for the pass-1 pick fix (an auto-take-first would play index 0).
    #[test]
    fn play_one_each_level_lets_player_pick_among_same_level() {
        let reg = Registry::new(vec![&CARD, &AQ3A, &AQ3B]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.next_iid = 20;
        // Ariemon (top) over two Lv.3 [Aquatic] cards (stack indices 0 and 1).
        g.players[0]
            .battle
            .push(inst(1, &["T-AQ3A", "T-AQ3B", "BT22-028"], false));
        let answers = [Answer::Optional(Some(Box::new(Answer::Indices(vec![1]))))];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("BT22-028".into()),
            0,
            crate::LiveEvent::Digivolved {
                by_effect: false,
                iid: 1,
                dna: false,
                from_trash: false,
                levels: None,

                source_was_digimon: false,
            },
            When::WhenDigivolving,
            None,
            None,
            None,
            &answers,
            0,
        ))
        .test_activation();
        match play_one_each_level(&ctx).expect("no pause") {
            crate::OutcomeData::Sequence(ops) => assert!(
                matches!(
                    ops.as_slice(),
                    [crate::OpData::Simultaneous(crate::SimultaneousData::PlayWithoutPaying { sources, .. })]
                        if sources == &[crate::PlaySourceData::Under { card: crate::SelectedUnderCardData::test_selected(ctx.game.test_reference(1), 1) }]
                ),
                "played the CHOSEN Lv.3 (stack_index 1), not the auto-first — got {ops:?}"
            ),
            _ => panic!("expected a play op"),
        }
    }

    // [When Digivolving] effect[0] (`play_one_each_level`), driven through the Engine end to end
    // (the sibling test above calls the pure handler directly, which never records box coverage):
    // a Lv.3 [Aquatic] under-card is played for free.
    #[test]
    fn when_digivolving_plays_the_lone_level_under_card() {
        let reg = Registry::new(vec![&CARD, &BL6, &AQ3A]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 8;
        g.next_iid = 40;
        // Ariemon digivolves onto a Lv.6 source that already has a Lv.3 [Aquatic] under it.
        g.players[0]
            .battle
            .push(inst(1, &["T-AQ3A", "T-BL6"], false));
        g.players[0].hand = vec!["BT22-028".into()];
        g.players[0].deck = vec!["T-AQ3A".into()]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if matches!(d.kind, DecisionKind::Optional { .. })
                && d.prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref())
                    == Some(PLACE_OTHER_GATE.text())
            {
                r = e.answer_choice(Answer::Bool(false));
                continue;
            }
            r = match d.kind.selection_kind().clone() {
                kind @ (DecisionKind::ChooseCards { .. } | DecisionKind::ChooseGrouped { .. }) => {
                    e.answer_choice(crate::card_test_choices::first_complete_selection(&kind))
                }
                // Once effect[0] has played the under-card, effect[1] has an "other Digimon" to
                // place and offers its own gate — decline it, this test is about effect[0].
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(
                    d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        != Some(&PLACE_OTHER_GATE),
                )),
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(vec![options.into_iter().next().unwrap_or(0)]))
                }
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
                .any(|i| i.stack_top().map(String::as_str) == Some("T-AQ3A")),
            "the Lv.3 [Aquatic] under-card was played for free"
        );
    }

    // [When Attacking] (effect index 2): after attacking, place another friendly Digimon under
    // this one, return an opponent Digimon, and unsuspend (same body as [When Digivolving]).
    #[test]
    fn when_attacking_places_returns_and_unsuspends() {
        let reg = Registry::new(vec![&CARD, &OTH, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT22-028"], false));
        g.players[0].battle.push(inst(2, &["T-OTH"], false));
        g.players[1].battle.push(inst(10, &["T-OPP"], false));
        g.players[1].security = vec!["T-OTH".into()]; // weaker than the attacker — it survives
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[
                Answer::Iids(vec![2]),
                Answer::Iids(vec![2]),
                Answer::Iids(vec![10]),
            ],
        );
        let c = e.committed();
        assert_eq!(c.players[1].battle.len(), 0);
        let ari = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("アリエモン");
        assert!(!ari.suspended);
        assert!(ari.stack().iter().any(|c| c == "T-OTH"));
    }

    // §15-7-5: an empty opponent board does not withhold the offer, and §15-6: the return and the
    // unsuspend are two processes of one effect — the unsuspend still happens with nothing to return.
    #[test]
    fn the_place_gate_is_offered_with_no_opponent_and_still_unsuspends() {
        let reg = Registry::new(vec![&CARD, &OTH, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT22-028"], false));
        g.players[0].battle.push(inst(2, &["T-OTH"], false));
        g.players[1].security = vec!["T-OTH".into()]; // weaker than the attacker — it survives
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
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
                    == Some(&PLACE_OTHER_GATE)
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
                        == Some(&PLACE_OTHER_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(
            saw_gate,
            "the placement gate was offered with nothing to return"
        );
        let c = e.committed();
        let ari = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("アリエモン");
        assert!(
            ari.stack().iter().any(|c| c == "T-OTH"),
            "the cost was really paid — the other Digimon is a digivolution card"
        );
        assert!(!ari.suspended, "the unsuspend still ran");
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was performed, so nothing reports an unmet processing condition"
        );
    }

    #[test]
    fn structure_decode_or_lower_and_conditional_line() {
        assert!(matches!(
            CARD.properties.first(),
            Some(Property::Decode { spec }) if spec.level == Some(6) && spec.level_or_lower
        ));
        assert_eq!(CARD.conditional_digivolve_from.len(), 1);
        assert_eq!(
            CARD.conditional_digivolve_from[0].from_name,
            Some("マリンブルモン")
        );
    }

    // [When Digivolving] effect[1]: digivolve a Lv.6 into Ariemon (no [Aquatic] under → effect[0]
    // no-ops), then place the other Digimon under Ariemon, return the opponent, and unsuspend.
    #[test]
    fn digivolving_places_other_returns_opp_and_unsuspends() {
        let reg = Registry::new(vec![&CARD, &BL6, &OTH, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 8;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-BL6"], true)); // the Lv.6 source (suspended)
        g.players[0].battle.push(inst(2, &["T-OTH"], false)); // the "other" Digimon to place
        g.players[0].hand = vec!["BT22-028".into()];
        g.players[0].deck = vec!["T-BL6".into()]; // §8-1-3 draw
        g.players[1].battle.push(inst(10, &["T-OPP"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseGrouped { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(vec![options.into_iter().next().unwrap_or(0)]))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[1].battle.len(),
            0,
            "opponent returned to the deck bottom"
        );
        let ari = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("アリエモン");
        assert_eq!(ari.stack_top().map(String::as_str), Some("BT22-028"));
        assert!(!ari.suspended, "Ariemon unsuspended");
        // The other Digimon (iid 2) was placed under Ariemon (its top T-OTH is now a dvc).
        assert!(
            c.players[0].battle.iter().all(|i| i.iid != 2),
            "other Digimon left the field"
        );
        assert!(
            ari.stack().iter().any(|c| c == "T-OTH"),
            "other Digimon placed under Ariemon"
        );
    }

    // `conditional_digivolve_from`, actually taken: the alternate line is a claim about a real
    // digivolution, so it is proved by completing one. The source is named right but fails every
    // printed requirement, so the line that got paid can only be this one — and the gate card is on
    // the board, because without it the line is not offered at all.
    #[test]
    fn conditional_line_completes_a_digivolution() {
        static COND_SRC: CardDef = CardDef {
            number: "T-CSRC",
            name: "マリンブルモン",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(6),
            dp: CardNumber::new(6000),
            play_cost: CardNumber::new(5),
            ..CardDef::EMPTY
        };
        static COND_GATE: CardDef = CardDef {
            number: "T-CGATE",
            name: "姚青嵐",
            card_type: CardType::Tamer,
            colors: &[Color::Blue],
            ..CardDef::EMPTY
        };
        static COND_FILL: CardDef = CardDef {
            number: "T-CFILL",
            name: "Fillmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(2),
            dp: CardNumber::new(1000),
            play_cost: CardNumber::new(2),
            ..CardDef::EMPTY
        };
        fn field(iid: crate::Iid, card: &str) -> Instance {
            Instance::new(iid, vec![card.to_string()])
        }
        let reg = Registry::new(vec![&CARD, &COND_SRC, &COND_GATE, &COND_FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 12;
        g.next_iid = 100;
        g.players[0].battle.push(field(1, "T-CSRC"));
        g.players[0].battle.push(field(2, "T-CGATE")); // the "while you have …" gate
        g.players[0].hand = vec!["BT22-028".into()];
        g.players[0].deck = vec!["T-CFILL".into(); 6]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Number(2)],
        );
        let c = e.committed();
        assert_eq!(c.memory, 12 - 6, "the cost-6 conditional line was paid");
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("BT22-028"),
            "digivolved onto the source"
        );
    }

    // Negative: with the gate the printed text names absent, the line is not offered at all — the
    // same action that completes above now does nothing. Without this, deleting the gate from the
    // card file would leave every test here green.
    #[test]
    fn conditional_line_needs_its_board_gate() {
        static NEG_SRC: CardDef = CardDef {
            number: "T-NSRC",
            name: "マリンブルモン",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(6),
            dp: CardNumber::new(6000),
            play_cost: CardNumber::new(5),
            ..CardDef::EMPTY
        };
        static NEG_FILL: CardDef = CardDef {
            number: "T-NFILL",
            name: "Fillmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(2),
            dp: CardNumber::new(1000),
            play_cost: CardNumber::new(2),
            ..CardDef::EMPTY
        };
        fn neg_field(iid: crate::Iid, card: &str) -> Instance {
            Instance::new(iid, vec![card.to_string()])
        }
        let reg = Registry::new(vec![&CARD, &NEG_SRC, &NEG_FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 12;
        g.next_iid = 100;
        // The named source is here; the "[Yao Qinglan]" the line requires is NOT.
        g.players[0].battle.push(neg_field(1, "T-NSRC"));
        g.players[0].hand = vec!["BT22-028".into()];
        g.players[0].deck = vec!["T-NFILL".into(); 6];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        assert_eq!(
            r,
            StepResult::Idle,
            "no line is offered, so nothing happens"
        );
        let c = e.committed();
        assert_eq!(c.memory, 12, "no cost was paid");
        assert!(
            c.players[0].hand.iter().any(|x| x == "BT22-028"),
            "the hand card stayed put"
        );
    }
}
