//! EX9-024 Hanimon（ハニモン） — Yellow/Purple Digimon, Lv.3, DP 1000, play cost 3, Rookie, [Puppet]/[LIBERATOR],
//!   Data.
//! Digivolve: Yellow/Purple Lv.2: Cost 1.
//!   PLUS [Special Digivolution Condition] [Digivolve] [Kyaromon]: Cost 0.
//! [Effect]
//!   [On Play] By trashing 1 card in your hand, you may return 1 Digimon card with the [Puppet] trait
//!     from your trash to the hand.
//! [Inherited]
//!   [Opponent's Turn] [Once Per Turn] When one of your opponent's Digimon attacks, by deleting 1 of
//!     your other Digimon, end that attack.
//! [Security] (none)
//! Q&A:
//!   Q4775 — the inherited "by deleting 1 of your other Digimon" is a COST (§15-7): if you can't
//!           delete such a Digimon, the attack is NOT ended.
//!   Q4776 — "end the attack" transitions straight to the end-of-attack timing (no counter / block /
//!           battle / security).
//!   Q4777 — it ends even an effect-immune attacker's attack (a timing change, not targeting).
//!
//! References: §15-15-3, §15-7-5, §4-24.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex9_024::END_COST_PICK;
use crate::decision::prompt::catalog::ex9_024::END_GATE;
use crate::decision::prompt::catalog::ex9_024::RETURN_GATE;
use crate::decision::prompt::catalog::ex9_024::RETURN_PICK;
use crate::decision::prompt::catalog::ex9_024::TRASH_COST_PICK;

/// A [Puppet]-trait Digimon card — the return target.
fn puppet_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && crate::card_query::catalog::ex9_024::TRAIT_EXACT_1.matches(&d)
}

/// `[On Play]`: by trashing 1 hand card, you may return 1 [Puppet]-trait Digimon card from the trash.
const ON_PLAY_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.game.own_hand().is_empty() {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&RETURN_GATE),
        payment: CostPlan::One(CostPart::TrashHand {
            accept: |_, _| true,
            count: CostCardCount::Exact(1),
            auto_single: false,
            prompt: &TRASH_COST_PICK,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            let p = ctx.controller;

            // Q3663: the card the cost just trashed is in the trash now, so the candidates are
            // simply the trash as it stands.
            let cands: Vec<(usize, CardId)> = ctx
                .game
                .trash(p)
                .iter()
                .enumerate()
                .filter(|(_, c)| ctx.registry.get(c).is_some_and(puppet_digimon))
                .map(|(i, c)| (i, c.clone()))
                .collect();
            if cands.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let labels: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
            let Some(index) = ctx
                .pick_from_cards_prompt(labels, 0, 1, &RETURN_PICK)?
                .first()
                .and_then(|&sel| cands.get(sel))
                .map(|(i, _)| *i)
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::MoveToHand {
                player: p,
                zone: CardZone::Trash,
                indices: vec![index],
            }]))
        }),
    }),
};

/// Inherited `[Opponent's Turn][Once Per Turn]`: when an opponent's Digimon attacks, by deleting 1
/// of your OTHER Digimon, end the attack.
const INHERITED_END_ATTACK_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&END_GATE),
    payment: CostPlan::One(CostPart::DeleteField {
        may_decline: false,
        read: None,
        candidates: |ctx| {
            let Some(me) = ctx.self_iid.clone() else {
                return Vec::new();
            };
            // §15-7 cost candidates: your OTHER Digimon. No payable cost → the "by" fails (Q4775).
            let cost_cands = ctx.all_digimons(Filter::your_digimon().exclude(Some(me)));
            if cost_cands.is_empty() {
                return Vec::new();
            }
            cost_cands
        },
        prompt: &END_COST_PICK,
    }),
    benefit: &EffectStage::Process(|_ctx, _| Ok(Outcome::Sequence(vec![Op::EndTheAttack]))),
});

