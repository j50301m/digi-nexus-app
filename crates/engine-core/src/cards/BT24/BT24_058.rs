//! BT24-058 Blimpmon（ブリンプモン） — Digimon / Black / Lv.4 / DP 5000 / play 5 / Champion / Data /
//!   [Machine]/[Iliad]/[TS].
//! Digivolve: Black Lv.3: Cost 2.
//! [Special Digivolution Condition] [Digivolve] Lv.3 w/[TS] trait: Cost 2
//! [Effect]
//!   [On Play] [When Digivolving] Reveal the top 3 cards of your deck. Among them, add 1 [Machine],
//!     [Cyborg] or [TS] trait Digimon card or Tamer card to the hand or place it as any of your
//!     [Machine], [Cyborg] or [TS] trait Digimon's bottom digivolution card. Return the rest to the
//!     top or bottom of the deck.
//! [Inherited]
//!   ＜Reboot＞ (This Digimon also unsuspends in your opponent's unsuspend phase.)
//! [Security] (none)
//! (no official Q&A)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt24_058::DEST_MODE;
use crate::decision::prompt::catalog::bt24_058::HOST_PICK;
use crate::decision::prompt::catalog::bt24_058::MODE_ADD_TO_HAND;
use crate::decision::prompt::catalog::bt24_058::MODE_PLACE_UNDER_DIGI;
use crate::decision::prompt::catalog::bt24_058::TAKE_PICK;

/// A [Machine], [Cyborg] or [TS] trait card (the OR the AND-only filters can't express).
fn machine_cyborg_or_ts(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::bt24_058::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::bt24_058::TRAIT_EXACT_2.matches(&d)
        || crate::card_query::catalog::bt24_058::TRAIT_EXACT_3.matches(&d)
}

/// The revealed-card predicate: a Machine/Cyborg/TS-trait DIGIMON or TAMER card.
fn takeable(d: &impl CardTraits) -> bool {
    (d.is_digimon_card() || d.is_tamer_card()) && machine_cyborg_or_ts(d)
}

