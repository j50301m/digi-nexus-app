//! BT2-073 Garurumon（ガルルモン） — Purple Digimon, Lv.4, DP 4000, play cost 5, Champion, [Beast].
//! Digivolve: Purple Lv.3: Cost 2.
//! Effect: (none)
//! Inherited: [Your Turn][Once Per Turn] When one of your other Digimon is deleted, gain 1 memory.
//! Security: (none)
//!
//! References: §4-3-1.

use crate::cards::prelude::*;

fn when_other_deleted_gain_memory(ctx: &Ctx) -> RunResult {
    if ctx.self_iid.clone().is_none() {
        return Ok(Outcome::Nothing);
    }
    if !ctx.event.deletions().iter().any(|m| {
        m.owner == ctx.controller
            && ctx.self_iid.clone() != Some(m.iid.clone())
            && ctx.game.turn() == ctx.controller
            && m.facts.as_ref().is_some_and(|f| f.is_digimon)
    }) {
        return Ok(Outcome::Nothing);
    }

    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT2-073",
    name: "ガルルモン",
    card_type: CardType::Digimon,
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    colors: &[Color::Purple],
    // attribute omitted: the DB scraped "Beast" (a trait, not a real attribute enum value) and
    // no box reads the card's attribute, so it is not behaviour-bearing (per the fan-out brief).
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(5),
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
    traits: &[crate::TypeTrait::BEAST],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[Your Turn][Once Per Turn]",
            "【自分のターン】［ターンに1回］",
            "【我方回合】［每回合1次］",
            "【我方的回合】［每回合1次］",
        )),
        text: PromptText::new(
            "[Your Turn][Once Per Turn] When one of your other Digimon is deleted, gain 1 memory.",
            "【自分のターン】［ターンに1回］他の自分のデジモンが消滅したとき、メモリーを+1する。",
            "【我方回合】［每回合1次］我方其他的數碼寶貝消滅時，記憶體+1。",
            "【我方的回合】［每回合1次］当我方的其它数码宝贝被消灭时，内存值+1。",
        ),
    }],
    effects: &[Effect::new(
        When::OnAnyDeletion,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| when_other_deleted_gain_memory(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.5 purple top so Garurumon sits under it as an inherited card (its [Your Turn] box live).
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static SMALL: CardDef = CardDef {
        number: "T-SML",
        name: "Smallmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static BIG: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [Your Turn] when another of YOUR Digimon dies, the carrier gains 1 memory. A friendly 2000
    // attacker attacks a suspended 5000 and dies → +1 memory.
    #[test]
    fn other_friendly_digimon_deleted_gains_memory() {
        let reg = Registry::new(vec![&CARD, &TOP, &SMALL, &BIG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 0;
        g.players[0]
            .battle
            .push(stack_of(1, &["BT2-073", "T-TOP"], false)); // Garurumon carrier
        g.players[0].battle.push(stack_of(2, &["T-SML"], false)); // 2000 attacker (will die)
        g.players[1].battle.push(stack_of(3, &["T-BIG"], true)); // 5000 suspended
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 2,
                target: crate::AttackTargetData::Digimon(3),
            }),
            StepResult::Idle
        );
        assert_eq!(
            e.committed().memory,
            1,
            "+1 memory when a friendly OTHER Digimon dies"
        );
    }

    // The opponent's Digimon dying gives nothing.
    #[test]
    fn opponent_deletion_gains_nothing() {
        let reg = Registry::new(vec![&CARD, &TOP, &SMALL, &BIG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 0;
        g.players[0]
            .battle
            .push(stack_of(1, &["BT2-073", "T-TOP"], false));
        g.players[0].battle.push(stack_of(2, &["T-BIG"], false)); // 5000 attacker
        g.players[1].battle.push(stack_of(3, &["T-SML"], true)); // 2000 suspended (will die)
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 2,
                target: crate::AttackTargetData::Digimon(3),
            }),
            StepResult::Idle
        );
        assert_eq!(e.committed().memory, 0, "opponent died → no memory");
    }
}
