//! EX1-010 Phoenixmon（ホウオウモン） — Red Lv.6 Digimon, DP 11000, play cost 12, Mega, [Holy Beast], Vaccine.
//! Digivolve: cost 3 from a Lv.5 Red.
//! Effect: ＜Security Attack +1＞ (This Digimon checks +1 additional security cards.)
//!         [When Attacking] When this Digimon attacks a player, ＜Draw 2＞. (Draw 2 cards from your
//!         deck.)
//! Inherited: (none)
//! Security: (none)
//!
//! References: Q3200, §11-2.

use crate::cards::prelude::*;

fn when_attacking_draw_two(ctx: &Ctx) -> RunResult {
    let Event::Attacking {
        target: AttackTarget::Player,
        ..
    } = ctx.event.clone()
    else {
        return Ok(Outcome::Nothing); // only an attack DECLARED at a player
    };
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 2,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX1-010",
    name: "ホウオウモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(5),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::HOLY_BEAST],
    properties: &[Property::SecurityAttack(1)],
    effect_texts: &[EffectText {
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
            "[When Attacking] When this Digimon attacks a player, ＜Draw 2＞. (Draw 2 cards from your deck.)",
            "【アタック時】プレイヤーにアタックしたとき、≪2ドロー≫(自分のデッキからカードを2枚引く)。",
            "【攻擊時】攻擊玩家時，《2抽》（從我方的卡組中抽取2張卡片）。",
            "【攻击时】当攻击玩家时，《抽2张卡》（从我方的卡组上方抽取2张卡牌）。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_attacking_draw_two(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BASE: CardDef = CardDef {
        number: "T-R5",
        name: "Red5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPT: CardDef = CardDef {
        number: "T-OPT",
        name: "Optmon",
        card_type: CardType::Option,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    #[test]
    fn has_printed_security_attack_plus_one() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.players[0].battle.push(inst(1, &["EX1-010"], false));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::SecurityAttack(1)),
            "printed ＜Sec A.+1＞"
        );
    }

    // [When Attacking] on a player → ＜Draw 2＞.
    #[test]
    fn when_attacking_player_draws_two() {
        let reg = Registry::new(vec![&CARD, &BASE, &OPT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.players[0]
            .battle
            .push(inst(1, &["T-R5", "EX1-010"], false)); // attacker
        g.players[0].deck = vec!["F-A".into(), "F-B".into(), "F-C".into()];
        // A single non-Digimon security so the ＜Sec A.+1＞ check doesn't end the game mid-test.
        g.players[1].security = vec!["T-OPT".into(), "T-OPT".into()];
        let before = g.players[0].deck.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(
            e.committed().players[0].deck.len(),
            before - 2,
            "＜Draw 2＞ off the attack"
        );
    }

    // Attack on a DIGIMON (not a player) → no draw.
    #[test]
    fn when_attacking_digimon_no_draw() {
        let reg = Registry::new(vec![&CARD, &BASE, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.players[0]
            .battle
            .push(inst(1, &["T-R5", "EX1-010"], false));
        g.players[0].deck = vec!["F-A".into(), "F-B".into(), "F-C".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"], true)); // suspended battle target
        let before = g.players[0].deck.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(
            e.committed().players[0].deck.len(),
            before,
            "no draw on a Digimon attack"
        );
    }
}
