//! BT7-018 Gomamon（ゴマモン） — Blue Digimon, Lv.3, DP 3000, play cost 3, Rookie, [Sea Beast], Vaccine.
//! Digivolve: Blue Lv.2: Cost 0.
//! Effect: [On Play] When played from digivolution cards, ＜Draw 2＞. (Draw 2 cards from your deck.)
//! Inherited: (none)
//! Security: (none)
//!
//! References: Q1522.

use crate::cards::prelude::*;

fn on_play_from_under(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // The self-trigger fires only when THIS card is the one an effect just played.
    let Some(play) = ctx
        .event
        .effect_plays()
        .find(|play| play.iid == me && play.from_digivolution())
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: play.player,
        n: 2,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT7-018",
    name: "ゴマモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(3000),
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
    traits: &[crate::TypeTrait::SEA_BEAST],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-r0",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play]",
            "【登場時】",
            "【登場時】",
            "【登场时】",
        )),
        text: PromptText::new(
            "[On Play] When played from digivolution cards, ＜Draw 2＞. (Draw 2 cards from your deck.)",
            "【登場時】進化元から登場したとき、≪2ドロー≫（自分のデッキからカードを2枚引く）。",
            "【登場時】從進化元登場時，《2抽》（從我方的卡組中抽取2張卡片）。",
            "【登场时】当从进化源中登场时，《抽2张卡》（从我方的卡组上方抽取2张卡牌）",
        ),
    }],
    effects: &[Effect::new(
        When::WhenPlayedByEffect,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_play_from_under(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A host whose [Main] plays the card UNDER it as a fresh Digimon (the from-digivolution-cards
    // play path) — Gomamon, sitting as a digivolution card, then enters via the effect and draws 2.
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                // Play the card at stack_index 0 (under the top) as a fresh Digimon, free.
                run: |_ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::PlayUnderCardAsDigimon {
                            card: crate::SelectedUnderCardData::test_selected(
                                _ctx.game.test_reference(1),
                                0,
                            ),
                            payment: Payment::WithoutPaying,
                            trigger_on_play: true,
                            then_grant: None,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Played FROM a stack via an effect → the [On Play] draws 2.
    #[test]
    fn draws_two_when_played_from_under() {
        let reg = Registry::new(vec![&CARD, &HOST, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 50;
        // iid 1: top HOST, with Gomamon (BT7-018) at stack_index 0 (a digivolution card).
        g.players[0].battle.push(inst(1, &["BT7-018", "T-HOST"]));
        g.players[0].deck = vec!["T-FILL".into(); 4];
        let hand_before = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT7-018")),
            "Gomamon was played as a fresh Digimon"
        );
        assert_eq!(
            c.players[0].hand.len(),
            hand_before + 2,
            "[On Play] ＜Draw 2＞ fired"
        );
    }

    // (the fix itself): Gomamon effect-played from the TRASH is a `PlayedByEffect` of
    // self, but NOT "from digivolution cards" — it must NOT draw.
    #[test]
    fn no_draw_on_effect_play_from_trash() {
        // A driver whose [Main] effect-plays the first TRASH card for free.
        static TRASH_PLAYER: CardDef = CardDef {
            number: "T-TPLAYER",
            name: "Trashplayermon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::PlayCardFromZone {
                                player: ctx.controller,
                                zone: Zone::Trash,
                                index: 0,
                                payment: Payment::WithoutPaying,
                                trigger_on_play: true,
                                then_grant: None,
                                enters_suspended: false,
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &TRASH_PLAYER, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-TPLAYER"]));
        g.players[0].trash = vec!["BT7-018".into()]; // Gomamon effect-played from the TRASH
        g.players[0].deck = vec!["T-FILL".into(); 4];
        let hand_before = 0;
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT7-018")),
            "Gomamon was effect-played from the trash"
        );
        assert_eq!(
            c.players[0].hand.len(),
            hand_before,
            "a trash-sourced effect play is not 'from digivolution cards' — no draw"
        );
        assert_eq!(c.players[0].deck.len(), 4, "deck untouched");
    }

    // A normal play-from-hand emits `Event::Played` (the ordinary [On Play]), NOT `PlayedByEffect`,
    // so this draws NOTHING — faithful to "When played FROM DIGIVOLUTION CARDS".
    #[test]
    fn no_draw_on_normal_play_from_hand() {
        let reg = Registry::new(vec![&CARD, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT7-018".into()];
        g.players[0].deck = vec!["T-FILL".into(); 4];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(c.players[0].hand.len(), 0, "no extra draw on a hard play");
        assert_eq!(c.players[0].deck.len(), 4, "deck untouched");
    }
}
