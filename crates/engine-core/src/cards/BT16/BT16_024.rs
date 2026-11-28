//! BT16-024 MagnaAngemon（ホーリーエンジェモン） — Digimon / Blue+Yellow / Lv.5 / DP 6000 / play 6 / Ultimate / Vaccine /
//!   [Archangel].
//! Digivolve: Blue+Yellow Lv.4: Cost 4.
//! Effect: [Special Digivolution Condition] [Digivolve] [Angemon]: Cost 3
//!         [On Play] [When Digivolving] If it's your turn, search your security stack. This Digimon
//!           may digivolve into a Digimon card with the [Angel] or [Three Great Angels] trait among
//!           them with the digivolution cost reduced by 2. Then, shuffle your security stack. If this
//!           effect digivolved, you may place 1 Digimon card with the [Angel], [Archangel] or [Three
//!           Great Angels] trait from the hand at the bottom of your security stack.
//! Inherited: [Opponent's Turn] All of your Digimon with the [Angel], [Archangel] or [Three Great
//!           Angels] trait gain ＜Blocker＞.
//! Security: (none)
//! Q&A: Q2619 — you may search your security and choose NOT to digivolve (then just shuffle the
//!   searched cards back). Q2620 — the §8-1-3 digivolution bonus draw happens when the chosen card is
//!   placed on top of this Digimon. Q2621 — the digivolved card's [When Digivolving] resolves AFTER
//!   the rest of this effect (the shuffle + the security-bottom placement).
//!
//! - digivolve: printed Blue+Yellow Lv.4 cost 4 (a 2-colour line = TWO single-colour OR lines: blue
//!   Lv.4 OR yellow Lv.4) PLUS the bare-`[Angemon]` cost-3 line.
//!
//! - On Play / When Digivolving, on your turn: hold a private Security inspection, then optionally
//!   digivolve with PrintedCost reduced by 2 for this operation only. Requirements, Would costs and
//!   actual payment all use the common preparation. Finish the inspection and shuffle on Yes/No
//!   or failed digivolution; only actual success offers the fresh hand-placement rider.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt16_024::DIGIVOLVE_GATE;
use crate::decision::prompt::catalog::bt16_024::DIGIVOLVE_PICK;
use crate::decision::prompt::catalog::bt16_024::PLACE_PICK;
use crate::decision::prompt::catalog::bt16_024::SOURCE_PICK;

/// An [Angel] or [Three Great Angels] Digimon card (the security digivolve target).
fn angel_or_3ga_digimon() -> CardFilter {
    CardFilter::any().card_type(CardType::Digimon).any_traits(
        const {
            &[
                &crate::card_query::catalog::bt16_024::TRAIT_EXACT_1,
                &crate::card_query::catalog::bt16_024::TRAIT_EXACT_3,
            ]
        },
    )
}

/// An [Angel]/[Archangel]/[Three Great Angels] Digimon card (the hand-place-to-security rider target).
fn angel_archangel_3ga_digimon(d: &impl CardTraits) -> bool {
    d.is_digimon_card() && matches_angel_archangel_3ga_digimon(d)
}

fn field_angel_archangel_3ga_digimon(d: &FieldCard<'_>) -> bool {
    d.is_digimon() && matches_angel_archangel_3ga_digimon(d)
}

fn matches_angel_archangel_3ga_digimon(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::bt16_024::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::bt16_024::TRAIT_EXACT_2.matches(&d)
        || crate::card_query::catalog::bt16_024::TRAIT_EXACT_3.matches(&d)
}

fn on_play_or_digivolve(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    if ctx.game.turn() != p {
        return Ok(Outcome::Nothing);
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::then_sequence(
        vec![Op::InspectSecurity { player: p }],
        move |ctx, applied| {
            let Some(batch) = applied.reveal_batch(0) else {
                return Ok(Outcome::Nothing);
            };
            let Some((target, index)) = ctx.pick_inspected_security_where_gated(
                batch.clone(),
                angel_or_3ga_digimon(),
                &[me],
                |src, card| card.security_digivolution_available(&src),
                &DIGIVOLVE_GATE,
                &SOURCE_PICK,
                &DIGIVOLVE_PICK,
            )?
            else {
                return Ok(Outcome::Sequence(vec![Op::FinishSecurityInspection {
                    batch,
                }]));
            };
            Ok(Outcome::then_sequence(
                vec![Op::DigivolveInspectedSecurity {
                    batch: batch.clone(),
                    index,
                    target,
                    payment: Payment::PrintedCost { discount: 2 },
                }],
                move |_, applied| {
                    let digivolved = applied.took_effect(0);
                    Ok(Outcome::then_sequence(
                        vec![Op::FinishSecurityInspection { batch }],
                        move |ctx, _| {
                            if digivolved {
                                place_angel_from_hand(ctx)
                            } else {
                                Ok(Outcome::Nothing)
                            }
                        },
                    ))
                },
            ))
        },
    ))
}

