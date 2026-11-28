//! BT23-020 Seadramon（シードラモン） — Digimon / Blue·Purple / Lv.4 / DP 5000 / play 5 / Champion / Data /
//!   [Aquatic][Hudie][CS].
//! Digivolve: Blue·Purple Lv.3: Cost 3 (§4-24 two single-colour OR lines).
//!   [Special Digivolution Condition] [Digivolve] Lv.3 w/[CS] trait: Cost 2.
//! [Effect]
//!   ＜Alliance＞
//!   [All Turns] [Once Per Turn] When this Digimon suspends, ＜Draw 1＞.
//! [Security] (none)
//! Q&A: (no official Q&A)
//!
//! References: §16-24.

use crate::cards::prelude::*;

/// `[All Turns][OPT]`: when THIS Digimon suspends, ＜Draw 1＞.
fn draw_when_self_suspends(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Event::Suspended { members } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if !members.iter().any(|m| m.iid == me) {
        return Ok(Outcome::Nothing); // "this Digimon"
    }
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT23-020",
    name: "シードラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue, Color::Purple],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.3 w/[CS] trait: Cost 2.
        DigivolveReq {
            level: Some(3),
            cost: 2,
            traits: &["CS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::AQUATIC,
        crate::TypeTrait::HUDIE,
        crate::TypeTrait::CS,
    ],
    properties: &[Property::Alliance],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[All Turns] [Once Per Turn]",
            "【お互いのターン】[ターンに1回]",
            "【雙方回合】［每回合1次］",
            "【双方的回合】[每回合1次]",
        )),
        text: PromptText::new(
            "[All Turns] [Once Per Turn] When this Digimon suspends, ＜Draw 1＞.",
            "【お互いのターン】[ターンに1回]このデジモンがレストしたとき、≪1ドロー≫。",
            "【雙方回合】［每回合1次］此數碼寶貝休息時，《1抽》。",
            "【双方的回合】[每回合1次]当此数码宝贝转换为休息状态时，《抽1张卡》。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenSuspended,
        EffectBox {
            turn: TurnScope::Always,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| draw_when_self_suspends(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SEC: CardDef = CardDef {
        number: "T-SEC",
        name: "Secmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn data_lines() {
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "dual-colour = OR lines"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Blue] && r.level == Some(3) && r.cost == 3)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Purple] && r.level == Some(3) && r.cost == 3)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["CS"] && r.level == Some(3) && r.cost == 2)
        );
        assert!(CARD.properties.contains(&Property::Alliance));
        assert!(
            CARD.traits
                .iter()
                .copied()
                .map(crate::TypeTrait::as_str)
                .collect::<Vec<_>>()
                .contains(&"フーディエ")
        );
    }

    // The attack-declaration suspend of Seadramon itself triggers ＜Draw 1＞.
    #[test]
    fn attack_suspend_draws_one() {
        let reg = Registry::new(vec![&CARD, &SEC, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT23-020"]));
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].security = vec!["T-SEC".into()]; // a weak security Digimon — Seadramon survives
        let hand_before = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = if matches!(
                e.decision().unwrap().kind,
                DecisionKind::ChoosePendingEffect { .. }
            ) {
                e.answer_choice(Answer::Number(0))
            } else {
                e.answer_choice(Answer::Bool(false))
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "Seadramon suspended by the attack declaration"
        );
        assert_eq!(
            c.players[0].hand.len(),
            hand_before + 1,
            "＜Draw 1＞ fired on the suspend"
        );
    }

    // Another Digimon suspending does NOT trigger the box ("this Digimon").
    #[test]
    fn other_digimon_suspend_does_not_draw() {
        let reg = Registry::new(vec![&CARD, &SEC, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT23-020"]));
        g.players[0].battle.push(inst(2, &["T-FILL"]));
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].security = vec!["T-SEC".into()];
        let hand_before = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert_eq!(
            c.players[0].hand.len(),
            hand_before,
            "no draw — Seadramon itself didn't suspend"
        );
    }
}
