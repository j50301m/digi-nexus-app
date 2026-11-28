//! BT24-060 Hisyaryumon（ヒシャリュウモン） — Digimon / Black·Green / Lv.5 / DP 7000 / play 7 / Ultimate / Vaccine /
//!   [Beast Dragon]/[X Antibody]/[DigiPolice]/[SEEKERS].
//! Digivolve: Black·Green Lv.4: Cost 4 (§4-24 two single-colour OR lines).
//! [Special Digivolution Condition] [Digivolve] Lv.4 w/[DigiPolice]/[SEEKERS] trait: Cost 3.
//! [Effect]
//!   [When Attacking] Reveal the top 3 cards of your deck. This Digimon may digivolve into a
//!     [DigiPolice] or [SEEKERS] trait Digimon card among them without paying the cost. Return the
//!     rest to the top or bottom of the deck.
//!   [All Turns] When Tamer cards are placed in this Digimon's digivolution cards, suspend 1 of your
//!     opponent's Digimon. Then, this Digimon may attack your opponent's Digimon.
//! [Inherited]
//!   [All Turns] [Once Per Turn] When any of your [DigiPolice] or [SEEKERS] trait Digimon would leave
//!     the battle area, by playing 1 [DigiPolice] or [SEEKERS] trait Tamer card from this Digimon's
//!     digivolution cards without paying the cost, they don't leave.
//! Security: (none)
//! Q5782: one successful inherited prevention cost covers all qualifying simultaneous leavers.

use crate::card_query::catalog::bt24_060 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt24_060::LEAVE_PICK;

use crate::decision::prompt::catalog::bt24_060::LEAVE_GATE;

use crate::decision::prompt::catalog::bt24_060::DIGI_PICK;
use crate::decision::prompt::catalog::bt24_060::MODE_REST_BOTTOM;
use crate::decision::prompt::catalog::bt24_060::MODE_REST_TOP;
use crate::decision::prompt::catalog::bt24_060::REST_MODE;
use crate::decision::prompt::catalog::bt24_060::SUSPEND_PICK;
/// A [DigiPolice] OR [SEEKERS] trait card.
fn digipolice_or_seekers(c: &impl CardTraits) -> bool {
    c.matches_trait(&query::PRINTED_1) || c.matches_trait(&query::PRINTED_2)
}

/// `[When Attacking]` (M12): reveal 3; may free-digivolve into a revealed [DigiPolice]/[SEEKERS]
/// Digimon; return the rest to the top or bottom of the deck.
fn when_attacking_reveal_digivolve(ctx: &Ctx) -> RunResult {
    let Event::Attacking { iid, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if ctx.self_iid.clone() != Some(iid.clone()) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::then_sequence(
        vec![Op::BeginReveal {
            player: ctx.controller,
            n: 3,
        }],
        move |ctx, applied| {
            let Some(batch) = applied.reveal_batch(0) else {
                return Ok(Outcome::Nothing);
            };
            let reveal = ctx.revealed(&batch);
            let selected = pick_cards_from_revealed_where(
                ctx,
                &reveal,
                |r| {
                    r.is_digimon_card()
                        && digipolice_or_seekers(r)
                        && ctx.revealed_digivolution_available(&iid, r)
                },
                0,
                1,
                &DIGI_PICK,
            )?;
            let Some(offset) = selected.first().copied() else {
                return return_revealed_rest(ctx, batch);
            };
            Ok(Outcome::then_sequence(
                vec![Op::DigivolveRevealed {
                    batch: batch.clone(),
                    offset,
                    target: iid,
                }],
                move |ctx, _| return_revealed_rest(ctx, batch),
            ))
        },
    ))
}

