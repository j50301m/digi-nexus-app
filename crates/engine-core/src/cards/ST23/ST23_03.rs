//! ST23-03 Cougarmon（クーガモン） — Yellow Digimon, Lv.4, DP 4000, play cost 4, Champion, [Mammal]
//! [Glowing Dawn][BEATBREAK], Virus.
//! Digivolve: Yellow Lv.3: Cost 2.
//! Effect: [Special Digivolution Condition] [Digivolve] Lv.3 w/[Glowing Dawn] trait: Cost 2
//!         [On Play] [When Digivolving] Add your top security card to the hand. Then,
//!         ＜Recovery +1＞. (Place the top card of your deck as your top security card.)
//!         [Your Turn] When this Digimon would digivolve into a [Glowing Dawn] trait Digimon
//!         card, by trashing the bottom face-down card from under any of your Tamers, reduce
//!         the cost by 2.
//! Inherited: ＜Barrier＞ (When this Digimon would be deleted in battle, by trashing your top
//!            security card, it isn't deleted.)
//! Security: (none)
//! JA effect: [特殊進化] 〔進化〕特徴「グローイングドーン」を持つLv.3:コスト2
//!            【登場時】【進化時】自分のセキュリティを上から1枚手札に加える。その後、
//!            ≪リカバリー+1≫（自分のデッキの上から1枚をセキュリティの上に置く）。
//!            【自分のターン】このデジモンが特徴「グローイングドーン」を持つデジモンカードに
//!            進化するとき、自分のテイマーの下にある裏向きのカードを下から1枚破棄することで、
//!            支払うコスト-2。
//! JA inherited: ≪防壁≫（このデジモンがバトルで消滅するとき、自分のセキュリティを上から
//!               1枚破棄することで、消滅しない）

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st23_03::WINDOW_GATE;

/// "into a [Glowing Dawn] trait Digimon card" — the window's digivolve-INTO predicate.
fn into_gd_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && glowing_dawn(&d, &crate::card_query::catalog::st23_03::TRAIT_EXACT_1)
}

