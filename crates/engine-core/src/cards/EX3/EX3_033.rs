//! EX3-033 AeroVeedramon（エアロブイドラモン） — Yellow Digimon, Lv.5, DP 7000, play cost 8, Ultimate, [Holy Dragon], Vaccine.
//! Digivolve: Yellow Lv.4: Cost 3.
//! Effect:
//!   [When Digivolving] If you don't have a [Trial of the Four Great Dragons] in play, you may place 1
//!     [Trial of the Four Great Dragons] from your hand in your battle area.
//!   [Opponent's Turn] While you have a Digimon with [Four Great Dragons] in its traits in play, or
//!     [Trial of the Four Great Dragons] is in your battle area, this Digimon gains ＜Blocker＞.
//! Inherited: [Opponent's Turn] All of your Digimon with [Four Great Dragons] in their traits gain
//!   ＜Blocker＞.
//! Security: (none)
//!
//! Q&A references: Q3410.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex3_033::PLACE_GATE;
use crate::decision::prompt::catalog::ex3_033::PLACE_PICK;

fn fgd_trait(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::ex3_033::TRAIT_EXACT_1.matches(&d)
}

/// Whether `player`'s battle area holds a [Trial of the Four Great Dragons] Option instance.
fn trial_option<'g>(
    game: impl ScopedBoardRead<'g>,
    registry: impl RegistryRead<'g>,
    player: Pid,
) -> bool {
    let registry = registry.read_registry();

    game.battle(player).any(|inst| {
        top_card_def(game, registry, inst.iid()).is_some_and(|d| {
            game.is_battle_option(registry, inst.iid())
                && d.matches_name(&crate::card_query::catalog::ex3_033::NAME_EXACT_1)
        })
    })
}

/// Whether `player`'s battle area holds a [Four Great Dragons]-trait Digimon (top card).
fn fgd_digimon_in_play<'g>(
    game: impl ScopedBoardRead<'g>,
    registry: impl RegistryRead<'g>,
    player: Pid,
) -> bool {
    let registry = registry.read_registry();

    game.battle(player).any(|inst| {
        top_card_def(game, registry, inst.iid()).is_some_and(|d| d.is_digimon() && fgd_trait(&d))
    })
}

