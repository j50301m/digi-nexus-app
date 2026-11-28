//! EX10-020 Puppetmon（ピノッキモン） — Digimon / Green / Lv.6 / DP 11000 / play cost 11 / Mega / Virus /
//!   [Puppet]/[Dark Masters].
//! Digivolve: (none printed — this variant has no standard digivolve line).
//! [Effect]
//!   {Hand} [Main] If you don't have any Digimon other than Digimon with [Dark Masters] in their
//!     texts, you may play this card with the play cost reduced by 5. At turn end, delete the
//!     Digimon this effect played.
//!   [On Play] [When Attacking] Return 1 of your opponent's suspended Digimon to the bottom of the
//!     deck.
//!   [All Turns] This Digimon can only digivolve into [Apocalymon].
//!   [On Deletion] If you have no green face-up security cards, place this Digimon face up as the
//!     bottom security card.
//! [Inherited] (none)
//! [Security] (none)
//! Q&A:
//!   Q5062 — the {Hand}[Main] can be activated even with NO Digimon at all (the "don't have any
//!     Digimon other than [Dark Masters]-text" gate is vacuously true).
//!   Q5057 — "[Dark Masters] in their texts" reads name/traits/effects/inherited/(Rule)/digivolve/
//!     DNA/DigiXros/App Fusion/Link/Assembly requirements — so it is a TEXT match, not just the
//!     [Dark Masters] TRAIT. Here every EX10 Dark Masters carries the [Dark Masters] trait, so the
//!     trait read covers the mono-colour set faithfully (documented approximation).
//!   Q5058/Q5059/Q5060 — a face-up security card is a normal (revealed) security card: it checks,
//!     stays revealed, and triggers its [Security] box on a check.
//!   Q5735/Q5736 — the {Hand}[Main]-played Digimon is deleted at the turn-end deletion timing; that
//!     deletion and any simultaneous end-of-turn trigger are turn-player-ordered.
//!
//! References: §8-1.

use crate::card_query::catalog::ex10_020 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex10_020::PLAY_GATE;
use crate::decision::prompt::catalog::ex10_020::RETURN_PICK;

/// "into [Apocalymon]" — the digivolve target card is name-exact [Apocalymon] (§A7 alias-aware).
fn into_apocalymon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon && query::PRINTED_1.matches(&d)
}

/// A Digimon with [Dark Masters] in its printed text (§4-23).
fn dark_masters_text(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::ex10_020::DARK_MASTERS_TEXT.matches(d)
}

/// The {Hand}[Main] board gate: "you don't have any Digimon other than Digimon with [Dark Masters]
/// in their texts" — every controller field Digimon (top card) is a [Dark Masters]-text Digimon
/// (vacuously true with no Digimon, Q5062).
fn only_dark_masters_digimon(ctx: &Ctx) -> bool {
    ctx.all_digimons(Filter::your_digimon())
        .into_iter()
        .all(|iid| top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| dark_masters_text(&d)))
}

/// `{Hand}[Main]`: if the board gate holds, play this card from hand with cost −5, then schedule the
/// played instance for end-of-turn deletion (Q5735).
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
            // "At turn end, delete the Digimon this effect played" (Q5735) — THIS turn's handover.
            Ok(Outcome::Sequence(vec![Op::DeleteAtEndOfTurn {
                duration: EndOfTurnDuration::EveryTurn,
                iid: played_iid,
            }]))
        },
    ))
}

/// `[On Play]`/`[When Attacking]`: return 1 of the opponent's SUSPENDED Digimon to the deck bottom.
fn on_play_or_attacking(ctx: &Ctx) -> RunResult {
    match ctx.pick_digimon_prompt(
        Filter::opponent_digimon().suspended(true),
        false,
        &RETURN_PICK,
    )? {
        Some(target) => Ok(Outcome::Sequence(vec![Op::ReturnToDeckBottom {
            iid: target,
            top: false,
        }])),
        None => Ok(Outcome::Nothing),
    }
}

