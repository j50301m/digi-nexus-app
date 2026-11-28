//! EX9-016 Betamon（ベタモン） — Blue Digimon, Lv.3, DP 1000, play cost 3, Rookie, Amphibian/DM/Ver.1, Virus.
//! Digivolve: Blue cost 0 from Lv.2.
//! [Special Digivolution Condition] [Digivolve] Lv.2 w/[DM] trait: Cost 0.
//! Effect: ＜Training＞ (In the main phase, by suspending this Digimon, place your deck's top card
//!         face down as this Digimon's bottom digivolution card. This effect can also activate in the
//!         breeding area.)
//! Inherited: ＜Jamming＞ (This Digimon can't be deleted in battles against Security Digimon.)
//! Security: (none)

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "EX9-016",
    name: "ベタモン",
    card_type: CardType::Digimon,
    form: Form::Rookie,
    colors: &[Color::Blue],
    attribute: Attribute::Virus,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] Lv.2 w/[DM] trait: Cost 0.
        DigivolveReq {
            level: Some(2),
            cost: 0,
            traits: &["DM"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::AMPHIBIAN,
        crate::TypeTrait::DM,
        crate::TypeTrait::VER_1,
    ],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: None,
        text: PromptText::new(
            "＜Training＞ (In the main phase, by suspending this Digimon, place your deck's top card face down as this Digimon's bottom digivolution card. This effect can also activate in the breeding area.)",
            "≪トレーニング≫（メイン中、このデジモンをレストさせることで、自分のデッキの上から1枚をこのデジモンの進化元の下に裏向きで置く。この効果は育成エリアでも発揮できる）",
            "《鍛鍊》（在主要階段中，使此數碼寶貝休息，即可從我方卡組上面將1張卡片背面朝上放置在此數碼寶貝的進化元下面。此效果在育成區也可以發揮）",
            "《训练》（主要阶段中，可将此数码宝贝转换为休息状态，并将我方卡组最上方的1张卡牌正面朝下置于此数码宝贝的进化源最下方。此效果在养成区中也可以发动）",
        ),
    }],
    effects: &[Effect::staged(When::Main, TRAINING_BOX)],
    // ＜Training＞ can also activate in the breeding area (§3-4-7 opt-in).
    main_in_breeding: true,
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Jamming)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // ＜Training＞ in the battle area: ActivateMain suspends self + places the deck top face down.
    #[test]
    fn training_suspends_and_places_deck_top() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(inst(1, &["EX9-016"]));
        g.players[0].deck = vec!["EX9-016".into(), "EX9-016".into()];
        assert!(
            legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::ActivateMain { iid: 1 })
        );
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle); // accept the ＜Training＞ gate
        let c = e.committed();
        let me = &c.players[0].battle[0];
        assert!(me.suspended, "＜Training＞ pays the suspend cost");
        assert_eq!(
            me.facedown_digivolution().len(),
            1,
            "deck top placed face down"
        );
        assert_eq!(c.players[0].deck.len(), 1, "one card left the deck");
    }

    // ＜Training＞ is NOT offered while the Digimon is already suspended (cost unpayable).
    #[test]
    fn training_not_offered_while_suspended() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        let mut i = inst(1, &["EX9-016"]);
        i.suspended = true;
        g.players[0].battle.push(i);
        g.players[0].deck = vec!["EX9-016".into()];
        assert!(
            !legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::ActivateMain { iid: 1 })
        );
    }

    // Inherited ＜Jamming＞ is granted to the carrier below the top.
    #[test]
    fn inherited_grants_jamming() {
        static HOST: CardDef = CardDef {
            number: "T-HOST",
            name: "Hostmon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &HOST]);
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, &["EX9-016", "T-HOST"]));
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::Jamming,
            true,
        );
        assert!(crate::has_keyword(&g, &reg, 1, Property::Jamming));
    }
}
