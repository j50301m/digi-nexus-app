//! BT8-001 Gurimon（グリモン） — Red Digi-Egg, Lv.2, In-Training, [Lesser].
//! Effect: (none)
//! Inherited: [When Attacking][Once Per Turn] If this Digimon has 6000 DP or more, ＜Draw 1＞.
//!            (Draw 1 card from your deck.)
//! Security: (none)
//!
//! References: §1-2-3-2, §2-5.

use crate::cards::prelude::*;

fn when_attacking(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "If this Digimon has 6000 DP or more" — effective DP of the carrying attacker (§2-5).
    if ctx.dp(&me) < 6000 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT8-001",
    name: "グリモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Red],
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
            "【アタック時】[ターンに1回]",
            "【攻擊時】［每回合1次］",
            "【攻击时】[每回合1次]",
        )),
        text: PromptText::new(
            "[When Attacking][Once Per Turn] If this Digimon has 6000 DP or more, ＜Draw 1＞. (Draw 1 card from your deck.)",
            "【アタック時】[ターンに1回]このデジモンがDP6000以上のとき、≪1ドロー≫（自分のデッキからカードを1枚引く）。",
            "【攻擊時】［每回合1次］此數碼寶貝的DP值在6000以上時，《1抽》（從我方的卡組中抽取1張卡片）。",
            "【攻击时】[每回合1次]当此数码宝贝的DP为6000或更高时，《抽1张卡》（从我方的卡组上方抽取1张卡牌）",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| when_attacking(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.3 attacker over Gurimon. Base DP 3000 → no draw; with a +3000 buff (≥6000) → draw 1.
    static ATK: CardDef = CardDef {
        number: "T-ATK",
        name: "Attackmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    fn run_attack(buff: i32) -> (usize, usize) {
        let reg = Registry::new(vec![&CARD, &ATK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 50;
        let mut atk = stack_of(1, &["BT8-001", "T-ATK"], false);
        if buff != 0 {
            atk.buffs_mut().push(Buff::rule(
                BuffKind::Dp(buff),
                crate::DurationData::ThisTurn,
            ));
        }
        g.players[0].battle.push(atk);
        g.players[0].deck = vec!["T-ATK".into(), "T-ATK".into()];
        let hand_before = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        (hand_before, e.committed().players[0].hand.len())
    }

    // ≥6000 DP (3000 + 3000 buff) ⇒ draw 1.
    #[test]
    fn draws_when_at_least_6000_dp() {
        let (before, after) = run_attack(3000);
        assert_eq!(after, before + 1, "drew 1 at ≥6000 DP");
    }

    // <6000 DP (base 3000) ⇒ no draw.
    #[test]
    fn no_draw_below_6000_dp() {
        let (before, after) = run_attack(0);
        assert_eq!(after, before, "no draw below 6000 DP");
    }
}
