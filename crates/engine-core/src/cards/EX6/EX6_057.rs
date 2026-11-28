//! EX6-057 Lilithmon（リリスモン） — Purple Digimon, Lv.6, DP 11000, play cost 11, Mega, Virus,
//!   [Demon Lord]/[Seven Great Demon Lords].
//! Digivolve: Purple Lv.5: Cost 3.
//! [Effect]
//!   [On Play] [When Digivolving] Until the end of your opponent's turn, 1 of their Digimon gains
//!     "[End of Your Turn] Delete this Digimon."
//!   [All Turns] [Once Per Turn] When this Digimon would leave the battle area other than by
//!     battle, by deleting 1 level 5 or lower Digimon, prevent it from leaving.
//!   [Opponent's Turn] [Once Per Turn] When another Digimon is deleted, trash the top card of your
//!     opponent's security stack.
//! [Inherited] (none)
//! [Security] (none)
//! Q&A: Q3793 (the granted "[End of Your Turn] Delete this" is a GRANTED effect installed until the
//!   opponent's turn end — it can be chosen even on a "not affected by opponent's effects" Digimon,
//!   and applies as soon as that protection lapses; a GRANTED effect, NOT a one-shot scheduled
//!   delete, so it survives digivolve); Q3794 ("other than by battle" glossary); Q3795 (the [All
//!   Turns] prevent may delete a Lv.5-or-lower Digimon — of EITHER side — to prevent this leaving).
//!
//! Boxes (whole-card ownership):
//!
//! References: §15-7.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex6_057::GRANT_TARGET_PICK;
use crate::decision::prompt::catalog::ex6_057::PREVENT_DELETE_PICK;
use crate::decision::prompt::catalog::ex6_057::PREVENT_GATE;

/// `[On Play]`/`[When Digivolving]`: grant 1 opponent Digimon the granted `[End of Your Turn]
/// Delete this` body until the opponent's turn ends (Q3793).
fn on_play_when_digivolving(ctx: &Ctx) -> RunResult {
    if let Some(target) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &GRANT_TARGET_PICK)?
    {
        return Ok(Outcome::Sequence(vec![Op::GrantEffect {
            targets: vec![target],
            source: "EX6-057".to_string(),
            effect_idx: 2, // the granted [End of Your Turn] Delete-this body below
            expires: until_their_turn_end(ctx),
        }]));
    }
    Ok(Outcome::Nothing)
}

/// GRANTED body (`ActiveAt::Granted`, `When::EndOfTurn`): the host (an opponent Digimon) deletes
/// itself — but ONLY at the end of ITS OWNER's turn ("[End of Your Turn]" from the owner's view).
fn granted_delete_self(ctx: &Ctx) -> RunResult {
    let Some(host) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let owner = crate::find_instance(ctx.game, &host).map(|(p, _)| p);
    if owner != Some(ctx.game.turn()) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Delete { iid: host }]))
}

/// `[All Turns][OPT]` printed prevent: when THIS Digimon would leave OTHER THAN BY BATTLE, by
/// deleting 1 Lv.5-or-lower Digimon (any side, Q3795), prevent the leave.
static PRINTED_LEAVE_PREVENT_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Event::WouldLeave { iid, battle, .. } = ctx.event.clone() else {
            return false;
        };
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        if iid != me {
            return false; // a SELF-replacement only (the M7 board sweep must not fire it)
        }
        if battle {
            return false; // "other than by battle"
        }
        // The §15-7 cost pool: any Lv.5-or-lower Digimon (either side — "1 level 5 or lower Digimon",
        // Q3795). Offer the labeled yes/no only when a payable cost exists.
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PREVENT_GATE),
        payment: CostPlan::One(CostPart::DeleteField {
            may_decline: false,
            candidates: |ctx| ctx.all_digimons(Filter::any_digimon().max_level(5)),
            read: None,
            prompt: &PREVENT_DELETE_PICK,
        }),
        benefit: &EffectStage::Replace(|_, _| Replace::PreventLeave),
    }),
};

