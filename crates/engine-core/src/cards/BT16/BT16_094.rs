//! BT16-094 Dragon's Breath（ドラゴンブレス） — Option / Yellow / play cost 4 · [Four Great Dragons]
//! [Effect]
//!   [Main] Reveal the top 4 cards of your deck. Add 1 [Four Great Dragons] trait or 1 yellow card
//!     among them to the hand. Return the rest to the bottom of the deck. Then, place this card in the
//!     battle area.
//!   [Main] ＜Delay＞
//!     ・Place 1 [Trial of the Four Great Dragons] from your hand in the battle area, or you may trash
//!       1 [Four Great Dragons] trait card in your hand. If you did either, 1 of your opponent's
//!       Digimon gets -7000 DP for the turn.
//! [Inherited] (none)
//! [Security] 1 of your opponent's Digimon gets -7000 DP for the turn. Then, place this card in the
//!   battle area.
//! Q&A: (no official Q&A).
//!
//! Whole-card ownership. The A8 ＜Delay＞ option shape:
//!
//! - `[Security]`: 1 opponent Digimon −7000, then place this card in the battle area.
//!
//! References: §16-17.

use crate::card_query::catalog::bt16_094 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt16_094::ADD_PICK;
use crate::decision::prompt::catalog::bt16_094::DELAY_GATE;
use crate::decision::prompt::catalog::bt16_094::DELAY_TRASH_PICK;
use crate::decision::prompt::catalog::bt16_094::DP_DOWN_PICK;
use crate::decision::prompt::catalog::bt16_094::PLACE_MODE;
use crate::decision::prompt::catalog::bt16_094::TRASH_MODE;

/// A card with the [Four Great Dragons] TRAIT (`base_traits`).
fn four_great_dragons(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::bt16_094::TRAIT_EXACT_1.matches(&d)
}
/// "[Four Great Dragons] trait OR yellow" — the reveal-add candidate.
fn fgd_or_yellow(d: &impl CardTraits) -> bool {
    four_great_dragons(d) || d.printed_colors().contains(&Color::Yellow)
}

fn reveal_add_then_place(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        4,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            // "add 1 [Four Great Dragons]/yellow" — mandatory when present (forced when only one); rest → bottom.
            let add_off =
                pick_cards_from_revealed_where(ctx, &reveal, fgd_or_yellow, 1, 1, &ADD_PICK)?
                    .first()
                    .copied();
            Ok(Outcome::Sequence(vec![
                Op::RouteRevealed {
                    batch,
                    routes: vec![RevealRoute::Hand(add_off.into_iter().collect())],
                    rest: RevealRemainder::DeckBottom,
                },
                Op::PlaceThisOptionInBattle,
            ]))
        },
    ))
}

