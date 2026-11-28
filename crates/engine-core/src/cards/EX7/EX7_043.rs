//! EX7-043 Tankmon（タンクモン） — Black Digimon, Lv.4, DP 5000, play cost 5, Champion, Data, [Cyborg].
//! Digivolve: Black Lv.3: Cost 2.
//!   PLUS [Special Digivolution Condition] [Digivolve] Lv.3 w/[Three Musketeers] in text: Cost 2.
//! [Effect]
//!   [On Play] [When Digivolving] By returning 3 cards with the [Three Musketeers] trait from your
//!     hand or trash to the top of the deck, ＜De-Digivolve 1＞ 1 of your opponent's Digimon.
//! [Inherited]
//!   ＜Reboot＞ (This Digimon also unsuspends in your opponent's unsuspend phase.)
//! [Security] (none)
//! Q&A:
//!   Q3852 — the 3 returned [Three Musketeers] cards may be chosen from the hand, the trash, or ANY
//!           mix of both (e.g. 3 from hand, or 1 from hand + 2 from trash). Modeled by building ONE
//!           cross-zone candidate list tagged by zone.
//!
//! Q&A references: Q5322.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex7_043::DEDIGIVOLVE_PICK;
use crate::decision::prompt::catalog::ex7_043::RETURN_GATE;
use crate::decision::prompt::catalog::ex7_043::RETURN_PICK;

/// A [Three Musketeers]-TRAIT card (any card type — the return cost candidate).
fn three_musketeers_trait(d: LiveCard<'_>) -> bool {
    crate::card_query::catalog::ex7_043::TRAIT_EXACT_1.matches(&d)
}

