//! EX6-002 Yokomon（ピョコモン） — Digimon (Digi-Egg) / Blue / Lv.2 / In-Training / [Bulb].
//! Effect: (none — a Digi-Egg has no printed top effect)
//! Inherited: [When Attacking][Once Per Turn] You may place 1 level 3 blue Digimon card from your hand
//!            as this Digimon's bottom digivolution card.
//! Security: (none)
//!
//! - Candidates empty (no level-3 blue Digimon in hand) → the whole box is skipped (nothing to buy).
//!
//! References: §8-1-2-7.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex6_002::PLACE_GATE;
use crate::decision::prompt::catalog::ex6_002::PLACE_PICK;

/// A level-3 blue Digimon card (the hand-place candidate).
fn level3_blue_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_colors().contains(&Color::Blue)
        && d.printed_level().equal_to(3)
}

fn when_attacking_place(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "1 level 3 blue Digimon card from your hand" — candidates with their hand indices.
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(level3_blue_digimon))
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLACE_GATE, |ctx| {
        let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
        let Some(&j) = ctx.pick_from_cards_prompt(opts, 1, 1, &PLACE_PICK)?.first() else {
            return Ok(Outcome::Nothing);
        };
        let Some((index, _)) = cands.get(j) else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![
            Op::PlaceHandCardUnderAsDigivolution {
                host: me,
                hand_index: *index,
                bottom: true,
            },
        ]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "EX6-002",
    name: "ピョコモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Blue],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::BULB],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[When Attacking] [Once Per Turn]",
            "【アタック時】[ターンに1回]",
            "【攻擊時】［每回合1次］",
            "【攻击时】[每回合1次]",
        )),
        text: PromptText::new(
            "[When Attacking] [Once Per Turn] You may place 1 level 3 blue Digimon card from your hand as this Digimon's bottom digivolution card.",
            "【アタック時】[ターンに1回]自分の手札から、青のLv.3のデジモンカード1枚をこのデジモンの進化元の下に置ける。",
            "【攻擊時】［每回合1次］從我方手牌中，可將1張藍色Lv.3的數碼寶貝卡放置在此數碼寶貝的進化元下面。",
            "【攻击时】[每回合1次]可以从我方的手牌中，将1张Lv.3的蓝色数码宝贝卡牌置于此数码宝贝的进化源最下方。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| when_attacking_place(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static CARRIER: CardDef = CardDef {
        number: "T-CAR",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A level-3 blue Digimon in hand — the place candidate.
    static L3B: CardDef = CardDef {
        number: "T-L3B",
        name: "Level3bluemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A level-4 blue Digimon (control: not a candidate).
    static L4B: CardDef = CardDef {
        number: "T-L4B",
        name: "Level4bluemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 20;
        g
    }

    // The carrier attacks the player → place the level-3 blue Digimon from hand as its bottom dv card.
    #[test]
    fn places_level3_blue_on_attack() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &L3B, &L4B]);
        let mut g = base();
        // Carrier: [Yokomon (inherited), Carriermon (top)], unsuspended, can attack.
        g.players[0].battle.push(inst(1, &["EX6-002", "T-CAR"]));
        g.players[0].hand = vec!["T-L4B".into(), "T-L3B".into()]; // only idx 1 qualifies
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // the only candidate
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)), // yes to the place gate; false-answer paths use Bool too
            };
        }
        let c = e.committed();
        let carrier = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("carrier");
        // The level-3 blue Digimon lands at the BOTTOM (index 0) of the stack.
        assert_eq!(
            carrier.stack_bottom().map(String::as_str),
            Some("T-L3B"),
            "the level-3 blue Digimon was placed as the bottom digivolution card"
        );
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-L3B"),
            "the placed card left the hand"
        );
    }

    // REVERT-PROOF: with no level-3 blue Digimon in hand, nothing is placed (box skipped).
    #[test]
    fn no_place_without_candidate() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &L4B]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["EX6-002", "T-CAR"]));
        g.players[0].hand = vec!["T-L4B".into()]; // no level-3 blue Digimon
        let before_stack = 2usize;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        let carrier = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("carrier");
        assert_eq!(
            carrier.stack().len(),
            before_stack,
            "no candidate → nothing placed under the carrier"
        );
        assert_eq!(c.players[0].hand.len(), 1, "the hand is untouched");
    }
}
