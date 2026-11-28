//! ST24-05 GeoGreymon（ジオグレイモン） — Yellow/Red Digimon, Lv.4, DP 6000, play cost 5, Champion,
//! [Dinosaur][DATA SQUAD], Vaccine, rarity U.
//! Digivolve: Yellow/Red Lv.3: Cost 3  + Lv.3 w/[Agumon] in name and [Dinosaur] trait: Cost 2 +
//!            Lv.3 w/[DATA SQUAD] trait: Cost 2 (the [Special Digivolution Condition] lines).
//! Effect: [Special Digivolution Condition]
//!         [Digivolve] Lv.3 w/[Agumon] in name and [Dinosaur] trait: Cost 2
//!         [Digivolve] Lv.3 w/[DATA SQUAD] trait: Cost 2
//!         [On Play] [When Digivolving] If you have 1 or fewer Tamers, you may play 1 Tamer
//!         card with the [DATA SQUAD] trait from your hand without paying the cost.
//! Inherited: [Your Turn] This Digimon gets +2000 DP.
//! Security: (none)
//! JA effect: 【登場時】【進化時】自分のテイマーが1体以下なら、自分の手札から、特徴「セイバーズ」を
//!            持つテイマーカード1枚をコストを支払わず登場できる。
//! JA inherited: 【自分のターン】このデジモンをDP+2000。

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st24_05::PLAY_TAMER_GATE;

/// "a Tamer card with the [DATA SQUAD] trait" — the free-play candidate predicate.
fn ds_tamer_card(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Tamer
        && data_squad(&d, &crate::card_query::catalog::st24_05::TRAIT_EXACT_1)
}

// [On Play] [When Digivolving] If you have 1 or fewer Tamers, you may play 1 [DATA SQUAD]
// Tamer card from your hand without paying the cost.
fn play_tamer_if_few(ctx: &ActivationCtx) -> RunResult {
    // "If you have 1 or fewer Tamers" — count the controller's battle-area Tamer tops
    //.
    let tamer_count = ctx
        .game
        .battle(ctx.controller)
        .filter(|inst| {
            top_card_def(ctx.game, ctx.registry, inst.iid()).is_some_and(|d| d.is_tamer())
        })
        .count();
    if tamer_count > 1 {
        return Ok(Outcome::Nothing);
    }
    play_one_card_from_zones_gated(ctx, &[Zone::Hand], ds_tamer_card, &PLAY_TAMER_GATE)
}

