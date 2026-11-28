//! BT15-100 Seventh Lightning（セブンス・ライトニング） — Option / Purple / play 7 / [Seven Great Demon Lords]
//! [Effect]
//!   [Trash] [All Turns] When one of your Digimon digivolves into [Leviamon (X Antibody)], by
//!     returning this card to the bottom of the deck, delete 1 of your opponent's level 4 and 1 of
//!     their level 6 Digimon.
//!   [Main] By trashing 1 card in your hand, delete 1 of your opponent's level 4 and 1 of their level 6
//!     Digimon.
//! [Inherited] (none)
//! [Security] Activate this card's [Main] effect.
//!
//! References: Q2597, Q5530, Q5531, §15-7, §15-7-4.

use crate::card_query::catalog::bt15_100 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt15_100::DELETE_LV4;
use crate::decision::prompt::catalog::bt15_100::DELETE_LV6;
use crate::decision::prompt::catalog::bt15_100::MAIN_GATE;
use crate::decision::prompt::catalog::bt15_100::TRASH_GATE;
use crate::decision::prompt::catalog::bt15_100::TRASH_HAND_PICK;

/// "delete 1 opp Lv.4 AND 1 opp Lv.6" — each is its own pick, mandatory when a target exists (Q2597:
/// delete as many as possible). Returns the (0–2) delete ops. The two picks are independent targets;
/// the SAME Digimon can't be both (its level is one number), so no cross-pick collision.
fn delete_lv4_lv6(ctx: &Ctx) -> Result<Vec<Op>, NeedDecision> {
    let mut ops: Vec<Op> = Vec::new();
    if let Some(t4) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().min_level(4).max_level(4),
        false,
        &DELETE_LV4,
    )? {
        ops.push(Op::Delete { iid: t4 });
    }
    if let Some(t6) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().min_level(6).max_level(6),
        false,
        &DELETE_LV6,
    )? {
        ops.push(Op::Delete { iid: t6 });
    }
    Ok(ops)
}

static MAIN_BODY_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let hand_len = ctx.game.own_hand().len();
        if hand_len == 0 {
            return false;
        }

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&MAIN_GATE),
        payment: CostPlan::One(CostPart::TrashHand {
            accept: |_, _| true,
            count: CostCardCount::Exact(1),
            auto_single: false,
            prompt: &TRASH_HAND_PICK,
        }),
        benefit: &EffectStage::Process(|ctx, _| Ok(ops_or_nothing(delete_lv4_lv6(ctx)?))),
    }),
};

