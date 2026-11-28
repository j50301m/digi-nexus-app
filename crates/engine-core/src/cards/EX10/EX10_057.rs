//! EX10-057 Piedmon（ピエモン） — Digimon / Purple / Lv.6 / DP 11000 / play cost 11 / Mega / Virus /
//!   [Wizard]/[Dark Masters].
//! Digivolve: (none printed — a Lv.6 with no digivolve line; played from hand or via the {Hand}[Main]).
//! [Effect]
//!   {Hand} [Main] If you don't have any Digimon other than Digimon with [Dark Masters] in their
//!     texts, you may play this card with the play cost reduced by 5. At turn end, delete the Digimon
//!     this effect played.
//!   [On Play] [When Attacking] Delete 1 of your opponent's unsuspended Digimon.
//!   [All Turns] This Digimon can only digivolve into [Apocalymon].
//!   [On Deletion] If you have no purple face-up security cards, place this Digimon face up as the
//!     bottom security card.
//! [Inherited] (none)   [Security] (none)
//!
//! References: Q5137, Q5149, Q5150-Q5153, Q5154, Q5156, Q5739, Q5740, Q6513, §7-1-3.

use crate::card_query::catalog::ex10_057 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex10_057::DELETE_UNSUSP_PICK;

/// "Digimon with [Dark Masters] in their texts" — the [Dark Masters] trait (Q5149 flagged).
fn is_dark_masters(d: &FieldCard<'_>) -> bool {
    d.is_digimon() && crate::card_query::catalog::ex10_057::DARK_MASTERS_TEXT.matches(d)
}

/// `{Hand}[Main]` legality gate (Q5154): the controller has NO battle Digimon that is NOT a
/// [Dark Masters]-text Digimon (an empty board passes).
fn no_non_dark_masters_digimon(ctx: &Ctx) -> bool {
    let p = ctx.controller;
    {
        ctx.game.battle(p).all(|i| {
            top_card_def(ctx.game, ctx.registry, i.iid())
                .is_none_or(|d| !d.is_digimon() || is_dark_masters(&d))
        })
    }
}

/// `{Hand}[Main]`: play THIS hand copy at cost -5, then schedule it for end-of-turn deletion.
fn hand_main_play(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let Some(hand_idx) = ctx.activating_hand_idx() else {
        return Ok(Outcome::Nothing);
    };
    // "the Digimon this effect played" is read off the post-op board (`applied.played`),
    // never forecast: a blocked play (a §15-1-3 lock, BT14-017's DP threshold) leaves `next_iid` for
    // the next card that really enters, and the end-of-turn delete would take it instead.
    Ok(Outcome::then_sequence(
        vec![Op::PlayCardFromZone {
            player: p,
            zone: Zone::Hand,
            index: hand_idx,
            payment: Payment::PrintedCost { discount: 5 },
            trigger_on_play: true,
            then_grant: None,
            enters_suspended: false,
        }],
        |_ctx, applied| {
            let Some(played_iid) = applied.played().first().cloned() else {
                return Ok(Outcome::Nothing); // blocked play — nothing was played, nothing is deleted
            };
            // "At turn end, delete the Digimon this effect played" (Q5739/Q5740 — the immediate
            // handover).
            Ok(Outcome::Sequence(vec![Op::DeleteAtEndOfTurn {
                duration: EndOfTurnDuration::EveryTurn,
                iid: played_iid,
            }]))
        },
    ))
}

/// `[On Play]`/`[When Attacking]` shared body: delete 1 opponent unsuspended Digimon.
fn delete_unsuspended(ctx: &Ctx) -> RunResult {
    Ok(
        match ctx.pick_digimon_prompt(
            Filter::opponent_digimon().suspended(false),
            false,
            &DELETE_UNSUSP_PICK,
        )? {
            Some(iid) => Outcome::Sequence(vec![Op::Delete { iid }]),
            None => Outcome::Nothing,
        },
    )
}

/// `digivolve_into`: Piedmon may only digivolve INTO [Apocalymon] (name-exact, alias-aware).
fn into_apocalymon(d: LiveCard<'_>) -> bool {
    query::PRINTED_1.matches(&d)
}

