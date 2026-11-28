//! EX8-029 Aegisdramon（イージスドラモン） — digimon / blue·black·yellow / Lv.7 / DP 15000 / play 15 / Mega / Vaccine / [Cyborg]·[DS].
//! Digivolve: colors blue·black·yellow; cost 5; level 6.
//! Effect: [特殊進化] 〔ジョグレス〕青/紫Lv.6+黒/黄Lv.6:コスト0〔ジョグレス〕「プレシオモン」+名称に「シードラモン」を含むLv.5:コスト0
//! 【進化時】登場コスト合計14まで、相手のデジモンをデッキの下に戻す。ジョグレス進化していたなら、このデジモンの進化元から、特徴に「DS」を持つカードを登場コスト合計12まで、コストを支払わずに登場できる。【お互いのターン】メモリーが1以上の間、特徴に「DS」を持つ自分のデジモン全ては相手のデジモンの効果を受けない。メモリーが1以下の間、相手のデジモン全ての【登場時】効果は発揮しない。〈ルール〉特徴:タイプ「水棲型」を持つ。
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex8_029::PLAY_UNDER_PICK;
use crate::decision::prompt::catalog::ex8_029::RETURN_PICK;

/// A field Digimon whose TOP has the [DS] trait — the immunity recipient predicate.
fn ds_digimon(def: &FieldCard<'_>, _inst: CardInstanceRead<'_>) -> bool {
    def.is_digimon() && crate::card_query::catalog::ex8_029::TRAIT_EXACT_1.matches(&def)
}

/// A field Digimon (any opponent field Digimon) — the [On Play] restriction recipient predicate.
fn opp_field_digimon(def: &FieldCard<'_>, _inst: CardInstanceRead<'_>) -> bool {
    def.is_digimon()
}

/// persistent[0] grant: while THIS controller has memory ≥ 1 (Q3898), your [DS] Digimon aren't
/// affected by opponent Digimon effects. Reads only static `game.memory` → recursion-safe.
fn immune_while_memory_condition(pctx: &PersistentCtx) -> bool {
    memory_from(pctx.game, pctx.controller) >= 1
}

/// persistent[1] grant: while THIS controller has memory ≤ 1 (Q3899), no opponent Digimon can activate
/// [On Play] effects. Reads only static `game.memory` → recursion-safe.
fn opp_cant_on_play_while_low_memory_condition(pctx: &PersistentCtx) -> bool {
    memory_from(pctx.game, pctx.controller) <= 1
}

/// `[When Digivolving]`: return up to 14 play-cost's total worth of opponent Digimon to the deck
/// bottom, then a DNA digivolution may play up to 12 total play cost of [DS] under-cards for free.
fn when_digivolving_return_14(ctx: &Ctx) -> RunResult {
    let pool = ctx.all_digimons(Filter::opponent_digimon());
    let chosen = if pool.is_empty() {
        Vec::new()
    } else {
        ctx.pick_from_iids_sum_capped_play_cost_prompt(pool, 14, &RETURN_PICK)?
    };
    let returns: Vec<Op> = Simultaneous::ReturnToDeck {
        targets: chosen,
        top: false,
    }
    .into_ops();
    if returns.is_empty() {
        return dna_play_ds_under(ctx);
    }
    Ok(Outcome::then_sequence(returns, |ctx, _applied| {
        dna_play_ds_under(ctx)
    }))
}

fn dna_play_ds_under(ctx: &Ctx) -> RunResult {
    if !matches!(ctx.event.clone(), Event::Digivolved { dna: true, .. }) {
        return Ok(Outcome::Nothing);
    }
    let Some(host) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let mut stack_indices = ctx.for_play(
        ctx.controller,
        CardZone::Under,
        ctx.choose_under_cards_sum_capped_play_cost_prompt(
            &host,
            |d| {
                d.is_digimon_card()
                    && crate::card_query::catalog::ex8_029::TRAIT_EXACT_1.matches(&d)
            },
            12,
            &PLAY_UNDER_PICK,
        ),
    )?;
    stack_indices.sort_unstable_by_key(|card| std::cmp::Reverse(card.position()));
    Ok(Outcome::Sequence(
        Simultaneous::PlayWithoutPaying {
            sources: stack_indices
                .into_iter()
                .map(|card| PlaySource::Under { card })
                .collect(),
            trigger_on_play: true,
            enters_suspended: false,
            then_grant: None,
        }
        .into_ops(),
    ))
}

