//! ST23-11 Wolvermon（ウルヴァモン） — Black Digimon, Lv.4, DP 4000, play cost 4, Champion, [Cyborg]
//! [Glowing Dawn][BEATBREAK], Vaccine.
//! Digivolve: Black Lv.3: Cost 2.
//! Effect: [Special Digivolution Condition] [Digivolve] Lv.3 w/[Glowing Dawn] trait: Cost 2
//!         ＜Blocker＞
//!         [Your Turn] When this Digimon would digivolve into a [Glowing Dawn] trait Digimon
//!         card, by trashing the bottom face-down card from under any of your Tamers, reduce
//!         the cost by 2.
//! Inherited: ＜Blocker＞ (This Digimon can block in the blocker timing.)
//! Security: (none)
//! JA effect: [特殊進化] 〔進化〕特徴「グローイングドーン」を持つLv.3:コスト2
//!            ≪ブロッカー≫
//!            【自分のターン】このデジモンが特徴「グローイングドーン」を持つデジモンカードに
//!            進化するとき、自分のテイマーの下にある裏向きのカードを下から1枚破棄することで、
//!            支払うコスト-2。
//! JA inherited: ≪ブロッカー≫（このデジモンはブロックタイミングでブロックできる）

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st23_11::WINDOW_GATE;

/// "into a [Glowing Dawn] trait Digimon card" — the window's digivolve-INTO predicate.
fn into_gd_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && glowing_dawn(&d, &crate::card_query::catalog::st23_11::TRAIT_EXACT_1)
}

