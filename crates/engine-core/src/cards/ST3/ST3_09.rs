//! ST3-09 Angewomon（エンジェウーモン） — Yellow Digimon, Lv.5, DP 7000, play cost 6, Ultimate, [Archangel].
//! Digivolve: cost 3 from a Lv.4 Yellow.
//! Effect: [When Digivolving] When you have 3 security cards or less, trigger
//!         <Recovery +1 (Deck)>. (Place the top card of your deck on top of your security
//!         stack.)
//! Inherited: (none)
//! Security: (none)
//!
//! [When Digivolving] with a security-count condition read at trigger time; the
//! <Recovery +1 (Deck)> is `Op::ToSecurityFromDeck { n: 1 }` (§16-6).

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "ST3-09",
    name: "エンジェウーモン",
    card_type: CardType::Digimon,
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    colors: &[Color::Yellow],
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(6),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(4),
        cost: 3,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::ARCHANGEL],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Digivolving]",
            "【進化時】",
            "【進化時】",
            "【进化时】",
        )),
        text: PromptText::new(
            "[When Digivolving] When you have 3 security cards or less, trigger ＜Recovery +1 (Deck)＞. (Place the top card of your deck on top of your security stack.)",
            "【進化時】自分のセキュリティが3枚以下のとき、≪リカバリー+1《デッキ》≫（自分のデッキの上からカードを1枚セキュリティの上に置く）。",
            "【進化時】我方的安全區卡片在3張以下時，≪復活+1《卡組》≫（從我方卡組最上面取1張卡片放在安全區上）。",
            "【进化时】当我方持有的安防卡牌不多于3张时，《恢复+1〈卡组〉》（将我方卡组最上方的1张卡牌置于安防区最上方）。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                if ctx.game.security_len(ctx.controller) <= 3 {
                    Ok(Outcome::Sequence(vec![Op::ToSecurityFromDeck {
                        player: ctx.controller,
                        n: 1,
                    }]))
                } else {
                    Ok(Outcome::Nothing)
                }
            },
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BASE: CardDef = CardDef {
        number: "T-Y4",
        name: "Yellow4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn setup(security: usize) -> (Registry, Game) {
        let reg = Registry::new(vec![&CARD, &BASE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5; // cost 3 paid, stay on p0's side
        g.players[0].battle.push(stack_of(1, &["T-Y4"]));
        g.players[0].hand = vec!["ST3-09".into()];
        // §8-1-3 digivolving draws 1 first, so seed 2: one for the draw, one for recovery.
        g.players[0].deck = vec!["T-Y4".into(), "T-Y4".into()];
        g.players[0].security = vec!["T-Y4".into(); security];
        (reg, g)
    }

    #[test]
    fn recovers_one_when_three_or_fewer_security() {
        let (reg, g) = setup(2); // 2 ≤ 3 → recover
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::Idle
        );
        assert_eq!(e.committed().players[0].security.len(), 3); // 2 + 1 recovered
        assert_eq!(e.committed().players[0].deck.len(), 0); // 2 - 1 (digivolve draw) - 1 (recover)
    }

    #[test]
    fn no_recovery_when_more_than_three_security() {
        let (reg, g) = setup(4); // 4 > 3 → no recovery
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::Idle
        );
        assert_eq!(e.committed().players[0].security.len(), 4); // no recovery (4 > 3)
        assert_eq!(e.committed().players[0].deck.len(), 1); // 2 - 1 (digivolve draw); no recover
    }
}
