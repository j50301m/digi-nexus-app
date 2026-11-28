//! BT8-111 Creepymon（デーモン） — Purple Digimon, Lv.6, DP 11000, play cost 12, Mega, [Demon Lord]/
//! [Seven Great Demon Lords], Virus.
//! Digivolve: Purple Lv.5: Cost 3.
//! Effect: [When Digivolving] Trash the top 2 cards of your deck for each of your opponent's Digimon
//!         in play. If you trash 4 or more cards with this effect, you may play 1 level 5 or lower
//!         purple Digimon card from your trash without paying its memory cost.
//!         [When Attacking][Once Per Turn] For every 10 cards in your trash, trash the top 3 cards of
//!         your opponent's deck, and this Digimon gets +3000 DP for the turn.
//! Inherited: (none)
//! Security: (none)
//!
//! References: Q1792, Q1793.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt8_111::PLAY_PICK;

/// "1 level 5 or lower purple Digimon card" — the trash-play predicate.
fn purple_le5_digimon(def: LiveCard<'_>) -> bool {
    def.printed_card_type() == CardType::Digimon
        && def.printed_colors().contains(&Color::Purple)
        && def.printed_level().matches(|l| l <= 5)
}

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let want = 2 * ctx.all_digimons(Filter::opponent_digimon()).len();
    if want == 0 {
        return Ok(Outcome::Sequence(Vec::new())); // no opponent Digimon: nothing is trashed
    }
    Ok(Outcome::then_sequence(
        vec![Op::TrashTopDeck {
            player: p,
            n: want as u8,
        }],
        move |ctx, applied| {
            let p = ctx.controller;
            // Count this processing's actual trash, not unrelated or redirected deck exits.
            if applied.count(0) < 4 {
                return Ok(Outcome::Nothing);
            }
            let cands: Vec<usize> = ctx
                .game
                .trash(p)
                .iter()
                .enumerate()
                .filter(|(_, c)| ctx.registry.get(c).is_some_and(purple_le5_digimon))
                .map(|(i, _)| i)
                .collect();
            if cands.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let opts: Vec<CardId> = cands
                .iter()
                .filter_map(|&i| ctx.game.trash(p).get(i).cloned())
                .collect();
            // Q1792: only one may be played, even after trashing more than four.
            let chosen = ctx.for_play(
                ctx.controller,
                CardZone::Trash,
                ctx.pick_from_cards_prompt(opts, 0, 1, &PLAY_PICK),
            )?;
            let Some(&index) = chosen.first().and_then(|&j| cands.get(j)) else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
                payment: Payment::WithoutPaying,
                player: p,
                zone: Zone::Trash,
                index,
                trigger_on_play: true,
                then_grant: None,
                enters_suspended: false,
            }]))
        },
    ))
}

fn when_attacking(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let p = ctx.controller;
    let opp = 1 - p;
    // "For every 10 cards in your trash" — floor(trash/10) ticks (Q1793).
    let ticks = ctx.game.trash_len(p) / 10;
    if ticks == 0 {
        return Ok(Outcome::Nothing);
    }
    // "trash the top 3 cards of your opponent's deck" per tick.
    // "and this Digimon gets +3000 DP for the turn" per tick.
    let ops = vec![
        Op::TrashTopDeck {
            player: opp,
            n: (3 * ticks) as u8,
        },
        Op::ModifyDp {
            iid: me,
            delta: (3000 * ticks) as i32,
            duration: Duration::ThisTurn,
        },
    ];
    Ok(Outcome::Sequence(ops))
}

