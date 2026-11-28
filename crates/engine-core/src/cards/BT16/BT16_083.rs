//! BT16-083 BigUkkomon（ビッグウッコモン） — Digimon / White / Lv.6 / DP 13000 / play 12 / Mega / Free / [Ancient Fairy].
//! Digivolve: (colorless) Lv.5: Cost 5.
//! Effect: [On Deletion] Return all Tamers to their owners' hands. Then, you may play 1 Tamer card from
//!           your hand and 1 [Ukkomon] from your trash without paying the costs.
//!         [End of Your Turn] [Once Per Turn] By returning 1 Digi-Egg card from your trash to the bottom
//!           of the Digi-Egg deck, delete 1 of your opponent's Digimon with the lowest level. Then, you
//!           may play 1 level 4 or lower Digimon card from your hand to an empty space in your breeding
//!           area without paying the cost.
//! Inherited: (none)
//! Security: (none)
//!
//! References: Q2672, Q2673, Q2674, Q6005, §15-7.

use crate::card_query::catalog::bt16_083 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt16_083::DELETE_PICK;
use crate::decision::prompt::catalog::bt16_083::EGG_GATE;
use crate::decision::prompt::catalog::bt16_083::EGG_PICK;
use crate::decision::prompt::catalog::bt16_083::GROUP_TAMER;
use crate::decision::prompt::catalog::bt16_083::GROUP_UKKOMON;
use crate::decision::prompt::catalog::bt16_083::PLAY_GATE;

use crate::decision::prompt::catalog::bt16_083::BREED_PICK;

/// All field Tamer iids (both players) — the "return all Tamers to their owners' hands" targets.
fn all_field_tamers(ctx: &Ctx) -> Vec<Iid> {
    let mut out = Vec::new();
    for __seat in 0..2usize {
        for inst in ctx.game.battle(__seat) {
            if top_card_def(ctx.game, ctx.registry, inst.iid()).is_some_and(|d| d.is_tamer()) {
                out.push(inst.iid());
            }
        }
    }
    out
}

fn on_deletion(ctx: &Ctx) -> RunResult {
    let ops = Simultaneous::ReturnToHand {
        targets: all_field_tamers(ctx),
    }
    .into_ops();
    if ops.is_empty() {
        return play_after_returns(ctx);
    }
    Ok(Outcome::then_sequence(ops, |ctx, _| {
        play_after_returns(ctx)
    }))
}

fn play_after_returns(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let mut ops = Vec::new();
    // "Then, you may play 1 Tamer from your hand AND 1 [Ukkomon] from your trash without paying the
    // costs." — a single optional gate; each side offered only when a candidate exists.
    let hand_tamers: Vec<usize> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry
                .get(c)
                .is_some_and(|d| d.printed_card_type() == CardType::Tamer)
        })
        .map(|(i, _)| i)
        .collect();
    let trash_ukko: Vec<usize> = ctx
        .game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry.get(c).is_some_and(|d| {
                d.printed_card_type() == CardType::Digimon && query::NAME_EXACT_1.matches(&d)
            })
        })
        .map(|(i, _)| i)
        .collect();
    let candidates: Vec<(CardZone, usize, CardId)> = hand_tamers
        .iter()
        .filter_map(|&i| {
            ctx.game
                .own_hand()
                .get(i)
                .cloned()
                .map(|card| (CardZone::Hand, i, card))
        })
        .chain(trash_ukko.iter().filter_map(|&i| {
            ctx.game
                .trash(p)
                .get(i)
                .cloned()
                .map(|card| (CardZone::Trash, i, card))
        }))
        .collect();
    let groups = vec![
        PromptGroup {
            label: GroupLabel::Text(GROUP_TAMER.clone()),
            eligible: (0..hand_tamers.len()).collect(),
            min: 1,
            max: 1,
        },
        PromptGroup {
            label: GroupLabel::Text(GROUP_UKKOMON.clone()),
            eligible: (hand_tamers.len()..candidates.len()).collect(),
            min: 1,
            max: 1,
        },
    ];
    let selected = ctx.for_play(
        p,
        CardZone::Hand,
        ctx.pick_grouped_or_none_prompt(
            candidates.iter().map(|(_, _, card)| card.clone()).collect(),
            groups,
            candidates.iter().map(|(zone, _, _)| *zone).collect(),
            &PLAY_GATE,
        ),
    )?;
    for choice in selected {
        let Some((zone, index, _)) = candidates.get(choice) else {
            continue;
        };
        ops.push(Op::PlayCardFromZone {
            payment: Payment::WithoutPaying,
            player: p,
            zone: if *zone == CardZone::Hand {
                Zone::Hand
            } else {
                Zone::Trash
            },
            index: *index,
            trigger_on_play: true,
            then_grant: None,
            enters_suspended: false,
        });
    }
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

