//! BT4-087 Anubismon（アヌビモン） — Purple Digimon, Lv.6, DP 10000, play cost 11, Mega, [Shaman], Vaccine.
//! Digivolve: cost 3 from a Lv.5 Purple.
//! Effect: [When Digivolving] You may play 1 level 3 Digimon card from your trash without paying its
//!           memory cost.
//!         [Your Turn] When you play a Digimon from your trash, that Digimon gains ＜Rush＞ for the
//!           turn. (This Digimon can attack the turn it comes into play.)
//! Inherited: (none)
//! Security: (none)
//!
//! References: Q1233, Q1234.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt4_087::PLAY_GATE;

fn lv3_digimon(def: LiveCard<'_>) -> bool {
    def.printed_card_type() == CardType::Digimon && def.printed_level().equal_to(3)
}

fn when_digivolving(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(ctx, &[Zone::Trash], lv3_digimon, &PLAY_GATE)
}

fn on_play_from_trash(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing);
    }
    let targets = ctx
        .event
        .effect_plays()
        .filter(|play| play.player == ctx.controller && play.from_zone == Some(PlayedFrom::Trash))
        .map(|play| play.iid.clone())
        .collect();
    Ok(Outcome::Sequence(vec![Op::GrantKeyword {
        targets,
        keyword: Kw::Rush,
        duration: Duration::ThisTurn,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT4-087",
    name: "アヌビモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(10000),
    play_cost: CardNumber::new(11),
    digivolve: &[DigivolveReq {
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
    }],
    traits: &[crate::TypeTrait::SHAMAN],
    effect_texts: &[
        EffectText {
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
                "[When Digivolving] You may play 1 level 3 Digimon card from your trash without paying its memory cost.",
                "【進化時】自分のトラッシュから、Lv.3のデジモンカード1枚をコストを支払わずに登場できる。",
                "【進化時】從我方廢卡區中，1張LV3的數碼寶貝卡不需耗費消耗值即可登場。",
                "【进化时】可以从我方的废弃区中，不支付费用登场1张Lv.3的数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-r1",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When you play a Digimon from your trash, that Digimon gains ＜Rush＞ for the turn. (This Digimon can attack the turn it comes into play.)",
                "【自分のターン】自分のトラッシュからデジモンが登場したとき、このターンの間、そのデジモンは≪速攻≫（このデジモンは登場したターンでもアタックできる）を得る。",
                "【我方回合】數碼寶貝從我方廢卡區登場時，在這個回合，該數碼寶貝獲得《速攻》（此數碼寶貝在登場回合即可攻擊）。",
                "【我方的回合】当数码宝贝从我方的废弃区中登场时，本回合中，该数码宝贝获得《速攻》（此数码宝贝在登场的回合中也能进行攻击）效果。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenPlayedByEffect,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_from_trash(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static LV5: CardDef = CardDef {
        number: "T-LV5",
        name: "Lv5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static LV3: CardDef = CardDef {
        number: "T-LV3",
        name: "Lv3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving]: play a Lv.3 Digimon from trash for free; it gains ＜Rush＞ (Q1233/1234).
    #[test]
    fn digivolving_plays_lv3_from_trash_with_rush() {
        let reg = Registry::new(vec![&CARD, &LV5, &LV3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(stack_of(1, &["T-LV5"])); // Lv.5 purple source
        g.players[0].hand = vec!["BT4-087".into()];
        g.players[0].trash = vec!["T-LV3".into()]; // the Lv.3 to play for free
        g.players[0].deck = vec!["T-LV3".into()]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1
            }),
            StepResult::AwaitDecision
        );
        // gate yes
        assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle); // play the Lv.3
        let c = e.committed();
        let played = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("T-LV3"))
            .expect("Lv.3 played from trash");
        assert!(
            crate::has_keyword(c, &reg, played.iid, Property::Rush),
            "the trash-played Digimon gained ＜Rush＞ (Q1233)"
        );
    }

    // (the fix itself): an effect play from the HAND is not "from your trash" —
    // effect[1] must NOT grant ＜Rush＞.
    #[test]
    fn effect_play_from_hand_gets_no_rush() {
        // A driver whose [Main] effect-plays the first HAND card for free.
        static DRIVER: CardDef = CardDef {
            number: "T-DRV",
            name: "Drivermon",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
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
                                zone: Zone::Hand,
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
        let reg = Registry::new(vec![&CARD, &LV3, &DRIVER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(stack_of(1, &["BT4-087"])); // Anubismon's effect[1] is live
        g.players[0].battle.push(stack_of(2, &["T-DRV"]));
        g.players[0].hand = vec!["T-LV3".into()]; // played from the HAND by the driver's effect
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 2 }), StepResult::Idle);
        let c = e.committed();
        let played = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("T-LV3"))
            .expect("the hand card was effect-played");
        assert!(
            !crate::has_keyword(c, &reg, played.iid, Property::Rush),
            "a hand-sourced effect play is not 'from your trash' — no ＜Rush＞"
        );
    }
}
