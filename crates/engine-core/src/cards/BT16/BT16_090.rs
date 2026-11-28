//! BT16-090 Lui Ohwada.
//! tamer; white; play cost 4; level none; DP none.
//! Form: none. Attribute: none.
//! Digivolve:
//! None.
//! Effect:
//! [Start of Your Turn] If you have 2 or less memory, set it to 3. [Main] [Once Per Turn] By deleting 1 of your [Ukkomon] and trashing 1 of your Digimon in the breeding area, you may play 1 [BigUkkomon] from your hand to an empty space in your breeding area for a play cost of 3.
//! Inherited:
//! None.
//! Security:
//! [Security] Play this card without paying the cost.

use crate::card_query::catalog::bt16_090 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt16_090::BREEDING_PICK;
use crate::decision::prompt::catalog::bt16_090::MAIN_GATE;
use crate::decision::prompt::catalog::bt16_090::PLAY_GATE;
use crate::decision::prompt::catalog::bt16_090::UKKOMON_PICK;

fn start_of_turn(ctx: &Ctx) -> RunResult {
    if ctx.memory_for(ctx.controller) > 2 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::SetMemory {
        player: ctx.controller,
        value: 3,
    }]))
}

/// §15-8-4-4-1: the two-part cost must be performable to declare — an [Ukkomon] to delete AND a
/// breeding Digimon to trash (Q2685: both).
fn can_pay_both_halves(ctx: &Ctx) -> bool {
    let has_ukkomon = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .any(|iid| ctx.matches_name(&iid, &query::NAME_EXACT_1));
    has_ukkomon && ctx.game.breeding(ctx.controller).next().is_some()
}

