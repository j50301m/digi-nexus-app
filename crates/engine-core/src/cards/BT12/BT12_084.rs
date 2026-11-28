//! BT12-084 JetMervamon（ジェットメルヴァモン） — Digimon / Purple·Black / Lv.6 / DP 13000 / play 13
//! digivolve: Purple Lv.5: cost 5 / Purple Lv.6: cost 2
//! Form: Mega · Attribute: Virus · Traits: [Enhancement]/[Xros Heart]
//! [Effect] ＜Armor Purge＞
//!          [On Play][When Digivolving] You may place 1 Digimon card with the [Xros Heart] trait from
//!          your hand or under one of your Tamers as the bottom digivolution card of this Digimon.
//!          Then, if this Digimon has [Sparrowmon] in its digivolution cards, until the end of your
//!          opponent's turn, all of your Digimon gain ＜Blocker＞ and can't be returned to hands or decks.
//!          [All Turns][Once Per Turn] When one of your other Digimon is deleted, unsuspend this Digimon.
//! [Special Play Condition] DigiXros -3: [Mervamon] × [Sparrowmon]
//! [Inherited] (none)
//! [Security] (none)
//!
//! References: Q2219.

use crate::card_query::catalog::bt12_084 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt12_084::PLACE_PICK;

/// A [Xros Heart]-trait Digimon card (the place candidate).
fn xros_heart_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && crate::card_query::catalog::bt12_084::TRAIT_EXACT_1.matches(&d)
}

/// Whether instance `iid` has a [Sparrowmon]-named card in its digivolution cards (name-contains).
fn has_sparrowmon_undercard(ctx: &Ctx, iid: Iid) -> bool {
    let Some(inst) = ctx.game.instance(&iid) else {
        return false;
    };
    inst.under_cards(ctx.registry)
        .any(|(_, d)| query::NAME_EXACT_SPARROWMON.matches(&d))
}

fn on_play_or_digivolving(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let mut ops: Vec<Op> = Vec::new();
    // OPTIONAL "you may place 1 [Xros Heart] Digimon from hand OR under a Tamer" — enumerate both
    // sources as (source, card) candidates; a labeled yes/no gate, then one mandatory pick.

    let mut cands: Vec<(SelectionSource, CardId)> = Vec::new();
    for (i, c) in ctx.game.own_hand().iter().enumerate() {
        if ctx.registry.get(c).is_some_and(xros_heart_digimon) {
            cands.push((SelectionSource::Hand(i), c.clone()));
        }
    }
    for inst in ctx.game.battle(p) {
        let tamer_top =
            top_card_def(ctx.game, ctx.registry, inst.iid()).is_some_and(|d| d.is_tamer());
        if !tamer_top {
            continue;
        }
        for (stack_idx, source_id, d) in inst.under_cards_with_ids(ctx.registry) {
            if xros_heart_digimon(d) {
                cands.push((
                    SelectionSource::Under {
                        host: inst.iid(),
                        position: stack_idx,
                    },
                    source_id.to_string(),
                ));
            }
        }
    }
    if !cands.is_empty() {
        let sources: Vec<_> = cands.iter().map(|(source, _)| source.clone()).collect();
        if let Some(source) = ctx
            .choose_card_sources_prompt(&sources, (0, 1), &PLACE_PICK)?
            .first()
            .cloned()
        {
            match source {
                SelectedSource::Hand(hand_index) => {
                    ops.push(Op::PlaceHandCardUnderAsDigivolution {
                        host: me.clone(),
                        hand_index,
                        bottom: true,
                    })
                }
                SelectedSource::Under(card) => ops.push(Op::PlaceUnderTamerStackCardUnderDigimon {
                    card,
                    dest_host: me.clone(),
                    bottom: true,
                }),
                SelectedSource::Trash(_) | SelectedSource::Link { .. } => {}
            }
        }
    }
    if ops.is_empty() {
        then_grant_for_sparrowmon(ctx, me)
    } else {
        Ok(Outcome::then_sequence(ops, move |ctx, _| {
            then_grant_for_sparrowmon(ctx, me)
        }))
    }
}

