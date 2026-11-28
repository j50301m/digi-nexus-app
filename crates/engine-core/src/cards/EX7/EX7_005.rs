//! EX7-005 Kapurimon（カプリモン） — Black Digi-Egg, Lv.2, In-Training, [Lesser].
//! Effect: (none — a Digi-Egg has no printed top effect)
//! Inherited: [Your Turn] [Once Per Turn] When effects place Option cards with the [Three
//!            Musketeers] trait in this Digimon's digivolution cards, gain 1 memory.
//! Security: (none)
//!
//! - Inherited `[Your Turn][Once Per Turn]` `When::WhenUnderPlaced` self-reactor (the EX6-001 idiom):
//!   fires on the CARRIER ("this Digimon") that Kapurimon sits under when an effect places a card in
//!   that carrier's digivolution cards. `WhenUnderPlaced` is subject-keyed to the host, so no
//!   `host == self_iid` gate is needed. Reads `Event::UnderPlaced.placed` and gains 1 memory ONLY
//!   when a placed card is an OPTION card carrying the [Three Musketeers] trait — distinct from
//!   EX6-001 (any card type with [Legend-Arms]) BECAUSE this card is Option-specific (the [Three
//!   Musketeers] payload placed under a Digimon is always an Option — EX7-013/etc. MagnaKidmon's
//!   "place 1 Option card with the [Three Musketeers] trait" line). Gates: `[Your Turn]` (the
//!   controller's turn), `[Once Per Turn]` engine-keyed.

use crate::cards::prelude::*;

/// A placed card that is an OPTION with the [Three Musketeers] trait.
fn three_musketeers_option(d: LiveCard<'_>) -> bool {
    d.is_option_card() && crate::card_query::catalog::ex7_005::TRAIT_EXACT_1.matches(&d)
}

/// `[Your Turn][Once Per Turn]` `When::WhenUnderPlaced`: an Option card with [Three Musketeers]
/// placed in THIS Digimon's digivolution cards → gain 1 memory.
fn on_musketeers_option_placed(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Event::UnderPlaced { placed, .. } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    let has_musketeers_option = placed
        .iter()
        .any(|c| ctx.registry.get(c).is_some_and(three_musketeers_option));
    if !has_musketeers_option {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX7-005",
    name: "カプリモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Black],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::LESSER],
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
            "[Your Turn] [Once Per Turn] When effects place Option cards with the [Three Musketeers] trait in this Digimon's digivolution cards, gain 1 memory.",
            "【自分のターン】[ターンに1回]このデジモンの進化元に特徴に「三銃士」を持つオプションカードが効果で置かれたとき、メモリー+1。",
            "【我方回合】［每回合1次］擁有「三槍手」特徵的行動卡因效果放置在此數碼寶貝的進化元時，記憶體+1。",
            "【我方的回合】[每回合1次]当拥有“三枪手”特征的选项卡牌因效果置于此数码宝贝的进化源中时，内存值+1。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenUnderPlaced,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| on_musketeers_option_placed(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // The carrier Digimon (Kapurimon sits under it as the bottom digivolution card).
    static CARRIER: CardDef = CardDef {
        number: "T-CAR",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // An Option card with the [Three Musketeers] trait → the trigger fires.
    static TM_OPT: CardDef = CardDef {
        number: "T-TMO",
        name: "MusketeerOption",
        card_type: CardType::Option,
        colors: &[Color::Black],
        play_cost: CardNumber::new(6),
        traits: &[crate::TypeTrait::THREE_MUSKETEERS],
        ..CardDef::EMPTY
    };
    // A [Three Musketeers] DIGIMON (control: NOT an Option → no memory gain).
    static TM_DIGI: CardDef = CardDef {
        number: "T-TMD",
        name: "MusketeerDigimon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::THREE_MUSKETEERS],
        ..CardDef::EMPTY
    };
    // A non-[Three Musketeers] Option (control: no memory gain).
    static PLAIN_OPT: CardDef = CardDef {
        number: "T-PLO",
        name: "PlainOption",
        card_type: CardType::Option,
        colors: &[Color::Black],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A placer whose [Main] places trash card 0 under host iid 1 (below-top).
    static PLACER: CardDef = CardDef {
        number: "T-PLC",
        name: "Placermon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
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

    // host stack = [Kapurimon (inherited), Carriermon (top)]; an effect places `placed` under it.
    fn run_place(placed: &'static str) -> i32 {
        let reg = Registry::new(vec![
            &CARD, &CARRIER, &TM_OPT, &TM_DIGI, &PLAIN_OPT, &PLACER,
        ]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 3;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX7-005", "T-CAR"])); // carrier w/ Kapurimon buried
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
    fn gains_memory_when_musketeers_option_placed() {
        assert_eq!(
            run_place("T-TMO"),
            1,
            "a [Three Musketeers] Option placed under → +1 memory"
        );
    }

    // REVERT-PROOF: a [Three Musketeers] DIGIMON (not an Option) placed under must NOT gain memory.
    #[test]
    fn no_gain_for_musketeers_digimon() {
        assert_eq!(
            run_place("T-TMD"),
            0,
            "a [Three Musketeers] Digimon (not Option) → no memory"
        );
    }

    // REVERT-PROOF: a non-[Three Musketeers] Option placed under must NOT gain memory.
    #[test]
    fn no_gain_for_plain_option() {
        assert_eq!(
            run_place("T-PLO"),
            0,
            "a non-[Three Musketeers] Option → no memory"
        );
    }
}
