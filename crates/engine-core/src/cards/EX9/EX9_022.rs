//! EX9-022 Elecmon（エレキモン） — Yellow Digimon, Lv.3, DP 1000, play cost 3, Rookie, Mammal/DM/Ver.2, Data.
//! Digivolve: Yellow cost 0 from Lv.2.
//! [Special Digivolution Condition] [Digivolve] Lv.2 w/[DM] trait: Cost 0.
//! Effect: ＜Training＞ (In the main phase, by suspending this Digimon, place your deck's top card
//!         face down as this Digimon's bottom digivolution card. This effect can also activate in the
//!         breeding area.)
//! Inherited: [Your Turn] All of your opponent's Security Digimon get -3000 DP.
//! Security: (none)
//!
//! - effect[0] ＜Training＞ = the shared M2 `common::training` `[Main]` (+ `main_in_breeding`) helper.
//! - inherited `[Your Turn]` "opponent's Security Digimon get -3000 DP" = a `SecuritySide::Opponents`
//!   `SecurityMod` (the EX7-024 idiom, §13-1-7 / §15-1-8). A face-down Security card has no instance,
//!   so a `SecurityMod` (not a `Persistent`) is the continuous Security-Digimon DP modifier; on YOUR
//!   turn each of the opponent's Security Digimon gets -3000 DP. `TurnScope::YourTurn`,
//!   `ActiveAt::Inherited`.

use crate::cards::prelude::*;

pub static CARD: CardDef = CardDef {
    number: "EX9-022",
    name: "エレキモン",
    card_type: CardType::Digimon,
    form: Form::Rookie,
    colors: &[Color::Yellow],
    attribute: Attribute::Data,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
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
        crate::TypeTrait::MAMMAL,
        crate::TypeTrait::DM,
        crate::TypeTrait::VER_2,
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
    // [Inherited] [Your Turn] the opponent's Security Digimon get -3000 DP.
    security_mods: &[SecurityMod {
        active_at: ActiveAt::Inherited,
        turn: TurnScope::YourTurn,
        side: SecuritySide::Opponents,
        apply: |_| -3000,
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A 4000-DP host that sits ON TOP of Elecmon (so the INHERITED debuff is live).
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A 5000-DP Security Digimon — without the debuff it beats a 4000 attacker.
    static SEC5000: CardDef = CardDef {
        number: "T-S5",
        name: "Sec5000",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // ＜Training＞ in the battle area: ActivateMain suspends self + places the deck top face down.
    #[test]
    fn training_in_battle_suspends_and_places_deck_top() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(inst(1, &["EX9-022"]));
        g.players[0].deck = vec!["EX9-022".into(), "EX9-022".into()];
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
    }

    // Inherited [Your Turn]: on YOUR turn the opponent's Security Digimon get -3000. The 4000-DP host
    // (Elecmon buried) attacks the player; p1's 5000 Security Digimon drops to 2000, so the attacker
    // WINS the §13-1-8-3 security battle and survives. Reverting the -3000 flips it.
    #[test]
    fn inherited_debuffs_opponent_security_digimon() {
        let reg = Registry::new(vec![&CARD, &HOST, &SEC5000]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 3;
        g.next_iid = 10;
        g.players[0].battle = vec![inst(1, &["EX9-022", "T-HOST"])];
        g.players[1].security = vec![SecCard::down("T-S5".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "the 4000 attacker survives — the debuff dropped the 5000 Security Digimon to 2000"
        );
        assert!(
            c.players[1].security.is_empty(),
            "the security card was checked/trashed"
        );
    }
}
