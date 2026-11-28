//! BT14-088 Gennai（ゲンナイ） — Tamer / White / play 3
//! [Effect]
//!   [On Play] You may reveal the top 5 cards of your deck. Add 1 level 3 Digimon card and 1
//!     non-white Tamer card among them to the hand. Return the rest to the bottom of the deck.
//!   [Opponent's Turn] When an opponent's level 5 or higher Digimon attacks, by suspending this
//!     Tamer, move 1 of your Digimon from the breeding area to the battle area.
//! [Inherited] (none)
//! [Security] Play this card without paying the cost.
//!
//! References: Q2461, Q2462, Q2463, Q2464.

use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt14_088::GROUP_LEVEL_3_DIGIMON;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt14_088::GROUP_NON_WHITE_TAMER;

use crate::decision::prompt::catalog::bt14_088::MOVE_GATE;
use crate::decision::prompt::catalog::bt14_088::REVEAL_GATE;
use crate::decision::prompt::catalog::bt14_088::REVEAL_PICK;

/// A level-3 Digimon card (the first reveal-add group) — reveal-scoped "also treated as level 3"
/// folds in too (/350), which a printed-`CardDef` level read could never see.
fn level3_digimon(r: &RevealedCard) -> bool {
    r.is_digimon_card() && r.is_level(3)
}

/// A non-white Tamer card (the second reveal-add group).
fn non_white_tamer(r: &RevealedCard) -> bool {
    r.card_type() == CardType::Tamer && !r.has_color(Color::White)
}

fn on_play_reveal(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    // "You may reveal the top 5 …" — a single optional gate first (nothing to reveal ⇒ skip).
    if ctx.game.deck_len(p) == 0 {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&REVEAL_GATE, |ctx| {
        let n = 5usize.min(ctx.game.deck_len(p));
        Ok(Outcome::reveal(
            p,
            n as u8,
            RevealRemainder::DeckBottom,
            move |ctx, batch| {
                let reveal = ctx.revealed(&batch);
                // Q2462: add AS MANY AS POSSIBLE — two independent 0..=1 groups (a Lv.3 Digimon AND a non-white
                // Tamer). `pick_grouped_from_revealed_prompt` caps each group at how many exist, so it forces
                // one of each when both are present, one when only one is, and zero when neither.
                let groups = vec![
                    RevealGroup {
                        label: GroupLabel::Text(GROUP_LEVEL_3_DIGIMON.clone()),
                        eligible: revealed_offsets_where(&reveal, level3_digimon),
                        min: 1,
                        max: 1,
                    },
                    RevealGroup {
                        label: GroupLabel::Text(GROUP_NON_WHITE_TAMER.clone()),
                        eligible: revealed_offsets_where(&reveal, non_white_tamer),
                        min: 1,
                        max: 1,
                    },
                ];
                // the owned reveal batch: the chosen revealed offsets go to hand, the rest to deck bottom.
                let chosen =
                    ctx.pick_grouped_from_revealed_prompt(&reveal, groups, &REVEAL_PICK)?;
                Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                    batch,
                    routes: vec![RevealRoute::Hand(chosen)],
                    rest: RevealRemainder::DeckBottom,
                }]))
            },
        ))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

fn attack_trigger(ctx: &Ctx) -> bool {
    if ctx.game.turn() == ctx.controller {
        return false;
    }
    let Event::Attacking { iid: attacker, .. } = ctx.event.clone() else {
        return false;
    };
    top_card_def(ctx.game, ctx.registry, attacker)
        .map_or(CardNumber::ABSENT, |d| d.effective_level())
        .matches(|lv| lv >= 5)
}

