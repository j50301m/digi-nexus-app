//! EX1-039 Lillymon（リリモン） — Digimon / Green / Lv.5 / DP 7000 / play 6 / Ultimate / Data / [Fairy].
//!   Digivolve: Green Lv.4: Cost 3.
//! Effect: (none)
//! Inherited: [Your Turn][Once Per Turn] When one of your opponent's Digimon is suspended, this
//!            Digimon gains ＜Security Attack +1＞ for the turn. (This Digimon checks 1 additional
//!            security card.)
//! Security: (none)
//!
//! References: §4-13.

use crate::cards::prelude::*;

fn react(ctx: &Ctx) -> RunResult {
    // [Your Turn] only.
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing);
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Event::Suspended { members } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if !members
        .iter()
        .any(|m| m.owner != ctx.controller && m.facts.is_digimon)
    {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GrantKeyword {
        targets: vec![me],
        keyword: Kw::SecurityAttack(1),
        duration: Duration::ThisTurn,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX1-039",
    name: "リリモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Data,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(6),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::FAIRY],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[Your Turn][Once Per Turn]",
            "【自分のターン】[ターンに1回]",
            "【我方回合】［每回合1次］",
            "【我方的回合】[每回合1次]",
        )),
        text: PromptText::new(
            "[Your Turn][Once Per Turn] When one of your opponent's Digimon is suspended, this Digimon gains ＜Security Attack +1＞ for the turn. (This Digimon checks 1 additional security card.)",
            "【自分のターン】[ターンに1回]相手のデジモンがレストしたとき、このターンの間、このデジモンは≪セキュリティアタック+1≫（このデジモンがチェックするセキュリティの枚数+1）を得る。",
            "【我方回合】［每回合1次］對方的數碼寶貝休息時，在這個回合，此數碼寶貝獲得《安全區攻擊+1》（此數碼寶貝進行確認安全區的張數+1）。",
            "【我方的回合】[每回合1次]当对方的数码宝贝转换为休息状态时，本回合中，此数码宝贝获得《安防攻击+1》（此数码宝贝判定安防卡牌的张数+1）效果。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenSuspended,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| react(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Main] helper that suspends iid 10 — drives the real `Event::Suspended` broadcast so the
    // inherited reactor fires through the engine.
    static SUSPENDER: CardDef = CardDef {
        number: "T-SUSP",
        name: "Suspendermon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |_ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Suspend {
                        iid: _ctx.game.test_reference(10),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    // The host carrying Lillymon in its digivolution cards (its inherited box is live).
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    static OPPMON: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Your Turn]: an opponent's Digimon becomes suspended → the carrier (iid 1, Lillymon under a
    // host) gains ＜Security Attack +1＞ for the turn.
    #[test]
    fn opponent_suspend_grants_security_attack() {
        let reg = Registry::new(vec![&CARD, &SUSPENDER, &HOST, &OPPMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["EX1-039", "T-HOST"])); // carrier
        g.players[0].battle.push(inst(3, &["T-SUSP"])); // our activator
        g.players[1].battle.push(inst(10, &["T-OPP"])); // opponent's Digimon (gets suspended)
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 3 }), StepResult::Idle);
        assert!(crate::has_keyword(
            e.committed(),
            &reg,
            1,
            Property::SecurityAttack(1)
        ));
    }

    // Suspending YOUR OWN Digimon does not trigger (scope is the opponent's Digimon).
    #[test]
    fn own_suspend_grants_nothing() {
        let reg = Registry::new(vec![&CARD, &SUSPENDER, &HOST, &OPPMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["EX1-039", "T-HOST"]));
        g.players[0].battle.push(inst(3, &["T-SUSP"]));
        // The suspender targets iid 10, but here iid 10 is OUR own Digimon.
        g.players[0].battle.push(inst(10, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 3 }), StepResult::Idle);
        assert!(!crate::has_keyword(
            e.committed(),
            &reg,
            1,
            Property::SecurityAttack(1)
        ));
    }
}
