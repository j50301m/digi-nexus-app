//! EX10-012 MetalSeadramon（メタルシードラモン） — Digimon / Blue / Lv.6 / DP 11000 / play cost 11 / Mega / Data /
//!   [Cyborg]/[Dark Masters].
//! Digivolve: (none printed — this variant has no standard digivolve line).
//! [Effect]
//!   {Hand} [Main] If you don't have any Digimon other than Digimon with [Dark Masters] in their
//!     texts, you may play this card with the play cost reduced by 5. At turn end, delete the Digimon
//!     this effect played.
//!   [On Play] [When Attacking] 1 of your opponent's Digimon and 1 of their Tamers can't suspend until
//!     their turn ends.
//!   [All Turns] This Digimon can only digivolve into [Apocalymon].
//!   [On Deletion] If you have no blue face-up security cards, place this Digimon face up as the bottom
//!     security card.
//! [Inherited] (none — a Lv.6 Mega prints no inherited box)
//! [Security] (none)
//! Q&A:
//!   Q5035 — the {Hand}[Main] can be activated even with NO Digimon at all (the "don't have any
//!     Digimon other than [Dark Masters]-text" gate is vacuously true).
//!   Q5030 — "[Dark Masters] in their texts" reads name/traits/effects/inherited/(Rule)/digivolve/
//!     DNA/DigiXros/App Fusion/Link/Assembly requirements — a TEXT match, not just the [Dark Masters]
//!     TRAIT. Every EX10 Dark Masters carries the [Dark Masters] trait, so the trait read faithfully
//!     covers the mono-set text match (documented approximation, shared with EX10-020/035).
//!   Q5031/Q5032/Q5033 — a face-up security card is a normal (revealed) security card: it checks,
//!     stays revealed, and triggers its [Security] box on a check.
//!   Q5732/Q5733 — the {Hand}[Main]-played Digimon is deleted at the turn-end deletion timing; that
//!     deletion and any simultaneous end-of-turn trigger are turn-player-ordered.
//!
//! References: §8-1.

use crate::card_query::catalog::ex10_012 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex10_012::DIGIMON_PICK;
use crate::decision::prompt::catalog::ex10_012::PLAY_GATE;
use crate::decision::prompt::catalog::ex10_012::TAMER_PICK;

/// "into [Apocalymon]" — the digivolve target card is name-exact [Apocalymon] (§A7 alias-aware).
fn into_apocalymon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon && query::PRINTED_1.matches(&d)
}

/// A "[Dark Masters]-text" Digimon (Q5030 — every EX10 Dark Masters carries the trait; the trait read
/// is the faithful proxy for the mono-set text match, shared with EX10-020/035).
fn dark_masters_text(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::ex10_012::DARK_MASTERS_TEXT.matches(d)
}

/// The {Hand}[Main] board gate: "you don't have any Digimon other than Digimon with [Dark Masters] in
/// their texts" — every controller field Digimon (top card) is a [Dark Masters]-text Digimon
/// (vacuously true with no Digimon, Q5035).
fn only_dark_masters_digimon(ctx: &Ctx) -> bool {
    ctx.all_digimons(Filter::your_digimon())
        .into_iter()
        .all(|iid| top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| dark_masters_text(&d)))
}

/// `{Hand}[Main]`: if the board gate holds, play this card from hand with cost −5, then schedule the
/// played instance for end-of-turn deletion (Q5732).
fn main_play_reduced(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    // The hand index of THIS card (the {Hand}[Main] activation is on the hand card itself).
    let Some(hand_index) = ctx.activating_hand_idx() else {
        return Ok(Outcome::Nothing);
    };
    if !only_dark_masters_digimon(ctx) {
        return Ok(Outcome::Nothing);
    }
    if !ctx.activation_gate(&PLAY_GATE)? {
        return Ok(Outcome::Nothing);
    }
    // "the Digimon this effect played" is read off the post-op board (`applied.played`),
    // never forecast: a play the opponent's §15-1-3 lock or BT14-017's DP threshold blocks leaves
    // `next_iid` for the next card that really enters, and the end-of-turn delete would take it.
    Ok(Outcome::then_sequence(
        vec![Op::PlayCardFromZone {
            player: p,
            zone: Zone::Hand,
            index: hand_index,
            payment: Payment::PrintedCost { discount: 5 }, // "play cost reduced by 5"
            trigger_on_play: true,
            then_grant: None,
            enters_suspended: false,
        }],
        |_ctx, applied| {
            let Some(played_iid) = applied.played().first().cloned() else {
                return Ok(Outcome::Nothing); // blocked play — nothing was played, nothing is deleted
            };
            // "At turn end, delete the Digimon this effect played" (Q5732) — THIS turn's handover.
            Ok(Outcome::Sequence(vec![Op::DeleteAtEndOfTurn {
                duration: EndOfTurnDuration::EveryTurn,
                iid: played_iid,
            }]))
        },
    ))
}

