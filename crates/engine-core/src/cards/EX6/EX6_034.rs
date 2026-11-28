//! EX6-034 Antylamon（アンティラモン） — Digimon / Green·Yellow / Lv.5 / DP 8000 / play 8 / Ultimate / Data /
//!   [Holy Beast]·[Deva].
//! Digivolve: Green/Yellow Lv.4: Cost 4 (§4-24 two single-colour OR lines).
//! [Special Digivolution Condition] [Digivolve] [Turuiemon]/[Wendigomon]: Cost 3.
//! [Effect]
//!   ＜Alliance＞
//!   [When Digivolving] You may play 1 green or yellow level 3 Digimon card from your hand without
//!     paying the cost.
//! [Inherited]
//!   [End of Attack] [Once Per Turn] By returning 1 of your other suspended Digimon to the hand, you
//!     may play 1 level 3 card with the [Beast] trait from your hand without paying the cost.
//! [Security] (none)
//! Q&A: Q3755 — a Digimon that was returned to the hand by THIS inherited effect can be played by
//!   THIS inherited effect, as long as it is a level 3 card with the [Beast] trait.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex6_034::BEAST_PLAY_PICK;
use crate::decision::prompt::catalog::ex6_034::PLAY_HAND_GATE;
use crate::decision::prompt::catalog::ex6_034::RETURN_GATE;
use crate::decision::prompt::catalog::ex6_034::RETURN_PICK;

/// A green-or-yellow LEVEL-3 Digimon card (the `[When Digivolving]` hand-play target).
fn green_or_yellow_lv3(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_level().equal_to(3)
        && d.printed_colors()
            .iter()
            .any(|c| matches!(c, Color::Green | Color::Yellow))
}

/// A LEVEL-3 card with the [Beast] trait (the inherited hand-play target).
fn beast_lv3(d: &impl CardTraits) -> bool {
    d.is_level(3) && crate::card_query::catalog::ex6_034::TRAIT_EXACT_1.matches(&d)
}

/// `[When Digivolving]`: you may play 1 green/yellow Lv.3 Digimon from your hand for free.
fn when_digivolving_play(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(ctx, &[Zone::Hand], green_or_yellow_lv3, &PLAY_HAND_GATE)
}

/// Inherited `[End of Attack][Once Per Turn]`: by returning 1 of your OTHER suspended Digimon to the
/// hand, you may play 1 Lv.3 [Beast] card from your hand for free. The returned card joins the hand
/// candidates (Q3755).
const INHERITED_RETURN_THEN_PLAY_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&RETURN_GATE),
    payment: CostPlan::One(CostPart::ReturnFieldToHand {
        candidates: |ctx| {
            let Some(me) = ctx.self_iid.clone() else {
                return Vec::new();
            };
            // §15-7 cost: your OTHER suspended Digimon. No payable cost → the whole "you may play" is off.
            let cost_cands =
                ctx.all_digimons(Filter::your_digimon().suspended(true).exclude(Some(me)));
            if cost_cands.is_empty() {
                return Vec::new();
            }
            cost_cands
        },
        prompt: &RETURN_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _| then_play_beast_lv3(ctx)),
});

/// "you may play 1 Lv.3 [Beast] card from your hand for free" — run on the POST-return hand.
fn then_play_beast_lv3(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let play_cands: Vec<(usize, CardId)> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(|d| beast_lv3(&d)))
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if play_cands.is_empty() {
        // The return still happened (the cost was paid), but there is nothing to play.
        return Ok(Outcome::Nothing);
    }
    let opts: Vec<CardId> = play_cands.iter().map(|(_, c)| c.clone()).collect();
    let picked = ctx.for_play(
        ctx.controller,
        CardZone::Hand,
        ctx.pick_from_cards_prompt(opts, 0, 1, &BEAST_PLAY_PICK),
    )?;
    let mut ops: Vec<Op> = Vec::new();
    if let Some(&j) = picked.first()
        && let Some((hand_index, _)) = play_cands.get(j)
    {
        ops.push(Op::PlayCardFromZone {
            player: p,
            zone: Zone::Hand,
            index: *hand_index,
            payment: Payment::WithoutPaying,
            trigger_on_play: true,
            then_grant: None,
            enters_suspended: false,
        });
    }
    Ok(Outcome::Sequence(ops))
}

