//! EX8-021 Seadramon（シードラモン） — Digimon / Blue / Lv.4 / DP 5000 / play cost 5 / Champion / Data /
//!   [Aquatic]/[DS].
//! Digivolve: Blue Lv.3: Cost 2.
//! [Special Digivolution Condition] [Digivolve] Lv.3 w/[DS] trait: Cost 2.
//! [Effect]
//!   [When Attacking] [Once Per Turn] Gain 1 memory.
//! [Inherited]
//!   ＜Jamming＞ (This Digimon can't be deleted in battles against Security Digimon.)
//! [Security] (none)

use crate::cards::prelude::*;

/// `[When Attacking][Once Per Turn]`: gain 1 memory.
fn when_attacking_gain_memory(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX8-021",
    name: "シードラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(3),
            cost: 2,
            traits: &["DS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::AQUATIC, crate::TypeTrait::DS],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Attacking] [Once Per Turn]",
            "【アタック時】[ターンに1回]",
            "【攻擊時】［每回合1次］",
            "【攻击时】[每回合1次]",
        )),
        text: PromptText::new(
            "[When Attacking] [Once Per Turn] Gain 1 memory.",
            "【アタック時】[ターンに1回]メモリー+1。",
            "【攻擊時】［每回合1次］記憶體+1。",
            "【攻击时】[每回合1次]内存值+1。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| when_attacking_gain_memory(ctx),
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Jamming)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A yellow Lv.3 [DS] — satisfies ONLY the trait line.
    static DS3: CardDef = CardDef {
        number: "T-DS3",
        name: "Dsthreemon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::DS],
        ..CardDef::EMPTY
    };
    // A plain Lv.5 host so Seadramon's inherited ＜Jamming＞ box is active.
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 3;
        g.next_iid = 20;
        g
    }

    // [When Attacking][OPT]: gain 1 memory on attack; the second attack the same turn gains nothing.
    #[test]
    fn when_attacking_gains_one_memory_once_per_turn() {
        let reg = Registry::new(vec![&CARD, &FILL]);
        let mut g = base_game();
        g.memory = 0;
        g.players[0].battle = vec![inst(1, &["EX8-021"])];
        g.players[1].security = vec!["T-FILL".into(), "T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player
            }),
            StepResult::Idle
        );
        assert_eq!(
            crate::memory_from(e.committed(), 0),
            1,
            "gained 1 memory on attack"
        );
        // Second attack the same turn: the OPT is spent → no further gain.
        let mut g2 = e.committed().clone();
        if let Some(host) = g2.players[0].battle.iter_mut().find(|i| i.iid == 1) {
            host.suspended = false;
        }
        let mem = crate::memory_from(&g2, 0);
        let mut e2 = Engine::new(g2, &reg);
        assert_eq!(
            e2.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player
            }),
            StepResult::Idle
        );
        assert_eq!(
            crate::memory_from(e2.committed(), 0),
            mem,
            "[Once Per Turn] — no second memory gain"
        );
    }

    // Inherited ＜Jamming＞ grants to a host on all turns.
    #[test]
    fn inherited_jamming_grants_to_host() {
        let reg = Registry::new(vec![&CARD, &HOST]);
        let mut g = base_game();
        g.turn = 1; // opponent's turn — [All Turns] grant
        g.players[0].battle.push(inst(1, &["EX8-021", "T-HOST"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Jamming),
            "the host gains inherited ＜Jamming＞ on all turns"
        );
    }

    // The [DS] trait special line: a YELLOW Lv.3 [DS] digivolves in for cost 2.
    #[test]
    fn digivolves_via_ds_trait_line() {
        let reg = Registry::new(vec![&CARD, &DS3]);
        let mut g = base_game();
        g.memory = 5;
        g.players[0].battle = vec![inst(1, &["T-DS3"])];
        g.players[0].hand = vec!["EX8-021".into()];
        g.players[0].deck = vec!["T-DS3".into(); 2];
        let before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision {
            guard += 1;
            assert!(guard < 20);
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert_eq!(c.players[0].battle[0].stack(), vec!["T-DS3", "EX8-021"]);
        assert_eq!(
            crate::memory_from(c, 0),
            before - 2,
            "the [DS] trait line costs 2"
        );
    }

    #[test]
    fn inherited_keyword_changes_engine_outcome() {
        crate::persistent_test_support::assert_inherited_keyword(&CARD, Property::Jamming);
    }
}
