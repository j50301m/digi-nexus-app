//! BT6-008 Shoutmon（シャウトモン） — Red Digimon, Lv.3, DP 2000, play cost 3, Rookie, [Mini Dragon], Data.
//! Digivolve: Red Lv.2: Cost 0.
//! Effect: (none)
//! Inherited: [When Attacking][Once Per Turn] If this Digimon has ＜Blitz＞, trigger ＜Draw 1＞. (Draw
//!            1 card from your deck.)
//! Security: (none)
//!
//! References: Q1404.

use crate::cards::prelude::*;

fn when_attacking_if_blitz(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if ctx.has_keyword(&me, Property::Blitz) {
        Ok(Outcome::Sequence(vec![Op::Draw {
            player: ctx.controller,
            n: 1,
        }]))
    } else {
        Ok(Outcome::Nothing)
    }
}

pub static CARD: CardDef = CardDef {
    number: "BT6-008",
    name: "シャウトモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(2),
        cost: 0,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::MINI_DRAGON],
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
            "[When Attacking][Once Per Turn] If this Digimon has ＜Blitz＞, trigger ＜Draw 1＞. (Draw 1 card from your deck.)",
            "【アタック時】［ターンに1回］このデジモンが≪進撃≫を持つとき、≪1ドロー≫（自分のデッキからカードを1枚引く）。",
            "【攻擊時】［每回合1次］此數碼寶貝持有《進擊》時，《1抽》（從我方的卡組中抽取1張卡片）。",
            "【攻击时】[每回合1次]当此数码宝贝拥有《进击》效果时，《抽1张卡》（从我方的卡组上方抽取1张卡牌）。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| when_attacking_if_blitz(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.4 red top that carries Shoutmon and itself prints ＜Blitz＞.
    static BLITZ_TOP: CardDef = CardDef {
        number: "T-BLITZ",
        name: "Blitzmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        properties: &[Property::Blitz],
        ..CardDef::EMPTY
    };
    static PLAIN_TOP: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static VICT: CardDef = CardDef {
        number: "T-VICT",
        name: "Victimon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    #[test]
    fn draws_when_carrier_has_blitz() {
        let reg = Registry::new(vec![&CARD, &BLITZ_TOP, &VICT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        // attacker (5000, has Blitz) over Shoutmon; the opponent has memory so a Blitz attack is
        // legal even though it doesn't matter for the test (we attack a Digimon).
        g.players[0]
            .battle
            .push(stack_of(1, &["BT6-008", "T-BLITZ"], false));
        g.players[0].deck = vec!["T-VICT".into(), "T-VICT".into()];
        g.players[1].battle.push(stack_of(10, &["T-VICT"], true));
        let before = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(10),
            }),
            StepResult::Idle
        );
        assert_eq!(e.committed().players[0].hand.len(), before + 1);
    }

    #[test]
    fn no_draw_without_blitz() {
        let reg = Registry::new(vec![&CARD, &PLAIN_TOP, &VICT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0]
            .battle
            .push(stack_of(1, &["BT6-008", "T-PLN"], false));
        g.players[0].deck = vec!["T-VICT".into(), "T-VICT".into()];
        g.players[1].battle.push(stack_of(10, &["T-VICT"], true));
        let before = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(10),
            }),
            StepResult::Idle
        );
        assert_eq!(
            e.committed().players[0].hand.len(),
            before,
            "no ＜Blitz＞ ⇒ no draw"
        );
    }
}
