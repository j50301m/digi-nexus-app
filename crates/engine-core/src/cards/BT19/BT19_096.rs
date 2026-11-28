//! BT19-096 Hornet Eraser（ホーネットイレイザー） — Option / Green·Black / play cost 8 / [Royal Base]·[LIBERATOR].
//! Effect:
//!   [Main] You may place 1 Digimon card with the [Royal Base] trait from your trash face up as the
//!     bottom security card. Then, delete up to 8 play cost's total worth of your opponent's Digimon.
//!     For each of your face-up security cards, add 2 to this effect's play cost maximum.
//! Inherited: (none)
//! Security: [Security] Activate this card's [Main] effects.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt19_096::DELETE_PICK;
use crate::decision::prompt::catalog::bt19_096::PLACE_PICK;

fn royal_base_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && crate::card_query::catalog::bt19_096::TRAIT_EXACT_1.matches(&d)
}

fn main_effect(ctx: &Ctx) -> RunResult {
    let me = ctx.controller;
    let mut ops: Vec<Op> = Vec::new();
    // 1. Optional place of a [Royal Base] Digimon from trash, face up as the BOTTOM security card.
    let candidates: Vec<(usize, CardId)> = ctx
        .game
        .trash(me)
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(royal_base_digimon))
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if !candidates.is_empty() {
        let opts: Vec<CardId> = candidates.iter().map(|(_, c)| c.clone()).collect();
        if let Some((idx, _)) = ctx
            .pick_from_cards_prompt(opts, 0, 1, &PLACE_PICK)?
            .first()
            .and_then(|&j| candidates.get(j))
            .cloned()
        {
            ops.push(Op::ToSecurityFromTrash {
                player: me,
                index: idx,
                top: false,
                face_up: true,
            });
        }
    }
    if ops.is_empty() {
        return delete_with_current_cap(ctx);
    }
    Ok(Outcome::then_sequence(ops, |ctx, _| {
        delete_with_current_cap(ctx)
    }))
}

fn delete_with_current_cap(ctx: &Ctx) -> RunResult {
    let faceup = ctx.game.security_face_up(ctx.controller).count() as i32;
    let targets = ctx.pick_sum_capped_play_cost_prompt(
        Filter::opponent_digimon(),
        8 + 2 * faceup,
        &DELETE_PICK,
    )?;
    Ok(ops_or_nothing(Simultaneous::Delete { targets }.into_ops()))
}