/// "level 4 or lower Digimon" — the hand→breeding play-target predicate.
fn digimon_le4(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon && d.printed_level().matches(|l| l <= 4)
}

static END_OF_TURN_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| ctx.game.turn() == ctx.controller,
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&EGG_GATE),
        payment: CostPlan::One(CostPart::ReturnDigiEggs {
            include_digivolution: false,
            accept: |_| true,
            count: 1,
            prompt: &EGG_PICK,
        }),
        benefit: &EffectStage::Process(|ctx, _| delete_then_breed(ctx)),
    }),
};

fn delete_then_breed(ctx: &Ctx) -> RunResult {
    let opps = ctx.all_digimons(Filter::opponent_digimon());
    let mut ops = Vec::new();
    // "delete 1 of your opponent's Digimon with the lowest level."
    let min_lv = CardNumber::lowest(opps.iter().map(|iid| {
        top_card_def(ctx.game, ctx.registry, iid)
            .map_or(CardNumber::ABSENT, |d| d.effective_level())
    }));

    if min_lv.exists() {
        let ties: Vec<Iid> = opps
            .into_iter()
            .filter(|iid| {
                top_card_def(ctx.game, ctx.registry, iid)
                    .map_or(CardNumber::ABSENT, |d| d.effective_level())
                    == min_lv
            })
            .collect();
        let target = if ties.len() == 1 {
            ties.first().cloned()
        } else {
            ctx.pick_from_iids_prompt(ties, 1, 1, &DELETE_PICK)?
                .first()
                .cloned()
        };
        if let Some(iid) = target {
            ops.push(Op::Delete { iid });
        }
    }
    if ops.is_empty() {
        return play_to_breeding(ctx);
    }
    Ok(Outcome::then_sequence(ops, |ctx, _| play_to_breeding(ctx)))
}

fn play_to_breeding(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let mut ops = Vec::new();
    // "Then, you may play 1 level 4 or lower Digimon from your hand to an empty space in your breeding
    // area without paying the cost." (M-BREED; only when breeding is empty.)
    let breeding_empty = ctx.game.breeding(p).next().is_none();
    let hand_le4: Vec<usize> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(digimon_le4))
        .map(|(i, _)| i)
        .collect();
    if breeding_empty && !hand_le4.is_empty() {
        let opts: Vec<CardId> = hand_le4
            .iter()
            .filter_map(|&i| ctx.game.own_hand().get(i).cloned())
            .collect();
        if let Some(&sel) = ctx
            .for_play(
                p,
                CardZone::Hand,
                ctx.pick_from_cards_prompt(opts, 0, 1, &BREED_PICK),
            )?
            .first()
            && let Some(&hand_index) = hand_le4.get(sel)
        {
            ops.push(Op::PlayHandCardToBreeding {
                player: p,
                hand_index,
                payment: Payment::WithoutPaying,
            });
        }
    }
    Ok(Outcome::Sequence(ops))
}

