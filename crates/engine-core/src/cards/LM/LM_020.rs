//! LM-020 Quantumon（クオンタモン） — yellow/green Digimon, Lv.6, DP13000, play13.
//! Mega / Data / Fairy. Digivolve: yellow or green Lv.5, cost5.
//! 【進化時】デジモン1体を持ち主のセキュリティの上に置くことで、相手のセキュリティ全てをオープンし、その中から1枚を相手のデッキの上に置く。残りはシャッフルしてセキュリティに戻す。
//! 【相手のターン開始時】カードカテゴリー1つを宣言する。その後、相手のデッキの上から1枚オープンし、そのカードが宣言したカードカテゴリーなら、ターン終了まで、このデジモンはこのデジモン以外の、宣言したカードカテゴリーの効果を受けない。オープンしたカードは相手のデッキの上か下に戻す。
//! Inherited / Security: none.
//! Q4003: current text excludes this Digimon's own effects.
//! Q4004: Digi-Egg may be declared. Q4005: inherited effects belong to their Digimon.
//! Q4006: this Digimon keeps its own inherited effects. Q4007: security Digimon effects are Digimon effects.
//! Q4008/4009/4010: Digi-Egg/token redirection pays placement without security increase or decrease.
//! Q4011: other friendly Digimon effects are also excluded.
//! §4-6-1: a revealed DUAL card has both Digimon and Option categories.

use crate::cards::prelude::*;
use crate::decision::prompt::catalog::lm_020::{
    BOTTOM, DECLARE, DIGIMON, EGG, OPTION, PAY, PLACE, RETURN, TAMER, TOP,
};

static PLACE_THEN_REVEAL: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&PAY),
    payment: CostPlan::One(CostPart::FieldToSecurity {
        host: CostPlacementHost::Field {
            candidates: |ctx| ctx.all_digimons(Filter::any_digimon()),
            prompt: &PLACE,
            auto_single: false,
        },
        top: true,
        face_up: false,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        Ok(Outcome::Sequence(vec![Op::RevealAllSecurityChoose {
            player: 1 - ctx.controller,
            destination: RevealedSecurityDestination::DeckTop,
        }]))
    }),
});

fn return_card(ctx: &Ctx, batch: RevealBatch) -> RunResult {
    let revealed = ctx.revealed(&batch.clone());
    if revealed.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let top = ctx.with_revealed(&revealed, ctx.pick_mode_prompt(&[&TOP, &BOTTOM], &RETURN))? == 0;
    Ok(Outcome::Sequence(vec![Op::ReturnRevealed {
        batch,
        to_top_offsets: if top {
            revealed.iter().map(|r| r.offset).collect()
        } else {
            vec![]
        },
    }]))
}

