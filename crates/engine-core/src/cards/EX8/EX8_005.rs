//! EX8-005 Tumblemon（ゴロモン） — Black Digi-Egg, Lv.2, In-Training, [Rock]/[LIBERATOR].
//! Effect: (none — a Digi-Egg has no printed top effect)
//! Inherited: When effects trash this card from a [Mineral] or [Rock] trait Digimon's digivolution
//!            cards, gain 1 memory.
//! Security: (none)
//!
//! - The inherited trigger checks the original host traits captured before trashing.

use crate::cards::prelude::*;

/// The inherited-slot reactor: when an effect trashes this dv card, gain 1 memory.
fn on_trashed_gain_memory(ctx: &Ctx) -> RunResult {
    let Event::ThisDigivolutionCardTrashed { owner, .. } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: *owner,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX8-005",
    name: "ゴロモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Black],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::ROCK, crate::TypeTrait::LIBERATOR],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: None,
        text: PromptText::new(
            "When effects trash this card from a [Mineral] or [Rock] trait Digimon's digivolution cards, gain 1 memory.",
            "このカードが特徴に「鉱物型」/「鉱石型」を持つデジモンの進化元から効果で破棄されたとき、メモリー+1。",
            "這張卡片因效果而從擁有「礦物型」/「礦石型」特徵的數碼寶貝進化元中被廢除時，記憶體+1。",
            "当此卡牌因效果从拥有“矿物型”/“矿石型”特征的数码宝贝进化源中被丢弃时，内存值+1。",
        ),
    }],
    effects: &[Effect::new(
        When::ThisDigivolutionCardTrashed,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: Some(EffectCondition::AtTrigger(|ctx| {
                trashed_from_host_with_traits(
                    ctx,
                    &[
                        &crate::card_query::catalog::ex8_005::TRAIT_EXACT_1,
                        &crate::card_query::catalog::ex8_005::TRAIT_EXACT_2,
                    ],
                )
            })),
            run: |ctx| on_trashed_gain_memory(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Rock]-trait Lv.3 host over Tumblemon.
    static ROCK_HOST: CardDef = CardDef {
        number: "T-ROCK",
        name: "Rockmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::ROCK],
        ..CardDef::EMPTY
    };

    // A p1 [Main] deleter that trashes the bottom digivolution card (index 0 = Tumblemon) of iid 1.
    static TRASHER: CardDef = CardDef {
        number: "T-TRASH",
        name: "Trashmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(0),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::TrashDigivolutionAt {
                            iid: ctx.game.test_reference(1),
                            stack_indices: vec![0]
                                .into_iter()
                                .map(|position| {
                                    crate::SelectedUnderCardData::test_selected(
                                        ctx.game.test_reference(1),
                                        position,
                                    )
                                })
                                .collect(), // the bottom card = the Digi-Egg Tumblemon,
                            count: None,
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

    // An effect trashing Tumblemon from a digivolution stack → the owner gains 1 memory. Driven through
    // the real engine (a p1 [Main] trashes the dv card). Revert-sensitive: without the body no memory
    // is gained.
    #[test]
    fn effect_trash_of_this_card_gains_memory() {
        let reg = Registry::new(vec![&CARD, &ROCK_HOST, &TRASHER]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn so p1 can ActivateMain
        g.phase = Phase::Main;
        g.memory = 0; // p1's side memory (game.memory is p0-signed)
        g.next_iid = 50;
        // p0's Digimon: Rockmon over Tumblemon (Tumblemon at stack index 0).
        g.players[0].battle.push(inst(1, &["EX8-005", "T-ROCK"]));
        g.players[1].battle.push(inst(9, &["T-TRASH"]));
        let before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 9 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack().iter().any(|x| x == "EX8-005")),
            "Tumblemon was trashed from the digivolution cards"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "EX8-005"),
            "Tumblemon is in the trash"
        );
        assert_eq!(
            crate::memory_from(c, 0),
            before + 1,
            "the owner (p0) gained 1 memory from the effect-trash of Tumblemon"
        );
    }

    #[test]
    fn sourai_does_not_trigger_tumblemon_under_chuumon() {
        let reg = Registry::new(crate::cards::all_cards());
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.memory = -10;
        g.turn_count = 2;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["EX8-005", "BT3-061"]));
        g.players[1].battle.push(inst(9, &["ST2-02"]));
        g.players[1].hand = vec!["EX3-067".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::UseOption {
                player: 1,
                hand_idx: 0,
            },
            &[Answer::Iids(vec![1])],
        );
        let c = e.committed();
        assert!(c.players[0].trash.iter().any(|c| c == "EX8-005"));
        assert_eq!(
            c.memory, -6,
            "Sourai costs 4; a Beast host cannot grant Tumblemon's +1"
        );
    }
}
