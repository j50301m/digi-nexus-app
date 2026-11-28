//! BT25-085 BeelStarmon（ベルスターモン）.
//! Q6404: off-field DUAL cards count as Options with their printed traits.
//! Q6716: only one Counter may activate per attack.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt25_085::DELETE_PICK;
use crate::decision::prompt::catalog::bt25_085::UNSUSPEND_COST_PICK;
use crate::decision::prompt::catalog::bt25_085::UNSUSPEND_GATE;
use crate::decision::prompt::catalog::bt25_085::USE_GATE;
use crate::decision::prompt::catalog::bt25_085::USE_PICK;

use crate::decision::prompt::catalog::bt25_085::PLACE_HOST_PICK;
use crate::decision::prompt::catalog::bt25_085::PLACE_PICK;

/// "[Three Musketeers] or [TS] trait Option card" — a DUAL card counts (Q6404: referenced
/// off-field it IS an Option card with its printed traits).
fn tm_or_ts_option(d: LiveCard<'_>) -> bool {
    d.is_option_card()
        && (crate::card_query::catalog::bt25_085::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::bt25_085::TRAIT_EXACT_2.matches(&d))
}

/// "1 Option card" (the unsuspend cost) — DUAL cards qualify (Q6404).
fn option_card(d: LiveCard<'_>) -> bool {
    d.is_option_card()
}

/// "1 [Three Musketeers] trait card" (the DUAL-side placement) — any card type, TRAIT only.
fn tm_trait_card(d: LiveCard<'_>) -> bool {
    crate::card_query::catalog::bt25_085::TRAIT_EXACT_1.matches(&d)
}

/// `[When Digivolving][When Attacking][OPT]`: you may use 1 [Three Musketeers]/[TS] trait
/// Option card from your hand or this Digimon's digivolution cards for free.
fn free_option_use(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let mut cands: Vec<(SelectionSource, CardId)> = Vec::new();
    // Hand candidates — "without paying the cost" waives ONLY the cost; §4-22 colour still
    // binds (`option_usable_free`, the Q1500 family gate).
    for (i, c) in ctx.game.own_hand().iter().enumerate() {
        if ctx.registry.get(c).is_some_and(tm_or_ts_option) && ctx.option_usable_free(p, c) {
            cands.push((SelectionSource::Hand(i), c.clone()));
        }
    }
    // This Digimon's OWN digivolution cards (strictly below the top).
    if let Some(inst) = ctx.game.instance(&me) {
        for (si, source_id, d) in inst.under_cards_with_ids(ctx.registry) {
            let c = &source_id.to_string();
            if tm_or_ts_option(d) && ctx.option_usable_free(p, c) {
                cands.push((
                    SelectionSource::Under {
                        host: me.clone(),
                        position: si,
                    },
                    c.clone(),
                ));
            }
        }
    }
    // "You may" — empty candidates or a declined gate skips silently (the OPT key survives:
    // only a run that produces ops marks §15-14-1).
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&USE_GATE, |ctx| {
        let sources: Vec<_> = cands.iter().map(|(source, _)| source.clone()).collect();
        let Some(selected) = ctx
            .choose_card_sources_prompt(&sources, (1, 1), &USE_PICK)?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        let source = match selected {
            SelectedSource::Hand(index) => OptionUseSource::Hand(index),
            SelectedSource::Under(card) => OptionUseSource::UnderInstance { card },
            SelectedSource::Trash(_) | SelectedSource::Link { .. } => return Ok(Outcome::Nothing),
        };
        Ok(Outcome::Sequence(vec![Op::UseOptionFree {
            player: p,
            source,
            payment: Payment::WithoutPaying,
            used_to_security: false,
            waive_color: false,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

static TRASH_OPTION_UNSUSPEND_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&UNSUSPEND_GATE),
    payment: CostPlan::One(CostPart::TrashOwnCard {
        sources: CostTrashSources::DigivolutionOrLink,
        accept: option_card,
        prompt: &UNSUSPEND_COST_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: me }]))
    }),
});

