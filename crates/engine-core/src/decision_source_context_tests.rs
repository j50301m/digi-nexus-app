//! A block decision's prompt carries the attack context (attacker + declared
//! target) for the UI's indicator line. Display-only: the engine never reads it back.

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

static ATK: CardDef = dgm("ATK");
static BLK: CardDef = CardDef {
    properties: &[Property::Blocker],
    ..dgm("BLK")
};

/// A Digimon whose INHERITED [When Attacking] effect picks an opponent Digimon — used to
/// check the prompt names the source card it's inherited from, not the acting top card.
static INH_SRC: CardDef = CardDef {
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                ctx.pick_digimon(crate::FilterData::opponent_digimon(), false)?;
                Ok(crate::OutcomeData::Nothing)
            },
        },
    )],
    ..dgm("INHSRC")
};

fn on_field(iid: Iid, card: &str) -> Instance {
    Instance::new(iid, vec![card.to_string()])
}

#[test]
fn block_decision_prompt_carries_attack_context() {
    let reg = Registry::new(vec![&ATK, &BLK]);
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 1;
    g.players[0].battle.push(on_field(1, "ATK")); // ready attacker
    g.players[1].battle.push(on_field(2, "BLK")); // defender's unsuspended <Blocker>

    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        }),
        StepResult::AwaitDecision
    );
    let d = e.decision().expect("a block decision");
    assert_eq!(d.prompt.intent, PickIntent::Block);
    assert_eq!(
        d.prompt.attack,
        Some(AttackContext {
            attacker: 1,
            target: crate::AttackTargetData::Player,
            attacker_card: Some("ATK".into()),
            target_card: None,
            security_battle: None,
            security_battle_dp: None,
            original_target: None,
            original_target_card: None,
        })
    );
    // Display-only: it survives serde and never appears on a non-block prompt.
    let json = serde_json::to_string(d).unwrap();
    assert!(json.contains("\"attack\""));
}

#[test]
fn inherited_effect_prompt_names_its_source_card() {
    let reg = Registry::new(vec![&ATK, &INH_SRC]);
    let mut g = Game::new();
    g.turn = 0;
    g.phase = Phase::Main;
    g.turn_count = 1;
    // Attacker: top = ATK over INHSRC (whose inherited [When Attacking] effect fires).
    let mut atk = on_field(1, "INHSRC");
    atk.stack_mut()
        .push(StackCard::up(("ATK".to_string()).into())); // ATK becomes the top
    g.players[0].battle.push(atk);
    g.players[1].battle.push(on_field(2, "ATK")); // a (sole, forced) opponent target

    let mut e = Engine::new(g, &reg);
    assert_eq!(
        e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        }),
        StepResult::AwaitDecision
    );
    let d = e.decision().expect("the inherited [When Attacking] pick");
    assert_eq!(d.prompt.source.as_deref(), Some("ATK")); // acting Digimon = top card
    assert_eq!(d.prompt.inherited_from.as_deref(), Some("INHSRC")); // effect's source card
    assert_eq!(d.prompt.timing, Some(EffectTiming::WhenAttacking));
}