fn on_play_or_digivolving(ctx: &Ctx) -> RunResult {
    Ok(Outcome::then_sequence(
        vec![Op::BeginReveal {
            player: ctx.controller,
            n: 3,
        }],
        |ctx, applied| {
            let Some(batch) = applied.reveal_batch(0) else {
                return Ok(Outcome::Nothing);
            };
            let reveal = ctx.revealed(&batch);
            // "add 1 … to the hand OR place it …" — mandatory when a candidate exists.
            let chosen_off: Option<DeckOffset> =
                pick_cards_from_revealed_where(ctx, &reveal, takeable, 1, 1, &TAKE_PICK)?
                    .first()
                    .copied();
            // The place-under destination exists only when a qualifying host is on the field.
            let hosts: Vec<Iid> = ctx
                .all_digimons(Filter::your_digimon())
                .into_iter()
                .filter(|i| {
                    top_card_def(ctx.game, ctx.registry, i)
                        .is_some_and(|d| machine_cyborg_or_ts(&d))
                })
                .collect();
            let place_host: Option<Iid> = match chosen_off {
                Some(_) if !hosts.is_empty() => {
                    // "to the hand OR place it" — a labeled two-way destination choice.
                    if ctx.with_revealed(
                        &reveal,
                        ctx.pick_mode_prompt(
                            &[&MODE_ADD_TO_HAND, &MODE_PLACE_UNDER_DIGI],
                            &DEST_MODE,
                        ),
                    )? == 1
                    {
                        ctx.with_revealed(
                            &reveal,
                            ctx.pick_from_iids_prompt(hosts, 1, 1, &HOST_PICK),
                        )?
                        .first()
                        .cloned()
                    } else {
                        None
                    }
                }
                _ => None, // no take, or no qualifying host → hand is the only destination
            };
            let Some(offset) = chosen_off else {
                return return_owned_revealed_top_or_bottom(ctx, batch);
            };
            let take = match place_host {
                Some(host) => Op::PlaceRevealedUnder {
                    batch: batch.clone(),
                    offsets: vec![offset],
                    host,
                    below_top: false,
                },
                None => Op::AddRevealedToHand {
                    batch: batch.clone(),
                    offsets: vec![offset],
                },
            };
            Ok(Outcome::then_sequence(vec![take], move |ctx, _| {
                return_owned_revealed_top_or_bottom(ctx, batch)
            }))
        },
    ))
}
pub static CARD: CardDef = CardDef {
    number: "BT24-058",
    name: "ブリンプモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.3 w/[TS] trait: Cost 2.
        DigivolveReq {
            level: Some(3),
            cost: 2,
            traits: &["TS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::MACHINE,
        crate::TypeTrait::ILIAD,
        crate::TypeTrait::TS,
    ],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0, 1],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play] [When Digivolving]",
            "【登場時】【進化時】",
            "【登場時】【進化時】",
            "【登场时】【进化时】",
        )),
        text: PromptText::new(
            "[On Play] [When Digivolving] Reveal the top 3 cards of your deck. Among them, add 1 [Machine], [Cyborg] or [TS] trait Digimon card or Tamer card to the hand or place it as any of your [Machine], [Cyborg] or [TS] trait Digimon's bottom digivolution card. Return the rest to the top or bottom of the deck.",
            "【登場時】【進化時】自分のデッキの上から3枚オープンする。その中の特徴に「マシーン型」/「サイボーグ型」/「TS」を持つデジモンカード/テイマーカード1枚を手札に加えるか、特徴に「マシーン型」/「サイボーグ型」/「TS」を持つ自分のデジモンの進化元の下に置く。残りはデッキの上か下だけに戻す。",
            "【登場時】【進化時】從我方卡組最上面翻開3張卡片。將其中1張擁有「機械型」/「生化型」/「TS」特徵的數碼寶貝卡/馴獸師卡加入手牌、或放置在我方擁有「機械型」/「生化型」/「TS」特徵的數碼寶貝的進化元下面。其餘卡片只放回卡組上面或下面。",
            "【登场时】【进化时】翻开我方卡组最上方的3张卡牌。将其中1张拥有“机械型”/“改造型”/“TS”特征的数码宝贝卡牌/驯兽师卡牌加入手牌，或置于我方拥有“机械型”/“改造型”/“TS”特征的数码宝贝进化源最下方。剩余的卡牌仅放回到卡组最上方或最下方。",
        ),
    }],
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
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Reboot)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static TSTAMER: CardDef = CardDef {
        number: "T-TST",
        name: "Tstamermon",
        card_type: CardType::Tamer,
        colors: &[Color::Black],
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::TS],
        ..CardDef::EMPTY
    };
    static MACH: CardDef = CardDef {
        number: "T-MCH",
        name: "マッハモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::MACHINE],
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // Black Lv.3 digivolve target for the printed line (cost 2).
    static HOST3: CardDef = CardDef {
        number: "T-HOST3",
        name: "Host3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: take the [TS] Tamer and PLACE it under the [Machine] Digimon (bottom); the rest
    // are routed separately to the top and bottom.
    #[test]
    fn on_play_places_directly_under_then_routes_distinct_rest() {
        let reg = Registry::new(vec![&CARD, &TSTAMER, &MACH, &FILL, &HOST3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 40;
        g.players[0].hand = vec!["BT24-058".into()];
        g.players[0].battle.push(inst(1, &["T-MCH"]));
        // Revealed top 3: TSTAMER, FILL, HOST3.
        g.players[0].deck = vec!["T-HOST3".into(), "T-FILL".into(), "T-TST".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        let mut mode_picks = 0;
        let mut rest_picks = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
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
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseMode { .. } => {
                    mode_picks += 1;
                    // Destination: place directly under the chosen host.
                    e.answer_choice(Answer::Number(1))
                }
                DecisionKind::ChooseRevealedRoles { .. } => {
                    let host = e.game().players[0]
                        .battle
                        .iter()
                        .find(|i| i.iid == 1)
                        .unwrap();
                    assert_eq!(host.stack_bottom().map(String::as_str), Some("T-TST"));
                    assert!(e.game().players[0].hand.is_empty());
                    assert_eq!(e.decision().unwrap().prompt.revealed.len(), 2);
                    assert!(!e.events().iter().any(|event| matches!(event,
                        ClientEvent::Moved { to: Zone::Hand, cards, .. }
                        if cards.iter().any(|card| card.as_deref() == Some("T-TST")))));
                    rest_picks += 1;
                    e = Engine::restore(e.snapshot(), &reg);
                    e.answer_choice(Answer::RoleIndices(vec![vec![0], vec![1]]))
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(mode_picks, 1, "destination only");
        assert_eq!(rest_picks, 1, "all remaining destinations together");
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(
            host.stack_bottom().map(String::as_str),
            Some("T-TST"),
            "the [TS] Tamer became the host's BOTTOM digivolution card"
        );
        assert!(
            !c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-TST".to_string()),
            "not left in the hand"
        );
        assert_eq!(c.players[0].deck, vec!["T-HOST3", "T-FILL"]);
    }

    // [On Play]: choose the hand even though Blimpmon itself qualifies as a host.
    #[test]
    fn on_play_chooses_hand_with_self_available_as_host() {
        let reg = Registry::new(vec![&CARD, &TSTAMER, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 40;
        g.players[0].hand = vec!["BT24-058".into()];
        g.players[0].deck = vec!["T-FILL".into(), "T-TST".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        let mut mode_picks = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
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
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseMode { .. } => {
                    mode_picks += 1;
                    e.answer_choice(Answer::Number(0)) // choose hand
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::ChooseRevealedRoles { options, .. } => {
                    e.answer_choice(Answer::RoleIndices(vec![
                        vec![],
                        (0..options.len()).collect(),
                    ]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)),
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        // Blimpmon just played IS a Machine/TS Digimon — it counts as a host. So with it on the
        // field there IS a destination pick; choose the hand.
        assert_eq!(mode_picks, 1, "hand/under destination");
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-TST".to_string()),
            "the [TS] Tamer went to the hand"
        );
        assert_eq!(
            c.players[0].deck.first().map(|card| card.as_str()),
            Some("T-FILL"),
            "the rest went to the deck bottom"
        );
    }

    // Inherited ＜Reboot＞ while buried.
    #[test]
    fn inherited_reboot_granted() {
        let reg = Registry::new(vec![&CARD, &FILL]);
        let mut g = Game::new();
        g.turn = 1; // any turn — [All Turns]
        g.phase = Phase::Main;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT24-058", "T-FILL"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Reboot),
            "inherited ＜Reboot＞"
        );
    }

    // Box coverage: [When Digivolving] (effect[1], same body as [On Play]) — digivolving
    // into Blimpmon reveals the top 3 and places the taken [TS] Tamer under the [Machine] host.
    #[test]
    fn when_digivolving_places_under_machine_digimon() {
        let reg = Registry::new(vec![&CARD, &HOST3, &TSTAMER, &MACH, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-HOST3"]));
        g.players[0].hand = vec!["BT24-058".into()];
        g.players[0].battle.push(inst(2, &["T-MCH"]));
        // A leading filler is auto-drawn by the §8-1-3 digivolve draw; the reveal-3 then sees
        // (tail = top): TSTAMER(o0), FILL(o1), FILL(o2).
        g.players[0].deck = vec![
            "T-FILL".into(),
            "T-FILL".into(),
            "T-TST".into(),
            "T-FILL".into(),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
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
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(1)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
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
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("host");
        assert_eq!(
            host.stack_bottom().map(String::as_str),
            Some("T-TST"),
            "the [TS] Tamer became the host's BOTTOM digivolution card"
        );
    }

    #[test]
    fn inherited_keyword_changes_engine_outcome() {
        crate::persistent_test_support::assert_inherited_keyword(&CARD, Property::Reboot);
    }
}
