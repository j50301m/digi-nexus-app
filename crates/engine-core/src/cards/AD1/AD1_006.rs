//! AD1-006 Shoutmon X7（シャウトモンX7） — Digimon / Red·Black·Blue / Lv.6 / DP 13000 / play 13 / Mega / Data /
//!   [Composite]/[Xros Heart]/[Blue Flare].
//! Digivolve: Red·Black·Blue Lv.5: Cost 5 (§4-24 three single-colour OR lines).
//! [Special Digivolution Condition] [Digivolve] Lv.6 w/[Xros Heart]/[Blue Flare] trait: Cost 2
//! Effect: [On Play] [When Digivolving] [When Attacking] [Once Per Turn] You may return 1 of your
//!           opponent's Digimon with as much or less DP as this Digimon to the bottom of the deck.
//!           Then, this Digimon may unsuspend.
//!         [All Turns] When this Digimon would leave the battle area other than by DigiXros, from
//!           this Digimon's digivolution cards, you may place up to 4 [Xros Heart] or [Blue Flare]
//!           trait Digimon cards under 1 of your Tamers and play 1 such card without paying the
//!           cost.
//! [Special Play Condition] DigiXros -2:
//!   [OmniShoutmon]×[ZeigGreymon]×[Ballistamon]×[Dorulumon]×[Starmons]×[Sparrowmon]
//! Inherited: (none) / Security: (none)
//! Q&A:
//!   Q6059: the card played by the [All Turns] effect must itself be [Xros Heart]/[Blue Flare].
//!   Q6060: the placed under-Tamer cards CAN be chosen as DigiXros materials for the played card.
//!   Q6061: this card in the battle area can be chosen for a DigiXros on the played cards.
//!   Q6062: with a Tamer you MUST place at least 1 card before playing (no direct play), and the
//!          played card comes from the original host's remaining digivolution cards; saving its
//!          only card leaves nothing to play.
//!   Q6063: with NO Tamer you may still play 1 such card directly from the digivolution cards.
//!
//!
//! References: Q6052, §15-14-1.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ad1_006::DIRECT_PLAY_PICK;

use crate::decision::prompt::catalog::ad1_006::DIRECT_PLAY_GATE;

use crate::decision::prompt::catalog::ad1_006::SAVE_PICK;

use crate::decision::prompt::catalog::ad1_006::RETURN_PICK;
use crate::decision::prompt::catalog::ad1_006::UNSUSPEND_GATE;
/// "[Xros Heart] or [Blue Flare] trait Digimon card" (a digivolution-card printed def).
fn xh_or_bf_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (crate::card_query::catalog::ad1_006::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::ad1_006::TRAIT_EXACT_2.matches(&d))
}

/// box1 (all three timings, one shared OPT key): optional return of 1 opponent Digimon with DP ≤
/// this Digimon's to the deck bottom; THEN an independent optional self-unsuspend.
fn return_then_unsuspend(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let mut ops: Vec<Op> = Vec::new();
    // Part 1: "You may return 1 of your opponent's Digimon with as much or less DP as this
    // Digimon to the bottom of the deck." — labeled gate (skipped without candidates), then a
    // mandatory labeled pick.
    let dp = ctx.dp(&me);
    if !ctx
        .all_digimons(Filter::opponent_digimon().max_dp(dp))
        .is_empty()
        && let Some(t) =
            ctx.pick_digimon_prompt(Filter::opponent_digimon().max_dp(dp), true, &RETURN_PICK)?
    {
        ops.push(Op::ReturnToDeckBottom { iid: t, top: false });
    }
    if ops.is_empty() {
        return unsuspend_after_return(ctx);
    }
    Ok(Outcome::then_sequence(ops, |ctx, _| {
        unsuspend_after_return(ctx)
    }))
}

