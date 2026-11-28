//! EX2-001 Gigimon（ギギモン） — Red Digi-Egg, Lv.2, In-Training, [Lesser].
//! Digivolve: (Digi-Egg — none)
//! Effect: (none)
//! Inherited: [When Attacking][Once Per Turn] If this Digimon has [Guilmon], [Growlmon], or
//!            [Gallantmon] in its name, ＜Draw 1＞. (Draw 1 card from your deck.)
//! Security: (none)
//!
//! References: §2-3-1-3.

use crate::cards::prelude::*;

fn inherited_when_attacking_draw(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "has [Guilmon], [Growlmon], or [Gallantmon] in its name" — carrier's effective name.
    let named = [
        &crate::card_query::catalog::ex2_001::NAME_CONTAINS_1,
        &crate::card_query::catalog::ex2_001::NAME_CONTAINS_2,
        &crate::card_query::catalog::ex2_001::NAME_CONTAINS_3,
    ]
    .iter()
    .any(|n| ctx.matches_name(&me, n));
    if !named {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX2-001",
    name: "ギギモン",
    card_type: CardType::DigiEgg,
    form: Form::InTraining,
    colors: &[Color::Red],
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
            "[When Attacking][Once Per Turn] If this Digimon has [Guilmon], [Growlmon], or [Gallantmon] in its name, ＜Draw 1＞. (Draw 1 card from your deck.)",
            "【アタック時】［ターンに1回］このデジモンが名称に「ギルモン」か「グラウモン」か「デュークモン」を含むとき、≪1ドロー≫（自分のデッキからカードを1枚引く）。",
            "【攻擊時】［每回合1次］此數碼寶貝在名稱包含「基爾獸」或「古拉獸」或「紅蓮騎士獸」時，《1抽》（從我方的卡組中抽取1張卡片）。",
            "【攻击时】[每回合1次]当此数码宝贝的名称中包含“基尔兽”或“古拉兽”或“公爵兽”时，《抽1张卡》（从我方的卡组上方抽取1张卡牌）。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| inherited_when_attacking_draw(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Guilmon]-named Lv.3 carrier sitting over Gigimon (so Gigimon's inherited box is live and
    // the name gate matches).
    static GUILMON: CardDef = CardDef {
        number: "T-GUIL",
        name: "ギルモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A non-matching Lv.3 carrier — the name gate fails, no draw.
    static OTHER: CardDef = CardDef {
        number: "T-OTHR",
        name: "Othermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static DRAWN: CardDef = CardDef {
        number: "T-DRAW",
        name: "Drawmon",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &GUILMON, &OTHER, &DRAWN])
    }

    #[test]
    fn attacking_with_named_carrier_draws_one() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        // tail = top: Gigimon UNDER T-GUIL → its inherited [When Attacking] box is live, name matches.
        g.players[0]
            .battle
            .push(stack_of(1, &["EX2-001", "T-GUIL"]));
        g.players[0].deck = vec!["T-DRAW".into()];
        g.players[1].security = vec!["T-DRAW".into()]; // so attacking the player doesn't end the game
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(c.players[0].hand.iter().any(|x| x == "T-DRAW"), "drew 1");
        assert!(c.players[0].deck.is_empty());
    }

    #[test]
    fn attacking_with_unnamed_carrier_does_not_draw() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0]
            .battle
            .push(stack_of(1, &["EX2-001", "T-OTHR"]));
        g.players[0].deck = vec!["T-DRAW".into()];
        g.players[1].security = vec!["T-DRAW".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(c.players[0].deck.len(), 1, "no draw — name gate failed");
        assert!(c.players[0].hand.is_empty());
    }
}
