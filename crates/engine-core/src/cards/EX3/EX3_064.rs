//! EX3-064 Megidramon（メギドラモン） — Purple Digimon, Lv.6, DP 12000, play cost 12, Mega,
//! [Evil Dragon]/[Four Great Dragons], Virus, rarity SR.
//! Digivolve: Purple Lv.5, cost 4.
//! Effect: This card/Digimon is also treated as [ChaosGallantmon].
//!         [On Play] Delete 1 of your opponent's level 5 or lower Digimon. If this card was played by
//!         [Trial of the Four Great Dragons]'s effect, add 1 to the maximum level of the Digimon you
//!         can delete with this effect.
//!         [On Deletion] If you don't have [Trial of the Four Great Dragons] in play, you may place 1
//!         [Trial of the Four Great Dragons] from your hand in your battle area.
//! Inherited: (none)
//! Security: (none)
//! Q&A: Q3428 — the [On Deletion] PLACES the Trial (§16-17); Trial's own [Main] "place this card in
//!      your battle area" does NOT activate, and it only fires when you DON'T already have a Trial.
//!      Q3429 — the (Rule) always treats this card as if it also has the [ChaosGallantmon] name.
//!
//! References: §2-3-1-4.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex3_064::DELETE_PROMPT;
use crate::decision::prompt::catalog::ex3_064::PLACE_GATE;
use crate::decision::prompt::catalog::ex3_064::PLACE_PICK;

/// Whether the controller has a [Trial of the Four Great Dragons] Option instance in play.
fn has_trial_in_play(ctx: &Ctx) -> bool {
    ctx.game.battle(ctx.controller).any(|inst| {
        top_card_def(ctx.game, ctx.registry, inst.iid()).is_some_and(|d| {
            ctx.game.is_battle_option(ctx.registry, &inst.iid())
                && d.matches_name(&crate::card_query::catalog::ex3_064::NAME_EXACT_1)
        })
    })
}

fn on_play(ctx: &Ctx) -> RunResult {
    // "If this card was played by [Trial]'s effect, add 1 to the maximum level" — the self instance's
    // `entered_by_effect` flag (only Trial plays a [Four Great Dragons] Digimon in this pool).
    let played_by_effect = ctx
        .self_iid
        .clone()
        .clone()
        .and_then(|me| crate::find_instance(ctx.game, me))
        .and_then(|(p, ix)| ctx.game.battle(p).nth(ix))
        .is_some_and(|inst| inst.entered_by_effect());
    let max_lv: u8 = if played_by_effect { 6 } else { 5 };
    Ok(
        match ctx.pick_digimon_prompt(
            Filter::opponent_digimon().max_level(max_lv),
            false,
            &DELETE_PROMPT,
        )? {
            Some(iid) => Outcome::Sequence(vec![Op::Delete { iid }]),
            None => Outcome::Nothing,
        },
    )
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
                .is_some_and(|d| crate::card_query::catalog::ex3_064::NAME_EXACT_1.matches(&d))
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
    number: "EX3-064",
    name: "メギドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(5),
        cost: 4,
        ..DigivolveReq::EMPTY
    }],
    traits: &[
        crate::TypeTrait::EVIL_DRAGON,
        crate::TypeTrait::FOUR_GREAT_DRAGONS,
    ],
    also_named: &["カオスデュークモン"],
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
                "[On Play] Delete 1 of your opponent's level 5 or lower Digimon. If this card was played by [Trial of the Four Great Dragons]'s effect, add 1 to the maximum level of the Digimon you can delete with this effect.",
                "【登場時】Lv.5以下の相手のデジモン1体を消滅させる。「四大竜の試練」の効果で登場していたとき、この効果で選べるLv.+1。",
                "【登場時】消滅對方1隻Lv.5以下的數碼寶貝。以「四大龍的試煉」的效果登場時，使用此效果可以選擇的Lv.+1。",
                "【登场时】消灭对方1只等级不高于Lv.5的数码宝贝。当通过“四大龙的试炼”的效果登场时，通过此效果可以选择的Lv.+1。",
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
                "[On Deletion] If you don't have [Trial of the Four Great Dragons] in play, you may place 1 [Trial of the Four Great Dragons] from your hand in your battle area.",
                "【消滅時】自分の「四大竜の試練」が置かれていないとき、自分の手札から「四大竜の試練」1枚をバトルエリアに置ける。",
                "【消滅時】場上沒有放置我方的「四大龍的試煉」時，從我方手牌中可以將1張「四大龍的試煉」放置在戰鬥區。",
                "【消灭时】当我方的场上没有放置“四大龙的试炼”时，可以从我方手牌中，将1张“四大龙的试炼”置于战斗区。",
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
const TRIAL: &str = "四大竜の試練";

#[cfg(test)]
mod tests {
    use super::*;

    static OPP5: CardDef = CardDef {
        number: "T-O5",
        name: "Opp5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5), // ≤ 5 → deletable by the base effect
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static OPP6: CardDef = CardDef {
        number: "T-O6",
        name: "Opp6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6), // > 5 → NOT deletable by the base effect
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static BIG: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(7),
        dp: CardNumber::new(15000), // deletes Megidramon (12000) in battle
        play_cost: CardNumber::new(15),
        ..CardDef::EMPTY
    };
    // A test [Trial of the Four Great Dragons] Option (for the [On Deletion] place).
    static TRIAL_OPT: CardDef = CardDef {
        number: "T-TRIAL",
        name: "四大竜の試練",
        card_type: CardType::Option,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // Rule: also treated as [ChaosGallantmon].
    #[test]
    fn also_named_chaosgallantmon() {
        assert!(crate::test_name_is(&CARD, "カオスデュークモン"));
        assert!(crate::test_name_is(&CARD, "メギドラモン"));
    }

    // [On Play] (hard-played, `entered_by_effect == false`): deletes an opp ≤ level 5, NOT a level 6.
    #[test]
    fn on_play_deletes_le_level_5() {
        let reg = Registry::new(vec![&CARD, &OPP5, &OPP6]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 12;
        g.next_iid = 30;
        g.players[0].hand = vec!["EX3-064".into()];
        g.players[1].battle.push(inst(10, &["T-O5"], false)); // Lv.5 (deletable)
        g.players[1].battle.push(inst(11, &["T-O6"], false)); // Lv.6 (not deletable)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                // The delete pick offers only the Lv.5 (the Lv.6 is out of range at base max level 5).
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(options.contains(&10), "the Lv.5 is a candidate");
                    assert!(
                        !options.contains(&11),
                        "the Lv.6 is NOT a candidate (base max level 5)"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the Lv.5 opponent was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the Lv.6 opponent survives"
        );
    }

    // [On Deletion] with no Trial in play → place 1 [Trial] from hand into the battle area.
    #[test]
    fn on_deletion_places_trial_from_hand() {
        let reg = Registry::new(vec![&CARD, &BIG, &TRIAL_OPT]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn — p1 deletes Megidramon in battle
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX3-064"], true)); // Megidramon suspended ⇒ attackable
        g.players[0].hand = vec!["T-TRIAL".into()]; // a [Trial] to place
        g.players[1].battle.push(inst(10, &["T-BIG"], false)); // 15000 attacker
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Digimon(1),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Megidramon deleted in battle"
        );
        assert!(
            c.players[0].battle.iter().any(|i| i
                .stack()
                .last()
                .and_then(|x| reg.get(x))
                .is_some_and(|d| d.card_type == CardType::Option && crate::test_name_is(d, TRIAL))),
            "a [Trial] Option was placed in the battle area"
        );
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-TRIAL"),
            "the Trial left the hand"
        );
    }
}
