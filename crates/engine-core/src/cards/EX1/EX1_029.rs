//! EX1-029 MagnaAngemon（ホーリーエンジェモン） — Digimon / Yellow / Lv.5 / DP 7000 / play 8 /
//!   digivolve Yellow 3 from Lv.4 / Ultimate / Vaccine / [Archangel].
//! [Effect] [When Attacking] If you have 3 or more security cards, this Digimon gets +4000 DP until
//!   the end of your opponent's next turn.
//! [Inherited] [Your Turn][Once Per Turn] When a card is added to your security stack, gain 1 memory.
//! [Security] (none)
//! Q&A: Q3213 — even if a card added to your security is offset by a simultaneous removal (net stack
//!   unchanged, e.g. BT1-087 T.K.), the ADD event still fires this inherited effect → gain 1 memory.
//!   Q3214 — the +4000 DP is a SNAPSHOT at activation: it persists until the end of the opponent's next
//!   turn even if you later drop to ≤2 security.

use crate::cards::prelude::*;

fn when_attacking(ctx: &Ctx) -> RunResult {
    let security = ctx.game.security_len(ctx.controller);
    if security < 3 {
        return Ok(Outcome::Nothing); // "If you have 3 or more security cards"
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ModifyDp {
        iid: me, // "this Digimon"
        delta: 4000,
        duration: Duration::UntilEndOfOpponentsNextTurn,
    }]))
}

fn inherited_security_added(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Some(_added) = ctx.event.security_added_to(ctx.controller) else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX1-029",
    name: "ホーリーエンジェモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(8),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::ARCHANGEL],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Your Turn][Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn][Once Per Turn] When a card is added to your security stack, gain 1 memory.",
                "【自分のターン】[ターンに1回]自分のセキュリティが増えたとき、メモリーを+1する。",
                "【我方回合】［每回合1次］我方安全區卡片增加時，記憶體+1。",
                "【我方的回合】[每回合1次]当我方的安防卡牌增加时，内存值+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] If you have 3 or more security cards, this Digimon gets +4000 DP until the end of your opponent's next turn.",
                "【アタック時】自分のセキュリティが3枚以上のとき、次の相手のターン終了時まで、このデジモンのDPを+4000する。",
                "【攻擊時】我方安全區有3張卡片以上時，在下一個對方回合結束前，此數碼寶貝的DP值+4000。",
                "【攻击时】当我方持有3张或更多的安防卡牌时，直到下个对方的回合结束时为止，此数码宝贝的DP+4000。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_attacking(ctx),
            },
        ),
        Effect::new(
            When::CardAddedToSecurity,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_security_added(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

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
    // A host over the inherited box + a Digimon whose [Main] adds the deck top to own security.
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(6),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    static ADDER: CardDef = CardDef {
        number: "T-ADD",
        name: "Addmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(0),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |c| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::ToSecurityFromDeck {
                            player: c.controller,
                            n: 1,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Attacking] at 3 security: MagnaAngemon gets +4000 DP.
    #[test]
    fn self_buffs_4000_at_three_security() {
        let reg = Registry::new(vec![&CARD, &SEC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX1-029"])); // MagnaAngemon on top
        g.players[0].security = vec!["T-SEC".into(), "T-SEC".into(), "T-SEC".into()];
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
            11000,
            "7000 + 4000 (≥3 security)"
        );
    }

    // Inherited [Your Turn]: a card added to your own security → gain 1 memory.
    #[test]
    fn inherited_gains_memory_on_own_security_add() {
        let reg = Registry::new(vec![&CARD, &HOST, &ADDER, &SEC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX1-029", "T-HOST"])); // MagnaAngemon UNDER a host
        g.players[0].battle.push(inst(2, &["T-ADD"]));
        g.players[0].deck = vec!["T-SEC".into()]; // becomes security
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 1, "gained 1 memory on own security add");
    }
}
