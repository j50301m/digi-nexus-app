//! ST17-01 Gummymon（グミモン） — Green Digi-Egg, Lv.2, In-Training, [Lesser].
//! Effect: (none)
//! Inherited: [When Attacking][Once Per Turn] If you have a green Tamer, ＜Draw 1＞.
//! Security: (none)
//!
//! - The single inherited box (`When::WhenAttacking`, `ActiveAt::Inherited`): fires when the
//!   Digimon this egg sits under attacks (a self-trigger on the host). Conditioned on the
//!   controller having a green Tamer in the battle area; ＜Draw 1＞ = draw 1 card. Once per turn.

use crate::cards::prelude::*;

fn when_attacking_draw(ctx: &Ctx) -> RunResult {
    // "If you have a green Tamer" — shared board read (a battle-area green Tamer).
    if !controls_green_tamer(ctx.game, ctx.registry, ctx.controller) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "ST17-01",
    name: "グミモン",
    card_type: CardType::DigiEgg,
    form: Form::InTraining,
    colors: &[Color::Green],
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::LESSER],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[When Attacking] [Once Per Turn]",
            "【アタック時】［ターンに1回］",
            "【攻擊時】［每回合1次］",
            "【攻击时】[每回合1次]",
        )),
        text: PromptText::new(
            "[When Attacking] [Once Per Turn] If you have a green Tamer, ＜Draw 1＞.",
            "【アタック時】［ターンに1回］緑の自分のテイマーがいるなら、≪1ドロー≫。",
            "【攻擊時】［每回合1次］若場上存在我方綠色馴獸師，《1抽》。",
            "【攻击时】[每回合1次]若我方的场上存在绿色驯兽师，则《抽1张卡》。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| when_attacking_draw(ctx),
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
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-TMR",
        name: "Greenmon Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base() -> (Registry, Game) {
        let reg = Registry::new(vec![&CARD, &HOST, &TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].deck = vec!["T-HOST".into()]; // a card to draw
        // a Digimon (host) with Gummymon as its inherited egg; opponent has a target to attack.
        g.players[0]
            .battle
            .push(stack_of(1, &["ST17-01", "T-HOST"]));
        g.players[1].battle.push({
            let mut i = stack_of(2, &["T-HOST"]);
            i.suspended = true; // §11-2-7-1 a suspended target
            i
        });
        (reg, g)
    }

    #[test]
    fn draws_when_attacking_with_a_green_tamer() {
        let (reg, mut g) = base();
        g.players[0].battle.push(stack_of(3, &["T-TMR"])); // a green Tamer in play
        let hand_before = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(2),
            }),
            StepResult::Idle
        );
        assert_eq!(
            e.committed().players[0].hand.len(),
            hand_before + 1,
            "green Tamer present → ＜Draw 1＞ on attack"
        );
    }

    #[test]
    fn no_draw_without_a_green_tamer() {
        let (reg, g) = base();
        let hand_before = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(2),
            }),
            StepResult::Idle
        );
        assert_eq!(
            e.committed().players[0].hand.len(),
            hand_before,
            "no green Tamer → no draw"
        );
    }
}
