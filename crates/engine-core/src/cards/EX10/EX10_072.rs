//! EX10-072 Spiral Mountain（スパイラルマウンテン） — Option / White / play cost 3 / [Dark Masters].
//! [Effect]
//!   While you don't have [Spiral Mountain] in the battle area, you can ignore this card's color
//!     requirements.
//!   [Main] ＜Draw 2＞. Then, place this card in the battle area.
//!   [End of Opponent's Turn] ＜Delay＞
//!     ・You may play 1 face-up Digimon card with the [Dark Masters] trait from your security stack
//!       without paying the cost. At the end of your turn, delete the Digimon this effect played.
//! [Inherited] (none — Options have no inherited box)
//! [Security] [Security] You may play 1 Digimon card with the [Dark Masters] trait from your hand or
//!   trash without paying the cost. Then, add this card to the hand. At turn end, delete the Digimon
//!   this effect played.
//! Q&A:
//!   Q5744 — the Digimon played by the [End of Opponent's Turn]＜Delay＞ is deleted at the end of
//!     YOUR turn; the Digimon played by the [Security] effect is deleted at the end of THE turn (the
//!     turn on which the security was checked).
//!   Q5745 — the end-of-turn delete and any other end-of-turn-triggered effect are simultaneous; the
//!     turn player chooses the processing order.
//!
//! Whole-card ownership. Boxes:
//!
//! References: §16-17, §4-22.

use crate::card_query::catalog::ex10_072 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex10_072::PLAY_SECURITY_GATE;
use crate::decision::prompt::catalog::ex10_072::PLAY_SECURITY_PICK;
use crate::decision::prompt::catalog::ex10_072::SECURITY_PLAY_GATE;
/// `color_waiver`: while the controller has NO [Spiral Mountain] Option in its battle area.
/// §2-3: the question is the NAME on the board, so a renamed card answers by its current name.
fn no_spiral_mountain_in_battle(pctx: &PersistentCtx) -> bool {
    !pctx.game.battle(pctx.controller).any(|i| {
        top_card_def(pctx.game, pctx.registry, i.iid())
            .is_some_and(|d| d.matches_name(&query::PRINTED_1))
    })
}

/// A [Dark Masters] Digimon card (the play predicate for both the ＜Delay＞ and [Security] boxes).
fn dark_masters_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && crate::card_query::catalog::ex10_072::TRAIT_EXACT_1.matches(&d)
}

/// effect[0] `[Main]`: ＜Draw 2＞, then place this Option in the battle area.
fn main_draw_and_place(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![
        Op::Draw {
            player: ctx.controller,
            n: 2,
        },
        Op::PlaceThisOptionInBattle,
    ]))
}

/// The FACE-UP [Dark Masters] Digimon security slots (index = the `Op::PlaySecurityCardSelf` slot).
/// The zone `CardFilter` can't read `faceup`, so the `(index, card)` list is built by hand and
/// presented via `pick_from_cards` (the BT23-017 idiom — only legal face-up slots offered).
fn security_candidates(ctx: &Ctx) -> Vec<(usize, CardId)> {
    ctx.game
        .security_face_up(ctx.controller)
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(dark_masters_digimon))
        .map(|(i, c)| (i, c.clone()))
        .collect()
}

