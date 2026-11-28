//! BT7-080 Neemon（ネーモン） — White Digimon, Lv.3, DP 2000, play cost 3, Rookie, [Beast], Data.
//! Digivolve: (none)
//! Effect: [On Play] You may play 1 Tamer card with an inherited effect from your hand without paying
//!         its memory cost.
//!         [All Turns][Once Per Turn] When one of your Digimon with a Tamer card in its digivolution
//!         cards is deleted, you may play 1 Tamer card from your trash without paying its memory cost.
//! Inherited: (none)
//! Security: (none)
//!
//! - effect[0] `[On Play]`: a single optional "you may play 1 Tamer WITH an inherited effect from
//!   hand free" — labeled gate then pick (`play_one_card_from_zones_gated`, hand only). "with an
//!   inherited effect" = the Tamer's def carries an `ActiveAt::Inherited` effect or persistent (the
//!   whole-card-ownership way an inherited box is authored; engine-core has no text parser).
//! - effect[1] `[All Turns][Once Per Turn]` (`When::OnAnyDeletion`): a surviving-instance reactor
//!   to ANOTHER Digimon's deletion. Scope: the deleted Digimon was the CONTROLLER's own
//!   (`Event::Deleted.owner == controller`) AND it had a TAMER among its digivolution cards — read
//!   from the deletion event's pre-trash `digivolution_cards` list (M8; the deleted instance
//!   is gone). Q1644: a Tamer that was a digivolution card is now in the trash and is a valid play
//!   target. Then a single optional "you may play 1 Tamer from trash free". `[Once Per Turn]` via
//!   `once_per_turn: true`; `[All Turns]` = no turn gate.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt7_080::ON_DEL_GATE;
use crate::decision::prompt::catalog::bt7_080::ON_PLAY_GATE;

/// "a Tamer card with an inherited effect" — a Tamer whose def carries an `ActiveAt::Inherited`
/// effect or persistent (how an inherited box is authored per whole-card ownership).
fn tamer_with_inherited_effect(d: LiveCard<'_>) -> bool {
    d.is_tamer_card() && d.has_inherited_box()
}

/// Any Tamer card (the [All Turns] trash-play target — unrestricted "1 Tamer card").
fn any_tamer(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Tamer
}

fn on_play(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(
        ctx,
        &[Zone::Hand],
        tamer_with_inherited_effect,
        &ON_PLAY_GATE,
    )
}

fn on_any_deletion(ctx: &ActivationCtx) -> RunResult {
    if !ctx.event.deletions().iter().any(|m| {
        m.owner == ctx.controller
            && m.facts.as_ref().is_some_and(|f| f.is_digimon)
            && m.digivolution_cards.iter().any(|c| {
                ctx.registry
                    .get(c)
                    .is_some_and(|d| d.printed_card_type() == CardType::Tamer)
            })
    }) {
        return Ok(Outcome::Nothing);
    }
    play_one_card_from_zones_gated(ctx, &[Zone::Trash], any_tamer, &ON_DEL_GATE)
}

