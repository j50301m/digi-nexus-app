//! EX1-060 LadyDevimon（レディーデビモン） — Digimon / Purple / Lv.5 / DP 7000 / play cost 7 / Ultimate / Virus /
//!   [Fallen Angel].
//! Digivolve: Purple Lv.4: Cost 3.
//! Effect: [When Digivolving] You may trash the top 3 cards of your deck.
//! Inherited: [Your Turn][Once Per Turn] When you play a Digimon from your trash, gain 1 memory.
//! Security: (none)
//! Q&A:
//!   Q3245: the `[When Digivolving]` effect is optional ("You may") — you can choose NOT to trash.
//!
//! - printed `[When Digivolving]` (`ActiveAt::Top`): a single optional "trash the top 3 cards of
//!   your deck" — a labeled yes/no gate (Q3245), then `Op::TrashTopDeck { n: 3 }` (the op trims to
//!   however many cards remain). No card pick (it's the TOP 3, not a choice).
//! - inherited `[Your Turn][Once Per Turn]` (`ActiveAt::Inherited`, `When::WhenPlayedByEffect`,
//!   `once_per_turn: true`): when THIS controller plays a Digimon FROM THE TRASH via an effect
//!   (`from_zone == Some(PlayedFrom::Trash)`,), gain 1 memory. Gates `[Your Turn]` + own
//!   side. A play from the trash is always effect-driven (you can't hard-play from the trash), so
//!   the `WhenPlayedByEffect` event + the trash source filter is exactly the printed condition; an
//!   effect play from any other source (hand / deck / security / under a stack) does not pay.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex1_060::TRASH_GATE;

/// Printed `[When Digivolving]`: optional "trash the top 3 cards of your deck".
fn when_digivolving_trash_top3(ctx: &ActivationCtx) -> RunResult {
    if !ctx.activation_gate(&TRASH_GATE)? {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::TrashTopDeck {
        player: ctx.controller,
        n: 3,
    }]))
}