static MAIN_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&MAIN_GATE),
    payment: CostPlan::Prepared(IndependentCosts::new(
        CostStep::delete_field(
            |ctx| {
                ctx.all_digimons(Filter::your_digimon())
                    .into_iter()
                    .filter(|iid| ctx.matches_name(iid, &query::NAME_EXACT_1))
                    .collect()
            },
            &UKKOMON_PICK,
        ),
        CostStep::trash_breeding(&BREEDING_PICK),
    )),
    benefit: &EffectStage::Process(|ctx, _| {
        let p = ctx.controller;
        let mut ops: Vec<Op> = Vec::new();
        // Q2686: even after paying both costs the play is "you may" — a second labeled yes/no.
        // Only offered when a [BigUkkomon] is in hand (otherwise the costs stay paid, no play).
        let bigukko_in_hand: Vec<usize> = ctx
            .game
            .own_hand()
            .iter()
            .enumerate()
            .filter(|(_, c)| {
                ctx.registry.get(c).is_some_and(|d| {
                    d.printed_card_type() == CardType::Digimon && query::NAME_EXACT_2.matches(&d)
                })
            })
            .map(|(i, _)| i)
            .collect();
        if !bigukko_in_hand.is_empty() {
            let opts: Vec<CardId> = bigukko_in_hand
                .iter()
                .filter_map(|&i| ctx.game.own_hand().get(i).cloned())
                .collect();
            if let Some(&pos) = ctx
                .for_play(
                    p,
                    CardZone::Hand,
                    ctx.pick_from_cards_prompt(opts, 0, 1, &PLAY_GATE),
                )?
                .first()
                && let Some(&hand_index) = bigukko_in_hand.get(pos)
            {
                ops.push(Op::PlayHandCardToBreeding {
                    player: p,
                    hand_index,
                    payment: Payment::Specified(3),
                });
            }
        }
        Ok(Outcome::Sequence(ops))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "BT16-090",
    name: "大和田ルイ",
    card_type: CardType::Tamer,
    colors: &[Color::White],
    play_cost: CardNumber::new(4),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-play",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Play this card without paying the cost.",
                "【セキュリティ】このカードをコストを支払わずに登場させる。",
                "【安全區】不需耗費消耗值即可登場。",
                "【安防】不支付费用登场此卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Turn]",
                "【自分のターン開始時】",
                "【我方回合開始時】",
                "【我方的回合开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Turn] If you have 2 or less memory, set it to 3.",
                "【自分のターン開始時】メモリーが2以下なら、3にする。",
                "【我方回合開始時】記憶體在2以下時，會變成3。",
                "【我方的回合开始时】若内存值不多于2，则将内存值变为3。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main] [Once Per Turn]",
                "【メイン】[ターンに1回]",
                "【主要】［每回合1次］",
                "【主要】[每回合1次]",
            )),
            text: PromptText::new(
                "[Main] [Once Per Turn] By deleting 1 of your [Ukkomon] and trashing 1 of your Digimon in the breeding area, you may play 1 [BigUkkomon] from your hand to an empty space in your breeding area for a play cost of 3.",
                "【メイン】[ターンに1回]自分の「ウッコモン」1体を消滅させ、育成エリアの自分のデジモン1体を破棄することで、自分の手札から、「ビッグウッコモン」1枚を、空いている自分の育成エリアに登場コスト3で登場できる。",
                "【主要】［每回合1次］消滅我方1隻「烏科獸」，廢除我方1隻育成區的數碼寶貝，從我方手牌中，1張「大烏科獸」，耗費登場消耗值3即可在我方育成區空位登場。",
                "【主要】[每回合1次]可消灭我方的1只“乌科兽”，然后丢弃我方养成区中的1只数码宝贝，并可以从我方的手牌中，以登场费用3将1张“巨乌科兽”登场到我方空闲的养成区中。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::StartOf(Phase::Unsuspend),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| start_of_turn(ctx),
            },
        ),
        Effect::staged(
            When::Main,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: Some(EffectCondition::AtActivation(can_pay_both_halves)),
                stages: &MAIN_STAGES,
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::PlayThisSecurityCard])),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static UKKOMON: CardDef = CardDef {
        number: "T-UKKO",
        name: "ウッコモン",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static BIGUKKO: CardDef = CardDef {
        number: "T-BIGU",
        name: "ビッグウッコモン",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    // A breeding-area Digi-Egg (Lv.2 / no level printed as egg) — a legal trash target (Q2684).
    static EGG: CardDef = CardDef {
        number: "T-EGG",
        name: "Eggmon",
        card_type: CardType::DigiEgg,
        colors: &[Color::White],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    // [Start of Your Turn]: ≤2 memory → set to 3.
    #[test]
    fn start_of_turn_sets_memory_to_three() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Unsuspend;
        g.turn_count = 3;
        g.memory = 1;
        g.players[0].battle.push(inst(1, "BT16-090"));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(e.committed().memory, 3, "memory set to 3");
    }

    // [Start of Your Turn] negative: 4 memory (> 2) → unchanged.
    #[test]
    fn start_of_turn_no_change_above_two() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Unsuspend;
        g.turn_count = 3;
        g.memory = 4;
        g.players[0].battle.push(inst(1, "BT16-090"));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(e.committed().memory, 4, "memory unchanged above 2");
    }

    // [Main]: delete an [Ukkomon] + trash the breeding egg → play [BigUkkomon] into breeding for 3.
    // An ＜Evade＞ [Ukkomon]: its owner may suspend it instead of letting it be deleted (§16-22).
    static EVADE_UKKOMON: CardDef = CardDef {
        number: "T-EUKK",
        name: "ウッコモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        properties: &[Property::Evade],
        ..CardDef::EMPTY
    };

    // §15-7-2 / §15-7-3: the [Ukkomon] evades ⇒ only ONE of the two costs went through ⇒
    // the "by" condition is unmet ⇒ NO [BigUkkomon] play (the breeding trash still happened — a
    // cost op that resolved is not undone; it is the BENEFIT that is withheld).
    #[test]
    fn an_evaded_ukkomon_withholds_the_bigukkomon_play() {
        let reg = Registry::new(vec![&CARD, &EVADE_UKKOMON, &BIGUKKO, &EGG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, "BT16-090"));
        g.players[0].battle.push(inst(2, "T-EUKK"));
        g.players[0].breeding.push(inst(3, "T-EGG"));
        g.players[0].hand = vec!["T-BIGU".into()];
        let before = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("d");
            r = match d.kind.selection_kind().clone() {
                // The activation gate, then the ＜Evade＞ offer — both yes.
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseMaterials { .. } => {
                    e.answer_choice(Answer::Indices(vec![0, 1]))
                }
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options))
                }
                DecisionKind::ChooseCards { .. } => {
                    panic!("no [BigUkkomon] pick may be asked when a cost went unpaid")
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(guard < 30, "decision loop did not settle");
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.iid == 2 && i.suspended),
            "the [Ukkomon] evaded (suspended, still on the field)"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-BIGU".to_string()),
            "§15-7-3: the cost was not performed in full ⇒ no play"
        );
        assert_eq!(c.memory, before, "no play ⇒ no play cost paid");
    }

    #[test]
    fn main_plays_bigukkomon_into_breeding_for_three() {
        let reg = Registry::new(vec![&CARD, &UKKOMON, &BIGUKKO, &EGG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, "BT16-090")); // the Tamer (activated via ActivateMain)
        g.players[0].battle.push(inst(2, "T-UKKO")); // the [Ukkomon] to delete (cost)
        g.players[0].breeding.push(inst(3, "T-EGG")); // the breeding egg to trash (cost)
        g.players[0].hand = vec!["T-BIGU".into()]; // [BigUkkomon] to play
        let before = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("d");
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                // The engine still prompts a forced single, so answer with the offered iid.
                DecisionKind::ChooseMaterials { .. } => {
                    e.answer_choice(Answer::Indices(vec![0, 1]))
                }
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // The [Ukkomon] was deleted, the egg was trashed, the [BigUkkomon] is in breeding.
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the [Ukkomon] was deleted (cost)"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-EGG"),
            "the breeding egg was trashed (cost)"
        );
        assert!(
            c.players[0]
                .breeding
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-BIGU")),
            "the [BigUkkomon] was played into the breeding area"
        );
        assert_eq!(c.memory, before - 3, "paid the play cost of 3");
    }

    // [Main] Q2685: with NO [Ukkomon] in battle, the box can't pay both costs → no offer.
    #[test]
    fn main_no_offer_without_ukkomon() {
        let reg = Registry::new(vec![&CARD, &BIGUKKO, &EGG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, "BT16-090"));
        g.players[0].breeding.push(inst(3, "T-EGG")); // breeding occupant present
        g.players[0].hand = vec!["T-BIGU".into()];
        let mut e = Engine::new(g, &reg);
        // No [Ukkomon] → main_play_bigukkomon returns Nothing immediately (no decision).
        let r = e.act(Action::ActivateMain { iid: 1 });
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].breeding.iter().any(|i| i.iid == 3),
            "the egg stayed (no cost paid)"
        );
        assert!(
            !c.players[0]
                .breeding
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-BIGU"))
        );
    }

    // [Main] Q2686: pay both costs but DECLINE the play — the egg + [Ukkomon] are gone, BigUkkomon stays.
    #[test]
    fn main_pays_costs_but_declines_play() {
        let reg = Registry::new(vec![&CARD, &UKKOMON, &BIGUKKO, &EGG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, "BT16-090"));
        g.players[0].battle.push(inst(2, "T-UKKO"));
        g.players[0].breeding.push(inst(3, "T-EGG"));
        g.players[0].hand = vec!["T-BIGU".into()];
        let before = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        // First YesNo (the whole-box gate) = yes; the second YesNo (the play) = no.
        let mut yesno_seen = 0;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("d");
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    yesno_seen += 1;
                    e.answer_choice(Answer::Bool(yesno_seen == 1)) // yes to box gate, no to play gate
                }
                DecisionKind::ChooseMaterials { .. } => {
                    e.answer_choice(Answer::Indices(vec![0, 1]))
                }
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options))
                }
                DecisionKind::ChooseCards { min, .. } => {
                    e.answer_choice(Answer::Indices(if min == 0 { vec![] } else { vec![0] }))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the [Ukkomon] was deleted (cost paid)"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-EGG"),
            "the egg was trashed (cost paid)"
        );
        assert!(
            !c.players[0]
                .breeding
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-BIGU")),
            "the play was declined → no [BigUkkomon] in breeding"
        );
        assert_eq!(c.memory, before, "no play cost paid (play declined)");
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-BIGU"),
            "the [BigUkkomon] stayed in hand"
        );
    }

    #[test]
    fn security_plays_the_tamer_free() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, "T-FILL"));
        g.players[0].security = vec!["BT16-090".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT16-090")),
            "the Tamer was played from security for free"
        );
    }

    // §15-8-4-4-1: the two-part cost must be performable to declare — with a breeding occupant
    // but no [Ukkomon] the board does not offer the [Main] at all.
    #[test]
    fn main_not_declarable_without_an_ukkomon_to_delete() {
        let reg = Registry::new(vec![&CARD, &UKKOMON, &BIGUKKO, &EGG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, "BT16-090"));
        g.players[0].breeding.push(inst(3, "T-EGG"));
        g.players[0].hand = vec!["T-BIGU".into()];
        assert!(
            !crate::legal_actions(&g, &reg)
                .expect("board query settles")
                .iter()
                .any(|a| matches!(a, Action::ActivateMain { iid: 1 })),
            "no [Ukkomon] → the cost cannot be performed"
        );
        g.players[0].battle.push(inst(2, "T-UKKO"));
        assert!(
            crate::legal_actions(&g, &reg)
                .expect("board query settles")
                .iter()
                .any(|a| matches!(a, Action::ActivateMain { iid: 1 })),
            "with one, it can"
        );
    }
}
