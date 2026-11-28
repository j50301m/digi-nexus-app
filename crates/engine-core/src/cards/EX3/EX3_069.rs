//! EX3-069 Trial of the Four Great Dragons（四大竜の試練） — Yellow Option, play cost 8, [Four Great Dragons], rarity R.
//! Effect: [Main] ＜Draw 1＞. Then, place this card in your battle area.
//!         [Main] ＜Delay＞ (By trashing this card in your battle area, activate the effect below. You
//!         can't activate this effect the turn this card enters play.)
//!         ・Play 1 Digimon card with [Four Great Dragons] in its traits from your hand without paying
//!         the cost. The Digimon played by this effect can't digivolve to level 7, and at the end of
//!         your opponent's turn, delete that Digimon.
//! Inherited: (none)
//! Security: [Security] Place this card in its owner's battle area.
//!
//! References: Q3433, Q3434, Q5722, Q5723, §16-17.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex3_069::DELAY_GATE;
use crate::decision::prompt::catalog::ex3_069::PLAY_PICK;

fn fgd_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && crate::card_query::catalog::ex3_069::TRAIT_EXACT_1.matches(&d)
}

/// effect[0] `[Main]`: draw 1, then place this Option in the battle area.
fn main_draw_then_place(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![
        Op::Draw {
            player: ctx.controller,
            n: 1,
        },
        Op::PlaceThisOptionInBattle,
    ]))
}

/// The [Four Great Dragons] Digimon cards in hand, with their hand indices.
fn fgd_hand_cards(ctx: &Ctx) -> Vec<(usize, CardId)> {
    ctx.game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(fgd_digimon))
        .map(|(i, c)| (i, c.clone()))
        .collect()
}