/// `{Trash}[All Turns]` reactor: a controller's Digimon digivolves into [Leviamon (X Antibody)].
const TRASH_REACTOR_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Event::Digivolved { iid, .. } = ctx.event.clone() else {
            return false;
        };
        // "one of YOUR Digimon digivolves INTO [Leviamon (X Antibody)]" — the digivolving instance is
        // controller-owned and its NEW top is that named card (alias-aware).
        let into_leviamon_x = ctx
            .game
            .battle(ctx.controller)
            .find(|i| i.iid() == iid)
            .and_then(|i| top_card_def(ctx.game, ctx.registry, i.iid()))
            .is_some_and(|d| d.matches_name(&query::NAME_EXACT_1));
        if !into_leviamon_x {
            return false;
        }
        // Confirm THIS copy is still in the controller's trash (Q5530 — it acts from the trash).
        let Some(_idx) = ctx.source_trash_index() else {
            return false;
        };
        // §15-7-4: paying the cost is the player's choice, so the gate is the run's first question.

        // Cost: return THIS card to the deck bottom; then delete 1 opp Lv.4 + 1 opp Lv.6.
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&TRASH_GATE),
        payment: CostPlan::One(CostPart::ReturnThisTrashToDeck { bottom: true }),
        benefit: &EffectStage::Process(|ctx, _| Ok(ops_or_nothing(delete_lv4_lv6(ctx)?))),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT15-100",
    name: "セブンス・ライトニング",
    card_type: CardType::Option,
    colors: &[Color::Purple],
    play_cost: CardNumber::new(7),
    traits: &[crate::TypeTrait::SEVEN_GREAT_DEMON_LORDS],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-main",
            registrations: &[2],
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
                "[Main] By trashing 1 card in your hand, delete 1 of your opponent's level 4 and 1 of their level 6 Digimon.",
                "【メイン】自分の手札を1枚破棄することで、Lv.4とLv.6の相手のデジモン1体ずつを消滅させる。",
                "【主要】廢除我方手牌1張，並消滅對方Lv.4和Lv.6的數碼寶貝各1隻。",
                "【主要】可丢弃我方的1张手牌，并消灭对方1只Lv.4的数码宝贝和1只Lv.6的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Trash] [All Turns]",
                "［トラッシュ］【お互いのターン】",
                "［廢卡區］【雙方回合】",
                "[废弃区]【双方的回合】",
            )),
            text: PromptText::new(
                "[Trash] [All Turns] When one of your Digimon digivolves into [Leviamon (X Antibody)], by returning this card to the bottom of the deck, delete 1 of your opponent's level 4 and 1 of their level 6 Digimon.",
                "［トラッシュ］【お互いのターン】自分のデジモンが「リヴァイアモンX抗体」に進化したとき、このカードをデッキの下に戻すことで、Lv.4とLv.6の相手のデジモン1体ずつを消滅させる。",
                "［廢卡區］【雙方回合】我方數碼寶貝進化成「利維坦獸X抗體」時，將這張卡片放回卡組下面，並消滅對方Lv.4和Lv.6的數碼寶貝各1隻。",
                "[废弃区]【双方的回合】当我方的数码宝贝进化成“利维亚兽X抗体”时，可将此卡牌放回到卡组最下方，并消灭对方1只Lv.4的数码宝贝和1只Lv.6的数码宝贝。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Trash,
                uses_per_turn: 0,
                condition: None,
                stages: &TRASH_REACTOR_STAGES,
            },
        ),
        Effect::staged_option_use(StagedProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            stages: &MAIN_BODY_STAGES,
        }),
        Effect::staged(
            When::Security,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                stages: &MAIN_BODY_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static PURP3: CardDef = CardDef {
        number: "T-P3",
        name: "Purpmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FOE_L4: CardDef = CardDef {
        number: "T-FL4",
        name: "FoeL4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FOE_L5: CardDef = CardDef {
        number: "T-FL5",
        name: "FoeL5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static FOE_L6: CardDef = CardDef {
        number: "T-FL6",
        name: "FoeL6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    // The named digivolve result.
    static LEVIAMON_X: CardDef = CardDef {
        number: "T-LEVX",
        name: "リヴァイアモンX抗体",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(7),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(16),
        traits: &[crate::TypeTrait::X_ANTIBODY],
        digivolve: &[DigivolveReq {
            colors: &[Color::Purple],
            level: Some(6),
            cost: 0,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static LV6_SRC: CardDef = CardDef {
        number: "T-L6S",
        name: "Lv6srcmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Main]: trash a hand card → delete 1 opp Lv.4 AND 1 opp Lv.6 (the Lv.5 survives).
    #[test]
    fn main_trashes_and_deletes_lv4_and_lv6() {
        let reg = Registry::new(vec![&CARD, &PURP3, &FOE_L4, &FOE_L5, &FOE_L6]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-P3"])); // purple §4-22
        g.players[0].hand = vec!["BT15-100".into(), "T-P3".into()]; // a card to trash
        g.players[1].battle.push(inst(10, &["T-FL4"]));
        g.players[1].battle.push(inst(11, &["T-FL5"]));
        g.players[1].battle.push(inst(12, &["T-FL6"]));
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
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // trash a hand card
                DecisionKind::ChooseDigimon { options, .. } => {
                    let pick = if options.contains(&10) { 10 } else { 12 };
                    e.answer_choice(Answer::Iids(vec![pick]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Indices(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "Lv.4 deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "Lv.5 survives"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 12),
            "Lv.6 deleted"
        );
    }

    // [Security]: activate this card's [Main] effect (shares the same handler as [Main]).
    #[test]
    fn security_activates_main_deletes_lv4() {
        let reg = Registry::new(vec![&CARD, &PURP3, &FOE_L4]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, &["T-FL4"])); // attacker, Lv.4
        g.players[0].hand = vec!["T-P3".into()]; // pays the §15-7 cost
        g.players[0].security = vec!["BT15-100".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { min: 1, max: 1, .. } => {
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Indices(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-P3"),
            "the hand cost card was trashed via the [Security] activation"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 1),
            "the Lv.4 attacker deleted"
        );
    }

    // {Trash}[All Turns]: digivolving into [Leviamon (X Antibody)] returns this card to deck bottom and
    // deletes 1 opp Lv.4 + 1 opp Lv.6.
    #[test]
    fn trash_reactor_on_leviamon_x_returns_self_and_deletes() {
        let reg = Registry::new(vec![&CARD, &PURP3, &LEVIAMON_X, &LV6_SRC, &FOE_L4, &FOE_L6]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-L6S"])); // a Lv.6 to digivolve into Leviamon (X)
        g.players[0].hand = vec!["T-LEVX".into()];
        g.players[0].deck = vec!["T-P3".into(); 3]; // §8-1-3 digivolve draw
        g.players[0].trash = vec!["BT15-100".into()]; // the {Trash} reactor sits in the trash
        g.players[1].battle.push(inst(10, &["T-FL4"]));
        g.players[1].battle.push(inst(12, &["T-FL6"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    let pick = if options.contains(&10) { 10 } else { 12 };
                    e.answer_choice(Answer::Iids(vec![pick]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"BT15-100".to_string()),
            "reactor left the trash"
        );
        assert_eq!(
            c.players[0].deck.first().map(|card| card.as_str()),
            Some("BT15-100"),
            "returned to the deck bottom"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "opp Lv.4 deleted by the reactor"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 12),
            "opp Lv.6 deleted by the reactor"
        );
    }

    // §15-7-4: declining the {Trash} gate leaves this card in the trash and deletes nothing.
    #[test]
    fn declining_the_trash_reactor_gate_pays_nothing() {
        let reg = Registry::new(vec![&CARD, &PURP3, &LEVIAMON_X, &LV6_SRC, &FOE_L4, &FOE_L6]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-L6S"]));
        g.players[0].hand = vec!["T-LEVX".into()];
        g.players[0].deck = vec!["T-P3".into(); 3];
        g.players[0].trash = vec!["BT15-100".into()]; // a payable cost
        g.players[1].battle.push(inst(10, &["T-FL4"]));
        g.players[1].battle.push(inst(12, &["T-FL6"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)), // decline the gate
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"BT15-100".to_string()),
            "the cost card stayed in the trash"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "opp Lv.4 was not deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 12),
            "opp Lv.6 was not deleted"
        );
    }

    // {Trash} is inert when digivolving into something OTHER than [Leviamon (X Antibody)].
    #[test]
    fn trash_reactor_inert_on_other_digivolve() {
        static OTHER_L7: CardDef = CardDef {
            number: "T-O7",
            name: "Othermon",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(7),
            dp: CardNumber::new(15000),
            play_cost: CardNumber::new(15),
            digivolve: &[DigivolveReq {
                colors: &[Color::Purple],
                level: Some(6),
                cost: 0,
                ..DigivolveReq::EMPTY
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &PURP3, &OTHER_L7, &LV6_SRC, &FOE_L4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-L6S"]));
        g.players[0].hand = vec!["T-O7".into()];
        g.players[0].deck = vec!["T-P3".into(); 3];
        g.players[0].trash = vec!["BT15-100".into()];
        g.players[1].battle.push(inst(10, &["T-FL4"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"BT15-100".to_string()),
            "reactor inert (not Leviamon X)"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "no deletion"
        );
    }
}