/// Pay Delay, optionally place Trial or trash a trait card, then apply DP only for an actual move.
const DELAY_DRAGON_BREATH_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(_self_iid) = ctx.self_iid.clone() else {
            return false;
        };

        // §16-17 cost gate (trash this Option). §15-8-4-4-1 / §15-7-5: that cost is the whole
        // declaration test — the hand card the payload would trash belongs to the BENEFIT and does not
        // withhold the offer.
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::Delay,
        offer: CostOffer::Optional(&DELAY_GATE),
        payment: CostPlan::One(CostPart::TrashSelfOption),
        benefit: &EffectStage::Process(|ctx, _| {
            let p = ctx.controller;

            // §15-8-3-7: the hand card to trash is chosen on the board the ＜Delay＞ cost left behind.
            let trash_cands: Vec<usize> = ctx
                .game
                .own_hand()
                .iter()
                .enumerate()
                .filter(|(_, c)| {
                    ctx.registry.get(c).is_some_and(|d| {
                        four_great_dragons(&d)
                            || (d.is_option_card() && d.matches_option_name(&query::PRINTED_1))
                    })
                })
                .map(|(i, _)| i)
                .collect();
            if trash_cands.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let opts: Vec<CardId> = trash_cands
                .iter()
                .filter_map(|&i| ctx.game.own_hand().get(i).cloned())
                .collect();
            let Some(&hand_idx) = ctx
                .pick_from_cards_prompt(opts, 0, 1, &DELAY_TRASH_PICK)?
                .first()
                .and_then(|&sel| trash_cands.get(sel))
            else {
                return Ok(Outcome::Nothing);
            };
            let Some(def) = ctx
                .game
                .own_hand()
                .get(hand_idx)
                .and_then(|c| ctx.registry.get(c))
            else {
                return Ok(Outcome::Nothing);
            };
            let trial = def.is_option_card() && def.matches_option_name(&query::PRINTED_1);
            let place = trial
                && (!four_great_dragons(&def)
                    || ctx.pick_mode_prompt(&[&PLACE_MODE, &TRASH_MODE], &DELAY_TRASH_PICK)? == 0);
            let op = if place {
                Op::PlaceOptionFromHandInBattle {
                    player: p,
                    hand_index: hand_idx,
                }
            } else {
                Op::TrashFromHand {
                    player: p,
                    indices: vec![hand_idx],
                }
            };
            Ok(Outcome::then_sequence(vec![op], |ctx, applied| {
                // "If you did either, 1 of your opponent's Digimon gets -7000 DP for the turn."
                if !applied.took_effect(0) {
                    return Ok(Outcome::Nothing);
                }
                let Some(target) =
                    ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DP_DOWN_PICK)?
                else {
                    return Ok(Outcome::Nothing);
                };
                Ok(Outcome::Sequence(vec![Op::ModifyDp {
                    iid: target,
                    delta: -7000,
                    duration: Duration::ThisTurn,
                }]))
            }))
        }),
    }),
};

/// [Security]: 1 opponent Digimon −7000, then place this card in the battle area.
fn security_dragon_breath(ctx: &Ctx) -> RunResult {
    let mut ops: Vec<Op> = Vec::new();
    if let Some(target) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DP_DOWN_PICK)?
    {
        ops.push(Op::ModifyDp {
            iid: target,
            delta: -7000,
            duration: Duration::ThisTurn,
        });
    }
    ops.push(Op::PlaceThisOptionInBattle);
    Ok(Outcome::Sequence(ops))
}

