//! BT22-001 Puyoyomon（プヨヨモン） — Digi-Egg / Blue / Lv.2 / DP 1000 / In-Training / [Lesser]/[LIBERATOR].
//! Effect: (none)
//! [Inherited]
//!   [Your Turn] [Once Per Turn] When effects place Digimon cards with [Aqua] or [Sea Animal] in any
//!     of their traits in this Digimon's digivolution cards, ＜Draw 1＞.
//! Security: (none)
//!
//! - Inherited [Your Turn][OPT] `When::WhenUnderPlaced` self-reactor (G1,): when an effect
//!   places a Digimon card with [Aqua]/[Sea Animal] in THIS Digimon's (the carrier's) digivolution
//!   cards (`Event::UnderPlaced.placed`), ＜Draw 1＞ (mandatory, no "may"). `[Once Per Turn]` is
//!   engine-keyed. The carrier's own traits ([Lesser]/[LIBERATOR]) are irrelevant — the gate reads the
//!   PLACED card's traits.

use crate::cards::prelude::*;

/// Inherited [Your Turn][OPT] `When::WhenUnderPlaced`: an [Aqua]/[Sea Animal] Digimon placed in THIS
/// Digimon's digivolution cards → ＜Draw 1＞.
fn on_aqua_sea_placed(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Event::UnderPlaced { placed, .. } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    // 「特徴に「水棲」を含むデジモンカード」
    let aqua_placed = placed.iter().any(|c| {
        ctx.registry.get(c).is_some_and(|d| {
            d.is_digimon_card()
                && crate::card_query::catalog::bt22_001::TRAIT_CONTAINS_1.matches(&d)
        })
    });
    if !aqua_placed {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT22-001",
    name: "プヨヨモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Blue],
    form: Form::InTraining,
    level: CardNumber::new(2),
    dp: CardNumber::new(1000),
    traits: &[crate::TypeTrait::LESSER, crate::TypeTrait::LIBERATOR],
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
            "[Your Turn] [Once Per Turn] When effects place Digimon cards with [Aqua] or [Sea Animal] in any of their traits in this Digimon's digivolution cards, ＜Draw 1＞.",
            "【自分のターン】[ターンに1回]このデジモンの進化元に特徴に「水棲」を含むデジモンカードが効果で置かれたとき、≪1ドロー≫。",
            "【我方回合】［每回合1次］含有「水棲」特徵的數碼寶貝卡因效果放置在此數碼寶貝的進化元時，《1抽》。",
            "【我方的回合】[每回合1次]当特征中包含“水栖”的数码宝贝卡牌因效果被置于此数码宝贝的进化源中时，《抽1张卡》。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenUnderPlaced,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| on_aqua_sea_placed(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static AQUA: CardDef = CardDef {
        number: "T-AQ",
        name: "Aquamon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::AQUATIC],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PL",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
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
    // A placer whose [Main] places trash card 0 under host iid 1.
    static PLACER: CardDef = CardDef {
        number: "T-PLC",
        name: "Placermon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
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

    // host stack = [Puyoyomon (inherited), Carriermon (top)]; an effect places `placed` under it.
    fn run_place(placed: &'static str) -> usize {
        let reg = Registry::new(vec![&CARD, &AQUA, &PLAIN, &CARRIER, &PLACER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 6;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT22-001", "T-CAR"])); // carrier w/ Puyoyomon buried
        g.players[0].battle.push(inst(2, &["T-PLC"])); // the placer
        g.players[0].trash = vec![placed.into()];
        g.players[0].deck = vec!["T-CAR".into(); 3];
        let hand_before = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        e.committed().players[0].hand.len() - hand_before
    }

    #[test]
    fn draws_when_aqua_placed() {
        assert_eq!(
            run_place("T-AQ"),
            1,
            "an [Aqua] Digimon placed under → ＜Draw 1＞"
        );
    }

    #[test]
    fn no_draw_for_plain() {
        assert_eq!(
            run_place("T-PL"),
            0,
            "a non-[Aqua]/[Sea Animal] Digimon → no draw"
        );
    }
}
