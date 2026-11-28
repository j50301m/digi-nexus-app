//! EX5-024 Azulongmon ACE（チンロンモンACE） — Digimon / Blue·Yellow / Lv.6 / DP 12000 / play 7 / Mega / Data /
//!   [Holy Dragon]·[Four Great Dragons]·[Four Sovereigns].
//! Digivolve: Blue·Yellow Lv.5: Cost 4. [Special Digivolution Condition] [Digivolve] Lv.5
//!   w/[Deva] trait: Cost 3.
//! [Effect]
//!   {Hand} [Counter] ＜Blast Digivolve＞ (One of your Digimon may digivolve into this card without
//!     paying the cost.)
//!   [On Play][When Digivolving] Return 1 of your opponent's level 5 or lower Digimon to the hand.
//!     Then, unsuspend 1 of your Digimon with the [Deva], [Four Great Dragons] or [Four Sovereigns]
//!     trait.
//!   [On Deletion] Delete 1 of your opponent's highest level Digimon.
//! [Inherited] (none)
//! [Security] (none)
//!
//! [Special Rule] ＜Overflow (-4)＞.
//!
//! - digivolve: printed "Blue·Yellow Lv.5 cost 4" = §4-24 OR → TWO single-colour lines; the special
//!   "Lv.5 w/[Deva]" trait line = cost 3.
//!
//! References: §2-3-1-4.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex5_024::HIGHEST_LEVEL_PICK;
use crate::decision::prompt::catalog::ex5_024::RETURN_PICK;
use crate::decision::prompt::catalog::ex5_024::UNSUSPEND_PICK;

fn hand_counter_blast(ctx: &Ctx) -> RunResult {
    let sources = ctx.blast_digivolve_sources("EX5-024");
    if sources.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(target) = ctx
        .pick_from_iids_prompt(sources, 0, 1, &BLAST_DIGIVOLVE_PROMPT)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::BlastDigivolve {
        target,
        hand_index: match ctx.activating_hand_idx() {
            Some(index) => index,
            None => return Ok(Outcome::Nothing),
        },
        payment: Payment::WithoutPaying,
    }]))
}

/// `[On Play]`/`[When Digivolving]`: return 1 opponent Lv.5-or-lower Digimon to hand, then unsuspend
/// 1 of your [Deva]/[Four Great Dragons]/[Four Sovereigns] Digimon.
fn return_then_unsuspend(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    // Return 1 opponent Lv.5-or-lower Digimon to hand.
    let ret_cands = ctx.all_digimons(Filter::opponent_digimon().max_level(5));
    if !ret_cands.is_empty()
        && let Some(t) = ctx
            .pick_from_iids_prompt(ret_cands, 1, 1, &RETURN_PICK)?
            .first()
            .cloned()
    {
        ops.push(Op::ReturnToHand { iid: t });
    }
    if ops.is_empty() {
        unsuspend_trait_digimon(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, |ctx, _| {
            unsuspend_trait_digimon(ctx)
        }))
    }
}

fn unsuspend_trait_digimon(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    // The trait condition applies regardless of orientation (§1-3-3).
    let uns_cands: Vec<Iid> = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|iid| {
            top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| {
                crate::card_query::catalog::ex5_024::TRAIT_EXACT_1.matches(&d)
                    || crate::card_query::catalog::ex5_024::TRAIT_EXACT_2.matches(&d)
                    || crate::card_query::catalog::ex5_024::TRAIT_EXACT_3.matches(&d)
            })
        })
        .collect();
    if !uns_cands.is_empty()
        && let Some(t) = ctx
            .pick_from_iids_prompt(uns_cands, 1, 1, &UNSUSPEND_PICK)?
            .first()
            .cloned()
    {
        ops.push(Op::Unsuspend { iid: t });
    }
    Ok(Outcome::Sequence(ops))
}

/// `[On Deletion]`: delete 1 of the opponent's highest LEVEL Digimon.
fn on_deletion_delete_highest_level(ctx: &Ctx) -> RunResult {
    delete_one_highest_opponent(
        ctx,
        // Ruling 57 invariant A (§2-9-2 / Q2807 / Q3796): a LEVEL-LESS Digimon has no level, so
        // it neither sets nor ties the level extreme — not level 0, not an `i32::MAX` sentinel.
        |ctx, i| ctx.level(&i),
        &HIGHEST_LEVEL_PICK,
    )
}