pub static CARD: CardDef = CardDef {
    number: "BT19-096",
    name: "ホーネットイレイザー",
    card_type: CardType::Option,
    colors: &[Color::Green, Color::Black],
    play_cost: CardNumber::new(8),
    traits: &[crate::TypeTrait::ROYAL_BASE, crate::TypeTrait::LIBERATOR],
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
                "[Security] Activate this card's [Main] effects.",
                "【セキュリティ】このカードの【メイン】効果を発揮する。",
                "【安全區】發揮這張卡片的【主要】效果。",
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
                "[Main] You may place 1 Digimon card with the [Royal Base] trait from your trash face up as the bottom security card. Then, delete up to 8 play cost's total worth of your opponent's Digimon. For each of your face-up security cards, add 2 to this effect's play cost maximum.",
                "【メイン】自分のトラッシュから、特徴に「ローヤルベース」を持つデジモンカード1枚をセキュリティの下に表向きで置ける。その後、登場コスト合計8まで、相手のデジモンを消滅させる。自分の表向きのセキュリティ1枚ごとに、この効果の登場コスト上限+2。",
                "【主要】從我方廢卡區中，可將1張擁有「皇家基地」特徵的數碼寶貝卡正面朝上放置在安全區下面。之後，消滅對方合計在登場消耗值8以內的數碼寶貝。我方安全區每有1張正面朝上的卡片，此效果的登場消耗值上限+2。",
                "【主要】可以从我方的废弃区中，将1张拥有“皇家基地”特征的数码宝贝卡牌正面朝上置于安防区最下方。此后，消灭对方登场费用合计最多为8的数码宝贝。我方每持有1张正面朝上的安防卡牌，此效果的登场费用上限+2。",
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
                run: |ctx| main_effect(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static ROYAL: CardDef = CardDef {
        number: "T-RB",
        name: "Royalmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::ROYAL_BASE],
        ..CardDef::EMPTY
    };
    // Opponent Digimon at various play costs to probe the cap.
    static OPP5: CardDef = CardDef {
        number: "T-O5",
        name: "Oppfivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static OPP10: CardDef = CardDef {
        number: "T-O10",
        name: "Opptenmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(10),
        ..CardDef::EMPTY
    };
    // A Green·Black field Digimon to satisfy the §4-22 colour requirement for USING the option
    // (Green·Black): a multicolour Digimon meets BOTH needs at once (§9-1-1).
    static GREENBLACK: CardDef = CardDef {
        number: "T-GB",
        name: "Greenblackmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green, Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn reg() -> Registry {
        Registry::new(vec![&CARD, &ROYAL, &OPP5, &OPP10, &GREENBLACK])
    }

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Main]: place a [Royal Base] from trash face-up at the security bottom, then the delete cap is
    // 8 + 2×1 (the just-placed face-up sec) = 10 → a 10-cost opponent Digimon is deletable.
    #[test]
    fn main_places_face_up_then_cap_includes_it() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT19-096".into()];
        g.players[0].trash = vec!["T-RB".into()]; // a [Royal Base] Digimon to place
        g.players[0].security = vec![]; // no face-up sec yet
        g.players[0].battle.push(inst(1, &["T-GB"])); // §9-1-1 colour requirement for using the option
        g.players[1].battle.push(inst(11, &["T-O10"])); // cost 10 — needs the +2 from the placed sec
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d");
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // place the Royal Base
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // pick the Royal Base
                DecisionKind::ChooseDigimonSumCapped { .. } => {
                    assert_eq!(
                        e.game().players[0]
                            .security
                            .first()
                            .map(|s| s.card.as_str()),
                        Some(ROYAL.number)
                    );
                    assert!(e.game().players[0].security[0].faceup);
                    assert!(e.game().players[0].trash.is_empty());
                    e.answer_choice(Answer::Iids(vec![11]))
                }
                // Retain each gate in the default pending order.
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        // The Royal Base sits face-up at the security bottom.
        assert_eq!(
            c.players[0].security.first().map(|s| s.card.as_str()),
            Some("T-RB")
        );
        assert!(c.players[0].security[0].faceup, "placed face up");
        // The 10-cost opponent Digimon was deletable (cap 8 + 2×1 = 10).
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "the 10-cost opponent Digimon was deleted"
        );
    }

    // Decline the placement → the cap is 8 (+0) → a 10-cost opponent Digimon is OUT of range, a 5-cost
    // one is in range.
    #[test]
    fn main_decline_place_cap_is_eight() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT19-096".into()];
        g.players[0].trash = vec!["T-RB".into()];
        g.players[0].battle.push(inst(1, &["T-GB"])); // §9-1-1 colour requirement for using the option
        g.players[1].battle.push(inst(11, &["T-O10"])); // cost 10 — out of an 8 cap
        g.players[1].battle.push(inst(12, &["T-O5"])); // cost 5 — within 8
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d");
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)), // decline the place
                DecisionKind::ChooseDigimonSumCapped { options, .. } => {
                    // cap 8 admits only the cost-5 (12); the cost-10 (11) would overflow the cap.
                    let picks: Vec<crate::Iid> = options.into_iter().filter(|&i| i == 12).collect();
                    e.answer_choice(Answer::Iids(picks))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![])),
                // Retain each gate in the default pending order.
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].security.is_empty(),
            "nothing placed (declined)"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 12),
            "the 5-cost Digimon was deleted (within cap 8)"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the 10-cost Digimon survived (over cap 8)"
        );
    }

    #[test]
    fn blocked_placement_keeps_the_original_delete_budget() {
        let reg = reg();
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 50;
        g.no_effect_security_adds_for = Some(0);
        g.players[0].hand = vec![CARD.number.into()];
        g.players[0].trash = vec![ROYAL.number.into()];
        g.players[0].battle.push(inst(1, &[GREENBLACK.number]));
        g.players[1].battle.push(inst(11, &[OPP10.number]));
        g.players[1].battle.push(inst(12, &[OPP5.number]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut saw_delete = false;
        for _ in 0..10 {
            if r != StepResult::AwaitDecision {
                break;
            }
            r = match e.decision().unwrap().kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimonSumCapped {
                    options,
                    values,
                    dp_cap,
                    axis,
                    ..
                } => {
                    saw_delete = true;
                    assert_eq!(dp_cap, 8);
                    assert_eq!(axis, crate::SumAxis::PrintedPlayCost);
                    assert!(options.contains(&12));
                    let over = options.iter().position(|iid| *iid == 11).unwrap();
                    assert_eq!(values[over], 10);
                    assert!(values[over] > dp_cap);
                    let before = serde_json::to_value(e.game()).unwrap();
                    let question = e.decision().unwrap().clone();
                    assert_eq!(
                        e.answer_choice(Answer::Iids(vec![11])),
                        StepResult::AwaitDecision
                    );
                    assert_eq!(e.decision(), Some(&question));
                    assert_eq!(serde_json::to_value(e.game()).unwrap(), before);
                    assert!(e.game().players[0].security.is_empty());
                    assert_eq!(e.game().players[0].trash, vec![ROYAL.number.to_string()]);
                    e.answer_choice(Answer::Iids(vec![12]))
                }
                other => panic!("unexpected question: {other:?}"),
            };
        }
        assert!(saw_delete);
        assert_eq!(r, StepResult::Idle);
        assert_eq!(e.game().players[1].battle.len(), 1);
        assert_eq!(e.game().players[1].battle[0].iid, 11);
        assert!(e.game().players[0].security.is_empty());
    }

    // [Security]: the same [Main] effect runs for the security owner.
    #[test]
    fn security_activates_main() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-O5"])); // p0 attacks; p0 also the delete target side
        g.players[1].security = vec!["BT19-096".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d");
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)), // no Royal Base in trash anyway
                DecisionKind::ChooseDigimonSumCapped { options, .. } => {
                    let picks: Vec<crate::Iid> = options.into_iter().filter(|&i| i == 1).collect();
                    e.answer_choice(Answer::Iids(picks))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![])),
                // Retain each gate in the default pending order.
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        let c = e.committed();
        // The [Security] (p1's) deletes p1's opponent (p0's) attacker — within cap 8 (cost 5).
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the attacker was deleted by the [Security]"
        );
    }
}