fn place_angel_from_hand(ctx: &Ctx) -> RunResult {
    let hand_cands: Vec<(usize, CardId)> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry
                .get(c)
                .is_some_and(|d| angel_archangel_3ga_digimon(&d))
        })
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if hand_cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let opts = hand_cands.iter().map(|(_, c)| c.clone()).collect();
    let picked = ctx.pick_from_cards_prompt(opts, 0, 1, &PLACE_PICK)?;
    let Some((index, _)) = picked.first().and_then(|&j| hand_cands.get(j)) else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![
        Op::PlaceHandCardOnSecurityTopFacedown {
            player: ctx.controller,
            index: *index,
            bottom: true,
            face_up: false,
        },
    ]))
}
pub static CARD: CardDef = CardDef {
    number: "BT16-024",
    name: "ホーリーエンジェモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue, Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(6),
    traits: &[crate::TypeTrait::ARCHANGEL],
    digivolve: &[
        // 2-colour line = TWO single-colour OR lines (blue Lv.4 OR yellow Lv.4), each cost 4.
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [Angemon]: Cost 3 — bare name, colour-agnostic.
        DigivolveReq {
            cost: 3,
            name_exact: Some("エンジェモン"),
            ..DigivolveReq::EMPTY
        },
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
            "[On Play] [When Digivolving] If it's your turn, search your security stack. This Digimon may digivolve into a Digimon card with the [Angel] or [Three Great Angels] trait among them with the digivolution cost reduced by 2. Then, shuffle your security stack. If this effect digivolved, you may place 1 Digimon card with the [Angel], [Archangel] or [Three Great Angels] trait from the hand at the bottom of your security stack.",
            "【登場時】【進化時】自分のターンなら、自分のセキュリティを全て確認する。このデジモンをその中の特徴に「天使型」/「三大天使」を持つデジモンカードに支払う進化コスト-2で進化できる。その後、自分のセキュリティをシャッフルする。この効果で進化したなら、手札の特徴に「天使型」/「大天使型」/「三大天使」を持つデジモンカード1枚を自分のセキュリティの下に置ける。",
            "【登場時】【進化時】若是我方回合，確認我方安全區全數卡片。此數碼寶貝可以耗費進化消耗值-2進化成其中擁有「天使型」/「三大天使」特徵的數碼寶貝卡。之後，將我方安全區卡片洗牌。若以此效果進化，可以將手牌中1張擁有「天使型」/「大天使型」/「三大天使」特徵的數碼寶貝卡放置在我方安全區下面。",
            "【登场时】【进化时】若在我方的回合中，则确认我方所有的安防卡牌内容。可以将此数码宝贝以需支付的进化费用-2进化成其中拥有“天使型”/“三大天使”特征的数码宝贝卡牌。此后，将我方的安防卡牌进行洗牌。若通过此效果进化，则可以将手牌中1张拥有“天使型”/“大天使型”/“三大天使”特征的数码宝贝卡牌置于我方的安防区最下方。",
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
                run: |ctx| on_play_or_digivolve(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolve(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::YourMatching(field_angel_archangel_3ga_digimon),
        turn: TurnScope::OpponentTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Blocker)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // An [Angel] Champion that digivolves from a blue/yellow Lv.4 (so MagnaAngemon's top accepts it),
    // printed digivolve cost 5 — so the −2 should make it pay 3.
    static ANGEL6: CardDef = CardDef {
        number: "T-ANG6",
        name: "セラフィモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        attribute: Attribute::Vaccine,
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        traits: &[
            crate::TypeTrait::THREE_GREAT_ANGELS,
            crate::TypeTrait::ANGEL,
        ],
        digivolve: &[DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static ANGEL_HAND: CardDef = CardDef {
        number: "T-AH",
        name: "エンジェウーモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::ARCHANGEL],
        ..CardDef::EMPTY
    };
    // A blue Lv.4 source so MagnaAngemon's printed blue-Lv.4 line accepts it.
    static BLUE4: CardDef = CardDef {
        number: "T-B4",
        name: "Blue4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving]: digivolve a blue Lv.4 INTO MagnaAngemon → its [When Digivolving] searches
    // security, digivolves MagnaAngemon into the [Three Great Angels] security card, shuffles, then
    // places an [Archangel] from hand at the bottom of security.
    #[test]
    fn digivolves_from_security_then_places_at_bottom() {
        let reg = Registry::new(vec![&CARD, &ANGEL6, &FILLER, &ANGEL_HAND, &BLUE4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10; // deep on p0's side so the two paid digivolves never flip the turn
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-B4"])); // blue Lv.4 source
        g.players[0].hand = vec!["BT16-024".into(), "T-AH".into()];
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into()]; // §8-1-3 draws (two digivolves)
        g.players[0].security = vec![
            SecCard::down("T-FILL".into()),
            SecCard::down("T-ANG6".into()), // the [Three Great Angels] Champion to digivolve into
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { options, .. } => {
                    let pos = options
                        .iter()
                        .position(|c| c == "T-ANG6" || c == "T-AH")
                        .unwrap_or(0);
                    e.answer_choice(Answer::Indices(vec![pos]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        // MagnaAngemon (iid 1, after the first digivolve) further digivolved into Seraphimon from
        // security — its top is now T-ANG6.
        let mon = c.players[0].battle.iter().find(|i| i.iid == 1).unwrap();
        assert_eq!(
            mon.stack_top().map(String::as_str),
            Some("T-ANG6"),
            "digivolved into the [Three Great Angels] security card"
        );
        assert!(
            mon.stack().contains(&"BT16-024".to_string()),
            "MagnaAngemon is now a digivolution card"
        );
        // The [Archangel] from hand was placed at the bottom of security (security index 0).
        assert_eq!(
            c.players[0]
                .security
                .first()
                .map(|s| s.card.number().clone()),
            Some("T-AH".to_string()),
            "[Archangel] placed at the bottom of security"
        );
        // G3: the −2 one-shot discount IS applied to the from-security digivolve. Two paid
        // digivolves ran: the blue-Lv.4 line into MagnaAngemon (cost 4) + the from-security line into
        // Seraphimon (printed cost 5, REDUCED by 2 → pays 3). Net memory = 10 − 4 − 3 = 3. Revert the
        // G3 fix (the `prepare_printed_digivolve_price` → `consume_digivolve_one_shots` routing in
        // `digivolve_from_security`'s paying branch)
        // → the security digivolve over-pays the full 5 → net 10 − 4 − 5 = 1 → this assertion fails.
        assert_eq!(
            c.memory, 3,
            "the from-security digivolve paid 5 − 2 = 3 (this operation carries the discount of 2)"
        );
    }

    /// The prompt sequence this search shows: a widened or narrowed candidate list
    /// reshapes it, which a reactive "answer index 0" test cannot see.
    #[test]
    fn the_digivolve_offers_only_lines_that_accept_this_digimon() {
        let reg = Registry::new(vec![&CARD, &ANGEL6, &FILLER, &ANGEL_HAND, &BLUE4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10; // deep on p0's side so the two paid digivolves never flip the turn
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-B4"])); // blue Lv.4 source
        g.players[0].hand = vec!["BT16-024".into(), "T-AH".into()];
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into()]; // §8-1-3 draws (two digivolves)
        g.players[0].security = vec![
            SecCard::down("T-FILL".into()),
            SecCard::down("T-ANG6".into()), // the [Three Great Angels] Champion to digivolve into
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut prompts: Vec<String> = Vec::new();
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            prompts.push(match &kind {
                DecisionKind::YesNo | DecisionKind::Confirm => "YesNo".to_string(),
                DecisionKind::ChooseCards {
                    options, min, max, ..
                } => format!("Cards{options:?} {min}..{max}"),
                DecisionKind::ChooseDigimon {
                    options, min, max, ..
                } => {
                    format!("Digimon{options:?} {min}..{max}")
                }
                DecisionKind::ChooseMode { labels, .. } => format!("Mode({})", labels.len()),
                other => format!("{other:?}"),
            });
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options.iter().take(1).copied().collect()))
                }
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Indices(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            prompts,
            ["YesNo", "Cards[\"T-ANG6\"] 1..1", "Cards[\"T-AH\"] 0..1"]
        );
    }

    // Q2619: may DECLINE the digivolve — then the searched security is just shuffled back (count
    // unchanged), nothing digivolved, no hand placement.
    #[test]
    fn may_decline_digivolve_then_only_shuffles() {
        let reg = Registry::new(vec![&CARD, &ANGEL6, &FILLER, &ANGEL_HAND, &BLUE4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 6;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-B4"]));
        g.players[0].hand = vec!["BT16-024".into(), "T-AH".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        g.players[0].security = vec![
            SecCard::down("T-FILL".into()),
            SecCard::down("T-ANG6".into()),
        ];
        let sec_before = g.players[0].security.len();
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
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)), // DECLINE the digivolve
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        // MagnaAngemon stayed on top (no further digivolve), security count unchanged (just shuffled),
        // and the [Archangel] is still in hand (no placement on decline).
        let mon = c.players[0].battle.iter().find(|i| i.iid == 1).unwrap();
        assert_eq!(
            mon.stack_top().map(String::as_str),
            Some("BT16-024"),
            "did not digivolve"
        );
        assert_eq!(
            c.players[0].security.len(),
            sec_before,
            "security count unchanged (shuffled back)"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-AH"),
            "[Archangel] stayed in hand (no place)"
        );
    }

    // Inherited [Opponent's Turn]: your [Angel]/[Archangel]/[Three Great Angels] Digimon gain ＜Blocker＞.
    #[test]
    fn inherited_grants_blocker_on_opponent_turn() {
        let reg = Registry::new(vec![&CARD, &ANGEL_HAND, &FILLER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn
        g.next_iid = 50;
        // MagnaAngemon as a digivolution card under a host (its inherited box live).
        g.players[0].battle.push(inst(1, &["BT16-024", "T-FILL"]));
        // An [Archangel] Digimon of yours on the field — should gain ＜Blocker＞.
        g.players[0].battle.push(inst(2, &["T-AH"]));
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            2,
            Property::Blocker,
            true,
        );
        assert!(
            crate::has_keyword(&g, &reg, 2, Property::Blocker),
            "your [Archangel] Digimon gained ＜Blocker＞ on the opponent's turn"
        );
        // On YOUR turn the [Opponent's Turn] grant is inert.
        g.turn = 0;
        assert!(
            !crate::has_keyword(&g, &reg, 2, Property::Blocker),
            "the [Opponent's Turn] grant is off on your turn"
        );
    }

    // box0 [On Play]: playing MagnaAngemon straight from hand also searches security, may digivolve
    // into the [Three Great Angels] card there, shuffles, then may place an [Archangel] at the bottom.
    #[test]
    fn on_play_digivolves_from_security_then_places_at_bottom() {
        let reg = Registry::new(vec![&CARD, &ANGEL6, &FILLER, &ANGEL_HAND]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 9; // play cost 6 + reduced digivolve cost 3
        g.next_iid = 50;
        g.players[0].hand = vec!["BT16-024".into(), "T-AH".into()];
        g.players[0].security = vec![
            SecCard::down("T-FILL".into()),
            SecCard::down("T-ANG6".into()), // the [Three Great Angels] Champion to digivolve into
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { options, .. } => {
                    let pos = options
                        .iter()
                        .position(|c| c == "T-ANG6" || c == "T-AH")
                        .unwrap_or(0);
                    e.answer_choice(Answer::Indices(vec![pos]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let mon = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack().contains(&"BT16-024".to_string()))
            .expect("on field");
        assert_eq!(
            mon.stack_top().map(String::as_str),
            Some("T-ANG6"),
            "digivolved into the [Three Great Angels] security card"
        );
        assert_eq!(
            c.players[0]
                .security
                .first()
                .map(|s| s.card.number().clone()),
            Some("T-AH".to_string()),
            "[Archangel] placed at the bottom of security"
        );
    }
}
