//! BT4-052 Lalamon（ララモン） — Green Digimon, Lv.3, DP 2000, play cost 3, Rookie, [Vegetation], Data.
//! Digivolve: cost 0 from a Lv.2 Green.
//! Effect: (none)
//! Inherited: [Your Turn] When this card is trashed due to activating this Digimon's
//!            ＜Digi-Burst＞, return this card to its owner's hand.
//! Security: (none)
//!
//! M4: the inherited ＜Digi-Burst＞-cost self-return reactor. Registered as a
//! `When::TrashedAsDigiBurstCost` effect at `ActiveAt::Inherited` (it lives as a digivolution card
//! UNDER another Digimon), bodied by the shared `common::digiburst_return_self_to_hand`. Q1212:
//! the return happens AFTER the ＜Digi-Burst＞ effect resolves — the engine enqueues this as PENDING
//! (`Op::TrashChosenDigivolution { digiburst: true }` dispatches it), so the burst effect goes
//! first and only then Lalamon comes back to the hand from the trash. The `[Your Turn]` wording is
//! implicit: ＜Digi-Burst＞ is a `[Main]` activation, so the trash only ever happens on your turn.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT4-052",
    name: "ララモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(2),
        cost: 0,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::VEGETATION],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[Your Turn]",
            "【自分のターン】",
            "【我方回合】",
            "【我方的回合】",
        )),
        text: PromptText::new(
            "[Your Turn] When this card is trashed due to activating this Digimon's ＜Digi-Burst＞, return this card to its owner's hand.",
            "【自分のターン】このデジモンが発揮した≪デジバースト≫でこのカードが破棄されたとき、このカードを手札に戻す。",
            "【我方回合】此數碼寶貝因發揮《數碼爆裂》效果而被廢除時，將此卡片放回手牌。",
            "【我方的回合】当此卡牌因此数码宝贝发动的《数码爆裂》效果而被丢弃时，将此卡牌放回到手牌中。",
        ),
    }],
    effects: &[Effect::new(
        When::TrashedAsDigiBurstCost,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| digiburst_return_self_to_hand(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A ＜Digi-Burst 1＞ Digimon whose [Main] body gains 1 memory after paying the burst cost.
    static BURST: CardDef = CardDef {
        number: "T-BURST",
        name: "Burstmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        properties: &[Property::DigiBurst(1)],
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtActivation(|ctx| {
                    ctx.self_iid
                        .clone()
                        .clone()
                        .is_some_and(|me| digivolution_card_count(ctx.game, me) >= 1)
                })),
                run: |ctx| {
                    let Some(me) = ctx.self_iid.clone() else {
                        return Ok(crate::OutcomeData::Nothing);
                    };
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::TrashChosenDigivolution {
                            iid: me,
                            count: Declared::Fixed(1),
                            digiburst: true,
                            selected: None,
                        },
                        crate::OpData::GainMemory {
                            player: ctx.controller,
                            delta: 1,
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

    #[test]
    fn lalamon_returns_to_hand_after_burst() {
        let reg = Registry::new(vec![&CARD, &BURST]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 3;
        // Burstmon over Lalamon (1 digivolution card) ⇒ ＜Digi-Burst 1＞ payable.
        g.players[0]
            .battle
            .push(stack_of(1, &["BT4-052", "T-BURST"]));
        let mem_before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
        let c = e.committed();
        // The burst trashed Lalamon, the effect gained memory, then Lalamon returned to the hand.
        assert_eq!(c.players[0].battle[0].stack(), vec!["T-BURST".to_string()]);
        assert!(c.players[0].hand.iter().any(|x| x == "BT4-052"));
        assert!(!c.players[0].trash.iter().any(|x| x == "BT4-052"));
        assert_eq!(crate::memory_from(c, 0) - mem_before, 1);
    }

    #[test]
    fn plain_trash_does_not_return() {
        // A non-＜Digi-Burst＞ digivolution trash leaves Lalamon in the trash.
        static PLAIN: CardDef = CardDef {
            number: "T-PLAIN",
            name: "Plainmon",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        let me = ctx.self_iid.clone().unwrap_or(ctx.game.test_reference(0));
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::TrashBottomDigivolution {
                                iid: me,
                                count: Declared::Fixed(1),
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0]
            .battle
            .push(stack_of(1, &["BT4-052", "T-PLAIN"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
        let c = e.committed();
        assert!(c.players[0].trash.iter().any(|x| x == "BT4-052"));
        assert!(!c.players[0].hand.iter().any(|x| x == "BT4-052"));
    }
}
