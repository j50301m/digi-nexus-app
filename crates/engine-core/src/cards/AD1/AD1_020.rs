//! AD1-020 Tommy, Takuya, & Zoe（友樹＆拓也＆泉） — Tamer / Blue·Red·Green / play 5 / rarity R.
//! [Effect]
//!   [Security] Play this card without paying the cost.
//!   [Start of Your Main Phase] [On Play] You may place up to 2 [Hybrid] trait cards with different
//!     colors from your hand or trash under this Tamer. If this effect placed, ＜Draw 1＞. Then, if
//!     there are 4 or more [Hybrid] trait cards under this Tamer, gain 2 memory.
//!   (Rule) Name: Also treated as [Tommy Himi]/[Takuya Kanbara]/[Zoe Orimoto].
//! [Inherited Effect]
//!   [End of Your Turn] [Once Per Turn] By attacking with this Digimon with the [Hybrid] or
//!     [Ten Warriors] trait, it gains ＜Security A. +1＞ for the attack.
//! Q&A:
//!   Q6099 — "with different colors": each card may use ANY of its printed colours for the
//!     comparison, so two red/blue 2-colour cards ARE a legal pair; a pair is illegal ONLY when
//!     both cards are mono-colour of the SAME colour.
//!   Q6100 — the part after "Then" (the 4+ → gain 2 memory check) runs even if nothing was placed.
//!
//! - The two main timings share placement → actual-any Draw → fresh four-Hybrid check.
//!   Q6099 constrains the pair of selected colours; Q6100 preserves the independent count check.
//!   No predicted source count or hand waypoint is used.
//!
//! - The inherited By condition uses the shared live effect-attack query, then Paid declaration.
//!   Its reward lasts for that actual attack_id, through EndOfAttack and no longer.
//!
//! References: §2-3-4-3, §2-3-4-4.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ad1_020::ATTACK_GATE;
use crate::decision::prompt::catalog::ad1_020::PLACE_PICK;

/// A card with the [Hybrid] trait (`base_traits` folds the ＜Hybrid＞ form in —).
fn hybrid_card(d: LiveCard<'_>) -> bool {
    crate::card_query::catalog::ad1_020::TRAIT_EXACT_1.matches(&d)
}

/// Q6099: the pair has "different colors" iff SOME per-card colour assignment differs — illegal
/// ONLY when both cards are mono-colour of the same colour (two red/blue duals ARE legal).
fn pair_colors_can_differ(a: LiveCard<'_>, b: LiveCard<'_>) -> bool {
    match (a.printed_colors(), b.printed_colors()) {
        ([x], [y]) => x != y,
        _ => true,
    }
}

enum Src {
    Hand(usize),
    Trash(usize),
}

