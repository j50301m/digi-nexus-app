//! BT1-029 Gabumon（ガブモン） — Blue Lv.3 Digimon, DP 1000, play cost 3, Rookie, [Reptile], Data.
//! Digivolve: cost 0 from a Lv.2 Blue.
//! Effect: [On Play] Trigger ＜Draw 1＞. (Draw 1 card from your deck.)
//! Inherited: (none)
//! Security: (none)
//!
//! Printed `[On Play]` (`ActiveAt::Top`): ＜Draw 1＞ for the controller (`Op::Draw { n: 1 }`).
//! No pick → no `PromptText`.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT1-029",
    name: "ガブモン",
    card_type: CardType::Digimon,
    form: Form::Rookie,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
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
    traits: &[crate::TypeTrait::REPTILE],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play]",
            "【登場時】",
            "【登場時】",
            "【登场时】",
        )),
        text: PromptText::new(
            "[On Play] Trigger ＜Draw 1＞. (Draw 1 card from your deck.)",
            "【登場時】≪1ドロー≫（自分のデッキからカードを1枚引く）",
            "【登場時】《1抽》（從我方的卡組中抽取1張卡片）。",
            "【登场时】《抽1张卡》（从我方的卡组上方抽取1张卡牌）",
        ),
    }],
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(Outcome::Sequence(vec![Op::Draw {
                    player: ctx.controller,
                    n: 1,
                }]))
            },
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn on_play_draws_one() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5; // headroom so playing doesn't pass the turn mid-test
        g.players[0].hand = vec!["BT1-029".into()];
        g.players[0].deck = vec!["F-A".into(), "F-B".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        let c = e.committed();
        // Drew 1: deck 2 → 1 (top "F-B" pulled into hand).
        assert_eq!(c.players[0].deck.len(), 1);
        assert!(c.players[0].hand.iter().any(|x| x == "F-B"));
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["BT1-029".to_string()])
        );
    }
}
