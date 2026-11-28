//! BT5-043 Jijimon（ジジモン） — Yellow Digimon, Lv.6, DP 10000, play cost 10, Mega, [Ancient], Vaccine.
//! Digivolve: Yellow Lv.5: Cost 2.
//! Effect: [On Deletion] Trigger ＜Recovery +1 (Deck)＞. (Place the top card of your deck on top of
//!         your security stack.)
//! Inherited: (none)
//! Security: (none)
//!
//! [On Deletion]: ＜Recovery +1 (Deck)＞ = `Op::ToSecurityFromDeck { self, n: 1 }` (deck top →
//! security top). No pick.

use crate::cards::prelude::*;

fn on_deletion(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::ToSecurityFromDeck {
        player: ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT5-043",
    name: "ジジモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(10000),
    play_cost: CardNumber::new(10),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(5),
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
    traits: &[crate::TypeTrait::ANCIENT],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Deletion]",
            "【消滅時】",
            "【消滅時】",
            "【消灭时】",
        )),
        text: PromptText::new(
            "[On Deletion] Trigger ＜Recovery +1 (Deck)＞. (Place the top card of your deck on top of your security stack.)",
            "【消滅時】≪リカバリー+1《デッキ》≫（自分のデッキの上からカードを1枚セキュリティの上に置く）",
            "【消滅時】《復活+1《卡組》》（從我方卡組最上面取1張卡片放在安全區上）",
            "【消灭时】《恢复+1〈卡组〉》（将我方卡组最上方的1张卡牌置于安防区最上方）",
        ),
    }],
    effects: &[Effect::new(
        When::OnDeletion,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_deletion(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    #[test]
    fn on_deletion_recovers_one() {
        static DECKCARD: CardDef = CardDef {
            number: "T-DK",
            name: "Deckmon",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        static SUICIDE: CardDef = CardDef {
            number: "T-SUI",
            name: "Suimon",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            play_cost: CardNumber::new(3),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                            iid: ctx.game.test_reference(1),
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &DECKCARD, &SUICIDE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0].battle.push(on_field(1, "BT5-043")); // gets deleted
        g.players[0].battle.push(on_field(2, "T-SUI"));
        g.players[0].deck = vec!["T-DK".into(); 3];
        g.players[1].deck = vec!["T-DK".into(); 3];
        let sec_before = g.players[0].security.len();
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 2 }), StepResult::Idle);
        assert_eq!(
            e.committed().players[0].security.len(),
            sec_before + 1,
            "＜Recovery +1＞ added 1 card to the security stack"
        );
    }
}
