//! BT4-020 ShineGreymon（シャイングレイモン） — Red Digimon, Lv.6, DP 11000, play cost 12, Mega, [Light Dragon], Vaccine.
//! Digivolve: Red/Yellow Lv.5: Cost 3.
//! Effect: [Your Turn] When one of your red or yellow Tamers is suspended, this Digimon gains
//!         ＜Security Attack +1＞ (This Digimon checks 1 additional security card) for the turn.
//! Inherited: (none)
//! Security: (none)
//!
//! References: Q1176, Q1177, §4-13.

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
    if !members.iter().any(|m| {
        m.owner == ctx.controller
            && m.facts.is_tamer
            && (m.facts.colors.contains(&Color::Red) || m.facts.colors.contains(&Color::Yellow))
    }) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GrantKeyword {
        targets: vec![me],
        keyword: Kw::SecurityAttack(1),
        duration: Duration::ThisTurn,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT4-020",
    name: "シャイングレイモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 3,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 3,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
    ],
    traits: &[crate::TypeTrait::LIGHT_DRAGON],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[Your Turn]",
            "【自分のターン】",
            "【我方回合】",
            "【我方的回合】",
        )),
        text: PromptText::new(
            "[Your Turn] When one of your red or yellow Tamers is suspended, this Digimon gains ＜Security Attack +1＞ (This Digimon checks 1 additional security card) for the turn.",
            "【自分のターン】赤か黄の自分のテイマーがレストしたとき、このターンの間、このデジモンは≪セキュリティアタック+1≫（このデジモンがチェックするセキュリティの枚数+1）を得る。",
            "【我方回合】我方紅色或黃色馴獸師休息時，在這個回合，此數碼寶貝獲得《安全區攻擊+1》（此數碼寶貝進行確認安全區的張數+1）。",
            "【我方的回合】当我方的红色或黄色驯兽师转换为休息状态时，本回合中，此数码宝贝获得《安防攻击+1》（此数码宝贝判定安防卡牌的张数+1）效果。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenSuspended,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| react(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Main] helper card that suspends iid 2 — drives the real `Event::Suspended` broadcast
    // so ShineGreymon's reactor fires through the engine.
    static SUSPENDER: CardDef = CardDef {
        number: "T-SUSP",
        name: "Suspendermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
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
                        iid: _ctx.game.test_reference(2),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static RED_TAMER: CardDef = CardDef {
        number: "T-RTMR",
        name: "Redtamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static BLUE_TAMER: CardDef = CardDef {
        number: "T-BTMR",
        name: "Bluetamer",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn red_tamer_suspend_grants_security_attack() {
        let reg = Registry::new(vec![&CARD, &SUSPENDER, &RED_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0].battle.push(inst(1, &["BT4-020"]));
        g.players[0].battle.push(inst(2, &["T-RTMR"]));
        g.players[0].battle.push(inst(3, &["T-SUSP"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 3 }), StepResult::Idle);
        // ShineGreymon (iid 1) gained ＜Security Attack +1＞ for the turn.
        assert!(crate::has_keyword(
            e.committed(),
            &reg,
            1,
            Property::SecurityAttack(1)
        ));
    }

    // Regression: "one of your red or yellow Tamers" is the Tamer's CURRENT colour. A
    // printed-blue Tamer an effect made yellow (§2-2 gained colour, Q1728) IS a yellow Tamer —
    // the grant fires. (The printed read answered "blue" and granted nothing.)
    #[test]
    fn suspending_a_tamer_that_is_yellow_only_by_effect_grants_security_attack() {
        let reg = Registry::new(vec![&CARD, &SUSPENDER, &BLUE_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0].battle.push(inst(1, &["BT4-020"]));
        let mut tamer = inst(2, &["T-BTMR"]); // printed BLUE
        tamer.buffs_mut().push(Buff::rule(
            BuffKind::AddColor(Color::Yellow),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(tamer);
        g.players[0].battle.push(inst(3, &["T-SUSP"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::ActivateMain { iid: 3 }, &[]);
        assert!(
            crate::has_keyword(e.committed(), &reg, 1, Property::SecurityAttack(1)),
            "the Tamer is yellow NOW, so ＜Security Attack +1＞ was granted"
        );
    }

    #[test]
    fn blue_tamer_suspend_grants_nothing() {
        let reg = Registry::new(vec![&CARD, &SUSPENDER, &BLUE_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0].battle.push(inst(1, &["BT4-020"]));
        g.players[0].battle.push(inst(2, &["T-BTMR"]));
        g.players[0].battle.push(inst(3, &["T-SUSP"]));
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
