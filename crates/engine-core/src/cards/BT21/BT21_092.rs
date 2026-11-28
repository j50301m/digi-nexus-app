//! BT21-092 Can't Turn My Back!（放っとけない！） — Option / Red / play cost 2 / [Xros Heart].
//! [Effect]
//!   While you have a Digimon with the [Xros Heart] trait, you can ignore this card's color requirements.
//!   [Main] Place all Digimon cards in 1 of your [Xros Heart] trait Digimon's digivolution cards under
//!     1 of your Tamers. Then, you may play 1 Digimon card with the [Xros Heart] trait from your hand
//!     with the play cost reduced by 1 for each card this effect placed.
//! [Inherited] (none)
//! [Security] [Security] You may play 1 [Xros Heart] trait card with a play cost of 5 or less from
//!   your hand or trash without paying the cost.
//!
//! References: Q4606, Q4607.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt21_092::FROM_PICK;
use crate::decision::prompt::catalog::bt21_092::PLAY_PICK;
use crate::decision::prompt::catalog::bt21_092::SEC_GATE;
use crate::decision::prompt::catalog::bt21_092::TAMER_PICK;

fn xros_heart_trait(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::bt21_092::TRAIT_EXACT_1.matches(&d)
}

/// "1 [Xros Heart] trait card with a play cost of 5 or less" — the [Security] play target.
fn xros_heart_le5(d: LiveCard<'_>) -> bool {
    xros_heart_trait(&d) && d.is_play_cost_at_most(5)
}

fn waiver(pctx: &PersistentCtx) -> bool {
    controls_field_digimon(pctx.game, pctx.registry, pctx.controller, |d| {
        xros_heart_trait(d)
    })
}

/// Friendly face-up field Tamers.
fn your_tamers(ctx: &Ctx) -> Vec<Iid> {
    ctx.game
        .battle(ctx.controller)
        .filter(|i| top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| d.is_tamer()))
        .map(|i| i.iid())
        .collect()
}

/// The Digimon digivolution-card indices (strictly below the active top) of the instance `iid`.
fn digimon_under_indices(ctx: &Ctx, iid: Iid) -> Vec<usize> {
    let Some(inst) = ctx.game.instance(&iid) else {
        return Vec::new();
    };
    inst.under_cards(ctx.registry)
        .filter(|(_, d)| d.printed_card_type() == CardType::Digimon)
        .map(|(i, _)| i)
        .collect()
}

fn main_effect(ctx: &Ctx) -> RunResult {
    let tamers = your_tamers(ctx);
    // `from` candidates: your [Xros Heart] Digimon carrying ≥1 Digimon digivolution card.
    let froms: Vec<Iid> = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|iid| {
            top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| xros_heart_trait(&d))
        })
        .filter(|iid| !digimon_under_indices(ctx, iid.clone()).is_empty())
        .collect();
    if !tamers.is_empty() && !froms.is_empty() {
        // Placement is MANDATORY (not "may"): pick which [Xros Heart] Digimon + which Tamer.
        let Some(from) = ctx
            .pick_from_iids_prompt(froms, 1, 1, &FROM_PICK)?
            .into_iter()
            .next()
        else {
            return Ok(Outcome::Nothing);
        };
        let tamer = match tamers.as_slice() {
            [only] => only.clone(),
            _ => match ctx
                .pick_from_iids_prompt(tamers, 1, 1, &TAMER_PICK)?
                .into_iter()
                .next()
            {
                Some(t) => t,
                None => return Ok(Outcome::Nothing),
            },
        };
        return Ok(Outcome::then_sequence(
            vec![Op::SaveDigivolutionCardsUnderTamer {
                order: PlacementOrder::Choose,
                from,
                tamer,
                cards: UnderCardSet::AllOfType(CardType::Digimon),
            }],
            |ctx, applied| play_from_hand(ctx, applied.count(0)),
        ));
    }
    play_from_hand(ctx, 0)
}

fn play_from_hand(ctx: &Ctx, placed: usize) -> RunResult {
    let p = ctx.controller;
    let play_cands: Vec<(usize, CardId)> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry
                .get(c)
                .is_some_and(|d| d.printed_card_type() == CardType::Digimon && xros_heart_trait(&d))
        })
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if !play_cands.is_empty() {
        let opts: Vec<CardId> = play_cands.iter().map(|(_, c)| c.clone()).collect();
        if let Some(index) = ctx
            .for_play(
                p,
                CardZone::Hand,
                ctx.pick_from_cards_prompt(opts, 0, 1, &PLAY_PICK),
            )?
            .first()
            .and_then(|&j| play_cands.get(j).map(|(i, _)| *i))
        {
            return Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
                payment: Payment::PrintedCost {
                    discount: placed as i32,
                },
                player: p,
                zone: Zone::Hand,
                index,
                trigger_on_play: true,
                then_grant: None,
                enters_suspended: false,
            }]));
        }
    }
    Ok(Outcome::Nothing)
}

