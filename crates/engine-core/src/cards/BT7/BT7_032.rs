//! BT7-032 Pulsemon（パルスモン） — Yellow Digimon, Lv.3, DP 2000, play cost 3, Rookie, [Beastkin], Vaccine.
//! Digivolve: Yellow Lv.2: Cost 0.
//! Effect: (none)
//! Inherited: [When Attacking][Once Per Turn] If you have 3 security cards, gain 2 memory.
//! Security: (none)
//!
//! The inherited box is a self-trigger `When::WhenAttacking` (`ActiveAt::Inherited`, fired when the
//! carrying Digimon attacks), `[Once Per Turn]`. Condition: EXACTLY 3 security cards (the printed
//! "3 security cards", not "3 or more") — a parity-deck reward for keeping security at 3. A
//! scope-fail returns `Outcome::Nothing`, which does NOT spend the OPT key (§15-14-1 — only an
//! `Outcome::Sequence` activation marks the use).

use crate::cards::prelude::*;

fn attacking_gain_memory(ctx: &Ctx) -> RunResult {
    if ctx.game.security_len(ctx.controller) != 3 {
        return Ok(Outcome::Nothing); // "If you have 3 security cards" — exactly 3
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 2,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT7-032",
    name: "パルスモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(2),
        cost: 0,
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
            "[When Attacking][Once Per Turn] If you have 3 security cards, gain 2 memory.",
            "【アタック時】［ターンに1回］自分のセキュリティが3枚のとき、メモリーを+2する。",
            "【攻擊時】［每回合1次］我方的安全區有3張卡片時，記憶體+2。",
            "【攻击时】[每回合1次]当我方持有3张安防卡牌时，内存值+2。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| attacking_gain_memory(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.4 host carrying Pulsemon as a digivolution card, so the inherited box is live.
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn drive(security: usize) -> i32 {
        let reg = Registry::new(vec![&CARD, &HOST, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 20;
        // Host (the attacker) over Pulsemon (its inherited box).
        g.players[0].battle.push(stack(1, &["BT7-032", "T-HOST"]));
        g.players[0].security = vec!["T-FILL".into(); security];
        g.players[1].security = vec!["T-FILL".into()]; // a target to attack the player into
        let before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        crate::memory_from(e.committed(), 0) - before
    }

    #[test]
    fn gains_two_memory_at_exactly_three_security() {
        assert_eq!(drive(3), 2, "3 security → gain 2 memory on attack");
    }

    // The condition is "3 security cards" — not 2, not 4.
    #[test]
    fn no_gain_off_three_security() {
        assert_eq!(drive(2), 0, "2 security → no gain");
        assert_eq!(drive(4), 0, "4 security → no gain (printed is exactly 3)");
    }
}