fn when_digivolving(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    // "If you don't have a [Trial] in play" — gate.
    if trial_option(ctx.game, ctx.registry, p) {
        return Ok(Outcome::Nothing);
    }
    let hand_trials: Vec<usize> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry
                .get(c)
                .is_some_and(|d| crate::card_query::catalog::ex3_033::NAME_EXACT_1.matches(&d))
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

/// printed `[Opponent's Turn]` `Scope::This`: ＜Blocker＞ while the controller has a [Four Great
/// Dragons] Digimon in play OR a [Trial] in their battle area (reads only static board state).
fn self_blocker_condition(pctx: &PersistentCtx) -> bool {
    fgd_digimon_in_play(pctx.game, pctx.registry, pctx.controller)
        || trial_option(pctx.game, pctx.registry, pctx.controller)
}
pub static CARD: CardDef = CardDef {
    number: "EX3-033",
    name: "エアロブイドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(8),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::HOLY_DRAGON],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Digivolving]",
            "【進化時】",
            "【進化時】",
            "【进化时】",
        )),
        text: PromptText::new(
            "[When Digivolving] If you don't have a [Trial of the Four Great Dragons] in play, you may place 1 [Trial of the Four Great Dragons] from your hand in your battle area.",
            "【進化時】自分の「四大竜の試練」が置かれていないとき、自分の手札から、「四大竜の試練」1枚をバトルエリアに置ける。",
            "【進化時】場上沒有放置我方的「四大龍的試煉」時，從我方手牌中可以將1張「四大龍的試煉」放置在戰鬥區。",
            "【进化时】当我方的场上没有放置“四大龙的试炼”时，可以从我方的手牌中，将1张“四大龙的试炼”置于战斗区。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_digivolving(ctx),
        },
    )],
    persistent: &[
        Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::This,
            turn: TurnScope::OpponentTurn,
            apply: PersistentApply::Conditional {
                condition: self_blocker_condition,
                grants: &[Modifier::Keyword(Property::Blocker)],
            },
        },
        Persistent {
            active_at: ActiveAt::Inherited,
            scope: Scope::YourMatching(|d| fgd_trait(d)),
            turn: TurnScope::OpponentTurn,
            apply: PersistentApply::Conditional {
                condition: |_| true,
                grants: &[Modifier::Keyword(Property::Blocker)],
            },
        },
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC: CardDef = CardDef {
        number: "T-SRC",
        name: "Srcmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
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
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static TRIAL_CARD: CardDef = CardDef {
        number: "T-TRIAL",
        name: "四大竜の試練",
        card_type: CardType::Option,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(8),
        traits: &[crate::TypeTrait::FOUR_GREAT_DRAGONS],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Printed [Opponent's Turn] self ＜Blocker＞: live only while a FGD Digimon / Trial is in play.
    #[test]
    fn self_blocker_conditional_on_fgd_in_play() {
        let reg = Registry::new(vec![&CARD, &FGD, &PLAIN]);
        let mut g = Game::new();
        g.turn = 1; // opponent's (p1's) turn — [Opponent's Turn] active for p0
        g.next_iid = 10;
        // AeroVeedramon alone (no FGD in play) → NO Blocker.
        g.players[0].battle.push(inst(1, &["EX3-033"]));
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::Blocker),
            "no FGD/Trial → no ＜Blocker＞"
        );
        // Add a FGD Digimon → self gains ＜Blocker＞.
        g.players[0].battle.push(inst(2, &["T-FGD"]));
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::Blocker,
            true,
        );
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Blocker),
            "FGD in play → self ＜Blocker＞"
        );
    }

    // Printed self ＜Blocker＞ is [Opponent's Turn] only — NOT on your own turn.
    #[test]
    fn self_blocker_only_on_opponent_turn() {
        let reg = Registry::new(vec![&CARD, &FGD]);
        let mut g = Game::new();
        g.turn = 0; // p0's own turn
        g.next_iid = 10;
        g.players[0].battle.push(inst(1, &["EX3-033"]));
        g.players[0].battle.push(inst(2, &["T-FGD"]));
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::Blocker),
            "your turn → no ＜Blocker＞"
        );
    }

    // Inherited [Opponent's Turn]: a buried AeroVeedramon grants ＜Blocker＞ to your FGD Digimon.
    #[test]
    fn inherited_grants_blocker_to_fgd() {
        let reg = Registry::new(vec![&CARD, &FGD, &PLAIN]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn
        g.next_iid = 10;
        // AeroVeedramon buried (inherited box live) under a plain top.
        g.players[0].battle.push(inst(1, &["EX3-033", "T-PLAIN"]));
        g.players[0].battle.push(inst(2, &["T-FGD"])); // a FGD-trait ally
        g.players[0].battle.push(inst(3, &["T-PLAIN"])); // a non-FGD ally (control)
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            2,
            Property::Blocker,
            true,
        );
        assert!(
            crate::has_keyword(&g, &reg, 2, Property::Blocker),
            "FGD ally gains inherited ＜Blocker＞"
        );
        assert!(
            !crate::has_keyword(&g, &reg, 3, Property::Blocker),
            "non-FGD ally does NOT"
        );
    }

    // [When Digivolving]: no Trial in play + a Trial in hand → place it in the battle area.
    #[test]
    fn when_digivolving_places_trial() {
        let reg = Registry::new(vec![&CARD, &SRC, &TRIAL_CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-SRC"]));
        g.players[0].hand = vec!["EX3-033".into(), "T-TRIAL".into()];
        g.players[0].deck = vec!["T-SRC".into(); 3]; // §8-1-3 draw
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
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-TRIAL")),
            "Trial placed in the battle area"
        );
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-TRIAL"),
            "Trial left the hand"
        );
    }
}