/// `[On Deletion]`: if you have no purple face-up security, place this card face up as the bottom
/// security card.
fn on_deletion_bottom_security(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    // "no purple face-up security cards" — a face-up security whose card's effective colours include
    // Purple.
    let has_purple_faceup = ctx.game.security_face_up(p).any(|(_, c)| {
        ctx.registry
            .get(c)
            .is_some_and(|d| d.printed_colors().contains(&Color::Purple))
    });
    if has_purple_faceup {
        return Ok(Outcome::Nothing);
    }
    // Use the original source; another same-number copy cannot replace it.
    let Some(index) = ctx.source_trash_index() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ToSecurityFromTrash {
        player: p,
        index,
        top: false,
        face_up: true,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX10-057",
    name: "ピエモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    traits: &[crate::TypeTrait::WIZARD, crate::TypeTrait::DARK_MASTERS],
    digivolve_into: Some(DigivolveIntoRestriction {
        turn: TurnScope::Always,
        accept: into_apocalymon,
    }),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Attacking]",
                "【登場時】【アタック時】",
                "【登場時】【攻擊時】",
                "【登场时】【攻击时】",
            )),
            text: PromptText::new(
                "[On Play] [When Attacking] Delete 1 of your opponent's unsuspended Digimon.",
                "【登場時】【アタック時】アクティブ状態の相手のデジモン1体を消滅させる。",
                "【登場時】【攻擊時】消滅對方1隻活動狀態的數碼寶貝。",
                "【登场时】【攻击时】消灭对方1只活跃状态的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "{Hand} [Main]",
                "{手札}【メイン】",
                "｛手牌｝【主要】",
                "{手牌}【主要】",
            )),
            text: PromptText::new(
                "{Hand} [Main] If you don't have any Digimon other than Digimon with [Dark Masters] in their texts, you may play this card with the play cost reduced by 5. At turn end, delete the Digimon this effect played.",
                "{手札}【メイン】「ダークマスターズ」の記述があるデジモン以外の自分のデジモンがいないなら、このカードを支払う登場コスト-5で登場できる。ターン終了時、この効果で登場したデジモンを消滅させる。",
                "｛手牌｝【主要】若場上不存在我方有記載「黑暗四天王」的數碼寶貝以外的數碼寶貝，這張卡片可以耗費登場消耗值-5登場。回合結束時，消滅以此效果登場的數碼寶貝。",
                "{手牌}【主要】若我方场上不存在记述有“黑暗四天王”的数码宝贝以外的数码宝贝，则可以以需支付的登场费用-5登场此卡牌。当回合结束时，消灭通过此效果登场的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-4",
            registrations: &[3],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] If you have no purple face-up security cards, place this Digimon face up as the bottom security card.",
                "【消滅時】自分のセキュリティに紫の表向きのカードがないなら、このデジモンをセキュリティの下に表向きで置く。",
                "【消滅時】若我方安全區沒有正面朝上的紫色卡片，將此數碼寶貝正面朝上放置在安全區下面。",
                "【消灭时】若我方安防区中没有正面朝上的紫色卡牌，则将此数码宝贝正面朝上置于安防区最下方。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: Some(EffectCondition::AtActivation(no_non_dark_masters_digimon)),
            run: |ctx| hand_main_play(ctx),
        }),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| delete_unsuspended(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| delete_unsuspended(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion_bottom_security(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static DARK_MASTER: CardDef = CardDef {
        number: "T-DM",
        name: "メタルシードラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        traits: &[crate::TypeTrait::DARK_MASTERS],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static APOC: CardDef = CardDef {
        number: "T-APOC",
        name: "アポカリモン",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(7),
        dp: CardNumber::new(16000),
        play_cost: CardNumber::new(17),
        digivolve: &[DigivolveReq {
            level: Some(6),
            cost: 5,
            traits: &["ダークマスターズ"],
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static NOT_APOC: CardDef = CardDef {
        number: "T-NA",
        name: "ボルトモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(7),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(13),
        digivolve: &[DigivolveReq {
            colors: &[Color::Purple],
            level: Some(6),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    // A purple Option so a purple face-up security card can exist.
    static PURPLE_SEC: CardDef = CardDef {
        number: "T-PSEC",
        name: "Purplesec",
        card_type: CardType::Option,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn suspended_inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        let mut i = inst(iid, cards);
        i.suspended = true;
        i
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 11;
        g.next_iid = 60;
        g
    }

    // {Hand}[Main]: with only [Dark Masters] Digimon (or none), play Piedmon at cost -5 and schedule
    // its end-of-turn deletion. REVERT-PROOF via the board gate below.
    #[test]
    fn hand_main_plays_at_reduced_cost_and_schedules_delete() {
        let reg = Registry::new(vec![&CARD, &DARK_MASTER, &FOE]);
        let mut g = base_game();
        g.players[0].hand = vec!["EX10-057".into()];
        g.players[0].battle.push(inst(1, &["T-DM"])); // only a [Dark Masters] Digimon → gate passes
        g.players[1].battle.push(inst(10, &["T-FOE"])); // an unsuspended opp for the [On Play]
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateHandMain {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("EX10-057")),
            "Piedmon played from hand"
        );
        assert_eq!(
            c.memory,
            11 - 6,
            "play cost 11 - 5 = 6 paid (11 → 5 memory)"
        );
        let piedmon_iid = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("EX10-057"))
            .map(|i| i.iid)
            .expect("piedmon");
        assert!(
            c.pending_eot_deletes.iter().any(|d| d.iid == piedmon_iid),
            "scheduled for end-of-turn deletion"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "[On Play] deleted the unsuspended foe"
        );
    }

    // The {Hand}[Main] gate: a non-[Dark Masters] Digimon on your board blocks the effect.
    #[test]
    fn hand_main_blocked_by_non_dark_masters_digimon() {
        use crate::legal_actions;
        let reg = Registry::new(vec![&CARD, &DARK_MASTER, &PLAIN]);
        let mut g = base_game();
        g.players[0].hand = vec!["EX10-057".into()];
        g.players[0].battle.push(inst(1, &["T-PLN"])); // a NON-[Dark Masters] Digimon
        assert!(
            !legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::ActivateHandMain {
                    player: 0,
                    hand_idx: 0
                }),
            "a non-[Dark Masters] Digimon blocks the {{Hand}}[Main]"
        );
        // Replace it with a [Dark Masters] Digimon → the gate passes.
        g.players[0].battle.clear();
        g.players[0].battle.push(inst(1, &["T-DM"]));
        assert!(
            legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::ActivateHandMain {
                    player: 0,
                    hand_idx: 0
                }),
            "only [Dark Masters] Digimon → the {{Hand}}[Main] is legal"
        );
    }

    // digivolve_into: Piedmon can digivolve INTO [Apocalymon] but not a non-Apocalymon Lv.7.
    #[test]
    fn only_digivolves_into_apocalymon() {
        let reg = Registry::new(vec![&CARD, &APOC, &NOT_APOC]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX10-057"]));
        g.players[0].hand = vec!["T-NA".into(), "T-APOC".into()];
        let sim = crate::sim::Reader::new(&g, &reg);
        assert!(
            !sim.can_digivolve(0, 0, 1),
            "can't digivolve into a non-[Apocalymon] Lv.7"
        );
        assert!(
            sim.can_digivolve(0, 1, 1),
            "CAN digivolve into [Apocalymon]"
        );
    }

    // A p0 Digimon whose [Main] deletes iid 1 — the deletion source for box #3.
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

    // box #2 [When Attacking] (real drive): declaring an attack deletes an UNSUSPENDED opponent
    // Digimon; the suspended one is never a candidate.
    #[test]
    fn when_attacking_real_deletes_unsuspended() {
        let reg = Registry::new(vec![&CARD, &FOE]);
        let mut g = base_game();
        let mut atk = inst(1, &["EX10-057"]);
        atk.entered_turn = 1; // not summoning-sick
        g.players[0].battle.push(atk);
        g.players[1].battle.push(inst(10, &["T-FOE"])); // unsuspended
        g.players[1].battle.push(suspended_inst(11, &["T-FOE"])); // suspended — not a target
        g.players[1].security = vec!["T-FOE".into(); 3];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[Answer::Iids(vec![10])],
        );
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the unsuspended foe was deleted by [When Attacking]"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the suspended foe survives"
        );
    }

    // box #3 [On Deletion] (real drive): with no purple face-up security card, the deleted Piedmon
    // leaves the trash and becomes the BOTTOM security card, face up.
    #[test]
    fn on_deletion_real_places_faceup_bottom_security() {
        let reg = Registry::new(vec![&CARD, &KILLER, &FOE]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX10-057"]));
        g.players[0].battle.push(inst(2, &["T-KILL"]));
        // Face-DOWN security only, so the "no purple face-up security" gate holds.
        g.players[0].security = vec![SecCard::down(("T-FOE".to_string()).into())];
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::ActivateMain { iid: 2 }, &[]);
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Piedmon was deleted"
        );
        let bottom = c.players[0].security.first().expect("security bottom");
        assert!(
            bottom.card == "EX10-057" && bottom.faceup,
            "it became the FACE-UP bottom security card, got {:?}",
            c.players[0].security
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "EX10-057"),
            "it left the trash"
        );
    }

    // [When Attacking] deletes an UNSUSPENDED opponent (a suspended one is not offered).
    #[test]
    fn when_attacking_deletes_unsuspended() {
        let reg = Registry::new(vec![&CARD, &FOE]);
        let mut g = base_game();
        g.players[1].battle.push(inst(10, &["T-FOE"])); // unsuspended
        g.players[1].battle.push(suspended_inst(11, &["T-FOE"])); // suspended — not a target
        let answers = [Answer::Iids(vec![10])];
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX10-057".into()),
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
            &answers,
            0,
        );
        match delete_unsuspended(&ctx).expect("no pause") {
            crate::OutcomeData::Sequence(ops) => assert!(
                matches!(&(ops.as_slice()), [crate::OpData::Delete {
                        iid: expected_instance_0
                    }] if expected_instance_0.eq(&ctx.game.test_reference(10))),
                "only the unsuspended foe"
            ),
            other => panic!("expected ops, got {other:?}"),
        }
    }

    // [On Deletion]: no purple face-up security → place Piedmon face up at the security bottom.
    #[test]
    fn on_deletion_places_faceup_bottom_security() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = base_game();
        g.players[0].trash = vec!["EX10-057".into()]; // the just-deleted copy
        let no_answers: [Answer; 0] = [];
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX10-057".into()),
            0,
            crate::LiveEvent::Deleted {
                members: vec![crate::DeletionData {
                    battle_opponent: None,
                    iid: 1,
                    owner: 0,
                    top: "EX10-057".into(),
                    cause: Cause::Battle,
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
            &no_answers,
            0,
        )
        .test_from_trash(0);
        match on_deletion_bottom_security(&ctx).expect("no pause") {
            crate::OutcomeData::Sequence(ops) => assert!(matches!(
                ops.as_slice(),
                [crate::OpData::ToSecurityFromTrash {
                    player: 0,
                    index: 0,
                    top: false,
                    face_up: true
                }]
            )),
            other => panic!("expected ops, got {other:?}"),
        }
    }

    // [On Deletion]: a purple face-up security card already present → no placement.
    #[test]
    fn on_deletion_skips_with_purple_faceup_security() {
        let reg = Registry::new(vec![&CARD, &PURPLE_SEC]);
        let mut g = base_game();
        g.players[0].trash = vec!["EX10-057".into()];
        g.players[0].security = vec![SecCard::up(("T-PSEC".to_string()).into())]; // a purple face-up security
        let no_answers: [Answer; 0] = [];
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX10-057".into()),
            0,
            crate::LiveEvent::Deleted {
                members: vec![crate::DeletionData {
                    battle_opponent: None,
                    iid: 1,
                    owner: 0,
                    top: "EX10-057".into(),
                    cause: Cause::Battle,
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
            &no_answers,
            0,
        );
        assert!(
            matches!(
                on_deletion_bottom_security(&ctx).expect("no pause"),
                crate::OutcomeData::Nothing
            ),
            "a purple face-up security card ⇒ no placement"
        );
    }

    // The reduced self-play is BLOCKED (§15-1-3 effect-play lock), so Piedmon stays in
    // hand, the [On Play] never fires, and no end-of-turn delete is scheduled against the number the
    // blocked play would have taken.
    #[test]
    fn a_blocked_play_schedules_no_end_of_turn_delete() {
        let reg = Registry::new(vec![&CARD, &DARK_MASTER, &FOE]);
        let mut g = base_game();
        g.cant_play_digimon_by_effect = Some(0);
        g.players[0].hand = vec!["EX10-057".into()];
        g.players[0].battle.push(inst(1, &["T-DM"]));
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateHandMain {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "EX10-057"),
            "the lock blocked the play — Piedmon stayed in hand"
        );
        assert!(
            c.pending_eot_deletes.is_empty(),
            "nothing was played, so nothing is scheduled for end-of-turn deletion: {:?}",
            c.pending_eot_deletes
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "the [On Play] never fired — the foe is untouched"
        );
    }
}
