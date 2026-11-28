//! EX3-013 Chaosdramon（カオスドラモン） — Digimon / Red·Black / Lv.6 / DP 12000 / play 12 / Mega / Virus / [Machine].
//! Digivolve: Red/Black Lv.5: Cost 4 (§4-24 two single-colour OR lines).
//! [Special Digivolution Condition] [Digivolve]1 from [Machinedramon].
//! [Effect]
//!   [On Play][When Digivolving] By placing up to 3 red and/or black level 5 cards with [Cyborg] in
//!     their traits and different card numbers from your hand and/or trash under this Digimon as its
//!     bottom digivolution cards, ＜De-Digivolve 1＞ 1 of your opponent's Digimon for each card placed
//!     by this effect.
//!   [All Turns] When this Digimon would be deleted or returned to your hand or deck, you may trash 2
//!     level 5 cards in this Digimon's digivolution cards to prevent it from leaving play.
//! [Inherited] (none) / [Security] (none)
//!
//! References: Q2982, Q3521, Q3522, §15-7, §15-8-5.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex3_013::DEDIGI_PICK;
use crate::decision::prompt::catalog::ex3_013::PLACE_PICK;
use crate::decision::prompt::catalog::ex3_013::PREVENT_GATE;
use crate::decision::prompt::catalog::ex3_013::PREVENT_PICK;

/// A LEVEL-5 RED-or-BLACK Digimon card with [Cyborg] in its traits (off-field zones read printed
/// `def.colors`; [Cyborg] via the A7-alias-aware `base_traits`).
fn cyborg_lv5_red_or_black(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_level().equal_to(5)
        && d.printed_colors()
            .iter()
            .any(|c| matches!(c, Color::Red | Color::Black))
        && crate::card_query::catalog::ex3_013::TRAIT_EXACT_1.matches(&d)
}

/// `[On Play]`/`[When Digivolving]`: place up to 3 distinct-numbered Lv.5 red/black [Cyborg] cards
/// from hand/trash under this Digimon, then ＜De-Digivolve 1＞ 1 opponent Digimon per placed card.
static PLACE: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Required,
    payment: CostPlan::One(CostPart::PlaceOwnCardsUnder {
        distinct_numbers: true,
        sources: CostPlacementSources::Zones(CostCardSources::HandOrTrash),
        accept: cyborg_lv5_red_or_black,
        count: CostCardCount::UpTo(3),
        pick: CostMixedCardPick::Together(&PLACE_PICK),
        host: CostPlacementHost::This,
        position: CostPlacementPosition::Bottom,
    }),
    benefit: &EffectStage::Process(|ctx, input| {
        repeat_de_digivolve_1(ctx, input.paid().unwrap().applied().count(0), &DEDIGI_PICK)
    }),
});