/// effect[1] `[Main]＜Delay＞`: trash this Option, play 1 [Four Great Dragons] Digimon from hand for
/// free; it can't digivolve (permanent, Q5722) and is deleted at the end of the opponent's turn.
const DELAY_PLAY_FGD_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(_me) = ctx.self_iid.clone() else {
            return false; // on-use from hand → no-op
        };

        // §16-17 ＜Delay＞ is a "by trashing this card" cost; §15-7-4 makes paying it the player's choice,
        // and §15-7-5 leaves the hand's [Four Great Dragons] cards to the continuation.

        // The lock and the scheduled delete bind to the instance the play REALLY created — read from
        // the report in the continuation, so a play the board blocked leaves nothing to restrict.
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::Delay,
        offer: CostOffer::Optional(&DELAY_GATE),
        payment: CostPlan::One(CostPart::TrashSelfOption),
        benefit: &EffectStage::Process(|ctx, _| {
            let p = ctx.controller;

            // §15-7-2 / §15-8-3-7: the hand is read, and chosen from, on the post-cost board.
            let cands = fgd_hand_cards(ctx);
            if cands.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
            let Some((index, _)) = ctx
                .for_play(
                    ctx.controller,
                    CardZone::Hand,
                    ctx.pick_from_cards_prompt(opts, 1, 1, &PLAY_PICK),
                )?
                .first()
                .and_then(|&j| cands.get(j))
                .cloned()
            else {
                return Ok(Outcome::Nothing);
            };

            Ok(Outcome::then_sequence(
                vec![Op::PlayCardFromZone {
                    payment: Payment::WithoutPaying,
                    player: p,
                    zone: Zone::Hand,
                    index,
                    trigger_on_play: true,
                    then_grant: None,
                    enters_suspended: false,
                }],
                |ctx, applied| {
                    let Some(played_iid) = applied.played().first().cloned() else {
                        return Ok(Outcome::Nothing);
                    };
                    Ok(Outcome::Sequence(vec![
                        // Q3434: Lv.7 DNA is also prohibited; Q5722: independent of the deletion.
                        Op::Restrict {
                            iid: played_iid.clone(),
                            restriction: Restriction::DigivolveToLevel(7),
                            duration: Duration::Permanent,
                        },
                        // Q5722: the first opponent-end attempt is consumed even if prevented.
                        Op::ScheduleFutureLeave {
                            repeat: false,
                            iid: played_iid,
                            when_turn_count: ctx.game.turn_count(),
                            kind: FutureLeaveKind::Delete,
                            at: FutureLeaveAt::OpponentTurnEnd,
                        },
                    ]))
                },
            ))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "EX3-069",
    name: "四大竜の試練",
    card_type: CardType::Option,
    colors: &[Color::Yellow],
    play_cost: CardNumber::new(8),
    traits: &[crate::TypeTrait::FOUR_GREAT_DRAGONS],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-place",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Place this card in its owner's battle area.",
                "【セキュリティ】このカードをバトルエリアに置く。",
                "【安全區】將此卡片放置在戰鬥區。",
                "【安防】此卡牌置于战斗区。",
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
                "[Main] ＜Draw 1＞. Then, place this card in your battle area.",
                "【メイン】≪1ドロー≫。その後、このカードをバトルエリアに置く。",
                "【主要】《1抽》。之後，將此卡片放置在戰鬥區。",
                "【主要】《抽1张卡》。此后，此卡牌置于战斗区。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] ＜Delay＞ (By trashing this card in your battle area, activate the effect below. You can't activate this effect the turn this card enters play.)・Play 1 Digimon card with [Four Great Dragons] in its traits from your hand without paying the cost. The Digimon played by this effect can't digivolve to level 7, and at the end of your opponent's turn, delete that Digimon.",
                "【メイン】≪ディレイ≫（置いた次のターン以降にこのカードを破棄することで、効果を発揮する）・自分の手札から、特徴に「四大竜」を持つデジモンカード1枚をコストを支払わずに登場させる。この効果で登場したデジモンはLv.7に進化できず、次の相手のターン終了時、そのデジモンを消滅させる。",
                "【主要】《延遲》（在放置後的下一個回合之後廢除此張卡片，即可發揮的效果）・從我方手牌中，1張擁有「四大龍」特徵的數碼寶貝卡片不需耗費消耗值即可登場。以此效果登場的數碼寶貝無法進化到Lv.7，在下一個對方回合結束時，消滅該數碼寶貝。",
                "【主要】《延迟》（在放置的下个回合或之后，可丢弃此卡牌，并发动效果）\n·从我方的手牌中，不支付费用登场1张拥有“四大龙”特征的数码宝贝卡牌。通过此效果登场的数码宝贝无法进化成Lv.7，当下个对方的回合结束时，消灭该数码宝贝。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_draw_then_place(ctx),
        }),
        Effect::staged(
            When::Main,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &DELAY_PLAY_FGD_STAGES,
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::PlaceThisOptionInBattle])),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static MARKER: CardDef = CardDef {
        number: "T-MARK",
        name: "Markermon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FGD: CardDef = CardDef {
        number: "T-FGD",
        name: "ゴッドドラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        traits: &[
            crate::TypeTrait::HOLY_DRAGON,
            crate::TypeTrait::FOUR_GREAT_DRAGONS,
        ],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], entered_turn: u32) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
            .with_entered_turn(entered_turn)
    }

    // [Main]: ＜Draw 1＞ then place this Option in the battle area.
    #[test]
    fn main_draws_one_and_places() {
        let reg = Registry::new(vec![&CARD, &MARKER, &FGD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 30;
        // §4-22: using a yellow Option needs a yellow Digimon/Tamer in play (colour anchor).
        g.players[0].battle.push(inst(2, &["T-FGD"], 0));
        g.players[0].hand = vec!["EX3-069".into()];
        g.players[0].deck = vec!["T-MARK".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-MARK".to_string()),
            "＜Draw 1＞"
        );
        let opt = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("EX3-069"))
            .expect("the Option is placed in the battle area");
        assert_eq!(
            opt.entered_turn, 3,
            "§16-17: the placing turn_count is recorded"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "EX3-069"),
            "the Option was placed, not trashed"
        );
    }

    // [Main]＜Delay＞ (a turn after placement): trash the Option, play a [Four Great Dragons] Digimon
    // from hand for free; it can't digivolve into Lv.7 (permanent) and is scheduled to delete at the opponent's
    // next turn end (Q5722).
    #[test]
    fn delay_plays_fgd_with_digivolve_lock_and_scheduled_delete() {
        let reg = Registry::new(vec![&CARD, &FGD, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 30; // the played FGD gets iid 30
        g.players[0]
            .battle
            .push(inst(1, &["EX3-069"], 0).with_effect_placement()); // placed a PRIOR turn → the lock is open
        g.players[0].hand = vec!["T-FGD".into()];
        let mut e = Engine::new(g, &reg);
        assert!(
            legal_actions(e.committed(), &reg)
                .expect("board query settles")
                .contains(&Action::ActivateMain { iid: 1 }),
            "the ＜Delay＞ is activatable a turn after placement"
        );
        let mut r = e.act(Action::ActivateMain { iid: 1 });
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
            c.players[0].trash.iter().any(|x| x == "EX3-069"),
            "the ＜Delay＞ trashed the Option"
        );
        let fgd = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("T-FGD"))
            .expect("the [Four Great Dragons] Digimon was played for free");
        assert_eq!(fgd.iid, 30, "the played instance took next_iid");
        let reg2 = Registry::new(vec![&CARD, &FGD, &FILLER]);
        assert!(
            crate::collect_modifiers(c, &reg2, 30)
                .contains(&Modifier::Restrict(Restriction::DigivolveToLevel(7))),
            "the played Digimon can't digivolve into Lv.7 (permanent lock)"
        );
        assert!(
            c.pending_future_leaves.iter().any(|f| f.iid == 30
                && f.when_turn_count == 5
                && matches!(f.kind, FutureLeaveKind::Delete)),
            "scheduled to delete at the first matching opponent-end timing after the play"
        );
    }

    fn settle(e: &mut Engine<'_>, mut result: StepResult, accept: bool) {
        for _ in 0..30 {
            if result != StepResult::AwaitDecision {
                return;
            }
            result = match e.decision().unwrap().kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                _ => e.answer_choice(Answer::Bool(accept)),
            };
        }
        panic!("decision loop did not settle");
    }

    #[test]
    fn real_four_great_dragon_may_evolve_into_goldramon_x_but_not_level_seven() {
        use crate::cards::{
            card_bt1_044 as BT1_044, card_bt16_014 as BT16_014, card_ex3_035 as EX3_035,
            card_ex9_045 as EX9_045,
        };
        let reg = Registry::new(vec![
            &CARD,
            &EX3_035::CARD,
            &BT16_014::CARD,
            &EX9_045::CARD,
            &BT1_044::CARD,
            &FILLER,
        ]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0]
            .battle
            .push(inst(1, &["EX3-069"], 0).with_effect_placement());
        g.players[0].battle.push(inst(2, &["BT1-044"], 0));
        g.players[0].hand = vec!["EX3-035".into()];
        g.players[0].deck = vec!["T-FILL".into(); 4];
        let mut e = Engine::new(g, &reg);
        let result = e.act(Action::ActivateMain { iid: 1 });
        settle(&mut e, result, true);
        let locked = e.committed().clone();
        assert_eq!(locked.memory, 10);
        assert!(
            crate::collect_modifiers(&locked, &reg, 30)
                .contains(&Modifier::Restrict(Restriction::DigivolveToLevel(7)))
        );

        let mut x_board = locked.clone();
        x_board.players[0].hand = vec!["BT16-014".into()];
        let mut x = Engine::new(x_board, &reg);
        let evolve = Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 30,
        };
        assert!(
            legal_actions(x.committed(), &reg)
                .expect("board query settles")
                .contains(&evolve)
        );
        let result = x.act(evolve);
        settle(&mut x, result, false);
        let evolved = x.committed().players[0]
            .battle
            .iter()
            .find(|i| i.iid == 30)
            .unwrap();
        assert_eq!(evolved.stack_top().map(String::as_str), Some("BT16-014"));
        assert_eq!(evolved.stack().len(), 2);
        assert_eq!(x.committed().memory, 8);

        for restricted in [false, true] {
            for dna in [false, true] {
                let mut board = locked.clone();
                if !restricted {
                    // A normal arrival provides the same real card without the Delay's effect.
                    *board.players[0]
                        .battle
                        .iter_mut()
                        .find(|i| i.iid == 30)
                        .unwrap() = inst(30, &["EX3-035"], 0);
                }
                board.players[0].hand = vec!["EX9-045".into()];
                let mut e = Engine::new(board, &reg);
                let action = if dna {
                    Action::DnaDigivolve {
                        player: 0,
                        hand_idx: 0,
                        sources: [2, 30],
                    }
                } else {
                    Action::Digivolve {
                        player: 0,
                        hand_idx: 0,
                        target: 30,
                    }
                };
                assert_eq!(
                    legal_actions(e.committed(), &reg)
                        .expect("board query settles")
                        .contains(&action),
                    !restricted,
                    "DNA={dna}, restricted={restricted}"
                );
                let result = e.act(action);
                settle(&mut e, result, false);
                let c = e.committed();
                assert_eq!(
                    c.players[0]
                        .battle
                        .iter()
                        .any(|i| i.stack_top().map(String::as_str) == Some("EX9-045")),
                    !restricted
                );
                assert_eq!(c.memory, if restricted || dna { 10 } else { 5 });
                if restricted {
                    assert_eq!(c.players[0].hand, ["EX9-045"]);
                }
            }
        }
    }

    // §15-8-4 declares on the processing condition alone (trashing this card), and §15-7-5 leaves
    // the hand to the continuation — so the ＜Delay＞ is offered with no [Four Great Dragons] card in
    // hand, and its labeled gate is what keeps the Option from being spent by accident.
    #[test]
    fn the_delay_gate_is_offered_without_fgd_in_hand() {
        let reg = Registry::new(vec![&CARD, &FGD, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0]
            .battle
            .push(inst(1, &["EX3-069"], 0).with_effect_placement()); // placed a prior turn → §16-17 lock open
        g.players[0].hand = vec!["T-FILL".into()]; // a non-FGD card only
        let mut e = Engine::new(g, &reg);
        assert!(
            legal_actions(e.committed(), &reg)
                .expect("board query settles")
                .contains(&Action::ActivateMain { iid: 1 }),
            "the ＜Delay＞ is declarable — its processing condition (trash this card) is payable"
        );
        // Declining the gate costs nothing.
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt.label.as_ref() == Some(&DELAY_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(false))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert!(saw_gate, "the ＜Delay＞ cost was offered as a labeled gate");
        assert!(
            e.committed().players[0].battle.iter().any(|i| i.iid == 1),
            "declined — the Option stayed in the battle area"
        );
    }

    // §16-17: the ＜Delay＞ can't activate the turn the Option entered play.
    #[test]
    fn delay_locked_on_placement_turn() {
        let reg = Registry::new(vec![&CARD, &FGD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0]
            .battle
            .push(inst(1, &["EX3-069"], 5).with_effect_placement()); // entered THIS turn (== turn_count)
        g.players[0].hand = vec!["T-FGD".into()];
        let e = Engine::new(g, &reg);
        assert!(
            !legal_actions(e.committed(), &reg)
                .expect("board query settles")
                .contains(&Action::ActivateMain { iid: 1 }),
            "no ＜Delay＞ activation the placing turn (§16-17)"
        );
    }

    // [Security]: the revealed card places itself in its owner's battle area.
    #[test]
    fn security_places_in_battle() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-FILL"], 0)); // the attacker
        g.players[1].security = vec!["EX3-069".into()];
        g.players[1].deck = vec!["T-FILL".into(), "T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("EX3-069")),
            "the [Security] effect placed the Option in its owner's battle area"
        );
        assert!(
            !c.players[1].trash.iter().any(|x| x == "EX3-069"),
            "placed, not trashed"
        );
    }
}
