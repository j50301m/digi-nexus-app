//! BT7-072 Eyesmon（アイズモン） — Purple Digimon, Lv.4, DP 5000, play cost 6, Champion, [Dark Dragon], Virus.
//! Digivolve: Purple Lv.3: Cost 2.
//! Effect: When you trash this card in your hand using one of your effects, if [Eyesmon: Scatter Mode]
//!         is in your trash, you may play this card without paying its memory cost.
//!         [Your Turn] For each [Eyesmon: Scatter Mode] in your trash, this Digimon gets +2000 DP.
//! Inherited: (none)
//! Security: (none)
//!
//! Q&A references: Q1633.

use crate::card_query::catalog::bt7_072 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt7_072::PLAY_GATE;

/// How many [Eyesmon: Scatter Mode] are in `player`'s trash (name-exact via `name_is`).
fn scatter_mode_in_trash<'g>(
    game: impl BoardRead<'g>,
    registry: impl RegistryRead<'g>,
    player: Pid,
) -> usize {
    let registry = registry.read_registry();

    game.trash(player)
        .iter()
        .filter(|c| {
            registry
                .get(c)
                .is_some_and(|d| query::NAME_EXACT_EYESMON_SCATTER_MODE.matches(&d))
        })
        .count()
}

/// A1: when one of the controller's effects trashes THIS card from the hand, the just-trashed copy
/// (the trash tail) may play itself free — if [Eyesmon: Scatter Mode] is already in the trash.
fn self_trashed_play_free(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    // Q1633: the Scatter-Mode check is AFTER the batch hand→trash, so trashing this card together
    // with Scatter Mode in one effect already counts it as present.
    if scatter_mode_in_trash(ctx.game, ctx.registry, p) == 0 {
        return Ok(Outcome::Nothing);
    }
    if !ctx.activation_gate(&PLAY_GATE)? {
        return Ok(Outcome::Nothing);
    }
    // Use the original source; another same-number copy cannot replace it.
    let Some(idx) = ctx.source_trash_index() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
        player: p,
        zone: Zone::Trash,
        index: idx,
        payment: Payment::WithoutPaying,
        trigger_on_play: true,
        then_grant: None,
        enters_suspended: false,
    }]))
}
pub static CARD: CardDef = CardDef {
    number: "BT7-072",
    name: "アイズモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(6),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(3),
        cost: 2,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::DARK_DRAGON],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-r0",
        registrations: &[0],
        section: EffectSection::Main,
        heading: None,
        text: PromptText::new(
            "When you trash this card in your hand using one of your effects, if [Eyesmon: Scatter Mode] is in your trash, you may play this card without paying its memory cost.",
            "自分の効果でこのカードが手札から破棄されたとき、自分のトラッシュに「アイズモン：スキャッターモード」があるなら、このカードをコストを支払わずに登場できる。",
            "因我方的效果而使這張卡片從手牌中被廢除時，若我方廢卡區有「複眼獸：分裂型態」，此卡片不需耗費消耗值即可登場。",
            "当此卡牌因我方的效果从手牌中被丢弃时，若我方的废弃区中有“多目兽：分散形态”，可以不支付费用登场此卡牌。",
        ),
    }],
    effects: &[Effect::hand(
        HandTiming::TrashedByEffect,
        EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| self_trashed_play_free(ctx),
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Counted {
            count: |pctx| {
                pctx.count_trash(pctx.controller, |d| {
                    query::NAME_EXACT_EYESMON_SCATTER_MODE.matches(&d)
                })
                .nonzero()
            },
            grants: &[CountedModifier::Dp(2000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SCATTER: CardDef = CardDef {
        number: "T-SCAT",
        name: "アイズモン：スキャッターモード",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // A [Main] Digimon whose effect trashes hand card index 0 — drives the A1 reactor via a real
    // action (the `Op::TrashFromHand` choke that fires `When::HandTrashedByEffect`).
    static TRASHER: CardDef = CardDef {
        number: "T-TRSH",
        name: "Trashmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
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
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::TrashFromHand {
                            player: ctx.controller,
                            indices: vec![0],
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    // A [Main] Digimon whose effect trashes hand indices 0 AND 1 in one op (batch trash).
    static BATCH_TRASHER: CardDef = CardDef {
        number: "T-BTCH",
        name: "Batchmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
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
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::TrashFromHand {
                            player: ctx.controller,
                            indices: vec![0, 1],
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    fn main_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 3;
        g.next_iid = 50;
        g
    }

    // A1: a friendly effect trashes Eyesmon from hand → with Scatter Mode already in the trash, its
    // self-in-trash reactor plays it from the trash for free.
    #[test]
    fn self_trash_plays_free_when_scatter_mode_in_trash() {
        let reg = Registry::new(vec![&CARD, &SCATTER, &TRASHER]);
        let mut g = main_game();
        g.players[0].battle.push(on_field(1, "T-TRSH")); // the [Main] trasher
        g.players[0].hand = vec!["BT7-072".into()]; // Eyesmon (the reactive card) in hand
        g.players[0].trash = vec!["T-SCAT".into()]; // Scatter Mode already in trash
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // opt into the free play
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
                .any(|i| i.stack_top() == Some(&"BT7-072".to_string())),
            "Eyesmon entered the battle area from the trash"
        );
        assert!(
            !c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"BT7-072".to_string()),
            "Eyesmon left the trash"
        );
    }

    // Q1633 + the batch-trash subtlety: an effect trashes BOTH Eyesmon AND Scatter Mode from hand in
    // ONE op (neither in the trash beforehand). The reactor must play the just-trashed EYESMON
    // (`rposition` on "BT7-072"), NOT whatever happens to be the trash tail. `Op::TrashFromHand`
    // removes high→low, so the LOWER-index card lands last (= the tail): with hand [Scatter(0),
    // Eyesmon(1)] the trash becomes [Eyesmon, Scatter] → the tail is SCATTER, not Eyesmon. Reverting
    // the fix to `trash.len()-1` would try to play Scatter Mode and this fails.
    #[test]
    fn self_trash_plays_eyesmon_when_batch_trashed_with_scatter() {
        let reg = Registry::new(vec![&CARD, &SCATTER, &BATCH_TRASHER]);
        let mut g = main_game();
        g.players[0].battle.push(on_field(1, "T-BTCH")); // trashes hand indices 0 AND 1
        // idx0 = Scatter Mode, idx1 = Eyesmon → after the high→low batch trash the tail is Scatter.
        g.players[0].hand = vec!["T-SCAT".into(), "BT7-072".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // opt into the free play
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
                .any(|i| i.stack_top() == Some(&"BT7-072".to_string())),
            "the just-trashed Eyesmon (not Scatter Mode) entered the battle area"
        );
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-SCAT".to_string()),
            "Scatter Mode stayed in the trash (it was NOT the card played)"
        );
        assert!(
            !c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"BT7-072".to_string()),
            "Eyesmon left the trash"
        );
    }

    // A1 boundary: NO Scatter Mode in trash → the just-trashed Eyesmon stays in the trash (no gate).
    #[test]
    fn self_trash_skips_without_scatter_mode() {
        let reg = Registry::new(vec![&CARD, &TRASHER]);
        let mut g = main_game();
        g.players[0].battle.push(on_field(1, "T-TRSH"));
        g.players[0].hand = vec!["BT7-072".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            e.committed().players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"BT7-072".to_string()),
            "no Scatter Mode → Eyesmon stays in the trash"
        );
    }

    // [Your Turn]: +2000 DP for each [Eyesmon: Scatter Mode] in the trash; off-turn it is gone.
    #[test]
    fn your_turn_dp_scales_with_scatter_mode_count() {
        let reg = Registry::new(vec![&CARD, &SCATTER]);
        let mut g = Game::new();
        g.turn = 0;
        g.players[0].battle.push(on_field(1, "BT7-072"));
        g.players[0].trash = vec!["T-SCAT".into(), "T-SCAT".into()]; // 2 copies
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            5000 + 4000,
            "5000 + 2×2000 on your turn"
        );
        // Opponent's turn: the [Your Turn] buff is inactive.
        g.turn = 1;
        assert_eq!(crate::effective_dp(&g, &reg, 1), 5000, "no buff off-turn");
    }
}