pub static CARD: CardDef = CardDef {
    number: "EX6-034",
    name: "アンティラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green, Color::Yellow],
    attribute: Attribute::Data,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    digivolve: &[
        // §4-24: the printed Green/Yellow Lv.4 line = two single-colour OR lines.
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Turuiemon]/[Wendigomon]: Cost 3 (bare-bracket exact names).
        DigivolveReq {
            cost: 3,
            name_exact: Some("トゥルイエモン"),
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            cost: 3,
            name_exact: Some("ウェンディモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::HOLY_BEAST, crate::TypeTrait::DEVA],
    properties: &[Property::Alliance],
    effect_texts: &[
        EffectText {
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
                "[When Digivolving] You may play 1 green or yellow level 3 Digimon card from your hand without paying the cost.",
                "【進化時】自分の手札から、緑/黄のLv.3のデジモンカード1枚をコストを支払わずに登場できる。",
                "【進化時】從我方手牌中，1張綠色/黃色Lv.3的數碼寶貝卡不需耗費消耗值即可登場。",
                "【进化时】可以从我方的手牌中，不支付费用登场1张Lv.3的绿色/黄色数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[End of Attack] [Once Per Turn]",
                "【アタック終了時】[ターンに1回]",
                "【攻擊結束時】［每回合1次］",
                "【攻击结束时】[每回合1次]",
            )),
            text: PromptText::new(
                "[End of Attack] [Once Per Turn] By returning 1 of your other suspended Digimon to the hand, you may play 1 level 3 card with the [Beast] trait from your hand without paying the cost.",
                "【アタック終了時】[ターンに1回]レスト状態の他の自分のデジモン1体を手札に戻すことで、自分の手札から、特徴に「獣型」を持つLv.3のカード1枚をコストを支払わずに登場できる。",
                "【攻擊結束時】［每回合1次］將我方1隻其他休息狀態的數碼寶貝放回手牌，從我方手牌中，1張擁有「獸型」特徵Lv.3的卡片不需耗費消耗值即可登場。",
                "【攻击结束时】[每回合1次]可将我方另1只休息状态的数码宝贝放回到手牌中，并可以从我方的手牌中，不支付费用登场1张拥有“兽型”特征的Lv.3卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving_play(ctx),
            },
        ),
        Effect::staged(
            When::EndOfAttack,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                stages: &INHERITED_RETURN_THEN_PLAY_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static TURUIEMON: CardDef = CardDef {
        number: "T-TURU",
        name: "トゥルイエモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static GREEN3: CardDef = CardDef {
        number: "T-G3",
        name: "Greenthree",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A Lv.3 [Beast] card (the inherited hand-play target).
    static BEAST3: CardDef = CardDef {
        number: "T-B3",
        name: "Beastthree",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::BEAST],
        ..CardDef::EMPTY
    };
    // A Lv.5 top so Antylamon's INHERITED [End of Attack] is live (under-card).
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    #[test]
    fn structure_alliance_and_special_lines() {
        assert!(
            CARD.properties.contains(&Property::Alliance),
            "printed ＜Alliance＞"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("トゥルイエモン") && r.cost == 3)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("ウェンディモン") && r.cost == 3)
        );
    }

    // [When Digivolving]: play a green Lv.3 Digimon from hand for free.
    #[test]
    fn when_digivolving_plays_green_lv3_free() {
        let reg = Registry::new(vec![&CARD, &TURUIEMON, &GREEN3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-TURU"], false));
        g.players[0].hand = vec!["EX6-034".into(), "T-G3".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                // Turuiemon is BOTH a Green Lv.4 (cost 4) and the named [Turuiemon] special line
                // (cost 3), so digivolve first asks a cost mode-choice — pick either, it doesn't
                // affect the [When Digivolving] free-play under test.
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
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
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-G3")),
            "the green Lv.3 was played from hand for free"
        );
    }

    // Inherited [End of Attack]: return a suspended other Digimon, then play a Lv.3 [Beast] from hand.
    #[test]
    fn inherited_returns_suspended_then_plays_beast3() {
        let reg = Registry::new(vec![&CARD, &TOP, &GREEN3, &BEAST3, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 6;
        g.next_iid = 30;
        // Antylamon (as the attacker) under a Lv.5 top → inherited [End of Attack] live.
        g.players[0]
            .battle
            .push(inst(1, &["EX6-034", "T-TOP"], false));
        // A suspended OTHER friendly Digimon to return as the cost.
        g.players[0].battle.push(inst(2, &["T-G3"], true));
        g.players[0].hand = vec!["T-B3".into()];
        g.players[1].security = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-G3".to_string()),
            "the suspended Digimon was returned to the hand (the cost)"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-B3")),
            "the Lv.3 [Beast] was played from the hand for free"
        );
    }

    // No suspended OTHER Digimon → the cost is unpayable → no gate, no play.
    #[test]
    fn no_suspended_cost_no_play() {
        let reg = Registry::new(vec![&CARD, &TOP, &BEAST3, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0]
            .battle
            .push(inst(1, &["EX6-034", "T-TOP"], false));
        g.players[0].hand = vec!["T-B3".into()];
        g.players[1].security = vec!["T-FILL".into()];
        let mut saw_gate = false;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            if matches!(e.decision().expect("d").kind, DecisionKind::YesNo) {
                saw_gate = true;
            }
            r = e.answer_choice(Answer::Bool(true));
        }
        assert!(
            !saw_gate,
            "no suspended other Digimon → the by-returning gate is never offered"
        );
        assert!(
            !e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-B3")),
            "nothing was played"
        );
    }

    #[test]
    fn declining_the_post_return_play_keeps_both_cards_in_hand() {
        let reg = Registry::new(vec![&CARD, &TOP, &GREEN3, &BEAST3, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0]
            .battle
            .push(inst(1, &["EX6-034", "T-TOP"], false));
        g.players[0].battle.push(inst(2, &["T-G3"], true));
        g.players[0].hand = vec!["T-B3".into()];
        g.players[1].security = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("decision").clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseCards { min: 0, .. }
                    if d.prompt.label.as_ref() == Some(&BEAST_PLAY_PICK) =>
                {
                    saw_gate = true;
                    e.answer_choice(Answer::Indices(vec![]))
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(saw_gate && guard < 20, "the post-cost choice was reached");
        let hand = &e.committed().players[0].hand;
        assert!(
            hand.iter().any(|card| card.number() == &"T-G3".to_string())
                && hand.iter().any(|card| card.number() == &"T-B3".to_string())
        );
    }

    /// §15-7-2: the return is the COST. A cost that could not be executed buys nothing — the play
    /// must not happen even though the gate was answered yes and a target was chosen.
    /// `Immunity::ReturnByEffects` is the unconditional "can't be returned to hand or deck by
    /// effects" grant (ST13-14), so `Op::ReturnToHand` is refused and `crate::AppliedData::cost_paid` is false.
    /// With `Outcome::then_sequence` in place of `Outcome::paid_sequence` the [Beast] is played for free anyway.
    #[test]
    fn a_refused_return_pays_no_cost_so_nothing_is_played() {
        let reg = Registry::new(vec![&CARD, &TOP, &GREEN3, &BEAST3, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0]
            .battle
            .push(inst(1, &["EX6-034", "T-TOP"], false));
        // The only payable cost target — and it cannot be returned by an effect.
        let mut shielded = inst(2, &["T-G3"], true);
        shielded.buffs_mut().push(Buff::rule(
            BuffKind::Immune(Immunity::ReturnByEffects),
            crate::DurationData::ThisTurn,
        ));
        g.players[0].battle.push(shielded);
        g.players[0].hand = vec!["T-B3".into()];
        g.players[1].security = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-G3".to_string()),
            "the immune Digimon was NOT returned — the cost went unpaid"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-B3".to_string()),
            "the [Beast] is still in hand: an unpaid §15-7-2 cost buys no play"
        );
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-B3")),
            "nothing entered the battle area"
        );
    }

    /// Two-step: the play candidates are the REAL post-return hand. When the return is
    /// refused, the returned card is not in the hand and therefore not a candidate — the old
    /// single-step forecast appended it to a SNAPSHOTTED hand and would have offered it.
    ///
    /// The assertion is on the PICK, not on the board: under the old forecast the resulting
    /// `Op::PlayCardFromZone { index: hand.len() }` addresses an empty hand and silently fails, so
    /// every board-state assertion reads identically whether or not the card was offered. Only
    /// recording the option lists distinguishes them — the same shape `BT23_015::
    /// a_prevented_delete_puts_nothing_in_the_return_pool` uses. Revert-proven: with the forecast
    /// restored this fails with `no play pick was ever offered: [["T-B3"]]`.
    #[test]
    fn a_refused_return_never_becomes_a_play_candidate() {
        let reg = Registry::new(vec![&CARD, &TOP, &BEAST3, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0]
            .battle
            .push(inst(1, &["EX6-034", "T-TOP"], false));
        // The cost target is ITSELF a Lv.3 [Beast]: if the return were forecast rather than read,
        // it would be offered as the card to play even though it never left the field.
        let mut shielded = inst(2, &["T-B3"], true);
        shielded.buffs_mut().push(Buff::rule(
            BuffKind::Immune(Immunity::ReturnByEffects),
            crate::DurationData::ThisTurn,
        ));
        g.players[0].battle.push(shielded);
        g.players[1].security = vec!["T-FILL".into()];
        let mut pools: Vec<Vec<String>> = Vec::new();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChooseCards { options, .. } => {
                    pools.push(options.clone());
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(pools.is_empty(), "no play pick was ever offered: {pools:?}");
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .filter(|i| i.stack_top().map(String::as_str) == Some("T-B3"))
                .count(),
            1,
            "the shielded [Beast] is still the only one on the field — it was never played again"
        );
        assert!(
            c.players[0].hand.is_empty(),
            "and it never reached the hand"
        );
    }
}
