//! BT14-098 DCD Bomb（DCDボム） — Option / Black / play 4
//! [Effect]
//!   [Main] ＜De-Digivolve 1＞ 1 of your opponent's Digimon. Then, by returning 3 cards with the
//!     [D-Brigade] or [DigiPolice] trait from your trash to the top of the deck, delete up to 6 play
//!     cost's total worth of your opponent's Digimon.
//! [Inherited] (none)
//! [Security] Activate this card's [Main] effect.
//! Q&A: Q2483 the "by returning 3 … from your trash to the top of the deck" cost can be paid even if
//!   your opponent has no Digimon (the return-cost is mandatory once you commit; the delete step then
//!   no-ops on no target). The cost needs ≥3 [D-Brigade]/[DigiPolice] cards in the trash. Delete uses
//!   the PRINTED play-cost sum cap of 6 (`pick_sum_capped_play_cost`).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt14_098::DEDIGIV_PICK;
use crate::decision::prompt::catalog::bt14_098::DELETE_PICK;
use crate::decision::prompt::catalog::bt14_098::RETURN_GATE;
use crate::decision::prompt::catalog::bt14_098::RETURN_PICK;

/// A card with the [D-Brigade] or [DigiPolice] trait (the return-cost candidate).
fn d_brigade_or_digipolice(d: LiveCard<'_>) -> bool {
    crate::card_query::catalog::bt14_098::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::bt14_098::TRAIT_EXACT_2.matches(&d)
}