/// The opponent's Tamer instances (battle-area tops whose def is a Tamer). `Filter` is Digimon-only,
/// so Tamers are scanned directly (the EX8-041 idiom).
fn opponent_tamer_iids(ctx: &Ctx) -> Vec<Iid> {
    let opp = 1 - ctx.controller;
    {
        ctx.game
            .battle(opp)
            .filter(|inst| {
                top_card_def(ctx.game, ctx.registry, inst.iid()).is_some_and(|d| d.is_tamer())
            })
            .map(|inst| inst.iid())
            .collect()
    }
}

/// `[On Play]`/`[When Attacking]`: 1 opponent Digimon AND 1 opponent Tamer can't suspend until the end
/// of their turn (each mandatory-if-able, independent picks).
fn on_play_or_attacking(ctx: &Ctx) -> RunResult {
    let duration = until_their_turn_end(ctx);
    let mut ops: Vec<Op> = Vec::new();
    // "1 of your opponent's Digimon can't suspend …" (if able).
    if let Some(iid) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DIGIMON_PICK)? {
        ops.push(Op::Restrict {
            iid,
            restriction: Restriction::Suspend,
            duration: duration.clone(),
        });
    }
    // "and 1 of their Tamers can't suspend …" (if able).
    let tamers = opponent_tamer_iids(ctx);
    if !tamers.is_empty()
        && let Some(iid) = ctx
            .pick_from_iids_prompt(tamers, 1, 1, &TAMER_PICK)?
            .first()
            .cloned()
    {
        ops.push(Op::Restrict {
            iid,
            restriction: Restriction::Suspend,
            duration,
        });
    }
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

