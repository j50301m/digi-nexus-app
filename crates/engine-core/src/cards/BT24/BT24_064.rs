//! BT24-064 Ouryumon（オウリュウモン） — Digimon / Black·Green / Lv.6 / DP 12000 / play 12 / Mega / Vaccine /
//!   [Beast Dragon]/[X Antibody]/[DigiPolice]/[SEEKERS].
//! Digivolve: Black·Green Lv.5: Cost 4 (§4-24 two single-colour OR lines).
//! [Special Digivolution Condition] [Digivolve] Lv.5 w/[DigiPolice]/[SEEKERS] trait: Cost 3.
//! [Effect]
//!   ＜Piercing＞ ＜Blocker＞
//!   [When Digivolving] Reveal the top 3 cards of your deck. You may play 1 play cost 7 or lower
//!     [DigiPolice] or [SEEKERS] trait card among them without paying the cost. Return the rest to
//!     the top or bottom of the deck.
//!   [All Turns] [Once Per Turn] When any Digimon or Tamers suspend, ＜De-Digivolve 2＞ 1 of your
//!     opponent's Digimon.
//! [Inherited] (none)
//! Security: (none)
//! (no official Q&A)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt24_064::PLAY_GATE;

use crate::decision::prompt::catalog::bt24_064::DEDIGI_PICK;

/// A play cost 7 or lower [DigiPolice]/[SEEKERS] trait card.
fn le_cost7_digipolice_seekers(d: &impl CardTraits) -> bool {
    d.is_play_cost_at_most(7)
        && (crate::card_query::catalog::bt24_064::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::bt24_064::TRAIT_EXACT_2.matches(&d))
}

/// `[When Digivolving]` (M12): reveal 3; may play 1 ≤cost-7 [DigiPolice]/[SEEKERS] card for free;
/// return the rest to the top or bottom of the deck.
fn when_digivolving_reveal_play(ctx: &Ctx) -> RunResult {
    Ok(Outcome::then_sequence(
        vec![Op::BeginReveal {
            player: ctx.controller,
            n: 3,
        }],
        |ctx, applied| {
            let Some(batch) = applied.reveal_batch(0) else {
                return Ok(Outcome::Nothing);
            };
            let reveal = ctx.revealed(&batch.clone());
            if reveal.iter().any(le_cost7_digipolice_seekers)
                && let Some(&offset) = ctx
                    .for_play(
                        ctx.controller,
                        CardZone::Deck,
                        pick_cards_from_revealed_where(
                            ctx,
                            &reveal,
                            le_cost7_digipolice_seekers,
                            0,
                            1,
                            &PLAY_GATE,
                        ),
                    )?
                    .first()
            {
                return Ok(Outcome::then_sequence(
                    vec![Op::PlayRevealedCard {
                        batch: batch.clone(),
                        offset,
                        trigger_on_play: true,
                        enters_suspended: false,
                    }],
                    move |ctx, _| return_owned_revealed_top_or_bottom(ctx, batch),
                ));
            }
            return_owned_revealed_top_or_bottom(ctx, batch)
        },
    ))
}

