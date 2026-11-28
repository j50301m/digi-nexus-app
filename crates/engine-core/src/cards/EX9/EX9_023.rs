//! EX9-023 Patamon（パタモン） — Yellow Digimon, Lv.3, DP 1000, play cost 3, Rookie, Mammal/DM/Ver.3, Data.
//! Digivolve: Yellow cost 0 from Lv.2.
//! [Special Digivolution Condition] [Digivolve] Lv.2 w/[DM] trait: Cost 0.
//! Effect: [On Play] Reveal the top 3 cards of your deck. Among them, add 1 card with the [DM] trait to
//!         the hand and place 1 card with the [Ver.3] trait face down as the bottom digivolution card of
//!         any of your Digimon with the [DM] trait. Return the rest to the bottom of the deck.
//! Inherited: ＜Barrier＞ (When this Digimon would be deleted in battle, by trashing your top security
//!            card, it isn't deleted.)
//! Security: (none)
//!
//! Q&A references: Q4774.

use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::ex9_023::GROUP_VERX_CARD;

fn on_play(ctx: &Ctx) -> RunResult {
    reveal_add_dm_place_verx(
        ctx,
        &crate::card_query::catalog::ex9_023::TRAIT_EXACT_1,
        &GROUP_VERX_CARD,
        &crate::card_query::catalog::ex9_023::TRAIT_EXACT_2,
    )
}

pub static CARD: CardDef = CardDef {
    number: "EX9-023",
    name: "パタモン",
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
        crate::TypeTrait::VER_3,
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
            "[On Play] Reveal the top 3 cards of your deck. Among them, add 1 card with the [DM] trait to the hand and place 1 card with the [Ver.3] trait face down as the bottom digivolution card of any of your Digimon with the [DM] trait. Return the rest to the bottom of the deck.",
            "【登場時】自分のデッキの上から3枚オープンする。その中の特徴に「DM」を持つカード1枚を手札に加え、特徴に「Ver.3」を持つカード1枚を特徴に「DM」を持つ自分のデジモンの進化元の下に裏向きで置く。残りはデッキの下に戻す。",
            "【登場時】從我方卡組最上面翻開3張卡片。將其中1張擁有「DM」特徵的卡片加入手牌、1張擁有「Ver.3」特徵的卡片背面朝上放置在我方擁有「DM」特徵的數碼寶貝進化元下面。其餘卡片放回卡組下面。",
            "【登场时】翻开我方卡组最上方的3张卡牌。将其中1张拥有“DM”特征的卡牌加入手牌，1张拥有“Ver.3”特征的卡牌正面朝下置于我方拥有“DM”特征的数码宝贝进化源最下方。剩余的卡牌放回到卡组最下方。",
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
            grants: &[Modifier::Keyword(Property::Barrier)],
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
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::DM],
        ..CardDef::EMPTY
    };
    static VER3: CardDef = CardDef {
        number: "T-VER3",
        name: "Ver3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::VER_3],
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

    // [On Play]: playing Patamon (itself a [DM] host) adds the [DM] card to hand and places the
    // [Ver.3] card face down under a [DM] Digimon; the vanilla returns to the deck bottom.
    #[test]
    fn on_play_adds_dm_places_ver3_facedown() {
        let reg = Registry::new(vec![&CARD, &DM_CARD, &VER3, &VANILLA]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["EX9-023".into()];
        // Deck top→down: DM (offset 0), Ver3 (offset 1), vanilla (offset 2 = deck front).
        g.players[0].deck = vec!["T-VAN".into(), "T-VER3".into(), "T-DM".into()];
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
        let patamon = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("EX9-023"))
            .expect("Patamon on field");
        assert_eq!(
            patamon.facedown_digivolution().len(),
            1,
            "[Ver.3] placed face down under the [DM] Digimon"
        );
        assert!(
            c.players[0].deck.iter().any(|x| x == "T-VAN"),
            "the rest returned to the deck"
        );
    }

    // Inherited ＜Barrier＞ is granted to the carrier below the top.
    #[test]
    fn inherited_grants_barrier() {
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
        let reg = Registry::new(vec![&CARD, &HOST]);
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, &["EX9-023", "T-HOST"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Barrier));
    }
    #[test]
    fn inherited_keyword_changes_engine_outcome() {
        crate::persistent_test_support::assert_inherited_keyword(&CARD, Property::Barrier);
    }
}
