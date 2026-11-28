//! BT7-002 Bukamon（プカモン） — Blue Digi-Egg, Lv.2, In-Training, [Lesser].
//! Effect: (none)
//! Inherited: [Your Turn][Once Per Turn] When you play a Digimon from one of your Digimon's
//!            digivolution cards, gain 1 memory.
//! Security: (none)
//!
//! Inherited `[Your Turn][Once Per Turn]` (`When::WhenPlayedByEffect`): when THIS controller plays
//! a Digimon FROM ONE OF THEIR DIGIMON'S DIGIVOLUTION CARDS on their turn (`from_zone ==
//! Some(PlayedFrom::DigivolutionCards)`, — set only at the §8-1-2-7
//! `play_under_card_as_digimon` choke, whose played card always belongs to the host's owner, so
//! `player == controller` covers "one of YOUR Digimon's"), gain 1 memory. An effect play from any
//! other source (trash / hand / security / deck / a Tamer's stored stack) does not pay.

use crate::cards::prelude::*;

fn on_play_by_effect(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    if !ctx.event.effect_plays().any(|play| {
        let &CardPlayFacts {
            player, from_zone, ..
        } = play.receipt();
        // "When YOU play a Digimon": own side. (`PlayedByEffect` is already Digimon-scoped.)
        if player != ctx.controller {
            return false;
        }
        // "from one of your Digimon's digivolution cards": only a from-under play qualifies.
        if from_zone != Some(PlayedFrom::DigivolutionCards) {
            return false;
        }
        true
    }) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT7-002",
    name: "プカモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Blue],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::LESSER],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-r0",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[Your Turn][Once Per Turn]",
            "【自分のターン】［ターンに1回］",
            "【我方回合】［每回合1次］",
            "【我方的回合】[每回合1次]",
        )),
        text: PromptText::new(
            "[Your Turn][Once Per Turn] When you play a Digimon from one of your Digimon's digivolution cards, gain 1 memory.",
            "【自分のターン】［ターンに1回］自分のデジモンの進化元からデジモンが登場したとき、メモリーを+1する。",
            "【我方回合】［每回合1次］數碼寶貝從我方數碼寶貝的進化元登場時，記憶體+1。",
            "【我方的回合】[每回合1次]当数码宝贝从我方数码宝贝的进化源中登场时，内存值+1。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenPlayedByEffect,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| on_play_by_effect(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // The carrier: a host with Bukamon as a digivolution card, plus a from-under player. The host's
    // [Main] plays the Lv.3 Digimon UNDER it as a fresh Digimon via an effect → Bukamon's inherited
    // box (live as a digivolution card on the SAME instance) reacts and gains 1 memory.
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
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
                // Play the card at stack_index 0 (Bukamon's neighbour under the top) as a Digimon, free.
                run: |_ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::PlayUnderCardAsDigimon {
                            card: crate::SelectedUnderCardData::test_selected(
                                _ctx.game.test_reference(1),
                                1,
                            ),
                            payment: Payment::WithoutPaying,
                            trigger_on_play: true,
                            then_grant: None,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static UNDER: CardDef = CardDef {
        number: "T-UNDER",
        name: "Undermon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn gains_memory_on_play_from_under() {
        let reg = Registry::new(vec![&CARD, &HOST, &UNDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 0;
        g.next_iid = 50;
        // iid 1: top HOST, then UNDER (stack_index 1), then Bukamon at the bottom (stack_index 0).
        // The from-under player takes stack_index 1 (UNDER) and plays it; Bukamon (still under) reacts.
        g.players[0]
            .battle
            .push(stack_of(1, &["BT7-002", "T-UNDER", "T-HOST"]));
        let mem_before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-UNDER")),
            "the under-card was played as a fresh Digimon"
        );
        assert_eq!(
            crate::memory_from(c, 0) - mem_before,
            1,
            "Bukamon's inherited box gained 1 memory"
        );
    }

    // (the fix itself): an effect play from the TRASH is not "from one of your Digimon's
    // digivolution cards" — the inherited box must NOT pay.
    #[test]
    fn no_memory_on_effect_play_from_trash() {
        // A driver whose [Main] effect-plays the first TRASH card for free.
        static TRASH_PLAYER: CardDef = CardDef {
            number: "T-TPLAYER",
            name: "Trashplayermon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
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
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::PlayCardFromZone {
                                player: ctx.controller,
                                zone: Zone::Trash,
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
        let reg = Registry::new(vec![&CARD, &TRASH_PLAYER, &UNDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 0;
        g.next_iid = 50;
        // Bukamon buried under the driver → its inherited box is live when the driver plays
        // a Digimon from the TRASH (not from digivolution cards).
        g.players[0]
            .battle
            .push(stack_of(1, &["BT7-002", "T-TPLAYER"]));
        g.players[0].trash = vec!["T-UNDER".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-UNDER".to_string()]),
            "the trash card was effect-played"
        );
        assert_eq!(
            crate::memory_from(c, 0),
            0,
            "a trash-sourced effect play is not 'from digivolution cards' — no memory"
        );
    }

    // [Your Turn]: nothing on the opponent's turn.
    #[test]
    fn no_memory_on_opponent_turn() {
        let reg = Registry::new(vec![&CARD, &HOST, &UNDER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(stack_of(1, &["BT7-002", "T-UNDER", "T-HOST"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
        // memory unchanged on the controller's side (the play happened but the [Your Turn] gate held).
        assert_eq!(
            crate::memory_from(e.committed(), 0),
            0,
            "[Your Turn] gate: no memory"
        );
    }
}
