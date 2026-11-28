//! BT20-094 Emperor Dragon of Calamity（災禍の皇帝竜） — Option / Red·Purple / play cost 3.
//! [Effect]
//!   [Main] You may play 1 [Free] trait Digimon card from your trash with the play cost reduced by 5.
//!     Then, place this card in the battle area.
//!   [All Turns] When your opponent's security stack is removed from, ＜Delay＞.
//!     ・You may play 1 [Imperialdramon: Dragon Mode] from any of your [Imperialdramon: Fighter Mode]'s
//!       digivolution cards without paying the cost.
//!   [Security] [Security] You may play 1 level 3 Digimon card with the [Free] trait from your hand or
//!     trash without paying the cost. Then, add this card to the hand.
//!
//! References: Q4437, §15-7-5, §16-17, §7-1-3.

use crate::card_query::catalog::bt20_094 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt20_094::DELAY_GATE;
use crate::decision::prompt::catalog::bt20_094::DELAY_PICK;
use crate::decision::prompt::catalog::bt20_094::MAIN_PICK;
use crate::decision::prompt::catalog::bt20_094::SEC_GATE;

/// "a [Free] trait Digimon card" — the [Free] ATTRIBUTE (never a trait), any level (the [Main] target).
fn free_attribute_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && crate::card_query::catalog::bt20_094::TRAIT_EXACT_1.matches(&d)
}
/// "a level 3 Digimon card with the [Free] trait" — the [Security] target.
fn lv3_free_attribute_digimon(d: LiveCard<'_>) -> bool {
    free_attribute_digimon(d) && d.printed_level().equal_to(3)
}

/// effect[0] on-use `[Main]`: optionally play a [Free]-attribute Digimon from trash for cost −5,
/// then ALWAYS place this Option in the battle area.
fn main_use(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let mut ops: Vec<Op> = Vec::new();
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(free_attribute_digimon))
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if !cands.is_empty() {
        let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
        if let Some(&(index, _)) = ctx
            .for_play(
                p,
                CardZone::Trash,
                ctx.pick_from_cards_prompt(opts, 0, 1, &MAIN_PICK),
            )?
            .first()
            .and_then(|&j| cands.get(j))
        {
            ops.push(Op::PlayCardFromZone {
                payment: Payment::PrintedCost { discount: 5 },
                player: p,
                zone: Zone::Trash,
                index,
                trigger_on_play: true,
                then_grant: None,
                enters_suspended: false,
            });
        }
    }
    ops.push(Op::PlaceThisOptionInBattle);
    Ok(Outcome::Sequence(ops))
}

/// effect[1] `[All Turns]` ＜Delay＞: when the OPPONENT's security is removed from, optionally play 1
/// [Imperialdramon: Dragon Mode] from one of your [Imperialdramon: Fighter Mode]'s digivolution cards.
const DELAY_PLAY_IDM_FROM_IFM_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Event::SecurityRemoved { ref players, .. } = ctx.event.clone() else {
            return false;
        };
        // "your OPPONENT's security stack is removed from."
        if !players.contains(&(1 - ctx.controller)) {
            return false;
        }
        let Some(self_iid) = ctx.self_iid.clone() else {
            return false;
        };
        // §16-17 ＜Delay＞: can't activate the turn this Option entered the battle area.
        if ctx
            .game
            .instance(&self_iid)
            .is_none_or(|__i| __i.entered_turn() == ctx.game.turn_count())
        {
            return false;
        }
        // §15-7-5: whether an [Imperialdramon: Dragon Mode] under-card exists is the benefit's business
        // and is read in the continuation; the §16-17 cost (trash this Option) is always payable.
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::Delay,
        offer: CostOffer::Optional(&DELAY_GATE),
        payment: CostPlan::One(CostPart::TrashSelfOption),
        benefit: &EffectStage::Process(|ctx, _| {
            // §15-7-2 / §15-8-3-7: the candidates are read, and chosen, on the post-cost board.
            let cands = dragon_mode_under_slots(ctx);
            if cands.is_empty() {
                return Ok(Outcome::Nothing);
            }

            let Some(selected) = ctx
                .for_play(
                    ctx.controller,
                    CardZone::Under,
                    ctx.choose_under_locations_prompt(
                        &cands
                            .iter()
                            .map(|&(ref host, position, _)| (host.clone(), position))
                            .collect::<Vec<_>>(),
                        (0, 1),
                        &DELAY_PICK,
                    ),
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
        }),
    }),
};