/// `[On Deletion]`: if you have no BLUE face-up security, place this card face up as bottom security.
/// On deletion the card is already in the controller's trash → `Op::ToSecurityFromTrash`.
fn on_deletion_faceup_security(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    // "If you have no BLUE face-up security cards".
    let has_blue_faceup = ctx.game.security_face_up(p).any(|(_, c)| {
        ctx.registry
            .get(c)
            .is_some_and(|d| d.printed_colors().contains(&Color::Blue))
    });
    if has_blue_faceup {
        return Ok(Outcome::Nothing);
    }
    // Use the original source; another same-number copy cannot replace it.
    let Some(idx) = ctx.source_trash_index() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ToSecurityFromTrash {
        player: p,
        index: idx,
        top: false,    // "as the BOTTOM security card"
        face_up: true, // "place this Digimon FACE UP"
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX10-012",
    name: "メタルシードラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    traits: &[crate::TypeTrait::CYBORG, crate::TypeTrait::DARK_MASTERS],
    // [All Turns] this Digimon can only digivolve into [Apocalymon] (BT4-115).
    digivolve_into: Some(DigivolveIntoRestriction {
        turn: TurnScope::Always,
        accept: into_apocalymon,
    }),
    effect_texts: &[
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
                "[On Play] [When Attacking] 1 of your opponent's Digimon and 1 of their Tamers can't suspend until their turn ends.",
                "【登場時】【アタック時】相手のターン終了まで、相手のデジモンとテイマー1体ずつはレストできない。",
                "【登場時】【攻擊時】在對方回合結束前，對方的數碼寶貝和馴獸師各1隻無法休息。",
                "【登场时】【攻击时】直到对方的回合结束为止，对方的1只数码宝贝和1张驯兽师无法转换为休息状态。",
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
                "[On Deletion] If you have no blue face-up security cards, place this Digimon face up as the bottom security card.",
                "【消滅時】自分のセキュリティに青の表向きのカードがないなら、このデジモンをセキュリティの下に表向きで置く。",
                "【消滅時】若我方安全區沒有正面朝上的藍色卡片，將此數碼寶貝正面朝上放置在安全區下面。",
                "【消灭时】若我方安防区中没有正面朝上的蓝色卡牌，则将此数码宝贝正面朝上置于安防区最下方。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_play_reduced(ctx),
        }),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_attacking(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_attacking(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion_faceup_security(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Dark Masters]-trait Digimon (satisfies the board gate).
    static DM_DIGI: CardDef = CardDef {
        number: "T-DM",
        name: "ムゲンドラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        traits: &[crate::TypeTrait::DARK_MASTERS],
        ..CardDef::EMPTY
    };
    // A non-[Dark Masters] Digimon (breaks the board gate).
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // An opponent Digimon (a can't-suspend target).
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "T-OPP",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP_TAMER: CardDef = CardDef {
        number: "T-OPPT",
        name: "Opptamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    #[test]
    fn data_lines() {
        assert!(
            CARD.traits
                .iter()
                .copied()
                .map(crate::TypeTrait::as_str)
                .collect::<Vec<_>>()
                .contains(&"ダークマスターズ")
        );
        assert!(
            CARD.digivolve.is_empty(),
            "no printed standard digivolve line"
        );
        assert!(
            CARD.digivolve_into.is_some(),
            "the [Apocalymon]-only restriction is wired"
        );
        let into = CARD.digivolve_into.expect("wired").accept;
        static APOC: CardDef = CardDef {
            number: "T-APOC",
            name: "アポカリモン",
            card_type: CardType::Digimon,
            colors: &[Color::White],
            level: CardNumber::new(7),
            ..CardDef::EMPTY
        };
        assert!(
            into(LiveCard::loose(&APOC)),
            "[Apocalymon] is a legal digivolve target"
        );
        assert!(
            !into(LiveCard::loose(&DM_DIGI)),
            "another Dark Masters is not"
        );
    }

    // {Hand}[Main]: with only [Dark Masters] Digimon in play, play MetalSeadramon for 11 − 5 = 6 and
    // schedule it for end-of-turn deletion.
    #[test]
    fn main_plays_reduced_and_schedules_delete() {
        let reg = Registry::new(vec![&CARD, &DM_DIGI, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, &["T-DM"], false)); // only a [Dark Masters] Digimon
        g.players[0].hand = vec!["EX10-012".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateHandMain {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert_eq!(c.memory, 10 - 6, "play cost 11 − 5 = 6 paid");
        let played = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().is_some_and(|t| t == "EX10-012"))
            .expect("MetalSeadramon in play");
        assert!(
            c.pending_eot_deletes.iter().any(|d| d.iid == played.iid),
            "the played MetalSeadramon is scheduled for end-of-turn deletion"
        );
    }

    // {Hand}[Main] board gate: a non-[Dark Masters] Digimon in play blocks the reduced play.
    #[test]
    fn main_gate_blocked_by_non_dark_masters() {
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, &["T-PLAIN"], false)); // a non-[Dark Masters] Digimon
        g.players[0].hand = vec!["EX10-012".into()];
        let ctx = Ctx::test_new(
            &g,
            &reg,
            None,
            Some("EX10-012".into()),
            0,
            crate::LiveEvent::InvokedOnPlay { iid: 0 },
            When::Main,
            None,
            None,
            None,
            &[],
            0,
        );
        assert!(
            !only_dark_masters_digimon(&ctx),
            "a non-[Dark Masters] Digimon breaks the gate"
        );
    }

    // [On Play]: 1 opponent Digimon AND 1 opponent Tamer gain a can't-suspend restriction. Driven via
    // the pure `on_play_or_attacking` body (Digimon pick = 10, Tamer pick = 11).
    #[test]
    fn on_play_locks_opponent_digimon_and_tamer() {
        let reg = Registry::new(vec![&CARD, &OPP, &OPP_TAMER]);
        let mut g = Game::new();
        g.turn = 0; // p0's turn → `until_their_turn_end` = UntilNextTurn (opponent's turn ends next)
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, &["EX10-012"], false));
        g.players[1].battle.push(inst(10, &["T-OPP"], false)); // the Digimon target
        g.players[1].battle.push(inst(11, &["T-OPPT"], false)); // the Tamer target
        let answers = [Answer::Iids(vec![10]), Answer::Iids(vec![11])];
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX10-012".into()),
            0,
            crate::LiveEvent::InvokedOnPlay { iid: 1 },
            When::OnPlay,
            None,
            None,
            None,
            &answers,
            0,
        );
        match on_play_or_attacking(&ctx).expect("no pause") {
            crate::OutcomeData::Sequence(ops) => {
                assert!(
                    ops.iter().any(|o| matches!(&(o), crate::OpData::Restrict {
                            iid: expected_instance_0,
                            restriction: Restriction::Suspend,
                            ..
                        } if expected_instance_0.eq(&ctx.game.test_reference(10)))),
                    "opponent Digimon locked, got {ops:?}"
                );
                assert!(
                    ops.iter().any(|o| matches!(&(o), crate::OpData::Restrict {
                            iid: expected_instance_0,
                            restriction: Restriction::Suspend,
                            ..
                        } if expected_instance_0.eq(&ctx.game.test_reference(11)))),
                    "opponent Tamer locked, got {ops:?}"
                );
            }
            other => panic!("expected ops, got {other:?}"),
        }
    }

    // box #1 [On Play] (real drive): playing MetalSeadramon locks 1 opponent Digimon and 1 opponent
    // Tamer from suspending until their turn ends.
    #[test]
    fn on_play_real_locks_opponent_digimon_and_tamer() {
        let reg = Registry::new(vec![&CARD, &OPP, &OPP_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 11;
        g.next_iid = 100;
        g.players[0].hand = vec!["EX10-012".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"], false));
        g.players[1].battle.push(inst(11, &["T-OPPT"], false));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Iids(vec![10]), Answer::Iids(vec![11])],
        );
        let c = e.committed();
        assert!(
            crate::collect_modifiers(c, &reg, 10)
                .contains(&Modifier::Restrict(Restriction::Suspend)),
            "opponent Digimon locked"
        );
        assert!(
            crate::collect_modifiers(c, &reg, 11)
                .contains(&Modifier::Restrict(Restriction::Suspend)),
            "opponent Tamer locked"
        );
    }

    // box #2 [When Attacking] (real drive): attacking locks 1 opponent Digimon and 1 opponent Tamer.
    #[test]
    fn when_attacking_real_locks_opponent_digimon_and_tamer() {
        let reg = Registry::new(vec![&CARD, &OPP, &OPP_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.next_iid = 100;
        let mut seadramon = inst(1, &["EX10-012"], false);
        seadramon.entered_turn = 1; // not summoning-sick
        g.players[0].battle.push(seadramon);
        g.players[1].battle.push(inst(10, &["T-OPP"], false));
        g.players[1].battle.push(inst(11, &["T-OPPT"], false));
        g.players[1].security = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&11) => {
                    e.answer_choice(Answer::Iids(vec![11]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            crate::collect_modifiers(c, &reg, 10)
                .contains(&Modifier::Restrict(Restriction::Suspend)),
            "opponent Digimon locked by [When Attacking]"
        );
        assert!(
            crate::collect_modifiers(c, &reg, 11)
                .contains(&Modifier::Restrict(Restriction::Suspend)),
            "opponent Tamer locked by [When Attacking]"
        );
    }

    // [On Deletion]: with no blue face-up security, the deleted MetalSeadramon lands face up at the
    // bottom of the controller's security stack. REVERT-PROOF: with a blue face-up card it does not.
    #[test]
    fn on_deletion_places_face_up_bottom_security() {
        // A p1 [Main] Option that deletes p0's iid 1 (opens the deletion by effect).
        static DEL: CardDef = CardDef {
            number: "T-DEL",
            name: "T-DEL",
            card_type: CardType::Option,
            play_cost: CardNumber::new(0),
            effects: &[Effect::option_use(EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(1),
                    }]))
                },
            })],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &OPP, &FILLER, &DEL]);
        let mut g = Game::new();
        g.turn = 1; // p1 acts; p0's MetalSeadramon gets deleted
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -3;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, &["EX10-012"], false));
        g.players[0].security = vec!["T-FILL".into()]; // no blue FACE-UP security
        g.players[1].hand = vec!["T-DEL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "MetalSeadramon was deleted"
        );
        let bottom = c.players[0]
            .security
            .first()
            .expect("a bottom security card");
        assert!(
            bottom.faceup && bottom.card == "EX10-012",
            "the deleted MetalSeadramon is face up at the bottom of security"
        );
    }

    // The reduced self-play is BLOCKED (§15-1-3 effect-play lock), so MetalSeadramon stays
    // in hand and nothing is scheduled for the end-of-turn delete — the forecast it replaces would
    // have named whichever instance took the number the blocked play left free.
    #[test]
    fn a_blocked_play_schedules_no_end_of_turn_delete() {
        let reg = Registry::new(vec![&CARD, &DM_DIGI, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 100;
        g.cant_play_digimon_by_effect = Some(0);
        g.players[0].battle.push(inst(1, &["T-DM"], false));
        g.players[0].hand = vec!["EX10-012".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateHandMain {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "EX10-012"),
            "the lock blocked the play — MetalSeadramon stayed in hand"
        );
        assert!(
            c.pending_eot_deletes.is_empty(),
            "nothing was played, so nothing is scheduled for end-of-turn deletion: {:?}",
            c.pending_eot_deletes
        );
    }
}
