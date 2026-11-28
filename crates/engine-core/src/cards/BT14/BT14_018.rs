//! BT14-018 Goldramon（ゴッドドラモン） — Digimon / Red,Yellow / Lv.6 / DP 12000 / play 12 /
//!   digivolve Red,Yellow 4 from Lv.5
//! Traits: Holy Dragon / Four Great Dragons · Form Mega · Attribute Vaccine
//! [Effect]
//!   [On Play][When Digivolving] Play 1 [Amon of Crimson Flame] (Digimon/Red/6000 DP/＜Rush＞) Token
//!     and 1 [Umon of Blue Thunder] (Digimon/Yellow/6000 DP/＜Blocker＞) Token.
//!   [All Turns] When this Digimon would digivolve or leave the battle area, delete all of your
//!     [Amon of Crimson Flame] and [Umon of Blue Thunder]. If this effect deletes, ＜Recovery +1
//!     (Deck)＞.
//! [Inherited] (none)
//! [Security] (none)
//! Q&A: Q2385/Q2386 — the tokens are Digimon-type tokens with NO play cost / level (untargetable by
//!   cost/level filters). Q2387 — the [All Turns] effect activates and deletes even if you have only
//!   ONE of the two token kinds. Q2388 — no matter how many tokens are deleted at once, ＜Recovery +1＞
//!   activates only ONCE. Q2389 — "would leave the battle area" = placed in trash / returned to
//!   hand-deck / placed in security / moved to breeding / placed under another card.
//!
//! - effect[3] `[All Turns]` the "would DIGIVOLVE" half: the event must name this Digimon.
//!   Other friendly WouldDigivolve responders share the window, so the box declares its own
//!   subject condition. The cleanup does not prevent the digivolution.

use crate::card_query::catalog::bt14_018 as query;
use crate::cards::prelude::*;

/// The two token registry keys this card creates / cleans up.
const AMON: &str = "BT14-AmonOfCrimsonFlame";
const UMON: &str = "BT14-UmonOfBlueThunder";

fn create_tokens(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![
        Op::CreateToken {
            player: ctx.controller,
            token: AMON.to_string(),
            count: 1,
        },
        Op::CreateToken {
            player: ctx.controller,
            token: UMON.to_string(),
            count: 1,
        },
    ]))
}

/// Shared cleanup: delete ALL of the controller's Amon/Umon tokens; if any was actually deleted,
/// ＜Recovery +1 (Deck)＞ ONCE (Q2388). Returns `Outcome::Nothing` when there are no tokens.
fn delete_tokens_then_recover(ctx: &Ctx) -> RunResult {
    let me = ctx.self_iid.clone();
    // "all of YOUR [Amon]/[Umon]" — the controller's field tokens named Amon/Umon (exclude self
    // defensively; Goldramon is never a token, but keep the exclude consistent).
    let tokens: Vec<Iid> = ctx
        .all_digimons(Filter::your_digimon().exclude(me))
        .into_iter()
        .filter(|iid| {
            ctx.matches_name(iid, &query::PRINTED_1) || ctx.matches_name(iid, &query::PRINTED_2)
        })
        .collect();
    if tokens.is_empty() {
        return Ok(Outcome::Nothing); // nothing to delete → no ＜Recovery＞ (Q2388: only "if it deletes")
    }
    let ops = Simultaneous::Delete { targets: tokens }.into_ops();
    Ok(Outcome::then_sequence(ops, |ctx, deleted| {
        // One actual deletion suffices even when the rest of the batch was prevented.
        Ok(if deleted.deleted_count() > 0 {
            Outcome::Sequence(vec![Op::ToSecurityFromDeck {
                player: ctx.controller,
                n: 1,
            }])
        } else {
            Outcome::Nothing
        })
    }))
}

