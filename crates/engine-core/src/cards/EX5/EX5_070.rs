//! EX5-070 X Antibody Proto Form（X抗体PF） — Option / White / play cost 0 / [X Antibody].
//! [Effect]
//!   While you have a Digimon, you may ignore this card's color requirements.
//!   [Security] Add this card to the hand.
//!   [Main] 1 of your Digimon without [X Antibody] in its digivolution cards may digivolve into a
//!     Digimon card with the [X Antibody] trait in your hand with the digivolution cost reduced by 1.
//!     If it did, place this card as its bottom digivolution card.
//!   (Rule) Name: Also treated as [X Antibody].
//! [Inherited]
//!   [All Turns] When this Digimon would leave the battle area other than by one of your effects, from
//!     this Digimon's digivolution cards, return 1 Digimon card to the hand and place 1 [X Antibody]
//!     on top of your security stack.
//!
//! Q3679/Q3680: [X Antibody] names include this card; the two inherited steps are independent.
//! Q3682: place this Option only after its effect actually digivolves.

use crate::card_query::catalog::ex5_070 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex5_070::DIGIVOLVE_GATE;
use crate::decision::prompt::catalog::ex5_070::RETURN_PICK;
use crate::decision::prompt::catalog::ex5_070::SECURITY_PICK;
use crate::decision::prompt::catalog::ex5_070::SOURCE_PICK;
use crate::decision::prompt::catalog::ex5_070::TARGET_PICK;

/// "the [X Antibody] trait" — the §A7 trait STRING `"X-Antibody"` (HYPHEN).
fn x_antibody_trait(d: LiveCard<'_>) -> bool {
    crate::card_query::catalog::ex5_070::TRAIT_EXACT_1.matches(&d)
}

/// `color_waiver`: while you have ANY field Digimon, the White requirement is waived.
fn waiver(pctx: &PersistentCtx) -> bool {
    controls_field_digimon(pctx.game, pctx.registry, pctx.controller, |_| true)
}

// Q3679: this source restriction uses the card name, not its trait.
fn source_without_x_antibody_under(ctx: &Ctx, iid: Iid) -> bool {
    ctx.game.instance(&iid).is_some_and(|inst| {
        !inst
            .under_cards(ctx.registry)
            .any(|(_, d)| query::PRINTED_1.matches(&d))
    })
}

/// The hand [X-Antibody] Digimon cards `source` can digivolve into, with their hand indices.
fn x_antibody_hand_targets(ctx: &Ctx, source: Iid) -> Vec<(usize, CardId)> {
    ctx.effect_digivolve_candidates(
        &source,
        CardZone::Hand,
        &crate::effect_evolution::catalog::ex5_070::RESPECT.mode(),
        LineScope::PrintedRequirements,
        None,
        &|d| d.printed_card_type() == CardType::Digimon && x_antibody_trait(d),
    )
    .into_iter()
    .filter_map(|i| ctx.game.own_hand().get(i).map(|c| (i, c.clone())))
    .collect()
}

