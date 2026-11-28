//! EX3-025 Azulongmon（チンロンモン） — Blue Digimon, Lv.6, DP 12000, play cost 12, Mega,
//!   [Holy Dragon]/[Four Great Dragons]/[Four Sovereigns], Data, rarity SR.
//! Digivolve: Blue Lv.5, cost 4.
//! Effect: [On Play] ＜Draw 2＞. (Draw 2 cards from your deck.) Then, if this card was played by
//!         [Trial of the Four Great Dragons]'s effect, gain 2 memory.
//!         [On Deletion] If you don't have a [Trial of the Four Great Dragons] in play, you may place
//!         1 [Trial of the Four Great Dragons] from your hand in your battle area.
//! Inherited: (none)
//! Security: (none)
//!
//! References: Q3402, §16-17.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex3_025::PLACE_GATE;
use crate::decision::prompt::catalog::ex3_025::PLACE_PICK;

/// Whether the controller has a [Trial of the Four Great Dragons] Option instance in their battle area.
fn has_trial_in_play(ctx: &Ctx) -> bool {
    ctx.game.battle(ctx.controller).any(|inst| {
        top_card_def(ctx.game, ctx.registry, inst.iid()).is_some_and(|d| {
            ctx.game.is_battle_option(ctx.registry, &inst.iid())
                && d.matches_name(&crate::card_query::catalog::ex3_025::NAME_EXACT_1)
        })
    })
}

fn on_play(ctx: &Ctx) -> RunResult {
    let mut ops = vec![Op::Draw {
        player: ctx.controller,
        n: 2,
    }];
    // "Then, if this card was played by [Trial]'s effect, gain 2 memory" — the self instance's
    // `entered_by_effect` flag is the in-pool proxy (only Trial plays [Four Great Dragons] Digimon).
    let played_by_effect = ctx
        .self_iid
        .clone()
        .clone()
        .and_then(|me| crate::find_instance(ctx.game, me))
        .and_then(|(p, ix)| ctx.game.battle(p).nth(ix))
        .is_some_and(|inst| inst.entered_by_effect());
    if played_by_effect {
        ops.push(Op::GainMemory {
            player: ctx.controller,
            delta: 2,
        });
    }
    Ok(Outcome::Sequence(ops))
}

