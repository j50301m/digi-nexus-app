//! BT15-068 Gizamon（ギザモン） — Digimon / Purple / Lv.3 / DP 1000 / play 3 / digivolve Purple 0 from Lv.2
//!   / Rookie / Virus / [Sea Animal].
//! Effect: [On Play] Until the end of your opponent's turn, 1 of their Digimon gains "[On Deletion]
//!           Lose 1 memory."
//! Inherited: [All Turns] [Once Per Turn] When an effect plays an opponent's Digimon, gain 1 memory.
//! Security: (none)
//! Q&A: Q2554 — the inherited effect does NOT activate when an effect plays an opponent's Digimon into
//!   the breeding area. Q2555 — it DOES activate when one of YOUR OWN effects plays an opponent's
//!   Digimon (the trigger is "an effect plays an opponent's Digimon", not "your opponent's effect").
//!
//! - effect[0] `[On Play]`: grant 1 chosen opponent Digimon the granted timed `[On Deletion] Lose 1
//!   memory` body (effect[2], `ActiveAt::Granted`) until the end of the opponent's turn
//!   (`Op::GrantEffect{ effect_idx: 2, expires: until_their_turn_end }`). BT14-044 grant idiom.
//! - effect[1] inherited `[All Turns][OPT]` `When::WhenPlayedByEffect`: when an effect plays an
//!   OPPONENT's Digimon, gain 1 memory. The carrier scopes "opponent's" via the event `player`
//!   (`!= controller`, Q2555 fires for your OWN effects too); Q2554's no-breeding rule is upheld by the
//!   emit site (`Event::PlayedByEffect` is fired only for battle-area effect plays, never breeding).
//! - effect[2] `ActiveAt::Granted` `When::OnDeletion`: lose 1 memory — the grant's controller is the
//!   RECIPIENT'S OWNER (the opponent whose Digimon was deleted), so `Op::GainMemory{ player:
//!   ctx.controller, delta: -1 }` subtracts from the opponent's memory.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt15_068::GRANT_PICK;

fn on_play_grant(ctx: &Ctx) -> RunResult {
    Ok(
        match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &GRANT_PICK)? {
            Some(iid) => Outcome::Sequence(vec![Op::GrantEffect {
                targets: vec![iid],
                source: "BT15-068".to_string(),
                effect_idx: 2,
                expires: until_their_turn_end(ctx),
            }]),
            None => Outcome::Nothing,
        },
    )
}

