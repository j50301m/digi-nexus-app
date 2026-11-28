//! EX7-048 Gundramon（ガンドラモン） — Black Digimon, Lv.6, DP 12000, play cost 12, Mega, Virus,
//!   [Machine]/[Three Musketeers].
//! Digivolve: Black Lv.5: Cost 4.
//!   PLUS [Special Digivolution Condition] [Digivolve] Lv.5 w/[Three Musketeers] in text: Cost 4.
//! [Effect]
//!   ＜Blocker＞
//!   [On Play] [When Digivolving] Reveal the top 6 cards of your deck. You may use 1 [Three Musketeers]
//!     trait Option card among them without paying the cost. Return the rest to the top or bottom of
//!     the deck.
//!   [All Turns] When any of your [Three Musketeers] trait Digimon would leave the battle area other
//!     than by your effects, by trashing 1 Option card from this Digimon's digivolution cards, they
//!     don't leave.
//! [Inherited] (none — a Lv.6 Mega prints no inherited box)
//! [Security] (none)

use crate::card_query::catalog::ex7_048 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex7_048::PREVENT_GATE;
use crate::decision::prompt::catalog::ex7_048::TRASH_COST_PICK;
use crate::decision::prompt::catalog::ex7_048::USE_OPT_PICK;

/// A [Three Musketeers] trait Option card.
fn musketeer_option(d: &impl CardTraits) -> bool {
    d.is_option_card() && crate::card_query::catalog::ex7_048::PRINTED_1.matches(&d)
}

/// `[On Play]`/`[When Digivolving]`: reveal 6, optionally use 1 [3M] Option among them free, rest to
/// deck top/bottom.
fn reveal_use_option(ctx: &Ctx) -> RunResult {
    let player = ctx.controller;
    Ok(Outcome::then_sequence(
        vec![Op::BeginReveal { player, n: 6 }],
        move |ctx, applied| {
            let Some(batch) = applied.reveal_batch(0) else {
                return Ok(Outcome::Nothing);
            };
            let reveal = ctx.revealed(&batch);
            let eligible = |r: &RevealedCard| {
                musketeer_option(r) && ctx.revealed_option_usable_free(player, r)
            };
            let selected =
                pick_cards_from_revealed_where(ctx, &reveal, eligible, 0, 1, &USE_OPT_PICK)?
                    .first()
                    .copied();
            let Some(offset) = selected else {
                return return_owned_revealed_top_or_bottom(ctx, batch);
            };
            Ok(Outcome::then_sequence(
                vec![Op::UseOptionFree {
                    player,
                    source: OptionUseSource::Revealed {
                        batch: batch.clone(),
                        offset,
                    },
                    payment: Payment::WithoutPaying,
                    used_to_security: false,
                    waive_color: false,
                }],
                move |ctx, _| return_owned_revealed_top_or_bottom(ctx, batch),
            ))
        },
    ))
}

/// `[All Turns]` board leave-prevent: when any of your [3M] Digimon would leave (not by your effects),
/// by trashing 1 Option card from THIS Digimon's own dv cards, they don't leave.
static PREVENT_TARGETS: Capture<(), Vec<Iid>> = Capture::new(
    |ctx, _| {
        let Event::WouldLeaveBoard { members } = &ctx.event else {
            return Ok(None);
        };
        let targets: Vec<Iid> = members
            .iter()
            .filter(|m| {
                (m.by_player != Some(ctx.controller))
                    && m.facts.as_ref().is_some_and(|d| {
                        d.owner == ctx.controller
                            && (d.is_digimon && d.matches_trait(&query::PRINTED_1))
                    })
            })
            .map(|m| m.iid.clone())
            .collect();
        Ok((!targets.is_empty()).then_some(targets))
    },
    &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PREVENT_GATE),
        payment: CostPlan::One(CostPart::TrashMatchingDigivolution {
            hosts: |ctx| ctx.self_iid.clone().into_iter().collect(),
            accept: Some(|d| d.is_option_card()),
            count: CostCardCount::Exact(1),
            prompt: &TRASH_COST_PICK,
            auto_all: true,
        }),
        benefit: &EffectStage::Replace(|_, input| Replace::PreventLeaves {
            targets: input.captured().clone(),
        }),
    }),
);
static PREVENT_STAGES: EffectStage = PREVENT_TARGETS.stage();

