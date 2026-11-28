//! EX9-014 Gabumon（ガブモン） — Blue Digimon, Lv.3, DP 1000, play cost 3, Rookie, Reptile/DM/Ver.2, Data.
//! Digivolve: Blue cost 0 from Lv.2.
//! [Special Digivolution Condition] [Digivolve] Lv.2 w/[DM] trait: Cost 0.
//! Effect: [On Play] Reveal the top 3 cards of your deck. Among them, add 1 card with the [DM] trait to
//!         the hand and place 1 card with the [Ver.2] trait face down as the bottom digivolution card of
//!         any of your Digimon with the [DM] trait. Return the rest to the bottom of the deck.
//! Inherited: ＜Jamming＞ (This Digimon can't be deleted in battles against Security Digimon.)
//! Security: (none)
//!
//! Q&A references: Q4757.

use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::ex9_014::GROUP_VERX_CARD;

fn on_play(ctx: &Ctx) -> RunResult {
    reveal_add_dm_place_verx(
        ctx,
        &crate::card_query::catalog::ex9_014::TRAIT_EXACT_1,
        &GROUP_VERX_CARD,
        &crate::card_query::catalog::ex9_014::TRAIT_EXACT_2,
    )
}

pub static CARD: CardDef = CardDef {
    number: "EX9-014",
    name: "ガブモン",
    card_type: CardType::Digimon,
    form: Form::Rookie,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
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
        crate::TypeTrait::REPTILE,
        crate::TypeTrait::DM,
        crate::TypeTrait::VER_2,
    ],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play]",
            "【登場時】",
            "【登場時】",
            "【登场时】",
        )),
        text: PromptText::new(
            "[On Play] Reveal the top 3 cards of your deck. Among them, add 1 card with the [DM] trait to the hand and place 1 card with the [Ver.2] trait face down as the bottom digivolution card of any of your Digimon with the [DM] trait. Return the rest to the bottom of the deck.",
            "【登場時】自分のデッキの上から3枚オープンする。その中の特徴に「DM」を持つカード1枚を手札に加え、特徴に「Ver.2」を持つカード1枚を特徴に「DM」を持つ自分のデジモンの進化元の下に裏向きで置く。残りはデッキの下に戻す。",
            "【登場時】從我方卡組最上面翻開3張卡片。將其中1張擁有「DM」特徵的卡片加入手牌、1張擁有「Ver.2」特徵的卡片背面朝上放置在我方擁有「DM」特徵的數碼寶貝進化元下面。其餘卡片放回卡組下面。",
            "【登场时】翻开我方卡组最上方的3张卡牌。将其中1张拥有“DM”特征的卡牌加入手牌，1张拥有“Ver.2”特征的卡牌正面朝下置于我方拥有“DM”特征的数码宝贝进化源最下方。剩余的卡牌放回到卡组最下方。",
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

    static DM_CARD: CardDef = CardDef {
        number: "T-DM",
        name: "Dmmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::DM],
        ..CardDef::EMPTY
    };
    static VER2: CardDef = CardDef {
        number: "T-VER2",
        name: "Ver2mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::VER_2],
        ..CardDef::EMPTY
    };
    static VANILLA: CardDef = CardDef {
        number: "T-VAN",
        name: "Vanillamon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: playing Gabumon (itself a [DM] host) adds the [DM] card to hand and places the
    // [Ver.2] card face down under a [DM] Digimon; the vanilla returns to the deck bottom.
    #[test]
    fn on_play_adds_dm_places_ver2_facedown() {
        let reg = Registry::new(vec![&CARD, &DM_CARD, &VER2, &VANILLA]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["EX9-014".into()];
        // Deck top→down: DM (offset 0), Ver2 (offset 1), vanilla (offset 2 = deck front).
        g.players[0].deck = vec!["T-VAN".into(), "T-VER2".into(), "T-DM".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseGrouped { combos, .. } => {
                    assert!(
                        !combos.is_empty(),
                        "a complete hand/place/host selection exists"
                    );
                    e.answer_choice(Answer::Indices(combos[0].clone()))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-DM"),
            "[DM] card added to hand"
        );
        let gabumon = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("EX9-014"))
            .expect("Gabumon on field");
        assert_eq!(
            gabumon.facedown_digivolution().len(),
            1,
            "[Ver.2] placed face down under the [DM] Digimon"
        );
        assert!(
            c.players[0].deck.iter().any(|x| x == "T-VAN"),
            "the rest returned to the deck"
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
        g.players[0].battle.push(inst(1, &["EX9-014", "T-HOST"]));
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