pub static CARD: CardDef = CardDef {
    number: "ST24-05",
    name: "ジオグレイモン",
    card_type: CardType::Digimon,
    form: Form::Champion,
    colors: &[Color::Yellow, Color::Red],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 3,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 3,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        // "Lv.3 w/[Agumon] in name AND [Dinosaur] trait" — one line, both fields AND.
        DigivolveReq {
            colors: &[],
            level: Some(3),
            cost: 2,
            traits: &["恐竜型"],
            trait_fragments: &[],
            name: Some("アグモン"),
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        DigivolveReq {
            colors: &[],
            level: Some(3),
            cost: 2,
            traits: &["セイバーズ"],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
    ],
    traits: &[crate::TypeTrait::DINOSAUR, crate::TypeTrait::DATA_SQUAD],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-3",
        registrations: &[0, 1],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play] [When Digivolving]",
            "【登場時】【進化時】",
            "【登場時】【進化時】",
            "【登场时】【进化时】",
        )),
        text: PromptText::new(
            "[On Play] [When Digivolving] If you have 1 or fewer Tamers, you may play 1 Tamer card with the [DATA SQUAD] trait from your hand without paying the cost.",
            "【登場時】【進化時】自分のテイマーが1体以下なら、自分の手札から、特徴「セイバーズ」を持つテイマーカード1枚をコストを支払わず登場できる。",
            "【登場時】【進化時】若我方馴獸師在1隻以下，從我方手牌中，1張擁有「拯救隊」特徵的馴獸師卡不需耗費消耗值即可登場。",
            "【登场时】【进化时】若我方场上存在的驯兽师不多于1张，则可以从我方的手牌中，不支付费用登场1张拥有“拯救队”特征的驯兽师卡牌。",
        ),
    }],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| play_tamer_if_few(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| play_tamer_if_few(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Dp(2000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static DS_TAMER: CardDef = CardDef {
        number: "T-DST",
        name: "Squadtamer",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::DATA_SQUAD],
        ..CardDef::EMPTY
    };
    // A Tamer WITHOUT the trait — counts toward "1 or fewer" but is never a play candidate.
    static PLAIN_TAMER: CardDef = CardDef {
        number: "T-PT",
        name: "Plaintamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // The special-line source: an "Agumon"-named Lv.3 WITH [Dinosaur] — blue, so neither
    // colour line accepts it (the combined line is the only match: cost 2).
    static AGU_DINO: CardDef = CardDef {
        number: "T-AGUD",
        name: "アグモン博士",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::DINOSAUR],
        ..CardDef::EMPTY
    };
    // An "Agumon"-named Lv.3 WITHOUT [Dinosaur] (and blue, traitless otherwise): NO line
    // accepts it — the one-line AND must not degrade to name-only.
    static AGU_PLAIN: CardDef = CardDef {
        number: "T-AGUP",
        name: "アグモン博士",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn registry() -> Registry {
        Registry::new(vec![
            &CARD,
            &DS_TAMER,
            &PLAIN_TAMER,
            &AGU_DINO,
            &AGU_PLAIN,
            &FILLER,
        ])
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 100;
        g
    }

    // [On Play] with exactly 1 Tamer on the field: the gate offers; the [DATA SQUAD] Tamer
    // enters for FREE (only GeoGreymon's own play cost is paid).
    #[test]
    fn on_play_with_one_tamer_plays_ds_tamer_free() {
        let reg = registry();
        let mut g = base_game();
        g.players[0].battle = vec![inst(5, &["T-PT"])];
        g.players[0].hand = vec!["ST24-05".into(), "T-DST".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        assert_eq!(r, StepResult::AwaitDecision);
        assert_eq!(
            e.decision().and_then(|d| d
                .prompt
                .processing_label
                .clone()
                .or_else(|| d.prompt.label.clone())),
            Some(PLAY_TAMER_GATE.text().clone())
        );
        match e.decision().expect("pick").kind.selection_kind() {
            DecisionKind::ChooseCards { options, .. } => {
                assert_eq!(
                    options,
                    &vec!["T-DST".to_string()],
                    "only the [DATA SQUAD] Tamer qualifies"
                );
            }
            other => panic!("unexpected {other:?}"),
        }
        assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-DST")),
            "the Tamer entered play"
        );
        assert!(c.players[0].hand.is_empty());
        assert_eq!(c.memory, 10 - 5, "GeoGreymon's 5 only — the Tamer was free");
    }

    // 2 Tamers already on the field: the condition fails — no gate at all.
    #[test]
    fn two_tamers_blocks_the_offer() {
        let reg = registry();
        let mut g = base_game();
        g.players[0].battle = vec![inst(5, &["T-PT"]), inst(6, &["T-DST"])];
        g.players[0].hand = vec!["ST24-05".into(), "T-DST".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle,
            "no decision is offered"
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-DST".to_string())
        );
        assert_eq!(c.players[0].battle.len(), 3, "only GeoGreymon was added");
    }

    // No [DATA SQUAD] Tamer card in hand: nothing to play — silent skip (a plain Tamer in
    // hand is not a candidate).
    #[test]
    fn no_candidate_in_hand_asks_nothing() {
        let reg = registry();
        let mut g = base_game();
        g.players[0].hand = vec!["ST24-05".into(), "T-PT".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        assert!(
            e.committed().players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-PT".to_string())
        );
    }

    // [When Digivolving] via the combined special line: an "Agumon"-named [Dinosaur] Lv.3
    // (blue — no colour line) digivolves for 2 and the same body offers the Tamer play.
    #[test]
    fn digivolves_via_the_combined_name_and_trait_line() {
        let reg = registry();
        let mut g = base_game();
        g.players[0].battle = vec![inst(1, &["T-AGUD"])];
        g.players[0].hand = vec!["ST24-05".into(), "T-DST".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        // One satisfied line (cost 2) → no mode prompt; straight to the box's gate.
        assert_eq!(r, StepResult::AwaitDecision);
        assert_eq!(
            e.decision().and_then(|d| d
                .prompt
                .processing_label
                .clone()
                .or_else(|| d.prompt.label.clone())),
            Some(PLAY_TAMER_GATE.text().clone()),
            "[When Digivolving] fired the same body"
        );
        assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0].battle[0].stack(),
            vec!["T-AGUD", "ST24-05"],
            "digivolved via the combined line"
        );
        assert_eq!(
            c.memory,
            10 - 2,
            "the combined line costs 2 (not the colour 3)"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-DST")),
            "the free Tamer entered play"
        );
    }

    // The one-line AND: an "Agumon"-named Lv.3 WITHOUT [Dinosaur] satisfies NO line at all —
    // the digivolve is an illegal no-op (the name alone must not light the combined line).
    #[test]
    fn name_without_trait_satisfies_no_line() {
        let reg = registry();
        let mut g = base_game();
        g.players[0].battle = vec![inst(1, &["T-AGUP"])];
        g.players[0].hand = vec!["ST24-05".into()];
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
            c.players[0].battle[0].stack(),
            vec!["T-AGUP"],
            "no digivolve happened"
        );
        assert_eq!(c.memory, 10, "nothing paid");
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"ST24-05".to_string())
        );
    }

    // Inherited [Your Turn] +2000 DP: on the controller's turn only.
    #[test]
    fn inherited_dp_only_on_your_turn() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0].battle = vec![inst(1, &["ST24-05", "T-FILL"])];
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 5000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            5000,
            "3000 + inherited 2000 on your turn"
        );
        g.turn = 1;
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 3000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            3000,
            "no inherited bonus on the opponent's turn"
        );
    }
}