fn unsuspend_after_return(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let mut ops = Vec::new();
    if ctx.pick_yesno_prompt(&UNSUSPEND_GATE)? {
        ops.push(Op::Unsuspend { iid: me });
    }
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

/// box2 `[All Turns]` (`When::WouldLeaveSelf`): place up to 4 [XH]/[BF]-trait Digimon digivolution
/// cards under 1 of your Tamers, then play 1 remaining under the original host (Q6062); with no Tamer, play 1
/// such card directly (Q6063). The leave is not prevented.
fn would_leave_save_and_play(ctx: &ActivationCtx) -> RunResult {
    let Event::WouldLeave { iid, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if iid != me {
        return Ok(Outcome::Nothing);
    }
    let Some(inst) = ctx.game.instance(&me) else {
        return Ok(Outcome::Nothing);
    };
    // The [XH]/[BF]-trait Digimon digivolution cards (strictly below the active top), kept with
    // their stack index. Face-down digivolution cards have no card information (§4-7-9) — no
    // trait, so they can never qualify.
    let matching: Vec<(usize, CardId)> = inst
        .under_cards_with_ids(ctx.registry)
        .filter(|(_, _source_id, d)| xh_or_bf_digimon(*d))
        .map(|(i, source_id, _d)| (i, source_id.to_string()))
        .collect();
    if matching.is_empty() {
        return Ok(Outcome::Nothing);
    }
    // The controller's battle-area Tamers (the placement destination).
    let tamers: Vec<Iid> = ctx
        .game
        .battle(ctx.controller)
        .filter(|i| top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| d.is_tamer()))
        .map(|i| i.iid())
        .collect();
    if tamers.is_empty() {
        // Q6063: no Tamer is required for playing directly from digivolution cards.
        let locations: Vec<_> = matching
            .iter()
            .map(|(position, _)| (me.clone(), *position))
            .collect();
        let Some(selected) = ctx
            .activate_selection(&DIRECT_PLAY_GATE, |ctx| {
                ctx.for_play(
                    ctx.controller,
                    CardZone::Under,
                    ctx.choose_under_locations_prompt(&locations, (1, 1), &DIRECT_PLAY_PICK),
                )
            })?
            .and_then(|cards| cards.first().cloned())
        else {
            return Ok(Outcome::Nothing);
        };
        return Ok(Outcome::Sequence(vec![Op::PlayUnderCardAsDigimon {
            card: selected,
            payment: Payment::WithoutPaying,
            trigger_on_play: true,
            then_grant: None,
        }]));
    }
    // Tamer branch — opt-in gate first; once activated Q6062 makes ≥1 placement mandatory,
    // hence the min-1 mass pick (deliberate exception to the "up to N is label-only" rule).
    let cap = 4usize.min(matching.len()) as u8;
    let locations = matching
        .iter()
        .map(|&(position, _)| (me.clone(), position))
        .collect::<Vec<_>>();
    let Some((selected, tamer)) = ctx.for_ordered_placement(
        ctx.choose_under_transfer_prompt(
            &locations,
            (1, cap),
            true,
            &tamers,
            &SAVE_PICK,
            &MATERIAL_SAVE_TAMER_PROMPT,
        ),
        &[CardZone::Battle],
    )?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::then_sequence(
        vec![Op::SaveDigivolutionCardsUnderTamer {
            order: PlacementOrder::Selected,
            from: me.clone(),
            tamer,
            cards: UnderCardSet::Chosen(selected),
        }],
        move |ctx, _| {
            // Q6062: only the original host's remaining cards may be played, not saved cards.
            let matching: Vec<(usize, CardId)> = ctx
                .game
                .instance(&me)
                .map(|inst| {
                    inst.under_cards_with_ids(ctx.registry)
                        .filter(|(_, _source_id, d)| xh_or_bf_digimon(*d))
                        .map(|(index, source_id, _d)| (index, source_id.to_string()))
                        .collect()
                })
                .unwrap_or_default();
            if matching.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let locations: Vec<_> = matching
                .iter()
                .map(|(position, _)| (me.clone(), *position))
                .collect();
            let Some(selected) = ctx
                .for_play(
                    ctx.controller,
                    CardZone::Under,
                    ctx.choose_under_locations_prompt(&locations, (1, 1), &DIRECT_PLAY_PICK),
                )?
                .first()
                .cloned()
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::PlayUnderCardAsDigimon {
                card: selected,
                payment: Payment::WithoutPaying,
                trigger_on_play: true,
                then_grant: None,
            }]))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "AD1-006",
    name: "シャウトモンX7",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Black, Color::Blue],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(13000),
    play_cost: CardNumber::new(13),
    traits: &[
        crate::TypeTrait::COMPOSITE,
        crate::TypeTrait::XROS_HEART,
        crate::TypeTrait::BLUE_FLARE,
    ],
    digivolve: &[
        // Base: Red·Black·Blue Lv.5 Cost 5 — §4-24 three single-colour OR lines.
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        // SDC: [Digivolve] Lv.6 w/[Xros Heart]/[Blue Flare] trait: Cost 2 — trait-OR = two lines.
        DigivolveReq {
            traits: &["クロスハート"],
            level: Some(6),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            traits: &["ブルーフレア"],
            level: Some(6),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
    ],
    // DigiXros -2: [OmniShoutmon] × [ZeigGreymon] × [Ballistamon] × [Dorulumon] × [Starmons] ×
    // [Sparrowmon] — six named max-1 slots.
    digixros: &[XrosReq {
        materials: &[
            XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["オメガシャウトモン"]),
                ..XrosMaterialSpec::EMPTY
            },
            XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["ジークグレイモン"]),
                ..XrosMaterialSpec::EMPTY
            },
            XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["バリスタモン"]),
                ..XrosMaterialSpec::EMPTY
            },
            XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["ドルルモン"]),
                ..XrosMaterialSpec::EMPTY
            },
            XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["スターモンズ"]),
                ..XrosMaterialSpec::EMPTY
            },
            XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["スパロウモン"]),
                ..XrosMaterialSpec::EMPTY
            },
        ],
        cost_reduction: 2,
        distinct_numbers: false,
        distinct_names: false,
    }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving] [When Attacking] [Once Per Turn]",
                "【登場時】【進化時】【アタック時】[ターンに1回]",
                "【登場時】【進化時】【攻擊時】［每回合1次］",
                "【登场时】【进化时】【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] [When Attacking] [Once Per Turn] You may return 1 of your opponent's Digimon with as much or less DP as this Digimon to the bottom of the deck. Then, this Digimon may unsuspend.",
                "【登場時】【進化時】【アタック時】[ターンに1回]このデジモンのDP以下の相手のデジモン1体をデッキの下に戻せる。その後、このデジモンをアクティブにできる。",
                "【登場時】【進化時】【攻擊時】［每回合1次］可將對方1隻DP值低於等於此數碼寶貝的數碼寶貝放回卡組下面。之後，此數碼寶貝可置為活動狀態。",
                "【登场时】【进化时】【攻击时】[每回合1次]可以将对方1只DP不高于此数码宝贝DP的数码宝贝放回到其卡组最下方。此后，可以将此数码宝贝转换为活跃状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[3],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When this Digimon would leave the battle area other than by DigiXros, from this Digimon's digivolution cards, you may place up to 4 [Xros Heart] or [Blue Flare] trait Digimon cards under 1 of your Tamers and play 1 such card without paying the cost.",
                "【お互いのターン】このデジモンがデジクロス以外でバトルエリアを離れるとき、このデジモンの進化元から、特徴に「クロスハート」/「ブルーフレア」を持つデジモンカード4枚までを自分のテイマー1体の下に置き、1枚をコストを支払わずに登場できる。",
                "【雙方回合】此數碼寶貝因數碼合體以外的原因離開戰鬥區時，從此數碼寶貝的進化元中，將擁有「Xros Heart」/「藍 Flare」特徵的數碼寶貝卡至多4張放置在我方1隻馴獸師下面、1張不需耗費消耗值即可登場。",
                "【双方的回合】当此数码宝贝因数码合体以外的方式将要离开战斗区时，可以从此数码宝贝的进化源中，将最多4张拥有“Xros Heart”/“蓝色闪耀”特征的数码宝贝卡牌置于我方1张驯兽师的下方，并不支付费用登场1张拥有“Xros Heart”/“蓝色闪耀”特征的数码宝贝卡牌。",
            ),
        },
    ],
    effects: {
        static BOX_0: EffectBox = EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| return_then_unsuspend(ctx),
        };
        &[
            BOX_0.at(When::OnPlay),
            BOX_0.at(When::WhenDigivolving),
            BOX_0.at(When::WhenAttacking),
            Effect::new(
                When::WouldLeaveSelf,
                EffectBox {
                    turn: TurnScope::Always,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| would_leave_save_and_play(ctx),
                },
            ),
        ]
    },
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static XH1: CardDef = CardDef {
        number: "T-XH1",
        name: "Xrosmon One",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::XROS_HEART],
        ..CardDef::EMPTY
    };
    static XH2: CardDef = CardDef {
        number: "T-XH2",
        name: "Xrosmon Two",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::BLUE_FLARE],
        ..CardDef::EMPTY
    };
    static XH3: CardDef = CardDef {
        number: "T-XH3",
        name: "Xrosmon Three",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::XROS_HEART],
        ..CardDef::EMPTY
    };
    // A traitless under-card — must never be offered by box2's trait-filtered picks.
    static NX: CardDef = CardDef {
        number: "T-NX",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-TM",
        name: "工藤タイキ",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static SMALL: CardDef = CardDef {
        number: "T-SM",
        name: "Smallmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static BIG: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(13),
        ..CardDef::EMPTY
    };
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Deletermon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(0),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    let t = ctx.pick_digimon(crate::FilterData::opponent_digimon(), false)?;
                    Ok(match t {
                        Some(iid) => crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                            iid: ctx.game.test_reference(iid),
                        }]),
                        None => crate::OutcomeData::Nothing,
                    })
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    fn registry() -> Registry {
        Registry::new(vec![
            &CARD, &XH1, &XH2, &XH3, &NX, &TAMER, &SMALL, &BIG, &DELETER,
        ])
    }

    // box1 [When Attacking]: return a DP-13000 (boundary: equal qualifies) opponent to the deck
    // bottom, then unsuspend self; the battle vs the 3000-DP defender still resolves.
    #[test]
    fn when_attacking_returns_to_deck_bottom_and_unsuspends() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, &["AD1-006"], false)); // entered_turn 0 → may attack
        g.players[1].battle.push(inst(20, &["T-SM"], true)); // suspended defender
        g.players[1].battle.push(inst(21, &["T-BIG"], false)); // 13000 DP — the return target
        g.players[1].deck = vec!["T-SM".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(20),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().map(|d| d.kind.selection_kind().clone()) {
                Some(DecisionKind::ChooseDigimon { .. }) => e.answer_choice(Answer::Iids(vec![21])),
                Some(DecisionKind::ChoosePendingEffect { options }) => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)), // both yes/no gates: opt in
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 21),
            "the 13000-DP Digimon left the battle area (equal DP qualifies)"
        );
        assert_eq!(
            c.players[1].deck.first().map(|card| card.as_str()),
            Some("T-BIG"),
            "returned to the deck BOTTOM (Vec front)"
        );
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("attacker");
        assert!(!me.suspended, "this Digimon unsuspended via the Then-part");
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 20),
            "the battle still resolved — the 3000-DP defender lost"
        );
    }

    // box1 [On Play]: return the 13000-DP (equal — "as much or less") opponent to the deck
    // bottom. Not suspended when freshly played, so the "then" unsuspend clause never asks.
    #[test]
    fn on_play_returns_to_deck_bottom() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 100;
        g.players[0].hand = vec!["AD1-006".into()];
        g.players[1].battle.push(inst(21, &["T-BIG"], false));
        g.players[1].deck = vec!["T-SM".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().map(|d| d.kind.selection_kind().clone()) {
                Some(DecisionKind::ChooseDigimon { .. }) => e.answer_choice(Answer::Iids(vec![21])),
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 21),
            "the 13000-DP opponent was returned to the deck bottom"
        );
        assert_eq!(
            c.players[1].deck.first().map(|card| card.as_str()),
            Some("T-BIG"),
            "returned to the deck BOTTOM (Vec front)"
        );
    }

    // box1 [When Digivolving]: digivolving via the SDC trait line also fires the shared handler
    // (box #1, sharing the OPT key with [On Play]'s #0 — a different test, a fresh game).
    #[test]
    fn when_digivolving_returns_to_deck_bottom() {
        static SRC6: CardDef = CardDef {
            number: "T-SRC6",
            name: "T-SRC6",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(6),
            dp: CardNumber::new(10000),
            play_cost: CardNumber::new(10),
            traits: &[crate::TypeTrait::XROS_HEART],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SRC6, &BIG, &SMALL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 2;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, &["T-SRC6"], false));
        g.players[0].hand = vec!["AD1-006".into()];
        g.players[1].battle.push(inst(21, &["T-BIG"], false));
        g.players[1].deck = vec!["T-SM".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().map(|d| d.kind.selection_kind().clone()) {
                Some(DecisionKind::ChooseDigimon { .. }) => e.answer_choice(Answer::Iids(vec![21])),
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 21),
            "the opponent Digimon was returned to the deck bottom"
        );
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(
            host.stack_top().map(String::as_str),
            Some("AD1-006"),
            "the digivolution completed"
        );
    }

    // Q6062: saved cards stay under the Tamer; play from the original host's remaining
    // digivolution cards. Saving all qualifying cards leaves nothing to play.
    #[test]
    fn would_leave_with_tamer_places_under_tamer_and_plays_one() {
        let reg = registry();
        for save_all in [false, true] {
            let mut g = Game::new();
            g.turn = 1; // p1 acts
            g.phase = Phase::Main;
            g.turn_count = 6;
            g.memory = -3; // p1's side of the memory axis
            g.next_iid = 100;
            g.players[0].battle.push(inst(
                1,
                &["T-NX", "T-XH1", "T-XH2", "T-XH3", "AD1-006"],
                false,
            ));
            g.players[0].battle.push(inst(2, &["T-TM"], false));
            g.players[1].battle.push(inst(3, &["T-DEL"], false));
            let mut e = Engine::new(g, &reg);
            let mut r = crate::cards::common::act_with_placement_order(
                &mut e,
                Action::ActivateMain { iid: 3 },
            );
            let mut guard = 0;
            while r == StepResult::AwaitDecision && guard < 25 {
                guard += 1;
                let d = e.decision().expect("decision");
                let label = d.prompt.label.clone();
                r = match d.kind.selection_kind().clone() {
                    // Deleter targets Shoutmon X7 (iid 1).
                    DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                        crate::cards::common::resume_with_placement_order(
                            &mut e,
                            Answer::Iids(vec![1]),
                        )
                    }
                    DecisionKind::YesNo | DecisionKind::Confirm => {
                        crate::cards::common::resume_with_placement_order(
                            &mut e,
                            Answer::Bool(true),
                        )
                    }
                    DecisionKind::ChooseMaterials { .. }
                        if label == Some(SAVE_PICK.text().clone()) =>
                    {
                        crate::cards::common::resume_with_placement_order(
                            &mut e,
                            Answer::Indices(if save_all {
                                vec![0, 1, 2, 3]
                            } else {
                                vec![1, 2, 3]
                            }),
                        )
                    }
                    DecisionKind::ChooseCards { .. } => {
                        crate::cards::common::resume_with_placement_order(
                            &mut e,
                            Answer::Indices(vec![0]),
                        )
                    }
                    DecisionKind::ChoosePendingEffect { options } => {
                        crate::cards::common::resume_with_placement_order(
                            &mut e,
                            Answer::Number(options.len() as i32),
                        )
                    }
                    _ => crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Iids(vec![]),
                    ),
                };
            }
            let c = e.committed();
            assert!(
                !c.players[0].battle.iter().any(|i| i.iid == 1),
                "Shoutmon X7 left (the leave is not prevented)"
            );
            let tamer = c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .expect("Tamer");
            assert_eq!(
                tamer.stack(),
                if save_all {
                    vec![
                        "T-XH3".to_string(),
                        "T-XH2".to_string(),
                        "T-XH1".to_string(),
                        "T-TM".to_string(),
                    ]
                } else {
                    vec!["T-XH3".to_string(), "T-XH2".to_string(), "T-TM".to_string()]
                },
                "every saved card stays under the Tamer in chosen top-first order"
            );
            assert_eq!(
                c.players[0]
                    .battle
                    .iter()
                    .any(|i| i.stack_top().map(String::as_str) == Some("T-XH1")),
                !save_all,
                "only an unsaved card from the leaving host is played"
            );
            assert!(
                c.players[0].trash.iter().any(|x| x == "T-NX"),
                "the traitless under-card was not placeable — it trashed with the leave"
            );
            assert!(
                c.players[0].trash.iter().any(|x| x == "AD1-006"),
                "the deleted top card itself trashed"
            );
            assert!(
                !c.players[0]
                    .trash
                    .iter()
                    .any(|x| x == "T-XH1" || x == "T-XH2" || x == "T-XH3"),
                "no saved/played card leaked into the trash"
            );
        }
    }

    // box2 with NO Tamer (Q6063): still allowed to play 1 [XH]/[BF] card directly from the
    // digivolution cards; the rest trashes with the leave.
    #[test]
    fn would_leave_without_tamer_plays_one_directly() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 1; // p1 acts
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -3;
        g.next_iid = 100;
        g.players[0]
            .battle
            .push(inst(1, &["T-XH1", "T-XH2", "AD1-006"], false));
        g.players[1].battle.push(inst(3, &["T-DEL"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().map(|d| d.kind.selection_kind().clone()) {
                Some(DecisionKind::ChooseDigimon { options, .. }) if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                Some(DecisionKind::YesNo) => e.answer_choice(Answer::Bool(true)),
                // Direct play pick → position 1 = T-XH2 (stack index mapping).
                Some(DecisionKind::ChooseCards { .. }) => e.answer_choice(Answer::Indices(vec![1])),
                Some(DecisionKind::ChoosePendingEffect { options }) => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-XH2")),
            "T-XH2 was played directly from the digivolution cards (Q6063)"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-XH1"),
            "the unplayed under-card trashed with the leave"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "AD1-006"),
            "the deleted top card trashed"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "T-XH2"),
            "the played card is not in the trash"
        );
    }

    // DigiXros -2 with all six named materials → play cost 13 − 6×2 = 1.
    #[test]
    fn digixros_full_six_materials_costs_one() {
        static OMNI: CardDef = CardDef {
            number: "T-OM",
            name: "オメガシャウトモン",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(5),
            dp: CardNumber::new(7000),
            play_cost: CardNumber::new(7),
            traits: &[crate::TypeTrait::XROS_HEART],
            ..CardDef::EMPTY
        };
        static ZEIG: CardDef = CardDef {
            number: "T-ZG",
            name: "ジークグレイモン",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(5),
            dp: CardNumber::new(7000),
            play_cost: CardNumber::new(7),
            traits: &[crate::TypeTrait::BLUE_FLARE],
            ..CardDef::EMPTY
        };
        static BALLISTA: CardDef = CardDef {
            number: "T-BA",
            name: "バリスタモン",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            traits: &[crate::TypeTrait::XROS_HEART],
            ..CardDef::EMPTY
        };
        static DORULU: CardDef = CardDef {
            number: "T-DO",
            name: "ドルルモン",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
            traits: &[crate::TypeTrait::XROS_HEART],
            ..CardDef::EMPTY
        };
        static STAR: CardDef = CardDef {
            number: "T-ST",
            name: "スターモンズ",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            traits: &[crate::TypeTrait::XROS_HEART],
            ..CardDef::EMPTY
        };
        static SPARROW: CardDef = CardDef {
            number: "T-SP",
            name: "スパロウモン",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            traits: &[crate::TypeTrait::XROS_HEART],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![
            &CARD, &OMNI, &ZEIG, &BALLISTA, &DORULU, &STAR, &SPARROW,
        ]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 100;
        g.players[0].hand = vec!["AD1-006".into()];
        g.players[0].battle.push(inst(1, &["T-OM"], false));
        g.players[0].battle.push(inst(2, &["T-ZG"], false));
        g.players[0].battle.push(inst(3, &["T-BA"], false));
        g.players[0].battle.push(inst(4, &["T-DO"], false));
        g.players[0].battle.push(inst(5, &["T-ST"], false));
        g.players[0].battle.push(inst(6, &["T-SP"], false));
        let before = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::DigiXros {
            player: 0,
            hand_idx: 0,
            materials: vec![
                crate::XrosMaterialData::Battle(1),
                crate::XrosMaterialData::Battle(2),
                crate::XrosMaterialData::Battle(3),
                crate::XrosMaterialData::Battle(4),
                crate::XrosMaterialData::Battle(5),
                crate::XrosMaterialData::Battle(6),
            ],
        });
        let mut guard = 0;
        let mut saw_unsuspend_choice = false;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let decision = e.decision().expect("actual DigiXros pause").clone();
            r = match decision.kind.selection_kind() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    assert_eq!(decision.prompt.label.as_ref(), Some(UNSUSPEND_GATE.text()));
                    saw_unsuspend_choice = true;
                    e.answer_choice(Answer::Bool(false))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected DigiXros choice: {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            saw_unsuspend_choice,
            "the active arrival retains its optional self choice"
        );
        let c = e.committed();
        assert_eq!(before - c.memory, 1, "DigiXros -2 ×6: 13 − 12 = 1 paid");
        let x7 = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("AD1-006"))
            .expect("Shoutmon X7 in play");
        assert_eq!(
            x7.stack().len(),
            7,
            "all six materials placed under Shoutmon X7"
        );
    }
    #[test]
    fn self_gate_same_state_secondary_choice_preserves_frame_use() {
        use crate::state_selection_test_support::{
            answer as self_gate_answer, input as self_gate_input, instance as self_gate_instance,
        };
        let registry = Registry::new(crate::cards::all_cards());
        assert_eq!(crate::cards::card_st1_09::CARD.level, CardNumber::new(5));
        assert!(crate::cards::card_st1_09::CARD.colors.contains(&Color::Red));
        assert_eq!(CARD.level, CardNumber::new(6));
        for suspended in [false, true] {
            for (return_first, accept_secondary) in
                [(true, true), (true, false), (false, true), (false, false)]
            {
                let mut game = Game::new();
                game.turn = 0;
                game.phase = Phase::Main;
                game.turn_count = 5;
                game.memory = 10;
                game.next_iid = 100;
                game.players[0]
                    .battle
                    .push(self_gate_instance(1, &["ST1-09"], suspended));
                game.players[0]
                    .battle
                    .push(self_gate_instance(2, &["ST1-03"], false));
                game.players[0].hand = vec!["AD1-006".into()];
                game.players[0].deck = vec!["ST1-03".into(); 2];
                game.players[1]
                    .battle
                    .push(self_gate_instance(9, &["ST1-03"], false));
                game.players[1]
                    .battle
                    .push(self_gate_instance(10, &["ST1-03"], false));
                game.players[1].security = vec![SecCard::down("ST1-03".into()); 2];
                let mut engine = Engine::new(game, &registry);
                let mut result = self_gate_input(
                    &mut engine,
                    &registry,
                    Ok(Action::Digivolve {
                        player: 0,
                        hand_idx: 0,
                        target: 1,
                    }),
                );
                let mut gates = 0;
                let mut returns = 0;
                for _ in 0..20 {
                    if result != StepResult::AwaitDecision {
                        break;
                    }
                    let decision = engine.decision().expect("real digivolution pause").clone();
                    let answer = if decision.prompt.label.as_ref() == Some(RETURN_PICK.text()) {
                        returns += 1;
                        assert!(
                            matches!(decision.kind.selection_kind(), DecisionKind::ChooseDigimon { options, .. } if options == &[9, 10])
                        );
                        if return_first {
                            Answer::Iids(vec![9])
                        } else {
                            Answer::Iids(vec![])
                        }
                    } else if decision.prompt.label.as_ref() == Some(UNSUSPEND_GATE.text()) {
                        gates += 1;
                        assert_eq!(decision.chooser, 0);
                        assert_eq!(decision.prompt.source.as_deref(), Some("AD1-006"));
                        assert_eq!(
                            engine.game().players[1]
                                .battle
                                .iter()
                                .any(|instance| instance.iid == 9),
                            !return_first,
                            "Then reads the completed return"
                        );
                        assert!(
                            engine.game().players[1]
                                .battle
                                .iter()
                                .any(|instance| instance.iid == 10 && !instance.suspended)
                        );
                        let carrier = engine.game().players[0]
                            .battle
                            .iter()
                            .find(|instance| instance.iid == 1)
                            .expect("original continuation carrier");
                        assert_eq!(carrier.suspended, suspended);
                        assert_eq!(
                            carrier
                                .stack()
                                .iter()
                                .map(|card| card.as_str())
                                .collect::<Vec<_>>(),
                            vec!["ST1-09", "AD1-006"]
                        );
                        Answer::Bool(accept_secondary)
                    } else {
                        match decision.kind.selection_kind() {
                            DecisionKind::ChoosePendingEffect { options } => {
                                Answer::Number(options.len() as i32)
                            }
                            other => panic!("unexpected formal digivolution choice: {other:?}"),
                        }
                    };
                    result = self_gate_answer(&mut engine, &registry, answer);
                }
                assert_eq!(
                    result,
                    StepResult::Idle,
                    "real pending decision: {:?}",
                    engine.decision()
                );
                assert_eq!(
                    (returns, gates),
                    (1, 1),
                    "the independent self choice remains available when already active"
                );
                assert_eq!(
                    engine.game().memory,
                    5,
                    "the printed digivolution cost was paid"
                );
                assert_eq!(
                    engine.game().players[1]
                        .deck
                        .iter()
                        .filter(|card| card.as_str() == "ST1-03")
                        .count(),
                    usize::from(return_first)
                );
                assert!(
                    engine.game().players[0]
                        .battle
                        .iter()
                        .any(|instance| instance.iid == 1
                            && instance.suspended == (suspended && !accept_secondary))
                );
                assert!(
                    engine.game().players[0]
                        .battle
                        .iter()
                        .any(|instance| instance.iid == 2 && !instance.suspended)
                );
                let step = engine
                    .completed_steps()
                    .first()
                    .expect("completed digivolution before idle restore");
                assert_eq!(step.events.iter().filter(|event| matches!(event, crate::ClientEvent::SuspendChanged { card, suspended: false } if card.iid == Some(1))).count(), usize::from(suspended && accept_secondary));
                // An accepted return already activated the frame; declining its secondary choice cannot refund that use.
                if (return_first || accept_secondary) && (!suspended || accept_secondary) {
                    let mut result = self_gate_input(
                        &mut engine,
                        &registry,
                        Ok(Action::Attack {
                            attacker: 1,
                            target: crate::AttackTargetData::Player,
                        }),
                    );
                    for _ in 0..10 {
                        if result != StepResult::AwaitDecision {
                            break;
                        }
                        let decision = engine.decision().expect("real later attack pause").clone();
                        assert_ne!(decision.prompt.label.as_ref(), Some(RETURN_PICK.text()));
                        assert_ne!(decision.prompt.label.as_ref(), Some(UNSUSPEND_GATE.text()));
                        let DecisionKind::ChoosePendingEffect { options } =
                            decision.kind.selection_kind()
                        else {
                            panic!("unexpected later attack choice");
                        };
                        result = self_gate_answer(
                            &mut engine,
                            &registry,
                            Answer::Number(options.len() as i32),
                        );
                    }
                    assert_eq!(
                        result,
                        StepResult::Idle,
                        "real pending decision: {:?}",
                        engine.decision()
                    );
                    assert!(
                        engine.game().players[0]
                            .battle
                            .iter()
                            .any(|instance| instance.iid == 1 && instance.suspended)
                    );
                }
            }
        }
    }
}