pub static CARD: CardDef = CardDef {
    number: "BT7-080",
    name: "ネーモン",
    card_type: CardType::Digimon,
    colors: &[Color::White],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    traits: &[crate::TypeTrait::BEAST],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] You may play 1 Tamer card with an inherited effect from your hand without paying its memory cost.",
                "【登場時】自分の手札から、進化元効果を持つテイマーカード1枚をコストを支払わずに登場できる。",
                "【登場時】從我方手牌中，1張持有進化元效果的馴獸師卡不需耗費消耗值即可登場。",
                "【登场时】可以从我方的手牌中，不支付费用登场1张拥有进化源效果的驯兽师卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns][Once Per Turn]",
                "【お互いのターン】［ターンに1回］",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns][Once Per Turn] When one of your Digimon with a Tamer card in its digivolution cards is deleted, you may play 1 Tamer card from your trash without paying its memory cost.",
                "【お互いのターン】［ターンに1回］進化元にテイマーカードを持つ自分のデジモンが消滅したとき、自分のトラッシュから、テイマーカード1枚をコストを支払わずに登場できる。",
                "【雙方回合】［每回合1次］進化元中持有馴獸師卡的我方數碼寶貝消滅時，從我方廢卡區中，1張馴獸師卡不需耗費消耗值即可登場。",
                "【双方的回合】[每回合1次]当我方进化源中持有驯兽师卡牌的数码宝贝被消灭时，可以从我方的废弃区中，不支付费用登场1张驯兽师卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play(ctx),
            },
        ),
        Effect::new(
            When::OnAnyDeletion,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1, // [Once Per Turn]
                condition: None,
                run: |ctx| on_any_deletion(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Tamer WITH an inherited effect (an `ActiveAt::Inherited` persistent keyword grant).
    static INH_TAMER: CardDef = CardDef {
        number: "T-ITMR",
        name: "Inhtamer",
        card_type: CardType::Tamer,
        colors: &[Color::White],
        play_cost: CardNumber::new(2),
        persistent: &[Persistent {
            active_at: ActiveAt::Inherited,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::DpAndKeyword(|_| vec![Modifier::Dp(1000)]),
        }],
        ..CardDef::EMPTY
    };
    // A Tamer with NO inherited effect (only an [On Play] top effect) — not an [On Play]-half target.
    static PLAIN_TAMER: CardDef = CardDef {
        number: "T-PTMR",
        name: "Plaintamer",
        card_type: CardType::Tamer,
        colors: &[Color::White],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // A purple Lv.4 Digimon with a Tamer digivolution card — when deleted, fires the [All Turns] half.
    static CARRIER: CardDef = CardDef {
        number: "T-CARR",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn main_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 50;
        g
    }

    // [On Play]: play a Tamer WITH an inherited effect from hand free; a plain Tamer is not eligible.
    #[test]
    fn on_play_plays_tamer_with_inherited_effect() {
        let reg = Registry::new(vec![&CARD, &INH_TAMER, &PLAIN_TAMER]);
        let mut g = main_game();
        g.players[0].hand = vec!["BT7-080".into(), "T-ITMR".into(), "T-PTMR".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // opt into the play
                DecisionKind::ChooseCards { options, .. } => {
                    // ONLY the inherited-effect Tamer should be offered.
                    assert_eq!(
                        options,
                        vec!["T-ITMR".to_string()],
                        "only the inherited-effect Tamer"
                    );
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top() == Some(&"T-ITMR".to_string())),
            "the inherited-effect Tamer entered the field for free"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-PTMR".to_string()),
            "the plain Tamer stayed in hand"
        );
    }

    // [All Turns]: a friendly Digimon WITH a Tamer in its digivolution cards is deleted → play a
    // Tamer from the trash for free (Q1644).
    #[test]
    fn on_deletion_plays_tamer_from_trash() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &INH_TAMER, &PLAIN_TAMER, &SELFDEL]);
        let mut g = main_game();
        g.players[0].battle.push(on_field(1, &["BT7-080"])); // the surviving Neemon (listener)
        g.players[0].battle.push(on_field(2, &["T-ITMR", "T-CARR"])); // carrier OVER a Tamer card
        g.players[0].battle.push(on_field(3, &["T-SDEL"])); // the [Main] that deletes the carrier
        g.players[0].trash = vec!["T-PTMR".into()]; // a Tamer to play from the trash
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        let mut gate_done = false;
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            if crate::card_test_choices::has_offered_selection(&e) && (!gate_done) {
                gate_done = true;
            }
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&2) => {
                    e.answer_choice(Answer::Iids(vec![2])) // delete the carrier (with the Tamer under-card)
                }
                DecisionKind::YesNo if !gate_done => {
                    gate_done = true;
                    e.answer_choice(Answer::Bool(true)) // opt into the trash play
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top() == Some(&"T-PTMR".to_string())),
            "a Tamer was played from the trash for free"
        );
    }

    // [All Turns] boundary: a friendly Digimon with NO Tamer in its digivolution cards is deleted →
    // the reactor does nothing (no gate).
    #[test]
    fn on_deletion_skips_without_tamer_under() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &PLAIN_TAMER, &SELFDEL]);
        let mut g = main_game();
        g.players[0].battle.push(on_field(1, &["BT7-080"]));
        g.players[0].battle.push(on_field(2, &["T-CARR"])); // carrier with NO digivolution cards
        g.players[0].battle.push(on_field(3, &["T-SDEL"]));
        g.players[0].trash = vec!["T-PTMR".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&2) => {
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            e.committed().players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-PTMR".to_string()),
            "no Tamer under-card → the Tamer stays in the trash"
        );
    }

    // A [Main] Digimon whose effect deletes the controller's carrier (iid 2) — fires the reactor.
    static SELFDEL: CardDef = CardDef {
        number: "T-SDEL",
        name: "Selfdelmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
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
                run: |ctx| {
                    let cands = ctx.all_digimons(
                        crate::FilterData::your_digimon()
                            .matches_name(const { &crate::NameRef::test_contains("Carriermon") }),
                    );
                    match cands.first() {
                        Some(iid) => {
                            Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                                iid: iid.clone(),
                            }]))
                        }
                        None => Ok(crate::OutcomeData::Nothing),
                    }
                },
            },
        )],
        ..CardDef::EMPTY
    };
}