fn security(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(ctx, &[Zone::Hand, Zone::Trash], xros_heart_le5, &SEC_GATE)
}

pub static CARD: CardDef = CardDef {
    number: "BT21-092",
    name: "放っとけない！",
    card_type: CardType::Option,
    colors: &[Color::Red],
    play_cost: CardNumber::new(2),
    traits: &[crate::TypeTrait::XROS_HEART],
    color_waiver: Some(waiver),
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
                "[Main] Place all Digimon cards in 1 of your [Xros Heart] trait Digimon's digivolution cards under 1 of your Tamers. Then, you may play 1 Digimon card with the [Xros Heart] trait from your hand with the play cost reduced by 1 for each card this effect placed.",
                "【メイン】特徴に「クロスハート」を持つ自分のデジモン1体の進化元のデジモンカード全てを自分のテイマー1体の下に置く。その後、自分の手札から、特徴に「クロスハート」を持つデジモンカード1枚をこの効果で置いたカード1枚ごとに、支払う登場コスト-1で登場できる。",
                "【主要】將我方1隻擁有「Xros Heart」特徵的數碼寶貝的進化元數碼寶貝卡全數放置在我方1隻馴獸師下面。之後，每有1張以此效果放置的卡片，從我方手牌中，1張擁有「Xros Heart」特徵的數碼寶貝卡可以耗費登場消耗值-1登場。",
                "【主要】将我方1只拥有“Xros Heart”特征的数码宝贝进化源中的所有数码宝贝卡牌置于我方1张驯兽师的下方。此后，可以从我方的手牌中，通过此效果每放置1张卡牌则以需支付的登场费用-1，登场1张拥有“Xros Heart”特征的数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-box",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] You may play 1 [Xros Heart] trait card with a play cost of 5 or less from your hand or trash without paying the cost.",
                "【セキュリティ】自分の手札/トラッシュから、特徴に「クロスハート」を持つ登場コスト5以下のカード1枚をコストを支払わずに登場できる。",
                "【安全區】從我方手牌/廢卡區中，1張擁有「Xros Heart」特徵登場消耗值5以下的卡片不需耗費消耗值即可登場。",
                "【安防】可以从我方的手牌/废弃区中，不支付费用登场1张拥有“Xros Heart”特征且登场费用不高于5的卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_effect(ctx),
        }),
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

    // A [Xros Heart] Digimon (top) sitting on two Digimon digivolution cards.
    static XH_TOP: CardDef = CardDef {
        number: "T-XHTOP",
        name: "シャウトモン キングVer.",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::XROS_HEART],
        ..CardDef::EMPTY
    };
    static UNDER: CardDef = CardDef {
        number: "T-UNDER",
        name: "シャウトモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::XROS_HEART],
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-TAMER",
        name: "Xros Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A hand [Xros Heart] Digimon (play cost 5) to play at a discount.
    static HAND_XH: CardDef = CardDef {
        number: "T-HANDXH",
        name: "オメガシャウトモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::XROS_HEART],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Main]: move the [Xros Heart] Digimon's 2 Digimon under-cards under the Tamer, then play a hand
    // [Xros Heart] Digimon for cost 5 − 2 = 3.
    #[test]
    fn main_saves_under_cards_then_plays_discounted() {
        let reg = Registry::new(vec![&CARD, &XH_TOP, &UNDER, &TAMER, &HAND_XH]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        // iid 1 = [Xros Heart] Digimon with under-cards [UNDER, UNDER] below the top XH_TOP.
        g.players[0]
            .battle
            .push(inst(1, &["T-UNDER", "T-UNDER", "T-XHTOP"]));
        g.players[0].battle.push(inst(2, &["T-TAMER"]));
        g.players[0].hand = vec!["BT21-092".into(), "T-HANDXH".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = crate::cards::common::act_with_placement_order(
            &mut e,
            Action::UseOption {
                player: 0,
                hand_idx: 0,
            },
        );
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone()
            {
                DecisionKind::ChooseDigimon { .. } => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Iids(vec![1]))
                } // the from / tamer (single)
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(true))
                }
                DecisionKind::ChooseCards { .. } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices(vec![0]),
                    )
                } // the hand Xros Heart
                DecisionKind::ChoosePendingEffect { options } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Number(options.len() as i32),
                    )
                }
                _ => crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("tamer");
        assert_eq!(
            tamer.stack().iter().filter(|x| *x == "T-UNDER").count(),
            2,
            "both Digimon under-cards moved under the Tamer"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .map(|i| i.stack().to_vec()),
            Some(vec!["T-XHTOP".to_string()]),
            "the [Xros Heart] Digimon kept only its top"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-HANDXH")),
            "the hand [Xros Heart] Digimon was played"
        );
        // use cost 2 + play (5 − 2 placed) = 3 → 5 − 2 − 3 = 0 memory.
        assert_eq!(c.memory, 0, "use 2 + discounted play 3 = 5 paid");
    }

    // [Security]: play a [Xros Heart] card (≤5) from hand/trash for free.
    #[test]
    fn security_plays_xros_heart_free() {
        let reg = Registry::new(vec![&CARD, &XH_TOP, &HAND_XH]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-XHTOP"])); // p0 attacks p1's security
        g.players[1].security = vec!["BT21-092".into()];
        g.players[1].hand = vec!["T-XHTOP".into()]; // a ≤5 [Xros Heart] Digimon to play free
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
                .any(|i| i.stack_top().map(String::as_str) == Some("T-XHTOP")),
            "the security owner played a [Xros Heart] Digimon for free"
        );
    }
    #[test]
    fn save_finishes_before_optional_play_and_zero_saved_has_no_discount() {
        static EGG: CardDef = CardDef {
            number: "T-EGG92",
            name: "Egg",
            card_type: CardType::DigiEgg,
            colors: &[Color::Red],
            level: CardNumber::new(2),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &XH_TOP, &UNDER, &TAMER, &HAND_XH, &EGG]);
        for saved in [0, 2] {
            for accept in [false, true] {
                let mut g = Game::new();
                g.phase = Phase::Main;
                g.turn_count = 3;
                g.memory = 10;
                g.next_iid = 50;
                let stack = if saved == 2 {
                    vec!["T-EGG92", "T-UNDER", "T-TAMER", "T-UNDER", "T-XHTOP"]
                } else {
                    vec!["T-EGG92", "T-TAMER", "T-XHTOP"]
                };
                g.players[0].battle = vec![inst(1, &stack), inst(2, &["T-TAMER"])];
                g.players[0].hand = vec!["BT21-092".into(), "T-HANDXH".into()];
                let mut e = Engine::new(g, &reg);
                let mut r = crate::cards::common::act_with_placement_order(
                    &mut e,
                    Action::UseOption {
                        player: 0,
                        hand_idx: 0,
                    },
                );
                let mut saw_gate = false;
                for _ in 0..20 {
                    if r != StepResult::AwaitDecision {
                        break;
                    }
                    r = match e.decision().unwrap().kind.selection_kind().clone() {
                        DecisionKind::ChooseDigimon { .. } => {
                            crate::cards::common::resume_with_placement_order(
                                &mut e,
                                Answer::Iids(vec![1]),
                            )
                        }
                        DecisionKind::ChooseCards {
                            options, min: 0, ..
                        } => {
                            saw_gate = true;
                            assert_eq!(
                                e.game().players[0]
                                    .battle
                                    .iter()
                                    .find(|i| i.iid == 1)
                                    .unwrap()
                                    .stack(),
                                vec![
                                    "T-EGG92".to_string(),
                                    "T-TAMER".to_string(),
                                    "T-XHTOP".to_string()
                                ]
                            );
                            assert_eq!(
                                e.game().players[0]
                                    .battle
                                    .iter()
                                    .find(|i| i.iid == 2)
                                    .unwrap()
                                    .stack()
                                    .len(),
                                saved + 1
                            );

                            assert_eq!(options, vec!["T-HANDXH".to_string()]);
                            crate::cards::common::resume_with_placement_order(
                                &mut e,
                                Answer::Indices(if accept { vec![0] } else { vec![] }),
                            )
                        }
                        other => panic!("unexpected {other:?}"),
                    };
                }
                assert!(saw_gate);
                assert_eq!(r, StepResult::Idle);
                assert_eq!(
                    e.committed().memory,
                    8 - if accept { 5 - saved as i32 } else { 0 }
                );
                assert_eq!(
                    e.committed().players[0]
                        .hand
                        .iter()
                        .any(|card| card.number() == "T-HANDXH"),
                    !accept
                );
                assert_eq!(
                    e.committed().players[0].battle.len(),
                    if accept { 3 } else { 2 }
                );
            }
        }
    }
}