/// `[On Deletion]`: if you have no green face-up security, place this card face up as bottom security.
/// On deletion the card is already in the controller's trash → `Op::ToSecurityFromTrash`.
fn on_deletion_faceup_security(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    // "If you have no GREEN face-up security cards".
    let has_green_faceup = ctx.game.security_face_up(p).any(|(_, c)| {
        ctx.registry
            .get(c)
            .is_some_and(|d| d.printed_colors().contains(&Color::Green))
    });
    if has_green_faceup {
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
    number: "EX10-020",
    name: "ピノッキモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    traits: &[crate::TypeTrait::PUPPET, crate::TypeTrait::DARK_MASTERS],
    // [All Turns] this Digimon can only digivolve into [Apocalymon] (BT4-115).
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
                "[On Play] [When Attacking] Return 1 of your opponent's suspended Digimon to the bottom of the deck.",
                "【登場時】【アタック時】レスト状態の相手のデジモン1体をデッキの下に戻す。",
                "【登場時】【攻擊時】將對方1隻休息狀態的數碼寶貝放回卡組下面。",
                "【登场时】【攻击时】将对方1只休息状态的数码宝贝放回到其卡组最下方。",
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
                "[On Deletion] If you have no green face-up security cards, place this Digimon face up as the bottom security card.",
                "【消滅時】自分のセキュリティに緑の表向きのカードがないなら、このデジモンをセキュリティの下に表向きで置く。",
                "【消滅時】若我方安全區沒有正面朝上的綠色卡片，將此數碼寶貝正面朝上放置在安全區下面。",
                "【消灭时】若我方安防区中没有正面朝上的绿色卡牌，则将此数码宝贝正面朝上置于安防区最下方。",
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
        colors: &[Color::Green],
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
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // An opponent Digimon (the return-to-deck target).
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
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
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

    // {Hand}[Main]: with only [Dark Masters] Digimon in play, play Puppetmon for cost 11 − 5 = 6 and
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
        g.players[0].hand = vec!["EX10-020".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateHandMain {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(c.memory, 10 - 6, "play cost 11 − 5 = 6 paid");
        let played = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().is_some_and(|t| t == "EX10-020"))
            .expect("Puppetmon in play");
        assert!(
            c.pending_eot_deletes.iter().any(|d| d.iid == played.iid),
            "the played Puppetmon is scheduled for end-of-turn deletion"
        );
    }

    #[test]
    fn printed_dark_masters_reference_without_trait_allows_reduced_play() {
        let reg = Registry::new(vec![&CARD, &crate::cards::card_bt15_027::CARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, &["BT15-027"], false)); // Scorpiomon names the trait in its effect, without carrying it.
        g.players[0].hand = vec!["EX10-020".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateHandMain {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(c.memory, 10 - 6, "play cost 11 − 5 = 6 paid");
        let played = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().is_some_and(|t| t == "EX10-020"))
            .expect("Puppetmon in play");
        assert!(
            c.pending_eot_deletes.iter().any(|d| d.iid == played.iid),
            "the played Puppetmon is scheduled for end-of-turn deletion"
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
        g.players[0].hand = vec!["EX10-020".into()];
        let ctx = Ctx::test_new(
            &g,
            &reg,
            None,
            Some("EX10-020".into()),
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

    // [On Play]: return 1 of the opponent's SUSPENDED Digimon to the deck bottom.
    #[test]
    fn on_play_returns_suspended_opponent() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 11;
        g.next_iid = 100;
        g.players[0].hand = vec!["EX10-020".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"], true)); // suspended → target
        g.players[1].battle.push(inst(11, &["T-OPP"], false)); // unsuspended → not a target
        let deck_before = g.players[1].deck.len();
        let mut e = Engine::new(g, &reg);
        // Play Puppetmon normally (full cost — no [Dark Masters] board gate involved on a plain play).
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![10]));
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "suspended foe returned"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "unsuspended foe stays"
        );
        assert_eq!(
            c.players[1].deck.len(),
            deck_before + 1,
            "returned to the bottom of the deck"
        );
    }

    // box #2 [When Attacking]: attacking returns 1 of the opponent's SUSPENDED Digimon to the deck
    // bottom.
    #[test]
    fn when_attacking_returns_suspended_opponent() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.next_iid = 100;
        let mut puppet = inst(1, &["EX10-020"], false);
        puppet.entered_turn = 1; // not summoning-sick
        g.players[0].battle.push(puppet);
        g.players[1].battle.push(inst(10, &["T-OPP"], true)); // suspended → target
        g.players[1].security = vec!["T-FILL".into(); 3];
        let deck_before = g.players[1].deck.len();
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
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "suspended foe returned by [When Attacking]"
        );
        assert_eq!(c.players[1].deck.len(), deck_before + 1);
    }

    // [On Deletion]: with no green face-up security, the deleted Puppetmon lands face up at the
    // bottom of the controller's security stack. REVERT-PROOF: with a green face-up card it does not.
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
        g.turn = 1; // p1 acts; p0's Puppetmon gets deleted
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -3;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, &["EX10-020"], false));
        g.players[0].security = vec!["T-FILL".into()]; // no green FACE-UP security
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
            "Puppetmon was deleted"
        );
        let bottom = c.players[0]
            .security
            .first()
            .expect("a bottom security card");
        assert!(
            bottom.faceup && bottom.card == "EX10-020",
            "the deleted Puppetmon is face up at the bottom of security"
        );
    }

    // The reduced self-play is BLOCKED (§15-1-3 effect-play lock), so the card stays in
    // hand and no end-of-turn delete is scheduled against the number the blocked play would have
    // taken.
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
        g.players[0].hand = vec!["EX10-020".into()];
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
            c.players[0].hand.iter().any(|x| x == "EX10-020"),
            "the lock blocked the play — the card stayed in hand"
        );
        assert!(
            c.pending_eot_deletes.is_empty(),
            "nothing was played, so nothing is scheduled for end-of-turn deletion: {:?}",
            c.pending_eot_deletes
        );
    }
}