/// `[All Turns][OPT]` `When::WhenSuspended` (broadcast, either side, Tamers included): ＜De-Digivolve
/// 2＞ 1 opponent Digimon.
fn any_suspend_de_digivolve(ctx: &Ctx) -> RunResult {
    // "When ANY Digimon or Tamers suspend" — no owner/self gate; a Tamer suspend matches too. The
    // `Event::Suspended` broadcast (`Sim::suspend` emits it for Tamers as well) is enough to fire.
    let Event::Suspended { .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Some(target) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEDIGI_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::DeDigivolve {
        iid: target,
        max: 2,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT24-064",
    name: "オウリュウモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Green],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        // §4-24 dual colour = two single-colour OR lines.
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.5 w/[DigiPolice]/[SEEKERS] trait: Cost 3 (two lines).
        DigivolveReq {
            level: Some(5),
            cost: 3,
            traits: &["デジ対"],
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(5),
            cost: 3,
            traits: &["シーカーズ"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::BEAST_DRAGON,
        crate::TypeTrait::X_ANTIBODY,
        crate::TypeTrait::DIGIPOLICE,
        crate::TypeTrait::SEEKERS,
    ],
    properties: &[Property::Piercing, Property::Blocker],
    effect_texts: &[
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
                "[When Digivolving] Reveal the top 3 cards of your deck. You may play 1 play cost 7 or lower [DigiPolice] or [SEEKERS] trait card among them without paying the cost. Return the rest to the top or bottom of the deck.",
                "【進化時】自分のデッキの上から3枚オープンする。その中の特徴に「デジ対」/「シーカーズ」を持つ登場コスト7以下のカード1枚をコストを支払わずに登場できる。残りはデッキの上か下だけに戻す。",
                "【進化時】從我方卡組最上面翻開3張卡片。其中1張擁有「數對」/「追尋者」特徵登場消耗值7以下的卡片不需耗費消耗值即可登場。其餘卡片只放回卡組上面或下面。",
                "【进化时】翻开我方卡组最上方的3张卡牌。可以不支付费用登场其中1张拥有“数码部队”/“SEEKERS”特征且登场费用不高于7的卡牌。剩余的卡牌仅放回到卡组最上方或最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When any Digimon or Tamers suspend, ＜De-Digivolve 2＞ 1 of your opponent's Digimon.",
                "【お互いのターン】[ターンに1回]デジモン/テイマーがレストしたとき、相手のデジモン1体を≪退化2≫。",
                "【雙方回合】［每回合1次］數碼寶貝/馴獸師休息時，將對方1隻數碼寶貝《退化2》。",
                "【双方的回合】[每回合1次]当数码宝贝/驯兽师转换为休息状态时，将对方的1只数码宝贝《退化2》。",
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
                run: |ctx| when_digivolving_reveal_play(ctx),
            },
        ),
        Effect::new(
            When::WhenSuspended,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| any_suspend_de_digivolve(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BASE5: CardDef = CardDef {
        number: "T-B5",
        name: "Basefivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::DIGIPOLICE],
        ..CardDef::EMPTY
    };
    static DP5: CardDef = CardDef {
        number: "T-DP5",
        name: "DigiPolicefivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        traits: &[crate::TypeTrait::DIGIPOLICE],
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static OPP_TOP: CardDef = CardDef {
        number: "T-OT",
        name: "Opptopmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static OPP_U: CardDef = CardDef {
        number: "T-OU",
        name: "Oppundermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 60;
        g
    }

    #[test]
    fn digivolve_lines_and_printed_keywords() {
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "dual colour = OR lines"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Black] && r.level == Some(5) && r.cost == 4)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Green] && r.level == Some(5) && r.cost == 4)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["デジ対"] && r.cost == 3)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["シーカーズ"] && r.cost == 3)
        );
        assert!(test_base_traits(&CARD).any(|t| t == "X抗体"));
        assert!(CARD.properties.contains(&Property::Piercing));
        assert!(CARD.properties.contains(&Property::Blocker));
    }

    // [When Digivolving] (M12): reveal 3, play the ≤cost-7 [DigiPolice] card for free, rest to top.
    #[test]
    fn when_digivolving_plays_digipolice_rest_to_top() {
        let reg = Registry::new(vec![&CARD, &BASE5, &DP5, &FILL]);
        let mut g = game();
        // Ouryumon digivolves onto a Lv.5 [DigiPolice] base (satisfies the trait line, cost 3).
        g.players[0].battle.push(inst(1, &["T-B5"], false));
        g.players[0].hand = vec!["BT24-064".into()];
        // Deck: the §8-2-3 digivolve draw-1 pops the top (tail) FIRST, so a throwaway sits at the
        // tail; DP5 + 2 fills are the post-draw revealed top 3 ([When Digivolving] reveals AFTER the draw).
        g.players[0].deck = vec![
            "T-FILL".into(),
            "T-FILL".into(),
            "T-DP5".into(),
            "T-FILL".into(),
        ];
        g.memory = 8;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // play DP5
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(1)), // digivolution requirement
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                // §16-12: declare the full peel (what the engine used to do on its own).
                DecisionKind::ChooseNumber { max, .. } => e.answer_choice(Answer::Number(max)),
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if e.decision().unwrap().prompt.label.as_ref() != Some(&PLAY_GATE) {
                        assert!(
                            e.game().players[0].battle.iter().any(|i| i
                                .stack()
                                .last()
                                .map(String::as_str)
                                == Some("T-DP5"))
                        );
                        assert_eq!(e.decision().unwrap().prompt.revealed.len(), 2);
                    }
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseRevealedRoles { options, .. } => {
                    assert!(
                        e.game().players[0]
                            .battle
                            .iter()
                            .any(|i| i.stack_top().map(String::as_str) == Some("T-DP5"))
                    );
                    assert_eq!(e.decision().unwrap().prompt.revealed.len(), 2);
                    e.answer_choice(Answer::RoleIndices(vec![
                        (0..options.len()).collect(),
                        vec![],
                    ]))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-DP5")),
            "the [DigiPolice] card was played for free"
        );
        // The rest (2 FILLs) are back on top of the deck (ahead of the draw source, if any left).
        assert!(
            c.players[0]
                .deck
                .iter()
                .rev()
                .take(2)
                .all(|x| x == "T-FILL"),
            "rest to the deck TOP"
        );
    }

    // [All Turns][OPT]: any Digimon (either side) suspends → ＜De-Digivolve 2＞ 1 opponent Digimon.
    #[test]
    fn any_suspend_de_digivolves_opponent() {
        // A p0 [Main] driver that suspends its own Digimon (iid 3) by effect → fires Ouryumon's box.
        static SUSPENDER: CardDef = CardDef {
            number: "T-SUS",
            name: "Suspendermon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            play_cost: CardNumber::new(2),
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
        let reg = Registry::new(vec![&CARD, &SUSPENDER, &FILL, &OPP_TOP, &OPP_U]);
        let mut g = game();
        g.players[0].battle.push(inst(1, &["BT24-064"], false)); // Ouryumon (the reactor)
        g.players[0].battle.push(inst(2, &["T-SUS"], false)); // the driver
        g.players[0].battle.push(inst(3, &["T-FILL"], false)); // the Digimon that suspends
        // Opponent's Digimon: Lv.6 face T-OT over two Lv.4 T-OU. §16-12 ＜De-Digivolve 2＞ peels from
        // the TOP (the face reverts to a lower form): T-OT + 1 T-OU trashed, leaving the lowest T-OU.
        g.players[1]
            .battle
            .push(inst(10, &["T-OU", "T-OU", "T-OT"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                // §16-12: declare the full peel (what the engine used to do on its own).
                DecisionKind::ChooseNumber { max, .. } => e.answer_choice(Answer::Number(max)),
                DecisionKind::ChooseRevealedRoles { options, .. } => {
                    e.answer_choice(Answer::RoleIndices(vec![
                        (0..options.len()).collect(),
                        vec![],
                    ]))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("opp");
        assert_eq!(
            opp.stack(),
            vec!["T-OU".to_string()],
            "＜De-Digivolve 2＞ peeled the top 2 (face + 1 under), leaving the lowest form"
        );
    }

    // Revert-proof: the box is [Once Per Turn] — a second suspend the same turn does NOT re-fire.
    #[test]
    fn de_digivolve_is_once_per_turn() {
        static SUSPENDER: CardDef = CardDef {
            number: "T-SUS",
            name: "Suspendermon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            play_cost: CardNumber::new(2),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::Suspend {
                                iid: ctx.game.test_reference(3),
                            },
                            crate::OpData::Suspend {
                                iid: ctx.game.test_reference(4),
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SUSPENDER, &FILL, &OPP_TOP, &OPP_U]);
        let mut g = game();
        g.players[0].battle.push(inst(1, &["BT24-064"], false));
        g.players[0].battle.push(inst(2, &["T-SUS"], false));
        g.players[0].battle.push(inst(3, &["T-FILL"], false));
        g.players[0].battle.push(inst(4, &["T-FILL"], false));
        // Opponent Digimon with exactly 1 under-card: a first De-Digivolve 2 peels it to the top;
        // a second (if the OPT wrongly re-fired) would find nothing more to peel — assert only one
        // fired by counting the trash (2 under-cards → 1 trashed by a single De-Digivolve 2 capped
        // at the single under-card).
        g.players[1].battle.push(inst(10, &["T-OU", "T-OT"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        let mut de_digi_picks = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseDigimon { .. } => {
                    de_digi_picks += 1;
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                // §16-12: declare the full peel (what the engine used to do on its own).
                DecisionKind::ChooseNumber { max, .. } => e.answer_choice(Answer::Number(max)),
                DecisionKind::ChooseRevealedRoles { options, .. } => {
                    e.answer_choice(Answer::RoleIndices(vec![
                        (0..options.len()).collect(),
                        vec![],
                    ]))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(
            de_digi_picks, 1,
            "the [Once Per Turn] box fired only once across two suspends"
        );
    }
}
