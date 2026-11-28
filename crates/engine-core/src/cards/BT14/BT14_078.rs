//! BT14-078 Helloogarmon（ヘルガルモン） — Digimon / Purple / Lv.5 / DP 9000 / play 7 / Ultimate / Virus.
//!   digivolve Purple 3 from Lv.4 · Traits: Dark Animal / X Antibody / SoC.
//! [Effect] [End of Your Turn] Delete this Digimon and ＜Draw 2＞. Then, you may return 1 [Loogamon]
//!   from your trash to the hand.
//!   [On Deletion] You may trash up to 3 cards with the [Dark Animal] or [SoC] trait in your hand.
//!   Then, delete 1 of your opponent's level 3 or lower Digimon. For each card trashed by this effect,
//!   add 1 to the level this effect may choose.
//! [Inherited] (none)
//! [Security] (none)
//! Q&A: Q2448 — "Delete this Digimon and ＜Draw 2＞" is MANDATORY; "Then, you may return 1 [Loogamon]"
//!   is optional (gated yes/no).
//!
//! - effect[1] `[On Deletion]`: optional "trash up to N [Dark Animal]/[SoC] in your hand" (a labeled
//!   mass pick — "up to 3", label-only, no gate), THEN a MANDATORY delete of 1 opponent Lv ≤ (3 +
//!   #trashed) Digimon. The level cap rises by the number actually trashed.

use crate::card_query::catalog::bt14_078 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt14_078::DELETE_PICK;
use crate::decision::prompt::catalog::bt14_078::RETURN_GATE;
use crate::decision::prompt::catalog::bt14_078::TRASH_PICK;

/// "a card with the [Dark Animal] or [SoC] trait".
fn dark_animal_or_soc(d: LiveCard<'_>) -> bool {
    crate::card_query::catalog::bt14_078::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::bt14_078::TRAIT_EXACT_2.matches(&d)
}

/// "[Loogamon]" — by name.
fn is_loogamon(d: LiveCard<'_>) -> bool {
    query::NAME_EXACT_LOOGAMON.matches(&d)
}

fn end_of_your_turn(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [End of Your Turn]
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let p = ctx.controller;
    Ok(Outcome::then_sequence(
        vec![Op::Delete { iid: me }, Op::Draw { player: p, n: 2 }],
        |ctx, _| return_loogamon(ctx),
    ))
}

fn return_loogamon(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let mut ops = Vec::new();
    // Optional: "Then, you may return 1 [Loogamon] from your trash to the hand."
    let return_idx = ctx.pick_zone_cards_prompt(
        p,
        CardZone::Trash,
        CardFilter::any().matches_name(&query::NAME_EXACT_LOOGAMON),
        0,
        1,
        &RETURN_GATE,
    )?;
    // pick_zone_cards with min 0 prompts a labeled optional pick; if a card is chosen, return it.
    if let Some(&idx) = return_idx.first() {
        // Keep the alias-aware exact-name check after the broad name filter.
        if ctx
            .game
            .trash(p)
            .get(idx)
            .and_then(|c| ctx.registry.get(c))
            .is_some_and(is_loogamon)
        {
            ops.push(Op::MoveToHand {
                player: p,
                zone: CardZone::Trash,
                indices: vec![idx],
            });
        }
    }
    Ok(Outcome::Sequence(ops))
}

fn on_deletion(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    // "Trash up to 3 [Dark Animal]/[SoC] cards in your hand" — an "up to N" mass pick (label only).
    // The [Dark Animal] OR [SoC] OR-predicate can't be expressed by the AND-only `CardFilter`, so we
    // build the candidate (hand-index, card) list manually and pick over it with `pick_from_cards`.
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(dark_animal_or_soc))
        .map(|(i, c)| (i, c.clone()))
        .collect();
    let cap = cands.len().min(3) as u8;
    let chosen = if cap == 0 {
        Vec::new()
    } else {
        let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
        ctx.pick_from_cards_prompt(opts, 0, cap, &TRASH_PICK)?
    };
    // Map the chosen pool positions back to hand indices.
    let trashed: Vec<usize> = chosen
        .into_iter()
        .filter_map(|j| cands.get(j).map(|(i, _)| *i))
        .collect();
    if trashed.is_empty() {
        return delete_up_to_level(ctx, 3);
    }
    // "For each card trashed by this effect, add 1 to the level" — the number the trash really
    // removed, read off its report; the target is chosen on the post-trash board.
    Ok(Outcome::then_sequence(
        vec![Op::TrashFromHand {
            player: p,
            indices: trashed,
        }],
        |ctx, applied| {
            let cap = 3u8.saturating_add(applied.count(0).min(3) as u8);
            delete_up_to_level(ctx, cap)
        },
    ))
}