/// DUAL `[Main]`: delete 1 of the opponent's highest-LEVEL Digimon; then you may place 1
/// [Three Musketeers] trait card from your hand or trash as any of your Digimon's bottom
/// digivolution card.
fn dual_main(ctx: &Ctx) -> RunResult {
    let mut ops: Vec<Op> = Vec::new();
    // Highest level is read from the current board.
    let opps = ctx.all_digimons(Filter::opponent_digimon());
    let level_of = |i: Iid| {
        top_card_def(ctx.game, ctx.registry, i).map_or(CardNumber::ABSENT, |d| d.effective_level())
    };
    let max = CardNumber::highest(opps.iter().map(|i| level_of(i.clone())));
    if max.exists() {
        let ties: Vec<Iid> = opps
            .into_iter()
            .filter(|i| level_of(i.clone()) == max)
            .collect();
        if let Some(target) = ctx
            .pick_from_iids_prompt(ties, 1, 1, &DELETE_PICK)?
            .first()
            .cloned()
        {
            ops.push(Op::Delete { iid: target });
        }
    }
    if ops.is_empty() {
        return place_after_delete(ctx);
    }
    Ok(Outcome::then_sequence(ops, |ctx, _| {
        place_after_delete(ctx)
    }))
}

fn place_after_delete(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let mut ops = Vec::new();
    let hosts = ctx.all_digimons(Filter::your_digimon());
    let mut place_cands: Vec<(CardZone, usize, CardId)> = Vec::new();
    for (i, c) in ctx.game.own_hand().iter().enumerate() {
        if ctx.registry.get(c).is_some_and(tm_trait_card) {
            place_cands.push((CardZone::Hand, i, c.clone()));
        }
    }
    for (i, c) in ctx.game.trash(p).iter().enumerate() {
        if ctx.registry.get(c).is_some_and(tm_trait_card) {
            place_cands.push((CardZone::Trash, i, c.clone()));
        }
    }
    if hosts.is_empty() || place_cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let opts: Vec<CardId> = place_cands.iter().map(|(_, _, c)| c.clone()).collect();
    let zones: Vec<CardZone> = place_cands.iter().map(|(z, _, _)| *z).collect();
    if let Some(&pos) = ctx
        .pick_from_cards_zoned_prompt(opts, zones, 0, 1, &PLACE_PICK)?
        .first()
        && let (Some((zone, idx, _)), Some(host)) = (
            place_cands.get(pos),
            ctx.pick_from_iids_prompt(hosts, 1, 1, &PLACE_HOST_PICK)?
                .first(),
        )
    {
        ops.push(match zone {
            CardZone::Hand => Op::PlaceHandCardUnderAsDigivolution {
                host: host.clone(),
                hand_index: *idx,
                bottom: true, // "bottom digivolution card" (§4-4-2)
            },
            _ => Op::PlaceTrashCardsUnder {
                order: PlacementOrder::Choose,
                player: p,
                host: host.clone(),
                indices: vec![*idx],
                below_top: false, // false = the stack BOTTOM (this op's original polarity)
            },
        });
    }
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

fn use_requirement(card: &FieldCard<'_>) -> bool {
    crate::card_query::catalog::bt25_085::TEXT_THREEMUSKETEERS.matches(card)
}

pub static CARD: CardDef = CardDef {
    number: "BT25-085",
    name: "ベルスターモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Black],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.5 w/[TS] trait: Cost 3.
        DigivolveReq {
            level: Some(5),
            traits: &["TS"],
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.5 w/[Three Musketeers] in text: Cost 3.
        DigivolveReq {
            level: Some(5),
            cost: 3,
            in_text: Some(TextToken::ThreeMusketeers),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::WIZARD,
        crate::TypeTrait::THREE_MUSKETEERS,
        crate::TypeTrait::ILIAD,
        crate::TypeTrait::TS,
    ],
    properties: &[Property::Blocker, Property::ArtsDigivolve],
    dual: Some(DualSide {
        name: "フライバレット",
        colors: &[Color::Purple],
        use_cost: CardNumber::new(6),
        option_effect: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| dual_main(ctx),
        })],
    }),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-5",
            registrations: &[3],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] Delete 1 of your opponent's highest level Digimon. Then, you may place 1 [Three Musketeers] trait card from your hand or trash as any of your Digimon's bottom digivolution card.",
                "【メイン】最もLv.の高い相手のデジモン1体を消滅させる。その後、自分の手札/トラッシュから、特徴「三銃士」を持つカード1枚を自分のデジモンの進化元の下に置ける。",
                "【主要】消滅對方1隻Lv.最高的數碼寶貝。之後，從我方手牌/廢卡區中，可將1張擁有「三槍手」特徵的卡片放置在我方數碼寶貝的進化元下面。《技藝進化》（使用後，我方卡片不需耗費消耗值即可進化成這張卡片，而非廢除）",
                "【主要】消灭对方1只Lv.数值最高的数码宝贝。此后，可以从我方的手牌/废弃区中，将1张拥有“三枪手”特征的卡牌置于我方数码宝贝的进化源最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-registration-0",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving] [When Attacking] [Once Per Turn]",
                "【進化時】【アタック時】[ターン1回]",
                "【進化時】【攻擊時】［每回合1次］",
                "【进化时】【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Digivolving] [When Attacking] [Once Per Turn] You may use 1 [Three Musketeers] or [TS] trait Option card from your hand or this Digimon's digivolution cards without paying the cost.",
                "【進化時】【アタック時】[ターン1回]自分の手札かこのデジモンの進化元から、特徴「三銃士」/「TS」を持つオプションカード1枚をコストを支払わず使用できる。",
                "【進化時】【攻擊時】［每回合1次］從我方手牌中或從此數碼寶貝的進化元中，1張擁有「三槍手」/「TS」特徵的行動卡不需耗費消耗值即可使用。",
                "【进化时】【攻击时】[每回合1次]可以从我方手牌中或此数码宝贝的进化源中，不支付费用使用1张拥有“三枪手”/“TS”特征的选项卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-registration-1",
            registrations: &[1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving] [When Attacking] [Counter] [Once Per Turn]",
                "【進化時】【アタック時】【カウンター】[ターン1回]",
                "【進化時】【攻擊時】【反擊】［每回合1次］",
                "【进化时】【攻击时】【反击】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Digivolving] [When Attacking] [Counter] [Once Per Turn] By trashing 1 Option card from any of your Digimon's digivolution cards or link cards, this Digimon unsuspends.",
                "【進化時】【アタック時】【カウンター】[ターン1回]自分のデジモンの進化元かリンクカードから、オプションカード1枚を破棄することで、このデジモンをアクティブにする。",
                "【進化時】【攻擊時】【反擊】［每回合1次］從我方數碼寶貝的進化元中或連線卡片中，廢除1張行動卡，並將此數碼寶貝置為活動狀態。",
                "【进化时】【攻击时】【反击】[每回合1次]可从我方数码宝贝的进化源或链接卡牌中，丢弃1张选项卡牌，并将此数码宝贝转换为活跃状态。",
            ),
        },
    ],
    effects: {
        static BOX_0: StagedEffectBox = StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            stages: &TRASH_OPTION_UNSUSPEND_STAGES,
        };
        &[
            Effect::new(
                When::WhenDigivolvingOrAttacking,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 1,
                    condition: None,
                    run: |ctx| free_option_use(ctx),
                },
            ),
            BOX_0.at(When::WhenDigivolvingOrAttacking),
            // Counter uses the same cost and benefit as the triggered timing.
            BOX_0.at(When::Counter),
        ]
    },
    use_requirement: Some(use_requirement),
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A yellow Lv.5 with the [TS] trait: matches ONLY the TS special line (neither colour line).
    static TS5: CardDef = CardDef {
        number: "T-TS5",
        name: "TSFivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::TS],
        ..CardDef::EMPTY
    };
    // A red Lv.5 fixture registered under the REAL number BT21-074 (Satellamon), which the
    // shared allowlist enumerates as a TEXT-ONLY [Three Musketeers] mention (no trait) — the
    static SATELLA: CardDef = CardDef {
        number: "BT21-074",
        name: "サテラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // A purple [Three Musketeers] Option, cost 5, whose [Main] draws 1 (the "used" canary).
    static MUSK_OPT: CardDef = CardDef {
        number: "T-MOPT",
        name: "Muskoption",
        card_type: CardType::Option,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::THREE_MUSKETEERS],
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                    player: ctx.controller,
                    n: 1,
                }]))
            },
        })],
        ..CardDef::EMPTY
    };
    // A purple low-level [Three Musketeers] Digimon: the ＜Use Req.＞ waiver source and the
    // place-under host (Lv.3 — satisfies NO digivolve line, so no arts pick pauses).
    static MUSK3: CardDef = CardDef {
        number: "T-MUSK3",
        name: "Musk3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::THREE_MUSKETEERS],
        ..CardDef::EMPTY
    };
    static OPP3: CardDef = CardDef {
        number: "T-OPP3",
        name: "Opp3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP5: CardDef = CardDef {
        number: "T-OPP5",
        name: "Opp5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A Tamer security filler: a checked one neither battles nor fires [Security].
    static TFILL: CardDef = CardDef {
        number: "T-TFL",
        name: "Tamerfill",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // A plain black Lv.2 — the "both colours, no waiver" §4-22 case (satisfies no digivolve
    // line, so it never adds an arts pause).
    static BLK2: CardDef = CardDef {
        number: "T-BLK2",
        name: "Black2mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    fn registry() -> Registry {
        Registry::new(vec![
            &CARD, &TS5, &SATELLA, &MUSK_OPT, &MUSK3, &OPP3, &OPP5, &TFILL, &FILL, &BLK2,
        ])
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 50;
        g
    }

    // The [TS] special line costs 3, and the [When Digivolving] free-use box uses a purple
    // [Three Musketeers] Option from the hand for free (its own [Main] draws 1).
    #[test]
    fn ts_line_costs_3_and_free_use_from_hand() {
        let reg = registry();
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-TS5"], false));
        g.players[0].hand = vec!["BT25-085".into(), "T-MOPT".into()];
        g.players[0].deck = vec!["T-FILL".into(); 4];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            if let Some(Decision {
                kind: DecisionKind::ChoosePendingEffect { options },
                ..
            }) = e.decision()
            {
                let count = options.len();
                r = e.answer_choice(Answer::Number(count as i32));
                continue;
            }
            guard += 1;
            let d = e.decision().expect("decision");
            let label = d.prompt.label.clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo if label.as_ref() == Some(&USE_GATE) => {
                    e.answer_choice(Answer::Bool(true))
                }
                // §15-7-4: the unsuspend box now asks whatever the board looks like — decline.
                DecisionKind::YesNo if label.as_ref() == Some(&UNSUSPEND_GATE) => {
                    e.answer_choice(Answer::Bool(false))
                }
                DecisionKind::ChooseCards { options, .. } if label.as_ref() == Some(&USE_PICK) => {
                    assert_eq!(options, vec!["T-MOPT".to_string()]);
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                other => panic!("unexpected decision {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 10 - 3, "the [TS] trait special line costs 3");
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-MOPT"),
            "the Option was used (then trashed, §9-1-5)"
        );
        assert_eq!(
            c.players[0].hand.len(),
            2,
            "the §8-1-3 digivolve draw + the used Option's own Draw 1"
        );
    }

    #[test]
    fn free_use_from_own_digivolution_cards() {
        let reg = registry();
        let mut g = base();
        // T-MOPT sits UNDER the Lv.5 source, so it ends up a digivolution card of the new top.
        g.players[0]
            .battle
            .push(inst(1, &["T-MOPT", "T-TS5"], false));
        g.players[0].hand = vec!["BT25-085".into()];
        g.players[0].deck = vec!["T-FILL".into(); 4];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            if let Some(Decision {
                kind: DecisionKind::ChoosePendingEffect { options },
                ..
            }) = e.decision()
            {
                let count = options.len();
                r = e.answer_choice(Answer::Number(count as i32));
                continue;
            }
            guard += 1;
            let d = e.decision().expect("decision");
            let label = d.prompt.label.clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo if label.as_ref() == Some(&USE_GATE) => {
                    e.answer_choice(Answer::Bool(true))
                }
                // The unsuspend box asks its own gate here (the Option was already spent by the
                // free use, so there is nothing left to pay with) — decline.
                DecisionKind::YesNo if label.as_ref() == Some(&UNSUSPEND_GATE) => {
                    e.answer_choice(Answer::Bool(false))
                }
                DecisionKind::ChooseCards { options, .. } if label.as_ref() == Some(&USE_PICK) => {
                    assert_eq!(options, vec!["T-MOPT".to_string()]);
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                other => panic!("unexpected decision {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .map(|i| i.stack().to_vec()),
            Some(vec!["T-TS5".to_string(), "BT25-085".to_string()]),
            "the under-Option left the stack"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-MOPT"),
            "the Option was used for free and trashed (§9-1-5)"
        );
    }

    #[test]
    fn free_use_keeps_the_identical_hand_card() {
        let reg = registry();
        let mut g = base();
        g.players[0]
            .battle
            .push(inst(1, &["T-MOPT", "T-TS5"], false));
        g.players[0].hand = vec!["BT25-085".into(), "T-MOPT".into()];
        g.players[0].deck = vec!["T-FILL".into(); 4];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            if let Some(Decision {
                kind: DecisionKind::ChoosePendingEffect { options },
                ..
            }) = e.decision()
            {
                let count = options.len();
                r = e.answer_choice(Answer::Number(count as i32));
                continue;
            }
            guard += 1;
            let d = e.decision().expect("decision");
            let label = d.prompt.label.clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo if label.as_ref() == Some(&USE_GATE) => {
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::YesNo if label.as_ref() == Some(&UNSUSPEND_GATE) => {
                    e.answer_choice(Answer::Bool(false))
                }
                DecisionKind::ChooseCards { options, zones, .. }
                    if label.as_ref() == Some(&USE_PICK) =>
                {
                    assert_eq!(options, vec!["T-MOPT".to_string(); 2]);
                    assert_eq!(zones, vec![CardZone::Hand, CardZone::Under]);
                    e = Engine::restore(e.snapshot(), &reg);
                    e.answer_choice(Answer::Indices(vec![1]))
                }
                other => panic!("unexpected decision {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-MOPT"),
            "the under-card was used"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .filter(|x| x.as_str() == "T-MOPT")
                .count()
                == 1,
            "the identical hand card was never touched"
        );
        assert!(!e.events().iter().any(|event| matches!(
            event,
            ClientEvent::Moved {
                from: Zone::BattleArea,
                to: Zone::Hand,
                ..
            }
        )));
    }

    // §15-7-4/-5 (ruling 99): the unsuspend box is offered even when the host is ALREADY
    // unsuspended (a digivolve leaves it so); answering yes really trashes the Option and the
    // unsuspend is simply a no-op.
    #[test]
    fn the_unsuspend_gate_is_offered_with_an_unsuspended_host() {
        let reg = registry();
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-TS5"], false));
        // A fellow Digimon carrying an Option as a digivolution card — the payable cost.
        g.players[0]
            .battle
            .push(inst(2, &["T-MOPT", "T-MUSK3"], false));
        g.players[0].hand = vec!["BT25-085".into()];
        g.players[0].deck = vec!["T-FILL".into(); 4];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 12 {
            if let Some(Decision {
                kind: DecisionKind::ChoosePendingEffect { options },
                ..
            }) = e.decision()
            {
                let count = options.len();
                r = e.answer_choice(Answer::Number(count as i32));
                continue;
            }
            guard += 1;
            let d = e.decision().expect("decision").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && d.prompt.processing_label.as_ref().or(d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref()))
                    == Some(&UNSUSPEND_GATE)
                && d.prompt.intent == PickIntent::MayActivate
            {
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&UNSUSPEND_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                other => panic!("unexpected decision {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(saw_gate, "the gate was offered with an unsuspended host");
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-MOPT"),
            "the cost really was paid"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| !i.suspended),
            "the host is (still) unsuspended"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was performed, so nothing reports an unmet processing condition"
        );
    }

    // §8-1-2-1: only PRINTED lines are choosable. The face prints two colour lines and one
    // special line with two halves, so the array is exactly four — a fifth "trait holder" line
    // would be an extra, duplicate choice in the cost picker.
    #[test]
    fn the_printed_digivolve_lines_are_exactly_the_four_the_face_shows() {
        let shape: Vec<String> = CARD
            .digivolve
            .iter()
            .map(|r| {
                format!(
                    "Lv{:?}/{}/{:?}/{:?}/{}",
                    r.level,
                    r.cost,
                    r.in_text.map(TextToken::as_str),
                    r.traits,
                    r.colors.len()
                )
            })
            .collect();
        assert_eq!(
            shape,
            [
                "LvSome(5)/4/None/[]/1",
                "LvSome(5)/4/None/[]/1",
                "LvSome(5)/3/None/[\"TS\"]/0",
                "LvSome(5)/3/Some(\"三銃士\")/[]/0",
            ],
            "Purple Lv.5 / Black Lv.5 / [TS] Lv.5 / [Three Musketeers]-in-text Lv.5"
        );
    }

    // A Lv.5 source that only MENTIONS [Three Musketeers] (matched by number through the shared
    // allowlist, with no such trait) digivolves for 3 on the in-text line.
    #[test]
    fn text_only_lv5_digivolves_for_3_on_the_in_text_line() {
        let reg = registry();
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT21-074"], false));
        g.players[0].hand = vec!["BT25-085".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            if let Some(Decision {
                kind: DecisionKind::ChoosePendingEffect { options },
                ..
            }) = e.decision()
            {
                let count = options.len();
                r = e.answer_choice(Answer::Number(count as i32));
                continue;
            }
            guard += 1;
            r = e.answer_choice(Answer::Bool(false)); // decline the free-use gate
        }
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .map(|i| i.stack().to_vec()),
            Some(vec!["BT21-074".to_string(), "BT25-085".to_string()]),
            "digivolved on the text-mention line"
        );
        assert_eq!(c.memory, 10 - 3, "the in-text special line costs 3");
    }

    // [When Attacking]: the declaration suspends BeelStarmon; the unsuspend box trashes an
    // Option from a FELLOW Digimon's digivolution cards and unsuspends it. The free-use box
    // has no candidate, so it never pauses.
    #[test]
    fn attack_unsuspends_by_trashing_stack_option() {
        let reg = registry();
        let mut g = base();
        g.players[0]
            .battle
            .push(inst(1, &["T-TS5", "BT25-085"], false));
        // A fellow Digimon carrying an Option as a digivolution card (the cost source).
        g.players[0]
            .battle
            .push(inst(2, &["T-MOPT", "T-MUSK3"], false));
        g.players[1].security = vec![SecCard::down("T-TFL".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            if let Some(Decision {
                kind: DecisionKind::ChoosePendingEffect { options },
                ..
            }) = e.decision()
            {
                let count = options.len();
                r = e.answer_choice(Answer::Number(count as i32));
                continue;
            }
            guard += 1;
            let d = e.decision().expect("decision");
            let label = d.prompt.label.clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo if label.as_ref() == Some(&UNSUSPEND_GATE) => {
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseCards { options, .. }
                    if label.as_ref() == Some(&UNSUSPEND_COST_PICK) =>
                {
                    assert_eq!(options, vec!["T-MOPT".to_string()]);
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                other => panic!("unexpected decision {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| !i.suspended),
            "BeelStarmon unsuspended after the attack"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-MOPT"),
            "the fellow Digimon's under-Option paid the cost"
        );
        assert!(
            c.players[1].security.is_empty(),
            "the attack checked security"
        );
    }

    // The [Counter] half: during the opponent's attack, the suspended BeelStarmon pays the
    // trash and unsuspends (ready to block). Q6716's one-counter cap is engine-enforced.
    #[test]
    fn counter_unsuspends_during_opponent_attack() {
        let reg = registry();
        let mut g = base();
        g.turn = 1;
        g.memory = -5; // P0-VIEW axis: player 1 acts → negative
        g.players[1].battle.push(inst(9, &["T-OPP5"], false)); // the attacker
        g.players[0]
            .battle
            .push(inst(1, &["T-TS5", "BT25-085"], true)); // suspended defender
        g.players[0]
            .battle
            .push(inst(2, &["T-MOPT", "T-MUSK3"], false)); // the cost source
        g.players[0].security = vec![SecCard::down("T-TFL".into())];
        let (e, yes_no) = attack_through_counter(&reg, g, 9);
        // In order: the §11-3 "activate a Counter?" offer (ChooseCards, pick the sole field
        // counter — that pick is the declaration, so no cost gate follows), the labeled cost
        // pick (ChooseCards), then the §12 block offer (declined — empty Iids).
        assert_eq!(
            yes_no, 0,
            "the counter pick is the declaration — no second confirmation"
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| !i.suspended),
            "the [Counter] unsuspended BeelStarmon"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-MOPT"),
            "the under-Option paid the counter cost"
        );
    }

    /// Drive the opponent's attack on the player through the counter window, picking the sole
    /// field `[Counter]` and every cost pick's first candidate; returns the engine at `Idle` and
    /// how many yes/no questions were asked on the way.
    fn attack_through_counter(
        reg: &Registry,
        g: Game,
        attacker: crate::Iid,
    ) -> (Engine<'_>, usize) {
        let mut e = Engine::new(g, reg);
        let mut r = e.act(Action::Attack {
            attacker,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        let mut yes_no = 0;
        while r == StepResult::AwaitDecision && guard < 12 {
            guard += 1;
            if crate::card_test_choices::has_offered_selection(&e) {
                yes_no += 1;
            }
            r = match e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone()
            {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    yes_no += 1;
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        (e, yes_no)
    }

    /// A second attack this turn by `attacker`, declining everything: whether the counter window
    /// still offered BT25-085.
    fn second_attack_offers_counter(e: &mut Engine<'_>, attacker: crate::Iid) -> bool {
        let mut r = e.act(Action::Attack {
            attacker,
            target: crate::AttackTargetData::Player,
        });
        let mut offered = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 12 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            if let DecisionKind::ChooseCards { options, .. } = &kind
                && options.iter().any(|c| c == "BT25-085")
            {
                offered = true;
            }
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        offered
    }

    // Counter activation spends its use (§15-14-1-4), but an impossible optional cost cannot
    // be chosen (§15-7-4). No trash attempt means no unaffected-card or failed-payment event.
    #[test]
    fn a_counter_with_a_guarded_cost_spends_its_use_without_attempting_payment() {
        let reg = Registry::new(vec![
            &crate::cards::card_bt9_109::CARD,
            &CARD,
            &TS5,
            &MUSK3,
            &OPP3,
            &OPP5,
            &TFILL,
        ]);
        let mut g = base();
        g.turn = 1;
        g.memory = -5;
        g.players[1].battle.push(inst(9, &["T-OPP5"], false));
        g.players[1].battle.push(inst(8, &["T-OPP3"], false));
        g.players[0]
            .battle
            .push(inst(1, &["T-TS5", "BT25-085"], true));
        // The only Option card on the board is BT9-109 itself, a digivolution card under a
        // Digimon — and its own guard keeps it from any effect's trash (Q1920).
        g.players[0]
            .battle
            .push(inst(2, &["BT9-109", "T-MUSK3"], false));
        g.players[0].security = vec![SecCard::down("T-TFL".into()), SecCard::down("T-TFL".into())];
        let (mut e, yes_no) = attack_through_counter(&reg, g, 9);
        assert_eq!(yes_no, 0, "the pick is the declaration");
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "the cost was not paid, so the unsuspend never happened (§15-7-2)"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "BT9-109"),
            "the guarded Option stayed"
        );
        let events = e.events().to_vec();
        assert!(
            events.iter().any(|event| matches!(event,
            ClientEvent::EffectActivated { source, .. }
                if source.card.as_deref() == Some("BT25-085"))),
            "the Counter was activated: {events:?}"
        );
        assert!(
            !events.iter().any(|event| matches!(
                event,
                ClientEvent::ProcessingConditionUnmet { .. } | ClientEvent::EffectUnaffected { .. }
            )),
            "an impossible By-cost was never attempted: {events:?}"
        );
        assert!(
            !second_attack_offers_counter(&mut e, 8),
            "the [Once Per Turn] use was spent by the declared activation"
        );
    }

    // §15-14-1-4: selecting the Counter spends its use even without a payable Option.
    // §15-7-4: the unpayable optional cost itself is never chosen or attempted.
    #[test]
    fn a_counter_with_nothing_to_pay_still_counts_as_activated() {
        let reg = registry();
        let mut g = base();
        g.turn = 1;
        g.memory = -5;
        g.players[1].battle.push(inst(9, &["T-OPP5"], false));
        g.players[1].battle.push(inst(8, &["T-OPP3"], false));
        g.players[0]
            .battle
            .push(inst(1, &["T-TS5", "BT25-085"], true));
        g.players[0].security = vec![SecCard::down("T-TFL".into()), SecCard::down("T-TFL".into())];
        let (mut e, yes_no) = attack_through_counter(&reg, g, 9);
        assert_eq!(yes_no, 0, "the pick is the declaration");
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "nothing was paid, nothing was bought"
        );
        let events = e.events().to_vec();
        assert!(
            events.iter().any(
                |ev| matches!(ev, ClientEvent::EffectActivated { source, .. }
                if source.card.as_deref() == Some("BT25-085"))
            ),
            "the declared counter is logged as activated: {events:?}"
        );
        assert!(
            !events.iter().any(|event| matches!(
                event,
                ClientEvent::ProcessingConditionUnmet { .. } | ClientEvent::EffectUnaffected { .. }
            )),
            "there was no payment attempt: {events:?}"
        );
        assert!(
            !second_attack_offers_counter(&mut e, 8),
            "the [Once Per Turn] use was spent (§15-14-1-4)"
        );
    }

    // DUAL use (cost 6): the ＜Use Req.＞ waiver (a [Three Musketeers] field card) admits the
    // use; the [Main] deletes the HIGHEST-level opponent Digimon (the Lv.5, not the higher-DP
    // pool) and places a [Three Musketeers] trash card as a host's BOTTOM digivolution card.
    #[test]
    fn dual_use_deletes_highest_level_and_places_from_trash() {
        let reg = registry();
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-MUSK3"], false)); // waiver source AND host
        g.players[0].hand = vec!["BT25-085".into()];
        g.players[0].trash = vec!["T-MOPT".into()];
        g.players[1].battle = vec![
            inst(5, &["T-OPP3"], false), // Lv.3 (higher DP is irrelevant — LEVEL decides)
            inst(6, &["T-OPP5"], false), // Lv.5 → the unique highest level
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            let d = e.decision().expect("decision");
            let label = d.prompt.label.clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. }
                    if label.as_ref() == Some(&DELETE_PICK) =>
                {
                    assert_eq!(
                        options,
                        vec![6],
                        "only the highest-level Digimon is offered"
                    );
                    e.answer_choice(Answer::Iids(vec![6]))
                }
                DecisionKind::ChooseCards { .. } if label.as_ref() == Some(&PLACE_PICK) => {
                    assert!(!e.game().players[1].battle.iter().any(|i| i.iid == 6));
                    assert!(e.game().players[1].trash.iter().any(|c| c == "T-OPP5"));
                    e = Engine::restore(e.snapshot(), &reg);
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChooseDigimon { .. } if label.as_ref() == Some(&PLACE_HOST_PICK) => {
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                other => panic!("unexpected decision {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 10 - 6, "the Option side pays use_cost 6");
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 6),
            "the highest-LEVEL Digimon was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 5),
            "the lower-level Digimon survived"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .map(|i| i.stack().to_vec()),
            Some(vec!["T-MOPT".to_string(), "T-MUSK3".to_string()]),
            "the trash card was placed at the stack BOTTOM"
        );
        assert_eq!(
            c.players[0].trash,
            vec!["BT25-085".to_string()],
            "§9-1-5: the used DUAL was trashed (no arts source on a Lv.3 board)"
        );
    }

    // §4-22 checks only the Option face color unless its use requirement waives it.
    #[test]
    fn use_requires_musketeers_waiver_or_option_face_colour() {
        let reg = registry();
        let usable = |field: &[&str]| {
            let mut g = base();
            for (k, &c) in field.iter().enumerate() {
                g.players[0]
                    .battle
                    .push(inst(10 + k as crate::Iid, &[c], false));
            }
            g.players[0].hand = vec!["BT25-085".into()];
            legal_actions(&g, &reg)
                .expect("board query settles")
                .iter()
                .any(|a| {
                    matches!(
                        a,
                        Action::UseOption {
                            player: 0,
                            hand_idx: 0,
                        }
                    )
                })
        };
        assert!(
            !usable(&["T-OPP3"]),
            "no purple/black and no waiver → not usable"
        );
        assert!(
            usable(&["T-FILL"]),
            "purple alone meets the Option face requirement (§4-6-6)"
        );
        assert!(
            usable(&["T-FILL", "T-BLK2"]),
            "both colours present → usable without any waiver"
        );
        assert!(
            usable(&["T-MUSK3"]),
            "＜Use Req.＞: a [Three Musketeers] card waives the colour requirement (purple only)"
        );
    }
}