/// inherited `[All Turns][OPT]` `When::WhenPlayedByEffect`: an effect played an OPPONENT's Digimon →
/// gain 1 memory. Q2555: fires even when one of YOUR effects plays the opponent's Digimon (the gate is
/// "the played Digimon is the opponent's", i.e. `player != controller`).
fn inherited_opponent_played_by_effect(ctx: &Ctx) -> RunResult {
    if !ctx.event.effect_plays().any(|play| {
        let CardPlayFacts { player, .. } = play.receipt();
        if *player == ctx.controller {
            return false; // "an OPPONENT's Digimon" — the played Digimon must be theirs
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

/// effect[2] GRANTED `[All Turns]` `When::OnDeletion`: lose 1 memory. The grant runs with
/// `controller` = the recipient's owner (the opponent), so the opponent loses the memory.
fn granted_on_deletion_lose_memory(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: -1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT15-068",
    name: "ギザモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::SEA_ANIMAL],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】［ターンに1回］",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When an effect plays an opponent's Digimon, gain 1 memory.",
                "【お互いのターン】［ターンに1回］効果で相手のデジモンが登場したとき、メモリー+1。",
                "【雙方回合】［每回合1次］對方數碼寶貝因效果登場時，記憶體+1。",
                "【双方的回合】[每回合1次]当对方的数码宝贝因效果而登场时，内存值+1。",
            ),
        },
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
                "[On Play] Until the end of your opponent's turn, 1 of their Digimon gains \"[On Deletion] Lose 1 memory.\"",
                "【登場時】相手のターン終了まで、相手のデジモン1体に「【消滅時】メモリー-1。」の効果を与える。",
                "【登場時】在對方回合結束前，造成對方1隻數碼寶貝「【消滅時】記憶體-1。」的效果。",
                "【登场时】直到对方的回合结束为止，给与对方的1只数码宝贝“【消灭时】内存值-1。”效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "granted-1",
            registrations: &[2],
            section: EffectSection::Granted,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] Lose 1 memory.",
                "【消滅時】メモリー-1。",
                "【消滅時】記憶體-1。",
                "【消灭时】内存值-1。",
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
                run: |ctx| on_play_grant(ctx),
            },
        ),
        Effect::new(
            When::WhenPlayedByEffect,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_opponent_played_by_effect(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Granted,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| granted_on_deletion_lose_memory(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // An OWN-side Digimon whose [On Play] plays an OPPONENT's Digimon by effect (to fire the inherited
    // box). It plays the opponent's deck top onto the OPPONENT's field.
    static EFFECT_PLAYER: CardDef = CardDef {
        number: "T-EFP",
        name: "Effplaymon",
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
                    let opp = 1 - ctx.controller;
                    if ctx.game.deck_len(opp) == 0 {
                        return Ok(crate::OutcomeData::Nothing);
                    }
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::PlayCardFromZone {
                            player: opp,
                            zone: Zone::DeckTop,
                            index: ctx.game.deck_len(opp).saturating_sub(1),
                            payment: Payment::WithoutPaying,
                            trigger_on_play: false,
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

    // [On Play]: grant a chosen opponent Digimon the granted [On Deletion]-lose-1 body; then a delete
    // makes the opponent lose 1 memory.
    #[test]
    fn on_play_grants_then_opponent_loses_on_deletion() {
        let reg = Registry::new(vec![&CARD, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT15-068".into()];
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .unwrap()
                .installed()
                .iter()
                .any(|i| i.source == "BT15-068" && i.effect_idx == 2),
            "the opponent Digimon got the granted [On Deletion] body"
        );
    }

    // effect[2]: a granted opponent Digimon deleted → the OPPONENT (recipient's owner) loses 1 memory.
    #[test]
    fn granted_on_deletion_opponent_loses_1() {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 30;
        let mut foe = inst(10, &["T-FOE"]);
        foe.installed_mut().push(Installed {
            display_origin: None,
            id: 0,
            granter: None,
            granted_source: None,
            source: "BT15-068".into(),
            effect_idx: 2,
            expires: crate::DurationData::UntilNextTurn,
        });
        g.players[1].battle.push(foe);
        static DELETER: CardDef = CardDef {
            number: "T-DEL",
            name: "Deletermon",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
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
                        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                            iid: ctx.game.test_reference(10),
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &FOE, &DELETER]);
        g.players[0].battle.push(inst(1, &["T-DEL"]));
        let before = crate::memory_from(&g, 1);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the opponent Digimon was deleted"
        );
        assert_eq!(
            crate::memory_from(c, 1) - before,
            -1,
            "the opponent (recipient's owner) lost 1 memory on deletion"
        );
    }

    // inherited [All Turns]: an effect plays an OPPONENT's Digimon → the carrier's controller gains 1
    // memory (Q2555 — fires even when YOUR effect did the playing).
    #[test]
    fn inherited_gains_memory_when_effect_plays_opponent_digimon() {
        let reg = Registry::new(vec![&CARD, &EFFECT_PLAYER, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 30;
        // p0's Gizamon BURIED under a Champion so its inherited box is live.
        g.players[0].battle.push(inst(1, &["BT15-068", "T-FOE"]));
        g.players[0].hand = vec!["T-EFP".into()]; // p0 plays Effplaymon → effect-plays p1's deck top
        g.players[1].deck = vec!["T-FOE".into()];
        let before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        assert!(
            crate::memory_from(c, 0) > before,
            "gained 1 memory when an effect played the opponent's Digimon (Q2555)"
        );
    }
}