static MAIN_DEDIGIVOLVE_THEN_DELETE_STAGES: EffectStage = EffectStage::Then {
    run: |ctx, _| {
        let mut ops: Vec<Op> = Vec::new();
        // "＜De-Digivolve 1＞ 1 of your opponent's Digimon." (mandatory when a target exists)
        if let Some(target) =
            ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEDIGIV_PICK)?
        {
            ops.push(Op::DeDigivolve {
                iid: target,
                max: 1,
            });
        }

        Ok(ops)
    },
    next: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&RETURN_GATE),
        payment: CostPlan::One(CostPart::ReturnTrashToDeck {
            opponent: false,
            accept: d_brigade_or_digipolice,
            count: CostCardCount::Exact(3),
            auto_all: false,
            prompt: &RETURN_PICK,
            position: CostPlacementPosition::Top,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            // The §15-7 benefit: delete ≤6 play-cost worth of opponent Digimon (Q2483: no target → none).
            Ok(ops_or_nothing(
                Simultaneous::Delete {
                    targets: ctx.pick_sum_capped_play_cost_prompt(
                        Filter::opponent_digimon(),
                        6,
                        &DELETE_PICK,
                    )?,
                }
                .into_ops(),
            ))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT14-098",
    name: "DCDボム",
    card_type: CardType::Option,
    colors: &[Color::Black],
    traits: &[crate::TypeTrait::D_BRIGADE],
    play_cost: CardNumber::new(4),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-main",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Activate this card's [Main] effect.",
                "【セキュリティ】このカードの【メイン】効果を発揮する。",
                "【安全區】發揮此張卡片的【主要】效果。",
                "【安防】发动此卡牌的【主要】效果。",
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
                "[Main] ＜De-Digivolve 1＞ 1 of your opponent's Digimon. Then, by returning 3 cards with the [D-Brigade] or [DigiPolice] trait from your trash to the top of the deck, delete up to 6 play cost's total worth of your opponent's Digimon.",
                "【メイン】相手のデジモン1体を≪退化1≫。その後、自分のトラッシュから、特徴に「D-ブリガード」/「デジ対」を持つカード3枚をデッキの上に戻すことで、登場コスト合計6まで、相手のデジモンを消滅させる。",
                "【主要】將對方1隻數碼寶貝《退化1》。之後，從我方廢卡區中，將3張擁有「D-旅團」/「數對」特徵的卡片放回卡組上面，並消滅對方合計在登場消耗值6以內的數碼寶貝。",
                "【主要】将对方的1只数码宝贝《退化1》。此后，可从我方的废弃区中，将3张拥有“D-旅团”/“数码部队”特征的卡牌放回到卡组最上方，并消灭对方登场费用合计最多为6的数码宝贝。",
            ),
        },
    ],
    effects: &[
        Effect::staged_option_use(StagedProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            stages: &MAIN_DEDIGIVOLVE_THEN_DELETE_STAGES,
        }),
        Effect::staged(
            When::Security,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                stages: &MAIN_DEDIGIVOLVE_THEN_DELETE_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BLK: CardDef = CardDef {
        number: "T-BLK",
        name: "Blackmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static BRIGADE: CardDef = CardDef {
        number: "T-BRG",
        name: "Brigademon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::D_BRIGADE],
        ..CardDef::EMPTY
    };
    static UNDER: CardDef = CardDef {
        number: "T-UND",
        name: "Undermon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FOE3: CardDef = CardDef {
        number: "T-FOE3",
        name: "Foe3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Main]: De-Digivolve a 2-card opp stack, then return 3 D-Brigade and delete a ≤6-cost opp.
    #[test]
    fn main_dedigivolves_then_returns_and_deletes() {
        let reg = Registry::new(vec![&CARD, &BLK, &BRIGADE, &UNDER, &FOE3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-BLK"])); // black §4-22 colour
        g.players[0].hand = vec!["BT14-098".into()];
        g.players[0].trash = vec!["T-BRG".into(), "T-BRG".into(), "T-BRG".into()]; // 3 D-Brigade
        // a Lv.4 opp with a Lv.3 under-card (De-Digivolve 1 peels the top).
        g.players[1].battle.push(inst(10, &["T-UND", "T-FOE3"]));
        // a 3-cost opp to delete.
        g.players[1].battle.push(inst(11, &["T-FOE3"]));
        let deck_before = g.players[0].deck.len();
        let mut e = Engine::new(g, &reg);
        let mut r = crate::cards::common::act_with_placement_order(
            &mut e,
            Action::UseOption {
                player: 0,
                hand_idx: 0,
            },
        );
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => {
                    // De-Digivolve target. both opponents are offered — iid 11
                    // has no digivolution cards, so naming it would waste the effect (the
                    // engine marks that, it no longer hides it) — so name the one the
                    // assertions below are about.
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Iids(vec![10]),
                    )
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(true))
                }
                DecisionKind::ChooseCards { .. } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices(vec![0, 1, 2]),
                    )
                } // return 3
                DecisionKind::ChooseDigimonSumCapped { .. } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Iids(vec![11]),
                    )
                } // delete the 3-cost
                DecisionKind::ChoosePendingEffect { options } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Number(options.len() as i32),
                    )
                }
                _ => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Iids(vec![]))
                }
            };
        }
        let c = e.committed();
        // De-Digivolve peeled iid 10's top (back to its 1-card Lv.3 base).
        assert_eq!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .map(|i| i.stack().len()),
            Some(1),
            "De-Digivolve 1 peeled the top"
        );
        // 3 D-Brigade returned to deck top (deck grew by 3, trash emptied of them).
        assert_eq!(
            c.players[0].deck.len(),
            deck_before + 3,
            "3 cards returned to the deck top"
        );
        // the 3-cost opp deleted.
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "the ≤6-cost opp deleted"
        );
    }

    // [Main]: not enough [D-Brigade]/[DigiPolice] in trash → only the De-Digivolve happens.
    #[test]
    fn main_no_return_cost_only_dedigivolves() {
        let reg = Registry::new(vec![&CARD, &BLK, &UNDER, &FOE3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-BLK"]));
        g.players[0].hand = vec!["BT14-098".into()];
        g.players[0].trash = vec!["T-UND".into()]; // no D-Brigade
        g.players[1].battle.push(inst(10, &["T-UND", "T-FOE3"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .map(|i| i.stack().len()),
            Some(1),
            "only the De-Digivolve happened (no return cost available)"
        );
    }

    static ATTACKER: CardDef = CardDef {
        number: "T-ATK98",
        name: "Attackmon98",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    // [Security]: activate the [Main] effect — De-Digivolve an opponent Digimon (no return cost).
    #[test]
    fn security_activates_main_dedigivolve() {
        let reg = Registry::new(vec![&CARD, &ATTACKER, &UNDER, &FOE3]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, &["T-ATK98"]));
        g.players[1].battle.push(inst(10, &["T-UND", "T-FOE3"]));
        g.players[0].security = vec!["BT14-098".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .map(|i| i.stack().len()),
            Some(1),
            "the [Security] activation De-Digivolved the opponent Digimon"
        );
    }
}
