//! ST21-08 Togemon（トゲモン） — Green Digimon, Lv.4, DP 4000, play cost 4, Champion,
//! [Vegetation/ADVENTURE], Data.
//! Digivolve: (a) [Special Digivolution Condition] Lv.3 w/[ADVENTURE] trait: Cost 2 (effect text)
//!            (b) Green Lv.3: Cost 2 (the printed cost-area line. An earlier pass
//!                dropped it, believing the crawler had garbled the cost to 0; nothing was
//!                garbled — a promo printing was overwriting this card's base row).
//! Effect: [Special Digivolution Condition] [Digivolve] Lv.3 w/[ADVENTURE] trait: Cost 2
//!         [On Play] [When Digivolving] If your Tamers with the [ADVENTURE] trait have 3 or more
//!         total colors, this Digimon may digivolve into a Digimon card with the [ADVENTURE]
//!         trait in the hand without paying the cost.
//! Inherited: [All Turns] This Digimon gets +1000 DP.
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st21_08::FREE_DIGIVOLVE_GATE;
use crate::decision::prompt::catalog::st21_08::FREE_DIGIVOLVE_PICK;

// [On Play] [When Digivolving] If your [ADVENTURE] Tamers have 3+ total colors, this Digimon may
// digivolve into an [ADVENTURE] Digimon card in the hand without paying the cost.
fn free_digivolve(ctx: &ActivationCtx) -> RunResult {
    let Some(host) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if tamer_total_colors(ctx.game, ctx.registry, ctx.controller, |d| {
        adventure(d, &crate::card_query::catalog::st21_08::TRAIT_EXACT_1)
    }) < 3
    {
        return Ok(Outcome::Nothing);
    }
    // Use the executor's requirement query; the discount does not waive eligibility.
    let cands = ctx.blast_digivolve_candidates(&host, CardZone::Hand, &|d| {
        d.printed_card_type() == CardType::Digimon
            && adventure(&d, &crate::card_query::catalog::st21_08::TRAIT_EXACT_1)
    });
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&FREE_DIGIVOLVE_GATE, |ctx| {
        let Some(&pick) = ctx
            .pick_from_cards_prompt(
                cands
                    .iter()
                    .filter_map(|&i| ctx.game.own_hand().get(i).cloned())
                    .collect(),
                1,
                1,
                &FREE_DIGIVOLVE_PICK,
            )?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some(into) = cands.get(pick).cloned() else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::BlastDigivolve {
            target: host,
            hand_index: into,
            payment: Payment::WithoutPaying,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "ST21-08",
    name: "トゲモン",
    card_type: CardType::Digimon,
    form: Form::Champion,
    colors: &[Color::Green],
    attribute: Attribute::Data,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[
        DigivolveReq {
            colors: &[],
            level: Some(3),
            cost: 2,
            traits: &["アドベンチャー"],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        // The printed cost-area line, once dropped as "the crawler garbled the cost to 0".
        // Nothing was garbled: a promo printing was overwriting this card's base row.
        DigivolveReq {
            colors: &[Color::Green],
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
    ],
    traits: &[crate::TypeTrait::VEGETATION, crate::TypeTrait::ADVENTURE],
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
            "[On Play] [When Digivolving] If your Tamers with the [ADVENTURE] trait have 3 or more total colors, this Digimon may digivolve into a Digimon card with the [ADVENTURE] trait in the hand without paying the cost.",
            "【登場時】【進化時】特徴に「アドベンチャー」を持つ自分のテイマーの色合計が3色以上なら、このデジモンを手札の特徴に「アドベンチャー」を持つデジモンカードにコストを支払わずに進化できる。",
            "【登場時】【進化時】若我方擁有「大冒險」特徵的馴獸師顏色合計在3色以上，此數碼寶貝不需耗費消耗值即可進化成手牌中擁有「大冒險」特徵的數碼寶貝卡。",
            "【登场时】【进化时】若我方拥有“大冒险”特征的驯兽师的颜色合计为3种或更多，则可以不支付费用将此数码宝贝进化成手牌中拥有“大冒险”特征的数码宝贝卡牌。",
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
                run: |ctx| free_digivolve(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| free_digivolve(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Dp(1000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A dual-colour [ADVENTURE] Tamer — contributes BOTH colours to the total.
    static TAMER_RY: CardDef = CardDef {
        number: "T-TRY",
        name: "Dualtamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red, Color::Yellow],
        play_cost: CardNumber::new(2),
        traits: &[crate::TypeTrait::ADVENTURE],
        ..CardDef::EMPTY
    };
    static TAMER_R: CardDef = CardDef {
        number: "T-TR",
        name: "Redtamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(2),
        traits: &[crate::TypeTrait::ADVENTURE],
        ..CardDef::EMPTY
    };
    static TAMER_G: CardDef = CardDef {
        number: "T-TG",
        name: "Greentamer",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        play_cost: CardNumber::new(2),
        traits: &[crate::TypeTrait::ADVENTURE],
        ..CardDef::EMPTY
    };
    // A non-[ADVENTURE] Tamer of a FOURTH colour — must NOT count toward the total.
    static TAMER_B_PLAIN: CardDef = CardDef {
        number: "T-TB",
        name: "Bluetamer",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // An [ADVENTURE] Lv.5 whose line accepts a Lv.4 w/[ADVENTURE] — the free-digivolve target.
    static ADV5: CardDef = CardDef {
        number: "T-AD5",
        name: "Advultimate",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        digivolve: &[DigivolveReq {
            colors: &[],
            level: Some(4),
            cost: 3,
            traits: &["アドベンチャー"],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        }],
        traits: &[crate::TypeTrait::ADVENTURE],
        ..CardDef::EMPTY
    };
    // An [ADVENTURE] Digimon whose line does NOT accept a Lv.4 — must be filtered out.
    static ADV_BADLINE: CardDef = CardDef {
        number: "T-BAD",
        name: "Badlinemon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        digivolve: &[DigivolveReq {
            colors: &[],
            level: Some(5),
            cost: 4,
            traits: &["アドベンチャー"],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        }],
        traits: &[crate::TypeTrait::ADVENTURE],
        ..CardDef::EMPTY
    };
    // An [ADVENTURE] Lv.3 source for the printed trait digivolve line.
    static ADV_RK: CardDef = CardDef {
        number: "T-ARK",
        name: "Advrookie",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::ADVENTURE],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-F",
        name: "Filler",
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

    // DISTINCT colours, not Tamer count: red+yellow dual + red mono = 2 colours (the blue
    // NON-[ADVENTURE] Tamer must not count) → the gate fails and the whole box silently skips.
    #[test]
    fn gate_fails_below_three_total_colors() {
        let reg = Registry::new(vec![&CARD, &TAMER_RY, &TAMER_R, &TAMER_B_PLAIN, &ADV5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 10;
        g.players[0].battle = vec![
            inst(2, &["T-TRY"]),
            inst(3, &["T-TR"]),
            inst(4, &["T-TB"]), // 4th colour but not [ADVENTURE] → excluded
        ];
        g.players[0].hand = vec!["ST21-08".into(), "T-AD5".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle,
            "2 total colors ⇒ no gate, no pick"
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-AD5".to_string()),
            "no free digivolve happened"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("ST21-08"))
        );
    }

    // 3 total colours (red+yellow dual + green mono) → [On Play] offers the gated free
    // digivolve; only the hand card whose line accepts the Lv.4 top is offered; the digivolve
    // costs no memory and draws 1 (§8-1-3).
    #[test]
    fn on_play_free_digivolves_into_adventure_hand_card_at_three_colors() {
        let reg = Registry::new(vec![
            &CARD,
            &TAMER_RY,
            &TAMER_G,
            &ADV5,
            &ADV_BADLINE,
            &FILLER,
        ]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 10;
        g.players[0].battle = vec![inst(2, &["T-TRY"]), inst(3, &["T-TG"])];
        g.players[0].hand = vec!["ST21-08".into(), "T-AD5".into(), "T-BAD".into()];
        g.players[0].deck = vec!["T-F".into(), "T-F".into()]; // for the §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut seen: Vec<&str> = Vec::new();
        while r == StepResult::AwaitDecision {
            let d = e.decision().expect("decision");
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    seen.push("gate");
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseCards { options, .. } => {
                    seen.push("pick");
                    assert_eq!(
                        options,
                        vec!["T-AD5".to_string()],
                        "only the line-compatible [ADVENTURE] card is offered (T-BAD's line \
                         rejects a Lv.4)"
                    );
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(seen, vec!["pick"], "one optional selection");
        let c = e.committed();
        let toge = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack().contains(&"ST21-08".to_string()))
            .expect("the digivolved stack");
        assert_eq!(
            toge.stack_top().map(String::as_str),
            Some("T-AD5"),
            "Togemon digivolved into the Lv.5"
        );
        assert_eq!(
            c.memory, 1,
            "only the play cost 4 was paid — the digivolve was free"
        );
        assert!(
            !c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-AD5".to_string())
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-BAD".to_string())
        );
        assert_eq!(
            c.players[0].deck.len(),
            1,
            "the §8-1-3 digivolve draw happened"
        );
    }

    // box #1 [When Digivolving] (real drive, ACCEPTING the gate): declining leaves the box with no
    // op at all, so the accepting path is what actually exercises it.
    #[test]
    fn when_digivolving_accepted_gate_free_digivolves_into_adventure_hand_card() {
        let reg = Registry::new(vec![&CARD, &TAMER_RY, &TAMER_G, &ADV5, &ADV_RK, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 10;
        g.players[0].battle = vec![
            inst(1, &["T-ARK"]), // Lv.3 w/[ADVENTURE] — satisfies the printed trait line
            inst(2, &["T-TRY"]),
            inst(3, &["T-TG"]), // 3 total [ADVENTURE]-Tamer colours → the gate opens
        ];
        g.players[0].hand = vec!["ST21-08".into(), "T-AD5".into()];
        g.players[0].deck = vec!["T-F".into(), "T-F".into(), "T-F".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone()
            {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // accept the "may"
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let toge = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("the stack");
        assert_eq!(
            toge.stack(),
            vec![
                "T-ARK".to_string(),
                "ST21-08".to_string(),
                "T-AD5".to_string()
            ],
            "[When Digivolving] chained a second, FREE digivolve on top of Togemon"
        );
        assert_eq!(
            c.memory, 3,
            "only the printed trait line's cost 2 was paid — the chained digivolve was free"
        );
        assert!(
            !c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-AD5".to_string())
        );
    }

    // The printed trait line (Lv.3 w/[ADVENTURE]: cost 2 — the 勘誤 line) works as a real
    // digivolve action, [When Digivolving] fires the same body, and declining the gate is a no-op.
    #[test]
    fn when_digivolving_offers_gate_and_decline_is_noop() {
        let reg = Registry::new(vec![&CARD, &TAMER_RY, &TAMER_G, &ADV5, &ADV_RK, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 10;
        g.players[0].battle = vec![
            inst(1, &["T-ARK"]), // Lv.3 w/[ADVENTURE] — satisfies the printed trait line
            inst(2, &["T-TRY"]),
            inst(3, &["T-TG"]),
        ];
        g.players[0].hand = vec!["ST21-08".into(), "T-AD5".into()];
        g.players[0].deck = vec!["T-F".into(), "T-F".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut saw_gate = false;
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            if e.decision()
                .is_some_and(|d| matches!(d.kind, DecisionKind::Optional { .. }))
                && (true)
            {
                saw_gate = true;
                r = e.resume(Answer::Optional(None));
                continue;
            }
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    saw_gate = true;
                    e.answer_choice(Answer::Bool(false)) // decline the "may"
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(crate::card_test_choices::first_complete_selection(
                    &e.decision().unwrap().kind,
                )),
            };
        }
        assert!(
            saw_gate,
            "[When Digivolving] offered the free-digivolve gate"
        );
        let c = e.committed();
        let toge = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("the stack");
        assert_eq!(
            toge.stack_top().map(String::as_str),
            Some("ST21-08"),
            "declined ⇒ Togemon stays the top"
        );
        assert_eq!(c.memory, 3, "the printed trait line cost 2 was paid");
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-AD5".to_string()),
            "no free digivolve happened"
        );
    }

    // Box coverage: effect[1] `[When Digivolving]` — the sibling above DECLINES the gate,
    // so the box returned `Nothing` and never produced an op. This one ACCEPTS it.
    #[test]
    fn when_digivolving_accepts_the_free_digivolve() {
        let reg = Registry::new(vec![&CARD, &TAMER_RY, &TAMER_G, &ADV5, &ADV_RK, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 10;
        g.players[0].battle = vec![
            inst(1, &["T-ARK"]), // Lv.3 w/[ADVENTURE] — satisfies the printed trait line
            inst(2, &["T-TRY"]),
            inst(3, &["T-TG"]),
        ];
        g.players[0].hand = vec!["ST21-08".into(), "T-AD5".into()];
        g.players[0].deck = vec!["T-F".into(); 4]; // two §8-1-3 draws
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[
                Answer::Optional(Some(Box::new(Answer::Indices(vec![0])))), // the only line-compatible [ADVENTURE] hand card
            ],
        );
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("T-AD5"),
            "Togemon digivolved on into the Lv.5"
        );
        assert_eq!(
            c.memory,
            5 - 2,
            "only the printed trait line cost 2 was paid — the second digivolution was free"
        );
        assert!(
            !c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-AD5".to_string())
        );
    }

    // Inherited [All Turns] +1000 DP — live on BOTH players' turns.
    #[test]
    fn inherited_all_turns_plus_1000_dp() {
        let reg = Registry::new(vec![&CARD, &ADV5]);
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, &["ST21-08", "T-AD5"]));
        g.turn = 0;
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            8000,
            "your turn: 7000 + 1000"
        );
        g.turn = 1;
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            8000,
            "opponent's turn too ([All Turns])"
        );
    }
}