/// `[On Play]`/`[When Digivolving]`: by returning 3 [3M]-trait cards from hand or trash to the deck
/// top, ＜De-Digivolve 1＞ 1 opponent Digimon (Q3852 — any hand/trash mix).
static RETURN_THEN_DEDIGIVOLVE_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&RETURN_GATE),
    payment: CostPlan::One(CostPart::ReturnOwnHandOrTrashToDeckTop {
        accept: three_musketeers_trait,
        count: 3,
        prompt: &RETURN_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        // Benefit: ＜De-Digivolve 1＞ 1 opponent Digimon (mandatory once paid; no candidate ⇒ the
        // cost stays paid).
        let Some(t) =
            ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEDIGIVOLVE_PICK)?
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::DeDigivolve { iid: t, max: 1 }]))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "EX7-043",
    name: "タンクモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.3 w/[Three Musketeers] in text: Cost 2 (`in_text`,
        // no colour gate).
        DigivolveReq {
            level: Some(3),
            cost: 2,
            in_text: Some(TextToken::ThreeMusketeers),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::CYBORG],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0, 1],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play] [When Digivolving]",
            "【登場時】【進化時】",
            "【登場時】【進化時】",
            "【登场时】【进化时】",
        )),
        text: PromptText::new(
            "[On Play] [When Digivolving] By returning 3 cards with the [Three Musketeers] trait from your hand or trash to the top of the deck, ＜De-Digivolve 1＞ 1 of your opponent's Digimon.",
            "【登場時】【進化時】自分の手札/トラッシュから、特徴に「三銃士」を持つカード3枚をデッキの上に戻すことで、相手のデジモン1体を≪退化1≫。",
            "【登場時】【進化時】從我方手牌/廢卡區中，將3張擁有「三槍手」特徵的卡片放回卡組上面，並將對方1隻數碼寶貝《退化1》。",
            "【登场时】【进化时】可从我方的手牌/废弃区中，将3张拥有“三枪手”特征的卡牌放回到卡组最上方，并将对方的1只数码宝贝《退化1》。",
        ),
    }],
    effects: &[
        Effect::staged(
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &RETURN_THEN_DEDIGIVOLVE_STAGES,
            },
        ),
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &RETURN_THEN_DEDIGIVOLVE_STAGES,
            },
        ),
    ],
    // Inherited ＜Reboot＞: a role-scoped grant, live only while buried under a carrier.
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Reboot)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Three Musketeers]-trait card (the return cost candidate).
    static TM_CARD: CardDef = CardDef {
        number: "T-TM",
        name: "Musketeermon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::THREE_MUSKETEERS],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // An opponent Lv.4 over a Lv.3 → ＜De-Digivolve 1＞ trashes the top, reverting to the Lv.3.
    static FOE_LV4: CardDef = CardDef {
        number: "T-F4",
        name: "Foe4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FOE_LV3: CardDef = CardDef {
        number: "T-F3",
        name: "Foe3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static CARRIER: CardDef = CardDef {
        number: "T-CAR",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // The BLACK Lv.3 base the printed digivolve line requires.
    static BLACK3: CardDef = CardDef {
        number: "T-BLK3",
        name: "Black3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // Two DISTINCT [Three Musketeers] cards, so a wrong-order hand removal (the Q3852 high→low
    // regression) leaves an observably WRONG card behind instead of silently agreeing by coincidence.
    static TM_A: CardDef = CardDef {
        number: "T-TMA",
        name: "MusketeerA",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::THREE_MUSKETEERS],
        ..CardDef::EMPTY
    };
    static TM_B: CardDef = CardDef {
        number: "T-TMB",
        name: "MusketeerB",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::THREE_MUSKETEERS],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 60;
        g
    }

    // [On Play] Q3852: mix — 1 [3M] card from hand + 2 from trash pays the cost, then
    // ＜De-Digivolve 1＞ hits the opponent. Reverting the cross-zone candidate build (hand-only) would
    // fail this mix path.
    #[test]
    fn on_play_returns_hand_trash_mix_then_dedigivolves() {
        let reg = Registry::new(vec![&CARD, &TM_CARD, &PLAIN, &FOE_LV4, &FOE_LV3]);
        let mut g = base_game();
        g.memory = 10; // above the play cost of 5
        // Hand: [0]=EX7-043 (played), [1]=plain, [2]=TM → post-play hand [0]=plain, [1]=TM.
        g.players[0].hand = vec!["EX7-043".into(), "T-PLAIN".into(), "T-TM".into()];
        g.players[0].trash = vec!["T-TM".into(), "T-TM".into()];
        g.players[1].battle.push(inst(10, &["T-F3", "T-F4"])); // top Lv.4 over a Lv.3
        let mut e = Engine::new(g, &reg);
        // Cost gate yes; candidate order hand-TM (opt0), trash-TM (opt1), trash-TM (opt2) — pick all
        // 3; then the mandatory ＜De-Digivolve 1＞ pick.
        act_scripted_with_placement_order(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[
                Answer::Indices(vec![0, 1, 2]),
                Answer::Indices(vec![0, 1, 2]),
                Answer::Iids(vec![10]),
            ],
        );
        let c = e.committed();
        assert!(
            !c.players[0].hand.iter().any(|h| h == "T-TM"),
            "the hand [3M] card was returned to the deck"
        );
        assert!(
            c.players[0].hand.iter().any(|h| h == "T-PLAIN"),
            "the non-matching hand card was left alone"
        );
        assert!(
            c.players[0].trash.is_empty(),
            "both trash [3M] cards were returned to the deck"
        );
        assert_eq!(
            c.players[0]
                .deck
                .iter()
                .filter(|card| *card == "T-TM")
                .count(),
            3,
            "all 3 [3M] cards landed on the deck top"
        );
        let foe = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("still on the field");
        assert_eq!(
            foe.stack(),
            vec!["T-F3".to_string()],
            "＜De-Digivolve 1＞ trashed the Lv.4 top, reverting to the Lv.3"
        );
    }

    // [When Digivolving] (the same shared body): two hand [3M] returns must be applied HIGH→LOW so the
    // second removal isn't shifted by the first. TM_A/TM_B are DISTINCT cards — a wrong-order bug would
    // leave one of them stranded in hand instead of both landing on the deck.
    #[test]
    fn when_digivolving_multiple_hand_returns_are_descending() {
        let reg = Registry::new(vec![
            &CARD, &TM_A, &TM_B, &TM_CARD, &BLACK3, &FOE_LV4, &FOE_LV3,
        ]);
        let mut g = base_game();
        g.memory = 10; // above the digivolve cost of 2
        g.players[0].battle.push(inst(1, &["T-BLK3"]));
        // Hand: [0]=EX7-043 (digivolved), [1]=TMA, [2]=TMB → post-digivolve hand [0]=TMA, [1]=TMB.
        g.players[0].hand = vec!["EX7-043".into(), "T-TMA".into(), "T-TMB".into()];
        g.players[0].trash = vec!["T-TM".into()];
        // Deck deliberately left EMPTY: the §8-1-3 bonus draw then no-ops, so the hand-is-empty
        // assertion below isn't muddied by a drawn filler card sitting alongside the two removals.
        g.players[1].battle.push(inst(10, &["T-F3", "T-F4"]));
        let mut e = Engine::new(g, &reg);
        // Candidate order: hand0=TMA (opt0), hand1=TMB (opt1), trash0=TM (opt2) — pick all 3.
        act_scripted_with_placement_order(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[
                Answer::Indices(vec![0, 1, 2]),
                Answer::Indices(vec![0, 1, 2]),
                Answer::Iids(vec![10]),
            ],
        );
        assert!(
            e.events().iter().any(|event| matches!(event,
                ClientEvent::Revealed { cards, .. } if cards == &["T-TMA", "T-TMB", "T-TM"]
            )),
            "the complete public placement order includes both selected hand cards"
        );
        let c = e.committed();
        assert!(
            c.players[0].hand.is_empty(),
            "both hand [3M] cards removed high→low without an index-shift bug"
        );
        assert_eq!(
            c.players[0]
                .deck
                .iter()
                .filter(|card| *card == "T-TMA" || *card == "T-TMB" || *card == "T-TM")
                .count(),
            3,
            "all 3 returned cards landed on the deck top"
        );
    }

    // §15-7 all-or-nothing: only 2 [Three Musketeers] cards across hand + trash, so the cost cannot
    // be paid and the whole box is silent.
    //
    // The three NON-[3M] cards sitting alongside them are the point. A board holding nothing but the
    // two matching cards would keep this test green under a broken trait filter as well — "the cards
    // stayed put" would be true because there was nothing else the effect could have taken. Here a
    // filter that lets any card through counts 5 candidates, clears the ≥3 bar, and moves cards the
    // assertions below name by number.
    #[test]
    fn on_play_skips_under_three_candidates() {
        let reg = Registry::new(vec![&CARD, &TM_CARD, &PLAIN, &FOE_LV4]);
        let mut g = base_game();
        g.memory = 10;
        // Post-play hand: [T-TM, T-PLAIN, T-PLAIN]; trash: [T-PLAIN, T-TM] → 2 matching, 5 cards.
        g.players[0].hand = vec![
            "EX7-043".into(),
            "T-TM".into(),
            "T-PLAIN".into(),
            "T-PLAIN".into(),
        ];
        g.players[0].trash = vec!["T-PLAIN".into(), "T-TM".into()];
        g.players[1].battle.push(inst(10, &["T-F4"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::PlayFromHand { player: 0, idx: 0 }, &[]);
        let c = e.committed();
        assert_eq!(
            c.players[0].hand,
            vec![
                "T-TM".to_string(),
                "T-PLAIN".to_string(),
                "T-PLAIN".to_string()
            ],
            "no hand card was returned to the deck"
        );
        assert_eq!(
            c.players[0].trash,
            vec!["T-PLAIN".to_string(), "T-TM".to_string()],
            "and no trash card was either"
        );
        assert!(
            c.players[0].deck.is_empty(),
            "nothing reached the deck top, got {:?}",
            c.players[0].deck
        );
        let foe = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("still on the field");
        assert_eq!(foe.stack(), vec!["T-F4".to_string()], "not de-digivolved");
    }

    // Inherited ＜Reboot＞ grants to the carrier while Tankmon is a digivolution card under it.
    #[test]
    fn inherited_reboot_grants_to_carrier() {
        let reg = Registry::new(vec![&CARD, &CARRIER]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX7-043", "T-CAR"]));
        crate::persistent_test_support::assert_keyword_outcome(&g, &reg, 1, Property::Reboot, true);
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Reboot),
            "the carrier gains ＜Reboot＞ from the buried Tankmon"
        );
    }
}
