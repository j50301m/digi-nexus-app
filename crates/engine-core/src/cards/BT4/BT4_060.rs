//! BT4-060 Lotosmon（ロトスモン） — Green Digimon, Lv.6, DP 12000, play cost 11, Mega, [Fairy], Data.
//! Digivolve: cost 4 from a Lv.5 Green.
//! Effect: [All Turns] When you or your opponent play a level 4 or lower Digimon, suspend it.
//! Inherited: (none)
//! Security: (none)
//!
//! References: Q1216, Q1217, Q1218.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "BT4-060",
    name: "ロトスモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(11),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(5),
        cost: 4,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::FAIRY],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[All Turns]",
            "【お互いのターン】",
            "【雙方回合】",
            "【双方的回合】",
        )),
        text: PromptText::new(
            "[All Turns] When you or your opponent play a level 4 or lower Digimon, suspend it.",
            "【お互いのターン】Lv.4以下の、自分のデジモンか相手のデジモンが登場したとき、そのデジモンをレストさせる。",
            "【雙方回合】我方或對方LV4以下的數碼寶貝登場時，使該數碼寶貝休息。",
            "【双方的回合】我方或对方的等级不高于Lv.4的数码宝贝登场时，将该数码宝贝转换为休息状态。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenPlayed,
        EffectBox {
            turn: TurnScope::Always,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: Some(EffectCondition::AtTrigger(|ctx| {
                ctx.event.digimon_plays().any(|play| {
                    play.facts
                        .as_ref()
                        .is_some_and(|facts| facts.level().matches(|level| level <= 4))
                })
            })),
            run: |ctx| {
                let targets = ctx
                    .event
                    .digimon_plays()
                    .filter(|play| {
                        play.facts
                            .as_ref()
                            .is_some_and(|facts| facts.level().matches(|level| level <= 4))
                    })
                    .map(|play| play.iid.clone())
                    .collect();
                Ok(Outcome::Sequence(
                    Simultaneous::Suspend { targets }.into_ops(),
                ))
            },
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BASE: CardDef = CardDef {
        number: "T-G5",
        name: "Green5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static LV4: CardDef = CardDef {
        number: "T-LV4",
        name: "Lv4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(0), // 0-cost so the play needs no memory
        ..CardDef::EMPTY
    };
    static LV5: CardDef = CardDef {
        number: "T-LV5",
        name: "Lv5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn suspends_a_level_4_played_by_the_opponent() {
        // On p1's turn p1 plays a Lv.4 Digimon; Lotosmon (on p0) suspends it (either-player scope).
        let reg = Registry::new(vec![&CARD, &BASE, &LV4]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = -3; // memory on p1's side
        g.next_iid = 2; // iid 1 is taken by Lotosmon below; the played card needs a fresh iid
        g.players[0].battle.push(stack_of(1, &["BT4-060"]));
        g.players[1].hand = vec!["T-LV4".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 1, idx: 0 }),
            StepResult::Idle
        );
        let c = e.committed();
        let played = c.players[1]
            .battle
            .iter()
            .find(|i| i.stack() == ["T-LV4"])
            .unwrap();
        assert!(played.suspended, "the Lv.4 Digimon was suspended on play");
    }

    #[test]
    fn suspends_your_own_level_4() {
        // Q1216: it can suspend your OWN Lv.4 Digimon.
        let reg = Registry::new(vec![&CARD, &BASE, &LV4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 3;
        g.next_iid = 2; // iid 1 is taken by Lotosmon below; the played card needs a fresh iid
        g.players[0].battle.push(stack_of(1, &["BT4-060"]));
        g.players[0].hand = vec!["T-LV4".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        let c = e.committed();
        let played = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack() == ["T-LV4"])
            .unwrap();
        assert!(played.suspended, "your own Lv.4 play is suspended");
    }

    #[test]
    fn level_5_play_is_not_suspended() {
        let reg = Registry::new(vec![&CARD, &BASE, &LV5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 3;
        g.next_iid = 2; // iid 1 is taken by Lotosmon below; the played card needs a fresh iid
        g.players[0].battle.push(stack_of(1, &["BT4-060"]));
        g.players[0].hand = vec!["T-LV5".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        let c = e.committed();
        let played = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack() == ["T-LV5"])
            .unwrap();
        assert!(!played.suspended, "a Lv.5 play is not suspended");
    }

    #[test]
    fn digivolve_does_not_count_as_play() {
        // Q1217: digivolving a Digimon to Lv.4 is not a play ⇒ no AnyPlayed ⇒ no suspend.
        static LV3: CardDef = CardDef {
            number: "T-LV3",
            name: "Lv3mon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        // A Lv.4 that digivolves from a Lv.3 red.
        static LV4D: CardDef = CardDef {
            number: "T-LV4D",
            name: "Lv4dmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            digivolve: &[DigivolveReq {
                colors: &[Color::Red],
                level: Some(3),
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
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &LV3, &LV4D]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 3;
        g.next_iid = 3; // iids 1 & 2 are taken below; any fresh play needs a distinct iid
        g.players[0].battle.push(stack_of(1, &["BT4-060"]));
        g.players[0].battle.push(stack_of(2, &["T-LV3"]));
        g.players[0].hand = vec!["T-LV4D".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 2,
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .unwrap()
                .suspended,
            "a digivolution is not a play (Q1217) — no suspend"
        );
    }
}
