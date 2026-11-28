//! EX10-049 SkullSatamon（スカルサタモン） — Digimon / Purple / Lv.5 / DP 8000 / play cost 8 / Ultimate / Virus /
//!   [Undead].
//! Digivolve: Purple Lv.4: Cost 3.
//! [Effect]
//!   ＜Blocker＞
//!   [When Digivolving] [On Deletion] If your opponent has 10 or fewer cards in their trash, trash the
//!     top 3 cards of both players' decks. Then, delete 1 of your opponent's level 3 or lower Digimon.
//!     If your opponent has 10 or more cards in their trash, add 2 to this effect's level maximum.
//!   (Rule) Trait: Has [Fallen Angel] Type.
//! [Inherited]
//!   [When Attacking] [Once Per Turn] This Digimon gains ＜Security A. +1＞ for the turn. If your
//!     opponent has 10 or fewer cards in their trash, instead trash the top 2 cards of both players'
//!     decks.
//! [Security] (none)
//! Q&A:
//!   Q5132 — "instead": the processing after "instead" REPLACES the standard processing. So the
//!     inherited box does EITHER the ＜Sec A. +1＞ grant OR (opp trash ≤10) the both-decks mill — not both.
//!   Q5395 — the "Then, delete …" part runs even when the leading "if opp ≤10" gate isn't met (each
//!     "if" is an independent gate; the delete is unconditional).
//!
//! References: §16-3.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex10_049::DELETE_PICK;

/// Shared `[When Digivolving]`/`[On Deletion]` body.
fn when_dv_or_deletion(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let opp = 1 - p;
    let opp_trash = ctx.game.trash_len(opp);
    let mut ops: Vec<Op> = Vec::new();
    // 1. "If your opponent has 10 or fewer cards in their trash, trash the top 3 of both decks."
    if opp_trash <= 10 {
        ops.push(Op::TrashTopDeck { player: p, n: 3 });
        ops.push(Op::TrashTopDeck { player: opp, n: 3 });
    }

    if ops.is_empty() {
        return then_delete_with_trash_cap(ctx);
    }
    Ok(Outcome::then_sequence(ops, |ctx, _applied| {
        then_delete_with_trash_cap(ctx)
    }))
}

fn then_delete_with_trash_cap(ctx: &Ctx) -> RunResult {
    // The level cap is read after the mill, while the delete remains unconditional (Q5395).
    let max_level = if ctx.game.trash_len(1 - ctx.controller) >= 10 {
        5u8
    } else {
        3u8
    };
    if let Some(iid) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().max_level(max_level),
        false,
        &DELETE_PICK,
    )? {
        return Ok(Outcome::Sequence(vec![Op::Delete { iid }]));
    }
    Ok(Outcome::Nothing)
}