/// Inherited `[Your Turn][Once Per Turn]`: when you play a Digimon from your trash via an effect,
/// gain 1 memory.
fn on_play_from_trash_gain_memory(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    if !ctx.event.effect_plays().any(|play| {
        let &CardPlayFacts {
            player, from_zone, ..
        } = play.receipt();
        if player != ctx.controller {
            return false; // "when YOU play" — own side (already Digimon-scoped)
        }
        // "from your trash": only a trash-sourced effect play qualifies.
        if from_zone != Some(PlayedFrom::Trash) {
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
    number: "EX1-060",
    name: "レディーデビモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::FALLEN_ANGEL],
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
                "[When Digivolving] You may trash the top 3 cards of your deck.",
                "【進化時】自分のデッキの上から3枚破棄できる。",
                "【進化時】可以從我方卡組最上面廢除3張卡片。",
                "【进化时】可以丢弃我方卡组最上方的3张卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Your Turn][Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn][Once Per Turn] When you play a Digimon from your trash, gain 1 memory.",
                "【自分のターン】[ターンに1回]自分のトラッシュからデジモンが登場したとき、メモリーを+1する。",
                "【我方回合】［每回合1次］數碼寶貝從我方廢卡區登場時，記憶體+1。",
                "【我方的回合】[每回合1次]当从我方的废弃区中登场数码宝贝时，内存值+1。",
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
                run: |ctx| when_digivolving_trash_top3(ctx),
            },
        ),
        Effect::new(
            When::WhenPlayedByEffect,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_play_from_trash_gain_memory(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static PURPLE_LV4: CardDef = CardDef {
        number: "T-P4",
        name: "Purple4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A helper whose [On Play] plays 1 Digimon from the controller's trash by EFFECT (→ fires
    // `Event::PlayedByEffect`, which LadyDevimon's inherited box reacts to).
    static PLAYER_CARD: CardDef = CardDef {
        number: "T-PLAYER",
        name: "Playermon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(0),
        effects: &[Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    let p = ctx.controller;
                    let Some(index) = ctx.game.trash(p).iter().position(|c| {
                        ctx.registry
                            .get(c)
                            .is_some_and(|d| d.printed_card_type() == CardType::Digimon)
                    }) else {
                        return Ok(crate::OutcomeData::Nothing);
                    };
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::PlayCardFromZone {
                            payment: Payment::WithoutPaying,
                            player: p,
                            zone: Zone::Trash,
                            index,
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

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving]: opt in → the top 3 cards of the deck are trashed.
    #[test]
    fn digivolving_trashes_top_3() {
        let reg = Registry::new(vec![&CARD, &PURPLE_LV4, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-P4"])); // the Lv.4 Purple digivolve source
        g.players[0].hand = vec!["EX1-060".into()];
        // 5-card deck: §8-1-3 digivolve draw removes 1 (→4), then the [When Digivolving] trash removes
        // the top 3 (→1).
        g.players[0].deck = vec!["T-FILL".into(); 5];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[0].deck.len(),
            1,
            "5 − 1 (digivolve draw) − 3 (trashed) = 1 left"
        );
        assert_eq!(
            c.players[0].trash.iter().filter(|x| *x == "T-FILL").count(),
            3,
            "the 3 trashed cards are in the trash"
        );
    }

    // [When Digivolving] declined (Q3245): deck untouched.
    #[test]
    fn digivolving_decline_keeps_deck() {
        let reg = Registry::new(vec![&CARD, &PURPLE_LV4, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-P4"]));
        g.players[0].hand = vec!["EX1-060".into()];
        // 4-card deck: only the §8-1-3 digivolve draw removes 1 (→3); the declined trash removes none.
        g.players[0].deck = vec!["T-FILL".into(); 4];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)),
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[0].deck.len(),
            3,
            "declined: no trash, only the digivolve draw (4 → 3)"
        );
        assert!(
            c.players[0].trash.is_empty(),
            "nothing trashed when the [When Digivolving] is declined"
        );
    }

    // Inherited [Your Turn][OPT]: with LadyDevimon buried under a host, when the controller plays a
    // Digimon from their trash via an effect, gain 1 memory (approximated via `WhenPlayedByEffect`).
    #[test]
    fn inherited_gains_memory_on_effect_play_from_trash() {
        let reg = Registry::new(vec![&CARD, &FILL, &PLAYER_CARD]);
        let mut g = Game::new();
        g.turn = 0; // [Your Turn]
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        // Host (a Purple Digimon top) with LadyDevimon buried → its inherited box is live.
        g.players[0].battle.push(inst(1, &["EX1-060", "T-FILL"]));
        g.players[0].hand = vec!["T-PLAYER".into()];
        g.players[0].trash = vec!["T-FILL".into()]; // a Digimon to be effect-played from trash
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        assert_eq!(
            c.memory, 6,
            "gained 1 memory from the inherited box (5 → 6, p0-signed)"
        );
    }

    // (the fix itself): an effect play from the HAND is not "from your trash" —
    // the inherited box must NOT pay.
    #[test]
    fn inherited_no_memory_on_effect_play_from_hand() {
        // A driver whose [On Play] effect-plays the first remaining HAND card for free.
        static HAND_PLAYER: CardDef = CardDef {
            number: "T-HPLAYER",
            name: "Handplayermon",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(0),
            effects: &[Effect::new(
                When::OnPlay,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::PlayCardFromZone {
                                player: ctx.controller,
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
        let reg = Registry::new(vec![&CARD, &FILL, &HAND_PLAYER]);
        let mut g = Game::new();
        g.turn = 0; // [Your Turn]
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["EX1-060", "T-FILL"]));
        // Hand: the driver at idx 0 is hard-played; T-FILL (shifting to idx 0) is then
        // effect-played FROM THE HAND. The trash also holds a Digimon that stays put.
        g.players[0].hand = vec!["T-HPLAYER".into(), "T-FILL".into()];
        g.players[0].trash = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-FILL".to_string()]),
            "the hand card was effect-played"
        );
        assert_eq!(
            c.memory, 5,
            "a hand-sourced effect play is not 'from your trash' — no memory"
        );
    }
}