/// effect[1] `[End of Opponent's Turn] ＜Delay＞`: trash this Option, then optionally play 1 face-up
/// [Dark Masters] Digimon from your security; schedule its delete for the end of the controller's
/// OWN next turn (Q5744).
const DELAY_PLAY_FROM_SECURITY_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        // On USE (in hand) `self_iid == None` — the ＜Delay＞ isn't reachable, no-op.
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // §16-17 ＜Delay＞ same-turn lock: can't activate the turn this Option entered the battle area.
        if ctx
            .game
            .instance(&me)
            .is_none_or(|__i| __i.entered_turn() == ctx.game.turn_count())
        {
            return false;
        }

        // §16-17: ＜Delay＞ is OPTIONAL — the whole box (including the trash-this-Option activation cost)
        // is only paid on opt-in. §15-7-5: whether a face-up [Dark Masters] sits in security is not part
        // of that cost, so it is read in the continuation.

        // The schedule binds to the instance the security play reported; a locked play leaves the card
        // in the security stack (§15-14-5) and reports none, so nothing is scheduled.

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::Delay,
        offer: CostOffer::Optional(&PLAY_SECURITY_GATE),
        payment: CostPlan::One(CostPart::TrashSelfOption),
        benefit: &EffectStage::Process(|ctx, _| {
            let p = ctx.controller;
            let when_turn_count = ctx.game.turn_count().saturating_add(1);

            // §15-7-2 / §15-8-3-7: the security stack is read, and chosen from, on the post-cost
            // board.
            let cands = security_candidates(ctx);
            if cands.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
            // 「登場できる」: the play may still be declined once the ＜Delay＞ is paid (Q6255).
            let Some(&(index, _)) = ctx
                .for_play(
                    ctx.controller,
                    CardZone::Security,
                    ctx.pick_from_cards_prompt(opts, 0, 1, &PLAY_SECURITY_PICK),
                )?
                .first()
                .and_then(|&pos| cands.get(pos))
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::then_sequence(
                vec![Op::PlaySecurityCardSelf { player: p, index }],
                move |_ctx, applied| {
                    let Some(played) = applied.played().first().cloned() else {
                        return Ok(Outcome::Nothing); // the play was blocked — nothing to delete
                    };
                    // "At the end of YOUR turn, delete the Digimon this effect played" (Q5744): the
                    // ＜Delay＞ resolves at the END of the opponent's turn `turn_count`, so the
                    // controller's own next turn is `turn_count + 1` — the `OwnTurnEnd` guard fires
                    // the delete at ITS end.
                    Ok(Outcome::Sequence(vec![Op::ScheduleFutureLeave {
                        repeat: true,
                        iid: played,
                        when_turn_count,
                        kind: FutureLeaveKind::Delete,
                        at: FutureLeaveAt::OwnTurnEnd,
                    }]))
                },
            ))
        }),
    }),
};

/// effect[2] `[Security]`: optionally play 1 [Dark Masters] Digimon from hand/trash for free; add THIS
/// security card to the hand; the played Digimon is deleted at the current turn's end.
fn security_play_dark_masters(ctx: &ActivationCtx) -> RunResult {
    let played = pick_free_play_from_zones_gated(
        ctx,
        &[Zone::Hand, Zone::Trash],
        dark_masters_digimon,
        &SECURITY_PLAY_GATE,
    )?;
    let Some(play) = played else {
        return Ok(Outcome::Sequence(vec![Op::ReturnThisSecurityCard]));
    };
    Ok(Outcome::then_sequence(vec![play], move |_ctx, applied| {
        let mut ops = vec![Op::ReturnThisSecurityCard];
        let Some(played) = applied.played().first().cloned() else {
            return Ok(Outcome::Sequence(ops));
        };
        ops.push(Op::DeleteAtEndOfTurn {
            duration: EndOfTurnDuration::EveryTurn,
            iid: played,
        });
        Ok(Outcome::Sequence(ops))
    }))
}