/// Inherited `[When Attacking][Once Per Turn]`: if opp trash ≤10, INSTEAD mill both decks top 2; else
/// the carrier gains ＜Security A. +1＞ for the turn.
fn inherited_when_attacking(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let opp = 1 - p;
    let opp_trash = ctx.game.trash_len(opp);
    if opp_trash <= 10 {
        // "instead trash the top 2 cards of both players' decks" (Q5132 replaces the Sec A. grant).
        return Ok(Outcome::Sequence(vec![
            Op::TrashTopDeck { player: p, n: 2 },
            Op::TrashTopDeck { player: opp, n: 2 },
        ]));
    }
    // Default: the carrier gains ＜Security A. +1＞ for the turn.
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::GrantKeyword {
        targets: vec![me],
        keyword: Kw::SecurityAttack(1),
        duration: Duration::ThisTurn,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX10-049",
    name: "スカルサタモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::UNDEAD],
    rule_traits: &["堕天使型"],
    properties: &[Property::Blocker],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving] [On Deletion]",
                "【進化時】【消滅時】",
                "【進化時】【消滅時】",
                "【进化时】【消灭时】",
            )),
            text: PromptText::new(
                "[When Digivolving] [On Deletion] If your opponent has 10 or fewer cards in their trash, trash the top 3 cards of both players' decks. Then, delete 1 of your opponent's level 3 or lower Digimon. If your opponent has 10 or more cards in their trash, add 2 to this effect's level maximum.",
                "【進化時】【消滅時】相手のトラッシュが10枚以下なら、お互いのデッキの上から3枚破棄する。その後、Lv.3以下の相手のデジモン1体を消滅させる。相手のトラッシュが10枚以上なら、この効果のLv.上限+2。",
                "【進化時】【消滅時】若對方廢卡區的卡片10張以下，從雙方卡組最上面廢除3張卡片。之後，消滅對方1隻Lv.3以下的數碼寶貝。若對方廢卡區的卡片10張以上，此效果的Lv.上限+2。",
                "【进化时】【消灭时】若对方废弃区中的卡牌不多于10张，则丢弃双方卡组最上方的3张卡牌。此后，消灭对方1只等级不高于Lv.3的数码宝贝。若对方的废弃区中有10张或更多卡牌，则此效果的Lv.数值上限+2。",
            ),
        },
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
                "[When Attacking] [Once Per Turn] This Digimon gains ＜Security A. +1＞ for the turn. If your opponent has 10 or fewer cards in their trash, instead trash the top 2 cards of both players' decks.",
                "【アタック時】[ターンに1回]ターン終了まで、このデジモンは≪Sアタック+1≫を得る。相手のトラッシュが10枚以下なら、代わりにお互いのデッキの上から2枚破棄する。",
                "【攻擊時】［每回合1次］在回合結束前，此數碼寶貝獲得《S攻擊+1》。若對方廢卡區的卡片10張以下，則替換成從雙方卡組最上面廢除2張卡片。",
                "【攻击时】[每回合1次]直到回合结束为止，此数码宝贝获得《安防攻击+1》效果。若对方废弃区中的卡牌不多于10张，则改为丢弃双方卡组最上方的2张卡牌。",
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
                run: |ctx| when_dv_or_deletion(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_dv_or_deletion(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_when_attacking(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BASE: CardDef = CardDef {
        number: "T-BASE",
        name: "Basemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static MILL: CardDef = CardDef {
        number: "T-MILL",
        name: "Millmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FOE3: CardDef = CardDef {
        number: "T-F3",
        name: "Foe3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FOE5: CardDef = CardDef {
        number: "T-F5",
        name: "Foe5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    #[test]
    fn data_lines() {
        assert_eq!(CARD.level, 5);
        assert!(CARD.properties.contains(&Property::Blocker));
        assert_eq!(
            CARD.rule_traits,
            ["堕天使型"],
            "(Rule) Trait [Fallen Angel]"
        );
        assert_eq!(CARD.digivolve[0].cost, 3);
    }

    // [When Digivolving] opp trash ≤10: mill top 3 of both decks; then delete a Lv.3 foe (cap 3).
    #[test]
    fn dv_mills_both_and_deletes_le3() {
        let reg = Registry::new(vec![&CARD, &BASE, &MILL, &FOE3, &FOE5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 12;
        g.next_iid = 60;
        g.players[0].battle.push(inst(1, &["T-BASE"], false));
        g.players[0].hand = vec!["EX10-049".into()];
        g.players[0].deck = vec!["T-MILL".into(); 5];
        g.players[1].deck = vec!["T-MILL".into(); 5];
        g.players[1].trash = vec!["T-MILL".into(); 3]; // 3 → after +3 mill = 6 < 10 → cap stays 3
        g.players[1].battle.push(inst(10, &["T-F3"], false)); // Lv.3 → deletable at cap 3
        g.players[1].battle.push(inst(11, &["T-F5"], false)); // Lv.5 → NOT deletable at cap 3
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
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&10) && !options.contains(&11),
                        "cap 3 excludes the Lv.5"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        // The normal digivolve draws 1 (§8-1-3) before the effect mills 3 → own deck 5 − 1 − 3 = 1.
        assert_eq!(
            c.players[0].deck.len(),
            1,
            "own deck: digivolve draw 1 + mill 3"
        );
        assert_eq!(c.players[1].deck.len(), 2, "opponent deck milled by 3");
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the Lv.3 foe was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the Lv.5 foe survives cap 3"
        );
    }

    // box #1 [On Deletion] (real drive): SkullSatamon is deleted → the same body runs (mill 3 off
    // both decks, then delete a Lv.3 foe).
    #[test]
    fn on_deletion_real_mills_both_and_deletes_le3() {
        // A p0 Digimon whose [Main] deletes iid 1 — the deletion source.
        static KILLER: CardDef = CardDef {
            number: "T-KILL",
            name: "Killermon",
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
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                            iid: ctx.game.test_reference(1),
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &KILLER, &MILL, &FOE3, &FOE5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.next_iid = 60;
        g.players[0].battle.push(inst(1, &["EX10-049"], false));
        g.players[0].battle.push(inst(2, &["T-KILL"], false));
        g.players[0].deck = vec!["T-MILL".into(); 5];
        g.players[1].deck = vec!["T-MILL".into(); 5];
        g.players[1].trash = vec!["T-MILL".into(); 3]; // 3 → after +3 mill = 6 < 10 → cap stays 3
        g.players[1].battle.push(inst(10, &["T-F3"], false)); // Lv.3 → deletable at cap 3
        g.players[1].battle.push(inst(11, &["T-F5"], false)); // Lv.5 → NOT deletable at cap 3
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::ActivateMain { iid: 2 },
            &[Answer::Iids(vec![10])],
        );
        let c = e.committed();
        assert_eq!(c.players[0].deck.len(), 2, "own deck milled by 3");
        assert_eq!(c.players[1].deck.len(), 2, "opponent deck milled by 3");
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the Lv.3 foe was deleted by [On Deletion]"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the Lv.5 foe survives cap 3"
        );
    }

    // Opponent trash 8 → the mill reaches 11, so the fresh delete cap is 5.
    #[test]
    fn cap_raised_to_five_after_mill_reaches_eleven() {
        let reg = Registry::new(vec![&CARD, &BASE, &FOE5, &MILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 12;
        g.next_iid = 60;
        g.players[0].battle.push(inst(1, &["T-BASE"], false));
        g.players[0].hand = vec!["EX10-049".into()];
        g.players[0].deck = vec!["T-MILL".into(); 5];
        g.players[1].deck = vec!["T-MILL".into(); 5];
        g.players[1].trash = vec!["T-MILL".into(); 8];
        g.players[1].battle.push(inst(11, &["T-F5"], false));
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
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(e.game().players[1].trash.len(), 11, "mill resolved first");
                    assert!(
                        options.contains(&11),
                        "Lv.5 joins the fresh cap-5 candidates"
                    );
                    e.answer_choice(Answer::Iids(vec![11]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(c.players[1].deck.len(), 2, "opponent deck milled by 3");
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "the Lv.5 foe was deleted (cap 5)"
        );
    }

    // Inherited [When Attacking], opp trash ≤10: INSTEAD mill top 2 of both decks (no Sec A. grant).
    #[test]
    fn inherited_mills_both_when_opp_low() {
        let reg = Registry::new(vec![&CARD, &TOP, &MILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        g.players[0]
            .battle
            .push(inst(1, &["EX10-049", "T-TOP"], false));
        g.players[0].deck = vec!["T-MILL".into(); 4];
        g.players[1].deck = vec!["T-MILL".into(); 4];
        g.players[1].trash = vec!["T-MILL".into(); 2]; // ≤10 → mill instead of Sec A.
        g.players[1].security = vec!["T-MILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert_eq!(c.players[0].deck.len(), 2, "own deck milled by 2 (instead)");
        assert_eq!(
            c.players[1].deck.len(),
            2,
            "opponent deck milled by 2 (instead)"
        );
    }

    // Inherited [When Attacking], opp trash >10: the carrier gains ＜Security A. +1＞ (pure run).
    #[test]
    fn inherited_grants_sec_a_when_opp_high() {
        let reg = Registry::new(vec![&CARD, &TOP]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 30;
        g.players[0]
            .battle
            .push(inst(1, &["EX10-049", "T-TOP"], false));
        g.players[1].trash = vec!["T-TOP".into(); 11]; // >10 → default Sec A. grant
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX10-049".into()),
            0,
            crate::LiveEvent::Attacking {
                iid: 1,
                target: crate::AttackTargetData::Player,

                facts: None,
            },
            When::WhenAttacking,
            None,
            None,
            None,
            &[],
            0,
        );
        match inherited_when_attacking(&ctx).expect("no pause") {
            crate::OutcomeData::Sequence(ops) => assert!(
                ops.iter().any(|o| matches!(
                    o,
                    crate::OpData::GrantKeyword { targets, keyword: Kw::SecurityAttack(1), .. } if targets == &[ctx.game.test_reference(1)]
                )),
                "grants ＜Security A. +1＞ to the carrier, got {ops:?}"
            ),
            other => panic!("expected ops, got {other:?}"),
        }
    }
}
