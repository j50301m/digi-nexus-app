//! EX10-050 Baalmon（バアルモン） — Digimon / Purple·Black / Lv.5 / DP 7000 / play cost 7 / Ultimate / Free /
//!   [Wizard]/[Bagra Army].
//! Digivolve: Purple/Black Lv.4: Cost 4 (§4-24 two single-colour OR lines).
//!   [Special Digivolution Condition] [Digivolve] Lv.4 w/[Wizard] trait: Cost 3.
//! [Effect]
//!   [On Play] [When Digivolving] Trash the top 3 cards of your deck. Then, if you have 5 or more cards
//!     in your trash, this Digimon gains ＜Reboot＞ and ＜Blocker＞ until your opponent's turn ends.
//!   [On Deletion] If you have 10 or more cards in your trash, you may play 1 [Beelzemon] from your
//!     trash without paying the cost.
//! [Inherited]
//!   [All Turns] For every 10 cards in your trash, this Digimon gets +1000 DP.
//! [Security] (none)
//!
//! Q&A references: Q5133.

use crate::card_query::catalog::ex10_050 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex10_050::PLAY_BEELZEMON_GATE;

/// "[Beelzemon]" in name (alias-aware) — the [On Deletion] play target.
fn is_beelzemon(d: LiveCard<'_>) -> bool {
    query::NAME_EXACT_BEELZEMON.matches(&d)
}

/// `[On Play]`/`[When Digivolving]` shared body: trash the top 3 of your deck; then if trash ≥5, gain
/// ＜Reboot＞ + ＜Blocker＞ until the opponent's turn ends.
fn on_play_when_dv(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::then_sequence(
        vec![Op::TrashTopDeck { player: p, n: 3 }],
        move |ctx, _applied| {
            // The threshold is read after the mill, even when the deck was empty.
            if ctx.game.trash_len(p) >= 5
                && let Some(me) = ctx.self_iid.clone()
            {
                return Ok(Outcome::Sequence(vec![
                    Op::GrantKeyword {
                        targets: vec![me.clone()],
                        keyword: Kw::Reboot,
                        duration: until_their_turn_end(ctx),
                    },
                    Op::GrantKeyword {
                        targets: vec![me],
                        keyword: Kw::Blocker,
                        duration: until_their_turn_end(ctx),
                    },
                ]));
            }
            Ok(Outcome::Nothing)
        },
    ))
}

