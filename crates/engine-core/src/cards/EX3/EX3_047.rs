//! EX3-047 Jazamon（ジャザモン） — Digimon / Black / Lv.3 / DP 1000 / play 3 / Rookie / Data / [Bird Dragon].
//! Digivolve: Black/Red Lv.2: Cost 0 (§4-24 two single-colour OR lines).
//! [Effect]
//!   [Your Turn][Once Per Turn] When you play [Hina Kurihara], gain 1 memory.
//! [Inherited]
//!   [All Turns] While this Digimon has an [On Play] effect, it gets +1000 DP.
//! [Security] (none)

use crate::card_query::catalog::ex3_047 as query;
use crate::cards::prelude::*;

/// Printed `[Your Turn][Once Per Turn]`: when you play [Hina Kurihara], gain 1 memory.
fn when_hina_played_trigger(ctx: &Ctx) -> bool {
    ctx.event.tamer_plays().any(|play| {
        let &CardPlayFacts {
            ref iid, player, ..
        } = play.receipt();
        if player != ctx.controller || ctx.game.turn() != ctx.controller {
            return false; // "When YOU play …" + [Your Turn]
        }
        if !top_card_def(ctx.game, ctx.registry, iid)
            .is_some_and(|d| d.matches_name(&query::NAME_EXACT_1))
        {
            return false;
        }
        true
    })
}

fn when_hina_played(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

/// Inherited `[All Turns]` +1000 DP while the carrier holds an `[On Play]` effect.
fn inherited_on_play_dp_condition(pctx: &PersistentCtx) -> bool {
    pctx.self_iid.as_ref().is_some_and(|iid| {
        pctx.game
            .has_effect_timing(pctx.registry, iid, When::OnPlay)
    })
}

pub static CARD: CardDef = CardDef {
    number: "EX3-047",
    name: "ジャザモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::BIRD_DRAGON],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[Your Turn][Once Per Turn]",
            "【自分のターン】［ターンに1回］",
            "【我方回合】［每回合1次］",
            "【我方的回合】[每回合1次]",
        )),
        text: PromptText::new(
            "[Your Turn][Once Per Turn] When you play [Hina Kurihara], gain 1 memory.",
            "【自分のターン】［ターンに1回］自分の「栗原ヒナ」が登場したとき、メモリー+1。",
            "【我方回合】［每回合1次］我方「栗原陽菜」登場時，記憶體+1。",
            "【我方的回合】[每回合1次]当我方的“栗原阳菜”登场时，内存值+1。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenTamerPlayed,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: Some(EffectCondition::AtTrigger(when_hina_played_trigger)),
            run: |ctx| when_hina_played(ctx),
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: inherited_on_play_dp_condition,
            grants: &[Modifier::Dp(1000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static HINA: CardDef = CardDef {
        number: "T-HINA",
        name: "栗原ヒナ",
        card_type: CardType::Tamer,
        colors: &[Color::White],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OTHER_TAMER: CardDef = CardDef {
        number: "T-OT",
        name: "Other Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::White],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A host WITH an [On Play] effect (so the inherited grant is live).
    static ONPLAY_HOST: CardDef = CardDef {
        number: "T-OPH",
        name: "OnPlayHost",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        effects: &[Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(crate::OutcomeData::Nothing),
            },
        )],
        ..CardDef::EMPTY
    };
    // A host WITHOUT an [On Play] effect.
    static PLAIN_HOST: CardDef = CardDef {
        number: "T-PLH",
        name: "PlainHost",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Your Turn][OPT]: playing [Hina Kurihara] gains 1 memory (cost 3 → net −2).
    #[test]
    fn playing_hina_gains_memory() {
        let reg = Registry::new(vec![&CARD, &HINA]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX3-047"]));
        g.players[0].hand = vec!["T-HINA".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(true));
        }
        // memory 5 − 3 (Hina play cost) + 1 (effect) = 3.
        assert_eq!(
            crate::memory_from(e.committed(), 0),
            3,
            "playing Hina gained 1 memory"
        );
    }

    // Playing a DIFFERENT Tamer does not trigger.
    #[test]
    fn playing_other_tamer_no_memory() {
        let reg = Registry::new(vec![&CARD, &OTHER_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX3-047"]));
        g.players[0].hand = vec!["T-OT".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(true));
        }
        // memory 5 − 3 = 2 (no +1).
        assert_eq!(
            crate::memory_from(e.committed(), 0),
            2,
            "a non-Hina Tamer gives no memory"
        );
    }

    // Inherited +1000 DP only while the carrier's top has an [On Play] effect.
    #[test]
    fn inherited_dp_gated_on_on_play() {
        let reg = Registry::new(vec![&CARD, &ONPLAY_HOST, &PLAIN_HOST]);
        let mut g = Game::new();
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX3-047", "T-OPH"])); // host HAS [On Play]
        g.players[0].battle.push(inst(2, &["EX3-047", "T-PLH"])); // host lacks [On Play]
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 6000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            6000,
            "5000 + 1000 (host has an [On Play] effect)"
        );
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 2, 5000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 2),
            5000,
            "no [On Play] effect → no bonus"
        );
    }
}