// [On Play] [When Digivolving] Add your top security card to the hand. Then, ＜Recovery +1＞.
fn security_cycle_then_recovery(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let mut ops = Vec::new();
    // §1-3-2 do-what-you-can: an empty security stack skips the add, never the Recovery.
    if let Some(top) = ctx.game.security_len(p).checked_sub(1) {
        ops.push(Op::MoveToHand {
            player: p,
            zone: CardZone::Security,
            indices: vec![top], // last index = the top of the stack (`Vec` tail = top)
        });
    }
    ops.push(Op::ToSecurityFromDeck { player: p, n: 1 }); // ＜Recovery +1＞
    Ok(Outcome::Sequence(ops))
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
    number: "ST23-03",
    name: "クーガモン",
    card_type: CardType::Digimon,
    form: Form::Champion,
    colors: &[Color::Yellow],
    attribute: Attribute::Virus,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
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
        crate::TypeTrait::MAMMAL,
        crate::TypeTrait::GLOWING_DAWN,
        crate::TypeTrait::BEATBREAK,
    ],
    effect_texts: &[
        EffectText {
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
                "[On Play] [When Digivolving] Add your top security card to the hand. Then, ＜Recovery +1＞. (Place the top card of your deck as your top security card.)",
                "【登場時】【進化時】自分のセキュリティを上から1枚手札に加える。その後、≪リカバリー+1≫（自分のデッキの上から1枚をセキュリティの上に置く）。",
                "【登場時】【進化時】從我方安全區最上面將1張卡片加入手牌。之後，《復活+1》（從我方卡組最上面將1張卡片放置在安全區上面）。",
                "【登场时】【进化时】将我方安防区最上方的1张卡牌加入手牌。此后，《恢复+1》（将我方卡组最上方的1张卡牌置于安防区最上方）。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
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
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_cycle_then_recovery(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_cycle_then_recovery(ctx),
            },
        ),
        Effect::staged(
            When::WouldDigivolve,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &WOULD_DIGIVOLVE_DISCOUNT_STAGES,
            },
        ),
    ],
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

    // A yellow Lv.3 base for the [When Digivolving] path.
    static Y3: CardDef = CardDef {
        number: "T-Y3",
        name: "Yellowthreemon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A [Glowing Dawn] Lv.5 hand card (printed line: yellow Lv.4, cost 3) — the window target.
    static GD5: CardDef = CardDef {
        number: "T-GD5",
        name: "GDFivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        digivolve: &[DigivolveReq {
            colors: &[Color::Yellow],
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
    // A plain yellow Lv.4 — a GD5-line-legal digivolve subject that is NOT Cougarmon.
    static Y4: CardDef = CardDef {
        number: "T-Y4",
        name: "Yellowfourmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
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
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // A marked deck-top card so the Recovery placement is observable.
    static DT: CardDef = CardDef {
        number: "T-DT",
        name: "Decktopmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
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
    static FILLER2: CardDef = CardDef {
        number: "T-FILL2",
        name: "Fillmon Two",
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
        Registry::new(vec![&CARD, &Y3, &Y4, &GD5, &TAM, &DT, &FILLER, &FILLER2])
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 10;
        g
    }

    // [On Play]: the TOP security card (Vec tail) goes to the hand, then the Recovery places
    // the deck top as the new security top (face down). Counts stay level: 2 → 1 → 2.
    #[test]
    fn on_play_adds_top_security_to_hand_then_recovers() {
        let reg = registry();
        let mut g = base_game();
        // Vec order = bottom → top: T-FILL is the bottom card, T-FILL2 the top.
        g.players[0].security = vec!["T-FILL".into(), "T-FILL2".into()];
        g.players[0].hand = vec!["ST23-03".into()];
        g.players[0].deck = vec!["T-FILL".into(), "T-DT".into()]; // T-DT = deck top
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(c.memory, 10 - 4, "play cost 4 paid");
        assert_eq!(
            c.players[0].hand,
            vec!["T-FILL2".to_string()],
            "the TOP security card moved to the hand (owner-visible, §4-7-10)"
        );
        assert_eq!(c.players[0].security.len(), 2, "−1 add, +1 Recovery");
        let top = c.players[0].security.last().expect("a top security card");
        assert!(
            !top.faceup && top.card == "T-DT",
            "the deck top landed face down as the new security top"
        );
        assert_eq!(
            c.players[0].deck.len(),
            1,
            "the Recovery consumed the deck top"
        );
    }

    // §1-3-2 do-what-you-can: with an empty security stack the add does nothing, but the
    // ＜Recovery +1＞ still runs.
    #[test]
    fn on_play_empty_security_still_recovers() {
        let reg = registry();
        let mut g = base_game();
        g.players[0].hand = vec!["ST23-03".into()];
        g.players[0].deck = vec!["T-FILL".into(), "T-DT".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(c.players[0].hand.is_empty(), "nothing to add");
        assert_eq!(c.players[0].security.len(), 1, "the Recovery still ran");
        assert_eq!(c.players[0].deck.len(), 1);
    }

    // [When Digivolving] fires the same body: digivolving a Lv.3 INTO this card cycles
    // security exactly like the play did.
    #[test]
    fn when_digivolving_fires_the_security_cycle() {
        let reg = registry();
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-Y3"]));
        g.players[0].hand = vec!["ST23-03".into()];
        g.players[0].security = vec!["T-FILL2".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(
            c.memory,
            10 - 2,
            "printed line cost 2 (no window on the way IN)"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-FILL2".to_string()),
            "the top security card was added"
        );
        assert_eq!(c.players[0].security.len(), 1, "−1 add, +1 Recovery");
        assert_eq!(c.players[0].deck.len(), 1, "3 − §8-1-3 draw − Recovery = 1");
    }

    // A3 window: digivolving THIS top into a [Glowing Dawn] card on your turn offers the
    // trash-gate; paying it trashes the stored card and the digivolve pays 3 − 2 = 1.
    #[test]
    fn window_reduces_gd_digivolve_by_two_paying_the_trash() {
        let reg = registry();
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["ST23-03"]));
        let mut t = inst(5, &["T-TAM"]);
        t.set_stored_facedown(vec!["T-FILL".into()]);
        g.players[0].battle.push(t);
        g.players[0].hand = vec!["T-GD5".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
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
            vec!["ST23-03", "T-GD5"],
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

    // "When THIS Digimon would digivolve": a Cougarmon standing NEXT TO the digivolving Digimon
    // grants NO discount — the pool-2 cross-instance `WouldDigivolve` sweep polls this box for
    // other subjects too, so the self-iid gate must reject them. Reverting the gate opens the
    // window here (AwaitDecision, not Idle) and prices the digivolve at 1 instead of 3.
    #[test]
    fn bystander_cougarmon_gives_no_discount_to_another_digimon() {
        let reg = registry();
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-Y4"])); // the digivolving Digimon (not Cougarmon)
        g.players[0].battle.push(inst(2, &["ST23-03"])); // bystander Cougarmon
        let mut t = inst(5, &["T-TAM"]);
        t.set_stored_facedown(vec!["T-FILL".into()]); // a payable window cost is available
        g.players[0].battle.push(t);
        g.players[0].hand = vec!["T-GD5".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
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
            vec!["T-Y4", "T-GD5"],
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
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["ST23-03"]));
        let mut t = inst(5, &["T-TAM"]);
        t.set_stored_facedown(vec!["T-FILL".into()]);
        g.players[0].battle.push(t);
        g.players[0].hand = vec!["T-GD5".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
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
}
