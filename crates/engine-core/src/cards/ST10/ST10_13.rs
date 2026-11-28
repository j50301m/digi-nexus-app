//! ST10-13 Junomon（ユノモン） — Purple Digimon, Lv.6, DP 11000, play cost 11, Mega, [Shaman]/[Olympos XII],
//! Virus.
//! Digivolve: 3 from a Lv.5 Purple OR Yellow.
//! Effect: ＜Retaliation＞ (When this Digimon is deleted after losing a battle, delete the Digimon
//!         it was battling.)
//!         [When Digivolving] Trash the top 3 cards of your deck. Then, return 1 Digimon card from
//!         your trash to your hand.
//! Inherited: (none)
//! Security: (none)
//!
//! ＜Retaliation＞ is the fixed §16-13 icon (`Property::Retaliation`). `[When Digivolving]` uses the
//! shared `trash_top_then_return_from_trash` body — the returned Digimon may be one of the 3 just
//! milled (those are in the trash by the time you return).

use crate::cards::prelude::*;

fn is_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
}

fn when_digivolving(ctx: &Ctx) -> RunResult {
    trash_top_then_return_from_trash(ctx, 3, is_digimon)
}

pub static CARD: CardDef = CardDef {
    number: "ST10-13",
    name: "ユノモン",
    card_type: CardType::Digimon,
    form: Form::Mega,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 3,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 3,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
    ],
    traits: &[crate::TypeTrait::SHAMAN, crate::TypeTrait::OLYMPOS_XII],
    properties: &[Property::Retaliation],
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
            "[When Digivolving] Trash the top 3 cards of your deck. Then, return 1 Digimon card from your trash to your hand.",
            "【進化時】自分のデッキの上から3枚破棄する。その後、自分のトラッシュから、デジモンカード1枚を手札に戻す。",
            "【進化時】從我方卡組最上面廢除3張卡片。之後，從我方廢卡區中，將1張數碼寶貝卡放回手牌。",
            "【进化时】丢弃我方卡组最上方的3张卡牌。此后，从我方的废弃区中，将1张数码宝贝卡牌放回到手牌中。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_digivolving(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static P5: CardDef = CardDef {
        number: "T-P5",
        name: "Purple5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static MILL_D: CardDef = CardDef {
        number: "T-MILL-D",
        name: "MillDigimon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static MILL_O: CardDef = CardDef {
        number: "T-MILL-O",
        name: "MillOption",
        card_type: CardType::Option,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };
    static MILL_O2: CardDef = CardDef {
        number: "T-MILL-O2",
        name: "MillOption2",
        card_type: CardType::Option,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };
    static DRAW: CardDef = CardDef {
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
        Registry::new(vec![&CARD, &P5, &MILL_D, &MILL_O, &MILL_O2, &DRAW])
    }

    #[test]
    fn has_printed_retaliation() {
        let reg = registry();
        let mut g = Game::new();
        g.players[0].battle.push(stack_of(1, &["ST10-13"]));
        let e = Engine::new(g, &reg);
        assert!(has_keyword(e.committed(), &reg, 1, Property::Retaliation));
    }

    #[test]
    fn when_digivolving_mills_three_then_returns_a_milled_digimon() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10; // headroom for the cost-3 digivolve
        g.players[0].battle.push(stack_of(1, &["T-P5"])); // a Lv.5 purple base
        g.players[0].hand = vec!["ST10-13".into()];
        // After the §8-1-3 draw consumes T-DRAW, the top 3 milled are T-MILL-D, T-MILL-O, T-MILL-O2.
        g.players[0].deck = vec![
            "T-MILL-O2".into(),
            "T-MILL-O".into(),
            "T-MILL-D".into(),
            "T-DRAW".into(),
        ];
        let mut e = Engine::new(g, &reg);
        // The sole milled Digimon (T-MILL-D) is confirmed via a forced single-option prompt
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle);
        let c = e.committed();
        assert!(c.players[0].hand.iter().any(|x| x == "T-MILL-D")); // returned to hand
        assert!(c.players[0].trash.iter().any(|x| x == "T-MILL-O")); // the two options stay milled
        assert!(c.players[0].trash.iter().any(|x| x == "T-MILL-O2"));
        assert!(!c.players[0].trash.iter().any(|x| x == "T-MILL-D"));
    }
}