pub static CARD: CardDef = CardDef {
    number: "BT8-111",
    name: "デーモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(5),
        cost: 3,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[
        crate::TypeTrait::DEMON_LORD,
        crate::TypeTrait::SEVEN_GREAT_DEMON_LORDS,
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
                "[When Digivolving] Trash the top 2 cards of your deck for each of your opponent's Digimon in play. If you trash 4 or more cards with this effect, you may play 1 level 5 or lower purple Digimon card from your trash without paying its memory cost.",
                "【進化時】相手のデジモン1体ごとに自分のデッキの上から2枚破棄する。この効果で4枚以上破棄したとき、自分のトラッシュから、Lv.5以下の紫のデジモンカード1枚をコストを支払わずに登場できる。",
                "【進化時】對方每有1隻數碼寶貝，從我方卡組最上面廢除2張卡片。以此效果廢除4張卡片以上時，從我方廢卡區中，1張紫色Lv.5以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【进化时】对方的场上每存在1只数码宝贝，丢弃我方卡组最上方的2张卡牌。当通过此效果丢弃4张或更多的卡牌时，可以从我方的废弃区中，不支付费用登场1张等级不高于Lv.5的紫色数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking][Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking][Once Per Turn] For every 10 cards in your trash, trash the top 3 cards of your opponent's deck, and this Digimon gets +3000 DP for the turn.",
                "【アタック時】[ターンに1回]自分のトラッシュ10枚ごとに、相手のデッキを上から3枚破棄し、このターンの間、このデジモンをDP+3000。",
                "【攻擊時】［每回合1次］我方廢卡區每有10張卡片，從對方卡組最上面廢除3張卡片，在這個回合，此數碼寶貝的DP值+3000。",
                "【攻击时】[每回合1次]我方的废弃区中每有10张卡牌，丢弃对方卡组最上方的3张卡牌，且本回合中，此数码宝贝的DP+3000。",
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
                run: |ctx| when_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| when_attacking(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BASE5: CardDef = CardDef {
        number: "T-BASE5",
        name: "Base5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static PURPLE5: CardDef = CardDef {
        number: "T-P5",
        name: "Purplefivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [When Digivolving]: 2 opp Digimon → mill 4; ≥4 trashed → may play a purple Lv.5 from trash free.
    #[test]
    fn digivolving_mills_per_opponent_and_plays_from_trash() {
        let reg = Registry::new(vec![&CARD, &BASE5, &PURPLE5, &FILLER, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 12;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-BASE5"], false)); // Lv.5 purple source
        g.players[0].hand = vec!["BT8-111".into()];
        g.players[0].trash = vec!["T-P5".into()]; // a purple Lv.5 to play free
        // deck: 1 §8-1-3 draw + 4 to mill (2 opp Digimon × 2).
        g.players[0].deck = vec!["T-FILL".into(); 5];
        g.players[1].battle.push(inst(10, &["T-OPP"], false)); // 2 opponent Digimon
        g.players[1].battle.push(inst(11, &["T-OPP"], false));
        let mem_before = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut decision_steps = 0;
        while r == StepResult::AwaitDecision {
            decision_steps += 1;
            assert!(decision_steps <= 32, "decision loop did not advance");
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { options, .. } => {
                    let idx = options.iter().position(|c| c == "T-P5").unwrap();
                    e.answer_choice(Answer::Indices(vec![idx]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // trash: 1 pre-existing (T-P5) + 4 milled − 1 (T-P5 played out) = 4.
        assert_eq!(
            c.players[0].trash.len(),
            4,
            "4 cards milled (2 opp Digimon × 2)"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-P5".to_string()]),
            "the purple Lv.5 was played from trash for free"
        );
        // net memory = start − digivolve cost 3 (the trash PLAY itself is free, adds nothing).
        assert_eq!(
            c.memory,
            mem_before - 3,
            "the trash play was free (only the digivolve cost paid)"
        );
    }

    // [When Digivolving]: only 1 opp Digimon → mill 2 → below the 4-trash threshold → no play.
    #[test]
    fn digivolving_below_four_no_play() {
        let reg = Registry::new(vec![&CARD, &BASE5, &PURPLE5, &FILLER, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 12;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-BASE5"], false));
        g.players[0].hand = vec!["BT8-111".into()];
        g.players[0].trash = vec!["T-P5".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3]; // draw + 2 mill
        g.players[1].battle.push(inst(10, &["T-OPP"], false)); // only 1 opp Digimon
        let mut e = Engine::new(g, &reg);
        // No gate should appear (milled 2 < 4) — resolves straight through.
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut decision_steps = 0;
        while r == StepResult::AwaitDecision {
            decision_steps += 1;
            assert!(decision_steps <= 32, "decision loop did not advance");
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // trash: 1 pre-existing (T-P5) + 2 milled (1 opp Digimon × 2) = 3 (below the 4-trash threshold).
        assert_eq!(
            c.players[0].trash.len(),
            3,
            "2 milled on top of the pre-existing T-P5"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-P5"),
            "no play — Lv.5 stayed in trash"
        );
    }

    // [When Attacking]: 20 cards in trash → 2 ticks → mill 6 of opp deck + this Digimon +6000 (Q1793).
    #[test]
    fn attacking_mills_opponent_and_buffs_per_ten() {
        let reg = Registry::new(vec![&CARD, &FILLER, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 3;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT8-111"], false)); // the attacker
        g.players[0].trash = (0..20).map(|i| format!("J{i}")).map(Into::into).collect(); // 20 → 2 ticks
        g.players[1].battle.push(inst(10, &["T-OPP"], true)); // a suspended target to attack
        g.players[1].deck = (0..10).map(|i| format!("D{i}")).map(Into::into).collect();
        let opp_deck_before = g.players[1].deck.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut saw_buff = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            opp_deck_before - c.players[1].deck.len(),
            6,
            "milled 6 of the opponent's deck (2 ticks × 3)"
        );
        // The attacker survived the 1000-DP target; verify its +6000 buff (11000 + 6000 = 17000).
        if let Some(me) = c.players[0].battle.iter().find(|i| i.iid == 1) {
            saw_buff = crate::effective_dp(c, &reg, me.iid) >= 17000;
        }
        assert!(
            saw_buff,
            "this Digimon got +6000 DP for the turn (2 ticks × 3000)"
        );
    }

    // [When Attacking]: fewer than 10 in trash → 0 ticks → no mill, no buff.
    #[test]
    fn attacking_below_ten_does_nothing() {
        let reg = Registry::new(vec![&CARD, &FILLER, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 3;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT8-111"], false));
        g.players[0].trash = (0..9).map(|i| format!("J{i}")).map(Into::into).collect(); // 9 → 0 ticks
        g.players[1].battle.push(inst(10, &["T-OPP"], true));
        g.players[1].deck = (0..10).map(|i| format!("D{i}")).map(Into::into).collect();
        let opp_deck_before = g.players[1].deck.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[1].deck.len(),
            opp_deck_before,
            "no opponent mill (0 ticks)"
        );
    }

    // §15-1-6 (A−) / Q749 (A): "if you trash 4 or more cards with this effect" counts what really
    // left the deck, and the play pool is the trash as it then stands — not the deck cards the mill
    // is about to take. With the mill unapplied nothing has been trashed, so no play is offered.
    #[test]
    fn the_play_pool_is_the_trash_not_the_deck_about_to_be_milled() {
        let reg = Registry::new(vec![&CARD, &PURPLE5, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.players[1].battle.push(inst(10, &["T-OPP"], false));
        g.players[1].battle.push(inst(11, &["T-OPP"], false)); // 2 opp Digimon → mill 4
        g.players[0].trash = vec![];
        g.players[0].deck = vec!["T-P5".into(); 4]; // 4 playable targets, still in the deck
        let answers: [Answer; 0] = [];
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("BT8-111".into()),
            0,
            crate::LiveEvent::Digivolved {
                iid: 1,
                dna: false,
                from_trash: false,
                by_effect: false,
                levels: None,

                source_was_digimon: false,
            },
            When::WhenDigivolving,
            None,
            None,
            None,
            &answers,
            0,
        );
        let crate::OutcomeData::ThenSequence { ops, then } =
            when_digivolving(&ctx).expect("no pause")
        else {
            panic!("expected the two-step mill-then-play shape");
        };
        assert!(matches!(
            ops.as_slice(),
            [crate::OpData::TrashTopDeck { player: 0, n: 4 }]
        ));
        assert!(
            matches!(
                then(
                    &ctx,
                    &crate::AppliedData::test_from_reports(vec![crate::OpReportData::Took])
                )
                .expect("no pause"),
                crate::OutcomeData::Nothing
            ),
            "cards still in the deck are neither trashed nor playable"
        );
    }

    // Synthetic replacement control; BT8-111 itself only owns the actual-trash threshold.
    #[test]
    fn four_declared_with_one_redirected_is_three_trashed_and_never_offers_play() {
        static REDIRECT: CardDef = CardDef {
            number: "T-BT8-111-REDIRECT",
            name: "Synthetic deck redirect",
            card_type: CardType::Tamer,
            effects: &[Effect::new(
                When::WouldTrashDeck,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        let crate::LiveEvent::WouldTrashDeck { batch, .. } = &ctx.event else {
                            return Ok(crate::OutcomeData::Nothing);
                        };
                        Ok(crate::OutcomeData::replace(crate::ReplaceData::DeckTrash {
                            cards: batch.cards().first().cloned().into_iter().collect(),
                            destination: DeckTrashDestination::Hand,
                        }))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &BASE5, &PURPLE5, &FILLER, &OPP, &REDIRECT]);
        for redirected in [false, true] {
            let mut game = Game::new();
            game.phase = Phase::Main;
            game.turn_count = 3;
            game.memory = 10;
            game.next_iid = 30;
            game.players[0].battle.push(inst(1, &[BASE5.number], false));
            if redirected {
                game.players[0]
                    .battle
                    .push(inst(2, &[REDIRECT.number], false));
            }
            game.players[0].hand = vec![CARD.number.into()];
            game.players[0].trash = vec![PURPLE5.number.into()];
            game.players[0].deck = vec![FILLER.number.into(); 6]; // Draw, four declared, reserve.
            game.players[1].battle.push(inst(10, &[OPP.number], false));
            game.players[1].battle.push(inst(11, &[OPP.number], false));
            let mut engine = Engine::new(game, &reg);
            let mut result = engine.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            });
            let mut saw_play = false;
            for _ in 0..12 {
                if result != StepResult::AwaitDecision {
                    break;
                }
                let decision = engine.decision().unwrap().clone();
                let answer = match decision.kind.selection_kind() {
                    DecisionKind::ChooseCards { options, .. } => {
                        saw_play = true;
                        Answer::Indices(vec![
                            options.iter().position(|c| c == PURPLE5.number).unwrap(),
                        ])
                    }
                    DecisionKind::YesNo | DecisionKind::Confirm => Answer::Bool(true),
                    DecisionKind::ChoosePendingEffect { options } => {
                        Answer::Number(options.len() as i32)
                    }
                    other => panic!("unexpected decision: {other:?}"),
                };
                let saved = serde_json::to_vec(&engine.snapshot()).unwrap();
                engine = Engine::restore(serde_json::from_slice(&saved).unwrap(), &reg);
                assert_eq!(engine.decision(), Some(&decision));
                result = engine.answer_choice(answer);
            }
            assert_eq!(result, StepResult::Idle);
            assert_eq!(saw_play, !redirected);
            let trashed: usize = engine
                .events()
                .iter()
                .filter_map(|event| match event {
                    ClientEvent::Moved {
                        from: Zone::DeckTop,
                        to: Zone::Trash,
                        cards,
                        ..
                    } => Some(cards.len()),
                    _ => None,
                })
                .sum();
            assert_eq!(trashed, if redirected { 3 } else { 4 });
            assert_eq!(engine.committed().players[0].deck.len(), 1);
            assert_eq!(
                engine.committed().players[0].hand.len(),
                if redirected { 2 } else { 1 }
            );
            assert_eq!(
                engine.committed().players[0]
                    .trash
                    .iter()
                    .any(|card| card == PURPLE5.number),
                redirected
            );
        }
    }
}