/// `[Opponent's Turn][OPT]` (`When::OnAnyDeletion`): when ANOTHER Digimon is deleted, trash the top
/// card of your opponent's security stack.
fn on_another_deleted_trash_security(ctx: &Ctx) -> RunResult {
    if ctx.self_iid.clone().is_none() {
        return Ok(Outcome::Nothing);
    }
    // "[Opponent's Turn]" — only on the opponent's turn (this instance's controller is not the
    // turn player).
    if ctx.game.turn() == ctx.controller {
        return Ok(Outcome::Nothing);
    }
    if !ctx.event.deletions().iter().any(|m| {
        ctx.self_iid.clone() != Some(m.iid.clone())
            && m.facts.as_ref().is_some_and(|f| f.is_digimon)
    }) {
        return Ok(Outcome::Nothing);
    }

    let opp = 1 - ctx.controller;
    Ok(Outcome::Sequence(vec![Op::TrashSecurityTop {
        player: opp,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX6-057",
    name: "リリスモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(5),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[
        crate::TypeTrait::DEMON_LORD,
        crate::TypeTrait::SEVEN_GREAT_DEMON_LORDS,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] Until the end of your opponent's turn, 1 of their Digimon gains \"[End of Your Turn] Delete this Digimon.\"",
                "【登場時】【進化時】相手のターン終了まで、相手のデジモン1体に「【自分のターン終了時】このデジモンを消滅させる。」の効果を与える。",
                "【登場時】【進化時】在對方回合結束前，造成對方1隻數碼寶貝「【我方回合結束時】消滅此數碼寶貝。」的效果。",
                "【登场时】【进化时】直到对方的回合结束为止，给与对方的1只数码宝贝“【我方的回合结束时】消灭此数码宝贝。”效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "granted-1",
            registrations: &[2],
            section: EffectSection::Granted,
            heading: Some(PromptText::new(
                "[End of Your Turn]",
                "【自分のターン終了時】",
                "【我方回合結束時】",
                "【我方的回合结束时】",
            )),
            text: PromptText::new(
                "[End of Your Turn] Delete this Digimon.",
                "【自分のターン終了時】このデジモンを消滅させる。",
                "【我方回合結束時】消滅此數碼寶貝。",
                "【我方的回合结束时】消灭此数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[3],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When this Digimon would leave the battle area other than by battle, by deleting 1 level 5 or lower Digimon, prevent it from leaving.",
                "【お互いのターン】[ターンに1回]このデジモンがバトル以外でバトルエリアを離れるとき、Lv.5以下のデジモン1体を消滅させることで、離れない。",
                "【雙方回合】［每回合1次］此數碼寶貝因對戰以外的原因離開戰鬥區時，消滅1隻Lv.5以下的數碼寶貝，即不會離開。",
                "【双方的回合】[每回合1次]当此数码宝贝因战斗以外的方式将要离开战斗区时，可消灭1只等级不高于Lv.5的数码宝贝，并使此数码宝贝不会离开。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[4],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Opponent's Turn] [Once Per Turn]",
                "【相手のターン】[ターンに1回]",
                "【對方回合】［每回合1次］",
                "【对方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Opponent's Turn] [Once Per Turn] When another Digimon is deleted, trash the top card of your opponent's security stack.",
                "【相手のターン】[ターンに1回]他のデジモンが消滅したとき、相手のセキュリティを上から1枚破棄する。",
                "【對方回合】［每回合1次］其他數碼寶貝消滅時，從對方安全區最上面廢除1張卡片。",
                "【对方的回合】[每回合1次]当其它的数码宝贝被消灭时，丢弃对方安防区最上方的1张卡牌。",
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
                run: |ctx| on_play_when_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_when_digivolving(ctx),
            },
        ),
        // effect_idx 2 = the GRANTED [End of Your Turn] Delete-this body.
        Effect::new(
            When::EndOfTurn,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Granted,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| granted_delete_self(ctx),
            },
        ),
        Effect::staged(
            When::WouldLeave,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                stages: &PRINTED_LEAVE_PREVENT_STAGES,
            },
        ),
        Effect::new(
            When::OnAnyDeletion,
            EffectBox {
                turn: TurnScope::OpponentTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_another_deleted_trash_security(ctx),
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
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static SMALL: CardDef = CardDef {
        number: "T-SMALL",
        name: "Smallmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // An opponent Main driver that deletes the fixed iid 1 (an opponent-effect leave).
    static DEL1: CardDef = CardDef {
        number: "T-DEL1",
        name: "Del1mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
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

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 12;
        g.next_iid = 60;
        g
    }

    // [On Play] (effect index 0) AND the GRANTED [End of Your Turn] body (effect index 2) in one
    // run: a from-hand play installs the body on an opponent Digimon, and once the turn passes to
    // them their own turn end deletes it.
    #[test]
    fn on_play_grant_deletes_the_target_at_its_controllers_turn_end() {
        let reg = Registry::new(vec![&CARD, &BASE, &OPP]);
        let mut g = base_game();
        g.players[0].hand = vec!["EX6-057".into()];
        g.players[0].deck = vec!["T-BASE".into(); 5];
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        g.players[1].deck = vec!["T-OPP".into(); 5];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Iids(vec![10])],
        );
        assert!(
            e.committed().players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .is_some_and(|i| !i.installed().is_empty()),
            "the opponent Digimon carries the granted body"
        );
        // Hand the turn over, then let the opponent end their own turn: the granted
        // "[End of Your Turn] Delete this Digimon" resolves on THEIR turn end.
        act_scripted(&mut e, Action::Pass, &[]);
        act_scripted(&mut e, Action::Pass, &[]);
        assert!(
            !e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "the granted [End of Your Turn] body deleted it"
        );
    }

    // [When Digivolving]: grant 1 opponent Digimon the [End of Your Turn] Delete body (Q3793 — an
    // installed granted effect that survives to the opponent's turn end).
    #[test]
    fn grants_end_of_turn_delete_to_opponent() {
        let reg = Registry::new(vec![&CARD, &BASE, &OPP]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-BASE"]));
        g.players[0].hand = vec!["EX6-057".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"]));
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
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("opp");
        assert!(
            opp.installed().iter().any(|ins| ins.source == "EX6-057"),
            "the [End of Your Turn] Delete body was granted to the opponent Digimon"
        );
    }

    // [All Turns][OPT] prevent: an opponent-effect delete is prevented by deleting a Lv.5-or-lower
    // Digimon (Q3795 — here our own small one).
    #[test]
    fn prevent_by_deleting_level_5_or_lower() {
        let reg = Registry::new(vec![&CARD, &SMALL, &DEL1]);
        let mut g = base_game();
        g.turn = 1; // opponent's turn — they activate the deleter
        g.players[0].battle.push(inst(1, &["EX6-057"]));
        g.players[0].battle.push(inst(2, &["T-SMALL"])); // a Lv.4 Digimon to delete as the cost
        g.players[1].battle.push(inst(9, &["T-DEL1"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 9 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "Lilithmon didn't leave"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the Lv.4 cost Digimon was deleted"
        );
    }

    // Prevent is unavailable on a BATTLE deletion ("other than by battle").
    #[test]
    fn prevent_not_offered_on_battle_deletion() {
        let reg = Registry::new(vec![&CARD, &SMALL]);
        let no_answers: [Answer; 0] = [];
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX6-057"]));
        g.players[0].battle.push(inst(2, &["T-SMALL"]));
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX6-057".into()),
            0,
            crate::LiveEvent::WouldLeave {
                iid: 1,
                by_player: None,
                battle: true, // a battle deletion → the prevent must not fire
                kind: LeaveKind::default(),
            },
            When::WouldLeave,
            None,
            None,
            None,
            &no_answers,
            0,
        ))
        .test_activation();
        assert!(
            matches!(
                CARD.effects[3].test_run(&ctx).expect("no pause"),
                crate::OutcomeData::Nothing
            ),
            "a battle deletion is not prevented"
        );
    }

    // [Opponent's Turn][OPT]: when ANOTHER Digimon is deleted on the opponent's turn, trash the top
    // of the opponent's security. Drive the body via Ctx::new (a deletion event).
    #[test]
    fn another_deletion_trashes_opponent_security_on_opp_turn() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let answers: [Answer; 0] = [];
        let mut g = base_game();
        g.turn = 1; // the opponent's turn (Lilithmon's controller is p0 → not the turn player)
        g.players[0].battle.push(inst(1, &["EX6-057"]));
        g.players[1].security = vec!["T-OPP".into(), "T-OPP".into()];
        g.players[1].battle.push(inst(20, &["T-OPP"]));
        let facts = crate::state::CardAtEvent::capture(&g, &reg, 20);
        g.players[1].battle.pop();
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX6-057".into()),
            0,
            crate::LiveEvent::Deleted {
                members: vec![crate::DeletionData {
                    battle_opponent: None,
                    iid: 20,
                    top: "T-OPP".into(),
                    owner: 1,
                    cause: Cause::Effect,
                    had_digivolution: false,
                    digivolution_cards: Vec::new(),

                    facts,
                    by: None,
                }],
            },
            When::OnAnyDeletion,
            None,
            None,
            None,
            &answers,
            0,
        );
        match on_another_deleted_trash_security(&ctx).expect("no pause") {
            crate::OutcomeData::Sequence(ops) => assert!(
                ops.iter()
                    .any(|op| matches!(op, crate::OpData::TrashSecurityTop { player: 1, n: 1 })),
                "trashes the top of the opponent's security, got {ops:?}"
            ),
            other => panic!("expected ops, got {other:?}"),
        }

        // On OUR turn the [Opponent's Turn] gate is closed → nothing.
        let mut g2 = base_game();
        g2.turn = 0; // our own turn
        g2.players[0].battle.push(inst(1, &["EX6-057"]));
        g2.players[1].security = vec!["T-OPP".into()];
        let ctx2 = Ctx::test_new(
            &g2,
            &reg,
            Some(1),
            Some("EX6-057".into()),
            0,
            crate::LiveEvent::Deleted {
                members: vec![crate::DeletionData {
                    battle_opponent: None,
                    iid: 20,
                    top: "T-OPP".into(),
                    owner: 1,
                    cause: Cause::Effect,
                    had_digivolution: false,
                    digivolution_cards: Vec::new(),

                    facts: None,
                    by: None,
                }],
            },
            When::OnAnyDeletion,
            None,
            None,
            None,
            &answers,
            0,
        );
        assert!(
            matches!(
                on_another_deleted_trash_security(&ctx2).expect("no pause"),
                crate::OutcomeData::Nothing
            ),
            "on our own turn the [Opponent's Turn] box does nothing"
        );
    }
}
