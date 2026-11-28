//! BT20-009 Veemon（ブイモン） — Digimon / Red / Lv.3 / DP 1000 / play cost 3 / Rookie / Free / [Mini Dragon].
//! Digivolve: Red Lv.2: Cost 0 · Purple Lv.2: Cost 0.
//! [Effect] [Your Turn] When any of your purple Digimon are played, this Digimon may digivolve into a
//!   Digimon card with the [Free] trait in the hand with the digivolution cost reduced by 1.
//! [Inherited] [Your Turn] This Digimon gets +2000 DP.
//! [Security] (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt20_009::DIGIVOLVE_GATE;
use crate::decision::prompt::catalog::bt20_009::DIGIVOLVE_PICK;

// [Your Turn] When any of your purple Digimon are played, this Digimon MAY digivolve into a [Free]-
// attribute Digimon in the hand with the cost reduced by 1.
fn when_purple_played_trigger(ctx: &Ctx) -> bool {
    ctx.event.digimon_plays().any(|play| {
        if ctx.game.turn() != ctx.controller {
            return false; // [Your Turn]
        }
        let &CardPlayFacts {
            ref iid, player, ..
        } = play.receipt();
        if player != ctx.controller {
            return false; // "one of YOUR purple Digimon"
        }
        // The played Digimon must be PURPLE (read its EFFECTIVE colours, §NEW-5).
        if !ctx
            .game
            .effective_colors(ctx.registry, iid)
            .contains(&Color::Purple)
        {
            return false;
        }
        true
    })
}

fn when_purple_played(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let p = ctx.controller;
    // "a Digimon card with the [Free] trait in the hand" = a [Free]-ATTRIBUTE Digimon whose printed
    // line accepts Veemon's top (so it can actually digivolve into it).
    let valid_targets: Vec<usize> = normal_hand_digivolution_candidates(
        ctx,
        me.clone(),
        Payment::PrintedCost { discount: 1 },
        |d| crate::card_query::catalog::bt20_009::TRAIT_EXACT_1.matches(&d),
    )
    .into_iter()
    .map(|(index, _)| index)
    .collect();
    if valid_targets.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&DIGIVOLVE_GATE, |ctx| {
        let opts: Vec<CardId> = valid_targets
            .iter()
            .filter_map(|&i| ctx.game.own_hand().get(i).cloned())
            .collect();
        let Some(&pos) = ctx
            .pick_from_cards_prompt(opts, 1, 1, &DIGIVOLVE_PICK)?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some(&hand_index) = valid_targets.get(pos) else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
            controller: p,
            target: me,
            hand_index,
            payment: Payment::PrintedCost { discount: 1 },
            requirements: crate::effect_evolution::catalog::bt20_009::RESPECT.mode(),
            lines: LineScope::StandardActionRoutes,
            line_cost_cap: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT20-009",
    name: "ブイモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Free,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        // §4-24 DUAL: two single-colour OR-lines (NOT &[Red, Purple]).
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::MINI_DRAGON],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[Your Turn]",
            "【自分のターン】",
            "【我方回合】",
            "【我方的回合】",
        )),
        text: PromptText::new(
            "[Your Turn] When any of your purple Digimon are played, this Digimon may digivolve into a Digimon card with the [Free] trait in the hand with the digivolution cost reduced by 1.",
            "【自分のターン】紫の自分のデジモンが登場したとき、このデジモンを手札の特徴に「フリー」を持つデジモンカードに支払う進化コスト-1で進化できる。",
            "【我方回合】我方紫色數碼寶貝登場時，此數碼寶貝可以耗費進化消耗值-1進化成手牌中擁有「自由種」特徵的數碼寶貝卡。",
            "【我方的回合】当我方的紫色数码宝贝登场时，可以将此数码宝贝以需支付的进化费用-1进化成手牌中拥有“自由”特征的数码宝贝卡牌。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenPlayed,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: Some(EffectCondition::AtTrigger(when_purple_played_trigger)),
            run: |ctx| when_purple_played(ctx),
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Dp(2000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A purple Lv.3 Digimon whose play triggers the window.
    static PURPLE3: CardDef = CardDef {
        number: "T-P3",
        name: "Purple3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };
    // A red (non-purple) Digimon — playing it must NOT trigger the window.
    static RED3: CardDef = CardDef {
        number: "T-R3",
        name: "Red3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };
    // A [Free]-attribute Lv.4 hand card whose red Lv.3 line accepts Veemon (cost 3).
    static FREE4: CardDef = CardDef {
        number: "T-FREE4",
        name: "エクスブイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        attribute: Attribute::Free,
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &PURPLE3, &RED3, &FREE4])
    }

    // Playing a purple Digimon lets Veemon digivolve into a [Free]-attr hand card for cost 3 − 1 = 2.
    #[test]
    fn purple_play_digivolves_veemon_for_cost_minus_one() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10; // headroom so the cheap digivolve doesn't end the turn
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT20-009"])); // Veemon on field
        g.players[0].hand = vec!["T-P3".into(), "T-FREE4".into()];
        g.players[0].deck = vec!["T-R3".into(); 3]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        // Play the purple Digimon from hand (idx 0) → fires the window.
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("Veemon instance");
        assert_eq!(
            me.stack_top().map(String::as_str),
            Some("T-FREE4"),
            "Veemon digivolved into the [Free] card"
        );
        // memory: 10 − 0 (purple play) − (3 − 1 digivolve) = 8.
        assert_eq!(c.memory, 10 - 2, "digivolve paid 3 − 1 = 2");
    }

    // Playing a RED (non-purple) Digimon must NOT trigger the window.
    #[test]
    fn red_play_does_not_trigger() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT20-009"]));
        g.players[0].hand = vec!["T-R3".into(), "T-FREE4".into()];
        g.players[0].deck = vec!["T-R3".into(); 3];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::PlayFromHand { player: 0, idx: 0 }); // play the RED Digimon
        assert_eq!(r, StepResult::Idle, "no window for a non-purple play");
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("ブイモン");
        assert_eq!(
            me.stack_top().map(String::as_str),
            Some("BT20-009"),
            "Veemon did NOT digivolve"
        );
    }

    // Inherited [Your Turn] +2000 DP.
    #[test]
    fn inherited_grants_2000_on_your_turn() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT20-009", "T-FREE4"]));
        let e = Engine::new(g, &reg);
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            4000 + 2000,
            "+2000 on your turn"
        );
    }
}