/// `[Start of Your Main Phase]`/`[On Play]` shared box: optionally place up to 2 [Hybrid] cards
/// with different colors (Q6099) from hand/trash under this Tamer; if placed, ＜Draw 1＞; then
/// (Q6100 — even with 0 placed) 4+ [Hybrid] under this Tamer → gain 2 memory.
fn main_box(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let p = ctx.controller;
    // Combined hand∪trash [Hybrid] candidate pool (hand first, then trash).
    let mut cands: Vec<(Src, CardId)> = Vec::new();
    for (i, c) in ctx.game.own_hand().iter().enumerate() {
        if ctx.registry.get(c).is_some_and(hybrid_card) {
            cands.push((Src::Hand(i), c.clone()));
        }
    }
    for (i, c) in ctx.game.trash(p).iter().enumerate() {
        if ctx.registry.get(c).is_some_and(hybrid_card) {
            cands.push((Src::Trash(i), c.clone()));
        }
    }
    // Q6099/Q6113: all legal one-card and different-color pairs share one decision.
    let options: Vec<_> = cands.iter().map(|(_, card)| card.clone()).collect();
    let zones = cands
        .iter()
        .map(|(source, _)| match source {
            Src::Hand(_) => CardZone::Hand,
            Src::Trash(_) => CardZone::Trash,
        })
        .collect();
    let mut combinations = vec![Vec::new()];
    for (left, (_, card)) in cands.iter().enumerate() {
        combinations.push(vec![left]);
        for (right, (_, other)) in cands.iter().enumerate().skip(left + 1) {
            if let (Some(a), Some(b)) = (ctx.registry.get(card), ctx.registry.get(other))
                && pair_colors_can_differ(a, b)
            {
                combinations.push(vec![left, right]);
            }
        }
    }
    let chosen = ctx.for_ordered_placement(
        ctx.pick_grouped_combinations_prompt(
            options,
            vec![PromptGroup::selection(
                &PLACE_PICK,
                (0..cands.len()).collect(),
                (0, 2),
            )],
            zones,
            combinations,
            &PLACE_PICK,
        ),
        &[],
    )?;
    let cards = chosen
        .iter()
        .filter_map(|&ci| match cands.get(ci) {
            Some((Src::Hand(index), _)) => Some(UnderCardPlacement::Hand {
                index: *index,
                bottom: true,
            }),
            Some((Src::Trash(index), _)) => Some(UnderCardPlacement::Trash {
                player: p,
                index: *index,
                bottom: true,
            }),
            None => None,
        })
        .collect();
    let ops = Simultaneous::PlaceCardsUnder {
        order: PlacementOrder::Selected,
        host: me.clone(),
        cards,
    }
    .into_ops();
    if ops.is_empty() {
        gain_if_four(ctx, me)
    } else {
        let placements = ops.len();
        Ok(Outcome::then_sequence(ops, move |ctx, applied| {
            if (0..placements).any(|index| applied.count(index) > 0) {
                Ok(Outcome::then_sequence(
                    vec![Op::Draw { player: p, n: 1 }],
                    move |ctx, _| gain_if_four(ctx, me),
                ))
            } else {
                gain_if_four(ctx, me)
            }
        }))
    }
}

fn gain_if_four(ctx: &Ctx, host: Iid) -> RunResult {
    let count = ctx.game.instance(&host).map_or(0, |inst| {
        inst.under_cards(ctx.registry)
            .filter(|(_, card)| hybrid_card(*card))
            .count()
    });
    Ok(if count >= 4 {
        Outcome::Sequence(vec![Op::GainMemory {
            player: ctx.controller,
            delta: 2,
        }])
    } else {
        Outcome::Nothing
    })
}