pub static CARD: CardDef = CardDef {
    number: "EX5-024",
    name: "チンロンモンACE",
    card_type: CardType::Digimon,
    colors: &[Color::Blue, Color::Yellow],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        // Printed "Blue·Yellow Lv.5 cost 4" = §4-24 OR → two single-colour lines.
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.5 w/[Deva] trait: Cost 3.
        DigivolveReq {
            level: Some(5),
            cost: 3,
            traits: &["デーヴァ"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::HOLY_DRAGON,
        crate::TypeTrait::FOUR_GREAT_DRAGONS,
        crate::TypeTrait::FOUR_SOVEREIGNS,
    ],
    also_named: &["チンロンモン"],
    properties: &[Property::BlastDigivolve, Property::Overflow(4)],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "{Hand}[Counter]",
                "［手札］【カウンター】",
                "［手牌］【反擊】",
                "[手牌]【反击】",
            )),
            text: PromptText::new(
                "{Hand}[Counter] ＜Blast Digivolve＞ (One of your Digimon may digivolve into this card without paying the cost.)",
                "［手札］【カウンター】≪ブラスト進化≫（自分のデジモンをこのカードにコストを支払わずに進化できる）",
                "［手牌］【反擊】《BLAST進化》（我方數碼寶貝不需耗費消耗值即可進化成這張卡片）",
                "[手牌]【反击】《突风进化》（我方的数码宝贝可以不支付费用进化成此卡牌）",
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
                "[On Deletion] Delete 1 of your opponent's highest level Digimon.",
                "【消滅時】最もLv.の高い相手のデジモン1体を消滅させる。",
                "【消滅時】消滅對方1隻Lv.最高的數碼寶貝。《數據溢位《-4》》（若從戰鬥區或卡片下面被送到其他的區域時，記憶體-4）",
                "【消灭时】消灭对方1只Lv.最高的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play][When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play][When Digivolving] Return 1 of your opponent's level 5 or lower Digimon to the hand. Then, unsuspend 1 of your Digimon with the [Deva], [Four Great Dragons] or [Four Sovereigns] trait.",
                "【登場時】【進化時】Lv.5以下の相手のデジモン1体を手札に戻す。その後、特徴に「デーヴァ」/「四大竜」/「四聖獣」を持つ自分のデジモン1体をアクティブにする。",
                "【登場時】【進化時】將對方1隻Lv.5以下的數碼寶貝放回手牌。之後，將我方1隻擁有「十二神將」/「四大龍」/「四聖獸」特徵的數碼寶貝置為活動狀態。",
                "【登场时】【进化时】将对方1只等级不高于Lv.5的数码宝贝放回到其手牌中。此后，将我方1只拥有“十二神将”/“四大龙”/“四圣兽”特征的数码宝贝转换为活跃状态。",
            ),
        },
    ],
    effects: &[
        Effect::hand(
            HandTiming::Counter,
            EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| hand_counter_blast(ctx),
            },
        ),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| return_then_unsuspend(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| return_then_unsuspend(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion_delete_highest_level(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // An opponent Lv.5 Digimon (a return target) and a Lv.6 (not returnable).
    static FOE_LV5: CardDef = CardDef {
        number: "T-F5",
        name: "FoeFive",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static FOE_LV6: CardDef = CardDef {
        number: "T-F6",
        name: "FoeSix",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    // A suspended [Deva] Digimon of yours (the unsuspend target).
    static DEVA5: CardDef = CardDef {
        number: "T-DEVA5",
        name: "Devamon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::DEVA],
        ..CardDef::EMPTY
    };
    static PLAIN5: CardDef = CardDef {
        number: "T-PL5",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // A Main-phase helper that deletes iid 1 (Azulongmon) to drive its [On Deletion].
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Delmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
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

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // [On Play]: return the opponent's Lv.5 (the Lv.6 is not returnable), then unsuspend the
    // suspended [Deva] Digimon. Azulongmon enters via a from-hand play.
    #[test]
    fn on_play_returns_lv5_and_unsuspends_trait() {
        let reg = Registry::new(vec![&CARD, &FOE_LV5, &FOE_LV6, &DEVA5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 8;
        g.next_iid = 40;
        g.players[0].hand = vec!["EX5-024".into()];
        g.players[0].deck = vec!["T-PL5".into(); 3];
        g.players[0].battle.push(inst(2, &["T-DEVA5"], true)); // your suspended [Deva]
        g.players[1].battle.push(inst(10, &["T-F5"], false)); // Lv.5 → returnable
        g.players[1].battle.push(inst(11, &["T-F6"], false)); // Lv.6 → not returnable
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    // return pick offers only iid 10; unsuspend pick offers only iid 2.
                    if options.contains(&2) {
                        assert!(
                            e.game().players[1]
                                .hand
                                .iter()
                                .any(|card| card.number() == "T-F5"),
                            "return precedes unsuspend selection"
                        );
                        assert!(!e.game().players[1].battle.iter().any(|i| i.iid == 10));
                    }
                    let pick = *options.first().expect("has an option");
                    e.answer_choice(Answer::Iids(vec![pick]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the Lv.5 opponent was returned to hand"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the Lv.6 opponent stays"
        );
        assert!(
            c.players[1]
                .hand
                .iter()
                .any(|card| card.number() == &"T-F5".to_string()),
            "the returned Digimon is in the opponent's hand"
        );
        let deva = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("deva");
        assert!(
            !deva.suspended,
            "your suspended [Deva] Digimon was unsuspended"
        );
    }

    // A non-trait suspended Digimon is NOT an unsuspend target (revert-proof for the trait gate).
    #[test]
    fn unsuspend_requires_the_trait() {
        let reg = Registry::new(vec![&CARD, &FOE_LV5, &PLAIN5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 8;
        g.next_iid = 40;
        g.players[0].hand = vec!["EX5-024".into()];
        g.players[0].deck = vec!["T-PL5".into(); 3];
        g.players[0].battle.push(inst(2, &["T-PL5"], true)); // suspended but NO trait
        g.players[1].battle.push(inst(10, &["T-F5"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    let pick = *options.first().expect("has an option");
                    e.answer_choice(Answer::Iids(vec![pick]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the Lv.5 opponent was returned"
        );
        let plain = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("plain");
        assert!(plain.suspended, "a non-trait Digimon is not unsuspended");
    }

    // effect[0] {Hand}[Counter] ＜Blast Digivolve＞: during the opponent's attack, Azulongmon ACE
    // digivolves out of hand onto the Lv.5 source for free. The new active Four Sovereigns
    // remains the mandatory unsuspend target; the Lv.6 opponent is not returnable.
    #[test]
    fn hand_counter_blast_digivolves_a_source_for_free() {
        let reg = Registry::new(vec![&CARD, &PLAIN5, &FOE_LV6]);
        let mut g = Game::new();
        g.turn = 1; // the opponent's turn — the counter window belongs to p0
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = -3; // memory on the turn player's side (§6-1-4)
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-PL5"], false)); // the Blue Lv.5 blast source
        g.players[0].hand = vec!["EX5-024".into()];
        g.players[0].security = vec![SecCard::down("T-F6".into())]; // 1 check → 1 window
        g.players[1].battle.push(inst(20, &["T-F6"], false)); // Lv.6 attacker: not returnable
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 20,
                target: crate::AttackTargetData::Player,
            },
            &[
                // §11-3-1: the counter window IS the declaration.
                Answer::Indices(vec![0]),
                Answer::Iids(vec![1]),
                Answer::Iids(vec![1]), // The newly evolved active Four Sovereigns is the mandatory target.
            ],
        );
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("EX5-024"),
            "blast-digivolved onto the source"
        );
        assert_eq!(c.memory, -3, "＜Blast Digivolve＞ pays no cost");
    }

    // effect[2] [When Digivolving]: the same return-then-unsuspend body off a real digivolution.
    #[test]
    fn when_digivolving_returns_lv5_and_unsuspends_trait() {
        let reg = Registry::new(vec![&CARD, &PLAIN5, &DEVA5, &FOE_LV5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(2, &["T-PL5"], false)); // the Blue Lv.5 digivolve source
        g.players[0].battle.push(inst(3, &["T-DEVA5"], true)); // suspended [Deva] = unsuspend target
        g.players[0].hand = vec!["EX5-024".into()];
        g.players[0].deck = vec!["T-PL5".into(); 3]; // §8-1-3 draw
        g.players[1].battle.push(inst(10, &["T-F5"], false)); // Lv.5 → returnable
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 2,
            },
            &[
                Answer::Iids(vec![10]), // return the opponent's Lv.5
                Answer::Iids(vec![3]),  // unsuspend the [Deva]
            ],
        );
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the opponent's Lv.5 left the battle area"
        );
        assert!(
            c.players[1]
                .hand
                .iter()
                .any(|card| card.number() == &"T-F5".to_string()),
            "…back to its owner's hand"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 3)
                .map(|i| i.suspended),
            Some(false),
            "the suspended [Deva] was unsuspended"
        );
        assert_eq!(crate::memory_from(c, 0), 5 - 4, "the Blue Lv.5 line cost 4");
    }

    // [On Deletion]: deleting Azulongmon deletes 1 of the opponent's HIGHEST LEVEL Digimon (6 > 5).
    #[test]
    fn on_deletion_deletes_highest_level_opponent() {
        let reg = Registry::new(vec![&CARD, &DELETER, &FOE_LV5, &FOE_LV6]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX5-024"], false));
        g.players[0].battle.push(inst(9, &["T-DEL"], false));
        g.players[1].battle.push(inst(10, &["T-F5"], false)); // level 5
        g.players[1].battle.push(inst(11, &["T-F6"], false)); // level 6 (highest)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 9 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    let pick = *options.first().expect("has an option");
                    e.answer_choice(Answer::Iids(vec![pick]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "the highest-level (6) opponent was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "the lower-level (5) opponent stays"
        );
    }

    use crate::state_selection_test_support::{input, instance as selection_b_instance};

    fn selection_b_game() -> Game {
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.turn_count = 5;
        game.memory = 10;
        game.next_iid = 100;
        game
    }

    fn selection_b_default(decision: &Decision) -> Answer {
        match decision.kind.selection_kind() {
            DecisionKind::ChoosePendingEffect { options } => Answer::Number(options.len() as i32),
            _ if matches!(decision.kind, DecisionKind::Optional { .. }) => Answer::Optional(None),
            _ => crate::card_test_choices::first_complete_selection(&decision.kind),
        }
    }

    fn selection_b_drive<'r>(
        engine: &mut Engine<'r>,
        registry: &'r Registry,
        requested: Action,
        mut choose: impl FnMut(&Decision, &Game) -> Answer,
    ) -> Vec<crate::CompletedAction> {
        let action = crate::legal_actions(engine.game(), registry)
            .expect("legal board query")
            .into_iter()
            .find(|action| *action == requested)
            .expect("scenario action is currently legal");
        let mut result = input(engine, registry, Ok(action));
        let mut completed = Vec::new();
        for _ in 0..64 {
            completed.extend_from_slice(engine.completed_steps());
            if result != StepResult::AwaitDecision {
                assert_eq!(result, StepResult::Idle);
                return completed;
            }
            let decision = engine.decision().expect("paused decision").clone();
            let requested = choose(&decision, engine.game());
            let answer = match (&decision.kind, requested) {
                (DecisionKind::Optional { .. }, Answer::Bool(false)) => Answer::Optional(None),
                (DecisionKind::Optional { .. }, Answer::Iids(iids)) if iids.is_empty() => {
                    Answer::Optional(None)
                }
                (_, answer @ Answer::Optional(_)) => answer,
                (_, answer) => decision.kind.selected_answer(answer),
            };
            result = input(engine, registry, Err(answer));
        }
        panic!(
            "scenario exceeded the decision bound: {:?}",
            engine.decision()
        );
    }

    fn selection_b_options(decision: &Decision, expected: &[crate::Iid]) {
        let DecisionKind::ChooseDigimon { options, .. } = decision.kind.selection_kind() else {
            panic!("expected target selection")
        };
        assert_eq!(
            options, expected,
            "printed target conditions permit both orientations"
        );
    }

    #[test]
    fn selection_b_trait_target_keeps_active_and_excludes_wrong_trait() {
        let plain = &crate::cards::card_st1_03::CARD;
        assert!(CARD.traits.contains(&crate::TypeTrait::FOUR_SOVEREIGNS));
        let registry = Registry::new(vec![&CARD, plain]);
        for chosen in [2, 3] {
            let mut game = selection_b_game();
            game.players[0].battle = vec![
                selection_b_instance(2, &[CARD.number], false),
                selection_b_instance(3, &[CARD.number], true),
                selection_b_instance(4, &[plain.number], true),
            ];
            game.players[0].hand = vec![CARD.number.into()];
            game.players[1].battle = vec![selection_b_instance(10, &[plain.number], false)];
            let mut engine = Engine::new(game, &registry);
            let mut saw = false;
            selection_b_drive(
                &mut engine,
                &registry,
                Action::PlayFromHand { player: 0, idx: 0 },
                |d, g| {
                    if d.prompt.label.as_ref() == Some(UNSUSPEND_PICK.text()) {
                        saw = true;
                        selection_b_options(d, &[2, 3, 100]);
                        assert!(g.players[1].battle.is_empty());
                        Answer::Iids(vec![chosen])
                    } else {
                        selection_b_default(d)
                    }
                },
            );
            assert!(saw);
            assert!(
                engine.game().players[0]
                    .battle
                    .iter()
                    .any(|i| i.iid == 3 && i.suspended == (chosen != 3))
            );
            assert!(
                engine.game().players[0]
                    .battle
                    .iter()
                    .any(|i| i.iid == 4 && i.suspended)
            );
        }
    }
}