pub static CARD: CardDef = CardDef {
    number: "EX9-024",
    name: "ハニモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Purple],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        // §4-24: the printed Yellow/Purple Lv.2 line = two single-colour OR lines.
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Kyaromon]: Cost 0.
        DigivolveReq {
            name_exact: Some("キャロモン"),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::PUPPET, crate::TypeTrait::LIBERATOR],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Opponent's Turn] [Once Per Turn]",
                "【相手のターン】[ターンに1回]",
                "【對方回合】［每回合1次］",
                "【对方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Opponent's Turn] [Once Per Turn] When one of your opponent's Digimon attacks, by deleting 1 of your other Digimon, end that attack.",
                "【相手のターン】[ターンに1回]相手のデジモンがアタックしたとき、他の自分のデジモン1体を消滅させることで、そのアタックを終了する。",
                "【對方回合】［每回合1次］對方的數碼寶貝攻擊時，消滅我方1隻其他的數碼寶貝，並使該攻擊結束。",
                "【对方的回合】[每回合1次]当对方的数码宝贝进行攻击时，可消灭我方的另1只数码宝贝，并结束该次攻击。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] By trashing 1 card in your hand, you may return 1 Digimon card with the [Puppet] trait from your trash to the hand.",
                "【登場時】自分の手札1枚を破棄することで、自分のトラッシュから、特徴に「パペット型」を持つデジモンカード1枚を手札に戻せる。",
                "【登場時】廢除我方手牌1張，從我方廢卡區中，可將1張擁有「玩偶型」特徵的數碼寶貝卡放回手牌。",
                "【登场时】可丢弃我方的1张手牌，并可以从我方的废弃区中，将1张拥有“玩偶型”特征的数码宝贝卡牌放回到手牌中。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_PLAY_STAGES,
            },
        ),
        Effect::staged(
            When::WhenOpponentAttacks,
            StagedEffectBox {
                turn: TurnScope::OpponentTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                stages: &INHERITED_END_ATTACK_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Puppet]-trait Digimon (return target).
    static PUP: CardDef = CardDef {
        number: "T-PUP",
        name: "ピノッキモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::PUPPET],
        ..CardDef::EMPTY
    };
    // A non-[Puppet] card (never a return target).
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A Lv.3 top so Hanimon's INHERITED [Opponent's Turn] is live (under-card).
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OTHER: CardDef = CardDef {
        number: "T-OTH",
        name: "Othermon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP4: CardDef = CardDef {
        number: "T-O4",
        name: "Oppfour",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static SEC: CardDef = CardDef {
        number: "T-SEC",
        name: "Securitymon",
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

    // [On Play]: trash 1 hand card (cost) → return 1 [Puppet] Digimon from trash to hand.
    #[test]
    fn on_play_trashes_hand_returns_puppet() {
        let reg = Registry::new(vec![&CARD, &PUP, &PLAIN]);
        // gate yes → trash hand[0] (the plain card) → return trash[0] (the [Puppet]).
        let answers = [
            Answer::Optional(Some(Box::new(Answer::Indices(vec![0])))),
            Answer::Indices(vec![0]),
        ];
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX9-024"]));
        g.players[0].hand = vec!["T-PLAIN".into()];
        g.players[0].trash = vec!["T-PUP".into()];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX9-024".into()),
            0,
            crate::LiveEvent::InvokedOnPlay { iid: 1 },
            When::OnPlay,
            None,
            None,
            None,
            &answers,
            0,
        ))
        .test_activation();
        let ops = common::flatten_paid(&ctx, CARD.effects[0].test_run(&ctx).expect("no pause"));
        assert!(
            ops.iter()
                .any(|o| matches!(o, crate::OpData::TrashFromHand { player: 0, .. })),
            "trashes the hand card (cost), got {ops:?}"
        );
        assert!(
            ops.iter().any(|o| matches!(
                o,
                crate::OpData::MoveToHand {
                    zone: CardZone::Trash,
                    ..
                }
            )),
            "returns the [Puppet] Digimon from trash, got {ops:?}"
        );
    }

    // effect[0] `[On Play]` end-to-end through the Engine: playing Hanimon pays the hand-trash cost
    // and swaps the [Puppet] Digimon out of the trash and back into the hand.
    #[test]
    fn on_play_end_to_end_swaps_hand_for_trash_puppet() {
        let reg = Registry::new(vec![&CARD, &PUP, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["EX9-024".into(), "T-PLAIN".into()];
        g.players[0].trash = vec!["T-PUP".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[
                Answer::Optional(Some(Box::new(Answer::Indices(vec![0])))), // trash the remaining hand card (cost)
                Answer::Indices(vec![0]), // return the [Puppet] Digimon
            ],
        );
        let c = e.committed();
        assert_eq!(
            c.players[0].hand,
            vec!["T-PUP".to_string()],
            "the [Puppet] Digimon came back in place of the trashed card"
        );
        assert_eq!(
            c.players[0].trash,
            vec!["T-PLAIN".to_string()],
            "…and the cost card is what is left in the trash"
        );
        assert_eq!(c.memory, 5 - 3, "the printed play cost was paid");
    }

    #[test]
    fn declining_the_return_keeps_the_hand_trash_cost() {
        let reg = Registry::new(vec![&CARD, &PUP, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.memory = 5;
        g.players[0].hand = vec!["EX9-024".into(), "T-PLAIN".into()];
        g.players[0].trash = vec!["T-PUP".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[
                Answer::Optional(Some(Box::new(Answer::Indices(vec![0])))),
                Answer::Indices(vec![]),
            ],
        );
        assert!(
            e.committed().players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-PLAIN".to_string())
        );
        assert!(
            e.committed().players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-PUP".to_string())
        );
    }

    // §15-7-5: an empty [Puppet] pool in the trash does not hide the gate — the hand-trash cost is
    // payable, so the offer stands; accepting it really trashes the hand card and returns nothing.
    #[test]
    fn the_gate_is_offered_with_no_puppet_in_trash() {
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let answers = [Answer::Optional(Some(Box::new(Answer::Indices(vec![0]))))];
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX9-024"]));
        g.players[0].hand = vec!["T-PLAIN".into()];
        g.players[0].trash = vec!["T-PLAIN".into()]; // non-[Puppet] trash
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX9-024".into()),
            0,
            crate::LiveEvent::InvokedOnPlay { iid: 1 },
            When::OnPlay,
            None,
            None,
            None,
            &answers,
            0,
        ))
        .test_activation();
        let ops = flatten_paid(&ctx, CARD.effects[0].test_run(&ctx).expect("no pause"));
        assert!(
            ops.iter()
                .any(|o| matches!(o, crate::OpData::TrashFromHand { .. })),
            "the cost is paid even with nothing to return, got {ops:?}"
        );
        assert!(
            !ops.iter()
                .any(|o| matches!(o, crate::OpData::MoveToHand { .. })),
            "…and nothing comes back, got {ops:?}"
        );
    }

    // Inherited [Opponent's Turn]: by deleting 1 of your OTHER Digimon, end the opponent's attack.
    // A ＜Evade＞ Digimon: its owner may suspend it instead of letting it be deleted (§16-22).
    static EVADER: CardDef = CardDef {
        number: "T-EVA",
        name: "Evademon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        properties: &[Property::Evade],
        ..CardDef::EMPTY
    };

    // §15-7-2 (Q4775): the sacrifice evades ⇒ the "by deleting 1 of your other Digimon"
    // cost was not executed ⇒ the attack is NOT ended and the security check happens as usual.
    #[test]
    fn an_evaded_sacrifice_does_not_end_the_attack() {
        let reg = Registry::new(vec![&CARD, &TOP, &EVADER, &OPP4, &SEC]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn — p1 attacks
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX9-024", "T-TOP"]));
        g.players[0].battle.push(inst(2, &["T-EVA"]));
        g.players[0].security = vec!["T-SEC".into(), "T-SEC".into()];
        g.players[1].battle.push(inst(10, &["T-O4"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                // The activation gate, then the ＜Evade＞ offer — both yes.
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(guard < 20, "decision loop did not settle");
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.iid == 2 && i.suspended),
            "the sacrifice evaded (suspended, still on the field)"
        );
        assert_eq!(
            c.players[0].security.len(),
            1,
            "§15-7-2: the cost was not executed ⇒ the attack was NOT ended (one security checked)"
        );
    }

    #[test]
    fn inherited_ends_attack_by_deleting_other() {
        let reg = Registry::new(vec![&CARD, &TOP, &OTHER, &OPP4, &SEC]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn — p1 attacks
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 0;
        g.next_iid = 30;
        // p0's Hanimon under a Lv.4 top → inherited [Opponent's Turn] live.
        g.players[0].battle.push(inst(1, &["EX9-024", "T-TOP"]));
        g.players[0].battle.push(inst(2, &["T-OTH"])); // the OTHER Digimon (cost)
        g.players[0].security = vec!["T-SEC".into(), "T-SEC".into()];
        g.players[1].battle.push(inst(10, &["T-O4"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(
                        options,
                        vec![2],
                        "only the OTHER friendly Digimon is a cost target"
                    );
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the other Digimon deleted (cost)"
        );
        assert_eq!(
            c.players[0].security.len(),
            2,
            "the attack was ended before the security check"
        );
    }
}
