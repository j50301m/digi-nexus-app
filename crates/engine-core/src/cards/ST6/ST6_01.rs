//! ST6-01 Pagumon（パグモン） — Purple Digi-Egg, Lv.2, In-Training, [Lesser].
//! Effect: (none)
//! Inherited: [On Deletion] Trash the top 2 cards of your deck.
//! Security: (none)
//!
//! N-A inherited `[On Deletion]`: when the Digimon this egg sits under is deleted, Pagumon
//! (a digivolution card) is deleted too (§4-3-3 / §15-3-4 "this card"), so its `[On Deletion]`
//! fires — the controller self-mills 2 (fuels the purple trash-recursion). Engine support:
//! `enqueue_deletion_triggers` scans the deleted instance's inherited cards, not just the top.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "ST6-01",
    name: "パグモン",
    card_type: CardType::DigiEgg,
    form: Form::InTraining,
    colors: &[Color::Purple],
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::LESSER],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[On Deletion]",
            "【消滅時】",
            "【消滅時】",
            "【消灭时】",
        )),
        text: PromptText::new(
            "[On Deletion] Trash the top 2 cards of your deck.",
            "【消滅時】自分のデッキの上から2枚破棄する。",
            "【消滅時】從我方卡組最上面廢除2張卡片。",
            "【消灭时】丢弃我方卡组最上方的2张卡牌。",
        ),
    }],
    effects: &[Effect::new(
        When::OnDeletion,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(Outcome::Sequence(vec![Op::TrashTopDeck {
                    player: ctx.controller,
                    n: 2,
                }]))
            },
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Atkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    #[test]
    fn inherited_on_deletion_mills_two_when_host_is_deleted() {
        let reg = Registry::new(vec![&CARD, &HOST, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn (p1 attacks)
        g.phase = Phase::Main;
        g.turn_count = 2;
        // p0's Digimon with Pagumon as a digivolution card, suspended so it can be attacked.
        g.players[0]
            .battle
            .push(stack_of(1, &["ST6-01", "T-HOST"], true));
        g.players[0].deck = vec!["T-HOST".into(), "T-HOST".into(), "T-HOST".into()];
        g.players[1].battle.push(stack_of(2, &["T-ATK"], false)); // 5000 attacker
        let mut e = Engine::new(g, &reg);
        // p1's attacker (5000) deletes p0's host (2000) in battle ⇒ Pagumon's [On Deletion].
        assert_eq!(
            e.act(Action::Attack {
                attacker: 2,
                target: crate::AttackTargetData::Digimon(1),
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(!c.players[0].battle.iter().any(|i| i.iid == 1)); // host deleted
        assert_eq!(c.players[0].deck.len(), 1); // top 2 milled by Pagumon
    }

    #[test]
    fn no_mill_when_pagumon_is_not_in_a_deleted_stack() {
        // Control: a host deleted WITHOUT Pagumon inherited does not mill.
        let reg = Registry::new(vec![&CARD, &HOST, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0].battle.push(stack_of(1, &["T-HOST"], true)); // no Pagumon
        g.players[0].deck = vec!["T-HOST".into(), "T-HOST".into(), "T-HOST".into()];
        g.players[1].battle.push(stack_of(2, &["T-ATK"], false));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 2,
                target: crate::AttackTargetData::Digimon(1),
            }),
            StepResult::Idle
        );
        assert_eq!(e.committed().players[0].deck.len(), 3); // no mill
    }
}