fn then_grant_for_sparrowmon(ctx: &Ctx, me: Iid) -> RunResult {
    if !has_sparrowmon_undercard(ctx, me) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::AddTimedAura {
        suspended: None,
        recipient: None,
        controller: ctx.controller,
        dp: 0,
        keyword: Some(Kw::Blocker),
        requires_keyword: None,
        attack_unsuspended_scope: None,
        restriction: None,
        immunity: Some(Immunity::ReturnByEffects),
        max_digivolution_cards: None,
        min_level: None,
        max_level: None,
        required_trait: None,
        effect: None,
        side: AuraSide::Own,
        duration: until_their_turn_end(ctx),
    }]))
}

/// `[All Turns][Once Per Turn]` `When::OnAnyDeletion`: when one of YOUR OTHER Digimon is deleted
/// (any cause) → unsuspend this JetMervamon.
fn unsuspend_on_other_deleted(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !ctx.event.deletions().iter().any(|m| {
        m.owner == ctx.controller
            && ctx.self_iid.clone() != Some(m.iid.clone())
            && m.facts.as_ref().is_some_and(|f| f.is_digimon)
    }) {
        return Ok(Outcome::Nothing);
    }

    Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: me }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT12-084",
    name: "ジェットメルヴァモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Black],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(13000),
    play_cost: CardNumber::new(13),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(6),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::ENHANCEMENT, crate::TypeTrait::XROS_HEART],
    properties: &[Property::ArmorPurge],
    // DigiXros -3: [Mervamon] × [Sparrowmon] (two name-keyed max-1 slots).
    digixros: &[XrosReq {
        materials: &[
            XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["メルヴァモン"]),
                ..XrosMaterialSpec::EMPTY
            },
            XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["スパロウモン"]),
                ..XrosMaterialSpec::EMPTY
            },
        ],
        cost_reduction: 3,
        distinct_numbers: false,
        distinct_names: false,
    }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns][Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns][Once Per Turn] When one of your other Digimon is deleted, unsuspend this Digimon.",
                "【お互いのターン】[ターンに1回]他の自分のデジモンが消滅したとき、このデジモンをアクティブにする。",
                "【雙方回合】［每回合1次］我方其他數碼寶貝消滅時，此數碼寶貝置為活動狀態。",
                "【双方的回合】[每回合1次]当我方的其它数码宝贝被消灭时，将此数码宝贝转换为活跃状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play][When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play][When Digivolving] You may place 1 Digimon card with the [Xros Heart] trait from your hand or under one of your Tamers as the bottom digivolution card of this Digimon. Then, if this Digimon has [Sparrowmon] in its digivolution cards, until the end of your opponent's turn, all of your Digimon gain ＜Blocker＞ and can't be returned to hands or decks.",
                "【登場時】【進化時】自分の手札かテイマーの下から、特徴に「クロスハート」を持つデジモンカード1枚をこのデジモンの進化元の下に置ける。その後、このデジモンの進化元に「スパロウモン」があるとき、次の相手のターン終了まで、自分のデジモン全ては≪ブロッカー≫を得て、手札、デッキに戻らない。",
                "【登場時】【進化時】從我方手牌中或馴獸師下面，可將1張擁有「Xros Heart」特徵的數碼寶貝卡放置在此數碼寶貝的進化元下面。之後，此數碼寶貝的進化元中有「麻雀獸」時，在下一個對方回合結束前，我方數碼寶貝全體獲得《格擋》，且不會放回手牌、卡組。",
                "【登场时】【进化时】可以从我方手牌中或驯兽师的下方，将1张拥有“Xros Heart”特征的数码宝贝卡牌置于此数码宝贝的进化源最下方。此后，当此数码宝贝的进化源中存在“麻雀兽”时，直到下个对方的回合结束为止，我方的所有数码宝贝获得《阻挡者》效果，不会放回到手牌、卡组。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::OnAnyDeletion,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| unsuspend_on_other_deleted(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static MERVAMON: CardDef = CardDef {
        number: "T-MERV",
        name: "メルヴァモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(11),
        traits: &[crate::TypeTrait::XROS_HEART],
        ..CardDef::EMPTY
    };
    static SPARROWMON: CardDef = CardDef {
        number: "T-SPAR",
        name: "スパロウモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::XROS_HEART],
        ..CardDef::EMPTY
    };
    static XH_DIGIMON: CardDef = CardDef {
        number: "T-XH",
        name: "XrosHeartmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::XROS_HEART],
        ..CardDef::EMPTY
    };
    static SRC6: CardDef = CardDef {
        number: "T-S6",
        name: "SelectionSource6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static OTHER: CardDef = CardDef {
        number: "T-OTH",
        name: "Othermon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn digixros_two_named_slots() {
        assert_eq!(CARD.digixros[0].materials.len(), 2);
        assert!(matches!(
            CARD.digixros[0].materials[0].name,
            NameRequirement::Exact(["メルヴァモン"])
        ));
        assert!(matches!(
            CARD.digixros[0].materials[1].name,
            NameRequirement::Exact(["スパロウモン"])
        ));
        assert_eq!(CARD.digixros[0].cost_reduction, 3);
        assert!(CARD.properties.contains(&Property::ArmorPurge));
    }

    // [When Digivolving]: place a [Sparrowmon] from hand as the bottom under-card → all your Digimon
    // gain ＜Blocker＞ and can't be returned.
    #[test]
    fn when_digivolving_places_sparrowmon_then_grants_blocker() {
        let reg = Registry::new(vec![&CARD, &SPARROWMON, &SRC6, &OTHER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-S6"])); // Lv.6 purple source
        g.players[0].battle.push(inst(2, &["T-OTH"])); // another friendly Digimon (grant recipient)
        g.players[0].hand = vec!["BT12-084".into(), "T-SPAR".into()];
        g.players[0].deck = vec!["T-OTH".into()]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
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
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // Sparrowmon placed as the bottom under-card of JetMervamon (iid 1).
        let jm = c.players[0].battle.iter().find(|i| i.iid == 1).unwrap();
        assert_eq!(
            jm.stack_bottom().map(String::as_str),
            Some("T-SPAR"),
            "Sparrowmon at the bottom"
        );
        // All friendly Digimon gained ＜Blocker＞.
        assert!(
            crate::has_keyword(c, &reg, 1, Property::Blocker),
            "JetMervamon gained ＜Blocker＞"
        );
        assert!(
            crate::has_keyword(c, &reg, 2, Property::Blocker),
            "the other Digimon gained ＜Blocker＞"
        );
    }

    // [When Digivolving] without a Sparrowmon under-card → no board grant.
    #[test]
    fn when_digivolving_no_sparrowmon_no_grant() {
        let reg = Registry::new(vec![&CARD, &XH_DIGIMON, &SRC6, &OTHER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-S6"]));
        g.players[0].battle.push(inst(2, &["T-OTH"]));
        g.players[0].hand = vec!["BT12-084".into(), "T-XH".into()]; // a non-Sparrowmon [Xros Heart]
        g.players[0].deck = vec!["T-OTH".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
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
        assert_eq!(r, StepResult::Idle);
        assert!(
            !crate::has_keyword(e.committed(), &reg, 2, Property::Blocker),
            "no grant without Sparrowmon"
        );
    }

    // [All Turns][OPT]: when one of your OTHER Digimon is deleted → unsuspend JetMervamon.
    #[test]
    fn unsuspends_when_other_friendly_deleted() {
        static SELF_DEL: CardDef = CardDef {
            number: "T-SDEL",
            name: "Selfdelmon",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            play_cost: CardNumber::new(0),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    // delete iid 2 (a friendly other Digimon).
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                            iid: ctx.game.test_reference(2),
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &OTHER, &SELF_DEL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 50;
        let mut jm = inst(1, &["BT12-084"]);
        jm.suspended = true; // JetMervamon is suspended
        g.players[0].battle.push(jm);
        g.players[0].battle.push(inst(2, &["T-OTH"])); // the other friendly Digimon to be deleted
        g.players[0].battle.push(inst(3, &["T-SDEL"])); // the deleter
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let jm = c.players[0].battle.iter().find(|i| i.iid == 1).unwrap();
        assert!(
            !jm.suspended,
            "JetMervamon unsuspended when the other Digimon was deleted"
        );
    }

    // DigiXros -3: [Mervamon] × [Sparrowmon] → §7-2-2-1 reduces PER card placed, so 2 materials give
    // 13 − 3×2 = 7; the placed Sparrowmon under-card then grants the board ＜Blocker＞ via the [On Play] half.
    #[test]
    fn digixros_mervamon_times_sparrowmon() {
        let reg = Registry::new(vec![&CARD, &MERVAMON, &SPARROWMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT12-084".into()];
        g.players[0].battle.push(inst(1, &["T-MERV"])); // [Mervamon] material
        g.players[0].battle.push(inst(2, &["T-SPAR"])); // [Sparrowmon] material
        let before = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::DigiXros {
            player: 0,
            hand_idx: 0,
            materials: vec![
                crate::XrosMaterialData::Battle(1),
                crate::XrosMaterialData::Battle(2),
            ],
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            // [On Play] place-1: no extra [Xros Heart] in hand / under a Tamer → decline the gate.
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // §7-2-2-1: the DigiXros reduction is PER card placed — placing both [Mervamon] and
        // [Sparrowmon] (2 materials) reduces the cost by 3 × 2 = 6, so 13 − 6 = 7 memory is paid.
        assert_eq!(
            before - c.memory,
            13 - 3 * 2,
            "DigiXros -3 per card × 2 materials: 13 − 6 = 7 paid"
        );
        let jm = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("BT12-084"))
            .expect("JetMervamon on the field");
        // Sparrowmon is already an under-card (a DigiXros material) → the [On Play] board grant fired.
        assert!(
            jm.stack().contains(&"T-SPAR".to_string()),
            "Sparrowmon placed under JetMervamon"
        );
        assert!(
            crate::has_keyword(c, &reg, jm.iid, Property::Blocker),
            "board ＜Blocker＞ from the Sparrowmon under-card"
        );
    }
    // The wrapper removes a selected hand slot before the original outcome executes. This is an
    // injected stale-source control, not a claim that a real card has this wrapper's effect.
    #[test]
    fn failed_hand_placement_does_not_forecast_sparrowmon_on_the_stack() {
        static WRAPPER: CardDef = CardDef {
            number: "T-JET64",
            name: "Placement result control",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(6),
            dp: CardNumber::new(13000),
            play_cost: CardNumber::new(3),
            effects: &[Effect::new(
                When::OnPlay,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        let outcome = on_play_or_digivolving(ctx)?;
                        Ok(crate::OutcomeData::then_sequence(
                            vec![crate::OpData::TrashFromHand {
                                player: ctx.controller,
                                indices: vec![0],
                            }],
                            move |_, _| Ok(outcome),
                        ))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&WRAPPER, &SPARROWMON, &OTHER]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.memory = 5;
        g.turn_count = 4;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-OTH"]));
        g.players[0].hand = vec![WRAPPER.number.into(), "T-SPAR".into()];
        let mut e = Engine::new(g, &reg);
        let mut step = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        for _ in 0..12 {
            if step != StepResult::AwaitDecision {
                break;
            }
            step = match e.decision().unwrap().kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                other => panic!("unexpected question: {other:?}"),
            };
        }
        assert_eq!(step, StepResult::Idle);
        assert_eq!(e.committed().players[0].trash, ["T-SPAR"]);
        assert!(!crate::has_keyword(
            e.committed(),
            &reg,
            1,
            Property::Blocker
        ));
    }
}
