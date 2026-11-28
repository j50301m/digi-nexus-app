//! EX6-001 Sakuttomon（サクットモン） — Digimon (Digi-Egg) / Red / Lv.2 / In-Training / [Weapon].
//! Effect: (none — a Digi-Egg has no printed top effect)
//! Inherited: [Your Turn][Once Per Turn] When an effect places a card with the [Legend-Arms] trait in
//!            this Digimon's digivolution cards, gain 1 memory.
//! Security: (none)
//!
//! - Inherited [Your Turn][Once Per Turn] `When::WhenUnderPlaced` self-reactor: fires on the CARRIER
//!   ("this Digimon") that Sakuttomon sits under when an effect places a card in that carrier's
//!   digivolution cards. `WhenUnderPlaced` is subject-keyed to the host, so it only reaches the correct
//!   carrier — no `host == self_iid` gate needed. Reads `Event::UnderPlaced.placed` and gains 1 memory
//!   ONLY when a placed card carries the [Legend-Arms] trait.
//! - The wording is "a CARD with the [Legend-Arms] trait" (card-type-agnostic — a Legend-Arms Option
//!   weapon can be placed under as a digivolution card too), so the inline predicate reads
//!   `base_traits` on ANY card type, NOT the Digimon-only `placed_digimon_has_trait` helper.
//! - Gates: `[Your Turn]` (the controller's turn). `[Once Per Turn]` is engine-keyed.

use crate::cards::prelude::*;

/// `[Your Turn][Once Per Turn]` `When::WhenUnderPlaced`: a card with [Legend-Arms] placed in THIS
/// Digimon's digivolution cards → gain 1 memory.
fn on_legend_arms_placed(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Event::UnderPlaced { placed, .. } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    // "a card with the [Legend-Arms] trait" — any card type (a Legend-Arms Option can be placed under).
    let has_legend_arms = placed.iter().any(|c| {
        ctx.registry
            .get(c)
            .is_some_and(|d| legend_arms(&d, &crate::card_query::catalog::ex6_001::TRAIT_EXACT_1))
    });
    if !has_legend_arms {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX6-001",
    name: "サクットモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Red],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::WEAPON],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[Your Turn] [Once Per Turn]",
            "【自分のターン】[ターンに1回]",
            "【我方回合】［每回合1次］",
            "【我方的回合】[每回合1次]",
        )),
        text: PromptText::new(
            "[Your Turn] [Once Per Turn] When an effect places a card with the [Legend-Arms] trait in this Digimon's digivolution cards, gain 1 memory.",
            "【自分のターン】[ターンに1回]効果でこのデジモンの進化元に特徴に「Legend-Arms」を持つカードが置かれたとき、メモリー+1。",
            "【我方回合】［每回合1次］擁有「Legend-Arms」特徵的卡片因效果放置在此數碼寶貝的進化元時，記憶體+1。",
            "【我方的回合】[每回合1次]当拥有“Legend-Arms”特征的卡牌因效果被置于此数码宝贝进化源中时，内存值+1。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenUnderPlaced,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| on_legend_arms_placed(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A carrier Digimon (Sakuttomon sits under it as the bottom digivolution card).
    static CARRIER: CardDef = CardDef {
        number: "T-CAR",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A Legend-Arms Digimon card to be placed under the carrier by an effect.
    static LA: CardDef = CardDef {
        number: "T-LA",
        name: "LegendArmsmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::WEAPON, crate::TypeTrait::LEGEND_ARMS],
        ..CardDef::EMPTY
    };
    // A non-Legend-Arms Digimon (control: no memory gain).
    static PLAIN: CardDef = CardDef {
        number: "T-PL",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A placer whose [Main] places trash card 0 under host iid 1 (below-top).
    static PLACER: CardDef = CardDef {
        number: "T-PLC",
        name: "Placermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::PlaceTrashCardsUnder {
                            order: PlacementOrder::Choose,
                            player: 0,
                            host: ctx.game.test_reference(1),
                            indices: vec![0],
                            below_top: false,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // host stack = [Sakuttomon (inherited), Carriermon (top)]; an effect places `placed` under it.
    fn run_place(placed: &'static str) -> i32 {
        let reg = Registry::new(vec![&CARD, &CARRIER, &LA, &PLAIN, &PLACER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 3;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX6-001", "T-CAR"])); // carrier w/ Sakuttomon buried
        g.players[0].battle.push(inst(2, &["T-PLC"])); // the placer
        g.players[0].trash = vec![placed.into()];
        let before = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        e.committed().memory - before
    }

    #[test]
    fn gains_memory_when_legend_arms_placed() {
        assert_eq!(
            run_place("T-LA"),
            1,
            "a [Legend-Arms] card placed under → +1 memory"
        );
    }

    // REVERT-PROOF: a non-[Legend-Arms] card placed under must NOT gain memory.
    #[test]
    fn no_gain_for_non_legend_arms() {
        assert_eq!(run_place("T-PL"), 0, "a non-[Legend-Arms] card → no memory");
    }
}
