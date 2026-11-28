//! BT1-003 Upamon（ウパモン） — Blue Digi-Egg, Lv.2, In-Training, [Amphibian].
//! Effect: (none)
//! Inherited: [When Attacking][Once Per Turn] If your opponent has a Digimon with no
//!            digivolution cards in play, trigger ＜Draw 1＞ (Draw 1 card from your deck).
//! Security: (none)
//!
//! Inherited `[When Attacking][Once Per Turn]` (live while Upamon is a digivolution card under
//! the attacker). The condition reads the OPPONENT's board for a Digimon with no digivolution
//! cards (`Filter::opponent_digimon().max_digivolution_cards(0)`); on a match, ＜Draw 1＞ for the
//! controller. `once_per_turn: true` — the §15-14-1 OPT key is only spent on an actual
//! `Outcome::Sequence` activation, so an attack with no qualifying opponent Digimon doesn't burn it.

use crate::cards::prelude::*;

fn when_attacking_draw(ctx: &Ctx) -> RunResult {
    if ctx
        .all_digimons(Filter::opponent_digimon().max_digivolution_cards(0))
        .is_empty()
    {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT1-003",
    name: "ウパモン",
    card_type: CardType::DigiEgg,
    form: Form::InTraining,
    colors: &[Color::Blue],
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::AMPHIBIAN],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[When Attacking][Once Per Turn]",
            "【アタック時】［ターンに1回］",
            "【攻擊時】［每回合1次］",
            "【攻击时】［每回合1次］",
        )),
        text: PromptText::new(
            "[When Attacking][Once Per Turn] If your opponent has a Digimon with no digivolution cards in play, trigger ＜Draw 1＞ (Draw 1 card from your deck).",
            "【アタック時】［ターンに1回］進化元を持たない相手のデジモンがいるとき、≪1ドロー≫（自分のデッキからカードを1枚引く）。",
            "【攻擊時】［每回合1次］場上存在對方未持有進化元的數碼寶貝時，《1抽》（從我方的卡組中抽取1張卡片）。",
            "【攻击时】［每回合1次］当对方场上存在没有进化源的数码宝贝时，《抽1张卡》（从我方的卡组上方抽取1张卡牌）。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| when_attacking_draw(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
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
    fn draws_when_opponent_has_a_bare_digimon() {
        let reg = Registry::new(vec![&CARD, &TOP, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0]
            .battle
            .push(stack_of(1, &["BT1-003", "T-TOP"], false));
        g.players[1].battle.push(stack_of(10, &["T-FOE"], false)); // no digivolution cards
        g.players[1].security = vec!["T-FOE".into()]; // attack on the player resolves cleanly
        g.players[0].deck = vec!["T-FOE".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::Idle
        );
        assert_eq!(e.committed().players[0].hand.len(), 1); // drew 1
    }

    #[test]
    fn no_draw_when_opponent_digimon_has_digivolution_cards() {
        let reg = Registry::new(vec![&CARD, &TOP, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0]
            .battle
            .push(stack_of(1, &["BT1-003", "T-TOP"], false));
        g.players[1]
            .battle
            .push(stack_of(10, &["T-FOE", "T-FOE"], false)); // 1 digivolution card
        g.players[1].security = vec!["T-FOE".into()];
        g.players[0].deck = vec!["T-FOE".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::Idle
        );
        assert_eq!(e.committed().players[0].hand.len(), 0); // no qualifying opponent Digimon
    }
}
