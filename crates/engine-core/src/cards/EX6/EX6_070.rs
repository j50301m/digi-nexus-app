//! EX6-070 Phantom Pain（ファントムペイン） — Purple Option, play cost 4.
//! [Effect]
//!   [Main] Until the end of your opponent's turn, 1 of their Digimon gains "[End of Your Turn]
//!     Delete this Digimon." Then, place this card in the battle area.
//!   [End of Opponent's Turn] If you have a Digimon with [Lilithmon] in its name, ＜Delay＞.
//!     ・Delete 1 of your opponent's unsuspended Digimon.
//! [Inherited] (none — Options have no inherited box)
//! [Security] [Security] Delete 1 of your opponent's unsuspended Digimon.
//! Q&A: Q3820 — the granted "[End of Your Turn] Delete this Digimon" is a GRANTED effect installed on
//!   the target until the end of the opponent's turn (it can be chosen even on a Digimon that is
//!   "not affected by opponent's effects" — as soon as that protection lapses the grant applies, and
//!   it is deleted at the [End of Your Turn] timing). This mandates a GRANTED effect with an
//!   until-their-turn-end expiry (NOT a one-shot scheduled delete) — it survives digivolve.
//!
//! Whole-card ownership. Boxes:
//!
//! - effect[3] `[Security]`: delete 1 of your opponent's unsuspended Digimon (a single labeled pick).
//!
//! References: §16-17.

use crate::card_query::catalog::ex6_070 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex6_070::DELAY_DELETE_PICK;
use crate::decision::prompt::catalog::ex6_070::DELAY_GATE;
use crate::decision::prompt::catalog::ex6_070::GRANT_TARGET_PICK;
use crate::decision::prompt::catalog::ex6_070::SEC_DELETE_PICK;

/// `[Main]`: grant 1 opponent Digimon the granted `[End of Your Turn] Delete this` body until the
/// opponent's turn ends, then place this Option in battle.
fn main_grant_place(ctx: &Ctx) -> RunResult {
    let mut ops: Vec<Op> = Vec::new();
    if let Some(target) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &GRANT_TARGET_PICK)?
    {
        ops.push(Op::GrantEffect {
            targets: vec![target],
            source: "EX6-070".to_string(),
            effect_idx: 1, // the granted [End of Your Turn] Delete-this body below
            expires: until_their_turn_end(ctx),
        });
    }
    ops.push(Op::PlaceThisOptionInBattle);
    Ok(Outcome::Sequence(ops))
}

/// GRANTED body (`ActiveAt::Granted`, `When::EndOfTurn`): the host (an opponent Digimon) deletes
/// itself — but ONLY at the end of ITS OWNER's turn ("[End of Your Turn]" from the owner's view).
fn granted_delete_self(ctx: &Ctx) -> RunResult {
    let Some(host) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "[End of Your Turn]" = the end of the granted Digimon's OWNER's turn. Only fire on that turn.
    let owner = crate::find_instance(ctx.game, &host).map(|(p, _)| p);
    if owner != Some(ctx.game.turn()) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Delete { iid: host }]))
}

/// `[End of Opponent's Turn]` triggered ＜Delay＞: if you have a [Lilithmon]-named Digimon, trash this
/// Option (the §16-17 activation cost) to delete 1 of your opponent's unsuspended Digimon.
const DELAY_DELETE_UNSUSPENDED_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // §16-17 ＜Delay＞ same-turn lock (can't activate the turn this Option entered the battle area).
        if ctx
            .game
            .instance(&me)
            .is_none_or(|__i| __i.entered_turn() == ctx.game.turn_count())
        {
            return false;
        }
        // "If you have a Digimon with [Lilithmon] in its name" — reads the EFFECTIVE name.
        if ctx
            .all_digimons(Filter::your_digimon().matches_name(&query::NAME_CONTAINS_LILITHMON))
            .is_empty()
        {
            return false;
        }
        // §16-17: ＜Delay＞ is OPTIONAL and its activation cost is trashing this card, so nothing happens
        // until the controller opts in. §15-7-5: that cost stands on its own — whether the opponent has an
        // unsuspended Digimon to delete is read afterwards.

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::Delay,
        offer: CostOffer::Optional(&DELAY_GATE),
        payment: CostPlan::One(CostPart::TrashSelfOption),
        benefit: &EffectStage::Process(|ctx, _| {
            let Some(victim) = ctx.pick_digimon_prompt(
                Filter::opponent_digimon().suspended(false),
                false,
                &DELAY_DELETE_PICK,
            )?
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::Delete { iid: victim }]))
        }),
    }),
};

