//! ST16-01 Tsunomon（ツノモン） — Purple Digi-Egg, Lv.2, In-Training, [Lesser].
//! Digivolve: (Digi-Egg — none)
//! Effect: (none)
//! Inherited: [When Attacking] If you have 6 or fewer cards in your hand, ＜Draw 1＞. (Draw 1 card
//!            from your deck.)
//! Security: (none)
//!
//! The whole card is one inherited `[When Attacking]` box. It fires from the inherited (under-top)
//! position when the carrier attacks: gated on the carrier-controller's hand being ≤ 6, then
//! ＜Draw 1＞ (`Op::Draw { n: 1 }`). No player choice. Hand size is read on the pre-effect snapshot
//! (§15: the condition checks the state before the draw).

use crate::cards::prelude::*;

fn inherited_when_attacking_draw(ctx: &Ctx) -> RunResult {
    if ctx.game.hand_len(ctx.controller) <= 6 {
        Ok(Outcome::Sequence(vec![Op::Draw {
            player: ctx.controller,
            n: 1,
        }]))
    } else {
        Ok(Outcome::Nothing)
    }
}

pub static CARD: CardDef = CardDef {
    number: "ST16-01",
    name: "ツノモン",
    card_type: CardType::DigiEgg,
    form: Form::InTraining,
    colors: &[Color::Purple],
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::LESSER],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[When Attacking]",
            "【アタック時】",
            "【攻擊時】",
            "【攻击时】",
        )),
        text: PromptText::new(
            "[When Attacking] If you have 6 or fewer cards in your hand, ＜Draw 1＞. (Draw 1 card from your deck.)",
            "【アタック時】自分の手札が6枚以下なら、≪1ドロー≫（自分のデッキからカードを1枚引く）。",
            "【攻擊時】若我方手牌6張以下時，《1抽》（從我方的卡組中抽取1張卡片）。",
            "【攻击时】若我方持有的手牌不多于6张，则《抽1张卡》（从我方的卡组上方抽取1张卡牌）。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| inherited_when_attacking_draw(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A plain Lv.3 carrier sitting over Tsunomon (so Tsunomon's inherited box is live).
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Option,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };
    static DRAWN: CardDef = CardDef {
        number: "T-DRAW",
        name: "Drawmon",
        card_type: CardType::Option,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &HOST, &FILLER, &DRAWN])
    }

    #[test]
    fn attacking_with_six_or_fewer_hand_cards_draws_one() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        // stack tail = top: Tsunomon UNDER T-HOST → its inherited [When Attacking] box is live.
        g.players[0]
            .battle
            .push(stack_of(1, &["ST16-01", "T-HOST"]));
        g.players[0].hand = vec!["T-FILL".into()]; // 1 card ≤ 6 → draw fires
        g.players[0].deck = vec!["T-DRAW".into()];
        g.players[1].security = vec!["T-FILL".into()]; // so attacking the player doesn't end it
        let before = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(c.players[0].hand.len(), before + 1, "drew 1");
        assert!(c.players[0].hand.iter().any(|x| x == "T-DRAW"));
        assert!(c.players[0].deck.is_empty());
    }

    #[test]
    fn attacking_with_more_than_six_hand_cards_does_not_draw() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0]
            .battle
            .push(stack_of(1, &["ST16-01", "T-HOST"]));
        // 7 cards in hand (> 6) → the condition fails, no draw.
        g.players[0].hand = vec![
            "T-FILL".into(),
            "T-FILL".into(),
            "T-FILL".into(),
            "T-FILL".into(),
            "T-FILL".into(),
            "T-FILL".into(),
            "T-FILL".into(),
        ];
        g.players[0].deck = vec!["T-DRAW".into()];
        g.players[1].security = vec!["T-FILL".into()];
        let before = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(c.players[0].hand.len(), before, "no draw with > 6 in hand");
        assert_eq!(c.players[0].deck.len(), 1, "deck untouched");
    }
}
