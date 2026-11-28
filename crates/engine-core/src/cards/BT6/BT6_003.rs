//! BT6-003 Bibimon（ビビモン） — Yellow Digi-Egg, Lv.2, In-Training, [Lesser].
//! Effect: (none)
//! Inherited: [When Attacking][Once Per Turn] If you have 3 security cards, gain 1 memory.
//! Security: (none)
//!
//! Inherited `[When Attacking]` (live while Bibimon is a digivolution card under the attacker).
//! Reads the controller's live security count: EXACTLY 3 ⇒ gain 1 memory. `[Once Per Turn]` is the
//! engine quota. A condition fail returns `Outcome::Nothing` (no OPT spend, §15-14-1). "3 security
//! cards" is an exact count (not "3 or more").

use crate::cards::prelude::*;

fn security_count(ctx: &Ctx) -> usize {
    ctx.game.security_len(ctx.controller)
}

fn when_attacking_gain(ctx: &Ctx) -> RunResult {
    if security_count(ctx) == 3 {
        Ok(Outcome::Sequence(vec![Op::GainMemory {
            player: ctx.controller,
            delta: 1,
        }]))
    } else {
        Ok(Outcome::Nothing)
    }
}

pub static CARD: CardDef = CardDef {
    number: "BT6-003",
    name: "ビビモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Yellow],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::LESSER],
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
            "[When Attacking][Once Per Turn] If you have 3 security cards, gain 1 memory.",
            "【アタック時】［ターンに1回］自分のセキュリティが3枚のとき、メモリーを+1する。",
            "【攻擊時】［每回合1次］我方的安全區有3張卡片時，記憶體+1。",
            "【攻击时】[每回合1次]当我方持有3张安防卡牌时，内存值+1。",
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
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static SEC: CardDef = CardDef {
        number: "T-SEC",
        name: "Secmon",
        card_type: CardType::Option,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn memory_p0(g: &Game) -> i32 {
        crate::memory_from(g, 0)
    }

    #[test]
    fn gains_memory_at_exactly_3_security() {
        let reg = Registry::new(vec![&CARD, &TOP, &SEC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        // Attacker (DP 2000) carries Bibimon; attack a SUSPENDED Digimon so the only memory
        // change is the inherited gain (a Digimon-vs-Digimon battle moves no memory).
        g.players[0].battle.push(stack_of(1, &["BT6-003", "T-TOP"]));
        g.players[0].security = vec!["T-SEC".into(), "T-SEC".into(), "T-SEC".into()];
        g.players[1].battle.push({
            let mut i = stack_of(10, &["T-TOP"]); // 2000 DP, equal trade — both delete, no memory move
            i.suspended = true;
            i
        });
        let before = memory_p0(&g);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(10),
            }),
            StepResult::Idle
        );
        assert_eq!(
            memory_p0(e.committed()),
            before + 1,
            "gained 1 memory at 3 security"
        );
    }

    #[test]
    fn no_gain_at_two_security() {
        let reg = Registry::new(vec![&CARD, &TOP, &SEC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(stack_of(1, &["BT6-003", "T-TOP"]));
        g.players[0].security = vec!["T-SEC".into(), "T-SEC".into()];
        g.players[1].battle.push({
            let mut i = stack_of(10, &["T-TOP"]);
            i.suspended = true;
            i
        });
        let before = memory_p0(&g);
        let mut e = Engine::new(g, &reg);
        // attack a Digimon so no security-check memory swing muddies the assertion.
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(10),
            }),
            StepResult::Idle
        );
        assert_eq!(
            memory_p0(e.committed()),
            before,
            "no inherited gain at 2 security"
        );
    }
}