/// `[On Deletion]`: if trash ≥10, you may play 1 [Beelzemon] from your trash free.
fn on_deletion(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    // Q5133: the deleted stack is already in the trash when this pending reactor resolves.
    if ctx.game.trash_len(p) < 10 {
        return Ok(Outcome::Nothing);
    }
    play_one_card_from_zones_gated(ctx, &[Zone::Trash], is_beelzemon, &PLAY_BEELZEMON_GATE)
}
pub static CARD: CardDef = CardDef {
    number: "EX10-050",
    name: "バアルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Black],
    attribute: Attribute::Free,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        // §4-24: the printed Purple/Black Lv.4 line = two single-colour OR lines.
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.4 w/[Wizard] trait: Cost 3 (no colour gate).
        DigivolveReq {
            level: Some(4),
            cost: 3,
            traits: &["魔人型"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::WIZARD, crate::TypeTrait::BAGRA_ARMY],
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
                "[On Play] [When Digivolving] Trash the top 3 cards of your deck. Then, if you have 5 or more cards in your trash, this Digimon gains ＜Reboot＞ and ＜Blocker＞ until your opponent's turn ends.",
                "【登場時】【進化時】自分のデッキの上から3枚破棄する。その後、自分のトラッシュが5枚以上なら、相手のターン終了まで、このデジモンは≪再起動≫と≪ブロッカー≫を得る。",
                "【登場時】【進化時】從我方卡組最上面廢除3張卡片。之後，若我方廢卡區的卡片5張以上，在對方回合結束前，此數碼寶貝獲得《再起動》和《格擋》。",
                "【登场时】【进化时】丢弃我方卡组最上方的3张卡牌。此后，若我方的废弃区中有5张或更多卡牌，则直到对方的回合结束为止，此数码宝贝获得《重启》和《阻挡者》效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] If you have 10 or more cards in your trash, you may play 1 [Beelzemon] from your trash without paying the cost.",
                "【消滅時】自分のトラッシュが10枚以上なら、自分のトラッシュから、「ベルゼブモン」1枚をコストを支払わずに登場できる。",
                "【消滅時】若我方廢卡區的卡片10張以上，從我方廢卡區中，1張「墮天地獄獸」不需耗費消耗值即可登場。",
                "【消灭时】若我方的废弃区中有10张或更多卡牌，则可以从我方的废弃区中，不支付费用登场1张“别西卜兽”。",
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
                run: |ctx| on_play_when_dv(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_when_dv(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Counted {
            count: |pctx| pctx.trash_count(pctx.controller).tens().nonzero(),
            grants: &[CountedModifier::Dp(1000)],
        },
    }],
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
        traits: &[crate::TypeTrait::WIZARD],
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
    static BEELZEMON: CardDef = CardDef {
        number: "T-BEEL",
        name: "ベルゼブモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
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

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn data_lines() {
        assert_eq!(CARD.level, 5);
        assert_eq!(CARD.attribute.as_trait(), ["フリー"]);
        assert!(
            CARD.traits
                .iter()
                .copied()
                .map(crate::TypeTrait::as_str)
                .collect::<Vec<_>>()
                .contains(&"魔人型")
        );
        assert!(
            CARD.traits
                .iter()
                .copied()
                .map(crate::TypeTrait::as_str)
                .collect::<Vec<_>>()
                .contains(&"バグラ軍")
        );
        // §4-24 two OR lines + the SDC [Wizard] line.
        assert_eq!(CARD.digivolve.len(), 3);
        assert!(
            CARD.digivolve
                .iter()
                .any(|d| d.traits == ["魔人型"] && d.cost == 3)
        );
    }

    // [When Digivolving]: trash top 3; with 3 already in trash → 6 ≥ 5 → gains ＜Reboot＞ + ＜Blocker＞.
    #[test]
    fn dv_mills_three_and_grants_reboot_blocker_at_five() {
        let reg = Registry::new(vec![&CARD, &BASE, &MILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 12;
        g.next_iid = 60;
        g.players[0].battle.push(inst(1, &["T-BASE"]));
        g.players[0].hand = vec!["EX10-050".into()];
        g.players[0].deck = vec!["T-MILL".into(); 5];
        g.players[0].trash = vec!["T-MILL".into(); 3]; // 3 + 3 = 6 ≥ 5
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
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(c.players[0].trash.len() >= 6, "top 3 milled");
        assert!(
            crate::has_keyword(c, &reg, 1, Property::Reboot),
            "gained ＜Reboot＞"
        );
        assert!(
            crate::has_keyword(c, &reg, 1, Property::Blocker),
            "gained ＜Blocker＞"
        );
    }

    // A p0 Digimon whose [Main] deletes iid 1 — the deletion source for box #2.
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

    // box #0 [On Play] (real drive): playing Baalmon mills 3 and, at ≥5 trash, grants itself
    // ＜Reboot＞ + ＜Blocker＞.
    #[test]
    fn on_play_real_mills_three_and_grants_reboot_blocker() {
        let reg = Registry::new(vec![&CARD, &MILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 12;
        g.next_iid = 60;
        g.players[0].hand = vec!["EX10-050".into()];
        g.players[0].deck = vec!["T-MILL".into(); 5];
        g.players[0].trash = vec!["T-MILL".into(); 3]; // 3 + 3 = 6 ≥ 5
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::PlayFromHand { player: 0, idx: 0 }, &[]);
        let c = e.committed();
        assert_eq!(c.players[0].deck.len(), 2, "top 3 of the deck were trashed");
        assert_eq!(c.players[0].trash.len(), 6);
        assert!(
            crate::has_keyword(c, &reg, 60, Property::Reboot),
            "the played Baalmon gained ＜Reboot＞"
        );
        assert!(crate::has_keyword(c, &reg, 60, Property::Blocker));
    }

    // box #2 [On Deletion] (real drive): with ≥10 in the trash, the gate offers the free
    // [Beelzemon] play out of the trash.
    #[test]
    fn on_deletion_real_plays_beelzemon_at_ten_trash() {
        let reg = Registry::new(vec![&CARD, &BEELZEMON, &MILL, &KILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 0; // the play is free — memory must not move
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX10-050"]));
        g.players[0].battle.push(inst(2, &["T-KILL"]));
        // The Beelzemon + 9 filler in the trash (10 total → gate open).
        let mut trash = vec!["T-BEEL".to_string()];
        trash.extend(std::iter::repeat_n("T-MILL".to_string(), 9));
        g.players[0].trash = (trash).into_iter().map(Into::into).collect();
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::ActivateMain { iid: 2 },
            &[Answer::Optional(Some(Box::new(Answer::Indices(vec![0]))))],
        );
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Baalmon was deleted"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-BEEL")),
            "[Beelzemon] was played out of the trash"
        );
        assert!(!c.players[0].trash.iter().any(|x| x == "T-BEEL"));
        assert_eq!(c.memory, 0, "played without paying the cost");
    }

    // Below 5 trash after the mill → no keyword grant.
    #[test]
    fn dv_no_grant_below_five() {
        let reg = Registry::new(vec![&CARD, &BASE, &MILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 12;
        g.next_iid = 60;
        g.players[0].battle.push(inst(1, &["T-BASE"]));
        g.players[0].hand = vec!["EX10-050".into()];
        g.players[0].deck = vec!["T-MILL".into(); 5];
        g.players[0].trash = Vec::new(); // 0 + 3 = 3 < 5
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
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !crate::has_keyword(c, &reg, 1, Property::Reboot),
            "no ＜Reboot＞ below 5 trash"
        );
    }

    // [On Deletion] with ≥10 trash: play 1 [Beelzemon] from trash for free (pure run).
    #[test]
    fn on_deletion_plays_beelzemon_at_ten_trash() {
        let reg = Registry::new(vec![&CARD, &BEELZEMON]);
        let answers = [Answer::Optional(Some(Box::new(Answer::Indices(vec![0]))))];
        let mut g = Game::new();
        g.turn = 1;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX10-050"]));
        // The Beelzemon + 9 filler in the trash (10 total → gate open).
        let mut trash = vec!["T-BEEL".to_string()];
        trash.extend(std::iter::repeat_n("T-MILL".to_string(), 9));
        g.players[0].trash = (trash).into_iter().map(Into::into).collect();
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX10-050".into()),
            0,
            crate::LiveEvent::Deleted {
                members: vec![crate::DeletionData {
                    battle_opponent: None,
                    iid: 1,
                    top: "EX10-050".into(),
                    owner: 0,
                    cause: Cause::Effect,
                    had_digivolution: false,
                    digivolution_cards: Vec::new(),

                    facts: None,
                    by: None,
                }],
            },
            When::OnDeletion,
            None,
            None,
            None,
            &answers,
            0,
        ))
        .test_activation();
        match on_deletion(&ctx).expect("no pause") {
            crate::OutcomeData::Sequence(ops) => assert!(
                ops.iter().any(|o| matches!(
                    o,
                    crate::OpData::PlayCardFromZone {
                        payment: Payment::WithoutPaying,
                        zone: Zone::Trash,
                        ..
                    }
                )),
                "plays [Beelzemon] from trash for free, got {ops:?}"
            ),
            other => panic!("expected ops, got {other:?}"),
        }
    }

    // [On Deletion] with <10 trash: the gate is closed — nothing happens.
    #[test]
    fn on_deletion_no_play_below_ten() {
        let reg = Registry::new(vec![&CARD, &BEELZEMON]);
        let mut g = Game::new();
        g.turn = 1;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX10-050"]));
        g.players[0].trash = vec!["T-BEEL".into()]; // only 1 in trash
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX10-050".into()),
            0,
            crate::LiveEvent::Deleted {
                members: vec![crate::DeletionData {
                    battle_opponent: None,
                    iid: 1,
                    top: "EX10-050".into(),
                    owner: 0,
                    cause: Cause::Effect,
                    had_digivolution: false,
                    digivolution_cards: Vec::new(),

                    facts: None,
                    by: None,
                }],
            },
            When::OnDeletion,
            None,
            None,
            None,
            &[],
            0,
        ))
        .test_activation();
        assert!(matches!(
            on_deletion(&ctx).expect("no pause"),
            crate::OutcomeData::Nothing
        ));
    }

    // Inherited [All Turns]: +1000 DP per 10 cards in your trash.
    #[test]
    fn inherited_dp_scales_with_trash() {
        let reg = Registry::new(vec![&CARD, &TOP, &MILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 30;
        // Baalmon under a Lv.6 top (base DP 11000) → its inherited [All Turns] DP buff applies.
        g.players[0].battle.push(inst(1, &["EX10-050", "T-TOP"]));
        // 0 trash → no bonus.
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 11000);
        assert_eq!(crate::effective_dp(&g, &reg, 1), 11000);
        // 20 trash → +2000.
        g.players[0].trash = std::iter::repeat_n("T-MILL".to_string(), 20)
            .map(Into::into)
            .collect();
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 13000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            13000,
            "+1000 per 10 trash (20 → +2000)"
        );
    }
    #[test]
    fn security_played_baalmon_keywords_end_this_opponent_turn() {
        use crate::card_deadline_test_support as witness;
        let registry = Registry::new(crate::cards::all_cards());
        for owner in [0, 1] {
            let mut game = witness::kaiser_game(owner, "EX10-050", "BT2-065");
            game.players[owner].battle[0].suspended = true;
            game.players[owner].trash = vec!["ST1-03".into(); 2];
            let mut engine = Engine::new(game, &registry);
            assert_eq!(
                witness::kaiser_play(&mut engine, &registry),
                StepResult::Idle
            );
            assert!(engine.game().players[owner].trash.len() >= 5);
            for keyword in [Property::Reboot, Property::Blocker] {
                assert!(crate::has_keyword(engine.game(), &registry, 100, keyword));
            }
            assert_eq!(
                witness::act(&mut engine, &registry, Action::Pass),
                StepResult::Idle
            );
            for keyword in [Property::Reboot, Property::Blocker] {
                assert!(
                    !crate::has_keyword(engine.game(), &registry, 100, keyword),
                    "the granted keyword ends with the current opponent turn"
                );
            }
        }
    }
    #[test]
    fn own_play_keyword_control_remains_through_the_upcoming_opponent_turn() {
        use crate::card_deadline_test_support as witness;
        let registry = Registry::new(crate::cards::all_cards());
        for owner in [0, 1] {
            let mut game = witness::game(owner);
            game.memory = if owner == 0 { 10 } else { -10 };
            game.players[owner].hand = vec!["EX10-050".into()];
            game.players[owner].trash = vec!["ST1-03".into(); 2];
            let mut engine = Engine::new(game, &registry);
            assert_eq!(
                witness::act(
                    &mut engine,
                    &registry,
                    Action::PlayFromHand {
                        player: owner,
                        idx: 0
                    }
                ),
                StepResult::Idle
            );
            for keyword in [Property::Reboot, Property::Blocker] {
                assert!(crate::has_keyword(engine.game(), &registry, 100, keyword));
            }
            assert_eq!(
                witness::act(&mut engine, &registry, Action::Pass),
                StepResult::Idle
            );
            for keyword in [Property::Reboot, Property::Blocker] {
                assert!(crate::has_keyword(engine.game(), &registry, 100, keyword));
            }
            assert_eq!(
                witness::act(&mut engine, &registry, Action::Pass),
                StepResult::Idle
            );
            for keyword in [Property::Reboot, Property::Blocker] {
                assert!(!crate::has_keyword(engine.game(), &registry, 100, keyword));
            }
        }
    }
}