pub static CARD: CardDef = CardDef {
    number: "BT14-018",
    name: "ゴッドドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::HOLY_DRAGON,
        crate::TypeTrait::FOUR_GREAT_DRAGONS,
    ],
    effect_texts: &[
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
                "[On Play][When Digivolving] Play 1 [Amon of Crimson Flame] (Digimon/Red/6000 DP/＜Rush＞) Token and 1 [Umon of Blue Thunder] (Digimon/Yellow/6000 DP/＜Blocker＞) Token.",
                "【登場時】【進化時】「紅炎のアモン」(デジモン・赤・DP6000・《速攻》)と「蒼雷のウモン」(デジモン・黄・DP6000・《ブロッカー》)のトークン1体ずつを登場させる。",
                "【登場時】【進化時】使「紅炎阿獸」(數碼寶貝・紅・DP6000・《速攻》)和「蒼雷吽獸」(數碼寶貝・黃・DP6000・《格擋》)的指示物各1隻登場。",
                "【登场时】【进化时】登场1只“红炎之阿兽”（数码宝贝·红色·DP6000·《速攻》）和1只“苍雷之吽兽”（数码宝贝·黄色·DP6000·《阻挡者》）的替代卡。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[2, 3],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When this Digimon would digivolve or leave the battle area, delete all of your [Amon of Crimson Flame] and [Umon of Blue Thunder]. If this effect deletes, ＜Recovery +1 (Deck)＞.",
                "【お互いのターン】このデジモンが進化するときか、バトルエリアを離れるとき、自分の「紅炎のアモン」と「蒼雷のウモン」全てを消滅させる。この効果で消滅したなら、≪リカバリー+1《デッキ》≫。",
                "【雙方回合】此數碼寶貝進化時、或離開戰鬥區時，消滅我方全數「紅炎阿獸」和「蒼雷吽獸」。若以此效果消滅「紅炎阿獸」和「蒼雷吽獸」，《復活+1《卡組》》。",
                "【双方的回合】当此数码宝贝将要进化时，或将要离开战斗区时，消灭我方所有的“红炎之阿兽”和“苍雷之吽兽”。若通过此效果完成了消灭，则《恢复+1〈卡组〉》。",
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
                run: |ctx| create_tokens(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| create_tokens(ctx),
            },
        ),
        // "would LEAVE the battle area" half (Q2389): fires on every leave kind, runs the cleanup.
        Effect::new(
            When::WouldLeaveSelf,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| delete_tokens_then_recover(ctx),
            },
        ),
        // "This Digimon would digivolve" refers to the event's subject, not any friendly source.
        Effect::new(
            When::WouldDigivolve,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtActivation(
                    |ctx| matches!(ctx.event.clone(), Event::WouldDigivolve { iid, .. } if ctx.self_iid.clone() == Some(iid.clone())),
                )),
                run: |ctx| delete_tokens_then_recover(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC5: CardDef = CardDef {
        number: "T-SRC5",
        name: "Src5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red, Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(4),
            cost: 0,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };

    // A Lv.7 card that digivolves FROM a Lv.6 Red/Yellow Digimon at cost 0 — to drive a digivolve
    // ONTO Goldramon (the G5 "would digivolve" half).
    static LV7: CardDef = CardDef {
        number: "T-LV7",
        name: "Lv7mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red, Color::Yellow],
        level: CardNumber::new(7),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(15),
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(6),
            cost: 0,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn reg() -> Registry {
        Registry::new(vec![
            &CARD,
            &SRC5,
            &LV7,
            &crate::cards::card_bt14_amonofcrimsonflame::CARD,
            &crate::cards::card_bt14_umonofbluethunder::CARD,
        ])
    }

    // [On Play]: create 1 Amon + 1 Umon token.
    #[test]
    fn on_play_creates_two_tokens() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT14-018".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        let names: Vec<&str> = c.players[0]
            .battle
            .iter()
            .filter_map(|i| i.stack_top().map(String::as_str))
            .collect();
        assert!(
            names.contains(&"BT14-AmonOfCrimsonFlame"),
            "Amon token created"
        );
        assert!(
            names.contains(&"BT14-UmonOfBlueThunder"),
            "Umon token created"
        );
    }

    // effects[1] [When Digivolving]: digivolving INTO Goldramon shares the create_tokens body.
    #[test]
    fn when_digivolving_creates_two_tokens() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-SRC5"]));
        g.players[0].hand = vec!["BT14-018".into()];
        g.players[0].deck = vec!["T-SRC5".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        let names: Vec<&str> = c.players[0]
            .battle
            .iter()
            .filter_map(|i| i.stack_top().map(String::as_str))
            .collect();
        assert!(
            names.contains(&"BT14-AmonOfCrimsonFlame"),
            "Amon token created via the [When Digivolving] box"
        );
        assert!(
            names.contains(&"BT14-UmonOfBlueThunder"),
            "Umon token created via the [When Digivolving] box"
        );
    }

    // [All Turns] WOULD LEAVE: when Goldramon is deleted, ALL its tokens are deleted and ＜Recovery +1＞
    // fires ONCE (Q2388). Drive a §17 deletion of Goldramon via 0 DP.
    #[test]
    fn would_leave_deletes_all_tokens_and_recovers_once() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        let mut goldra = inst(1, &["BT14-018"]);
        goldra.buffs_mut().push(Buff::rule(
            BuffKind::Dp(-12000),
            crate::DurationData::ThisTurn, // 0 DP → §17-1-3-1 rule deletion (a field leave)
        ));
        g.players[0].battle.push(goldra);
        g.players[0]
            .battle
            .push(inst(2, &["BT14-AmonOfCrimsonFlame"]));
        g.players[0]
            .battle
            .push(inst(3, &["BT14-UmonOfBlueThunder"]));
        g.players[0].deck = vec!["T-SRC5".into(), "T-SRC5".into()]; // for ＜Recovery +1＞
        let before_sec = g.players[0].security.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Goldramon left"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "Amon token deleted"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 3),
            "Umon token deleted"
        );
        assert_eq!(
            c.players[0].security.len(),
            before_sec + 1,
            "＜Recovery +1＞ fired exactly once for the batch (Q2388)"
        );
    }

    // No tokens present → the leave cleanup does NOT fire ＜Recovery＞ (Q2388 "if it deletes").
    #[test]
    fn would_leave_with_no_tokens_does_not_recover() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        let mut goldra = inst(1, &["BT14-018"]);
        goldra.buffs_mut().push(Buff::rule(
            BuffKind::Dp(-12000),
            crate::DurationData::ThisTurn,
        ));
        g.players[0].battle.push(goldra);
        g.players[0].deck = vec!["T-SRC5".into()];
        let before_sec = g.players[0].security.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert_eq!(
            c.players[0].security.len(),
            before_sec,
            "no tokens → no ＜Recovery＞"
        );
    }

    // G5: [All Turns] WOULD DIGIVOLVE — when Goldramon would digivolve, ALL its tokens are deleted and
    // ＜Recovery +1＞ fires ONCE (Q2387/Q2388/Q2389). The digivolve still proceeds (NOT prevented).
    #[test]
    fn would_digivolve_deletes_all_tokens_and_recovers_once() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT14-018"])); // Goldramon (Lv.6, the digivolve source)
        g.players[0]
            .battle
            .push(inst(2, &["BT14-AmonOfCrimsonFlame"]));
        g.players[0]
            .battle
            .push(inst(3, &["BT14-UmonOfBlueThunder"]));
        g.players[0].hand = vec!["T-LV7".into()]; // digivolve onto Goldramon
        g.players[0].deck = vec!["T-SRC5".into(), "T-SRC5".into()]; // for ＜Recovery +1＞ + §8-1-3 draw
        let before_sec = g.players[0].security.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        // The digivolve happened (Goldramon now carries Lv7mon on top) — NOT prevented.
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("T-LV7"),
            "Goldramon digivolved into Lv7mon (the would-digivolve did not prevent it)"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "Amon token deleted"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 3),
            "Umon token deleted"
        );
        assert_eq!(
            c.players[0].security.len(),
            before_sec + 1,
            "＜Recovery +1＞ fired exactly once for the batch (Q2388)"
        );
    }
    #[test]
    fn another_digimon_digivolving_does_not_activate_goldramon() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        // The non-subject Goldramon has a token to clean up; only its event condition stops it.
        g.players[0].battle = vec![
            inst(1, &["BT14-018"]),
            inst(2, &["T-SRC5"]),
            inst(3, &[AMON]),
        ];
        g.players[0].hand = vec!["BT14-018".into()];
        g.players[0].deck = vec!["T-SRC5".into(); 3];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 2,
            },
            &[],
        );
        let activations: Vec<_> = e
            .events()
            .iter()
            .filter_map(|event| match event {
                ClientEvent::EffectActivated { source, .. }
                    if source.card.as_deref() == Some("BT14-018") =>
                {
                    source.iid
                }
                _ => None,
            })
            .collect();
        assert_eq!(activations, vec![2]); // The new Goldramon's When Digivolving only.
        assert!(e.committed().players[0].battle.iter().any(|i| i.iid == 3));
        assert!(e.committed().players[0].security.is_empty());
    }
    // Synthetic immunity isolates actual deletion from the selected token batch.
    #[test]
    fn recovery_requires_an_actual_token_deletion_in_either_would_window() {
        for digivolve in [false, true] {
            for protect_both in [true, false] {
                let reg = reg();
                let mut g = Game::new();
                g.turn = 0;
                g.phase = if digivolve {
                    Phase::Main
                } else {
                    Phase::Breeding
                };
                g.turn_count = 4;
                g.memory = 5;
                g.next_iid = 50;
                let mut goldra = inst(1, &["BT14-018"]);
                if !digivolve {
                    goldra.buffs_mut().push(Buff::rule(
                        BuffKind::Dp(-12000),
                        crate::DurationData::ThisTurn,
                    ));
                }
                g.players[0].battle.push(goldra);
                for (iid, card) in [(2, AMON), (3, UMON)] {
                    let mut token = inst(iid, &[card]);
                    if iid == 2 || protect_both {
                        token.buffs_mut().push(Buff::rule(
                            BuffKind::Immune(Immunity::DeletionByEffects),
                            crate::DurationData::Permanent,
                        ));
                    }
                    g.players[0].battle.push(token);
                }
                g.players[0].hand = vec!["T-LV7".into()];
                g.players[0].deck = vec!["T-SRC5".into(); 3];
                let action = if digivolve {
                    Action::Digivolve {
                        player: 0,
                        hand_idx: 0,
                        target: 1,
                    }
                } else {
                    Action::AdvancePhase
                };
                let mut e = Engine::new(g, &reg);
                act_scripted(&mut e, action, &[]);
                let c = e.committed();
                assert_eq!(c.players[0].security.len(), usize::from(!protect_both));
                assert!(c.players[0].battle.iter().any(|i| i.iid == 2));
                assert_eq!(c.players[0].battle.iter().any(|i| i.iid == 3), protect_both);
                if digivolve {
                    assert_eq!(
                        c.players[0]
                            .battle
                            .iter()
                            .find(|i| i.iid == 1)
                            .and_then(|i| i.stack_top())
                            .map(String::as_str),
                        Some("T-LV7")
                    );
                } else {
                    assert!(!c.players[0].battle.iter().any(|i| i.iid == 1));
                }
            }
        }
    }
}