/// inherited `[End of Your Turn][Once Per Turn]`: §15-7 "by attacking with this Digimon with the
/// [Hybrid]/[Ten Warriors] trait" cost → ＜Security A. +1＞ for the attack + the mandatory attack.
static INHERITED_ATTACK_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        ctx.self_iid
            .clone()
            .clone()
            .and_then(|host| top_card_def(ctx.game, ctx.registry, host))
            .is_some_and(|d| {
                crate::card_query::catalog::ad1_020::TRAIT_EXACT_1.matches(&d)
                    || crate::card_query::catalog::ad1_020::TRAIT_EXACT_2.matches(&d)
            })
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&ATTACK_GATE),
        payment: CostPlan::One(CostPart::AttackWithSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            let Some(host) = ctx.self_iid.clone() else {
                return Ok(Outcome::Nothing);
            };
            let Some(attack) = ctx
                .game
                .current_attack()
                .filter(|attack| attack.attacker == host)
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::GrantKeyword {
                targets: vec![host],
                keyword: Kw::SecurityAttack(1),
                duration: Duration::UntilEndOfAttack(attack.attack_id),
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "AD1-020",
    name: "友樹＆拓也＆泉",
    card_type: CardType::Tamer,
    colors: &[Color::Blue, Color::Red, Color::Green],
    play_cost: CardNumber::new(5),
    also_named: &["氷見友樹", "神原拓也", "織本泉"],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-play",
            registrations: &[3],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Play this card without paying the cost.",
                "【セキュリティ】このカードをコストを支払わずに登場させる。",
                "【安全區】不需耗費消耗值即可登場。",
                "【安防】不支付费用登场此卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Main Phase] [On Play]",
                "【自分のメインフェイズ開始時】【登場時】",
                "【我方主要階段開始時】【登場時】",
                "【我方的主要阶段开始时】【登场时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] [On Play] You may place up to 2 [Hybrid] trait cards with different colors from your hand or trash under this Tamer. If this effect placed, ＜Draw 1＞. Then, if there are 4 or more [Hybrid] trait cards under this Tamer, gain 2 memory.",
                "【自分のメインフェイズ開始時】【登場時】自分の手札/トラッシュから、特徴に「ハイブリッド体」を持つ色の異なるカード2枚までをこのテイマーの下に置ける。この効果で置いたなら、≪1ドロー≫。その後、このテイマーの下に特徴に「ハイブリッド体」を持つカードが4枚以上あるなら、メモリー+2。",
                "【我方主要階段開始時】【登場時】從我方手牌/廢卡區中，可將至多2張擁有「混合體」特徵顏色不同的卡片放置在此馴獸師下面。若以此效果放置卡片，《1抽》。之後，若此馴獸師下面擁有「混合體」特徵的卡片有4張以上，記憶體+2。",
                "【我方的主要阶段开始时】【登场时】可以从我方的手牌/废弃区中，将最多2张拥有“混合体”特征且颜色不同的卡牌置于此驯兽师下方。若通过此效果放置了卡牌，则《抽1张卡》。此后，若此驯兽师下方有4张或更多拥有“混合体”特征的卡牌，则内存值+2。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[End of Your Turn] [Once Per Turn]",
                "【自分のターン終了時】[ターンに1回]",
                "【我方回合結束時】［每回合1次］",
                "【我方的回合结束时】[每回合1次]",
            )),
            text: PromptText::new(
                "[End of Your Turn] [Once Per Turn] By attacking with this Digimon with the [Hybrid] or [Ten Warriors] trait, it gains ＜Security A. +1＞ for the attack.",
                "【自分のターン終了時】[ターンに1回]特徴に「ハイブリッド体」/「十闘士」を持つこのデジモンでアタックすることで、アタック終了まで、このデジモンは≪Sアタック+1≫を得る。",
                "【我方回合結束時】［每回合1次］使用擁有「混合體」/「十鬥士」特徵的此數碼寶貝進行攻擊，在攻擊結束前，此數碼寶貝獲得《S攻擊+1》。",
                "【我方的回合结束时】[每回合1次]可用拥有“混合体”/“十斗士”特征的此数码宝贝进行攻击，直到攻击结束为止，此数码宝贝获得《安防攻击+1》效果。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::StartOf(Phase::Main),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| main_box(ctx),
            },
        ),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| main_box(ctx),
            },
        ),
        Effect::staged(
            When::EndOfTurn,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                stages: &INHERITED_ATTACK_STAGES,
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::PlayThisSecurityCard])),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // Mono-colour [Hybrid] cards (the form supplies the trait —).
    static HYB_BLUE: CardDef = CardDef {
        number: "T-HYB-B",
        name: "HybBluemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        form: Form::Hybrid,
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static HYB_GREEN: CardDef = CardDef {
        number: "T-HYB-G",
        name: "HybGreenmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        form: Form::Hybrid,
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static HYB_RED: CardDef = CardDef {
        number: "T-HYB-R",
        name: "HybRedmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        form: Form::Hybrid,
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A red/blue 2-colour [Hybrid] card (the Q6099 dual-colour pair case).
    static HYB_RB: CardDef = CardDef {
        number: "T-HYB-RB",
        name: "HybDualmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red, Color::Blue],
        form: Form::Hybrid,
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A ＜Hybrid＞-form host carrying the buried Tamer (its inherited box is live).
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        form: Form::Hybrid,
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A trait-less host: the inherited gate must refuse it.
    static PLAIN_HOST: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A low-DP security filler (the forced attack wins both checks).
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 100;
        g
    }

    #[test]
    fn data_lines() {
        assert_eq!(CARD.also_named, &["氷見友樹", "神原拓也", "織本泉"]);
        assert_eq!(CARD.colors, &[Color::Blue, Color::Red, Color::Green]);
        assert_eq!(CARD.play_cost, 5);
        assert_eq!(CARD.effects.len(), 4);
        assert_eq!(CARD.effects[0].when, When::StartOf(Phase::Main));
        assert_eq!(CARD.effects[1].when, When::OnPlay);
        assert_eq!(CARD.effects[2].when, When::EndOfTurn);
        assert_eq!(CARD.effects[2].active_at, ActiveAt::Inherited);
        assert!((CARD.effects[2].uses_per_turn == 1));
        assert_eq!(CARD.effects[3].when, When::Security);
    }

    // Drive the real start-of-Main box, including its actual placement and draw steps.
    fn start_main(mut game: Game, registry: &Registry, answers: &[Answer]) -> Game {
        game.turn = 1;
        game.memory = -3;
        game.players[0].deck = vec![FILL.number.into(); 2];
        let mut engine = Engine::new(game, registry);
        act_scripted_with_placement_order(&mut engine, Action::Pass, answers);
        engine.committed().clone()
    }

    #[test]
    fn places_hand_and_trash_draws_and_gains_memory() {
        let reg = Registry::new(vec![&CARD, &HYB_BLUE, &HYB_RED, &HYB_GREEN, &FILL]);
        let mut g = base();
        g.players[0]
            .battle
            .push(inst(5, &["T-HYB-G", "T-HYB-G", "AD1-020"]));
        g.players[0].hand = vec![HYB_BLUE.number.into()];
        g.players[0].trash = vec![HYB_RED.number.into()];
        let c = start_main(g, &reg, &[Answer::Indices(vec![0, 1])]);
        assert_eq!(c.players[0].battle[0].stack().len(), 5);
        assert!(c.players[0].trash.is_empty());
        assert_eq!(
            c.players[0].hand,
            vec![FILL.number; 2],
            "turn draw then actual-placement draw"
        );
        assert_eq!(
            c.memory, 5,
            "turn starts at 3 then four actual Hybrid sources gain 2"
        );
    }

    #[test]
    fn same_mono_color_pair_rejected() {
        let reg = Registry::new(vec![&CARD, &HYB_BLUE, &FILL]);
        let mut g = base();
        g.players[0].battle.push(inst(5, &["AD1-020"]));
        g.players[0].hand = vec![HYB_BLUE.number.into(); 2];
        let c = start_main(g, &reg, &[Answer::Indices(vec![0])]);
        assert_eq!(
            c.players[0].battle[0].stack(),
            &[HYB_BLUE.number, CARD.number]
        );
        assert_eq!(
            c.players[0].hand,
            vec![HYB_BLUE.number, FILL.number, FILL.number]
        );
        assert_eq!(c.memory, 3);
    }

    #[test]
    fn dual_color_pair_allowed_q6099() {
        let reg = Registry::new(vec![&CARD, &HYB_RB, &FILL]);
        let mut g = base();
        g.players[0].battle.push(inst(5, &["AD1-020"]));
        g.players[0].hand = vec![HYB_RB.number.into(); 2];
        let c = start_main(g, &reg, &[Answer::Indices(vec![0, 1])]);
        assert_eq!(
            c.players[0].battle[0].stack(),
            &[HYB_RB.number, HYB_RB.number, CARD.number]
        );
        assert_eq!(c.players[0].hand, vec![FILL.number; 2]);
        assert_eq!(c.memory, 3);
    }

    // Q6100: with NO candidates at all, the "Then" clause still runs — 4 [Hybrid] already under
    // ⇒ +2 memory, and no draw (nothing was placed).
    #[test]
    fn then_clause_runs_without_placement_q6100() {
        let reg = Registry::new(vec![&CARD, &HYB_GREEN]);
        let mut g = base();
        g.players[0].battle.push(inst(
            5,
            &["T-HYB-G", "T-HYB-G", "T-HYB-G", "T-HYB-G", "AD1-020"],
        ));
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(5),
            Some("AD1-020".into()),
            0,
            crate::LiveEvent::InvokedOnPlay { iid: 5 },
            When::OnPlay,
            None,
            None,
            None,
            &[],
            0,
        );
        match main_box(&ctx).expect("no pause") {
            crate::OutcomeData::Sequence(ops) => {
                assert_eq!(
                    ops.len(),
                    1,
                    "only the memory gain — no placement, no draw: {ops:?}"
                );
                assert!(
                    matches!(
                        ops.first(),
                        Some(crate::OpData::GainMemory {
                            player: 0,
                            delta: 2
                        })
                    ),
                    "4 [Hybrid] already under → +2 memory even with nothing placed"
                );
            }
            other => panic!("expected ops, got {other:?}"),
        }
    }

    // Inherited [End of Your Turn]: buried under a ＜Hybrid＞ host → gate yes → the forced attack
    // runs with ＜Security A. +1＞ (BOTH of the opponent's 2 security cards get checked).
    #[test]
    fn inherited_end_of_turn_attack_with_sec_plus_one() {
        let reg = Registry::new(vec![&CARD, &HOST, &FILL]);
        let mut g = base();
        g.memory = 3;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["AD1-020", "T-HOST"]));
        g.players[1].security = vec![
            SecCard::down("T-FILL".into()),
            SecCard::down("T-FILL".into()),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = crate::cards::common::act_with_placement_order(&mut e, Action::Pass);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(true))
                }
                DecisionKind::ChooseMode { .. } => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Number(0))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Number(options.len() as i32),
                    )
                }
                _ => crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[1].security.len(),
            0,
            "＜Security A. +1＞ → the forced attack checked BOTH security cards"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "the attack was declared (§11-2: the attacker suspended)"
        );
    }

    // Declining the §15-7 cost gate = no attack, no grant (the security stack is untouched).
    #[test]
    fn inherited_gate_declined_no_attack() {
        let reg = Registry::new(vec![&CARD, &HOST, &FILL]);
        let mut g = base();
        g.memory = 3;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["AD1-020", "T-HOST"]));
        g.players[1].security = vec![
            SecCard::down("T-FILL".into()),
            SecCard::down("T-FILL".into()),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = crate::cards::common::act_with_placement_order(&mut e, Action::Pass);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(false));
        }
        let c = e.committed();
        assert_eq!(
            c.players[1].security.len(),
            2,
            "declined → no attack happened"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| !i.suspended),
            "declined → the host never declared"
        );
    }

    // The inherited gate refuses a host without the [Hybrid]/[Ten Warriors] trait.
    #[test]
    fn inherited_requires_hybrid_or_ten_warriors_host() {
        let reg = Registry::new(vec![&CARD, &PLAIN_HOST]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["AD1-020", "T-PLAIN"]));
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("AD1-020".into()),
            0,
            crate::LiveEvent::TurnEnded,
            When::EndOfTurn,
            None,
            None,
            None,
            &[],
            0,
        ))
        .test_activation();
        assert!(
            matches!(
                CARD.effects[2].test_run(&ctx).expect("no pause"),
                crate::OutcomeData::Nothing
            ),
            "a trait-less host must neither prompt nor attack"
        );
    }

    // box1 [On Play], run through the ENGINE (the tests above call the pure handler directly):
    // playing from hand, place the hand blue + trash red [Hybrid] cards → ＜Draw 1＞.
    #[test]
    fn on_play_engine_places_hand_and_trash_draws() {
        let reg = Registry::new(vec![&CARD, &HYB_BLUE, &HYB_RED]);
        let mut g = base();
        g.players[0].hand = vec!["AD1-020".into(), "T-HYB-B".into()];
        g.players[0].trash = vec!["T-HYB-R".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted_with_placement_order(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[
                Answer::Indices(vec![0, 1]), // hand and trash sources in one decision
            ],
        );
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack().contains(&"AD1-020".to_string()))
            .expect("Tamer landed");
        assert!(host.stack().contains(&"T-HYB-B".to_string()));
        assert!(host.stack().contains(&"T-HYB-R".to_string()));
        assert!(
            c.players[0].hand.iter().any(|c| c == "T-FILL"),
            "＜Draw 1＞"
        );
        assert!(c.players[0].trash.is_empty(), "the trash card left");
    }

    // box0 [Start of Your Main Phase], run through the ENGINE: p1 passes, opening p0's Main
    // phase — the box fires there (not from a play), placing the sole hand [Hybrid] card.
    #[test]
    fn start_of_main_engine_places_hand_draws() {
        let reg = Registry::new(vec![&CARD, &HYB_BLUE]);
        let mut g = base();
        g.turn = 1; // p1's turn — passing opens p0's turn
        g.memory = -3;
        g.players[0].battle.push(inst(5, &["AD1-020"]));
        g.players[0].hand = vec!["T-HYB-B".into()];
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted_with_placement_order(
            &mut e,
            Action::Pass,
            // The sole candidate is selected in the same window; no second-card question follows.
            &[Answer::Indices(vec![0])],
        );
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 5)
            .expect("Tamer still there");
        assert!(
            host.stack().contains(&"T-HYB-B".to_string()),
            "the hand [Hybrid] was placed at the start of p0's Main phase"
        );
        assert!(
            !c.players[0].hand.iter().any(|c| c == "T-HYB-B"),
            "the hand card left (the turn-start draw put a filler card in its place)"
        );
    }

    // box3 [Security]: revealed off an attack, this Tamer plays itself for free.
    #[test]
    fn security_plays_itself_for_free() {
        let reg = Registry::new(vec![&CARD, &FILL]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-FILL"])); // a Red attacker
        g.players[1].security = vec!["AD1-020".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted_with_placement_order(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[],
        );
        let c = e.committed();
        assert!(c.players[1].security.is_empty(), "checked");
        assert!(
            c.players[1].trash.is_empty(),
            "NOT trashed — played instead"
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["AD1-020".to_string()]),
            "AD1-020 placed itself as a Tamer for free"
        );
    }
    #[test]
    fn kongou_leaves_no_legal_by_attack_and_no_reward_question() {
        let reg = Registry::new(
            ["AD1-020", "BT7-011", "BT9-103", "ST5-03", "ST1-02"]
                .into_iter()
                .map(|id| crate::cards::card(id).unwrap())
                .collect(),
        );
        let mut g = base();
        g.turn = 1;
        g.memory = -10;
        g.players[0].battle.push(inst(1, &["AD1-020", "BT7-011"]));
        g.players[1].battle.push(inst(2, &["ST5-03"]));
        g.players[1].hand.push("BT9-103".into());
        for player in &mut g.players {
            player.deck = vec!["ST1-02".into(); 4];
            player.security = vec!["ST1-02".into(); 3];
        }
        let mut engine = Engine::new(g, &reg);
        assert_eq!(
            crate::cards::common::act_with_placement_order(
                &mut engine,
                Action::UseOption {
                    player: 1,
                    hand_idx: 0
                }
            ),
            StepResult::Idle
        );
        assert_eq!(
            crate::cards::common::act_with_placement_order(&mut engine, Action::Pass),
            StepResult::Idle
        );
        assert_eq!(engine.committed().turn, 0);
        assert_eq!(
            crate::cards::common::act_with_placement_order(&mut engine, Action::Pass),
            StepResult::Idle,
            "no legal attack means no By gate"
        );
        assert_eq!(engine.committed().players[1].security.len(), 3);
        assert!(
            !engine
                .events()
                .iter()
                .any(|event| matches!(event, ClientEvent::AttackDeclared { .. }))
        );
    }
}
