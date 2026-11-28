//! EX3-034 Angewomon（エンジェウーモン） — Yellow Digimon, Lv.5, DP 7000, play cost 8, Ultimate, [Archangel], Vaccine, rarity R.
//! Digivolve: Yellow Lv.4: Cost 3.
//! Effect: [When Digivolving] If you don't have a [Trial of the Four Great Dragons] in play, you may
//!         place 1 [Trial of the Four Great Dragons] from your hand in your battle area.
//!         [Your Turn][Once Per Turn] When you play a Digimon with [Four Great Dragons] in its traits or
//!         place [Trial of the Four Great Dragons] in your battle area, 1 of your opponent's Digimon
//!         gets -3000 DP for the turn.
//! Inherited: [Your Turn][Once Per Turn] When you play a Digimon with [Four Great Dragons] in its traits
//!            or place a [Trial of the Four Great Dragons] in your battle area, 1 of your opponent's
//!            Digimon gets -3000 DP for the turn.
//! Security: (none)
//!
//! References: Q3411, §15-14-1.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex3_034::DEBUFF_PICK;
use crate::decision::prompt::catalog::ex3_034::PLACE_GATE;
use crate::decision::prompt::catalog::ex3_034::PLACE_PICK;

fn four_great_dragons(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::ex3_034::TRAIT_EXACT_1.matches(&d)
}

/// Whether `player`'s battle area holds a [Trial of the Four Great Dragons] Option instance.
fn trial_in_play<'registry>(
    game: Board<'_>,
    registry: impl RegistryRead<'registry>,
    player: Pid,
) -> bool {
    let registry = registry.read_registry();

    game.battle(player).any(|inst| {
        top_card_def(game, registry, inst.iid()).is_some_and(|d| {
            game.is_battle_option(registry, &inst.iid())
                && d.matches_name(&crate::card_query::catalog::ex3_034::NAME_EXACT_1)
        })
    })
}

/// effect[0] `[When Digivolving]`: if no [Trial] in play, you may place 1 [Trial] from hand.
fn when_digivolving(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    if trial_in_play(ctx.game, ctx.registry, p) {
        return Ok(Outcome::Nothing); // "If you don't have a [Trial] in play"
    }
    let hand_trials: Vec<usize> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry
                .get(c)
                .is_some_and(|d| crate::card_query::catalog::ex3_034::NAME_EXACT_1.matches(&d))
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

/// M1 dual-event box (printed + inherited): when the controller plays a [Four Great Dragons] Digimon
/// OR places a [Trial], 1 opponent Digimon gets -3000 DP for the turn.
fn on_fgd_or_trial_debuff_trigger(ctx: &Ctx) -> bool {
    if ctx.game.turn() != ctx.controller {
        return false; // [Your Turn]
    }
    let fires = match ctx.event.clone() {
        Event::CardsPlayed { .. } => ctx.event.digimon_plays().any(|play| {
            play.player == ctx.controller
                && top_card_def(ctx.game, ctx.registry, play.iid.clone())
                    .is_some_and(|d| four_great_dragons(&d))
        }),
        Event::OptionPlacedInBattle { iid, owner } => {
            owner == ctx.controller
                && top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| {
                    d.matches_name(&crate::card_query::catalog::ex3_034::NAME_EXACT_1)
                })
        }
        _ => return false,
    };
    if !fires {
        return false;
    }
    true
}

