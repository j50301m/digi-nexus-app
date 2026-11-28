//! EX1-028 Angemon（エンジェモン） — Digimon / Yellow / Lv.4 / DP 6000 / play 6 /
//!   digivolve Yellow 2 from Lv.3 / Champion / Vaccine / [Angel].
//! [Effect] (none)
//! [Inherited] [When Attacking][Once Per Turn] If you have 3 or more security cards, this Digimon
//!   gets +1000 DP until the end of your opponent's next turn.
//! [Security] (none)
//! Q&A: Q3212 — the +1000 DP is a SNAPSHOT at activation: so long as you had ≥3 security cards WHEN
//!   the inherited effect activated, the +1000 persists until the end of the opponent's next turn even
//!   if you later drop to ≤2.

use crate::cards::prelude::*;

fn inherited_when_attacking(ctx: &Ctx) -> RunResult {
    let security = ctx.game.security_len(ctx.controller);
    if security < 3 {
        return Ok(Outcome::Nothing); // "If you have 3 or more security cards"
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ModifyDp {
        iid: me, // "this Digimon" = the host attacker
        delta: 1000,
        duration: Duration::UntilEndOfOpponentsNextTurn,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX1-028",
    name: "エンジェモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(6),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::ANGEL],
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
            "[When Attacking][Once Per Turn] If you have 3 or more security cards, this Digimon gets +1000 DP until the end of your opponent's next turn.",
            "【アタック時】[ターンに1回]自分のセキュリティが3枚以上のとき、次の相手のターン終了時まで、このデジモンのDPを+1000する。",
            "【攻擊時】［每回合1次］我方安全區有3張卡片以上時，在下一個對方回合結束前，此數碼寶貝的DP值+1000。",
            "【攻击时】[每回合1次]当我方持有3张或更多的安防卡牌时，直到下个对方的回合结束时为止，此数码宝贝的DP+1000。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| inherited_when_attacking(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.5 host sitting OVER Angemon so the inherited [When Attacking] is live.
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static SEC: CardDef = CardDef {
        number: "T-SEC",
        name: "Secmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Attacking] at 3 security: the host attacker gets +1000 DP.
    #[test]
    fn self_buffs_at_three_security() {
        let reg = Registry::new(vec![&CARD, &HOST, &SEC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX1-028", "T-HOST"])); // 6000 host over Angemon
        g.players[0].security = vec!["T-SEC".into(), "T-SEC".into(), "T-SEC".into()]; // exactly 3
        g.players[1].security = vec!["T-SEC".into()];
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
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            7000,
            "6000 + 1000 (≥3 security)"
        );
    }

    // [When Attacking] at 2 security: no buff.
    #[test]
    fn no_buff_below_three_security() {
        let reg = Registry::new(vec![&CARD, &HOST, &SEC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX1-028", "T-HOST"]));
        g.players[0].security = vec!["T-SEC".into(), "T-SEC".into()]; // 2 < 3
        g.players[1].security = vec!["T-SEC".into()];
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
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            6000,
            "unchanged below 3 security"
        );
    }
}