pub static CARD: CardDef = CardDef {
    number: "EX7-048",
    name: "ガンドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.5 w/[Three Musketeers] in text: Cost 4 (`in_text`).
        DigivolveReq {
            level: Some(5),
            cost: 4,
            in_text: Some(TextToken::ThreeMusketeers),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::MACHINE,
        crate::TypeTrait::THREE_MUSKETEERS,
    ],
    properties: &[Property::Blocker],
    effect_texts: &[
        EffectText {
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
                "[On Play] [When Digivolving] Reveal the top 6 cards of your deck. You may use 1 [Three Musketeers] trait Option card among them without paying the cost. Return the rest to the top or bottom of the deck.",
                "【登場時】【進化時】自分のデッキの上から6枚オープンする。その中の特徴に「三銃士」を持つオプションカード1枚をコストを支払わずに使用できる。残りはデッキの上か下だけに戻す。",
                "【登場時】【進化時】從我方卡組最上面翻開6張卡片。其中1張擁有「三槍手」特徵的行動卡不需耗費消耗值即可使用。其餘卡片只放回卡組上面或下面。",
                "【登场时】【进化时】翻开我方卡组最上方的6张卡牌。可以不支付费用使用其中1张拥有“三枪手”特征的选项卡牌。剩余的卡牌仅放回到卡组最上方或最下方。",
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
                "[All Turns] When any of your [Three Musketeers] trait Digimon would leave the battle area other than by your effects, by trashing 1 Option card from this Digimon's digivolution cards, they don't leave.",
                "【お互いのターン】特徴に「三銃士」を持つ自分のデジモンが自分の効果以外でバトルエリアを離れるとき、このデジモンの進化元から、オプションカード1枚を破棄することで、離れない。",
                "【雙方回合】我方擁有「三槍手」特徵的數碼寶貝因我方效果以外的原因離開戰鬥區時，從此數碼寶貝的進化元中，廢除1張行動卡，即不會離開。",
                "【双方的回合】当我方拥有“三枪手”特征的数码宝贝因我方效果以外的方式将要离开战斗区时，可丢弃此数码宝贝进化源中的1张选项卡牌，并使该数码宝贝不会离开。",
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
                run: |ctx| reveal_use_option(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| reveal_use_option(ctx),
            },
        ),
        Effect::staged(
            When::WouldLeaveBoard,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &PREVENT_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static M_OPT: CardDef = CardDef {
        number: "T-MOPT",
        name: "Musketeer Option",
        card_type: CardType::Option,
        colors: &[Color::Black],
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::THREE_MUSKETEERS],
        ..CardDef::EMPTY
    };
    static M_DIGI: CardDef = CardDef {
        number: "T-MDIGI",
        name: "Musketeer Digimon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::THREE_MUSKETEERS],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // [Main]: deletes iid 10 by effect (an opponent-effect leave).
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Deletetamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(2),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(10),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 6;
        g.next_iid = 40;
        g
    }

    /// A black Lv.5 whose name has no "Three Musketeers": it matches only the printed cost-4 line,
    /// so no `ChooseMode` precedes the card's own effects.
    static BLACK5: CardDef = CardDef {
        number: "T-B5",
        name: "Blackfivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    /// A red Digimon so the red DELETER Tamer meets its §4-22 colour requirement.
    static RED: CardDef = CardDef {
        number: "T-RED",
        name: "Redmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn registry() -> Registry {
        Registry::new(vec![
            &CARD, &M_OPT, &M_DIGI, &PLAIN, &DELETER, &BLACK5, &RED,
        ])
    }

    /// A 6-card deck whose TOP (the tail) is the [3M] Option, plus `extra` filler under it.
    fn deck_with_option_on_top(extra: usize) -> Vec<CardId> {
        let mut d: Vec<CardId> = vec!["T-PLN".into(); 5 + extra];
        d.push("T-MOPT".into());
        d
    }

    // [On Play]: reveal 6 (a [3M] Option + fillers), use the Option free, rest to the deck bottom.
    #[test]
    fn on_play_reveal_uses_musketeer_option() {
        let reg = registry();
        let mut g = base_game();
        g.memory = 10;
        g.players[0].hand = vec!["EX7-048".into()];
        g.players[0].deck = (deck_with_option_on_top(0))
            .into_iter()
            .map(Into::into)
            .collect();
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[
                Answer::Indices(vec![0]), // the single [3M] Option candidate
                Answer::RoleIndices(vec![vec![], vec![0, 1, 2, 3, 4]]),
            ],
        );
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-MOPT"),
            "the Option was used and went to the trash"
        );
        assert_eq!(c.players[0].deck.len(), 5, "the other 5 went back");
        assert!(
            c.players[0].hand.is_empty(),
            "the revealed Option never enters hand"
        );
        assert_eq!(c.memory, -2, "the Option itself was free");
    }

    #[test]
    fn revealed_option_finishes_before_rest_without_consuming_same_named_hand_card() {
        static DRAW_OPTION: CardDef = CardDef {
            effects: &[Effect::option_use(EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                        player: ctx.controller,
                        n: 1,
                    }]))
                },
            })],
            number: "T-MOPT",
            name: "Musketeer Option",
            card_type: CardType::Option,
            colors: &[Color::Black],
            play_cost: CardNumber::new(4),
            traits: &[crate::TypeTrait::THREE_MUSKETEERS],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &DRAW_OPTION, &PLAIN, &BLACK5]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-B5"]));
        g.players[0].hand = vec!["EX7-048".into(), "T-MOPT".into()];
        g.players[0].deck = (deck_with_option_on_top(2))
            .into_iter()
            .map(Into::into)
            .collect();
        g.players[0].deck.push("T-PLN".into());
        let mut e = Engine::new(g, &reg);
        let mut step = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut selected = false;
        let mut rest_questions = 0;
        for _ in 0..20 {
            if step != StepResult::AwaitDecision {
                break;
            }
            step = match e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone()
            {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::YesNo if !selected => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseRevealedRoles { options, .. } => {
                    assert_eq!(e.game().players[0].deck.len(), 1);
                    assert_eq!(e.game().players[0].hand.len(), 3);
                    assert_eq!(
                        e.game().players[0]
                            .hand
                            .iter()
                            .filter(|c| *c == "T-MOPT")
                            .count(),
                        1
                    );
                    assert!(e.game().players[0].trash.iter().any(|c| c == "T-MOPT"));
                    rest_questions += 1;
                    assert_eq!(options.len(), 5);
                    e.answer_choice(Answer::RoleIndices(vec![
                        vec![],
                        (0..options.len()).collect(),
                    ]))
                }
                DecisionKind::ChooseCards { .. } => {
                    selected = true;
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert_eq!(step, StepResult::Idle);
        assert_eq!(rest_questions, 1);
        assert_eq!(e.committed().players[0].deck.len(), 6);
        assert_eq!(e.committed().memory, 2);
    }

    #[test]
    fn shivamon_refuses_revealed_use_without_consuming_the_hand_bystander() {
        let reg = Registry::new(vec![
            &CARD,
            &PLAIN,
            &crate::cards::card_bt8_057::CARD,
            &crate::cards::card_ex7_070::CARD,
        ]);
        let mut g = base_game();
        g.memory = 10;
        g.players[0].hand = vec!["EX7-048".into(), "EX7-070".into()];
        g.players[0].deck = vec!["T-PLN".into(); 5];
        g.players[0].deck.push("EX7-070".into());
        let mut shivamon = inst(9, &["BT8-057"]);
        shivamon.suspended = true;
        g.players[1].battle.push(shivamon);
        g.players[1].deck = vec!["T-PLN".into(); 2];
        let mut e = Engine::new(g, &reg);
        let mut step = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut selected = false;
        let mut returned = 0;
        for _ in 0..20 {
            if step != StepResult::AwaitDecision {
                break;
            }
            step = match e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone()
            {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::YesNo if !selected => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { options, .. } => {
                    assert_eq!(options, vec!["EX7-070".to_string()]);
                    selected = true;
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChooseRevealedRoles { options, .. } => {
                    assert!(e.game().players[0].deck.is_empty());
                    assert_eq!(e.game().players[0].hand, vec!["EX7-070".to_string()]);
                    assert!(!e.game().players[0].trash.iter().any(|c| c == "EX7-070"));
                    assert!(e.game().players[1].battle.iter().any(|i| i.iid == 9));
                    assert!(
                        e.game().players[0]
                            .battle
                            .iter()
                            .all(|i| !i.stack().iter().any(|c| c == "EX7-070"))
                    );
                    returned += options.len();
                    e.answer_choice(Answer::RoleIndices(vec![
                        vec![],
                        (0..options.len()).collect(),
                    ]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert_eq!(step, StepResult::Idle);
        assert!(selected);
        assert_eq!(
            returned, 6,
            "the refused Option remains among the returned cards"
        );
        assert_eq!(e.committed().players[0].deck.len(), 6);
        assert_eq!(e.committed().players[0].hand, vec!["EX7-070".to_string()]);
    }

    // Declining the gate uses nothing: all 6 go back to the deck.
    #[test]
    fn declining_uses_nothing() {
        let reg = registry();
        let mut g = base_game();
        g.memory = 10;
        g.players[0].hand = vec!["EX7-048".into()];
        g.players[0].deck = (deck_with_option_on_top(0))
            .into_iter()
            .map(Into::into)
            .collect();
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[
                Answer::Indices(vec![]),
                Answer::RoleIndices(vec![vec![0, 1, 2, 3, 4, 5], vec![]]),
            ], // rest to the deck top
        );
        let c = e.committed();
        assert_eq!(c.players[0].deck.len(), 6);
        assert!(c.players[0].trash.is_empty());
    }

    // [When Digivolving]: the same box off the printed Black-Lv.5 line.
    #[test]
    fn when_digivolving_reveal_uses_musketeer_option() {
        let reg = registry();
        let mut g = base_game();
        g.memory = 8;
        g.players[0].battle.push(inst(1, &["T-B5"]));
        g.players[0].hand = vec!["EX7-048".into()];
        // The §8-1-3 draw takes the top card first, so park a filler above the Option.
        let mut deck = deck_with_option_on_top(0);
        deck.push("T-PLN".into());
        g.players[0].deck = (deck).into_iter().map(Into::into).collect();
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[
                Answer::Indices(vec![0]),
                Answer::RoleIndices(vec![vec![], vec![0, 1, 2, 3, 4]]),
            ],
        );
        assert!(e.committed().players[0].trash.iter().any(|x| x == "T-MOPT"));
    }

    /// p1 holds a Tamer whose `[Main]` deletes iid 10; p0 owns Gundramon (iid 5) and the [3M]
    /// Digimon it protects (iid 10). `gundramon_stack` is Gundramon's stack bottom-up.
    fn opponent_deletes_board(gundramon_stack: &[&str], leaver: &str) -> Game {
        let mut g = base_game();
        g.turn = 1; // the opponent's turn — the deletion is "not by your effects"
        g.memory = -3;
        g.players[0].battle.push(inst(5, gundramon_stack));
        g.players[0].battle.push(inst(10, &[leaver]));
        g.players[1].battle.push(inst(20, &["T-DEL"]));
        g
    }

    // [All Turns]: an opponent effect deletes your [3M] Digimon → trash 1 Option from Gundramon's
    // OWN digivolution cards and it doesn't leave.
    #[test]
    fn prevents_leave_by_trashing_own_dv_option() {
        let reg = registry();
        let g = opponent_deletes_board(&["T-MOPT", "EX7-048"], "T-MDIGI");
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::ActivateMain { iid: 20 },
            &[Answer::Indices(vec![0])], // a single dv Option ⇒ gate only, no cost pick
        );
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 10),
            "the [3M] Digimon did not leave"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 5)
                .expect("Gundramon still there")
                .stack(),
            vec!["EX7-048".to_string()],
            "the dv Option paid the cost"
        );
        assert!(c.players[0].trash.iter().any(|x| x == "T-MOPT"));
    }

    // Declining the gate lets the deletion through.
    #[test]
    fn declining_the_prevent_lets_it_leave() {
        let reg = registry();
        let g = opponent_deletes_board(&["T-MOPT", "EX7-048"], "T-MDIGI");
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::ActivateMain { iid: 20 },
            &[Answer::Bool(false)],
        );
        let c = e.committed();
        assert!(!c.players[0].battle.iter().any(|i| i.iid == 10));
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 5)
                .expect("still there")
                .stack(),
            vec!["T-MOPT".to_string(), "EX7-048".to_string()],
            "no cost was paid"
        );
    }

    // "other than by your effects": the CONTROLLER's own effect deleting their [3M] Digimon raises
    // no prevent at all.
    #[test]
    fn own_effect_leave_is_not_prevented() {
        let reg = registry();
        let mut g = base_game();
        g.players[0].battle.push(inst(5, &["T-MOPT", "EX7-048"]));
        g.players[0].battle.push(inst(10, &["T-MDIGI"]));
        g.players[0].battle.push(inst(20, &["T-DEL"])); // p0's OWN deleter
        g.players[0].battle.push(inst(21, &["T-RED"])); // its colour requirement
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::ActivateMain { iid: 20 }, &[]);
        let c = e.committed();
        assert!(!c.players[0].battle.iter().any(|i| i.iid == 10));
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 5)
                .expect("still there")
                .stack()
                .len(),
            2,
            "nothing was paid"
        );
    }

    // No Option under Gundramon → the §15-7-2 cost is unpayable, so no gate is raised.
    #[test]
    fn no_dv_option_cannot_pay() {
        let reg = registry();
        let g = opponent_deletes_board(&["EX7-048"], "T-MDIGI");
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::ActivateMain { iid: 20 }, &[]);
        assert!(!e.committed().players[0].battle.iter().any(|i| i.iid == 10));
    }

    // A non-[3M] Digimon leaving is not protected, even with the cost available.
    #[test]
    fn non_musketeer_leaver_not_protected() {
        let reg = registry();
        let g = opponent_deletes_board(&["T-MOPT", "EX7-048"], "T-PLN");
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::ActivateMain { iid: 20 }, &[]);
        let c = e.committed();
        assert!(!c.players[0].battle.iter().any(|i| i.iid == 10));
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 5)
                .expect("still there")
                .stack()
                .len(),
            2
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
            &M_OPT,
            &M_DIGI,
            &PLAIN,
            &DELETER,
            &BLACK5,
            &RED,
            &crate::cards::card_bt10_084::CARD,
        ]);
        let mut g = opponent_deletes_board(&["T-MOPT", "EX7-048"], "T-MDIGI");
        g.players[0].battle.push(inst(6, &["BT10-084"])); // bare Tactimon
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::ActivateMain { iid: 20 },
            &[
                Answer::Indices(vec![0]), // Pay with Gundramon's Option source
                Answer::Bool(true),       // Tactimon takes the trash — onto nothing
            ],
        );
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 10),
            "§15-7-2: the redirect trashed 0 of 1 ⇒ the cost is unmet ⇒ the [3M] Digimon left"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 5)
                .expect("Gundramon still there")
                .stack(),
            vec!["T-MOPT".to_string(), "EX7-048".to_string()],
            "the dv Option was never trashed — the redirect took the trash"
        );
    }
}