// [Your Turn] WouldDigivolve window: into a [Glowing Dawn] Digimon, by trashing the bottom
// stored card under one of your Tamers, reduce the cost by 2.
static WOULD_DIGIVOLVE_DISCOUNT_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Event::WouldDigivolve { iid, into, .. } = &ctx.event else {
            return false;
        };

        if ctx.self_iid.clone() != Some(iid.clone()) {
            return false;
        }
        if ctx.game.turn() != ctx.controller {
            return false; // [Your Turn]
        }
        if !ctx.registry.get(into).is_some_and(into_gd_digimon) {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&WINDOW_GATE),
        payment: CostPlan::One(CostPart::TrashOwnTamerStored { count: 1 }),
        benefit: &EffectStage::Replace(|_, _| Replace::ReduceDigivolveCost(2)),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "ST23-11",
    name: "ウルヴァモン",
    card_type: CardType::Digimon,
    form: Form::Champion,
    colors: &[Color::Black],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 2,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        // [Special Digivolution Condition]: Lv.3 w/[Glowing Dawn] trait: Cost 2 (colourless).
        DigivolveReq {
            colors: &[],
            level: Some(3),
            cost: 2,
            traits: &["グローイングドーン"],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
    ],
    traits: &[
        crate::TypeTrait::CYBORG,
        crate::TypeTrait::GLOWING_DAWN,
        crate::TypeTrait::BEATBREAK,
    ],
    properties: &[Property::Blocker],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[Your Turn]",
            "【自分のターン】",
            "【我方回合】",
            "【我方的回合】",
        )),
        text: PromptText::new(
            "[Your Turn] When this Digimon would digivolve into a [Glowing Dawn] trait Digimon card, by trashing the bottom face-down card from under any of your Tamers, reduce the cost by 2.",
            "【自分のターン】このデジモンが特徴「グローイングドーン」を持つデジモンカードに進化するとき、自分のテイマーの下にある裏向きのカードを下から1枚破棄することで、支払うコスト-2。",
            "【我方回合】此數碼寶貝進化成擁有「灼熱黎明」特徵的數碼寶貝卡時，從最下面廢除1張我方馴獸師下面背面朝上的卡片，耗費的消耗值-2。",
            "【我方的回合】当此数码宝贝将要进化成拥有“光辉黎明”特征的数码宝贝卡牌时，可丢弃我方驯兽师下方正面朝下的卡牌中最下方的1张，并使需支付的费用-2。",
        ),
    }],
    effects: &[Effect::staged(
        When::WouldDigivolve,
        StagedEffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            stages: &WOULD_DIGIVOLVE_DISCOUNT_STAGES,
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Blocker)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Glowing Dawn] Lv.5 hand card (printed line: black Lv.4, cost 3) — the window target.
    static GD5: CardDef = CardDef {
        number: "T-GD5",
        name: "GDFivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        digivolve: &[DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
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
        traits: &[crate::TypeTrait::GLOWING_DAWN],
        ..CardDef::EMPTY
    };
    // A plain black Lv.4 — a GD5-line-legal digivolve subject that is NOT Wolvermon.
    static B4: CardDef = CardDef {
        number: "T-B4",
        name: "Blackfourmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // The storing Tamer paying the window cost.
    static TAM: CardDef = CardDef {
        number: "T-TAM",
        name: "Storetamer",
        card_type: CardType::Tamer,
        colors: &[Color::Black],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // A keyword-less Lv.5 top for the inherited-Blocker probe.
    static UP5: CardDef = CardDef {
        number: "T-UP5",
        name: "Upfivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &B4, &GD5, &TAM, &UP5, &FILLER])
    }

    /// p0 main phase, memory 10: ST23-11 on top (iid 1) + a Tamer (iid 5) storing `stored`
    /// face-down cards, the GD Lv.5 in hand.
    fn window_game(stored: usize) -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 10;
        g.players[0].battle.push(inst(1, &["ST23-11"]));
        let mut t = inst(5, &["T-TAM"]);
        t.set_stored_facedown(vec!["T-FILL".into(); stored]);
        g.players[0].battle.push(t);
        g.players[0].hand = vec!["T-GD5".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g
    }

    // A3 window from THIS card too: digivolving into a [Glowing Dawn] card offers the
    // trash-gate; paying it trashes the stored card and the digivolve pays 3 − 2 = 1.
    #[test]
    fn window_reduces_gd_digivolve_by_two_paying_the_trash() {
        let reg = registry();
        let mut e = Engine::new(window_game(1), &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.decision().and_then(|d| d.prompt.processing_label.clone()),
            Some(WINDOW_GATE.text().clone())
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![5])), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 10 - 1, "paid 3 − 2 = 1");
        assert_eq!(
            c.players[0].battle[0].stack(),
            vec!["ST23-11", "T-GD5"],
            "digivolved"
        );
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 5)
            .expect("tamer");
        assert!(
            tamer.stored_facedown().is_empty(),
            "the stored card was paid"
        );
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-FILL".to_string())
        );
    }

    // "When THIS Digimon would digivolve": a Wolvermon standing NEXT TO the digivolving Digimon
    // grants NO discount — the pool-2 cross-instance `WouldDigivolve` sweep polls this box for
    // other subjects too, so the self-iid gate must reject them. Reverting the gate opens the
    // window here (AwaitDecision, not Idle) and prices the digivolve at 1 instead of 3.
    #[test]
    fn bystander_wolvermon_gives_no_discount_to_another_digimon() {
        let reg = registry();
        let mut g = window_game(1);
        g.players[0].battle[0] = inst(1, &["T-B4"]); // the digivolving Digimon (not Wolvermon)
        g.players[0].battle.push(inst(2, &["ST23-11"])); // bystander Wolvermon
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::Idle,
            "no window opens for another Digimon's digivolve"
        );
        let c = e.committed();
        assert_eq!(
            c.players[0].battle[0].stack(),
            vec!["T-B4", "T-GD5"],
            "the other Digimon did digivolve"
        );
        assert_eq!(c.memory, 10 - 3, "full line cost 3 — no bystander discount");
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 5)
            .expect("tamer");
        assert_eq!(tamer.stored_facedown().len(), 1, "no window cost paid");
    }

    // §15-7-2: declining the optional "by X" pays nothing and reduces nothing.
    #[test]
    fn window_decline_pays_full_cost() {
        let reg = registry();
        let mut e = Engine::new(window_game(1), &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 10 - 3, "full printed line cost");
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 5)
            .expect("tamer");
        assert_eq!(tamer.stored_facedown().len(), 1, "no cost paid on decline");
    }

    // ＜Blocker＞ lives on BOTH sides: printed (`properties`, top-only) when this card is the
    // top, and the inherited grant when it is buried as a digivolution card. A keyword-less
    // top with no such card under it has neither.
    #[test]
    fn blocker_printed_on_top_and_inherited_when_buried() {
        let reg = registry();
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, &["ST23-11"]));
        g.players[0].battle.push(inst(2, &["ST23-11", "T-UP5"]));
        g.players[0].battle.push(inst(3, &["T-UP5"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Blocker),
            "printed ＜Blocker＞ as the top card"
        );
        assert!(
            crate::has_keyword(&g, &reg, 2, Property::Blocker),
            "inherited ＜Blocker＞ grants the host"
        );
        assert!(
            !crate::has_keyword(&g, &reg, 3, Property::Blocker),
            "the bare Lv.5 has no Blocker"
        );
    }
}