pub static CARD: CardDef = CardDef {
    number: "BT16-094",
    name: "ドラゴンブレス",
    card_type: CardType::Option,
    colors: &[Color::Yellow],
    play_cost: CardNumber::new(4),
    traits: &[crate::TypeTrait::FOUR_GREAT_DRAGONS],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-1",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] 1 of your opponent's Digimon gets -7000 DP for the turn. Then, place this card in the battle area.",
                "【セキュリティ】ターン終了まで、相手のデジモン1体をDP-7000。その後、このカードをバトルエリアに置く。",
                "【安全區】在回合結束前，對方1隻數碼寶貝的DP值-7000。之後，將此卡片放置在戰鬥區。",
                "【安防】直到回合结束为止，对方1只数码宝贝的DP-7000。此后，将此卡牌置于战斗区。",
            ),
        },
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
                "[Main] Reveal the top 4 cards of your deck. Add 1 [Four Great Dragons] trait or 1 yellow card among them to the hand. Return the rest to the bottom of the deck. Then, place this card in the battle area.",
                "【メイン】自分のデッキの上から4枚オープンする。その中の特徴に「四大竜」を持つカードか黄のカード1枚を手札に加える。残りはデッキの下に戻す。その後、このカードをバトルエリアに置く。",
                "【主要】從我方卡組最上面翻開4張卡片。將其中1張擁有「四大龍」特徵的卡片或黃色卡片加入手牌。其餘卡片放回卡組下面。之後，將此卡片放置在戰鬥區。",
                "【主要】翻开我方卡组最上方的4张卡牌。将其中1张拥有“四大龙”特征的卡牌或黄色卡牌加入手牌。剩余的卡牌放回到卡组最下方。此后，将此卡牌置于战斗区。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] ＜Delay＞・Place 1 [Trial of the Four Great Dragons] from your hand in the battle area, or you may trash 1 [Four Great Dragons] trait card in your hand. If you did either, 1 of your opponent's Digimon gets -7000 DP for the turn.",
                "【メイン】≪ディレイ≫・自分の手札から、「四大竜の試練」1枚をバトルエリアに置くか、特徴に「四大竜」を持つカード1枚を破棄できる。そうしたなら、ターン終了まで、相手のデジモン1体をDP-7000。",
                "【主要】《延遲》・從我方手牌中，將1張「四大龍的試煉」放置在戰鬥區、或可以廢除1張擁有「四大龍」特徵的卡片。若有進行此動作，在回合結束前，對方1隻數碼寶貝的DP值-7000。",
                "【主要】《延迟》\n·可以从我方的手牌中，将1张“四大龙的试炼”放置到战斗区或丢弃1张拥有“四大龙”特征的卡牌。若那样做的话，直到回合结束为止，对方1只数码宝贝的DP-7000。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| reveal_add_then_place(ctx),
        }),
        Effect::staged(
            When::Main,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &DELAY_DRAGON_BREATH_STAGES,
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_dragon_breath(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static FGD: CardDef = CardDef {
        number: "T-FGD",
        name: "Dragonmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        traits: &[crate::TypeTrait::FOUR_GREAT_DRAGONS],
        ..CardDef::EMPTY
    };
    static YELLOW3: CardDef = CardDef {
        number: "T-Y3",
        name: "Yellowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &FGD, &YELLOW3, &FILLER, &OPP])
    }

    // [Main]: reveal 4 → add 1 [Four Great Dragons]/yellow → rest to deck bottom → place in battle.
    #[test]
    fn main_adds_one_and_places() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, "T-Y3")); // yellow §4-22
        g.players[0].hand = vec!["BT16-094".into()];
        g.players[0].deck = vec![
            "T-FILL".into(),
            "T-FILL".into(),
            "T-FILL".into(),
            "T-FGD".into(),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| d.kind.selection_kind())
            {
                let order = constraints
                    .complete_order(selected, selected)
                    .expect("valid default order");
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }

            guard += 1;
            r = e.answer_choice(Answer::Indices(vec![0]));
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-FGD".to_string()),
            "the [Four Great Dragons] added"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT16-094")),
            "the Option placed in battle"
        );
    }

    // ＜Delay＞: trash a [Four Great Dragons] hand card → an opponent Digimon gets -7000 DP.
    #[test]
    fn delay_trashes_fgd_and_reduces_dp() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 100;
        let mut opt = inst(1, "BT16-094").with_effect_placement();
        opt.entered_turn = 4; // a PRIOR turn
        g.players[0].battle.push(opt);
        g.players[0].hand = vec!["T-FGD".into()]; // a [Four Great Dragons] to trash
        g.players[1].battle.push(inst(10, "T-OPP")); // DP 9000
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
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
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the Option trashed (＜Delay＞ cost)"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-FGD"),
            "the [Four Great Dragons] hand card trashed"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 10),
            2000,
            "opponent Digimon -7000 (9000 → 2000)"
        );
    }

    // [Security]: 1 opponent Digimon -7000, then place this card in battle.
    #[test]
    fn security_reduces_dp_and_places() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 100;
        g.players[1].battle.push(inst(1, "T-Y3")); // p1 attacker
        g.players[1].battle.push(inst(10, "T-OPP")); // DP 9000 (opponent of the security owner p0)
        g.players[0].security = vec!["BT16-094".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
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
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 10),
            2000,
            "[Security] -7000 to an opponent Digimon"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT16-094")),
            "[Security] placed the Option in battle"
        );
    }

    // §15-7-5: the ＜Delay＞ trash cost is payable, so the [Main] stays declarable and the gate is
    // offered with no [Four Great Dragons] card in hand — the Option is trashed and the payload
    // (which needs that hand card) finds nothing, so no -7000 DP follows.
    #[test]
    fn the_delay_gate_is_offered_without_a_four_great_dragons_card() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, "BT16-094").with_effect_placement());
        g.players[0].hand = vec!["T-FILL".into()]; // nothing with the trait to trash
        g.players[1].battle.push(inst(10, "T-FGD"));
        assert!(
            crate::legal_actions(&g, &reg)
                .expect("board query settles")
                .iter()
                .any(|a| matches!(a, Action::ActivateMain { iid: 1 })),
            "the [Main] stays declarable — only the §16-17 trash cost decides"
        );
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| d.kind.selection_kind())
            {
                let order = constraints
                    .complete_order(selected, selected)
                    .expect("valid default order");
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }

            guard += 1;
            let d = e.decision().expect("decision").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && (d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref())
                    == Some(&DELAY_GATE))
            {
                saw_gate = true;
                assert_eq!(d.prompt.intent, PickIntent::MayActivate);
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::YesNo | DecisionKind::Confirm
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&DELAY_GATE) =>
                {
                    saw_gate = true;
                    assert_eq!(d.prompt.intent, PickIntent::MayActivate);
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(saw_gate, "the gate is still offered");
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the cost really was paid — the Option left the battle area"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 10),
            12000,
            "no -7000 DP: the payload trashed nothing"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was executed — no §15-7-2 line"
        );
    }
    #[test]
    fn paid_delay_may_decline_or_place_trial_without_using_it() {
        for mode in 0..3 {
            let reg = Registry::new(vec![
                &CARD,
                &FGD,
                &OPP,
                crate::cards::card("EX3-069").unwrap(),
            ]);
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 5;
            g.memory = 10;
            g.next_iid = 100;
            let mut opt = inst(1, "BT16-094").with_effect_placement();
            opt.entered_turn = 4;
            g.players[0].battle.push(opt);
            g.players[0].hand = vec!["EX3-069".into()];
            g.players[0].deck = vec!["T-FGD".into()];
            g.players[1].battle.push(inst(10, "T-OPP"));
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::ActivateMain { iid: 1 });
            let mut saw_hand = false;
            let mut saw_dp = false;
            for _ in 0..30 {
                if r != StepResult::AwaitDecision {
                    break;
                }
                let d = e.decision().unwrap().clone();
                r = match d.kind.selection_kind().clone() {
                    DecisionKind::OrderCards {
                        constraints,
                        selected,
                        ..
                    } => e.answer_choice(Answer::Indices(
                        constraints
                            .complete_order(&selected, &selected)
                            .expect("valid default order"),
                    )),
                    DecisionKind::YesNo | DecisionKind::Confirm => {
                        e.answer_choice(Answer::Bool(true))
                    }
                    DecisionKind::ChooseCards { min, max, .. } => {
                        saw_hand = true;
                        assert_eq!((min, max), (0, 1));
                        assert_eq!(e.game().players[0].trash, vec!["BT16-094".to_string()]);
                        e.answer_choice(Answer::Indices(if mode == 0 { vec![] } else { vec![0] }))
                    }
                    DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(mode - 1)),
                    DecisionKind::ChooseDigimon { .. } => {
                        saw_dp = true;
                        assert!(e.game().players[0].hand.is_empty());
                        e.answer_choice(Answer::Iids(vec![10]))
                    }
                    other => panic!("unexpected decision: {other:?}"),
                };
            }
            assert_eq!(r, StepResult::Idle);
            assert!(saw_hand);
            assert_eq!(saw_dp, mode != 0);
            let c = e.committed();
            assert!(!c.players[0].battle.iter().any(|i| i.iid == 1));
            assert_eq!(c.players[0].hand.len(), usize::from(mode == 0));
            assert_eq!(
                c.players[0].deck,
                vec!["T-FGD".to_string()],
                "placing Trial must not use its Draw Main"
            );
            assert_eq!(c.memory, 10);
            assert_eq!(
                crate::effective_dp(c, &reg, 10),
                if mode == 0 { 9000 } else { 2000 }
            );
            assert_eq!(
                c.players[0]
                    .trash
                    .iter()
                    .any(|card| card.number() == "EX3-069"),
                mode == 2
            );
            if mode == 1 {
                let trial = c.players[0]
                    .battle
                    .iter()
                    .find(|i| i.stack_top().map(String::as_str) == Some("EX3-069"))
                    .unwrap();
                assert_eq!(trial.entered_turn, 5);
                assert!(
                    !crate::legal_actions(c, &reg)
                        .expect("board query settles")
                        .contains(&Action::ActivateMain { iid: trial.iid })
                );
            }
            assert!(
                !e.events()
                    .iter()
                    .any(|ev| matches!(ev, ClientEvent::EffectActivated { source, .. } if source.card.as_deref() == Some("EX3-069")))
            );
        }
    }
}
