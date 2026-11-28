//! BT1-046 Kudamon（クダモン） — Yellow Lv.3 Digimon, DP 1000, play cost 3, Rookie, [Holy Beast], Vaccine.
//! Digivolve: cost 0 from a Lv.2 Yellow.
//! Effect: [When Attacking] If you have 4 or less cards in your hand, trigger ＜Draw 1＞ (Draw 1
//!         card from your deck).
//! Inherited: (none)
//! Security: (none)
//!
//! Printed `[When Attacking]` (`ActiveAt::Top`): gate on the controller's hand size ≤ 4, then
//! ＜Draw 1＞ (`Op::Draw { n: 1 }`). No pick.

use crate::cards::prelude::*;

fn when_attacking_draw(ctx: &Ctx) -> RunResult {
    if ctx.game.hand_len(ctx.controller) > 4 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT1-046",
    name: "クダモン",
    card_type: CardType::Digimon,
    form: Form::Rookie,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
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
    traits: &[crate::TypeTrait::HOLY_BEAST],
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
            "[When Attacking] If you have 4 or less cards in your hand, trigger ＜Draw 1＞ (Draw 1 card from your deck).",
            "【アタック時】自分の手札が4枚以下のとき、≪1ドロー≫（自分のデッキからカードを1枚引く）。",
            "【攻擊時】我方手牌4張以下時，《1抽》（從我方的卡組中抽取1張卡片）。",
            "【攻击时】当我方的手牌不多于4张时，《抽1张卡》（从我方的卡组上方抽取1张卡牌）。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_attacking_draw(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    #[test]
    fn draws_when_hand_is_4_or_less() {
        let reg = Registry::new(vec![&CARD, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 3;
        g.players[0].battle.push(stack_of(1, &["BT1-046"], false)); // attacker, unsuspended
        g.players[0].hand = vec!["F-A".into(), "F-B".into()]; // 2 cards ≤ 4
        g.players[0].deck = vec!["F-DRAW".into()];
        let mut foe = stack_of(2, &["T-FOE"], true);
        foe.suspended = true;
        g.players[1].battle.push(foe);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(2)
            }),
            StepResult::Idle
        );
        assert_eq!(e.committed().players[0].deck.len(), 0); // drew 1
    }

    #[test]
    fn no_draw_when_hand_is_5_or_more() {
        let reg = Registry::new(vec![&CARD, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 3;
        g.players[0].battle.push(stack_of(1, &["BT1-046"], false));
        g.players[0].hand = vec![
            "F-A".into(),
            "F-B".into(),
            "F-C".into(),
            "F-D".into(),
            "F-E".into(),
        ]; // 5 > 4
        g.players[0].deck = vec!["F-DRAW".into()];
        let mut foe = stack_of(2, &["T-FOE"], true);
        foe.suspended = true;
        g.players[1].battle.push(foe);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(2)
            }),
            StepResult::Idle
        );
        assert_eq!(e.committed().players[0].deck.len(), 1); // no draw
    }
}
