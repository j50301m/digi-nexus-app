//! EX8-008 Candlemon（キャンドモン） — Red Digimon, Lv.3, DP 2000, play cost 3, Rookie, Data, [Flame][NSo].
//! Digivolve: Red Lv.2: Cost 0.
//!   PLUS [Special Digivolution Condition] [Digivolve] Lv.2 w/[NSo] trait: Cost 0.
//! [Effect]
//!   [On Deletion] Gain 1 memory.
//! [Inherited] [Your Turn] This Digimon gets +2000 DP.
//! [Security] (none)

use crate::cards::prelude::*;

fn on_deletion_gain(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX8-008",
    name: "キャンドモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.2 w/[NSo] trait: Cost 0 (trait-gated, no colour gate).
        DigivolveReq {
            level: Some(2),
            cost: 0,
            traits: &["NSo"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::FLAME, crate::TypeTrait::NSO],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Deletion]",
            "【消滅時】",
            "【消滅時】",
            "【消灭时】",
        )),
        text: PromptText::new(
            "[On Deletion] Gain 1 memory.",
            "【消滅時】メモリー+1。",
            "【消滅時】記憶體+1。",
            "【消灭时】内存值+1。",
        ),
    }],
    effects: &[Effect::new(
        When::OnDeletion,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_deletion_gain(ctx),
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Dp(2000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Atkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // NSo Lv.2 source for the special-dv line.
    static NSO2: CardDef = CardDef {
        number: "T-NSO2",
        name: "Nsomon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(2),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(2),
        traits: &[crate::TypeTrait::NSO],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // The special-dv line accepts any Lv.2 [NSo] source at cost 0.
    #[test]
    fn special_line_accepts_nso_lv2() {
        let line = &CARD.digivolve[1];
        assert!(crate::sim::digivolve_line_ok(
            line,
            &crate::LiveCard::loose(&NSO2)
        ));
        // A plain Lv.2 without [NSo] does NOT satisfy the special line.
        static PLAIN: CardDef = CardDef {
            number: "T-PLAIN",
            name: "Plainmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(2),
            ..CardDef::EMPTY
        };
        assert!(!crate::sim::digivolve_line_ok(
            line,
            &crate::LiveCard::loose(&PLAIN)
        ));
    }

    // [On Deletion]: Candlemon dies in battle → its controller gains 1 memory.
    #[test]
    fn on_deletion_gains_memory() {
        let reg = Registry::new(vec![&CARD, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 1;
        g.next_iid = 10;
        g.players[0].battle = vec![inst(1, &["EX8-008"], false)]; // 2000, the attacker
        g.players[1].battle = vec![inst(2, &["T-ATK"], true)]; // suspended 5000 — Candlemon dies into it
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(2),
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Candlemon was deleted"
        );
        assert_eq!(
            c.memory, 2,
            "+1 memory for the deleted Digimon's controller"
        );
    }

    #[test]
    fn inherited_your_turn_dp_2000() {
        static HOST: CardDef = CardDef {
            number: "T-HOST",
            name: "Hostmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &HOST]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.players[0]
            .battle
            .push(inst(1, &["EX8-008", "T-HOST"], false));
        assert!(
            crate::collect_modifiers(&g, &reg, 1).contains(&Modifier::Dp(2000)),
            "inherited [Your Turn] +2000 DP applies on your turn"
        );
    }

    #[test]
    fn inherited_dp_changes_rule_deletion_boundary() {
        crate::persistent_test_support::assert_inherited_dp(&CARD, TurnScope::YourTurn, 2000);
    }
}