/// `[Main]`: 1 of your Digimon (without [X Antibody] in its DVC) may digivolve into a hand [X Antibody]
/// Digimon for cost −1; if it did, place THIS Option as its bottom digivolution card.
fn main_digivolve_and_place_self(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    let sources: Vec<Iid> = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|iid| {
            source_without_x_antibody_under(ctx, iid.clone())
                && !x_antibody_hand_targets(ctx, iid.clone()).is_empty()
        })
        .collect();
    // Source and compatible hand card are one optional decision (Q3682: no evolution ⇒ no placement).
    if sources.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let hand_targets: Vec<_> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(hand_index, _)| {
            sources.iter().any(|source| {
                x_antibody_hand_targets(ctx, source.clone())
                    .iter()
                    .any(|(index, _)| index == hand_index)
            })
        })
        .map(|(index, card)| (index, card.clone()))
        .collect();
    let pairs: Vec<_> = sources
        .iter()
        .flat_map(|source| {
            let eligible = x_antibody_hand_targets(ctx, source.clone());
            hand_targets
                .iter()
                .enumerate()
                .filter_map(move |(index, (hand_index, _))| {
                    eligible
                        .iter()
                        .any(|(i, _)| i == hand_index)
                        .then_some((index, source.clone()))
                })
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
        Ok(Outcome::then_sequence(
            vec![Op::EffectDigivolveFromHand {
                controller: p,
                target: source.clone(),
                hand_index,
                payment: Payment::PrintedCost { discount: 1 },
                requirements: crate::effect_evolution::catalog::ex5_070::RESPECT.mode(),
                lines: LineScope::PrintedRequirements,
                line_cost_cap: None,
            }],
            move |_, applied| {
                Ok(if applied.took_effect(0) {
                    Outcome::Sequence(vec![Op::PlaceThisOptionUnderDigimon { host: source }])
                } else {
                    Outcome::Nothing
                })
            },
        ))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// inherited `[All Turns]` (`When::WouldLeaveSelf`): when the host would leave OTHER THAN by your
/// effect, return 1 Digimon card from its digivolution cards to the hand and place 1 [X-Antibody]
/// digivolution card on top of the security stack.
fn inherited_would_leave(ctx: &Ctx) -> RunResult {
    let Event::WouldLeave { iid, by_player, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if iid != me {
        return Ok(Outcome::Nothing); // a self-trigger only (the host carrying this under-card)
    }
    // "other than by one of your effects."
    if by_player == Some(ctx.controller) {
        return Ok(Outcome::Nothing);
    }
    let Some((pp, ix)) = crate::find_instance(ctx.game, &me) else {
        return Ok(Outcome::Nothing);
    };
    let Some(inst) = ctx.game.battle(pp).nth(ix) else {
        return Ok(Outcome::Nothing);
    };
    // "return 1 Digimon card to the hand" from the digivolution cards.
    let digimon_unders: Vec<(usize, CardId)> = inst
        .under_cards_with_ids(ctx.registry)
        .filter(|(_, _source_id, d)| d.printed_card_type() == CardType::Digimon)
        .map(|(i, source_id, _d)| (i, source_id.to_string()))
        .collect();
    // Mandatory picks (§ "as many as possible", Q3680) — a single candidate auto-resolves.
    let locations: Vec<_> = digimon_unders
        .iter()
        .map(|&(position, _)| (me.clone(), position))
        .collect();
    let selected = ctx
        .choose_under_locations_prompt(&locations, (1, 1), &RETURN_PICK)?
        .first()
        .cloned();
    if let Some(selected) = selected {
        Ok(Outcome::then_sequence(
            vec![Op::ReturnDigivolutionCardToHand {
                card: selected,
                to_deck_bottom: false,
            }],
            move |ctx, _| inherited_place_security(ctx, me),
        ))
    } else {
        inherited_place_security(ctx, me)
    }
}

fn inherited_place_security(ctx: &Ctx, host: Iid) -> RunResult {
    let Some(inst) = ctx.game.instance(&host) else {
        return Ok(Outcome::Nothing);
    };
    let cards: Vec<(usize, CardId)> = inst
        .under_cards_with_ids(ctx.registry)
        .filter(|(_, _source_id, d)| query::PRINTED_1.matches(d))
        .map(|(i, source_id, _d)| (i, source_id.to_string()))
        .collect();
    if cards.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let locations: Vec<_> = cards
        .iter()
        .map(|&(position, _)| (host.clone(), position))
        .collect();
    let Some(selected) = ctx
        .choose_under_locations_prompt(&locations, (1, 1), &SECURITY_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![{
        let card = selected;
        Op::Simultaneous(Simultaneous::PlaceDigivolutionCardsOnSecurity {
            order: PlacementOrder::Choose,
            host: card.host(),
            cards: vec![card],
            bottom: false,
        })
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX5-070",
    name: "X抗体PF",
    card_type: CardType::Option,
    colors: &[Color::White],
    play_cost: CardNumber::new(0),
    traits: &[crate::TypeTrait::X_ANTIBODY],
    also_named: &["X抗体"], // (Rule) Name: Also treated as [X Antibody]
    color_waiver: Some(waiver),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-hand",
            registrations: &[0],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Add this card to the hand.",
                "【セキュリティ】このカードを手札に加える。",
                "【安全區】將這張卡片加入手牌。",
                "【安防】此卡牌加入手牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] 1 of your Digimon without [X Antibody] in its digivolution cards may digivolve into a Digimon card with the [X Antibody] trait in your hand with the digivolution cost reduced by 1. If it did, place this card as its bottom digivolution card.",
                "【メイン】進化元に「X抗体」がない自分のデジモン1体を手札の特徴に「X抗体」を持つデジモンカードに支払う進化コスト-1で進化できる。そうしたとき、このカードをそのデジモンの進化元の下に置く。",
                "【主要】我方1隻進化元中沒有「X抗體」的數碼寶貝可耗費進化消耗值-1進化成手牌中擁有「X抗體」特徵的數碼寶貝卡。同時，將這張卡片放置在該數碼寶貝的進化元下面。",
                "【主要】可以将我方1只进化源中没有“X抗体”的数码宝贝以需支付的进化费用-1进化成手牌中拥有“X抗体”特征的数码宝贝卡牌。那样做时，将此卡牌置于该数码宝贝的进化源最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When this Digimon would leave the battle area other than by one of your effects, from this Digimon's digivolution cards, return 1 Digimon card to the hand and place 1 [X Antibody] on top of your security stack.",
                "【お互いのターン】このデジモンが自分の効果以外でバトルエリアを離れるとき、このデジモンの進化元から、デジモンカード1枚を手札に戻し、「X抗体」1枚を自分のセキュリティの上に置く。",
                "【雙方回合】此數碼寶貝因我方效果以外的原因離開戰鬥區時，從此數碼寶貝的進化元中，將1張數碼寶貝卡放回手牌，並將1張「X抗體」放置在安全區上面。",
                "【双方的回合】当此数码宝贝因我方效果以外的方式而将要离开战斗区时，从此数码宝贝的进化源中，将1张数码宝贝卡牌放回到手牌中，并将1张“X抗体”置于我方的安防区最上方。",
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
                run: |_| Ok(Outcome::Sequence(vec![Op::ReturnThisSecurityCard])),
            },
        ),
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_digivolve_and_place_self(ctx),
        }),
        Effect::new(
            When::WouldLeaveSelf,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| inherited_would_leave(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A white Lv.4 base (no X-Antibody) — the digivolve source.
    static BASE4: CardDef = CardDef {
        number: "T-B4",
        name: "Base4mon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A white Lv.5 [X-Antibody] hand card whose printed line accepts a white Lv.4 (cost 3).
    static XEVO: CardDef = CardDef {
        number: "T-XE",
        name: "Xevomon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        traits: &[crate::TypeTrait::X_ANTIBODY],
        digivolve: &[DigivolveReq {
            colors: &[Color::White],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // A plain Digimon — the returned-to-hand under-card in the inherited test.
    static UNDER: CardDef = CardDef {
        number: "T-UN",
        name: "Undermon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // A p1 [Main] deleter of iid 1 by effect (by_player == Some(1) — not our controller).
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Delmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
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

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // color_waiver: any field Digimon lets the White 0-cost Option be used with no white source.
    #[test]
    fn color_waiver_with_any_digimon() {
        use crate::legal_actions;
        let reg = Registry::new(vec![&CARD, &BASE4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-B4"]));
        g.players[0].hand = vec!["EX5-070".into()];
        assert!(
            legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::UseOption {
                    player: 0,
                    hand_idx: 0
                }),
            "any field Digimon waives the White colour requirement"
        );
    }

    // [Main]: a white Lv.4 digivolves into the hand [X-Antibody] Lv.5 for cost 3 − 1 = 2, and the used
    // Option becomes the BOTTOM digivolution card of the digivolved Digimon.
    #[test]
    fn main_digivolves_then_places_self_under() {
        let reg = Registry::new(vec![&CARD, &BASE4, &XEVO, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 6;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-B4"])); // the source (no X-Antibody under)
        g.players[0].hand = vec!["EX5-070".into(), "T-XE".into()];
        g.players[0].deck = vec!["T-FILL".into()]; // §8-1-3 draw
        let start = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseGrouped {
                    options, locations, ..
                } => {
                    assert_eq!(options[0], "T-XE");
                    let source = locations
                        .iter()
                        .position(|location| {
                            location.as_ref().is_some_and(|location| location.iid == 1)
                        })
                        .unwrap();
                    e.answer_choice(Answer::Indices(vec![0, source]))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                // Resolve pending effects in queue order.
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let src = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("source on field");
        assert_eq!(
            src.stack_top().map(String::as_str),
            Some("T-XE"),
            "digivolved into the hand [X Antibody] card"
        );
        assert_eq!(
            src.stack_bottom().map(String::as_str),
            Some("EX5-070"),
            "the Option is the bottom digivolution card"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "EX5-070"),
            "the Option was placed under, not trashed"
        );
        // cost 3 − 1 = 2 paid (the Option's own use cost is 0).
        assert_eq!(
            start - crate::memory_from(c, 0),
            2,
            "digivolution cost reduced by 1 (3 → 2)"
        );
    }

    #[test]
    fn failed_digivolution_neither_places_option_nor_leaks_discount() {
        static LOCKED: CardDef = CardDef {
            number: "T-LOCKED",
            name: "LockedBase",
            card_type: CardType::Digimon,
            colors: &[Color::White],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            persistent: &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::This,
                turn: TurnScope::Always,
                apply: PersistentApply::DpAndKeyword(|_| {
                    vec![Modifier::Restrict(Restriction::Digivolve)]
                }),
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &LOCKED, &XEVO, &FILLER]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 6;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &[LOCKED.number]));
        g.players[0].hand = vec![CARD.number.into(), XEVO.number.into()];
        g.players[0].deck = vec![FILLER.number.into()];
        let mut e = Engine::new(g, &reg);
        // The engine's own candidate query answers "can this source digivolve at all", so a source
        // under a `Restriction::Digivolve` lock offers nothing and the Option asks no question.
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::Idle,
            "a locked source is not offered, so neither the gate nor the picks are asked"
        );
        let g = e.committed();
        assert_eq!(g.players[0].battle[0].stack(), &[LOCKED.number.to_string()]);
        assert_eq!(g.players[0].hand, vec![XEVO.number.to_string()]);
        assert_eq!(g.players[0].trash, vec![CARD.number.to_string()]);
        assert_eq!(g.players[0].deck, vec![FILLER.number.to_string()]);
        assert_eq!(g.memory, 6);
        assert_eq!(g.next_digivolve_discount, 0);
    }

    // The two halves of the trait-vs-name distinction, on the SOURCE filter (the bare-bracket
    // "[X Antibody] in its digivolution cards" is a §2-3-1-2 NAME reference, Q3679).
    // (a) a Digimon card that carries the [X-Antibody] TRAIT but is NOT named "X Antibody" does
    //     NOT disqualify a host — the source stays eligible and digivolves.
    #[test]
    fn trait_only_under_card_does_not_disqualify_source() {
        // Deliberately carries the [X-Antibody] trait and a DIFFERENT name, so the test bites.
        static TRAIT_UNDER: CardDef = CardDef {
            number: "T-TRU",
            name: "Traitundermon",
            card_type: CardType::Digimon,
            colors: &[Color::White],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            traits: &[crate::TypeTrait::X_ANTIBODY],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &BASE4, &XEVO, &FILLER, &TRAIT_UNDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 6;
        g.next_iid = 50;
        // host iid 1: an [X-Antibody]-TRAIT under-card below the Lv.4 top.
        g.players[0].battle.push(inst(1, &["T-TRU", "T-B4"]));
        g.players[0].hand = vec!["EX5-070".into(), "T-XE".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseGrouped {
                    options, locations, ..
                } => {
                    assert_eq!(options[0], "T-XE");
                    let source = locations
                        .iter()
                        .position(|location| {
                            location.as_ref().is_some_and(|location| location.iid == 1)
                        })
                        .unwrap();
                    e.answer_choice(Answer::Indices(vec![0, source]))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let src = e.committed().players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .cloned()
            .expect("source on field");
        assert_eq!(
            src.stack_top().map(String::as_str),
            Some("T-XE"),
            "a trait-only under-card does not disqualify the source"
        );
        assert_eq!(
            src.stack_bottom().map(String::as_str),
            Some("EX5-070"),
            "the Option was placed as the bottom digivolution card"
        );
    }

    // (b) a card NAMED "X Antibody" — including THIS card via its `also_named` alias (Q3679) — DOES
    //     disqualify the host: no eligible source, so the used Option falls to the §9-1-5 trash.
    #[test]
    fn named_x_antibody_under_card_disqualifies_source() {
        // BT9-109 is the printed card NAMED "X Antibody"; a local stand-in keeps the test self-
        // contained (name match, no [X-Antibody] trait, so only the NAME can bite).
        static NAMED_UNDER: CardDef = CardDef {
            number: "T-NXA",
            name: "X抗体",
            card_type: CardType::Option,
            colors: &[Color::White],
            play_cost: CardNumber::new(0),
            ..CardDef::EMPTY
        };
        for under in ["T-NXA", "EX5-070"] {
            let reg = Registry::new(vec![&CARD, &BASE4, &XEVO, &FILLER, &NAMED_UNDER]);
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 3;
            g.memory = 6;
            g.next_iid = 50;
            g.players[0].battle.push(inst(1, &[under, "T-B4"]));
            g.players[0].hand = vec!["EX5-070".into(), "T-XE".into()];
            g.players[0].deck = vec!["T-FILL".into()];
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::UseOption {
                player: 0,
                hand_idx: 0,
            });
            let mut guard = 0;
            while r == StepResult::AwaitDecision && guard < 25 {
                guard += 1;
                // No eligible source → the box never gates or picks.
                assert!(
                    !matches!(
                        e.decision().expect("d").kind,
                        DecisionKind::YesNo | DecisionKind::ChooseDigimon { .. }
                    ),
                    "{under}: no source pick / gate is offered"
                );
                r = e.answer_choice(Answer::Iids(vec![]));
            }
            assert_eq!(r, StepResult::Idle, "{under}: the run drained");
            let c = e.committed();
            assert_eq!(
                c.players[0]
                    .battle
                    .iter()
                    .find(|i| i.iid == 1)
                    .and_then(|i| i.stack_top())
                    .map(String::as_str),
                Some("T-B4"),
                "{under}: the host is ineligible, so nothing digivolved"
            );
            assert!(
                c.players[0].trash.iter().any(|x| x == "EX5-070"),
                "{under}: no digivolve → the used Option is trashed"
            );
        }
    }

    // [Main]: declining the digivolve (Q3682) trashes the Option (no placement without a digivolve).
    #[test]
    fn main_decline_trashes_option_without_placement() {
        let reg = Registry::new(vec![&CARD, &BASE4, &XEVO]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 6;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-B4"]));
        g.players[0].hand = vec!["EX5-070".into(), "T-XE".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)), // decline the digivolve
                // Resolve pending effects in queue order.
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "EX5-070"),
            "no digivolve → the Option is trashed (Q3682)"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .stack()
                .last()
                .map(String::as_str),
            Some("T-B4"),
            "the source did not digivolve"
        );
    }

    // [Security]: "Add this card to the hand."
    #[test]
    fn security_adds_self_to_hand() {
        let reg = Registry::new(vec![&CARD, &BASE4]);
        let mut g = Game::new();
        g.turn = 1; // p1 attacks p0's security
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, &["T-B4"])); // p1 attacker
        g.players[0].security = vec!["EX5-070".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        assert!(
            e.committed().players[0].hand.iter().any(|x| x == "EX5-070"),
            "[Security] added the card to the owner's hand"
        );
    }

    // Inherited `[All Turns]` `When::WouldLeaveSelf`: an opponent effect deletes the host → return the
    // Digimon under-card to hand and place this Option (the [X Antibody]) on the security stack.
    #[test]
    fn inherited_return_and_place_on_security_when_host_leaves() {
        let reg = Registry::new(vec![&CARD, &UNDER, &TOP, &DELETER]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn — p1 deletes p0's host by effect
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = -5;
        g.next_iid = 50;
        // host iid 1: [EX5-070 (bottom), T-UN (a Digimon under-card), T-TOP (top)].
        g.players[0]
            .battle
            .push(inst(1, &["EX5-070", "T-UN", "T-TOP"]));
        g.players[1].battle.push(inst(9, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 9 });
        let mut guard = 0;
        let mut picks = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            // The mandatory return/security picks each have 1 candidate but still raise a labeled
            // `ChooseCards` (the engine only auto-resolves empty / below-min picks) → answer Indices.
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } => {
                    if picks == 1 {
                        assert_eq!(e.game().players[0].hand, vec![UNDER.number.to_string()]);
                        assert_eq!(
                            e.game().players[0].battle[0].stack(),
                            &[CARD.number.to_string(), TOP.number.to_string()]
                        );
                        assert!(e.game().players[0].security.is_empty());
                    }
                    picks += 1;
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                // Resolve pending effects in queue order.
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(picks, 2);
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the host left the battle area"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-UN"),
            "the Digimon under-card returned to hand"
        );
        // The Option (treated as [X Antibody]) was placed on the security stack, face down.
        let placed = c.players[0].security.iter().find(|s| s.card == "EX5-070");
        assert!(
            placed.is_some_and(|s| !s.faceup),
            "the [X Antibody] was placed on security, face down"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-TOP"),
            "the host's top card was trashed"
        );
    }

    // The inherited box's "place 1 [X Antibody] …" is the same NAME reference. Discriminator: an
    // [X-Antibody]-TRAIT card sits BELOW this Option, so candidate index 0 is the trait card under
    // the trait reading and this Option under the name reading — one answer, two outcomes.
    #[test]
    fn inherited_security_placement_is_name_keyed_not_trait_keyed() {
        // An OPTION (so it is never a "return 1 Digimon card" candidate) carrying the [X-Antibody]
        // TRAIT under a different name — only the trait could ever make it a security candidate.
        static TRAIT_OPT: CardDef = CardDef {
            number: "T-XTO",
            name: "Xtraitopt",
            card_type: CardType::Option,
            colors: &[Color::White],
            play_cost: CardNumber::new(0),
            traits: &[crate::TypeTrait::X_ANTIBODY],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &TRAIT_OPT, &TOP, &DELETER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = -5;
        g.next_iid = 50;
        // host iid 1: [T-XTO (bottom, trait-only), EX5-070, T-TOP (top)].
        g.players[0]
            .battle
            .push(inst(1, &["T-XTO", "EX5-070", "T-TOP"]));
        g.players[1].battle.push(inst(9, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 9 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle, "the run drained");
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .security
                .iter()
                .map(|s| s.card.as_str())
                .collect::<Vec<_>>(),
            vec!["EX5-070"],
            "only the card NAMED [X Antibody] is a candidate — the trait-only Option is not"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-XTO"),
            "the trait-only under-card was trashed with the host instead"
        );
    }

    // Q3680: with ONLY this card in the digivolution cards, the inherited box still places it on
    // security (no Digimon card to return).
    #[test]
    fn inherited_places_self_even_with_no_digimon_under() {
        let reg = Registry::new(vec![&CARD, &TOP, &DELETER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = -5;
        g.next_iid = 50;
        // host iid 1: [EX5-070 (bottom), T-TOP (top)] — no Digimon under-card besides the Option.
        g.players[0].battle.push(inst(1, &["EX5-070", "T-TOP"]));
        g.players[1].battle.push(inst(9, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 9 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            // Only the security pick raises (1 candidate, but not auto-resolved) → answer Indices.
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                // Resolve pending effects in queue order.
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the host left"
        );
        assert!(
            c.players[0]
                .security
                .iter()
                .any(|s| s.card == "EX5-070" && !s.faceup),
            "the Option was placed on security even with no Digimon under-card (Q3680)"
        );
    }
}
