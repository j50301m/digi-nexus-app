//! ST14-05 Porcupamon（ポキュパモン） — Purple Digimon, Lv.4, DP 4000, play cost 4, Champion, [Puppet], Virus.
//! Digivolve: cost 2 from a Lv.3 Purple.
//! Effect: ＜Blocker＞ (When an opponent's Digimon attacks, you may suspend this Digimon to force
//!         the opponent to attack it instead.)
//!         [On Play] Trash the top 2 cards of your deck.
//! Inherited: (none)
//! Security: (none)
//!
//! `<Blocker>` is a printed `Property`; the `[On Play]` mill fires the M1 deck-trash triggers.

use crate::cards::prelude::*;

fn on_play(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::TrashTopDeck {
        player: ctx.controller,
        n: 2,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "ST14-05",
    name: "ポキュパモン",
    card_type: CardType::Digimon,
    form: Form::Champion,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(3),
        cost: 2,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::PUPPET],
    properties: &[Property::Blocker],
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
            "[On Play] Trash the top 2 cards of your deck.",
            "【登場時】自分のデッキの上から2枚破棄する。",
            "【登場時】從我方卡組最上面廢除2張卡片。",
            "【登场时】丢弃我方卡组最上方的2张卡牌。",
        ),
    }],
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_play(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn on_play_trashes_2_and_has_blocker() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 6;
        g.players[0].hand = vec!["ST14-05".into()];
        g.players[0].deck = vec!["X1".into(), "X2".into(), "X3".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(c.players[0].trash.len(), 2);
        let iid = c.players[0].battle[0].iid;
        assert!(crate::has_keyword(c, &reg, iid, Property::Blocker));
    }
}