fn return_revealed_rest(ctx: &Ctx, batch: RevealBatch) -> RunResult {
    let rest = ctx.revealed(&batch.clone());
    let to_top = !rest.is_empty()
        && ctx.with_revealed(
            &rest,
            ctx.pick_mode_prompt(&[&MODE_REST_BOTTOM, &MODE_REST_TOP], &REST_MODE),
        )? == 1;
    Ok(Outcome::Sequence(vec![Op::ReturnRevealed {
        batch,
        to_top_offsets: if to_top {
            rest.iter().map(|r| r.offset).collect()
        } else {
            vec![]
        },
    }]))
}

/// `[All Turns]`: when a Tamer is placed under THIS Digimon, suspend 1 opponent Digimon; then this
/// Digimon may attack an opponent's Digimon.
fn tamer_placed_suspend_then_attack(ctx: &Ctx) -> RunResult {
    let Event::UnderPlaced { host, tamer, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "in THIS Digimon's digivolution cards" AND "Tamer cards".
    if Some(host) != ctx.self_iid.clone() || !tamer {
        return Ok(Outcome::Nothing);
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let mut ops: Vec<Op> = Vec::new();
    if let Some(t) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &SUSPEND_PICK)? {
        ops.push(Op::Suspend { iid: t });
    }
    if ops.is_empty() {
        attack_after_tamer_placed(ctx, me)
    } else {
        Ok(Outcome::then_sequence(ops, move |ctx, _| {
            attack_after_tamer_placed(ctx, me)
        }))
    }
}

fn attack_after_tamer_placed(_ctx: &Ctx, me: Iid) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::OptionalDigimonAttack {
        attacker: me,
        scope: OptionalAttackScope::Digimon,
        end_of_turn: false,
    }]))
}

/// Inherited `[All Turns][OPT]` `When::WouldLeaveBoard` board prevent: your [DigiPolice]/[SEEKERS]
/// Digimon would leave → by playing 1 [DigiPolice]/[SEEKERS] Tamer from THIS card's digivolution
/// cards free, it doesn't leave.
static PREVENT_TARGETS: Capture<(), Vec<Iid>> = Capture::new(
    |ctx, _| {
        let Event::WouldLeaveBoard { members } = &ctx.event else {
            return Ok(None);
        };
        let targets: Vec<Iid> = members
            .iter()
            .filter(|m| {
                true && m.facts.as_ref().is_some_and(|d| {
                    d.owner == ctx.controller
                        && d.is_digimon
                        && (d.matches_trait(&query::PRINTED_1)
                            || d.matches_trait(&query::PRINTED_2))
                })
            })
            .map(|m| m.iid.clone())
            .collect();
        Ok((!targets.is_empty()).then_some(targets))
    },
    &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&LEAVE_GATE),
        payment: CostPlan::One(CostPart::PlayUnderTamerFree {
            candidates: |ctx| {
                ctx.self_iid
                    .clone()
                    .and_then(|host| ctx.game.instance(&host))
                    .map(|inst| {
                        inst.under_cards(ctx.registry)
                            .filter(|(_, d)| d.is_tamer_card() && digipolice_or_seekers(d))
                            .map(|(position, _)| (inst.iid(), position))
                            .collect()
                    })
                    .unwrap_or_default()
            },
            prompt: &LEAVE_PICK,
        }),
        benefit: &EffectStage::Replace(|_, input| Replace::PreventLeaves {
            targets: input.captured().clone(),
        }),
    }),
);
static PREVENT_STAGES: EffectStage = PREVENT_TARGETS.stage();