/// "Then, delete 1 of your opponent's level ≤ `level_cap` Digimon." — mandatory; a pick among them.
fn delete_up_to_level(ctx: &Ctx, level_cap: u8) -> RunResult {
    let targets = ctx.all_digimons(Filter::opponent_digimon().max_level(level_cap));
    match ctx
        .pick_from_iids_prompt(targets, 1, 1, &DELETE_PICK)?
        .into_iter()
        .next()
    {
        Some(iid) => Ok(Outcome::Sequence(vec![Op::Delete { iid }])),
        None => Ok(Outcome::Nothing),
    }
}

pub static CARD: CardDef = CardDef {
    number: "BT14-078",
    name: "ヘルガルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(9000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[
        crate::TypeTrait::DARK_ANIMAL,
        crate::TypeTrait::X_ANTIBODY,
        crate::TypeTrait::SOC,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Your Turn]",
                "【自分のターン終了時】",
                "【我方回合結束時】",
                "【我方的回合结束时】",
            )),
            text: PromptText::new(
                "[End of Your Turn] Delete this Digimon and ＜Draw 2＞. Then, you may return 1 [Loogamon] from your trash to the hand.",
                "【自分のターン終了時】このデジモンを消滅させ、≪2ドロー≫。その後、自分のトラッシュから、「ルガモン」1枚を手札に戻せる。",
                "【我方回合結束時】消滅此數碼寶貝，《2抽》。之後，從我方廢卡區中，可將1張「魔狼獸」放回手牌。",
                "【我方的回合结束时】消灭此数码宝贝，《抽2张卡》。此后，可以从我方的废弃区中，将1张“小狼兽”放回到手牌中。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] You may trash up to 3 cards with the [Dark Animal] or [SoC] trait in your hand. Then, delete 1 of your opponent's level 3 or lower Digimon. For each card trashed by this effect, add 1 to the level this effect may choose.",
                "【消滅時】自分の手札から、特徴に「魔獣型」/「SoC」を持つカードを3枚まで破棄できる。その後、Lv.3以下の相手のデジモン1体を消滅させる。この効果で破棄したカード1枚ごとに、この効果で選べるLv.+1。",
                "【消滅時】從我方手牌中，可以廢除至多3張擁有「魔獸型」/「SoC」特徵的卡片。之後，消滅對方1隻Lv.3以下的數碼寶貝。每有1張因此效果而廢除的卡片，使用此效果可以選擇的Lv.+1。",
                "【消灭时】可以从我方的手牌中，丢弃最多3张拥有“魔兽型”/“SoC”特征的卡牌。此后，消灭对方1只等级不高于Lv.3的数码宝贝。通过此效果丢弃的卡牌每有1张，此效果可以选择消灭的Lv.+1。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::EndOfTurn,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| end_of_your_turn(ctx),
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
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static DA_CARD: CardDef = CardDef {
        number: "T-DA",
        name: "Darkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::DARK_ANIMAL],
        ..CardDef::EMPTY
    };
    static LV3OPP: CardDef = CardDef {
        number: "T-L3",
        name: "Lv3oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static LV5OPP: CardDef = CardDef {
        number: "T-L5",
        name: "Lv5oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Deletion]: trashing 2 [Dark Animal] cards raises the level cap to 5, so a Lv.5 opp can be deleted.
    #[test]
    fn on_deletion_trashed_count_raises_level_cap() {
        // A [Main] Digimon that deletes a chosen Digimon (drives Helloogarmon's [On Deletion]).
        static DELETER: CardDef = CardDef {
            number: "T-DEL",
            name: "Deletermon",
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
                        let t = ctx.pick_digimon(crate::FilterData::your_digimon(), false)?;
                        Ok(match t {
                            Some(iid) => {
                                crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                                    iid: ctx.game.test_reference(iid),
                                }])
                            }
                            None => crate::OutcomeData::Nothing,
                        })
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &DA_CARD, &LV3OPP, &LV5OPP, &DELETER]);
        let mut g = Game::new();
        g.turn = 1; // p1 is the turn player; it deletes Helloogarmon (controlled by p1 here for simplicity)
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        // Put Helloogarmon under p1's control; p0 is the opponent holding the Lv.5 target.
        g.players[1].battle.push(inst(1, &["BT14-078"]));
        g.players[1].battle.push(inst(2, &["T-DEL"]));
        g.players[1].hand = vec!["T-DA".into(), "T-DA".into()]; // 2 [Dark Animal] to trash
        g.players[0].battle.push(inst(10, &["T-L5"])); // opp Lv.5 (deletable only if cap ≥ 5)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                // p1's deleter targets Helloogarmon (iid 1).
                DecisionKind::ChooseDigimon { options, .. }
                    if options.contains(&1) && options.len() == 1 =>
                {
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                // The [On Deletion] hand-trash: trash both [Dark Animal] cards.
                DecisionKind::ChooseCards { options, .. } => {
                    let all: Vec<usize> = (0..options.len()).collect();
                    e.answer_choice(Answer::Indices(all))
                }
                // The delete pick: the Lv.5 opp (iid 10) is eligible (cap = 3 + 2 = 5).
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(vec![options[0]]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 10),
            "Lv.5 opp deleted (cap raised to 5)"
        );
        assert_eq!(
            c.players[1].trash.iter().filter(|x| *x == "T-DA").count(),
            2,
            "2 [Dark Animal] trashed"
        );
    }

    static LOOGAMON: CardDef = CardDef {
        number: "T-LOOG",
        name: "ルガモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    // [End of Your Turn]: mandatory self-delete + ＜Draw 2＞, then optional return of 1 [Loogamon].
    #[test]
    fn end_of_turn_deletes_self_draws_two_and_returns_loogamon() {
        let reg = Registry::new(vec![&CARD, &LOOGAMON, &LV3OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 0; // Pass with memory ≤0 hands over the turn → [End of Your Turn] fires first
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-LOOG", "BT14-078"]));
        g.players[0].deck = vec!["T-L3".into(); 3];
        // The only Loogamon begins under the source, not in the trash.
        let hand_before = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { options, .. } => {
                    assert_eq!(options, vec!["T-LOOG"]);
                    assert!(!e.game().players[0].battle.iter().any(|i| i.iid == 1));
                    assert_eq!(e.game().players[0].hand, vec!["T-L3", "T-L3"]);
                    assert_eq!(e.game().players[0].deck.len(), 1);
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Helloogarmon deleted itself"
        );
        assert!(
            c.players[0].hand.len() == hand_before + 3,
            "＜Draw 2＞ followed by returning the newly trashed Loogamon"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-LOOG"),
            "the trashed [Loogamon] was returned to hand"
        );
    }

    // "For each card trashed by this effect, add 1 to the level" — the cap follows the number the
    // trash reported: one of two trashed leaves a Lv.5 out of reach, both bring it in.
    #[test]
    fn the_level_cap_follows_the_cards_that_were_really_trashed() {
        let reg = Registry::new(vec![&CARD, &DA_CARD, &LV5OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.players[0].hand = vec!["T-DA".into(), "T-DA".into()];
        g.players[1].battle.push(inst(10, &["T-L5"]));
        let answers = [Answer::Indices(vec![0, 1]), Answer::Iids(vec![10])];
        let ctx = || {
            Ctx::test_new(
                &g,
                &reg,
                None,
                Some("BT14-078".into()),
                0,
                crate::LiveEvent::TurnEnded,
                When::OnDeletion,
                None,
                None,
                None,
                &answers,
                0,
            )
        };
        let short = ctx();
        let crate::OutcomeData::ThenSequence { then, .. } = on_deletion(&short).expect("no pause")
        else {
            panic!("expected the two-step trash-then-delete shape");
        };
        assert!(
            matches!(
                then(
                    &short,
                    &crate::AppliedData::test_from_reports(vec![crate::OpReportData::counted(
                        CountSubject::Cards,
                        1,
                        false
                    )])
                )
                .expect("no pause"),
                crate::OutcomeData::Nothing
            ),
            "one trashed ⇒ cap 4, the Lv.5 is out of reach"
        );
        let whole = ctx();
        let crate::OutcomeData::ThenSequence { then, .. } = on_deletion(&whole).expect("no pause")
        else {
            panic!("expected the two-step trash-then-delete shape");
        };
        let outcome = then(
            &whole,
            &crate::AppliedData::test_from_reports(vec![crate::OpReportData::counted(
                CountSubject::Cards,
                2,
                true,
            )]),
        )
        .expect("no pause");
        assert!(
            matches!(outcome, crate::OutcomeData::Sequence(ref ops) if matches!(&(ops.as_slice()), [crate::OpData::Delete { iid: expected_instance_0 }] if expected_instance_0.eq(&ctx().game.test_reference(10)))),
            "both trashed ⇒ cap 5, the Lv.5 is deleted, got {outcome:?}"
        );
    }
}
