//! BT6-025 Panjyamon（パンジャモン） — Blue Digimon, Lv.5, DP 6000, play cost 5, Ultimate, [Beastkin], Data.
//! Digivolve: Blue Lv.4: Cost 3.
//! Effect: (none)
//! Inherited: [When Attacking][Once Per Turn] Gain 1 memory.
//! Security: (none)
//!
//! Inherited `[When Attacking]` (live while Panjyamon is a digivolution card under the attacker):
//! an unconditional +1 memory to the carrier's controller. `[Once Per Turn]` is the engine quota.

use crate::cards::prelude::*;

fn when_attacking_gain(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT6-025",
    name: "パンジャモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(4),
        cost: 3,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::BEASTKIN],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[When Attacking][Once Per Turn]",
            "【アタック時】［ターンに1回］",
            "【攻擊時】［每回合1次］",
            "【攻击时】[每回合1次]",
        )),
        text: PromptText::new(
            "[When Attacking][Once Per Turn] Gain 1 memory.",
            "【アタック時】［ターンに1回］メモリーを+1する。",
            "【攻擊時】［每回合1次］記憶體+1。",
            "【攻击时】[每回合1次]内存值+1。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| when_attacking_gain(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static VICT: CardDef = CardDef {
        number: "T-VICT",
        name: "Victimon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }
    fn memory_p0(g: &Game) -> i32 {
        crate::memory_from(g, 0)
    }

    #[test]
    fn plus_one_memory_when_attacking() {
        let reg = Registry::new(vec![&CARD, &TOP, &VICT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0]
            .battle
            .push(stack_of(1, &["BT6-025", "T-TOP"], false));
        g.players[1].battle.push(stack_of(10, &["T-VICT"], true));
        let before = memory_p0(&g);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(10),
            }),
            StepResult::Idle
        );
        assert_eq!(memory_p0(e.committed()), before + 1);
    }
}