fn on_fgd_or_trial_debuff(ctx: &Ctx) -> RunResult {
    // "1 of your opponent's Digimon gets -3000 DP for the turn" — mandatory pick when a target exists.
    let Some(target) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ModifyDp {
        iid: target,
        delta: -3000,
        duration: Duration::ThisTurn,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX3-034",
    name: "エンジェウーモン",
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
    traits: &[crate::TypeTrait::ARCHANGEL],
    effect_texts: &[
        EffectText {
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
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn][Once Per Turn]",
                "【自分のターン】［ターンに1回］",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn][Once Per Turn] When you play a Digimon with [Four Great Dragons] in its traits or place [Trial of the Four Great Dragons] in your battle area, 1 of your opponent's Digimon gets -3000 DP for the turn.",
                "【自分のターン】［ターンに1回］特徴に「四大竜」を持つ自分のデジモンが登場したときか、自分の「四大竜の試練」がバトルエリアに置かれたとき、このターンの間、相手のデジモン1体をDP-3000。",
                "【我方回合】［每回合1次］我方擁有「四大龍」特徵的數碼寶貝登場時，或我方的「四大龍的試煉」放置在戰鬥區時，在這個回合，對方1隻數碼寶貝的DP值-3000。",
                "【我方的回合】[每回合1次]当我方拥有“四大龙”特征的数码宝贝登场时，或当我方的“四大龙的试炼”置于战斗区时，本回合中，对方1只数码宝贝的DP-3000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Your Turn][Once Per Turn]",
                "【自分のターン】［ターンに1回］",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn][Once Per Turn] When you play a Digimon with [Four Great Dragons] in its traits or place a [Trial of the Four Great Dragons] in your battle area, 1 of your opponent's Digimon gets -3000 DP for the turn.",
                "【自分のターン】［ターンに1回］特徴に「四大竜」を持つ自分のデジモンが登場したときか、自分の「四大竜の試練」がバトルエリアに置かれたとき、このターンの間、相手のデジモン1体をDP-3000。",
                "【我方回合】［每回合1次］我方擁有「四大龍」特徵的數碼寶貝登場時，或我方的「四大龍的試煉」放置在戰鬥區時，在這個回合，對方1隻數碼寶貝的DP值-3000。",
                "【我方的回合】[每回合1次]当我方拥有“四大龙”特征的数码宝贝登场时，或当我方的“四大龙的试炼”置于战斗区时，本回合中，对方1只数码宝贝的DP-3000。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenPlayedOrOptionPlacedInBattle,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: Some(EffectCondition::AtTrigger(on_fgd_or_trial_debuff_trigger)),
                run: |ctx| on_fgd_or_trial_debuff(ctx),
            },
        ),
        Effect::new(
            When::WhenPlayedOrOptionPlacedInBattle,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: Some(EffectCondition::AtTrigger(on_fgd_or_trial_debuff_trigger)),
                run: |ctx| on_fgd_or_trial_debuff(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC4: CardDef = CardDef {
        number: "T-SRC4",
        name: "Src4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static FGD: CardDef = CardDef {
        number: "T-FGD",
        name: "ホーリードラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[
            crate::TypeTrait::HOLY_DRAGON,
            crate::TypeTrait::FOUR_GREAT_DRAGONS,
        ],
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static TRIAL_CARD: CardDef = CardDef {
        number: "T-TRIAL",
        name: "四大竜の試練",
        card_type: CardType::Option,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(0),
        traits: &[crate::TypeTrait::FOUR_GREAT_DRAGONS],
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |_| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::PlaceThisOptionInBattle,
                ]))
            },
        })],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving] places a [Trial]; the placement then triggers the printed M1 box → an opponent
    // Digimon gets -3000 DP for the turn. (Q3411: the placed Trial's own [Main] does NOT activate.)
    #[test]
    fn when_digivolving_places_trial_and_m1_debuffs_on_placement() {
        let reg = Registry::new(vec![&CARD, &SRC4, &TRIAL_CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-SRC4"])); // digivolve source
        g.players[0].hand = vec!["EX3-034".into(), "T-TRIAL".into()];
        g.players[0].deck = vec!["T-SRC4".into(); 2]; // §8-1-3 draw
        g.players[1].battle.push(inst(9, &["T-OPP"])); // the -3000 target (base DP 7000)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // place the Trial
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // which Trial
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![9])), // the -3000 target
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-TRIAL")),
            "the [Trial] was placed in the battle area"
        );
        let reg2 = Registry::new(vec![&CARD, &SRC4, &TRIAL_CARD, &OPP]);
        assert_eq!(
            crate::effective_dp(c, &reg2, 9),
            4000,
            "the M1 box reacted to the Trial placement → opponent Digimon at 7000 − 3000 = 4000"
        );
    }

    // Printed M1 (Angewomon on top): playing a [Four Great Dragons] Digimon gives 1 opponent Digimon
    // -3000 DP for the turn.
    #[test]
    fn printed_m1_debuffs_on_fgd_play() {
        let reg = Registry::new(vec![&CARD, &FGD, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX3-034"])); // Angewomon on TOP → printed box live
        g.players[0].hand = vec!["T-FGD".into()];
        g.players[1].battle.push(inst(9, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![9])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let reg2 = Registry::new(vec![&CARD, &FGD, &OPP]);
        assert_eq!(
            crate::effective_dp(c, &reg2, 9),
            4000,
            "printed M1: 7000 − 3000 = 4000"
        );
    }

    // Inherited M1 (Angewomon buried): playing a [Four Great Dragons] Digimon still gives 1 opponent
    // Digimon -3000 DP for the turn.
    #[test]
    fn inherited_m1_debuffs_on_fgd_play() {
        let reg = Registry::new(vec![&CARD, &TOP, &FGD, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX3-034", "T-TOP"])); // Angewomon buried → inherited box live
        g.players[0].hand = vec!["T-FGD".into()];
        g.players[1].battle.push(inst(9, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![9])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let reg2 = Registry::new(vec![&CARD, &TOP, &FGD, &OPP]);
        assert_eq!(
            crate::effective_dp(c, &reg2, 9),
            4000,
            "inherited M1: 7000 − 3000 = 4000"
        );
    }
}