/// `[All Turns]` `When::WouldLeave` self-prevent: when this Digimon would be deleted or returned to
/// hand/deck, you may trash 2 Lv.5 digivolution cards to prevent it from leaving.
static WOULD_LEAVE_PREVENT_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Event::WouldLeave { iid, kind, .. } = &ctx.event else {
            return false;
        };
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // `When::WouldLeave` reaches every instance of the leaver's controller (incl. board observers) —
        // self-prevent only.
        if *iid != me {
            return false;
        }
        // "deleted or returned to your hand or deck" — NOT a move to the security stack.
        if !matches!(kind, LeaveKind::Deleted | LeaveKind::ReturnedToHandOrDeck) {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PREVENT_GATE),
        payment: CostPlan::One(CostPart::TrashMatchingDigivolution {
            hosts: |ctx| ctx.self_iid.clone().into_iter().collect(),
            accept: Some(|d| d.printed_level().equal_to(5)),
            count: CostCardCount::Exact(2),
            prompt: &PREVENT_PICK,
            auto_all: false,
        }),
        benefit: &EffectStage::Replace(|_, _| Replace::PreventLeave),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "EX3-013",
    name: "カオスドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Black],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        // §4-24: the printed Red/Black Lv.5 line = two single-colour OR lines.
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve]1 from [Machinedramon] (bare-bracket exact name).
        DigivolveReq {
            cost: 1,
            name_exact: Some("ムゲンドラモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::MACHINE],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play][When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play][When Digivolving] By placing up to 3 red and/or black level 5 cards with [Cyborg] in their traits and different card numbers from your hand and/or trash under this Digimon as its bottom digivolution cards, ＜De-Digivolve 1＞ 1 of your opponent's Digimon for each card placed by this effect.",
                "【登場時】【進化時】自分の手札かトラッシュから、特徴に「サイボーグ型」を持つ赤か黒のLv.5のカードナンバーの異なるカード3枚までをこのデジモンの進化元の下に置くことで、相手のデジモン1体を置いた1枚ごとに≪退化1≫。",
                "【登場時】【進化時】從我方的手牌或廢卡區中，將至多3張擁有「生化型」特徵紅色或黑色Lv.5卡片編號不同的卡片放置在此數碼寶貝的進化元下面，每放置1張，對方1隻數碼寶貝《退化1》。",
                "【登场时】【进化时】可从我方的手牌或废弃区中，将最多3张卡牌编号不同且拥有“改造型”特征的红色或黑色Lv.5卡牌置于此数码宝贝的进化源最下方，并将对方的1只数码宝贝，每放置1张而《退化1》。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When this Digimon would be deleted or returned to your hand or deck, you may trash 2 level 5 cards in this Digimon's digivolution cards to prevent it from leaving play.",
                "【お互いのターン】このデジモンが消滅するときか、手札、デッキに戻るとき、このデジモンの進化元から、Lv.5のカード2枚を破棄することで、消滅せず、手札、デッキに戻らない。",
                "【雙方回合】此數碼寶貝即將消滅時，或即將放回手牌、卡組時，從此數碼寶貝的進化元中，廢除2張Lv.5的卡片，此數碼寶貝即不會消滅，不會放回手牌、卡組。",
                "【双方的回合】当此数码宝贝将要被消灭时，或将要放回到手牌、卡组时，可从此数码宝贝的进化源中丢弃2张Lv.5卡牌，并使此数码宝贝不会被消灭，不会放回到手牌、卡组。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &PLACE,
            },
        ),
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &PLACE,
            },
        ),
        Effect::staged(
            When::WouldLeave,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &WOULD_LEAVE_PREVENT_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // Lv.5 [Cyborg] Digimon: one red, one black (both qualify, distinct numbers).
    static CYB5_RED: CardDef = CardDef {
        number: "T-C5R",
        name: "Cyborg5Red",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::CYBORG],
        ..CardDef::EMPTY
    };
    static CYB5_BLACK: CardDef = CardDef {
        number: "T-C5B",
        name: "Cyborg5Black",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::CYBORG],
        ..CardDef::EMPTY
    };
    // Opponent stack cards for the ＜De-Digivolve＞ target.
    static OPP3: CardDef = CardDef {
        number: "T-O3",
        name: "Opp3",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP4: CardDef = CardDef {
        number: "T-O4",
        name: "Opp4",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP5: CardDef = CardDef {
        number: "T-O5",
        name: "Opp5",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    // Generic Lv.5 under-cards for the would-leave prevent.
    static U5A: CardDef = CardDef {
        number: "T-U5A",
        name: "Under5A",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static U5B: CardDef = CardDef {
        number: "T-U5B",
        name: "Under5B",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    // A p0 [Main] Digimon that deletes iid 1 (a Cause::Effect deletion of Chaosdramon).
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Deleter",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        effects: &[Effect::new(
            When::Main,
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
    // A p0 [Main] Digimon that BOUNCES iid 1 to hand (a return-to-hand leave).
    static BOUNCER: CardDef = CardDef {
        number: "T-BNC",
        name: "Bouncer",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::ReturnToHand {
                            iid: ctx.game.test_reference(1),
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // The special line "[Digivolve]1 from [Machinedramon]" is present (data shape).
    #[test]
    fn special_machinedramon_line() {
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("ムゲンドラモン") && r.cost == 1)
        );
        // §4-24 dual colour → single-colour OR lines only.
        assert!(CARD.digivolve.iter().all(|r| r.colors.len() <= 1));
    }

    // [On Play]: place a red [Cyborg] from hand and a black [Cyborg] from trash (2 placed), then
    // ＜De-Digivolve 1＞ the opponent's Digimon twice (its 3-card stack drops to 1).
    #[test]
    fn on_play_places_two_and_dedigivolves_per_card() {
        let reg = Registry::new(vec![&CARD, &CYB5_RED, &CYB5_BLACK, &OPP3, &OPP4, &OPP5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 20; // covers the play cost 12
        g.next_iid = 50;
        g.players[0].hand = vec!["EX3-013".into(), "T-C5R".into()];
        g.players[0].trash = vec!["T-C5B".into()];
        // Opponent Digimon with a 3-card stack (top = Lv.5) to survive two ＜De-Digivolve 1＞ hits.
        g.players[1]
            .battle
            .push(inst(10, &["T-O3", "T-O4", "T-O5"]));
        let mut e = Engine::new(g, &reg);
        let mut r = crate::cards::common::act_with_placement_order(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
        );
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                // The mass place pick (candidates: hand T-C5R pos0, trash T-C5B pos1) — place both.
                DecisionKind::ChooseCards { .. } | DecisionKind::ChooseMaterials { .. } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices(vec![0, 1]),
                    )
                }
                // Each ＜De-Digivolve 1＞ targets the lone opponent Digimon (iid 10).
                DecisionKind::ChooseDigimon { .. } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Iids(vec![10]),
                    )
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Number(options.len() as i32),
                    )
                }
                _ => crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("EX3-013"))
            .expect("Chaosdramon played");
        assert!(
            host.stack().contains(&"T-C5R".to_string())
                && host.stack().contains(&"T-C5B".to_string()),
            "both Lv.5 [Cyborg] cards were placed as digivolution cards"
        );
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("opp present");
        assert_eq!(
            opp.stack().len(),
            1,
            "two ＜De-Digivolve 1＞ hits trashed the top 2 cards (stopped at the Lv.3)"
        );
    }

    // Box coverage: [When Digivolving] (effect[1]) — same handler as [On Play]:
    // digivolving into this card places 1 [Cyborg] from hand, then ＜De-Digivolve 1＞s once.
    #[test]
    fn when_digivolving_places_one_and_dedigivolves_once() {
        let reg = Registry::new(vec![&CARD, &CYB5_RED, &CYB5_BLACK, &OPP3, &OPP4, &OPP5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 20;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-C5R"])); // Red Lv.5 — matches the digivolve req
        g.players[0].hand = vec!["EX3-013".into(), "T-C5B".into()];
        g.players[1]
            .battle
            .push(inst(10, &["T-O3", "T-O4", "T-O5"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } | DecisionKind::ChooseMaterials { .. } => {
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let host = c.players[0].battle.iter().find(|i| i.iid == 1).unwrap();
        assert!(
            host.stack().contains(&"T-C5B".to_string()),
            "the [Cyborg] card was placed as a digivolution card"
        );
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("opp present");
        assert_eq!(
            opp.stack().len(),
            2,
            "one ＜De-Digivolve 1＞ hit trashed the top card"
        );
    }

    // [On Play] "different card numbers": picking two copies of the SAME number places only ONE.
    #[test]
    fn on_play_distinct_numbers_only() {
        let reg = Registry::new(vec![&CARD, &CYB5_RED, &OPP3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 20;
        g.next_iid = 50;
        g.players[0].hand = vec!["EX3-013".into(), "T-C5R".into(), "T-C5R".into()];
        g.players[1].battle.push(inst(10, &["T-O3", "T-O4"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } | DecisionKind::ChooseMaterials { .. } => {
                    let snapshot = serde_json::to_value(e.snapshot()).unwrap();
                    assert_eq!(
                        e.answer_choice(Answer::Indices(vec![0, 1])),
                        StepResult::AwaitDecision
                    );
                    assert_eq!(serde_json::to_value(e.snapshot()).unwrap(), snapshot);
                    e.answer_choice(Answer::Indices(vec![1]))
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("EX3-013"))
            .expect("Chaosdramon played");
        let placed = host
            .stack()
            .iter()
            .filter(|c| c.as_str() == "T-C5R")
            .count();
        assert_eq!(placed, 1, "only ONE T-C5R placed (different card numbers)");
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-C5R".to_string()),
            "the duplicate stayed in hand"
        );
    }

    // [All Turns] would-leave prevent: an EFFECT deletion is prevented by trashing 2 Lv.5 under-cards.
    #[test]
    fn effect_deletion_prevented_by_trashing_two_lv5() {
        let reg = Registry::new(vec![&CARD, &U5A, &U5B, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["T-U5A", "T-U5B", "EX3-013"]));
        g.players[0].battle.push(inst(2, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } | DecisionKind::ChooseMaterials { .. } => {
                    e.answer_choice(Answer::Indices(vec![0, 1]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("Chaosdramon survived");
        assert_eq!(
            host.stack(),
            &["EX3-013".to_string()],
            "the 2 Lv.5 digivolution cards were trashed as the prevent cost"
        );
    }

    // [All Turns] would-leave prevent also covers a return-to-hand (bounce).
    #[test]
    fn bounce_prevented_by_trashing_two_lv5() {
        let reg = Registry::new(vec![&CARD, &U5A, &U5B, &BOUNCER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["T-U5A", "T-U5B", "EX3-013"]));
        g.players[0].battle.push(inst(2, &["T-BNC"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } | DecisionKind::ChooseMaterials { .. } => {
                    e.answer_choice(Answer::Indices(vec![0, 1]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "Chaosdramon did NOT return to hand (the leave was prevented)"
        );
        assert!(
            !c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"EX3-013".to_string()),
            "Chaosdramon is not in hand"
        );
    }

    // Only 1 Lv.5 under-card → the cost can't be met, so the gate isn't offered and the deletion lands.
    #[test]
    fn one_lv5_cannot_prevent() {
        let reg = Registry::new(vec![&CARD, &U5A, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-U5A", "EX3-013"])); // only 1 Lv.5 under-card
        g.players[0].battle.push(inst(2, &["T-DEL"]));
        let mut saw_gate = false;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            if matches!(
                e.decision().expect("d").kind,
                DecisionKind::YesNo | DecisionKind::Confirm
            ) {
                saw_gate = true;
            }
            r = e.answer_choice(Answer::Bool(true));
        }
        assert!(
            !saw_gate,
            "no 2-card Lv.5 pair → the prevent gate is never offered"
        );
        assert!(
            !e.committed().players[0].battle.iter().any(|i| i.iid == 1),
            "Chaosdramon was deleted"
        );
    }

    // §15-7-2 / Q2006 + Q2002: the controller also has a BT10-084 Tactimon with NO
    // digivolution cards. On the opponent's turn it may take the trash instead, and a redirect onto a
    // bare stack "still resolves, trashing nothing" (Q2002) — so none of the cards the cost asked for
    // are removed, the "by trashing" condition is unmet, and the leave happens after all.
    #[test]
    fn a_tactimon_redirect_onto_a_bare_stack_leaves_the_cost_unmet() {
        let reg = Registry::new(vec![
            &CARD,
            &U5A,
            &U5B,
            &DELETER,
            &crate::cards::card_bt10_084::CARD,
        ]);
        let mut g = Game::new();
        // The box is cause-unqualified, but Tactimon's redirect is [Opponent's Turn] — so here the
        // deleter belongs to p1 and it is p1's turn.
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = -5;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["T-U5A", "T-U5B", "EX3-013"]));
        g.players[0].battle.push(inst(3, &["BT10-084"])); // bare Tactimon
        g.players[1].battle.push(inst(2, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } | DecisionKind::ChooseMaterials { .. } => {
                    e.answer_choice(Answer::Indices(vec![0, 1]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::ChooseReaction { .. } => e.answer_choice(Answer::Number(0)),
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(guard < 25, "the decision loop terminated");
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "§15-7-2: the redirect trashed 0 of 2 ⇒ the cost is unmet ⇒ Chaosdramon was deleted"
        );
    }
    // Q2982: the ＜De-Digivolve 1＞ per placed card are separate resolutions processed one at a time,
    // so the SECOND round chooses on the board the first peel left — the Digimon the first round
    // peeled is already one card shorter in the window the second round opens.
    // REVERT-PROOF: collect both picks before the ops (one batch off the pre-effect snapshot) and
    // round 2's window opens on a board where nothing has been peeled yet.
    #[test]
    fn the_second_de_digivolve_reads_the_board_the_first_one_left() {
        let reg = Registry::new(vec![&CARD, &CYB5_RED, &CYB5_BLACK, &OPP3, &OPP4, &OPP5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 20;
        g.next_iid = 50;
        g.players[0].hand = vec!["EX3-013".into(), "T-C5R".into()];
        g.players[0].trash = vec!["T-C5B".into()];
        // iid 20 holds exactly 1 digivolution card; iid 21 holds 2.
        g.players[1].battle.push(inst(20, &["T-O4", "T-O5"]));
        g.players[1]
            .battle
            .push(inst(21, &["T-O3", "T-O4", "T-O5"]));
        let mut e = Engine::new(g, &reg);
        let mut r = crate::cards::common::act_with_placement_order(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
        );
        let mut round = 0;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                // The mass place pick (hand T-C5R pos 0, trash T-C5B pos 1) — place both.
                DecisionKind::ChooseCards { .. } | DecisionKind::ChooseMaterials { .. } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices(vec![0, 1]),
                    )
                }
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&20) => {
                    round += 1;
                    // The board the window is raised on — what the player is looking at while
                    // deciding, not a probe of what picking would do.
                    let seen = e.game().players[1]
                        .battle
                        .iter()
                        .find(|i| i.iid == 20)
                        .map(|i| i.stack().len())
                        .unwrap_or(0);
                    if round == 1 {
                        assert_eq!(seen, 2, "round 1 opens before anything was peeled");
                        crate::cards::common::resume_with_placement_order(
                            &mut e,
                            Answer::Iids(vec![20]),
                        )
                    } else {
                        assert_eq!(
                            seen, 1,
                            "round 2 opens on the board round 1 left: iid 20 is already peeled"
                        );
                        crate::cards::common::resume_with_placement_order(
                            &mut e,
                            Answer::Iids(vec![21]),
                        )
                    }
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Number(options.len() as i32),
                    )
                }
                _ => crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(true)),
            };
        }
        assert_eq!(round, 2, "2 placed cards = 2 rounds");
        let c = e.committed();
        let stack_len = |iid: crate::Iid| {
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == iid)
                .map(|i| i.stack().len())
                .unwrap_or(0)
        };
        assert_eq!(stack_len(20), 1, "iid 20 lost its only digivolution card");
        assert_eq!(stack_len(21), 2, "iid 21 lost one of its two");
    }

    // §15-7-3: an incomplete two-card payment cannot enter the peel stage.

    #[test]
    fn incomplete_placement_cannot_start_the_peels() {
        let reg = Registry::new(vec![&CARD, &CYB5_RED, &CYB5_BLACK, &OPP4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.players[0].battle.push(inst(1, &["EX3-013"]));
        g.players[0].trash = vec!["T-C5R".into(), "T-C5B".into()];
        g.players[1].battle.push(inst(10, &["T-O4"]));
        let answers = [Answer::Indices(vec![0, 1]), Answer::Iids(vec![10])];
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX3-013".into()),
            0,
            crate::LiveEvent::InvokedOnPlay { iid: 1 },
            When::OnPlay,
            None,
            None,
            None,
            &answers,
            0,
        );
        let ctx = ctx.test_activation();
        let crate::OutcomeData::PaidSequence(crate::PaidContinuationData {
            cost: ops, then, ..
        }) = CARD.effects[0].test_run(&ctx).expect("no pause")
        else {
            panic!("expected the two-step place-then-peel shape");
        };
        assert!(
            matches!(ops.as_slice(), [crate::OpData::Simultaneous(crate::SimultaneousData::PlaceCardsUnder { cards, .. })] if cards.len() == 2),
            "one trash placement of two cards, got {ops:?}"
        );
        let outcome = then(
            &ctx,
            &crate::AppliedData::test_from_reports(vec![crate::OpReportData::simultaneous(vec![
                crate::OpReportData::Took,
                crate::OpReportData::Failed,
            ])]),
        )
        .expect("no pause");
        assert!(
            matches!(outcome, crate::OutcomeData::Nothing),
            "incomplete placement: {outcome:?}"
        );
    }
}