fn on_deletion(ctx: &ActivationCtx) -> RunResult {
    if has_trial_in_play(ctx) {
        return Ok(Outcome::Nothing); // "if you don't have a [Trial …] in play"
    }
    let p = ctx.controller;
    let hand_trials: Vec<usize> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry
                .get(c)
                .is_some_and(|d| crate::card_query::catalog::ex3_025::NAME_EXACT_1.matches(&d))
        })
        .map(|(i, _)| i)
        .collect();
    if hand_trials.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLACE_GATE, |ctx| {
        let opts: Vec<CardId> = hand_trials
            .iter()
            .filter_map(|&i| ctx.game.own_hand().get(i).cloned())
            .collect();
        let Some(&pos) = ctx.pick_from_cards_prompt(opts, 1, 1, &PLACE_PICK)?.first() else {
            return Ok(Outcome::Nothing);
        };
        let Some(&hand_index) = hand_trials.get(pos) else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::PlaceOptionFromHandInBattle {
            player: p,
            hand_index,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "EX3-025",
    name: "チンロンモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(5),
        cost: 4,
        ..DigivolveReq::EMPTY
    }],
    traits: &[
        crate::TypeTrait::HOLY_DRAGON,
        crate::TypeTrait::FOUR_GREAT_DRAGONS,
        crate::TypeTrait::FOUR_SOVEREIGNS,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] ＜Draw 2＞. (Draw 2 cards from your deck.) Then, if this card was played by [Trial of the Four Great Dragons]'s effect, gain 2 memory.",
                "【登場時】≪2ドロー≫（自分のデッキからカードを2枚引く）。その後、「四大竜の試練」の効果で登場していたとき、メモリー+2。",
                "【登場時】《2抽》（從我方的卡組中抽取2張卡片）。之後，以「四大龍的試煉」的效果登場時，記憶體+2。",
                "【登场时】《抽2张卡》（从我方的卡组上方抽取2张卡牌）。此后，当通过“四大龙的试炼”的效果登场时，内存值+2。",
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
                "[On Deletion] If you don't have a [Trial of the Four Great Dragons] in play, you may place 1 [Trial of the Four Great Dragons] from your hand in your battle area.",
                "【消滅時】自分の「四大竜の試練」が置かれていないとき、自分の手札から「四大竜の試練」1枚をバトルエリアに置ける。",
                "【消滅時】場上沒有放置我方的「四大龍的試煉」時，從我方手牌中可以將1張「四大龍的試煉」放置在戰鬥區。",
                "【消灭时】当我方的场上没有放置“四大龙的试炼”时，可以从我方的手牌中，将1张“四大龙的试炼”置于战斗区。",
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
                run: |ctx| on_play(ctx),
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

    // The Trial Option (placed / in hand).
    static TRIAL_CARD: CardDef = CardDef {
        number: "T-TRIAL",
        name: "四大竜の試練",
        card_type: CardType::Option,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(8),
        traits: &[crate::TypeTrait::FOUR_GREAT_DRAGONS],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static BASE5: CardDef = CardDef {
        number: "T-B5",
        name: "Base5",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], by_effect: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
            .with_entered_by_effect(by_effect)
    }

    // Hard play from hand (entered_by_effect == false): ＜Draw 2＞ only, no bonus memory.
    #[test]
    fn hard_play_draws_two_no_bonus_memory() {
        let reg = Registry::new(vec![&CARD, &FILLER, &BASE5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 15; // headroom so paying 12 doesn't cross memory / end the turn
        g.next_iid = 50;
        g.players[0].hand = vec!["EX3-025".into()];
        g.players[0].deck = vec!["T-FILL".into(); 4];
        let hand_before = g.players[0].hand.len();
        let mem_before = g.memory;
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        let c = e.committed();
        // Played EX3-025 (−1 hand), drew 2 (+2) → net +1 hand card.
        assert_eq!(c.players[0].hand.len(), hand_before - 1 + 2);
        // Cost 12 paid; NO +2 bonus (entered_by_effect false). Memory dropped by 12 only.
        assert_eq!(
            c.memory,
            mem_before - 12,
            "no +2 bonus memory on a hard play"
        );
    }

    // Played by an effect (entered_by_effect == true, the Trial proxy): ＜Draw 2＞ + gain 2 memory.
    // Driven by a free effect-play (a $ Trial-effect stand-in) via a helper card's [Main].
    #[test]
    fn effect_play_gains_two_memory() {
        // A driver whose [Main] plays EX3-025 from p0's hand for FREE (entered_by_effect = true).
        static DRIVER: CardDef = CardDef {
            number: "T-DRV",
            name: "Drivermon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |_| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::PlayCardFromZone {
                                player: 0,
                                zone: Zone::Hand,
                                index: 0,
                                payment: Payment::WithoutPaying,
                                trigger_on_play: true,
                                then_grant: None,
                                enters_suspended: false,
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &FILLER, &DRIVER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle = vec![inst(1, &["T-DRV"], false)];
        g.players[0].hand = vec!["EX3-025".into()]; // idx 0 for the driver
        g.players[0].deck = vec!["T-FILL".into(); 4];
        let mem_before = g.memory;
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
        let c = e.committed();
        // Free play (no cost) + gain 2 memory (entered_by_effect true).
        assert_eq!(
            c.memory,
            mem_before + 2,
            "+2 bonus memory on an effect play"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("EX3-025"))
        );
    }

    // [On Deletion] with no Trial in play + a Trial in hand: place it in the battle area.
    #[test]
    fn on_deletion_places_trial_from_hand() {
        // A driver whose [Main] deletes iid 1 (Azulongmon) → fires its [On Deletion].
        static KILLER: CardDef = CardDef {
            number: "T-KILL",
            name: "Killermon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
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
        let reg = Registry::new(vec![&CARD, &TRIAL_CARD, &KILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle = vec![inst(1, &["EX3-025"], false), inst(2, &["T-KILL"], false)];
        g.players[0].hand = vec!["T-TRIAL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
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
            "Azulongmon was deleted"
        );
        // The Trial was placed in the battle area (a new Option instance).
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-TRIAL")),
            "Trial placed in the battle area from hand"
        );
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-TRIAL"),
            "Trial left the hand"
        );
    }
}