/// `(host, stack index, card)` for every [Imperialdramon: Dragon Mode] digivolution card under one of
/// the controller's [Imperialdramon: Fighter Mode].
fn dragon_mode_under_slots(ctx: &Ctx) -> Vec<(Iid, usize, CardId)> {
    let mut cands: Vec<(Iid, usize, CardId)> = Vec::new();
    for inst in ctx.game.battle(ctx.controller) {
        let is_ifm = top_card_def(ctx.game, ctx.registry, inst.iid())
            .is_some_and(|d| d.is_digimon() && d.matches_name(&query::NAME_EXACT_1));
        if !is_ifm {
            continue;
        }
        for (stack_index, source_id, d) in inst.under_cards_with_ids(ctx.registry) {
            if d.printed_card_type() == CardType::Digimon
                && query::NAME_EXACT_IMPERIALDRAMON_DRAGON_MODE.matches(&d)
            {
                cands.push((inst.iid(), stack_index, source_id.to_string()));
            }
        }
    }
    cands
}

/// effect[2] `[Security]`: optionally play 1 Lv.3 [Free]-attribute Digimon from hand or trash for free,
/// then ADD THIS CARD TO THE HAND.
fn security(ctx: &ActivationCtx) -> RunResult {
    let mut ops = match play_one_card_from_zones_gated(
        ctx,
        &[Zone::Hand, Zone::Trash],
        lv3_free_attribute_digimon,
        &SEC_GATE,
    )? {
        Outcome::Sequence(v) => v,
        _ => Vec::new(),
    };
    ops.push(Op::ReturnThisSecurityCard);
    Ok(Outcome::Sequence(ops))
}

