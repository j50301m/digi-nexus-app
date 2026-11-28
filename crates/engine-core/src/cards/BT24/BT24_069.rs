//! BT24-069 Vilemon（イビルモン） — Digimon / Purple / Lv.4 / DP 4000 / play 4 / Champion / Virus / [Evil].
//! Digivolve: Purple Lv.3: Cost 2.
//! [Effect]
//!   [When Moving] [When Digivolving] Trash 1 card in your hand. Then, your opponent may trash 1
//!     card in their hand. If your opponent didn't trash with this effect, trash the top 2 cards
//!     of your opponent's deck.
//!   [All Turns] While your opponent has 10 or more cards in their trash, this Digimon gains
//!     ＜Blocker＞ and +2000 DP.
//! [Inherited] [When Attacking] [Once Per Turn] Trash the top card of both players' decks.
//! [Security] (none)
//! Q&A: none published for this card.
//!

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt24_069::OPP_TRASH_PICK;
use crate::decision::prompt::catalog::bt24_069::TRASH_OWN_PICK;

/// `[When Moving]`/`[When Digivolving]`: trash 1 of your hand cards; then the opponent may trash
/// 1 of theirs; if they didn't, trash the top 2 of their deck.
fn move_or_digivolve_body(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let opp = 1 - p;
    let mut ops: Vec<Op> = Vec::new();
    // "Trash 1 card in your hand." — mandatory (an empty hand trashes nothing, do-what-you-can).
    let own_hand_len = ctx.game.own_hand().len();
    if own_hand_len > 0 {
        let picked = ctx.pick_cards_prompt(p, CardZone::Hand, 1, 1, &TRASH_OWN_PICK)?;
        if !picked.is_empty() {
            ops.push(Op::TrashFromHand {
                player: p,
                indices: picked,
            });
        }
    }
    let next = move |ctx: &Ctx| -> RunResult {
        let opp_pick = ctx.pick_zone_cards_for_prompt(
            opp,
            opp,
            CardZone::Hand,
            CardFilter::any(),
            0,
            1,
            &OPP_TRASH_PICK,
        )?;
        if opp_pick.is_empty() {
            return Ok(Outcome::Sequence(vec![Op::TrashTopDeck {
                player: opp,
                n: 2,
            }]));
        }
        Ok(Outcome::then_sequence(
            vec![Op::TrashFromHand {
                player: opp,
                indices: opp_pick,
            }],
            move |_, applied| {
                Ok(if applied.count(0) > 0 {
                    Outcome::Nothing
                } else {
                    Outcome::Sequence(vec![Op::TrashTopDeck { player: opp, n: 2 }])
                })
            },
        ))
    };
    if ops.is_empty() {
        next(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, move |ctx, _| next(ctx)))
    }
}

/// `[All Turns]` while the opponent has 10+ cards in their trash: ＜Blocker＞ and +2000 DP.
fn opp_trash_10_blocker_dp_condition(pctx: &PersistentCtx) -> bool {
    let opp = 1 - pctx.controller;
    pctx.game.trash_len(opp) >= 10
}

/// Inherited `[When Attacking][Once Per Turn]`: trash the top card of both players' decks.
fn inherited_mill_both(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::Sequence(vec![
        Op::TrashTopDeck { player: p, n: 1 },
        Op::TrashTopDeck {
            player: 1 - p,
            n: 1,
        },
    ]))
}

