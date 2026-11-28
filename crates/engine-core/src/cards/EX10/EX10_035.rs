//! EX10-035 Machinedramon（ムゲンドラモン） — Digimon / Black / Lv.6 / DP 11000 / play cost 11 / Mega / Virus /
//!   [Machine]/[Dark Masters].
//! Digivolve: (none — the dump prints no digivolve line; played from hand, or via the DM {Hand}[Main]).
//! [Effect]
//!   {Hand} [Main] If you don't have any Digimon other than Digimon with [Dark Masters] in their
//!     texts, you may play this card with the play cost reduced by 5. At turn end, delete the Digimon
//!     this effect played.
//!   [On Play] [When Attacking] ＜De-Digivolve 2＞ 2 of your opponent's Digimon.
//!   [All Turns] This Digimon can only digivolve into [Apocalymon].
//!   [On Deletion] If you have no black face-up security cards, place this Digimon face up as the
//!     bottom security card.
//! [Inherited] (none — a Lv.6 Mega prints no inherited box)
//! [Security] (none)
//!
//! References: Q5104, Q5105-Q5108, Q5109, Q5110, Q5111, Q5737, Q5738, §14, §15-4, §4.

use crate::card_query::catalog::ex10_035 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex10_035::DEDIGIVOLVE_PICK;
use crate::decision::prompt::catalog::ex10_035::HAND_MAIN_GATE;

/// The DM board gate: the controller has NO non-[Dark Masters]-text Digimon in play (Q5109 — zero
/// Digimon also satisfies it). Reads only the OTHER field Digimon (Machinedramon isn't on the field
/// yet when played from hand).
fn only_dark_masters_digimon<'g>(
    game: Board<'g>,
    registry: impl RegistryRead<'g>,
    controller: Pid,
) -> bool {
    let registry = registry.read_registry();

    game.battle(controller).all(|inst| {
        match top_card_def(game, registry, inst.iid()) {
            Some(d) if d.is_digimon() => {
                crate::card_query::catalog::ex10_035::TEXT_DARKMASTERS.matches(&d)
            }
            _ => true, // a Tamer / Option is not a Digimon → doesn't break the gate
        }
    })
}

fn main_play_reduced(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    let Some(index) = ctx.activating_hand_idx() else {
        return Ok(Outcome::Nothing);
    };
    if !only_dark_masters_digimon(ctx.game, ctx.registry, p) {
        return Ok(Outcome::Nothing);
    }
    if !ctx.activation_gate(&HAND_MAIN_GATE)? {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::then_sequence(
        vec![Op::PlayCardFromZone {
            player: p,
            zone: Zone::Hand,
            index,
            payment: Payment::PrintedCost { discount: 5 },
            trigger_on_play: true,
            then_grant: None,
            enters_suspended: false,
        }],
        |_ctx, applied| {
            let Some(iid) = applied.played().first().cloned() else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::DeleteAtEndOfTurn {
                iid,
                duration: EndOfTurnDuration::EveryTurn,
            }]))
        },
    ))
}

fn hand_main_available(ctx: &Ctx) -> bool {
    ctx.activating_hand_idx().is_some()
        && only_dark_masters_digimon(ctx.game, ctx.registry, ctx.controller)
}

