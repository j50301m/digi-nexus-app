//! BT12-030 Imperialdramon: Dragon Mode（インペリアルドラモン：ドラゴンモード） — Blue/Green Digimon, Lv.6, DP 12000, play cost 12, Mega,
//!          [Ancient Dragon], Free.
//! Digivolve: Blue/Green Lv.5: Cost 4. (Official QA tool; the bt12-cards.json dump's Lv.4/cost-3 is
//!          wrong — verified against `tools/dtcg-card-qa.py BT12-030` = "BlueGreen 4 from Lv.5".)
//! Special Digivolution Condition: [Digivolve] 3 from [Paildramon] or [Dinobeemon]
//! Effect: [When Digivolving] If this Digimon has a blue digivolution card, unsuspend this Digimon.
//!         If it has a green digivolution card, suspend 1 of your opponent's Digimon.
//!         [End of Attack] This Digimon may digivolve into a Digimon card with [Imperialdramon] in its
//!         name in your hand for the digivolution cost. When this Digimon would digivolve by this
//!         effect, reduce the digivolution cost by 2.
//! Inherited: (none)
//! Security: (none)
//!
//! - effect[0] `[When Digivolving]`: TWO independent clauses on this Digimon's own digivolution cards
//!   (under-cards, by EFFECTIVE colour). Blue under-card → unsuspend self. Green under-card → suspend
//!   1 opponent Digimon (labeled pick; empty opponent board ⇒ that clause no-ops).

use crate::card_query::catalog::bt12_030 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt12_030::DV_GATE;
use crate::decision::prompt::catalog::bt12_030::DV_TARGET;
use crate::decision::prompt::catalog::bt12_030::SUSPEND_PICK;

/// Whether `iid` has a digivolution under-card (strictly below top) whose EFFECTIVE colour contains
/// `color`. (Effective colour so an AddColor'd under-card counts.)
fn under_card_has_color(ctx: &Ctx, iid: Iid, color: Color) -> bool {
    let Some(inst) = ctx.game.instance(&iid) else {
        return false;
    };
    inst.under_cards(ctx.registry)
        .any(|(_, d)| d.printed_colors().contains(&color))
}

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let mut ops = Vec::new();
    // "If this Digimon has a BLUE digivolution card, unsuspend this Digimon."
    if under_card_has_color(ctx, me.clone(), Color::Blue) {
        ops.push(Op::Unsuspend { iid: me.clone() });
    }
    if ops.is_empty() {
        then_suspend_opponent(ctx, me)
    } else {
        Ok(Outcome::then_sequence(ops, move |ctx, _| {
            then_suspend_opponent(ctx, me)
        }))
    }
}

fn then_suspend_opponent(ctx: &Ctx, me: Iid) -> RunResult {
    if !under_card_has_color(ctx, me, Color::Green) {
        return Ok(Outcome::Nothing);
    }
    let pool = ctx.all_digimons(Filter::opponent_digimon());
    if pool.is_empty() {
        return Ok(Outcome::Nothing);
    }
    Ok(ops_or_nothing(
        Simultaneous::Suspend {
            targets: ctx.pick_from_iids_prompt(pool, 1, 1, &SUSPEND_PICK)?,
        }
        .into_ops(),
    ))
}

fn imperialdramon_in_name(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon && query::NAME_CONTAINS_1.matches(&d)
}