pub static CARD: CardDef = CardDef {
    number: "BT24-069",
    name: "イビルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::EVIL],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] Trash the top card of both players' decks.",
                "【アタック時】[ターンに1回]お互いのデッキの上から1枚破棄する。",
                "【攻擊時】［每回合1次］從雙方卡組最上面廢除1張卡片。",
                "【攻击时】[每回合1次]丢弃双方卡组最上方的1张卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Moving] [When Digivolving]",
                "【移動時】【進化時】",
                "【移動時】【進化時】",
                "【移动时】【进化时】",
            )),
            text: PromptText::new(
                "[When Moving] [When Digivolving] Trash 1 card in your hand. Then, your opponent may trash 1 card in their hand. If your opponent didn't trash with this effect, trash the top 2 cards of your opponent's deck.",
                "【移動時】【進化時】自分の手札1枚を破棄する。その後、相手は自身の手札1枚を破棄できる。この効果で相手が破棄しなかったなら、相手のデッキの上から2枚破棄する。",
                "【移動時】【進化時】廢除我方手牌1張。之後，對方可以廢除自身手牌1張。若以此效果對方沒有廢除，從對方卡組最上面廢除2張卡片。",
                "【移动时】【进化时】丢弃我方的1张手牌。此后，对方可以丢弃其1张手牌。若对方没有通过此效果丢弃，则丢弃对方卡组最上方的2张卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenMoving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| move_or_digivolve_body(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| move_or_digivolve_body(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_mill_both(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: opp_trash_10_blocker_dp_condition,
            grants: &[Modifier::Keyword(Property::Blocker), Modifier::Dp(2000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static P3: CardDef = CardDef {
        number: "T-P3",
        name: "Purple3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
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
    static TOP5: CardDef = CardDef {
        number: "T-TOP5",
        name: "Top5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // A helper whose [Main] moves a breeding Digimon to battle (the BT8-092 idiom) — drives
    // `Event::MovedToBattle` (`[When Moving]`) without a full unsuspend-phase turn cycle.
    static MOVE_TRIGGER: CardDef = CardDef {
        number: "T-TRIG",
        name: "Trigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::MoveBreedingToBattle {
                            player: ctx.controller,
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

    // [When Digivolving]: own hand trashed; the opponent DECLINES → the top 2 of their deck go.
    #[test]
    fn digivolving_opponent_declines_mills_two() {
        let reg = Registry::new(vec![&CARD, &P3, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 6;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-P3"]));
        g.players[0].hand = vec!["BT24-069".into(), "T-FILL".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3]; // §8-1-3 draw
        g.players[1].hand = vec!["T-FILL".into()];
        g.players[1].deck = vec!["T-FILL".into(); 4];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("decision");
            r = match (&d.kind, d.chooser) {
                // The opponent's optional trash — decline.
                (DecisionKind::ChooseCards { .. }, 1) => {
                    assert_eq!(e.game().players[0].trash.len(), 1);
                    e.answer_choice(Answer::Indices(vec![]))
                }
                // The controller's mandatory hand trash — pick the first.
                (DecisionKind::ChooseCards { .. }, 0) => e.answer_choice(Answer::Indices(vec![0])),
                (DecisionKind::ChoosePendingEffect { options }, _) => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[0].trash.len(),
            1,
            "1 own hand card trashed (the cost of nothing — a mandatory trash)"
        );
        assert_eq!(c.players[1].deck.len(), 2, "opponent declined → milled 2");
        assert_eq!(c.players[1].hand.len(), 1, "opponent hand untouched");
    }

    // The opponent ACCEPTS → their hand card is trashed and their deck is NOT milled.
    #[test]
    fn digivolving_opponent_trashes_no_mill() {
        let reg = Registry::new(vec![&CARD, &P3, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 6;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-P3"]));
        g.players[0].hand = vec!["BT24-069".into(), "T-FILL".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].hand = vec!["T-FILL".into()];
        g.players[1].deck = vec!["T-FILL".into(); 4];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("decision");
            r = match (&d.kind, d.chooser) {
                (DecisionKind::ChooseCards { .. }, _) => e.answer_choice(Answer::Indices(vec![0])),
                (DecisionKind::ChoosePendingEffect { options }, _) => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[1].hand.len(),
            0,
            "opponent trashed their hand card"
        );
        assert_eq!(
            c.players[1].deck.len(),
            4,
            "no mill when the opponent trashed"
        );
        assert_eq!(c.players[1].trash.len(), 1);
    }

    // [All Turns]: opp trash ≥ 10 → ＜Blocker＞ + 2000 DP; below 10 → neither.
    #[test]
    fn all_turns_blocker_dp_while_opp_trash_ten_plus() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 1; // [All Turns] — check on the opponent's turn too
        g.turn_count = 3;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["BT24-069"]));
        g.players[1].trash = vec!["T-FILL".into(); 9];
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::Blocker),
            "9 < 10"
        );
        assert_eq!(crate::effective_dp(&g, &reg, 1), 4000);
        g.players[1].trash.push("T-FILL".into()); // now 10
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::Blocker,
            true,
        );
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Blocker),
            "10 ≥ 10"
        );
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 6000);
        assert_eq!(crate::effective_dp(&g, &reg, 1), 6000, "+2000 DP");
    }

    // Inherited [When Attacking][OPT]: both decks lose their top card.
    #[test]
    fn inherited_when_attacking_mills_both_decks() {
        let reg = Registry::new(vec![&CARD, &TOP5, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["BT24-069", "T-TOP5"]));
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].deck = vec!["T-FILL".into(); 3];
        g.players[1].security = vec!["T-FILL".into(), "T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert_eq!(c.players[0].deck.len(), 2, "own deck milled 1");
        assert_eq!(c.players[1].deck.len(), 2, "opponent deck milled 1");
    }

    // Box coverage: [When Moving] (effect[0], same body as [When Digivolving]) — moving
    // Vilemon from the breeding area to the battle area trashes own hand, then the opponent
    // declines → mills 2.
    #[test]
    fn when_moving_opponent_declines_mills_two() {
        for own_cards in [0, 1] {
            let reg = Registry::new(vec![&CARD, &FILLER, &MOVE_TRIGGER]);
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 3;
            g.memory = 6;
            g.next_iid = 20;
            g.players[0].breeding.push(inst(1, &["BT24-069"]));
            g.players[0].battle.push(inst(2, &["T-TRIG"]));
            g.players[0].hand = vec!["T-FILL".into(); own_cards];
            g.players[1].hand = vec!["T-FILL".into()];
            g.players[1].deck = vec!["T-FILL".into(); 4];
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::ActivateMain { iid: 2 });
            let mut guard = 0;
            while r == StepResult::AwaitDecision && guard < 20 {
                guard += 1;
                let d = e.decision().expect("decision");
                r = match (&d.kind, d.chooser) {
                    (DecisionKind::ChooseCards { .. }, 1) => {
                        assert_eq!(e.game().players[0].trash.len(), own_cards);
                        e.answer_choice(Answer::Indices(vec![]))
                    }
                    (DecisionKind::ChooseCards { .. }, 0) => {
                        e.answer_choice(Answer::Indices(vec![0]))
                    }
                    (DecisionKind::ChoosePendingEffect { options }, _) => {
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    _ => e.answer_choice(Answer::Bool(false)),
                };
            }
            let c = e.committed();
            assert_eq!(c.players[0].trash.len(), own_cards, "own hand card trashed");
            assert_eq!(c.players[1].deck.len(), 2, "opponent declined → milled 2");
        }
    }
}