/// effect[1]/[2] `[On Play]`/`[When Attacking]`: ＜De-Digivolve 2＞ two of the opponent's Digimon.
///
/// ONE window for both (mandatory as-possible, two DISTINCT targets), not two consecutive
/// single-target picks. "2 of your opponent's Digimon" is a single declaration, and the pair of
/// picks was also invisible to : the dry run that names an inert target answers the pick
/// and reads the refusal the resulting op recorded, so a second question standing in front of
/// those ops left every option unmarked.
fn dedigivolve_two_opponents(ctx: &Ctx) -> RunResult {
    let cands = ctx.all_digimons(Filter::opponent_digimon());
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let n = 2.min(cands.len()) as u8;
    let ops = Simultaneous::DeDigivolve {
        targets: ctx.pick_from_iids_prompt(cands, n, n, &DEDIGIVOLVE_PICK)?,
        max: 2,
    }
    .into_ops();
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

/// "a card with [Apocalymon] in its name" — the digivolve-into restriction target.
fn into_apocalymon(d: LiveCard<'_>) -> bool {
    query::PRINTED_1.matches(&d)
}

/// effect[3] `[On Deletion]`: if the controller has no BLACK face-up security card, place this card
/// face up as the bottom security card.
fn on_deletion_faceup_security(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let has_black_faceup = ctx.game.security_face_up(p).any(|(_, c)| {
        ctx.registry
            .get(c)
            .is_some_and(|d| d.printed_colors().contains(&Color::Black))
    });
    if has_black_faceup {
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
    number: "EX10-035",
    name: "ムゲンドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    traits: &[crate::TypeTrait::MACHINE, crate::TypeTrait::DARK_MASTERS],
    // [All Turns] this Digimon can only digivolve into [Apocalymon] (M10, source-side restriction).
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
                "[On Play] [When Attacking] ＜De-Digivolve 2＞ 2 of your opponent's Digimon.",
                "【登場時】【アタック時】相手のデジモン2体を≪退化2≫。",
                "【登場時】【攻擊時】將對方2隻數碼寶貝《退化2》。",
                "【登场时】【攻击时】将对方的2只数码宝贝《退化2》。",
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
                "[On Deletion] If you have no black face-up security cards, place this Digimon face up as the bottom security card.",
                "【消滅時】自分のセキュリティに黒の表向きのカードがないなら、このデジモンをセキュリティの下に表向きで置く。",
                "【消滅時】若我方安全區沒有正面朝上的黑色卡片，將此數碼寶貝正面朝上放置在安全區下面。",
                "【消灭时】若我方安防区中没有正面朝上的黑色卡牌，则将此数码宝贝正面朝上置于安防区最下方。",
            ),
        },
        EffectText {
            passive: &[PassiveEffectRef::DigivolveInto(0)],
            id: "upper-review",
            registrations: &[],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] This Digimon can only digivolve into [Apocalymon].",
                "【お互いのターン】このデジモンは「アポカリモン」にしか進化できない。",
                "【雙方回合】此數碼寶貝只能進化成「啟示錄獸」。",
                "【双方的回合】此数码宝贝只能进化成“启示录兽”。",
            ),
        },
    ],
    effects: &[
        // [0] {Hand}[Main] cost-reduced play and its own end-of-turn delete.
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: Some(EffectCondition::AtActivation(hand_main_available)),
            run: |ctx| main_play_reduced(ctx),
        }),
        // [1]/[2] [On Play]/[When Attacking] ＜De-Digivolve 2＞ 2 opp Digimon.
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| dedigivolve_two_opponents(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| dedigivolve_two_opponents(ctx),
            },
        ),
        // [3] [On Deletion] face-up bottom security if no black face-up security.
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

    // A [Dark Masters]-trait Digimon (satisfies the DM gate).
    static DM_DIGI: CardDef = CardDef {
        number: "T-DM",
        name: "ピエモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        traits: &[crate::TypeTrait::DARK_MASTERS],
        ..CardDef::EMPTY
    };
    // A non-[Dark Masters] Digimon (breaks the DM gate).
    static PLAIN: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // An opponent Digimon with 2 under-cards (a ＜De-Digivolve 2＞ target).
    static OPP_TOP: CardDef = CardDef {
        number: "T-OPPT",
        name: "OppTopmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static OPP_UNDER: CardDef = CardDef {
        number: "T-OPPU",
        name: "OppUndermon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A Lv.3 top card — §16-12's floor, so a stack wearing it gives up nothing.
    static OPP_L3: CardDef = CardDef {
        number: "T-OPP3",
        name: "OppRookiemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // An [Apocalymon]-name digivolve target.
    static APOCALYMON: CardDef = CardDef {
        number: "T-APOC",
        name: "アポカリモン",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(7),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(20),
        digivolve: &[DigivolveReq {
            colors: &[Color::Black],
            level: Some(6),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static PLAIN_TARGET: CardDef = CardDef {
        number: "T-PT",
        name: "ムゲンドラモン X",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(7),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(20),
        digivolve: &[DigivolveReq {
            colors: &[Color::Black],
            level: Some(6),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 100;
        g
    }

    #[test]
    fn data_lines() {
        assert_eq!(CARD.level, 6);
        assert_eq!(CARD.digivolve.len(), 0, "no printed digivolve line");
        assert!(
            CARD.traits
                .iter()
                .copied()
                .map(crate::TypeTrait::as_str)
                .collect::<Vec<_>>()
                .contains(&"ダークマスターズ")
        );
        assert_eq!(CARD.effects[0].active_at, ActiveAt::Hand);
        assert!(
            CARD.digivolve_into.is_some(),
            "can only digivolve into [Apocalymon]"
        );
        assert_eq!(CARD.effects.len(), 4);
    }

    // {Hand}[Main] uses the declared hand index, even when another copy is earlier in hand.
    #[test]
    fn hand_main_reduced_play_schedules_its_actual_result() {
        let reg = Registry::new(vec![&CARD, &DM_DIGI, &PLAIN]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-DM"]));
        g.players[0].hand = vec!["EX10-035".into(), "EX10-035".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::ActivateHandMain {
                player: 0,
                hand_idx: 1,
            },
            &[Answer::Bool(true)],
        );
        let c = e.committed();
        assert_eq!(c.memory, 10 - 6, "the formal hand-main play costs 11 − 5");
        assert_eq!(
            c.players[0].hand,
            vec!["EX10-035".to_string()],
            "the earlier copy was not consumed"
        );
        let played = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("EX10-035"))
            .expect("activated copy played");
        assert!(
            c.pending_eot_deletes.iter().any(|d| d.iid == played.iid),
            "only the actual hand-main result is scheduled"
        );
        let mut declined = base_game();
        declined.players[0].battle.push(inst(1, &["T-DM"]));
        declined.players[0].hand.push("EX10-035".into());
        let mut e = Engine::new(declined, &reg);
        act_scripted(
            &mut e,
            Action::ActivateHandMain {
                player: 0,
                hand_idx: 0,
            },
            &[Answer::Bool(false)],
        );
        assert!(
            e.committed().players[0]
                .hand
                .iter()
                .any(|c| c == "EX10-035")
                && e.committed().pending_eot_deletes.is_empty(),
            "declining the hand-main gate neither plays nor schedules"
        );
        let mut blocked = base_game();
        blocked.players[0].battle.push(inst(1, &["T-DM"]));
        blocked.players[0].hand.push("EX10-035".into());
        blocked.cant_play_digimon_by_effect = Some(0);
        let mut e = Engine::new(blocked, &reg);
        act_scripted(
            &mut e,
            Action::ActivateHandMain {
                player: 0,
                hand_idx: 0,
            },
            &[Answer::Bool(true)],
        );
        assert!(
            e.committed().players[0]
                .hand
                .iter()
                .any(|c| c == "EX10-035")
                && e.committed().pending_eot_deletes.is_empty(),
            "a blocked effect play schedules nobody"
        );
        let mut g2 = base_game();
        g2.players[0].battle.push(inst(1, &["T-PLN"]));
        g2.players[0].hand.push("EX10-035".into());
        assert!(
            !crate::legal_actions(&g2, &reg)
                .expect("board query settles")
                .contains(&Action::ActivateHandMain {
                    player: 0,
                    hand_idx: 0
                })
        );
    }

    // [On Play] ＜De-Digivolve 2＞ 2 opponent Digimon (via the real engine).
    #[test]
    fn on_play_dedigivolves_two_opponents() {
        let reg = Registry::new(vec![&CARD, &OPP_TOP, &OPP_UNDER, &PLAIN]);
        let mut g = base_game();
        g.players[0].hand = vec!["EX10-035".into()];
        // Two opp Digimon each with an under-card (so a ＜De-Digivolve 2＞ actually peels).
        g.players[1].battle.push(inst(10, &["T-OPPU", "T-OPPT"]));
        g.players[1].battle.push(inst(11, &["T-OPPU", "T-OPPT"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                // ONE window declares both targets ("2 of your opponent's Digimon").
                DecisionKind::ChooseDigimon { options, .. }
                    if options.contains(&10) && options.contains(&11) =>
                {
                    e.answer_choice(Answer::Iids(vec![10, 11]))
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                // §16-12: declare the full peel (what the engine used to do on its own).
                DecisionKind::ChooseNumber { max, .. } => e.answer_choice(Answer::Number(max)),
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        let c = e.committed();
        assert!(
            c.pending_eot_deletes.is_empty(),
            "a regular play does not use the hand-main delete clause"
        );
        // Both opp Digimon lost their under-card (de-digivolved to the base).
        assert_eq!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .map(|i| i.stack().len()),
            Some(1),
            "opp 10 de-digivolved"
        );
        assert_eq!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 11)
                .map(|i| i.stack().len()),
            Some(1),
            "opp 11 de-digivolved"
        );
    }

    // box #2 [When Attacking]: ＜De-Digivolve 2＞ 2 opponent Digimon, via a real attack.
    #[test]
    fn when_attacking_dedigivolves_two_opponents() {
        let reg = Registry::new(vec![&CARD, &OPP_TOP, &OPP_UNDER]);
        let mut g = base_game();
        let mut machine = inst(1, &["EX10-035"]);
        machine.entered_turn = 1; // not summoning-sick
        g.players[0].battle.push(machine);
        g.players[1].battle.push(inst(10, &["T-OPPU", "T-OPPT"]));
        g.players[1].battle.push(inst(11, &["T-OPPU", "T-OPPT"]));
        g.players[1].security = vec!["T-OPPU".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                // ONE window declares both targets ("2 of your opponent's Digimon").
                DecisionKind::ChooseDigimon { options, .. }
                    if options.contains(&10) && options.contains(&11) =>
                {
                    e.answer_choice(Answer::Iids(vec![10, 11]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                // §16-12: declare the full peel (what the engine used to do on its own).
                DecisionKind::ChooseNumber { max, .. } => e.answer_choice(Answer::Number(max)),
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .map(|i| i.stack().len()),
            Some(1),
            "opp 10 de-digivolved by [When Attacking]"
        );
        assert_eq!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 11)
                .map(|i| i.stack().len()),
            Some(1),
            "opp 11 de-digivolved by [When Attacking]"
        );
    }

    // The ＜De-Digivolve 2＞ window has to MARK the targets that picking would waste.
    // The marker comes from a dry run that answers the pick and reads the refusal the resulting op
    // recorded, so it exists only while nothing stands between this pick and its ops. Splitting the
    // two targets back into two consecutive single-target picks pauses the dry run at question two
    // with no op attempted, and all three options go out unmarked.
    // Driven by the `[On Play]` copy rather than the `[When Attacking]` one on purpose: an attack
    // resolves on through the security check, and a probe whose run reveals cards is suppressed
    // wholesale (a warning that depended on hidden content would leak it). The `[On Play]` route
    // reaches the same body with nothing revealed.
    #[test]
    fn dedigivolve_window_marks_the_targets_it_cannot_affect() {
        let reg = Registry::new(vec![&CARD, &OPP_TOP, &OPP_UNDER, &OPP_L3]);
        let mut g = base_game();
        g.players[0].hand = vec!["EX10-035".into()];
        g.players[1].battle.push(inst(10, &["T-OPPT"])); // one card → nothing to peel
        g.players[1].battle.push(inst(11, &["T-OPPT", "T-OPP3"])); // Lv.3 on top → §16-12 floor
        g.players[1].battle.push(inst(12, &["T-OPPU", "T-OPPT"])); // really loses a card
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        // Step past the §15-4-3 picker (both `[On Play]` boxes are pending); the window under test
        // is the target pick.
        while let Some(DecisionKind::ChoosePendingEffect { options }) =
            e.decision().map(|d| d.kind.selection_kind().clone())
        {
            r = e.answer_choice(Answer::Number(options.len() as i32));
        }
        assert_eq!(r, StepResult::AwaitDecision);
        assert_eq!(
            e.decision().map(|d| d.kind.selection_kind().clone()),
            Some(DecisionKind::ChooseDigimon {
                options: vec![10, 11, 12],
                min: 2,
                max: 2,
                allow_none: false,
            }),
            "one window for the two targets the card names at once"
        );
        assert_eq!(
            probe_reasons(&e),
            vec![
                Some(NoEffectReason::NothingToPeel),
                Some(NoEffectReason::BelowFloor),
                None,
            ],
        );
    }

    // digivolve_into: only [Apocalymon] is a legal digivolve target.
    #[test]
    fn only_digivolves_into_apocalymon() {
        assert!(
            into_apocalymon(LiveCard::loose(&APOCALYMON)),
            "[Apocalymon] is a legal target"
        );
        assert!(
            !into_apocalymon(LiveCard::loose(&PLAIN_TARGET)),
            "a non-[Apocalymon] card is not"
        );
        let reg = Registry::new(vec![&CARD, &APOCALYMON, &PLAIN_TARGET]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX10-035"]));
        g.players[0].hand = vec!["T-PT".into(), "T-APOC".into()];
        let sim = crate::sim::Reader::new(&g, &reg);
        assert!(
            !sim.can_digivolve(0, 0, 1),
            "can't digivolve into a non-[Apocalymon]"
        );
        assert!(
            sim.can_digivolve(0, 1, 1),
            "CAN digivolve into [Apocalymon]"
        );
    }

    // [On Deletion]: no black face-up security → place self face up as the bottom security card.
    #[test]
    fn on_deletion_places_faceup_when_no_black_faceup() {
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = base_game();
        // The deletion has already completed into the trash when [On Deletion] resolves.
        g.players[0].trash = vec!["T-PLN".into(), "EX10-035".into()];
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX10-035".into()),
            0,
            crate::LiveEvent::Deleted {
                members: vec![crate::DeletionData {
                    battle_opponent: None,
                    iid: 1,
                    top: "EX10-035".into(),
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
        )
        .test_from_trash(1);
        assert!(
            matches!(on_deletion_faceup_security(&ctx).expect("no pause"),
            crate::OutcomeData::Sequence(ref ops) if ops.iter().any(|o| matches!(
                o,
                crate::OpData::ToSecurityFromTrash { player: 0, index: 1, top: false, face_up: true }
            ))),
            "no black face-up security → the just-trashed copy goes face up to the security bottom"
        );
    }

    // [On Deletion] REVERT-PROOF: a black face-up security card already present → no placement.
    #[test]
    fn on_deletion_skips_with_black_faceup_security() {
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX10-035"]));
        // A black face-up security card (PLAIN is black).
        g.players[0].security = vec![SecCard::up(("T-PLN".to_string()).into())];
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX10-035".into()),
            0,
            crate::LiveEvent::Deleted {
                members: vec![crate::DeletionData {
                    battle_opponent: None,
                    iid: 1,
                    top: "EX10-035".into(),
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
        );
        assert!(
            matches!(
                on_deletion_faceup_security(&ctx).expect("no pause"),
                crate::OutcomeData::Nothing
            ),
            "an existing black face-up security card → no placement"
        );
    }

    // A p0 Digimon whose [Main] deletes iid 1 — the deletion source for box #3.
    static KILLER: CardDef = CardDef {
        number: "T-KILL",
        name: "Killermon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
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

    // box #3 [On Deletion] (REAL drive): the deleted Machinedramon leaves the trash and becomes the
    // face-up BOTTOM security card. The box used to emit `Op::PlaceThisCardFaceUpOnSecurityBottom`,
    // an option-use marker that `apply_op` no-ops — the board never changed, and the pure-handler
    // tests above could not see it because they only inspect the returned op.
    #[test]
    fn on_deletion_real_places_faceup_bottom_security() {
        let reg = Registry::new(vec![&CARD, &KILLER, &PLAIN]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX10-035"]));
        g.players[0].battle.push(inst(2, &["T-KILL"]));
        // Face-DOWN security only, so the "no black face-up security" gate holds.
        g.players[0].security = vec![SecCard::down(("T-PLN".to_string()).into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                // §16-12: declare the full peel (what the engine used to do on its own).
                DecisionKind::ChooseNumber { max, .. } => e.answer_choice(Answer::Number(max)),
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Machinedramon was deleted"
        );
        let bottom = c.players[0].security.first().expect("security bottom");
        assert!(
            bottom.card == "EX10-035" && bottom.faceup,
            "it became the FACE-UP bottom security card, got {:?}",
            c.players[0].security
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "EX10-035"),
            "it left the trash, got {:?}",
            c.players[0].trash
        );
    }
}