pub static CARD: CardDef = CardDef {
    number: "BT24-060",
    name: "ヒシャリュウモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Green],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        // §4-24 dual colour = two single-colour OR lines.
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.4 w/[DigiPolice]/[SEEKERS] trait: Cost 3 (two lines).
        DigivolveReq {
            level: Some(4),
            cost: 3,
            traits: &["デジ対"],
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(4),
            cost: 3,
            traits: &["シーカーズ"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::BEAST_DRAGON,
        crate::TypeTrait::X_ANTIBODY,
        crate::TypeTrait::DIGIPOLICE,
        crate::TypeTrait::SEEKERS,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] Reveal the top 3 cards of your deck. This Digimon may digivolve into a [DigiPolice] or [SEEKERS] trait Digimon card among them without paying the cost. Return the rest to the top or bottom of the deck.",
                "【アタック時】自分のデッキの上から3枚オープンする。このデジモンをその中の特徴に「デジ対」/「シーカーズ」を持つデジモンカードにコストを支払わずに進化できる。残りはデッキの上か下だけに戻す。",
                "【攻擊時】從我方卡組最上面翻開3張卡片。此數碼寶貝不需耗費消耗值即可進化成其中擁有「數對」/「追尋者」特徵的數碼寶貝卡。其餘卡片只放回卡組上面或下面。",
                "【攻击时】翻开我方卡组最上方的3张卡牌。可以不支付费用将此数码宝贝进化成其中拥有“数码部队”/“SEEKERS”特征的数码宝贝卡牌。剩余的卡牌仅放回到卡组最上方或最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When Tamer cards are placed in this Digimon's digivolution cards, suspend 1 of your opponent's Digimon. Then, this Digimon may attack your opponent's Digimon.",
                "【お互いのターン】このデジモンの進化元にテイマーカードが置かれたとき、相手のデジモン1体をレストさせる。その後、このデジモンで相手のデジモンにアタックできる。",
                "【雙方回合】馴獸師卡放置在此數碼寶貝的進化元時，使對方1隻數碼寶貝休息。之後，可以使用此數碼寶貝攻擊對方的數碼寶貝。",
                "【双方的回合】当此数码宝贝的进化源中放置驯兽师卡牌时，将对方的1只数码宝贝转换为休息状态。此后，可以用此数码宝贝攻击对方的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When any of your [DigiPolice] or [SEEKERS] trait Digimon would leave the battle area, by playing 1 [DigiPolice] or [SEEKERS] trait Tamer card from this Digimon's digivolution cards without paying the cost, they don't leave.",
                "【お互いのターン】[ターンに1回]特徴に「デジ対」/「シーカーズ」を持つ自分のデジモンがバトルエリアを離れるとき、このデジモンの進化元から、特徴に「デジ対」/「シーカーズ」を持つテイマーカード1枚をコストを支払わずに登場させることで、離れない。",
                "【雙方回合】［每回合1次］我方擁有「數對」/「追尋者」特徵的數碼寶貝即將離開戰鬥區時，從此數碼寶貝的進化元中，1張擁有「數對」/「追尋者」特徵的馴獸師卡不需耗費消耗值登場，即不會離開。",
                "【双方的回合】[每回合1次]当我方拥有“数码部队”/“SEEKERS”特征的数码宝贝将要离开战斗区时，可从此数码宝贝的进化源中，不支付费用登场1张拥有“数码部队”/“SEEKERS”特征的驯兽师卡牌，并使其不会离开。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_attacking_reveal_digivolve(ctx),
            },
        ),
        Effect::new(
            When::WhenUnderPlaced,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| tamer_placed_suspend_then_attack(ctx),
            },
        ),
        Effect::staged(
            When::WouldLeaveBoard,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                stages: &PREVENT_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BASE4: CardDef = CardDef {
        number: "T-B4",
        name: "Basefourmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::DIGIPOLICE],
        ..CardDef::EMPTY
    };
    // A revealed [SEEKERS] Lv.6 whose line accepts a Lv.5 → the M12 digivolve target.
    static SEEK6: CardDef = CardDef {
        number: "T-S6",
        name: "Seeksixmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        traits: &[crate::TypeTrait::SEEKERS],
        digivolve: &[DigivolveReq {
            colors: &[Color::Green],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static DTAMER: CardDef = CardDef {
        number: "T-DTAM",
        name: "DigiPoliceTamer",
        card_type: CardType::Tamer,
        colors: &[Color::Black],
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::DIGIPOLICE],
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 60;
        g
    }

    // [When Attacking] (M12): reveal 3, free-digivolve into the revealed [SEEKERS] Lv.6, rest to
    // the deck TOP.
    #[test]
    fn attacking_digivolves_into_seekers_rest_to_top() {
        let reg = Registry::new(vec![&CARD, &SEEK6, &FILL, &OPP]);
        let mut g = game();
        g.players[0].battle.push(inst(1, &["BT24-060"], false)); // the Lv.5 attacker
        // Revealed top 3 (tail = top): SEEK6(o0, digivolve target), FILL(o1), FILL(o2). DRAW below.
        g.players[0].deck = vec![
            "T-FILL".into(),
            "T-FILL".into(),
            "T-FILL".into(),
            "T-S6".into(),
        ];
        g.players[1].security = vec![SecCard::down("T-FILL".into())]; // DP 2000: attacker survives declaring
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // pick SEEK6
                DecisionKind::ChooseMode { .. } => {
                    assert_eq!(
                        e.game().players[0].battle[0]
                            .stack()
                            .last()
                            .map(String::as_str),
                        Some("T-S6")
                    );
                    assert_eq!(
                        e.game().players[0].hand.len(),
                        1,
                        "bonus draw precedes rest question"
                    );
                    e.answer_choice(Answer::Number(1))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("on field");
        assert_eq!(
            me.stack_top().map(String::as_str),
            Some("T-S6"),
            "digivolved into the revealed [SEEKERS]"
        );
        // The rest (2 FILLs) are back on the deck top.
        assert!(
            c.players[0]
                .deck
                .iter()
                .rev()
                .take(2)
                .all(|x| x == "T-FILL"),
            "rest to the deck TOP"
        );
    }

    // [All Turns]: a Tamer placed under Hisyaryumon → suspend 1 opp Digimon, then it may attack.
    #[test]
    fn tamer_under_suspends_opponent() {
        // A [Main] driver that places the Tamer (iid 3) under Hisyaryumon (iid 1) via Mind Link.
        static DRIVER: CardDef = CardDef {
            number: "T-DRV",
            name: "Drivermon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::MindLink {
                                tamer: ctx.game.test_reference(3),
                                host: ctx.game.test_reference(1),
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &DTAMER, &DRIVER, &OPP, &FILL]);
        let mut g = game();
        g.players[0].battle.push(inst(1, &["BT24-060"], false)); // Hisyaryumon (host)
        g.players[0].battle.push(inst(2, &["T-DRV"], false)); // the driver
        g.players[0].battle.push(inst(3, &["T-DTAM"], false)); // the Tamer to place under
        g.players[1].battle.push(inst(10, &["T-OPP"], false)); // the opponent Digimon to suspend
        g.players[1].security = vec![SecCard::down("T-FILL".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseMode {
                    decline: Some(decline),
                    ..
                } => {
                    assert!(
                        e.game().players[1]
                            .battle
                            .iter()
                            .any(|i| i.iid == 10 && i.suspended)
                    );
                    e.answer_choice(Answer::Number(decline as i32))
                }
                DecisionKind::ChooseDigimon { min: 0, .. } => {
                    assert!(
                        e.game().players[1]
                            .battle
                            .iter()
                            .any(|i| i.iid == 10 && i.suspended)
                    );
                    e.answer_choice(Answer::Iids(vec![]))
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])), // suspend the opp
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    assert!(
                        e.game().players[1]
                            .battle
                            .iter()
                            .find(|i| i.iid == 10)
                            .unwrap()
                            .suspended,
                        "suspend is complete before the independent attack question"
                    );
                    e.answer_choice(Answer::Bool(false))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.iid == 10 && i.suspended),
            "the opp Digimon suspended"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .map(|i| i.stack_bottom().map(String::as_str)),
            Some(Some("T-DTAM")),
            "the Tamer became the bottom digivolution card"
        );
    }

    #[test]
    fn tamer_under_effect_attack_crosses_zero_but_respects_prohibitions() {
        // A [Main] driver that places the Tamer (iid 3) under Hisyaryumon (iid 1) via Mind Link.
        static DRIVER: CardDef = CardDef {
            number: "T-DRV",
            name: "Drivermon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::GainMemory {
                                player: 0,
                                delta: -3,
                            },
                            crate::OpData::MindLink {
                                tamer: ctx.game.test_reference(3),
                                host: ctx.game.test_reference(1),
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        for (accept, blocked, sick) in [
            (true, false, false),
            (false, false, false),
            (true, true, false),
            (true, false, true),
        ] {
            let reg = Registry::new(vec![&CARD, &DTAMER, &DRIVER, &OPP, &FILL]);
            let mut g = game();
            g.memory = 1;
            g.players[0].deck = vec!["T-FILL".into(); 4];
            g.players[1].deck = vec!["T-FILL".into(); 4];
            g.players[0].battle.push(inst(1, &["BT24-060"], false)); // Hisyaryumon (host)
            g.players[0].battle.push(inst(2, &["T-DRV"], false)); // the driver
            g.players[0].battle.push(inst(3, &["T-DTAM"], false)); // the Tamer to place under
            g.players[1].battle.push(inst(10, &["T-OPP"], false)); // the opponent Digimon to suspend
            g.players[1].security = vec![SecCard::down("T-FILL".into())];
            let host = g.players[0]
                .battle
                .iter_mut()
                .find(|i| i.iid == 1)
                .expect("host");
            host.played_this_turn = sick;
            if blocked {
                host.buffs_mut().push(Buff::rule(
                    BuffKind::Restrict(Restriction::Attack),
                    crate::DurationData::Permanent,
                ));
            }
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::ActivateMain { iid: 2 });
            let mut guard = 0;
            while r == StepResult::AwaitDecision && guard < 25 {
                guard += 1;
                r = match e.decision().expect("d").kind.selection_kind().clone() {
                    DecisionKind::OrderCards {
                        constraints,
                        selected,
                        ..
                    } => e.answer_choice(Answer::Indices(
                        constraints
                            .complete_order(&selected, &selected)
                            .expect("valid default order"),
                    )),
                    DecisionKind::ChooseMode {
                        decline: Some(decline),
                        ..
                    } => e.answer_choice(Answer::Number(if accept {
                        1 - decline as i32
                    } else {
                        decline as i32
                    })),
                    DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                    DecisionKind::ChooseDigimon { min: 0, .. } => {
                        assert!(
                            e.game().players[1]
                                .battle
                                .iter()
                                .any(|i| i.iid == 10 && i.suspended)
                        );
                        e.answer_choice(Answer::Iids(if accept { vec![10] } else { vec![] }))
                    }
                    DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])), // suspend the opp
                    DecisionKind::YesNo | DecisionKind::Confirm => {
                        assert!(
                            e.game().players[1]
                                .battle
                                .iter()
                                .find(|i| i.iid == 10)
                                .expect("suspend target")
                                .suspended,
                            "suspend is complete before the independent attack question"
                        );
                        assert_eq!(e.game().memory, -2);
                        e.answer_choice(Answer::Bool(accept))
                    }
                    DecisionKind::ChoosePendingEffect { options } => {
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    other => panic!("unexpected decision: {other:?}"),
                };
            }
            assert_ne!(r, StepResult::AwaitDecision);
            let attacked = accept && !blocked && !sick;
            assert_eq!(
                e.completed_steps()
                    .iter()
                    .flat_map(|step| step.events.iter())
                    .chain(e.events().iter())
                    .any(|ev| matches!(ev, ClientEvent::AttackDeclared { .. })),
                attacked
            );
            assert_eq!(
                !e.committed().players[1].battle.iter().any(|i| i.iid == 10),
                attacked
            );
        }
    }

    // Inherited [All Turns][OPT]: a [DigiPolice] Digimon of yours would leave → play the under
    // [DigiPolice] Tamer for free, it doesn't leave.
    #[test]
    fn inherited_leave_prevented_by_playing_under_tamer() {
        // A p1 Option that deletes the [DigiPolice] Digimon (iid 2) by effect.
        static DELETER: CardDef = CardDef {
            number: "T-DEL",
            name: "Deleter",
            card_type: CardType::Option,
            colors: &[Color::Red],
            play_cost: CardNumber::new(0),
            effects: &[Effect::option_use(EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(2),
                    }]))
                },
            })],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &BASE4, &DTAMER, &DELETER, &OPP]);
        let mut g = game();
        g.turn = 1; // opponent's turn (they use the deleter)
        g.memory = -3;
        // The carrier: a [DigiPolice] Digimon with Hisyaryumon buried, holding a [DigiPolice] Tamer.
        g.players[0]
            .battle
            .push(inst(1, &["T-DTAM", "BT24-060", "T-B4"], false)); // carrier w/ inherited box
        g.players[0].battle.push(inst(2, &["T-B4"], false)); // the [DigiPolice] Digimon that would leave
        g.players[1].battle.push(inst(10, &["T-OPP"], false)); // the deleter's red colour source
        g.players[1].hand = vec!["T-DEL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&2) => {
                    e.answer_choice(Answer::Iids(vec![2])) // the deleter targets the [DigiPolice] Digimon
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 2),
            "the [DigiPolice] Digimon did not leave"
        );
        // The under Tamer was played out for free as a Tamer instance.
        assert!(
            c.players[0].battle.iter().any(|i| i.iid != 1
                && i.iid != 2
                && i.stack_top().map(String::as_str) == Some("T-DTAM")),
            "the under [DigiPolice] Tamer entered the field"
        );
    }

    // Regression (D4/Q5782): TWO [DigiPolice] Digimon leaving in ONE op batch are BOTH
    // saved by a single Tamer play (one OPT burn — the carrier holds only one Tamer). Revert to
    // `Replace::PreventLeave` → only the first is saved → this fails.
    #[test]
    fn one_tamer_play_saves_all_simultaneous_leavers() {
        static MASS_DELETER: CardDef = CardDef {
            number: "T-MDEL",
            name: "Massdeleter",
            card_type: CardType::Option,
            colors: &[Color::Red],
            play_cost: CardNumber::new(0),
            effects: &[Effect::option_use(EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(
                        crate::SimultaneousData::Delete {
                            targets: vec![ctx.game.test_reference(2), ctx.game.test_reference(3)],
                        }
                        .into_ops(),
                    ))
                },
            })],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &BASE4, &DTAMER, &MASS_DELETER, &OPP]);
        let mut g = game();
        g.turn = 1; // opponent's turn
        g.memory = -3;
        // The carrier holds ONE [DigiPolice] Tamer under Hisyaryumon (the single payable cost).
        g.players[0]
            .battle
            .push(inst(1, &["T-DTAM", "BT24-060", "T-B4"], false));
        g.players[0].battle.push(inst(2, &["T-B4"], false)); // qualifier A
        g.players[0].battle.push(inst(3, &["T-B4"], false)); // qualifier B
        g.players[1].battle.push(inst(10, &["T-OPP"], false));
        g.players[1].hand = vec!["T-MDEL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 2)
                && c.players[0].battle.iter().any(|i| i.iid == 3),
            "ONE Tamer play saved BOTH simultaneously-leaving [DigiPolice] Digimon (Q5782)"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .filter(|i| i.stack_top().map(String::as_str) == Some("T-DTAM"))
                .count(),
            1,
            "exactly one Tamer was played as the single cost"
        );
    }
}
