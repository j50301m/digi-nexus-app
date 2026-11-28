//! Inherited-effect attribution in the `EffectActivated` event. The acting Digimon's
//! current face (top card) is the `source` (actor); the digivolution-source card the effect is
//! printed on is `inherited_from`. This mirrors the decision-prompt convention, so
//! the log reads "<top> (inherited from <under>)" — NOT the reverse. Regression for the swap bug
//! where the under-card was logged as the actor.

use crate::*;

const fn dgm(number: &'static str) -> CardDef {
    CardDef {
        number,
        name: number,
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    }
}

static TOP: CardDef = dgm("TOP");

// An inherited [When Attacking] effect that gains memory — produces an op (so `EffectActivated`
// fires) with no decision: the minimal case for asserting the event's attribution.
static INH_GAIN: CardDef = CardDef {
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::GainMemory {
                        player: ctx.controller,
                        delta: 1,
                    },
                ]))
            },
        },
    )],
    ..dgm("INHGAIN")
};

// A vanilla non-Digimon security card: its check just trashes it (no battle, no decision), so the
// player-attack commits in one step and the event log is delivered.
static SEC: CardDef = CardDef {
    number: "SEC",
    name: "SEC",
    card_type: CardType::Option,
    colors: &[Color::Red],
    ..CardDef::EMPTY
};

// A top-card [Main] effect (NOT inherited) — locks the other half of the convention: the actor is
// the card itself and `inherited_from` is None.
static TOP_MAIN: CardDef = CardDef {
    effects: &[Effect::new(
        When::Main,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::GainMemory {
                        player: ctx.controller,
                        delta: 1,
                    },
                ]))
            },
        },
    )],
    ..dgm("TOPMAIN")
};

fn on_field(iid: Iid, card: &str) -> Instance {
    Instance::new(iid, vec![card.to_string()])
}

#[test]
fn inherited_effect_event_names_top_as_source_and_under_as_inherited_from() {
    let reg = Registry::new(vec![&TOP, &INH_GAIN, &SEC]);
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 1;
    // Attacker stack: top = TOP over INHGAIN, whose inherited [When Attacking] effect fires.
    let mut atk = on_field(1, "INHGAIN");
    atk.stack_mut()
        .push(StackCard::up(("TOP".to_string()).into())); // TOP becomes the face/top
    g.players[0].battle.push(atk);
    // One non-Digimon security so the player-attack resolves and the step commits.
    g.players[1].security = vec!["SEC".into()];

    let mut e = Engine::new(g, &reg);
    let r = e.act(Action::Attack {
        attacker: 1,
        target: crate::AttackTargetData::Player,
    });
    assert_eq!(
        r,
        StepResult::Idle,
        "no decision ⇒ the attack commits in one step"
    );

    let evs = e.events();
    // The fix: actor = top card (TOP, carrying its board iid for the spotlight); the under-card it
    // is printed on (INHGAIN) is `inherited_from`. Revert run_effect's assignment → the two flip
    // (source=INHGAIN, inherited_from=TOP) and this assertion fails.
    assert!(
        evs.iter().any(|x| matches!(
            x,
            ClientEvent::EffectActivated { source, owner, timing, inherited_from, .. }
                if source.card.as_deref() == Some("TOP")
                    && source.iid == Some(1)
                    && *owner == 0
                    && *timing == Some(EffectTiming::WhenAttacking)
                    && inherited_from.as_ref().and_then(|r| r.card.as_deref()) == Some("INHGAIN")
                    && inherited_from.as_ref().and_then(|r| r.iid).is_none()
        )),
        "expected EffectActivated{{source=TOP@1, inherited_from=INHGAIN}}; got {evs:?}"
    );
}

#[test]
fn non_inherited_effect_event_has_no_inherited_from() {
    let reg = Registry::new(vec![&TOP_MAIN]);
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 1;
    g.players[0].battle.push(on_field(1, "TOPMAIN"));

    let mut e = Engine::new(g, &reg);
    assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);

    let evs = e.events();
    // A printed (top-card) effect: actor = the card itself, no inheritance. Guards the other half of
    // the convention so a regression can't start tagging `inherited_from` on a non-inherited effect.
    assert!(
        evs.iter().any(|x| matches!(
            x,
            ClientEvent::EffectActivated { source, inherited_from, .. }
                if source.card.as_deref() == Some("TOPMAIN")
                    && source.iid == Some(1)
                    && inherited_from.is_none()
        )),
        "non-inherited effect: source=self@1, inherited_from=None; got {evs:?}"
    );
}