pub static CARD: CardDef = CardDef {
    number: "BT16-083",
    name: "ビッグウッコモン",
    card_type: CardType::Digimon,
    colors: &[Color::White],
    attribute: Attribute::Free,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(13000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[], // colorless: any-colour Lv.5 source
        level: Some(5),
        cost: 5,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::ANCIENT_FAIRY],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] Return all Tamers to their owners' hands. Then, you may play 1 Tamer card from your hand and 1 [Ukkomon] from your trash without paying the costs.",
                "【消滅時】テイマー全てを持ち主の手札に戻す。その後、自分の手札からテイマーカード1枚と、自分のトラッシュから「ウッコモン」1枚をコストを支払わずに登場できる。",
                "【消滅時】將馴獸師全數放回持有者的手牌。之後，從我方手牌中1張馴獸師卡、和從我方廢卡區中1張「烏科獸」不需耗費消耗值即可登場。",
                "【消灭时】将所有驯兽师放回到其持有者的手牌中。此后，可以将我方手牌中的1张驯兽师卡牌和我方废弃区中的1张“乌科兽”不支付费用登场。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Your Turn] [Once Per Turn]",
                "【自分のターン終了時】[ターンに1回]",
                "【我方回合結束時】［每回合1次］",
                "【我方的回合结束时】[每回合1次]",
            )),
            text: PromptText::new(
                "[End of Your Turn] [Once Per Turn] By returning 1 Digi-Egg card from your trash to the bottom of the Digi-Egg deck, delete 1 of your opponent's Digimon with the lowest level. Then, you may play 1 level 4 or lower Digimon card from your hand to an empty space in your breeding area without paying the cost.",
                "【自分のターン終了時】[ターンに1回]自分のトラッシュからデジタマカード1枚をデジタマデッキの下に戻すことで、最もLv.の低い相手のデジモン1体を消滅させる。その後、自分の手札からLv.4以下のデジモンカード1枚を、空いている自分の育成エリアにコストを支払わずに登場できる。",
                "【我方回合結束時】［每回合1次］從我方廢卡區中，將1張數碼蛋卡放回數碼蛋卡組下面，並消滅對方1隻Lv.最低的數碼寶貝。之後，從我方手牌中，1張Lv.4以下的數碼寶貝卡不需耗費消耗值即可在我方育成區空位登場。",
                "【我方的回合结束时】[每回合1次]可从我方的废弃区中将1张数码蛋卡牌放回到数码蛋卡组的最下方，并消灭对方1只Lv.数值最低的数码宝贝。此后，可以从我方的手牌中，不支付费用将1张等级不高于Lv.4的数码宝贝卡牌登场到我方空闲的养成区中。",
            ),
        },
    ],
    effects: &[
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
        Effect::staged(
            When::EndOfTurn,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                stages: &END_OF_TURN_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static TAMER: CardDef = CardDef {
        number: "T-TM",
        name: "PlainTamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static UKKO: CardDef = CardDef {
        number: "T-UK",
        name: "ウッコモン",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static EGG: CardDef = CardDef {
        number: "T-EGG",
        name: "Eggmon",
        card_type: CardType::DigiEgg,
        colors: &[Color::White],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static LV3: CardDef = CardDef {
        number: "T-L3",
        name: "Low3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static LV5: CardDef = CardDef {
        number: "T-L5",
        name: "High5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static LV4: CardDef = CardDef {
        number: "T-L4",
        name: "Mid4mon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A Digimon whose [Main] deletes BigUkkomon by effect (fires its [On Deletion]).
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Deletermon",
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

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Deletion]: return all Tamers (both players) to hands, then play a Tamer + an [Ukkomon].
    #[test]
    fn on_deletion_returns_tamers_and_plays() {
        let reg = Registry::new(vec![&CARD, &TAMER, &UKKO, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT16-083"])); // BigUkkomon (deleted by the trigger)
        g.players[0].battle.push(inst(2, &["T-TM"])); // p0 Tamer
        g.players[0].battle.push(inst(3, &["T-DEL"])); // the deleter
        g.players[1].battle.push(inst(10, &["T-TM"])); // p1 Tamer (Q2672 — also bounced)
        // Only the Tamer returned by this effect can be played.
        g.players[0].trash = vec!["T-UK".into()]; // an [Ukkomon] to play from trash
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            if e.decision().unwrap().prompt.label.as_ref() == Some(&PLAY_GATE) {
                assert_eq!(e.game().players[0].hand, vec!["T-TM".to_string()]);
                assert!(!e.game().players[0].battle.iter().any(|i| i.iid == 2));
                assert!(!e.game().players[1].battle.iter().any(|i| i.iid == 10));
            }

            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseGrouped {
                    allow_none: true, ..
                } => e.answer_choice(Answer::Indices(vec![0, 1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "p0 Tamer bounced"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "p1 Tamer bounced (Q2672)"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.iid != 2 && i.stack_top().map(String::as_str) == Some("T-TM")),
            "the newly returned Tamer was played"
        );
        // A Tamer was played from hand and an [Ukkomon] from trash (both back on the field).
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-UK")),
            "[Ukkomon] played from trash"
        );
    }

    // [End of Your Turn]: return a Digi-Egg → delete the opponent's lowest-level Digimon, then play a
    // ≤Lv4 Digimon to empty breeding.
    #[test]
    fn eot_returns_egg_deletes_lowest_and_plays_breeding() {
        let reg = Registry::new(vec![&CARD, &EGG, &LV3, &LV5, &LV4]);
        let mut g = Game::new();
        g.turn = 0; // [End of Your Turn] for p0
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -5; // p0-signed: memory on opponent side → the turn ends on AdvancePhase
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT16-083"]));
        g.players[0].trash = vec!["T-EGG".into()]; // a Digi-Egg to return (cost)
        g.players[0].hand = vec!["T-L4".into()]; // a ≤Lv4 to play to breeding
        // p0 breeding empty.
        g.players[1].battle.push(inst(10, &["T-L3"])); // Lv.3 (lowest)
        g.players[1].battle.push(inst(11, &["T-L5"])); // Lv.5
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            if e.decision().unwrap().prompt.label.as_ref() == Some(&BREED_PICK) {
                assert_eq!(e.game().players[0].egg_deck, vec!["T-EGG".to_string()]);
                assert!(!e.game().players[1].battle.iter().any(|i| i.iid == 10));
            }

            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "lowest-level (Lv.3) opp deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the Lv.5 opp survives"
        );
        // The Digi-Egg returned to the egg deck (out of the trash).
        assert!(
            !c.players[0].trash.iter().any(|x| x == "T-EGG"),
            "the Digi-Egg left the trash"
        );
        // The ≤Lv4 was played to the empty breeding area.
        assert!(
            c.players[0]
                .breeding
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-L4")),
            "the ≤Lv4 Digimon was played to breeding"
        );
    }
    #[test]
    fn no_enemy_does_not_block_egg_cost_or_force_breeding() {
        for (pay, play) in [(false, false), (true, false), (true, true)] {
            let reg = Registry::new(vec![&CARD, &EGG, &LV4]);
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 6;
            g.memory = 3;
            g.next_iid = 40;
            g.players[0].battle.push(inst(1, &["BT16-083"]));
            g.players[0].trash = vec!["T-EGG".into()];
            g.players[0].hand = vec!["T-L4".into()];
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::Pass);
            let mut saw_cost = false;
            let mut saw_breed = false;
            for _ in 0..30 {
                if r != StepResult::AwaitDecision {
                    break;
                }
                let d = e.decision().unwrap().clone();
                if matches!(d.kind, DecisionKind::Optional { .. })
                    && d.prompt.processing_label.as_ref() == Some(EGG_GATE.text())
                {
                    saw_cost = true;
                    if !pay {
                        r = e.answer_choice(Answer::Bool(false));
                        continue;
                    }
                }
                r = match d.kind.selection_kind().clone() {
                    DecisionKind::YesNo | DecisionKind::Confirm
                        if d.prompt
                            .processing_label
                            .as_ref()
                            .or(d.prompt.label.as_ref())
                            == Some(&EGG_GATE) =>
                    {
                        saw_cost = true;
                        e.answer_choice(Answer::Bool(pay))
                    }
                    DecisionKind::ChooseCards { min: 0, .. } => {
                        saw_breed = true;
                        assert_eq!(e.game().players[0].egg_deck, vec!["T-EGG".to_string()]);
                        assert!(e.game().players[0].trash.is_empty());
                        e.answer_choice(Answer::Indices(if play { vec![0] } else { vec![] }))
                    }
                    DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                    DecisionKind::ChoosePendingEffect { options } => {
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    other => panic!("unexpected decision: {other:?}"),
                };
            }
            assert_eq!(r, StepResult::Idle);
            assert!(saw_cost);
            assert_eq!(saw_breed, pay);
            assert_eq!(e.committed().players[0].egg_deck.len(), usize::from(pay));
            assert_eq!(e.committed().players[0].breeding.len(), usize::from(play));
            assert_eq!(e.committed().players[0].hand.len(), usize::from(!play));
        }
    }
}