pub static CARD: CardDef = CardDef {
    number: "EX10-072",
    name: "スパイラルマウンテン",
    card_type: CardType::Option,
    colors: &[Color::White],
    play_cost: CardNumber::new(3),
    traits: &[crate::TypeTrait::DARK_MASTERS],
    color_waiver: Some(no_spiral_mountain_in_battle),
    effect_texts: &[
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
                "[Main] ＜Draw 2＞. Then, place this card in the battle area.",
                "【メイン】≪2ドロー≫。その後、このカードをバトルエリアに置く。",
                "【主要】《2抽》。之後，將這張卡片放置在戰鬥區。",
                "【主要】《抽2张卡》。此后，将此卡牌置于战斗区。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Opponent’s Turn]",
                "【相手のターン終了時】",
                "【對方回合結束時】",
                "【对方的回合结束时】",
            )),
            text: PromptText::new(
                "[End of Opponent’s Turn] ＜Delay＞・You may play 1 face-up Digimon card with the [Dark Masters] trait from your security stack without paying the cost. At the end of your turn, delete the Digimon this effect played.",
                "【相手のターン終了時】≪ディレイ≫・自分のセキュリティから、特徴に「ダークマスターズ」を持つ表向きのデジモンカード1枚をコストを支払わずに登場できる。自分のターン終了時、この効果で登場したデジモンを消滅させる。",
                "【對方回合結束時】《延遲》・從我方安全區中，1張擁有「黑暗四天王」特徵正面朝上的數碼寶貝卡不需耗費消耗值即可登場。我方回合結束時，消滅以此效果登場的數碼寶貝。",
                "【对方的回合结束时】《延迟》\n·可以从我方的安防区中，不支付费用登场1张拥有“黑暗四天王”特征且正面朝上的数码宝贝卡牌。当我方的回合结束时，消灭通过此效果登场的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-box",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] You may play 1 Digimon card with the [Dark Masters] trait from your hand or trash without paying the cost. Then, add this card to the hand. At turn end, delete the Digimon this effect played.",
                "【セキュリティ】自分の手札/トラッシュから、特徴に「ダークマスターズ」を持つデジモンカード1枚をコストを支払わずに登場できる。その後、このカードを手札に加える。ターン終了時、この効果で登場したデジモンを消滅させる。",
                "【安全區】從我方手牌/廢卡區中，1張擁有「黑暗四天王」特徵的數碼寶貝卡不需耗費消耗值即可登場。之後，將這張卡片加入手牌。回合結束時，消滅以此效果登場的數碼寶貝。",
                "【安防】可以从我方的手牌/废弃区中，不支付费用登场1张拥有“黑暗四天王”特征的数码宝贝卡牌。此后，此卡牌加入手牌。当回合结束时，消灭通过此效果登场的数码宝贝。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_draw_and_place(ctx),
        }),
        Effect::staged(
            When::EndOfOpponentTurn,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &DELAY_PLAY_FROM_SECURITY_STAGES,
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_play_dark_masters(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Dark Masters] Digimon (the play target for both boxes).
    static DM_DIGI: CardDef = CardDef {
        number: "T-DM",
        name: "Dmmon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        traits: &[crate::TypeTrait::DARK_MASTERS],
        ..CardDef::EMPTY
    };
    // A non-[Dark Masters] Digimon — not a play target.
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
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
    // A DP-bearing attacker for the [Security] check.
    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Attackmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &DM_DIGI, &PLAIN, &FILLER, &ATTACKER])
    }

    // color_waiver: a white Option is usable while NO [Spiral Mountain] is in the battle area; a
    // placed [Spiral Mountain] turns the waiver OFF.
    #[test]
    fn waiver_off_with_spiral_mountain_in_battle() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        // No [Spiral Mountain] in battle → waiver on. (In hand, no field instance → `self_iid` sentinel.)
        let pctx_on = PersistentCtx::test_unbudgeted(&g, &reg, crate::Iid::MAX, 0);
        assert!(
            no_spiral_mountain_in_battle(&pctx_on),
            "waiver on with no [Spiral Mountain] in battle"
        );
        g.players[0]
            .battle
            .push(inst(1, &["EX10-072"]).with_effect_placement()); // a placed [Spiral Mountain]
        let pctx_off = PersistentCtx::test_unbudgeted(&g, &reg, crate::Iid::MAX, 0);
        assert!(
            !no_spiral_mountain_in_battle(&pctx_off),
            "waiver OFF with [Spiral Mountain] in battle"
        );
    }

    // [Main]: ＜Draw 2＞ + place this Option in the battle area; the ＜Delay＞ is §16-17-locked the
    // placing turn.
    #[test]
    fn main_draws_two_and_places_in_battle() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].hand = vec!["EX10-072".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(c.memory, 2, "use cost 3 paid");
        assert_eq!(c.players[0].hand.len(), 2, "＜Draw 2＞");
        let opt = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("EX10-072"))
            .expect("the Option in the battle area");
        assert_eq!(opt.entered_turn, 1, "§16-17: placing turn recorded");
        assert!(
            !legal_actions(c, &reg)
                .expect("board query settles")
                .contains(&Action::ActivateMain { iid: opt.iid }),
            "the ＜Delay＞ can't activate the turn this card entered play"
        );
    }

    // Blocked step 1 (＜Delay＞ half): the §15-1-3 turn flag stops the security self-play before the
    // card is taken off the stack (§15-14-5 — it was never checked), so it stays in security and
    // reports no instance; no future leave is scheduled.
    #[test]
    fn a_blocked_delay_play_schedules_no_future_leave() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -3;
        g.next_iid = 50;
        g.cant_play_digimon_by_effect = Some(0); // §15-1-3: p0 can't effect-play a Digimon
        let mut opt = inst(1, &["EX10-072"]).with_effect_placement();
        opt.entered_turn = 4;
        g.players[0].battle.push(opt);
        g.players[0].security = vec![SecCard::up("T-DM".into())];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-DM")),
            "the lock kept the security card out of the battle area"
        );
        assert_eq!(
            c.players[0]
                .security
                .iter()
                .map(|s| s.card.clone())
                .collect::<Vec<_>>(),
            vec!["T-DM".to_string()],
            "§15-1-3: the barred play left the card where it was, face up in security"
        );
        assert!(
            c.pending_future_leaves.is_empty(),
            "nothing entered, so nothing is scheduled to leave: {:?}",
            c.pending_future_leaves
        );
    }

    // Blocked step 1 ([Security] half): the same lock stops the free play from hand, so the
    // "delete the Digimon this effect played" half has no subject. The Option is still added to hand.
    #[test]
    fn a_blocked_security_play_schedules_no_deletion() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 50;
        g.cant_play_digimon_by_effect = Some(1); // §15-1-3: p1 can't effect-play a Digimon
        g.players[0].battle.push(inst(1, &["T-ATK"]));
        g.players[1].security = vec!["EX10-072".into()];
        g.players[1].hand = vec!["T-DM".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1].hand.iter().any(|x| x == "T-DM"),
            "the play lock held: the [Dark Masters] Digimon stayed in hand"
        );
        assert!(
            c.players[1].hand.iter().any(|x| x == "EX10-072"),
            "the Option is still added to hand — that half is unconditional"
        );
        assert!(
            c.pending_eot_deletes.is_empty(),
            "no Digimon was played, so no turn-end deletion was scheduled: {:?}",
            c.pending_eot_deletes
        );
    }

    // box #1 [End of Opponent's Turn] ＜Delay＞ (real drive): the opponent ending their turn trashes
    // the placed Option and plays the FACE-UP [Dark Masters] out of the security stack.
    #[test]
    fn delay_real_plays_faceup_dark_masters_from_security() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 1; // the opponent's turn; advancing out of Main ends it
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -3; // §16-16: p1 is the acting player on p1's turn
        g.next_iid = 50;
        let mut opt = inst(1, &["EX10-072"]).with_effect_placement();
        opt.entered_turn = 4; // entered on an earlier turn → the §16-17 lock is off
        g.players[0].battle.push(opt);
        g.players[0].security = vec![
            SecCard::down("T-FILL".into()),
            SecCard::up("T-DM".into()), // a FACE-UP [Dark Masters] Digimon (slot 1)
            SecCard::down("T-DM".into()), // face DOWN — not eligible
        ];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "＜Delay＞ trashed the placed Option (the activation cost)"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-DM")),
            "the face-up [Dark Masters] was played out of security"
        );
        assert_eq!(
            c.players[0].security.len(),
            2,
            "only the face-up slot left the security stack, got {:?}",
            c.players[0].security
        );
        assert!(
            c.players[0].security.iter().all(|s| !s.faceup),
            "the played card was the face-up one"
        );
    }

    // Q5744 timing, end to end: the ＜Delay＞ fires at the OPPONENT's turn-end (turn_count 6), the
    // played Digimon lives through the controller's own next turn (turn_count 7) and is deleted at
    // THAT turn's end — not one opponent turn later.
    #[test]
    fn delay_played_digimon_dies_at_end_of_controllers_own_next_turn() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 1; // the opponent's turn; its end fires the ＜Delay＞
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -3; // §16-16: p1 is the acting player on p1's turn
        g.next_iid = 50;
        let mut opt = inst(1, &["EX10-072"]).with_effect_placement();
        opt.entered_turn = 4; // entered on an earlier turn → the §16-17 lock is off
        g.players[0].battle.push(opt);
        g.players[0].security = vec![SecCard::up("T-DM".into())]; // the FACE-UP [Dark Masters]
        g.players[0].deck = vec!["T-FILL".into(); 5];
        g.players[1].deck = vec!["T-FILL".into(); 5];
        let mut e = Engine::new(g, &reg);
        // Answer any decision along the way: opt into the ＜Delay＞ gate, pick the only candidate.
        let drive = |e: &mut Engine<'_>, mut r: StepResult| {
            let mut guard = 0;
            while r == StepResult::AwaitDecision && guard < 25 {
                guard += 1;
                r = match e.decision().map(|d| d.kind.selection_kind().clone()) {
                    Some(DecisionKind::ChooseCards { .. }) => {
                        e.answer_choice(Answer::Indices(vec![0]))
                    }
                    Some(DecisionKind::ChoosePendingEffect { options }) => {
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    _ => e.answer_choice(Answer::Bool(true)),
                };
            }
            r
        };
        // Opponent (p1) passes → turn 6 ends → the ＜Delay＞ plays T-DM out of security; the turn
        // hands over to the controller's own turn 7.
        let r = e.act(Action::Pass);
        assert_eq!(drive(&mut e, r), StepResult::Idle);
        {
            let c = e.committed();
            assert_eq!(c.turn, 0, "handover to the controller's own turn");
            assert_eq!(c.turn_count, 7);
            assert!(
                c.players[0]
                    .battle
                    .iter()
                    .any(|i| i.stack_top().map(String::as_str) == Some("T-DM")),
                "the played Digimon is alive during the controller's own turn"
            );
            assert_eq!(c.pending_future_leaves.len(), 1);
            assert_eq!(c.pending_future_leaves[0].when_turn_count, 7);
            assert_eq!(c.pending_future_leaves[0].at, FutureLeaveAt::OwnTurnEnd);
        }
        // The controller (p0) passes → turn 7 (their OWN turn) ends → the delete fires NOW (Q5744),
        // not at the end of the next opponent turn.
        let r = e.act(Action::Pass);
        assert_eq!(drive(&mut e, r), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.turn_count, 8, "turn 7 handed over");
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-DM")),
            "the played Digimon was deleted at the end of the controller's OWN turn"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-DM"),
            "deleted to its owner's trash"
        );
        assert!(
            c.pending_future_leaves.is_empty(),
            "the fired entry was drained"
        );
    }

    // [End of Opponent's Turn] ＜Delay＞: trash this Option, play a face-up [Dark Masters] from
    // security, and schedule its deletion. The pure `run` returns the expected op shape.
    #[test]
    fn delay_plays_faceup_dark_masters_and_schedules_delete() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 1; // the opponent's turn (this ＜Delay＞ fires at its end)
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["EX10-072"]).with_effect_placement()); // the placed Option (self)
        g.players[0].security = vec![
            SecCard::down("T-FILL".into()),
            SecCard::up("T-DM".into()), // a FACE-UP [Dark Masters] Digimon (slot 1)
            SecCard::down("T-DM".into()), // face DOWN — not eligible
        ];
        // answers: yes (play gate), then pick the ONLY face-up [Dark Masters] candidate (opts pos 0,
        // which maps to the real security slot 1).
        let ans = [
            Answer::Optional(Some(Box::new(Answer::Bool(true)))),
            Answer::Indices(vec![0]),
        ];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX10-072".into()),
            0,
            crate::LiveEvent::OpponentTurnEnded,
            When::EndOfOpponentTurn,
            None,
            None,
            None,
            &ans,
            0,
        ))
        .test_activation();
        // §15-7-2: the ＜Delay＞ cost is paid first, then the play, then the schedule against the
        // Digimon the board really gained (the full-engine
        // `delay_played_digimon_dies_at_end_of_controllers_own_next_turn` covers that half).
        let out = CARD.effects[1].test_run(&ctx).expect("no pause");
        let ops = common::flatten_paid(&ctx, out);
        assert!(
            ops.iter()
                .any(|o| matches!(o, crate::OpData::TrashOptionInBattle { iid: 1 })),
            "＜Delay＞ trashed self"
        );
        assert!(
            ops.iter().any(|o| matches!(
                o,
                crate::OpData::PlaySecurityCardSelf {
                    player: 0,
                    index: 1
                }
            )),
            "played the face-up [Dark Masters] from security slot 1, got {ops:?}"
        );
    }

    // §15-7-5: with NO face-up [Dark Masters] in security the ＜Delay＞ gate is still offered, and
    // saying yes really pays its cost (this Option is trashed); the play half just finds nothing.
    #[test]
    fn the_delay_gate_is_offered_without_faceup_dark_masters() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 1; // the opponent's turn; advancing out of Main ends it
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -3; // §16-16: p1 is the acting player on p1's turn
        g.next_iid = 50;
        let mut opt = inst(1, &["EX10-072"]).with_effect_placement();
        opt.entered_turn = 4; // entered on an earlier turn → the §16-17 lock is off
        g.players[0].battle.push(opt);
        g.players[0].security = vec![SecCard::down("T-DM".into())]; // face DOWN — not eligible
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if d.prompt
                .processing_label
                .as_ref()
                .or(d.prompt.label.as_ref())
                == Some(&PLAY_SECURITY_GATE)
                && d.prompt.intent == PickIntent::MayActivate
            {
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(saw_gate, "the ＜Delay＞ gate is still offered");
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the ＜Delay＞ cost really was paid — the Option was trashed"
        );
        assert_eq!(
            c.players[0].security.len(),
            1,
            "the face-down [Dark Masters] was never a candidate, so nothing left security"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was executed — no §15-7-2 line"
        );
    }

    // §16-17 same-turn lock: the ＜Delay＞ can't activate the turn this Option entered the battle area.
    #[test]
    fn delay_locked_the_turn_it_entered() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.next_iid = 50;
        let mut opt = inst(1, &["EX10-072"]).with_effect_placement();
        opt.entered_turn = 6; // entered THIS turn → the ＜Delay＞ is §16-17-locked
        g.players[0].battle.push(opt);
        g.players[0].security = vec![SecCard::up("T-DM".into())]; // a face-up [Dark Masters]
        let ans: [Answer; 0] = [];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX10-072".into()),
            0,
            crate::LiveEvent::OpponentTurnEnded,
            When::EndOfOpponentTurn,
            None,
            None,
            None,
            &ans,
            0,
        ))
        .test_activation();
        assert!(
            matches!(
                CARD.effects[1].test_run(&ctx).expect("no pause"),
                crate::OutcomeData::Nothing
            ),
            "§16-17: the ＜Delay＞ can't fire the turn the Option entered play"
        );
    }

    // [Security]: play a [Dark Masters] from hand/trash, add this Option to hand, schedule the played
    // Digimon's deletion at turn end (drive through the engine).
    #[test]
    fn security_plays_dark_masters_adds_self_to_hand_and_schedules() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-ATK"])); // p0 attacks
        g.players[1].security = vec!["EX10-072".into()]; // face down; the check reveals it
        g.players[1].hand = vec!["T-DM".into()]; // a [Dark Masters] Digimon to play
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let d = e.decision().expect("d");
            if crate::card_test_choices::has_offered_selection(&e)
                && d.prompt.processing_label.as_ref().or(d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref()))
                    == Some(&SECURITY_PLAY_GATE)
            {
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&SECURITY_PLAY_GATE)
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(saw_gate, "the [Security] play gate was offered");
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-DM")),
            "the [Dark Masters] Digimon entered p1's battle area for free"
        );
        let played = c.players[1]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("T-DM"))
            .expect("the actual [Dark Masters] result");
        assert!(
            c.players[1].hand.iter().any(|x| x == "EX10-072"),
            "this Option was added to p1's hand"
        );
        assert!(
            c.pending_eot_deletes.iter().any(|d| d.iid == played.iid),
            "the actual security-play result is scheduled for this turn's end"
        );
        assert!(
            c.pending_future_leaves.is_empty(),
            "[Security] uses the current-turn EOT deadline, unlike the <Delay> own-next-turn deadline"
        );
    }

    // 「登場できる」: once the ＜Delay＞ is paid the play may still be declined; the Option is gone,
    // the security card stays, nothing is scheduled to leave.
    #[test]
    fn paying_the_delay_then_declining_the_play_keeps_the_security_card() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -3;
        g.next_iid = 50;
        let mut opt = inst(1, &["EX10-072"]).with_effect_placement();
        opt.entered_turn = 4;
        g.players[0].battle.push(opt);
        g.players[0].security = vec![SecCard::up("T-DM".into())];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut declined = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { min, .. } => {
                    assert_eq!(min, 0, "the play is optional after the ＜Delay＞ cost");
                    declined = true;
                    e.answer_choice(Answer::Indices(vec![]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(declined, "the play pick was offered");
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the Option was trashed as the ＜Delay＞ cost"
        );
        assert_eq!(c.players[0].security.len(), 1, "the security card stayed");
        assert!(
            c.players[0]
                .battle
                .iter()
                .all(|i| i.stack_top().map(String::as_str) != Some("T-DM"))
        );
        assert!(c.pending_future_leaves.is_empty());
    }
}