pub static CARD: CardDef = CardDef {
    number: "BT20-094",
    name: "災禍の皇帝竜",
    card_type: CardType::Option,
    colors: &[Color::Red, Color::Purple],
    play_cost: CardNumber::new(3),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] You may play 1 [Free] trait Digimon card from your trash with the play cost reduced by 5. Then, place this card in the battle area.",
                "【メイン】自分のトラッシュから、特徴に「フリー」を持つデジモンカード1枚を支払う登場コスト-5で登場できる。その後、このカードをバトルエリアに置く。",
                "【主要】從我方廢卡區中，1張擁有「自由種」特徵的數碼寶貝卡耗費登場消耗值-5即可登場。之後，將這張卡片放置在戰鬥區。",
                "【主要】可以从我方的废弃区中，以需支付的登场费用-5登场1张拥有“自由”特征的数码宝贝卡牌。此后，将此卡牌置于战斗区。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-box",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] You may play 1 level 3 Digimon card with the [Free] trait from your hand or trash without paying the cost. Then, add this card to the hand.",
                "【セキュリティ】自分の手札/トラッシュから、特徴に「フリー」を持つLv.3のデジモンカード1枚をコストを支払わずに登場できる。その後、このカードを手札に加える。",
                "【安全區】從我方手牌/廢卡區中，1張擁有「自由種」特徵Lv.3的數碼寶貝卡不需耗費消耗值即可登場。之後，將這張卡片加入手牌。",
                "【安防】可以从我方的手牌/废弃区中，不支付费用登场1张拥有“自由”特征的Lv.3数码宝贝卡牌。此后，此卡牌加入手牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When your opponent's security stack is removed from, ＜Delay＞.・You may play 1 [Imperialdramon: Dragon Mode] from any of your [Imperialdramon: Fighter Mode]'s digivolution cards without paying the cost.",
                "【お互いのターン】相手のセキュリティが減ったとき、≪ディレイ≫。・自分の「インペリアルドラモン：ファイターモード」の進化元から、「インペリアルドラモン：ドラゴンモード」1枚をコストを支払わずに登場できる。",
                "【雙方回合】對方安全區卡片減少時，《延遲》。・從我方「帝皇龍甲獸：戰鬥型態」的進化元中，1張「帝皇龍甲獸：龍型態」不需耗費消耗值即可登場。",
                "【双方的回合】当对方的安防卡牌减少时，《延迟》。\n·可以从我方“帝皇龙甲兽：战士形态”的进化源中，不支付费用登场1张“帝皇龙甲兽：龙形态”。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_use(ctx),
        }),
        Effect::staged(
            When::WhenSecurityRemoved,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &DELAY_PLAY_IDM_FROM_IFM_STAGES,
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.3 [Free]-attribute Digimon (the [Main]/[Security] target).
    static FREE3: CardDef = CardDef {
        number: "T-FR3",
        name: "Freethreemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        attribute: Attribute::Free,
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    // A NON-[Free] Lv.3 Digimon — must never be a target (proves the attribute gate).
    static DATA3: CardDef = CardDef {
        number: "T-DT3",
        name: "Datathreemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        attribute: Attribute::Data,
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    // [Imperialdramon: Fighter Mode] (the host) and [Imperialdramon: Dragon Mode] (the under-card).
    static IFM: CardDef = CardDef {
        number: "T-IFM",
        name: "インペリアルドラモン：ファイターモード",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(13),
        ..CardDef::EMPTY
    };
    static IDM: CardDef = CardDef {
        number: "T-IDM",
        name: "インペリアルドラモン：ドラゴンモード",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }
    fn sec(card: &str) -> SecCard {
        SecCard::down((card.to_string()).into())
    }

    fn reg() -> Registry {
        Registry::new(vec![&CARD, &FREE3, &DATA3, &IFM, &IDM, &PLAIN])
    }

    // [Main]: play the [Free]-attribute Digimon from trash for cost −5, then the Option lands.
    #[test]
    fn main_plays_free_from_trash_discounted_and_places() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 50;
        // Red·Purple Option → §4-22 needs a red AND a purple field card. A red [Free] + a purple plain.
        g.players[0].battle.push(inst(1, &["T-FR3"]));
        g.players[0].battle.push(inst(2, &["T-PLN"]));
        g.players[0].hand = vec!["BT20-094".into()];
        g.players[0].trash = vec!["T-FR3".into(), "T-DT3".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { options, .. } => {
                    // Only the [Free] card (T-FR3) is offered; the Data card is excluded.
                    assert_eq!(
                        options.len(),
                        1,
                        "only the [Free]-attribute card is a candidate"
                    );
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        // memory 10 − 3 (use) − (6 − 5) (FREE3's discounted cost) = 6.
        assert_eq!(c.memory, 6, "use 3 + (6 − 5) play cost paid");
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT20-094")),
            "the Option was placed in the battle area"
        );
    }

    // [All Turns] ＜Delay＞: the opponent's security is removed (we attack their security) → trash the
    // placed Option + play [Imperialdramon: Dragon Mode] from our IFM's digivolution cards for free.
    #[test]
    fn delay_plays_idm_from_ifm_under_cards_on_opp_security_removed() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["BT20-094"]).with_effect_placement()); // placed a previous turn (lock cleared)
        let mut ifm = inst(2, &["T-IDM", "T-IFM"]); // IFM with an IDM under-card
        ifm.entered_turn = 0;
        g.players[0].battle.push(ifm);
        let mut attacker = inst(3, &["T-PLN"]); // an attacker to remove the opp's security
        attacker.entered_turn = 0;
        g.players[0].battle.push(attacker);
        g.players[1].security = vec![sec("T-PLN"), sec("T-PLN")];
        let mut e = Engine::new(g, &reg);
        // Attack the opponent's player → a security card is checked/removed → the ＜Delay＞ fires.
        let mut r = e.act(Action::Attack {
            attacker: 3,
            target: crate::AttackTargetData::Player,
        });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            let d = e.decision().expect("d");
            if crate::card_test_choices::has_offered_selection(&e)
                && (d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref())
                    == Some(&DELAY_GATE))
            {
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&DELAY_GATE) =>
                {
                    saw_gate = true;
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert!(
            saw_gate,
            "the ＜Delay＞ gate was offered on the opponent's security removal"
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-IDM")),
            "[Imperialdramon: Dragon Mode] was played from the IFM's digivolution cards"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "BT20-094"),
            "the ＜Delay＞ cost trashed the Option"
        );
    }

    // §15-7-5: with no [Imperialdramon: Dragon Mode] under-card to play, the ＜Delay＞ gate is still
    // offered and saying yes really trashes the Option (the §16-17 cost).
    #[test]
    fn the_delay_gate_is_offered_with_no_dragon_mode_under_card() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["BT20-094"]).with_effect_placement());
        let mut ifm = inst(2, &["T-IFM"]); // an IFM with NO [Dragon Mode] under-card
        ifm.entered_turn = 0;
        g.players[0].battle.push(ifm);
        let mut attacker = inst(3, &["T-PLN"]);
        attacker.entered_turn = 0;
        g.players[0].battle.push(attacker);
        g.players[1].security = vec![sec("T-PLN"), sec("T-PLN")];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 3,
            target: crate::AttackTargetData::Player,
        });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&DELAY_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                        e.answer_choice(Answer::Bool(true))
                    } else {
                        e.answer_choice(Answer::Bool(false))
                    }
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(
            saw_gate,
            "the ＜Delay＞ gate was offered with an empty benefit"
        );
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "BT20-094"),
            "the ＜Delay＞ cost was really paid (the Option was trashed)"
        );
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-IDM")),
            "nothing was played"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was paid, so no processing-condition-unmet"
        );
    }

    // [Security]: play 1 Lv.3 [Free] Digimon from hand free, then ADD THIS CARD TO THE HAND.
    #[test]
    fn security_plays_free_lv3_then_returns_self_to_hand() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-PLN"])); // p0 attacks p1
        g.players[1].security = vec!["BT20-094".into()];
        g.players[1].hand = vec!["T-FR3".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("d");
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&SEC_GATE) =>
                {
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-FR3")),
            "the Lv.3 [Free] Digimon was played for free"
        );
        assert!(
            c.players[1].hand.iter().any(|x| x == "BT20-094"),
            "this card was added to the hand (not placed/trashed)"
        );
        assert!(
            !c.players[1]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT20-094"))
        );
    }

    #[test]
    fn paid_cost_can_decline_benefit() {
        for seat in [0, 1] {
            let reg = reg();
            let mut g = crate::cards::common::choice_obligation_game(5, 50);
            g.players[0]
                .battle
                .push(inst(1, &["BT20-094"]).with_effect_placement());
            g.players[0].battle.push(inst(2, &["T-IDM", "T-IFM"]));
            g.players[0].battle.push(inst(3, &["T-PLN"]));
            g.players[1].security = vec![sec("T-PLN"), sec("T-PLN")];
            let mut e = Engine::new(crate::cards::common::choice_obligation_seat(g, seat), &reg);
            let first = crate::cards::common::act_with_placement_order(
                &mut e,
                Action::Attack {
                    attacker: 3,
                    target: crate::AttackTargetData::Player,
                },
            );
            let pending =
                crate::cards::common::choice_obligation_until(&mut e, first, DELAY_PICK.text());
            assert_eq!(pending, StepResult::AwaitDecision);
            assert_eq!(
                crate::cards::common::choice_obligation_decline(&mut e, &reg),
                StepResult::Idle
            );
            let c = e.committed();
            assert!(c.players[seat].trash.iter().any(|v| v == "BT20-094"));
            assert_eq!(
                c.players[seat]
                    .battle
                    .iter()
                    .find(|i| i.iid == 2)
                    .expect("IFM")
                    .stack(),
                vec!["T-IDM".to_string(), "T-IFM".to_string()]
            );
            assert!(
                c.players[seat]
                    .battle
                    .iter()
                    .all(|i| i.stack_top().map(String::as_str) != Some("T-IDM"))
            );
        }
    }
}