fn end_of_attack_digivolve(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let p = ctx.controller;
    // Qualification and this payment are checked on the current board.
    let hand_cands: Vec<usize> = normal_hand_digivolution_candidates(
        ctx,
        me.clone(),
        Payment::PrintedCost { discount: 2 },
        imperialdramon_in_name,
    )
    .into_iter()
    .map(|(index, _)| index)
    .collect();
    if hand_cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&DV_GATE, |ctx| {
        let opts: Vec<CardId> = hand_cands
            .iter()
            .map(|&i| ctx.game.own_hand()[i].clone())
            .collect();
        let Some(&pos) = ctx.pick_from_cards_prompt(opts, 1, 1, &DV_TARGET)?.first() else {
            return Ok(Outcome::Nothing);
        };
        let Some(&hand_index) = hand_cands.get(pos) else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
            controller: p,
            target: me,
            hand_index,
            payment: Payment::PrintedCost { discount: 2 },
            requirements: crate::effect_evolution::catalog::bt12_030::RESPECT.mode(),
            lines: LineScope::StandardActionRoutes,
            line_cost_cap: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT12-030",
    name: "インペリアルドラモン：ドラゴンモード",
    card_type: CardType::Digimon,
    colors: &[Color::Blue, Color::Green],
    attribute: Attribute::Free,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            cost: 3,
            name_exact: Some("パイルドラモン"),
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            cost: 3,
            name_exact: Some("ディノビーモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::ANCIENT_DRAGON],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-r0",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] If this Digimon has a blue digivolution card, unsuspend this Digimon. If it has a green digivolution card, suspend 1 of your opponent's Digimon.",
                "【進化時】このデジモンの進化元に、青のカードがあるとき、このデジモンをアクティブにする。緑のカードがあるとき、相手のデジモン1体をレストさせる。",
                "【進化時】此數碼寶貝的進化元中，有藍色卡片時，此數碼寶貝置為活動狀態。有綠色卡片時，使對方1隻數碼寶貝休息。",
                "【进化时】当此数码宝贝的进化源中存在蓝色卡牌时，将此数码宝贝转换为活跃状态。当存在绿色卡牌时，将对方的1只数码宝贝转换为休息状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-r1",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Attack]",
                "【アタック終了時】",
                "【攻擊結束時】",
                "【攻击结束时】",
            )),
            text: PromptText::new(
                "[End of Attack] This Digimon may digivolve into a Digimon card with [Imperialdramon] in its name in your hand for the digivolution cost. When this Digimon would digivolve by this effect, reduce the digivolution cost by 2.",
                "【アタック終了時】このデジモンを手札の名称に「インペリアルドラモン」を含むデジモンカードに進化コストを支払って進化できる。この効果で進化するとき、支払う進化コスト-2。",
                "【攻擊結束時】此數碼寶貝可以耗費進化消耗值進化成手牌中名稱包含「帝皇龍甲獸」的數碼寶貝卡。以此效果進化時，耗費進化消耗值-2。",
                "【攻击结束时】可以支付进化费用，将此数码宝贝进化成手牌中的名称中包含“帝皇龙甲兽”的数码宝贝卡牌。当通过此效果将要进化时，需支付的进化费用-2。",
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
                run: |ctx| when_digivolving(ctx),
            },
        ),
        Effect::new(
            When::EndOfAttack,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| end_of_attack_digivolve(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static PAIL: CardDef = CardDef {
        number: "T-PAIL",
        name: "パイルドラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue, Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    static BLUE_UNDER: CardDef = CardDef {
        number: "T-BU",
        name: "BlueUndermon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // An [Imperialdramon]-name Lv.6 hand target with a line accepting Lv.6.
    static IMP_FM: CardDef = CardDef {
        number: "T-IFM",
        name: "インペリアルドラモン：ファイターモード",
        card_type: CardType::Digimon,
        colors: &[Color::Blue, Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(13),
        digivolve: &[DigivolveReq {
            cost: 5,
            name_exact: Some("インペリアルドラモン：ドラゴンモード"),
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // [When Digivolving]: special-digivolve from [Paildramon] (blue+green under) → unsuspend self AND
    // suspend an opponent Digimon.
    #[test]
    fn digivolving_unsuspends_self_and_suspends_opponent() {
        let reg = Registry::new(vec![&CARD, &PAIL, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 50;
        // Paildramon (blue+green) source, SUSPENDED so the unsuspend is observable.
        g.players[0].battle.push(inst(1, &["T-PAIL"], true));
        g.players[0].hand = vec!["BT12-030".into()];
        g.players[0].deck = vec!["T-PAIL".into()];
        g.players[1].battle.push(inst(10, &["T-FOE"], false)); // a foe to suspend
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseDigimon { .. } => {
                    assert!(!e.game().players[0].battle[0].suspended);
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "self unsuspended (blue under)"
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .unwrap()
                .suspended,
            "opponent suspended (green under)"
        );
    }

    // [End of Attack]: digivolve self into an [Imperialdramon: Fighter Mode] in hand, cost reduced by 2.
    #[test]
    fn end_of_attack_digivolves_into_imperialdramon_reduced() {
        let reg = Registry::new(vec![&CARD, &BLUE_UNDER, &IMP_FM, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 50;
        // DM as a fresh attacker (own top), with a blue under-card (so the digivolve line Lv.6 source ok).
        g.players[0]
            .battle
            .push(inst(1, &["T-BU", "BT12-030"], false));
        g.players[0].hand = vec!["T-IFM".into()];
        g.players[0].deck = vec!["T-BU".into()]; // §8-1-3 draw for the end-of-attack digivolve
        g.players[1].security = vec!["T-FOE".into()];
        let before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut opted = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            if crate::card_test_choices::has_offered_selection(&e) && (!opted) {
                opted = true;
            }
            r = match kind {
                DecisionKind::YesNo if !opted => {
                    opted = true;
                    e.answer_choice(Answer::Bool(true)) // opt in to the end-of-attack digivolve
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let dm = c.players[0].battle.iter().find(|i| i.iid == 1).unwrap();
        assert_eq!(
            dm.stack_top().map(String::as_str),
            Some("T-IFM"),
            "digivolved into Fighter Mode"
        );
        // line cost 5 − 2 reduction = 3 paid (plus §8-1-3 draws back nothing to memory). Net -3.
        assert_eq!(
            crate::memory_from(c, 0),
            before - 3,
            "cost 5 reduced by 2 → 3 paid"
        );
    }
}