pub static CARD: CardDef = CardDef {
    number: "EX8-029",
    name: "イージスドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue, Color::Black, Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(7),
    dp: CardNumber::new(15000),
    play_cost: CardNumber::new(15),
    digivolve: &[
        // §4-24: printed Blue・Black・Yellow Lv.6 Cost 5 = three single-colour OR lines.
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(6),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(6),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(6),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
    ],
    // [DNA Digivolve] Blue/purple Lv.6 + black/yellow Lv.6: Cost 0 = {Blue,Purple}×{Black,Yellow} = 4
    // `DnaReq` (single-colour spec). Line 5 = "[Plesiomon] + Lv.5 w/[Seadramon] in name: Cost 0",
    // its per-side names carried by the index-aligned NEW-3 `dna_card_reqs` entry.
    dna: &[
        DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Blue),
                level: Some(6),
            },
            right: DnaSourceSpec {
                color: Some(Color::Black),
                level: Some(6),
            },
            cost: 0,
        },
        DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Blue),
                level: Some(6),
            },
            right: DnaSourceSpec {
                color: Some(Color::Yellow),
                level: Some(6),
            },
            cost: 0,
        },
        DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Purple),
                level: Some(6),
            },
            right: DnaSourceSpec {
                color: Some(Color::Black),
                level: Some(6),
            },
            cost: 0,
        },
        DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Purple),
                level: Some(6),
            },
            right: DnaSourceSpec {
                color: Some(Color::Yellow),
                level: Some(6),
            },
            cost: 0,
        },
        // "[Plesiomon] + Lv.5 w/[Seadramon] in name: Cost 0" — names on `dna_card_reqs[4]`.
        DnaReq {
            left: DnaSourceSpec {
                color: None,
                level: None,
            },
            right: DnaSourceSpec {
                color: None,
                level: Some(5),
            },
            cost: 0,
        },
    ],
    // Index-aligned with `dna`: the 4 colour lines are name-free; line 5 is the named line —
    // brackets-only "[Plesiomon]" is §2-3-1-2 EXACT (a [Plesiomon (X Antibody)] must NOT fill
    // it), "w/[Seadramon] in name" is §2-3-1-3 CONTAINS.
    dna_card_reqs: &[
        [None, None],
        [None, None],
        [None, None],
        [None, None],
        [
            Some(DnaCardReq::Is("プレシオモン")),
            Some(DnaCardReq::Contains("シードラモン")),
        ],
    ],
    traits: &[crate::TypeTrait::CYBORG, crate::TypeTrait::DS],
    rule_traits: &["水棲型"],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Digivolving]",
            "【進化時】",
            "【進化時】",
            "【进化时】",
        )),
        text: PromptText::new(
            "[When Digivolving] Return up to 14 play cost's total worth of your opponent's Digimon to the bottom of the deck. If DNA digivolving, you may play up to 12 play cost's total worth of [DS] trait cards from this Digimon's digivolution cards without paying the costs.",
            "【進化時】登場コスト合計14まで、相手のデジモンをデッキの下に戻す。ジョグレス進化していたなら、このデジモンの進化元から、特徴に「DS」を持つカードを登場コスト合計12まで、コストを支払わずに登場できる。",
            "【進化時】將對方合計在登場消耗值14以內的數碼寶貝放回卡組下面。若進行合體進化，從此數碼寶貝的進化元中，擁有「DS」特徵合計在登場消耗值12以內的卡片不需耗費消耗值即可登場。",
            "【进化时】将对方登场费用合计最多为14的数码宝贝放回到其卡组最下方。若进行了合步进化，则可以从此数码宝贝的进化源中，不支付费用登场拥有“DS”特征且登场费用合计最多为12的卡牌。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_digivolving_return_14(ctx),
        },
    )],
    persistent: &[
        // [All Turns] memory≥1: your [DS] Digimon aren't affected by opponent Digimon effects.
        Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::YourInstanceMatching(ds_digimon),
            turn: TurnScope::Always,
            apply: PersistentApply::Conditional {
                condition: immune_while_memory_condition,
                grants: &[Modifier::Immune(Immunity::OpponentDigimonEffects)],
            },
        },
        // [All Turns] memory≤1: no opponent Digimon can activate [On Play] effects.
        Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::OpponentInstanceMatching(opp_field_digimon),
            turn: TurnScope::Always,
            apply: PersistentApply::Conditional {
                condition: opp_cant_on_play_while_low_memory_condition,
                grants: &[Modifier::Restrict(Restriction::OnPlayEffects)],
            },
        },
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP_LOW: CardDef = CardDef {
        number: "T-OPPL",
        name: "OppLowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP_HIGH: CardDef = CardDef {
        number: "T-OPPH",
        name: "OppHighmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(7),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(15),
        ..CardDef::EMPTY
    };
    static MY_DS: CardDef = CardDef {
        number: "T-MYDS",
        name: "Mydsmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        traits: &[crate::TypeTrait::DS],
        ..CardDef::EMPTY
    };
    static MY_PLAIN: CardDef = CardDef {
        number: "T-MYP",
        name: "Myplainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    /// A blue Lv.6 for Aegisdramon to digivolve off (its printed Blue Lv.6 line, cost 5).
    static BLUE6: CardDef = CardDef {
        number: "T-B6",
        name: "Blue6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static DS_BLUE6: CardDef = CardDef {
        number: "T-DSB6",
        name: "DsBlue6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(6),
        traits: &[crate::TypeTrait::DS],
        ..CardDef::EMPTY
    };
    static DS_BLACK6: CardDef = CardDef {
        number: "T-DSK6",
        name: "DsBlack6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(6),
        traits: &[crate::TypeTrait::DS],
        ..CardDef::EMPTY
    };

    // Regression: the named line "[Plesiomon] + Lv.5 w/[Seadramon] in name" is live —
    // a Lv.6+Lv.5 pair can DNA into Aegisdramon ONLY through it (every colour line needs two
    // Lv.6s). Revert the 5th `DnaReq` + `dna_card_reqs` → the pair is rejected → this fails; and a
    // Lv.5 NOT named [Seadramon] stays rejected (the names are load-bearing, not the levels).
    #[test]
    fn dna_named_line_plesiomon_plus_seadramon_lv5() {
        static PLESIOMON: CardDef = CardDef {
            number: "T-PLES",
            name: "プレシオモン",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(6),
            dp: CardNumber::new(12000),
            play_cost: CardNumber::new(12),
            ..CardDef::EMPTY
        };
        static MEGASEA: CardDef = CardDef {
            number: "T-MSEA",
            name: "メガシードラモン",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(5),
            dp: CardNumber::new(7000),
            play_cost: CardNumber::new(7),
            ..CardDef::EMPTY
        };
        static WHAMON5: CardDef = CardDef {
            number: "T-WHA",
            name: "ホエーモン",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(5),
            dp: CardNumber::new(7000),
            play_cost: CardNumber::new(7),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &PLESIOMON, &MEGASEA, &WHAMON5, &BLUE6]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 5;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, &["T-PLES"]));
        g.players[0].battle.push(inst(2, &["T-MSEA"]));
        g.players[0].hand = vec!["EX8-029".into()];
        g.players[0].deck = vec!["T-B6".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::DnaDigivolve {
            player: 0,
            hand_idx: 0,
            sources: [1, 2],
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)), // decline the optional halves
            };
        }
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("EX8-029")),
            "[Plesiomon] + Lv.5 w/[Seadramon] in name DNA-digivolves via the named line"
        );
        // Negative: a Lv.5 NOT named [Seadramon] does not satisfy any line.
        let mut g2 = Game::new();
        g2.turn = 0;
        g2.phase = Phase::Main;
        g2.turn_count = 8;
        g2.memory = 5;
        g2.next_iid = 100;
        g2.players[0].battle.push(inst(1, &["T-PLES"]));
        g2.players[0].battle.push(inst(2, &["T-WHA"]));
        g2.players[0].hand = vec!["EX8-029".into()];
        g2.players[0].deck = vec!["T-B6".into(); 3];
        let mut e2 = Engine::new(g2, &reg);
        let r2 = e2.act(Action::DnaDigivolve {
            player: 0,
            hand_idx: 0,
            sources: [1, 2],
        });
        assert!(
            e2.committed().players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"EX8-029".to_string()),
            "a Lv.5 not named [Seadramon] is rejected (r={r2:?})"
        );
    }

    // Regression: brackets-only "[Plesiomon]" is the §2-3-1-2 EXACT name — the pool's
    // real BT15-032 [Plesiomon (X Antibody)] (no alias back to [Plesiomon]) must NOT fill the
    // side. Revert `DnaCardReq::Is` to `Contains` on this card → the pair fuses → this fails.
    #[test]
    fn dna_named_line_rejects_plesiomon_x_antibody() {
        // Mirrors the real BT15-032: a distinct printed name that strictly CONTAINS "Plesiomon".
        static PLES_X: CardDef = CardDef {
            number: "T-PLESX",
            name: "プレシオモンX抗体",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(6),
            dp: CardNumber::new(12000),
            play_cost: CardNumber::new(12),
            ..CardDef::EMPTY
        };
        static MEGASEA: CardDef = CardDef {
            number: "T-MSEA",
            name: "メガシードラモン",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(5),
            dp: CardNumber::new(7000),
            play_cost: CardNumber::new(7),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &PLES_X, &MEGASEA, &BLUE6]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 5;
        g.next_iid = 100;
        // Lv.6 + Lv.5 — every colour line needs two Lv.6s, so only the named line is in question.
        g.players[0].battle.push(inst(1, &["T-PLESX"]));
        g.players[0].battle.push(inst(2, &["T-MSEA"]));
        g.players[0].hand = vec!["EX8-029".into()];
        g.players[0].deck = vec!["T-B6".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::DnaDigivolve {
            player: 0,
            hand_idx: 0,
            sources: [1, 2],
        });
        // Drain to Idle so a WRONGLY-accepted fusion cannot hide behind a pending decision
        // (`committed()` on a stalled run is the pre-action state — a vacuous pass).
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![])),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![])),
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            e.committed().players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"EX8-029".to_string()),
            "[Plesiomon (X Antibody)] does not satisfy the exact [Plesiomon] side"
        );
    }

    // [When Digivolving]: return up to 14 play cost's total of opponent Digimon. The cost-15
    // opponent Digimon alone exceeds the 14 cap, so only the cost-4 one is returnable here.
    #[test]
    fn returns_up_to_14_play_cost_of_opponent() {
        let reg = Registry::new(vec![&CARD, &OPP_LOW, &OPP_HIGH, &BLUE6, &DS_BLUE6]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-DSB6"]));
        g.players[0].hand = vec!["EX8-029".into()];
        g.players[0].deck = vec!["T-B6".into()]; // §8-1-3 digivolve draw
        g.players[1].battle.push(inst(2, &["T-OPPL"])); // cost 4 (returnable)
        g.players[1].battle.push(inst(3, &["T-OPPH"])); // cost 15 (> 14, not by itself)
        g.players[1].deck = vec!["T-OPPL".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Iids(vec![2])],
        );
        let c = e.committed();
        assert!(!c.players[1].battle.iter().any(|i| i.iid == 2));
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 3),
            "the cost-15 Digimon is above the cap"
        );
        assert_eq!(
            c.players[1].deck.first().map(|card| card.as_str()),
            Some("T-OPPL"),
            "returned to the BOTTOM of the deck"
        );
        assert_eq!(
            c.players[0].battle.len(),
            1,
            "a non-DNA digivolution does not play its [DS] source"
        );
    }

    #[test]
    fn dna_returns_before_playing_ds_under_cards_within_total_twelve() {
        let reg = Registry::new(vec![&CARD, &DS_BLUE6, &DS_BLACK6, &OPP_LOW, &BLUE6]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-DSB6"]));
        g.players[0].battle.push(inst(2, &["T-DSK6"]));
        g.players[0].hand = vec!["EX8-029".into()];
        g.players[0].deck = vec!["T-B6".into(); 3];
        g.players[1].battle.push(inst(10, &["T-OPPL"]));
        g.players[1].deck = vec!["T-OPPL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::DnaDigivolve {
            player: 0,
            hand_idx: 0,
            sources: [1, 2],
        });
        for _ in 0..20 {
            if r != StepResult::AwaitDecision {
                break;
            }
            let d = e.decision().expect("decision").clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::ChooseDigimonSumCapped { .. }
                    if d.prompt.label.as_ref() == Some(&RETURN_PICK) =>
                {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChooseCardsSumCapped { .. }
                    if d.prompt.label.as_ref() == Some(&PLAY_UNDER_PICK) =>
                {
                    e.answer_choice(Answer::Indices(vec![0, 1]))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(!c.players[1].battle.iter().any(|i| i.iid == 10));
        assert_eq!(
            c.players[1].deck.first().map(|card| card.as_str()),
            Some("T-OPPL")
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .filter(|i| {
                    matches!(i.stack_top().map(String::as_str), Some("T-DSB6" | "T-DSK6"))
                })
                .count(),
            2,
            "both legal [DS] materials play only after the return step"
        );
    }

    #[test]
    fn source_budget_rejects_invalid_sets_and_preserves_real_slots_across_restore() {
        let reg = Registry::new(vec![&CARD, &DS_BLUE6, &DS_BLACK6, &MY_PLAIN]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0]
            .battle
            .push(inst(1, &["T-DSB6", "T-MYP", "T-DSB6"]));
        g.players[0].battle.push(inst(2, &["T-DSK6"]));
        g.players[0].hand = vec!["EX8-029".into()];
        g.players[0].deck = vec!["T-MYP".into(); 3];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::DnaDigivolve {
                player: 0,
                hand_idx: 0,
                sources: [1, 2]
            }),
            StepResult::AwaitDecision
        );
        let decision = e.decision().unwrap();
        let DecisionKind::ChooseCardsSumCapped {
            options,
            values,
            cap,
            positions,
            piles,
            ..
        } = &decision.kind
        else {
            panic!("expected source budget: {:?}", decision.kind);
        };
        assert_eq!(options.len(), 3);
        assert_eq!(values, &[6, 6, 6]);
        assert_eq!(*cap, 12);
        assert_eq!(positions.len(), 3);
        assert!(positions.windows(2).any(|w| w[1] - w[0] > 1));
        assert_eq!(piles.len(), 3);
        e = Engine::restore(
            serde_json::from_str(&serde_json::to_string(&e.snapshot()).unwrap()).unwrap(),
            &reg,
        );
        for invalid in [vec![0, 1, 2], vec![0, 0], vec![3]] {
            assert_eq!(
                e.answer_choice(Answer::Indices(invalid)),
                StepResult::AwaitDecision
            );
            assert_eq!(e.committed().players[0].battle.len(), 2);
        }
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![0, 2])),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(c.players[0].battle.len(), 3);
        for number in ["T-DSB6", "T-DSK6"] {
            assert_eq!(
                c.players[0]
                    .battle
                    .iter()
                    .filter(|i| i.stack_top().is_some_and(|card| card == number))
                    .count(),
                1,
                "must play the selected card {number}"
            );
        }
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().is_some_and(|card| card == "EX8-029"))
            .unwrap();
        assert_eq!(host.stack(), &["T-DSB6", "T-MYP", "EX8-029"]);
    }

    // [All Turns] memory≥1: your [DS] Digimon are immune to opponent effects; a non-[DS] friendly is
    // NOT; and at memory ≤ 0 the immunity is off. Revert-proof for the `>= 1` gate + the [DS] scope.
    #[test]
    fn ds_immune_only_while_memory() {
        let reg = Registry::new(vec![&CARD, &MY_DS, &MY_PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX8-029"]));
        g.players[0].battle.push(inst(2, &["T-MYDS"])); // your [DS] Digimon
        g.players[0].battle.push(inst(3, &["T-MYP"])); // your non-[DS] Digimon
        g.memory = 2; // p0-signed: memory_from(p0) = 2 >= 1
        assert!(
            crate::collect_modifiers(&g, &reg, 2)
                .contains(&Modifier::Immune(Immunity::OpponentDigimonEffects)),
            "your [DS] Digimon is immune while you hold 1+ memory"
        );
        assert!(
            !crate::collect_modifiers(&g, &reg, 3)
                .contains(&Modifier::Immune(Immunity::OpponentDigimonEffects)),
            "your non-[DS] Digimon is NOT immune ([DS]-scoped)"
        );
        // Memory swings to opponent's side (memory_from(p0) = -3 < 1) → the immunity is off.
        g.memory = -3;
        assert!(
            !crate::collect_modifiers(&g, &reg, 2)
                .contains(&Modifier::Immune(Immunity::OpponentDigimonEffects)),
            "immunity off when you have no memory"
        );
    }

    // [All Turns] memory≤1: no opponent Digimon can activate [On Play]; at memory ≥ 2 the lock is off.
    // Revert-proof for the `<= 1` gate + the opponent scope (your own Digimon is never locked).
    #[test]
    fn opponent_cant_on_play_only_while_low_memory() {
        let reg = Registry::new(vec![&CARD, &OPP_LOW, &MY_DS]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX8-029"]));
        g.players[0].battle.push(inst(2, &["T-MYDS"])); // your own Digimon
        g.players[1].battle.push(inst(3, &["T-OPPL"])); // opponent Digimon
        g.memory = 1; // memory_from(p0) = 1 <= 1 → opponent [On Play] locked (Q3899: at 1, live)
        assert!(
            crate::collect_modifiers(&g, &reg, 3)
                .contains(&Modifier::Restrict(Restriction::OnPlayEffects)),
            "opponent Digimon can't activate [On Play] while you have 1 or less memory"
        );
        assert!(
            !crate::collect_modifiers(&g, &reg, 2)
                .contains(&Modifier::Restrict(Restriction::OnPlayEffects)),
            "your OWN Digimon is never [On Play]-locked (opponent-scoped)"
        );
        // Memory rises to +2 (memory_from(p0) = 2 > 1) → the lock is off.
        g.memory = 2;
        assert!(
            !crate::collect_modifiers(&g, &reg, 3)
                .contains(&Modifier::Restrict(Restriction::OnPlayEffects)),
            "lock off at 2+ memory"
        );
    }
    #[test]
    fn aura_prevents_opponents_entry_trigger() {
        static BASE: CardDef = CardDef {
            number: "TEST-ENTRY-BASE",
            card_type: CardType::Digimon,
            colors: &[Color::White],
            level: CardNumber::new(6),
            dp: CardNumber::new(6000),
            ..CardDef::EMPTY
        };
        static ENTRY: CardDef = CardDef {
            number: "TEST-ENTRY-DRAW",
            card_type: CardType::Digimon,
            colors: &[Color::White],
            level: CardNumber::new(7),
            dp: CardNumber::new(7000),
            play_cost: CardNumber::new(0),
            digivolve: &[DigivolveReq {
                colors: &[Color::White],
                level: Some(6),
                cost: 0,
                ..DigivolveReq::EMPTY
            }],
            effects: &[Effect::new(
                When::OnPlay,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                            player: ctx.controller,
                            n: 2,
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &BASE, &ENTRY]);
        for source in [true, false] {
            let mut g = Game::new();
            g.turn = 1;
            g.phase = Phase::Main;
            g.turn_count = 2;
            g.next_iid = 30;
            if source {
                g.players[0]
                    .battle
                    .push(Instance::new(1, vec![CARD.number.into()]));
            }
            g.players[1]
                .battle
                .push(Instance::new(2, vec![BASE.number.into()]));
            g.players[1].hand = vec![ENTRY.number.into()];
            for player in &mut g.players {
                player.deck = vec![BASE.number.into(); 5];
            }
            let mut e = Engine::new(g, &reg);
            assert_eq!(
                e.act(Action::PlayFromHand { player: 1, idx: 0 }),
                StepResult::Idle
            );
            assert_eq!(
                e.committed().players[1].hand.len(),
                if source { 0 } else { 2 }
            );
        }
    }
}