fn declare_category(ctx: &Ctx) -> RunResult {
    let categories = [
        CardType::Digimon,
        CardType::DigiEgg,
        CardType::Tamer,
        CardType::Option,
    ];
    let choice = ctx.pick_mode_prompt(&[&DIGIMON, &EGG, &TAMER, &OPTION], &DECLARE)?;
    let Some(&category) = categories.get(choice) else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::then_sequence(
        vec![Op::BeginReveal {
            player: 1 - ctx.controller,
            n: 1,
        }],
        move |ctx, applied| {
            let Some(batch) = applied.reveal_batch(0) else {
                return Ok(Outcome::Nothing);
            };
            let revealed = ctx.revealed(&batch);
            if revealed.first().is_some_and(|r| match category {
                CardType::Digimon => r.is_digimon_card(),
                CardType::DigiEgg => r.is_digi_egg_card(),
                CardType::Tamer => r.is_tamer_card(),
                CardType::Option => r.is_option_card(),
            }) {
                Ok(Outcome::then_sequence(
                    vec![Op::GrantImmunity {
                        targets: ctx.self_iid.clone().into_iter().collect(),
                        immunity: Immunity::OtherEffectsOfType(category),
                        duration: Duration::ThisTurn,
                    }],
                    move |ctx, _| return_card(ctx, batch),
                ))
            } else {
                return_card(ctx, batch)
            }
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "LM-020",
    name: "クオンタモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Green],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(13000),
    play_cost: CardNumber::new(13),
    traits: &[TypeTrait::FAIRY],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] By placing 1 Digimon on top of its owner's security stack, reveal all of your opponent's security cards, and place 1 card among them on top of your opponent's deck. Shuffle the rest and return them to the security stack.",
                "【進化時】デジモン1体を持ち主のセキュリティの上に置くことで、相手のセキュリティ全てをオープンし、その中から1枚を相手のデッキの上に置く。残りはシャッフルしてセキュリティに戻す。",
                "【進化時】將1隻數碼寶貝放置在其持有者的安全區上面，並翻開對方全數安全區卡片，將其中1張卡片放置在對方卡組上面。其餘卡片洗牌後放回安全區。",
                "【进化时】可将1只数码宝贝置于其持有者的安防区最上方，并翻开对方的所有安防卡牌，将其中1张卡牌置于对方的卡组最上方。切洗剩余的卡牌并放回安防区。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Opponent's Turn]",
                "【相手のターン開始時】",
                "【對方回合開始時】",
                "【对方的回合开始时】",
            )),
            text: PromptText::new(
                "[Start of Opponent's Turn] Declare 1 card category. Then, reveal the top card of your opponent's deck. If that card is of the declared category, this Digimon isn't affected by the effects of other cards/Digimon of that card category for the turn. Return the revealed card to the top or the bottom of your opponent's deck.",
                "【相手のターン開始時】カードカテゴリー1つを宣言する。その後、相手のデッキの上から1枚オープンし、そのカードが宣言したカードカテゴリーなら、ターン終了まで、このデジモンはこのデジモン以外の、宣言したカードカテゴリーの効果を受けない。オープンしたカードは相手のデッキの上か下に戻す。",
                "【對方回合開始時】宣告出1種卡片種類。之後，從對方卡組最上面翻開1張卡片，若該卡片為宣告的卡片種類，在回合結束前，此數碼寶貝不受此數碼寶貝以外、宣告的卡片種類的效果影響。將翻開的卡片放回對方卡組的上面或下面。",
                "【对方的回合开始时】宣言一种卡牌类别。此后，翻开对方卡组最上方的1张卡牌，若该卡牌为宣言的卡牌类别，则直到回合结束为止，此数码宝贝不受此数码宝贝以外、宣言卡牌类别的效果影响。将翻开的卡牌放回到对方的卡组最上方或最下方。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &PLACE_THEN_REVEAL,
            },
        ),
        Effect::new(
            When::StartOfOpponentTurn,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| declare_category(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    fn setup() -> (Game, Registry) {
        let registry = Registry::new(cards::all_cards());
        let mut players = [Player::default(), Player::default()];
        for p in &mut players {
            p.deck = vec!["BT1-027".into(); 8];
        }
        players[0].battle = vec![
            Instance::new(1, vec!["BT19-038".into()]),
            Instance::new(2, vec!["BT1-063".into()]),
        ];
        players[0].hand = vec![CARD.number.into()];
        players[0].security = vec!["BT1-027".into()];
        players[1].battle = vec![Instance::new(3, vec!["BT1-063".into()])];
        players[1].security = vec![
            SecCard::up("BT1-027".into()),
            SecCard::up("ST1-16".into()),
            "BT1-087".into(),
        ];
        let mut game = Game::from_players(players);
        game.phase = Phase::Main;
        game.memory = 10;
        game.turn_count = 3;
        game.ensure_next_iid(100);
        (game, registry)
    }
    fn evolve(e: &mut Engine) -> StepResult {
        e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        })
    }
    fn settle<'r>(
        e: &mut Engine<'r>,
        r: &'r Registry,
        pay: bool,
        placement: crate::Iid,
        category: usize,
        bottom: bool,
    ) -> Vec<ClientEvent> {
        let mut events = Vec::new();
        for _ in 0..24 {
            events.extend(
                e.completed_steps()
                    .iter()
                    .flat_map(|s| s.events.project(EventViewer::Public)),
            );
            let Some(d) = e.decision() else {
                return events;
            };
            let prompt = d.prompt.label.as_ref().map_or("", |p| p.en.as_ref());
            let raw = match d.kind.selection_kind() {
                DecisionKind::YesNo | DecisionKind::Confirm => Answer::Bool(pay),
                DecisionKind::ChooseDigimon { options, .. } => {
                    if !pay && placement == 3 {
                        assert!(
                            !options.contains(&3),
                            "protected Mother is not a payable candidate"
                        );
                    }
                    Answer::Iids(vec![placement])
                }
                DecisionKind::ChooseCards { .. } => Answer::Indices(vec![0]),
                DecisionKind::ChooseMode { .. } => {
                    Answer::Number(if prompt.starts_with("Declare") {
                        category as i32
                    } else if prompt.starts_with("Return the revealed") {
                        i32::from(bottom)
                    } else if prompt.starts_with("Choose 1 revealed security") {
                        1
                    } else {
                        0
                    })
                }
                DecisionKind::ChooseNumber { .. } => Answer::Number(0),
                DecisionKind::ChoosePendingEffect { options } => {
                    Answer::Number(options.len() as i32)
                }
                kind => panic!("Unexpected question: {kind:?}"),
            };
            let answer = if !pay && matches!(d.kind, DecisionKind::Optional { .. }) {
                Answer::Optional(None)
            } else {
                d.kind.selected_answer(raw)
            };
            let saved = serde_json::to_vec(&e.snapshot()).unwrap();
            *e = Engine::restore(serde_json::from_slice(&saved).unwrap(), r);
            assert!(!matches!(e.resume(answer), StepResult::Failed(_)));
        }
        panic!("Unfinished card resolution")
    }
    #[test]
    fn evolve_directly_moves_the_chosen_public_card_without_trash_events() {
        let (g, r) = setup();
        let mut e = Engine::new(g, &r);
        evolve(&mut e);
        let events = settle(&mut e, &r, true, 2, 0, false);
        assert_eq!(
            e.committed().players[1].deck.last().unwrap().as_str(),
            "ST1-16"
        );
        assert_eq!(e.committed().players[1].security.len(), 2);
        assert!(e.committed().players[1].security.iter().all(|s| !s.faceup));
        assert_eq!(e.committed().players[0].security.len(), 2);
        assert_eq!(
            e.committed().players[0]
                .security
                .last()
                .unwrap()
                .card
                .as_str(),
            "BT1-063"
        );
        assert!(e.committed().players[1].trash.is_empty());
        assert_eq!(
            events
                .iter()
                .filter(|ev| matches!(
                    ev,
                    ClientEvent::Moved {
                        from: Zone::Security,
                        to: Zone::DeckTop,
                        ..
                    }
                ))
                .count(),
            1
        );
        assert!(!events.iter().any(|ev| matches!(
            ev,
            ClientEvent::Moved {
                from: Zone::Security,
                to: Zone::Trash,
                ..
            }
        )));
    }
    #[test]
    fn the_source_can_pay_and_the_reveal_still_finishes() {
        let (g, r) = setup();
        let mut e = Engine::new(g, &r);
        evolve(&mut e);
        settle(&mut e, &r, true, 1, 0, false);
        assert!(!e.committed().players[0].battle.iter().any(|i| i.iid == 1));
        assert_eq!(
            e.committed().players[0]
                .security
                .last()
                .unwrap()
                .card
                .as_str(),
            CARD.number
        );
        assert_eq!(e.committed().players[1].security.len(), 2);
        assert_eq!(
            e.committed().players[1].deck.last().unwrap().as_str(),
            "ST1-16"
        );
    }
    #[test]
    fn an_opponent_placement_joins_the_revealed_stack() {
        let (g, r) = setup();
        let mut e = Engine::new(g, &r);
        evolve(&mut e);
        settle(&mut e, &r, true, 3, 0, false);
        assert!(e.committed().players[1].battle.is_empty());
        assert_eq!(e.committed().players[1].security.len(), 3);
        assert!(
            e.committed().players[1]
                .security
                .iter()
                .any(|s| s.card.as_str() == "BT1-063")
        );
        assert_eq!(e.committed().players[0].security.len(), 1);
    }
    #[test]
    fn declined_cost_leaves_security_and_deck_untouched() {
        let (g, r) = setup();
        let before = g.players[1].clone();
        let mut e = Engine::new(g, &r);
        evolve(&mut e);
        let events = settle(&mut e, &r, false, 2, 0, false);
        assert_eq!(e.committed().players[1].security, before.security);
        assert_eq!(e.committed().players[1].deck, before.deck);
        assert!(
            !events
                .iter()
                .any(|ev| matches!(ev, ClientEvent::SecurityRevealedAll { .. }))
        );
    }
    #[test]
    fn empty_security_still_pays_the_placement() {
        let (mut g, r) = setup();
        g.players[1].security.clear();
        let mut e = Engine::new(g, &r);
        evolve(&mut e);
        let events = settle(&mut e, &r, true, 2, 0, false);
        assert_eq!(e.committed().players[0].security.len(), 2);
        assert!(
            !events
                .iter()
                .any(|ev| matches!(ev, ClientEvent::SecurityRevealedAll { .. }))
        );
    }
    #[test]
    fn singleton_security_moves_without_a_choice() {
        let (mut g, r) = setup();
        g.players[1].security = vec!["ST1-16".into()];
        let mut e = Engine::new(g, &r);
        evolve(&mut e);
        settle(&mut e, &r, true, 2, 0, false);
        assert!(e.committed().players[1].security.is_empty());
        assert_eq!(
            e.committed().players[1].deck.last().unwrap().as_str(),
            "ST1-16"
        );
    }
    #[test]
    fn egg_redirect_pays_without_any_security_count_event_for_its_owner() {
        let (mut g, r) = setup();
        g.players[0].battle[1] = Instance::new(2, vec!["EX2-007".into()]);
        let mut e = Engine::new(g, &r);
        evolve(&mut e);
        let events = settle(&mut e, &r, true, 2, 0, false);
        assert_eq!(e.committed().players[0].security.len(), 1);
        assert_eq!(
            e.committed().players[0].egg_deck.first().unwrap().as_str(),
            "EX2-007"
        );
        assert_eq!(e.committed().players[1].security.len(), 2);
        assert!(!events.iter().any(|ev| matches!(
            ev,
            ClientEvent::Moved {
                player: 0,
                to: Zone::Security,
                ..
            }
        )));
    }
    #[test]
    fn protected_opponent_is_not_offered_as_a_payable_candidate() {
        let (mut g, r) = setup();
        g.players[1].battle[0] = Instance::new(3, vec!["EX2-007".into()]);
        let mut e = Engine::new(g, &r);
        evolve(&mut e);
        let events = settle(&mut e, &r, false, 3, 0, false);
        assert_eq!(e.committed().players[1].security.len(), 3);
        assert_eq!(e.committed().players[1].battle.len(), 1);
        assert!(
            !events
                .iter()
                .any(|ev| matches!(ev, ClientEvent::SecurityRevealedAll { .. }))
        );
    }
    #[test]
    fn printed_evolution_allows_either_color_but_requires_level_five() {
        for (source, legal) in [
            ("BT1-057", true),
            ("BT1-075", true),
            ("BT19-038", true),
            ("BT1-021", false),
            ("BT1-063", false),
            ("BT1-027", false),
        ] {
            let (mut g, r) = setup();
            g.players[0].battle[0] = Instance::new(1, vec![source.into()]);
            assert_eq!(
                legal_actions(&g, &r)
                    .expect("board query settles")
                    .contains(&Action::Digivolve {
                        player: 0,
                        hand_idx: 0,
                        target: 1
                    }),
                legal,
                "{source}"
            );
        }
    }
    fn start(
        card: Option<&str>,
        category: usize,
        bottom: bool,
    ) -> (Game, Registry, Vec<ClientEvent>) {
        let (mut g, r) = setup();
        g.turn = 1;
        g.memory = -3;
        g.phase = Phase::Unsuspend;
        g.players[0].hand.clear();
        g.players[0].battle = vec![Instance::new(1, vec![CARD.number.into()])];
        g.players[1].deck = vec!["BT1-063".into(), "BT1-027".into()];
        if let Some(card) = card {
            g.players[1].deck.push(card.into());
        } else {
            g.players[1].deck.clear();
        }
        let mut e = Engine::new(g, &r);
        e.act(Action::AdvancePhase);
        let events = settle(&mut e, &r, true, 2, category, bottom);
        (e.committed().clone(), r, events)
    }
    #[test]
    fn matched_categories_grant_immunity_and_both_return_positions_work() {
        for (card, category, kind) in [
            ("BT1-027", 0, CardType::Digimon),
            ("BT1-087", 2, CardType::Tamer),
            ("ST1-16", 3, CardType::Option),
        ] {
            for bottom in [false, true] {
                let (g, _, _) = start(Some(card), category, bottom);
                assert!(g.players[0].battle[0].buffs().iter().any(|b|matches!(b.kind,BuffKind::Immune(Immunity::OtherEffectsOfType(k)) if k==kind)),"{card}");
                let restored = if bottom {
                    g.players[1].deck.first()
                } else {
                    g.players[1].deck.last()
                };
                assert_eq!(restored.unwrap().as_str(), card);
                assert_eq!(g.players[1].deck.len(), 3);
            }
        }
    }
    #[test]
    fn revealed_dual_matches_both_declared_categories_but_only_grants_the_declared_one() {
        for (category, kind) in [(0, CardType::Digimon), (3, CardType::Option)] {
            for bottom in [false, true] {
                let (g, _, _) = start(Some("BT25-043"), category, bottom);
                let immunities: Vec<_> = g.players[0].battle[0]
                    .buffs()
                    .iter()
                    .filter_map(|b| {
                        if let BuffKind::Immune(Immunity::OtherEffectsOfType(kind)) = b.kind {
                            Some(kind)
                        } else {
                            None
                        }
                    })
                    .collect();
                assert_eq!(immunities, vec![kind]);
                assert_eq!(
                    if bottom {
                        g.players[1].deck.first()
                    } else {
                        g.players[1].deck.last()
                    }
                    .unwrap()
                    .as_str(),
                    "BT25-043"
                );
            }
        }
        let (g, _, _) = start(Some("BT25-043"), 2, false);
        assert!(g.players[0].battle[0].buffs().is_empty());
    }
    #[test]
    fn declared_immunity_expires_when_the_opponents_turn_ends() {
        let (mut g, r, _) = start(Some("ST1-16"), 3, false);
        g.phase = Phase::Main;
        let mut e = Engine::new(g, &r);
        assert!(!matches!(e.act(Action::Pass), StepResult::Failed(_)));
        settle(&mut e, &r, true, 2, 0, false);
        assert_eq!(e.committed().turn, 0);
        assert!(
            e.committed().players[0].battle[0]
                .buffs()
                .iter()
                .all(|b| !matches!(b.kind, BuffKind::Immune(Immunity::OtherEffectsOfType(_))))
        );
    }
    #[test]
    fn mismatch_still_returns_to_the_requested_position() {
        for bottom in [false, true] {
            let (g, _, _) = start(Some("ST1-16"), 0, bottom);
            assert!(g.players[0].battle[0].buffs().is_empty());
            assert_eq!(
                if bottom {
                    g.players[1].deck.first()
                } else {
                    g.players[1].deck.last()
                }
                .unwrap()
                .as_str(),
                "ST1-16"
            );
        }
    }
    #[test]
    fn digi_egg_category_is_allowed_even_for_an_empty_deck() {
        let (g, _, _) = start(None, 1, false);
        assert!(g.players[0].battle[0].buffs().is_empty());
        assert!(g.players[1].deck.is_empty());
        let (g, _, _) = start(Some("ST1-16"), 1, true);
        assert!(g.players[0].battle[0].buffs().is_empty());
        assert_eq!(g.players[1].deck.first().unwrap().as_str(), "ST1-16");
    }
}