/// `[Security]`: delete 1 of your opponent's unsuspended Digimon.
fn security_delete_unsuspended(ctx: &Ctx) -> RunResult {
    if let Some(victim) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().suspended(false),
        false,
        &SEC_DELETE_PICK,
    )? {
        return Ok(Outcome::Sequence(vec![Op::Delete { iid: victim }]));
    }
    Ok(Outcome::Nothing)
}

pub static CARD: CardDef = CardDef {
    number: "EX6-070",
    name: "ファントムペイン",
    card_type: CardType::Option,
    colors: &[Color::Purple],
    play_cost: CardNumber::new(4),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-1",
            registrations: &[3],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Delete 1 of your opponent's unsuspended Digimon.",
                "【セキュリティ】アクティブ状態の相手のデジモン1体を消滅させる。",
                "【安全區】消滅對方1隻活動狀態的數碼寶貝。",
                "【安防】消灭对方1只活跃状态的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] Until the end of your opponent's turn, 1 of their Digimon gains \"[End of Your Turn] Delete this Digimon.\" Then, place this card in the battle area.",
                "【メイン】相手のターン終了まで、相手のデジモン1体に「【自分のターン終了時】このデジモンを消滅させる。」の効果を与える。その後、このカードをバトルエリアに置く。",
                "【主要】在對方回合結束前，造成對方1隻數碼寶貝「【我方回合結束時】消滅此數碼寶貝。」的效果。之後，將這張卡片放置在戰鬥區。",
                "【主要】直到对方的回合结束为止，给与对方的1只数码宝贝“【我方的回合结束时】消灭此数码宝贝。”效果。此后，将此卡牌置于战斗区。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Opponent’s Turn]",
                "【相手のターン終了時】",
                "【對方回合結束時】",
                "【对方的回合结束时】",
            )),
            text: PromptText::new(
                "[End of Opponent’s Turn] If you have a Digimon with [Lilithmon] in its name, ＜Delay＞.・Delete 1 of your opponent's unsuspended Digimon.",
                "【相手のターン終了時】名称に「リリスモン」を含む自分のデジモンがいるなら、≪ディレイ≫。・アクティブ状態の相手のデジモン1体を消滅させる。",
                "【對方回合結束時】若場上存在我方名稱包含「莉莉絲獸」的數碼寶貝，《延遲》。・消滅對方1隻活動狀態的數碼寶貝。",
                "【对方的回合结束时】若我方场上存在名称中包含“莉莉丝兽”的数码宝贝，则《延迟》。\n·消灭对方1只活跃状态的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "granted-1",
            registrations: &[1],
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
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_grant_place(ctx),
        }),
        // effect_idx 1 = the GRANTED [End of Your Turn] Delete-this body (ActiveAt::Granted keeps it
        // out of the printed sweeps; it fires only once installed onto an opponent Digimon).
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
            When::EndOfOpponentTurn,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &DELAY_DELETE_UNSUSPENDED_STAGES,
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_delete_unsuspended(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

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
    static OPP2: CardDef = CardDef {
        number: "T-OPP2",
        name: "Oppmon2",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static LILITH: CardDef = CardDef {
        number: "T-LIL",
        name: "リリスモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        traits: &[crate::TypeTrait::SEVEN_GREAT_DEMON_LORDS],
        ..CardDef::EMPTY
    };
    // A plain purple field Digimon for the user — satisfies the §4-22 colour requirement to use the
    // Option WITHOUT being a [Lilithmon] (so the [End of Opponent's Turn] ＜Delay＞ stays inert).
    static MINE: CardDef = CardDef {
        number: "T-MINE",
        name: "Minemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Security] (effect index 3): a checked copy deletes 1 unsuspended opponent Digimon (the
    // attacker suspended to attack, so only the bystander is a candidate).
    #[test]
    fn security_deletes_one_unsuspended_opponent() {
        let reg = Registry::new(vec![&CARD, &OPP, &OPP2]);
        let mut g = Game::new();
        g.turn = 1; // the opponent's turn; memory 0 keeps it from ending (§6-1-4)
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 40;
        g.players[1].battle.push(inst(1, &["T-OPP"])); // the attacker (suspends to attack)
        g.players[1].battle.push(inst(2, &["T-OPP2"])); // unsuspended bystander
        g.players[0].security = vec!["EX6-070".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[Answer::Iids(vec![2])],
        );
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 2),
            "the unsuspended opponent Digimon was deleted"
        );
    }

    // [Main]: grant 1 opponent Digimon the [End of Your Turn] Delete body, then place the Option in
    // battle; at the end of the OPPONENT's turn, the granted Digimon deletes itself (Q3820).
    #[test]
    fn main_grants_end_of_turn_delete_and_it_fires_on_opp_turn_end() {
        let reg = Registry::new(vec![&CARD, &OPP, &MINE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["EX6-070".into()];
        g.players[0].battle.push(inst(1, &["T-MINE"])); // §4-22: a purple field card to use the Option
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        g.players[1].security = vec![];
        // The turn draw needs a card: an empty deck is a §1-2-3-2 loss at the draw phase.
        g.players[0].deck = vec!["T-MINE".into(); 2];
        g.players[1].deck = vec!["T-OPP".into(); 2];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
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
        {
            let c = e.committed();
            let opp = c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .expect("opp");
            assert!(
                opp.installed().iter().any(|ins| ins.source == "EX6-070"),
                "the [End of Your Turn] Delete body was granted to the opponent Digimon"
            );
            assert!(
                c.players[0]
                    .battle
                    .iter()
                    .any(|i| i.stack_top().map(String::as_str) == Some("EX6-070")),
                "the Option was placed in battle"
            );
        }
        // Pass to the opponent's turn, then run it out to its end (the granted delete fires).
        let mut r = e.act(Action::Pass);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        // Advance the opponent's turn to its end phase so the granted [End of Turn] resolves.
        let mut r = e.act(Action::Pass);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the granted [End of Your Turn] deleted the opponent Digimon at the opponent's turn end"
        );
    }

    // [Security]: delete 1 of the opponent's unsuspended Digimon (drive the body via Ctx::new).
    #[test]
    fn security_deletes_unsuspended_opponent() {
        let reg = Registry::new(vec![&CARD, &OPP, &OPP2]);
        let mut g = Game::new();
        g.turn = 1; // opponent (p1) attacking → p0's security is being checked
        g.next_iid = 30;
        // p0 (the defender) is the security owner / controller of the [Security] effect; the "opponent"
        // is p1. Give p1 an unsuspended Digimon and a suspended one.
        let mut susp = inst(11, &["T-OPP2"]);
        susp.suspended = true;
        g.players[1].battle.push(inst(10, &["T-OPP"])); // unsuspended → deletable
        g.players[1].battle.push(susp); // suspended → NOT deletable
        let answers = [Answer::Iids(vec![10])];
        let ctx = Ctx::test_new(
            &g,
            &reg,
            None,
            Some("EX6-070".into()),
            0, // controller = p0 (the security owner)
            crate::LiveEvent::InvokedOnPlay { iid: 1 },
            When::Security,
            None,
            Some((0, 0)),
            None,
            &answers,
            0,
        );
        match security_delete_unsuspended(&ctx).expect("no pause") {
            crate::OutcomeData::Sequence(ops) => assert!(
                ops.iter().any(|op| matches!(&(op), crate::OpData::Delete {
                        iid: expected_instance_0
                    } if expected_instance_0.eq(&ctx.game.test_reference(10)))),
                "the [Security] deletes the unsuspended opponent Digimon, got {ops:?}"
            ),
            other => panic!("expected ops, got {other:?}"),
        }
    }

    // effect[2] END-TO-END: the placed Option's `[End of Opponent's Turn]` ＜Delay＞ fires off the real
    // turn-end emit when the opponent passes. The `Ctx::new` test below never proves the field scan
    // reaches a battle-area OPTION at all.
    #[test]
    fn delay_fires_on_the_real_opponent_turn_end() {
        let reg = Registry::new(vec![&CARD, &OPP, &LILITH, &MINE]);
        let mut g = Game::new();
        g.turn = 1; // the opponent's turn — passing ends it and fires p0's [End of Opponent's Turn]
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -3; // §16-16: the memory sits on the TURN player's (p1's) side
        g.next_iid = 30;
        let mut opt = inst(1, &["EX6-070"]).with_effect_placement();
        opt.entered_turn = 5; // §16-17: placed on an earlier turn, so the ＜Delay＞ lock is cleared
        g.players[0].battle.push(opt);
        g.players[0].battle.push(inst(2, &["T-LIL"])); // our [Lilithmon]
        g.players[0].deck = vec!["T-MINE".into(), "T-MINE".into()];
        g.players[0].security = vec!["T-MINE".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"])); // an unsuspended opponent Digimon
        g.players[1].deck = vec!["T-OPP".into(), "T-OPP".into()];
        g.players[1].security = vec!["T-OPP".into()];
        let mut e = Engine::new(g, &reg);
        // Record the pause SHAPE, not just the board it leaves behind: a wrong-typed answer is
        // re-asked rather than rejected, so a script alone would still spend both answers on a
        // single pick if the §16-17 gate went missing.
        let mut kinds: Vec<DecisionKind> = Vec::new();
        act_scripted_with(
            &mut e,
            Action::Pass,
            &[Answer::Bool(true), Answer::Iids(vec![10])],
            |d| kinds.push(d.kind.selection_kind().clone()),
        );
        assert!(
            matches!(
                kinds.first(),
                Some(DecisionKind::YesNo | DecisionKind::Confirm)
            ),
            "§16-17 ＜Delay＞ is optional: the activation gate is the run's FIRST question, got {kinds:?}"
        );
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the ＜Delay＞ deleted the unsuspended opponent Digimon"
        );
        // §16-17: activating a ＜Delay＞ TRASHES the card — without this cost the placed Option would
        // sit in the battle area forever and delete another Digimon every single opponent turn end.
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the ＜Delay＞ activation cost removed this Option from the battle area"
        );
        assert!(
            c.players[0].trash.iter().any(|card| card == "EX6-070"),
            "the trashed Option is in its owner's trash, got {:?}",
            c.players[0].trash
        );
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 2),
            "our [Lilithmon] — the box's own condition — is untouched"
        );
    }

    // §16-17 ＜Delay＞ is OPTIONAL: declining the activation gate keeps the Option in the battle area
    // and deletes nothing (the counterpart to the paid activation above).
    #[test]
    fn declining_the_delay_keeps_the_option_and_deletes_nothing() {
        let reg = Registry::new(vec![&CARD, &OPP, &LILITH, &MINE]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -3;
        g.next_iid = 30;
        let mut opt = inst(1, &["EX6-070"]).with_effect_placement();
        opt.entered_turn = 5;
        g.players[0].battle.push(opt);
        g.players[0].battle.push(inst(2, &["T-LIL"]));
        g.players[0].deck = vec!["T-MINE".into(), "T-MINE".into()];
        g.players[0].security = vec!["T-MINE".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        g.players[1].deck = vec!["T-OPP".into(), "T-OPP".into()];
        g.players[1].security = vec!["T-OPP".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::Pass, &[Answer::Bool(false)]);
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "declining the ＜Delay＞ deletes nothing"
        );
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "declining the ＜Delay＞ does not pay its trash-this-card cost"
        );
    }

    // §15-7-5: no unsuspended opponent Digimon does not hide the gate — the §16-17 trash cost is
    // payable, so the offer stands and paying it simply deletes nothing.
    #[test]
    fn the_delay_gate_is_offered_with_no_unsuspended_opponent() {
        let reg = Registry::new(vec![&CARD, &OPP, &LILITH]);
        let mut g = Game::new();
        g.turn = 1;
        g.turn_count = 6;
        g.next_iid = 30;
        let mut opt = inst(1, &["EX6-070"]).with_effect_placement();
        opt.entered_turn = 5; // placed a previous turn (lock cleared)
        g.players[0].battle.push(opt);
        g.players[0].battle.push(inst(2, &["T-LIL"])); // our [Lilithmon]
        // The opponent's only Digimon is SUSPENDED — never a delete candidate.
        g.players[1]
            .battle
            .push(inst(10, &["T-OPP"]).with_suspended(true));
        let no_answers: [Answer; 0] = [];
        let unanswered = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX6-070".into()),
            0,
            crate::LiveEvent::InvokedOnPlay { iid: 1 },
            When::EndOfOpponentTurn,
            None,
            None,
            None,
            &no_answers,
            0,
        ))
        .test_activation();
        assert!(
            CARD.effects[2].test_run(&unanswered).is_err(),
            "the ＜Delay＞ gate is still asked with nothing to delete"
        );
        let answers = [Answer::Optional(
            (true).then(|| Box::new(Answer::Bool(true))),
        )];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX6-070".into()),
            0,
            crate::LiveEvent::InvokedOnPlay { iid: 1 },
            When::EndOfOpponentTurn,
            None,
            None,
            None,
            &answers,
            0,
        ))
        .test_activation();
        let out = CARD.effects[2].test_run(&ctx).expect("no pause");
        let ops = common::flatten_paid(&ctx, out);
        assert!(
            matches!(
                ops.as_slice(),
                [crate::OpData::TrashOptionInBattle { iid: 1 }]
            ),
            "the cost is paid and buys nothing, got {ops:?}"
        );
    }

    // [End of Opponent's Turn] ＜Delay＞: with a [Lilithmon], delete 1 unsuspended opponent Digimon;
    // WITHOUT a [Lilithmon] the delete is not offered.
    #[test]
    fn delay_requires_lilithmon() {
        let reg = Registry::new(vec![&CARD, &OPP, &LILITH]);
        // WITH a Lilithmon.
        let mut g = Game::new();
        g.turn = 1; // opponent's turn (the [End of Opponent's Turn] fires for p0)
        g.turn_count = 6;
        g.next_iid = 30;
        let mut opt = inst(1, &["EX6-070"]).with_effect_placement();
        opt.entered_turn = 5; // placed a previous turn (lock cleared)
        g.players[0].battle.push(opt);
        g.players[0].battle.push(inst(2, &["T-LIL"])); // our [Lilithmon]
        g.players[1].battle.push(inst(10, &["T-OPP"])); // an unsuspended opponent Digimon
        // The §16-17 activation gate is the run's FIRST question, then the (mandatory) victim pick.
        let answers = [
            Answer::Optional(Some(Box::new(Answer::Bool(true)))),
            Answer::Iids(vec![10]),
        ];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX6-070".into()),
            0,
            crate::LiveEvent::InvokedOnPlay { iid: 1 }, // the body ignores the event payload
            When::EndOfOpponentTurn,
            None,
            None,
            None,
            &answers,
            0,
        ))
        .test_activation();
        let out = CARD.effects[2].test_run(&ctx).expect("no pause");
        let ops = common::flatten_paid(&ctx, out);
        assert!(
            ops.iter()
                .any(|op| matches!(op, crate::OpData::Delete { iid: 10 })),
            "with a [Lilithmon] the ＜Delay＞ deletes an unsuspended opponent, got {ops:?}"
        );
        // §16-17: "trash that card" is the ＜Delay＞ activation COST — it is paid FIRST, and it
        // targets THIS Option instance (self_iid), not the victim.
        assert!(
            matches!(
                ops.first(),
                Some(crate::OpData::TrashOptionInBattle { iid: 1 })
            ),
            "the ＜Delay＞ leads with its trash-this-card activation cost, got {ops:?}"
        );

        // WITHOUT a Lilithmon: no delete.
        let mut g2 = Game::new();
        g2.turn = 1;
        g2.turn_count = 6;
        g2.next_iid = 30;
        let mut opt2 = inst(1, &["EX6-070"]).with_effect_placement();
        opt2.entered_turn = 5;
        g2.players[0].battle.push(opt2);
        g2.players[1].battle.push(inst(10, &["T-OPP"]));
        let no_answers: [Answer; 0] = [];
        let ctx2 = (Ctx::test_new(
            &g2,
            &reg,
            Some(1),
            Some("EX6-070".into()),
            0,
            crate::LiveEvent::InvokedOnPlay { iid: 1 },
            When::EndOfOpponentTurn,
            None,
            None,
            None,
            &no_answers,
            0,
        ))
        .test_activation();
        assert!(
            matches!(
                CARD.effects[2].test_run(&ctx2).expect("no pause"),
                crate::OutcomeData::Nothing
            ),
            "without a [Lilithmon] the ＜Delay＞ does nothing"
        );
    }
}