const ON_OPPONENT_LV5_ATTACKS_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // §15-7 fail-closed "by suspending this Tamer": needs an unsuspended, suspend-able self.
        if ctx.game.instance(&me).is_none_or(|i| i.suspended())
            || ctx.restricted(&me, Restriction::Suspend)
        {
            return false;
        }
        // §15-7-5: only the suspend cost decides whether to ask — an empty breeding area (or one holding
        // nothing the move op would take) does not withhold the offer.

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&MOVE_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            Ok(Outcome::Sequence(vec![Op::MoveBreedingToBattle {
                player: ctx.controller,
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT14-088",
    name: "ゲンナイ",
    card_type: CardType::Tamer,
    colors: &[Color::White],
    play_cost: CardNumber::new(3),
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
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] You may reveal the top 5 cards of your deck. Add 1 level 3 Digimon card and 1 non-white Tamer card among them to the hand. Return the rest to the bottom of the deck.",
                "【登場時】自分のデッキの上から5枚オープンできる。その中のLv.3のデジモンカード1枚と白以外のテイマーカード1枚を手札に加える。残りはデッキの下に戻す。",
                "【登場時】從我方卡組最上面可翻開5張卡片。將其中1張Lv.3的數碼寶貝卡和1張白色以外的馴獸師卡加入手牌。其餘卡片放回卡組下面。",
                "【登场时】可以翻开我方卡组最上方的5张卡牌。将其中1张Lv.3的数码宝贝卡牌和1张白色以外的驯兽师卡牌加入手牌。剩余的卡牌放回到卡组最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Opponent's Turn]",
                "【相手のターン】",
                "【對方回合】",
                "【对方的回合】",
            )),
            text: PromptText::new(
                "[Opponent's Turn] When an opponent's level 5 or higher Digimon attacks, by suspending this Tamer, move 1 of your Digimon from the breeding area to the battle area.",
                "【相手のターン】Lv.5以上の相手のデジモンがアタックしたとき、このテイマーをレストさせることで、育成エリアの自分のデジモン1体をバトルエリアに移動させる。",
                "【對方回合】對方Lv.5以上的數碼寶貝攻擊時，使此馴獸師休息，將我方1隻育成區的數碼寶貝移動到戰鬥區。",
                "【对方的回合】当对方Lv.5或更高等级的数码宝贝进行攻击时，可将此驯兽师转换为休息状态，并将我方养成区中的1只数码宝贝移动到战斗区。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_reveal(ctx),
            },
        ),
        Effect::staged(
            When::WhenOpponentAttacks,
            StagedEffectBox {
                turn: TurnScope::OpponentTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtTrigger(attack_trigger)),
                stages: &ON_OPPONENT_LV5_ATTACKS_STAGES,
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

    static LV3: CardDef = CardDef {
        number: "T-LV3",
        name: "Lv3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static RED_TAMER: CardDef = CardDef {
        number: "T-RT",
        name: "RedTamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static WHITE_TAMER: CardDef = CardDef {
        number: "T-WT",
        name: "WhiteTamer",
        card_type: CardType::Tamer,
        colors: &[Color::White],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static BREED: CardDef = CardDef {
        number: "T-BREED",
        name: "Breedmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // Printed level 4 — NOT 3 — but "also treated as level 3 while revealed" (
    // `revealed_also_level`, the same clause BT17-068 prints for its own Lv.6). Proves the
    // level-3 group reads `RevealedCard::is_level` (which folds the clause in) rather than the
    // printed `CardDef.level` a raw `registry.get` read would have seen.
    static ALSO_LV3: CardDef = CardDef {
        number: "T-ALSO3",
        name: "Also3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        revealed_also_level: Some(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: reveal 5, add 1 Lv.3 Digimon + 1 non-white Tamer, rest to deck bottom.
    #[test]
    fn on_play_adds_lv3_and_non_white_tamer() {
        let reg = Registry::new(vec![&CARD, &LV3, &RED_TAMER, &WHITE_TAMER, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT14-088".into()];
        // deck top (tail) first: Lv3, RedTamer, WhiteTamer, Filler, Filler.
        g.players[0].deck = vec![
            "T-FILL".into(),
            "T-FILL".into(),
            "T-WT".into(),
            "T-RT".into(),
            "T-LV3".into(),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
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
                DecisionKind::ChooseGrouped { .. } => e.answer_choice(Answer::Indices(vec![0, 1])), // Lv3 @0, RedTamer @1
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // The Lv.3 Digimon and the non-white (red) Tamer are added to hand; the white Tamer is NOT.
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-LV3".to_string()),
            "Lv.3 Digimon added"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-RT".to_string()),
            "non-white Tamer added"
        );
        assert!(
            !c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-WT".to_string()),
            "white Tamer NOT added"
        );
    }

    // A card that is NOT printed level 3 but is "also treated as level 3 while
    // revealed" must still be offered by the level-3 group — proof the group is built from
    // `RevealedCard::is_level` (which folds `revealed_also_level` in), not a raw
    // `registry.get(...).level == Some(3)` read of the printed card, which would never see it.
    #[test]
    fn level3_group_offers_a_reveal_scoped_level3_card() {
        let reg = Registry::new(vec![&CARD, &ALSO_LV3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT14-088".into()];
        g.players[0].deck = vec!["T-ALSO3".into()]; // sole card in the reveal window
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut saw_group = false;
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
                DecisionKind::ChooseGrouped { groups, .. } => {
                    let lv3_group = groups
                        .iter()
                        .find(|grp| {
                            grp.label == GroupLabel::Text(GROUP_LEVEL_3_DIGIMON.text().clone())
                        })
                        .expect("a Level 3 Digimon group");
                    assert_eq!(
                        lv3_group.eligible,
                        vec![0],
                        "reveal-scoped Lv.3 card (printed Lv.4) is offered by the level-3 group"
                    );
                    saw_group = true;
                    e.answer_choice(Answer::Indices(vec![0])) // take it
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(saw_group, "the grouped reveal pick must have been offered");
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-ALSO3".to_string()),
            "the reveal-scoped level-3 card was added to hand"
        );
    }

    // [Opponent's Turn]: a Lv.5+ opponent Digimon attacks → suspend Gennai, move breeding to battle.
    #[test]
    fn opponent_lv5_attack_moves_breeding() {
        let reg = Registry::new(vec![&CARD, &FILLER, &BREED]);
        let mut g = Game::new();
        g.turn = 1; // opponent's (p1's) turn — Gennai (p0) [Opponent's Turn] window live
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = -3; // p1's side so they can attack
        g.next_iid = 60;
        g.players[0].battle.push(inst(1, &["BT14-088"])); // Gennai (unsuspended)
        g.players[0].breeding.push(inst(2, &["T-BREED"])); // a Lv.3 breeding Digimon
        g.players[1].battle.push(inst(10, &["T-FILL"])); // a Lv.5 attacker
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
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
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        // Gennai suspended; the breeding Digimon moved to p0's battle area.
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "Gennai suspended as the cost"
        );
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 2),
            "the breeding Digimon moved to the battle area"
        );
        assert!(c.players[0].breeding.is_empty(), "breeding area emptied");
    }

    // §15-7-5: the "by suspending this Tamer" cost is payable, so the gate is offered with an empty
    // breeding area — Gennai really suspends and nothing moves.
    #[test]
    fn the_suspend_gate_is_offered_with_an_empty_breeding_area() {
        // An Option with no [Security] box: the §13 check just trashes it — no battle.
        static SEC_OPT: CardDef = CardDef {
            number: "T-SECOPT88",
            name: "Secopt88",
            card_type: CardType::Option,
            colors: &[Color::Blue],
            play_cost: CardNumber::new(1),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &FILLER, &BREED, &SEC_OPT]);
        let mut g = Game::new();
        g.turn = 1; // the opponent's turn
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = -3;
        g.next_iid = 60;
        g.players[0].battle.push(inst(1, &["BT14-088"])); // Gennai, unsuspended
        g.players[0].security = vec!["T-SECOPT88".into()];
        // p0's breeding area is empty — the benefit has nothing to move.
        g.players[1].battle.push(inst(10, &["T-FILL"])); // a Lv.5 attacker
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 10,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::AwaitDecision,
            "the suspend cost is payable, so the gate is asked"
        );
        let d = e.decision().expect("the gate");
        assert!(matches!(d.kind, DecisionKind::Optional { .. }));
        assert_eq!(d.prompt.intent, PickIntent::MayActivate);
        let mut r = e.answer_choice(Answer::Bool(true));
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| &d.kind)
            {
                let order = constraints
                    .complete_order(selected, selected)
                    .expect("valid default order");
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }

            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "the suspend cost really was paid"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was executed — no §15-7-2 line"
        );
    }

    // [Security]: play this card for free.
    #[test]
    fn security_plays_for_free() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, &["T-FILL"])); // p1 attacker
        g.players[0].security = vec!["BT14-088".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| &d.kind)
            {
                let order = constraints
                    .complete_order(selected, selected)
                    .expect("valid default order");
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }

            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT14-088")),
            "Gennai played from security for free"
        );
    }

    #[test]
    fn accepted_reveal_must_add_both_available_groups() {
        for seat in [0, 1] {
            let reg = Registry::new(vec![&CARD, &LV3, &RED_TAMER, &FILLER]);
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 4;
            g.memory = 10;
            g.next_iid = 50;
            g.players[0].hand = vec![CARD.number.into()];
            g.players[0].deck = vec![
                "T-FILL".into(),
                "T-FILL".into(),
                "T-FILL".into(),
                "T-RT".into(),
                "T-LV3".into(),
            ];
            let mut e = Engine::new(crate::cards::common::choice_obligation_seat(g, seat), &reg);
            assert_eq!(
                crate::cards::common::act_with_placement_order(
                    &mut e,
                    Action::PlayFromHand {
                        player: seat,
                        idx: 0
                    }
                ),
                StepResult::AwaitDecision
            );
            assert_eq!(
                crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(true)),
                StepResult::AwaitDecision
            );
            assert_eq!(
                crate::cards::common::resume_with_placement_order(&mut e, Answer::Indices(vec![])),
                StepResult::AwaitDecision
            );
            assert_eq!(
                crate::cards::common::resume_with_placement_order(&mut e, Answer::Indices(vec![0])),
                StepResult::AwaitDecision
            );
            assert_eq!(
                crate::cards::common::resume_with_placement_order(
                    &mut e,
                    Answer::Indices(vec![0, 1])
                ),
                StepResult::Idle
            );
            assert!(
                e.committed().players[seat]
                    .hand
                    .iter()
                    .any(|c| c.number() == "T-LV3")
            );
            assert!(
                e.committed().players[seat]
                    .hand
                    .iter()
                    .any(|c| c.number() == "T-RT")
            );
        }
    }
}
