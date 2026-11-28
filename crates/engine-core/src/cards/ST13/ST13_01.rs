//! ST13-01 Sakuttomon（サクットモン） — Black Digi-Egg, Lv.2, In-Training, [Weapon].
//! Effect: (none)
//! Inherited: [Your Turn][Once Per Turn] When you play another Digimon with [Legend-Arms] in its
//!            traits by an effect, gain 1 memory.
//! Security: (none)

use crate::cards::prelude::*;

fn on_legend_arms_played_by_effect_trigger(ctx: &Ctx) -> bool {
    ctx.event.effect_plays().any(|play| {
        if ctx.game.turn() != ctx.controller {
            return false; // [Your Turn]
        }
        let Some(self_iid) = ctx.self_iid.clone() else {
            return false;
        };
        let &CardPlayFacts {
            ref iid, player, ..
        } = play.receipt();
        // "When you play ANOTHER Digimon …": your play, and not the carrier itself.
        if player != ctx.controller || *iid == self_iid {
            return false;
        }
        // … "with [Legend-Arms] in its traits": read the just-played instance's top card.
        let is_legend_arms = crate::find_instance(ctx.game, iid)
            .and_then(|(p, ix)| ctx.game.battle(p).nth(ix))
            .and_then(|inst| top_card_def(ctx.game, ctx.registry, inst.iid()))
            .is_some_and(|d| legend_arms(&d, &crate::card_query::catalog::st13_01::TRAIT_EXACT_1));
        if !is_legend_arms {
            return false;
        }
        true
    })
}

fn on_legend_arms_played_by_effect(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "ST13-01",
    name: "サクットモン",
    card_type: CardType::DigiEgg,
    form: Form::InTraining,
    colors: &[Color::Black],
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::WEAPON],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[Your Turn][Once Per Turn]",
            "【自分のターン】[ターンに1回]",
            "【我方回合】［每回合1次］",
            "【我方的回合】[每回合1次]",
        )),
        text: PromptText::new(
            "[Your Turn][Once Per Turn] When you play another Digimon with [Legend-Arms] in its traits by an effect, gain 1 memory.",
            "【自分のターン】[ターンに1回]効果で特徴に「Legend-Arms」を持つ他の自分のデジモンが登場したとき、メモリー+1。",
            "【我方回合】［每回合1次］我方其他擁有「Legend-Arms」特徵的數碼寶貝因效果而登場時，記憶體+1。",
            "【我方的回合】[每回合1次]当我方其他拥有“Legend-Arms”特征的数码宝贝通过效果登场时，内存值+1。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenPlayedByEffect,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: Some(EffectCondition::AtTrigger(
                on_legend_arms_played_by_effect_trigger,
            )),
            run: |ctx| on_legend_arms_played_by_effect(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A carrier Digimon (the egg sits under it as the bottom digivolution card).
    static CARRIER: CardDef = CardDef {
        number: "T-CARRIER",
        name: "Carrier",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A Legend-Arms Digimon to be played by an effect (hand[0], free).
    static LA: CardDef = CardDef {
        number: "T-LA",
        name: "LegendArmsmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::LEGEND_ARMS],
        ..CardDef::EMPTY
    };
    // A non-Legend-Arms Digimon (control: no memory gain).
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // An actor whose [Main] plays hand[0] by effect (free) — drives `WhenPlayedByEffect`.
    static PLAYER: CardDef = CardDef {
        number: "T-PLAYER",
        name: "Playermon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |_ctx| {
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

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn gain_after_playing(hand_card: &str) -> i32 {
        let reg = Registry::new(vec![&CARD, &CARRIER, &LA, &PLAIN, &PLAYER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        // The egg is the bottom digivolution card under the carrier (inherited box active).
        g.players[0]
            .battle
            .push(stack_of(10, &["ST13-01", "T-CARRIER"]));
        g.players[0].battle.push(stack_of(20, &["T-PLAYER"]));
        g.players[0].hand = vec![hand_card.into()];
        g.next_iid = 100;
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 20 }), StepResult::Idle);
        e.committed().memory - 5
    }

    #[test]
    fn gains_memory_when_a_legend_arms_is_played_by_effect() {
        assert_eq!(gain_after_playing("T-LA"), 1);
    }

    #[test]
    fn no_gain_for_a_non_legend_arms_play() {
        assert_eq!(gain_after_playing("T-PLAIN"), 0);
    }
}
