//! BT14-075 Devimon（デビモン） — Digimon / Purple / Lv.4 / DP 6000 / play 7 / digivolve Purple 3 from Lv.3.
//! Traits: Fallen Angel · Form Champion · Attribute Virus
//! [Effect] [On Play][When Attacking] Trash the top 3 cards of your deck.
//!   [Your Turn] This Digimon gets +1000 DP for every 3 cards in your trash.
//!   [On Deletion] Trash 1 card in your opponent's hand without looking.
//! [Inherited] (none)
//! [Security] (none)
//! Q&A: Q2445 — the card trashed by the [On Deletion] is PUBLIC; "without looking" means YOU pick a
//!   card from the opponent's hand without seeing the faces. We model this as a deterministic trash of
//!   the FIRST opponent hand card (the chooser can't distinguish positions, so any fixed positional
//!   choice is faithful AND leaks nothing — no prompt).

use crate::cards::prelude::*;

fn mill_top_three(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::TrashTopDeck {
        player: ctx.controller,
        n: 3,
    }]))
}
/// `[On Deletion]` blind-trash 1 from the opponent's hand. "Without looking" → deterministic index 0
/// (the chooser can't tell positions apart; the trashed card becomes public, Q2445).
fn on_deletion_blind_trash(ctx: &Ctx) -> RunResult {
    let opp = 1 - ctx.controller;
    if ctx.game.hand_len(opp) == 0 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::TrashFromHand {
        player: opp,
        indices: vec![0],
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT14-075",
    name: "デビモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(3),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::FALLEN_ANGEL],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play][When Attacking]",
                "【登場時】【アタック時】",
                "【登場時】【攻擊時】",
                "【登场时】【攻击时】",
            )),
            text: PromptText::new(
                "[On Play][When Attacking] Trash the top 3 cards of your deck.",
                "【登場時】【アタック時】自分のデッキの上から3枚破棄する。",
                "【登場時】【攻擊時】從我方卡組最上面廢除3張卡片。",
                "【登场时】【攻击时】丢弃我方卡组最上方的3张卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] Trash 1 card in your opponent's hand without looking.",
                "【消滅時】相手の手札を1枚見ないで破棄する。",
                "【消滅時】不查看對方手牌並廢除1張。",
                "【消灭时】不确认手牌内容而丢弃对方的1张手牌。",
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
                run: |ctx| mill_top_three(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| mill_top_three(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion_blind_trash(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Counted {
            count: |pctx| pctx.trash_count(pctx.controller).triples().nonzero(),
            grants: &[CountedModifier::Dp(1000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: trash the top 3 of your own deck.
    #[test]
    fn on_play_mills_top_three() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 10;
        g.players[0].hand = vec!["BT14-075".into()];
        g.players[0].deck = vec!["A".into(), "B".into(), "C".into(), "D".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        assert_eq!(r, StepResult::Idle, "no decision — a plain mill");
        let c = e.committed();
        assert_eq!(c.players[0].deck.len(), 1, "own deck milled by 3");
        assert_eq!(c.players[0].trash.len(), 3, "milled cards in the trash");
    }

    // [When Attacking]: trash the top 3 of your own deck (same handler as [On Play], separate effect
    // slot — must be driven via an actual attack declaration, not the on-play path).
    #[test]
    fn when_attacking_mills_top_three() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 10;
        g.players[0].battle.push(inst(1, &["BT14-075"]));
        g.players[0].deck = vec!["A".into(), "B".into(), "C".into(), "D".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0].deck.len(),
            1,
            "own deck milled by 3 when attacking"
        );
        assert_eq!(c.players[0].trash.len(), 3, "milled cards in the trash");
    }

    // [Your Turn] +1000 DP per 3 trash; off on the opponent's turn.
    #[test]
    fn your_turn_dp_scales_with_trash() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.players[0].battle.push(inst(1, &["BT14-075"]));
        // 7 trash → floor(7/3) = 2 steps → +2000.
        g.players[0].trash = vec!["X".into(); 7];
        assert_eq!(effective_dp(&g, &reg, 1), 6000 + 2000);
        // Opponent's turn → no bonus.
        g.turn = 1;
        assert_eq!(effective_dp(&g, &reg, 1), 6000);
    }

    // [On Deletion]: the blind trash hits Devimon's controller's OPPONENT's hand (Q2445).
    #[test]
    fn on_deletion_trashes_controllers_opponent_hand() {
        static DELETER: CardDef = CardDef {
            number: "T-DEL",
            name: "Deletermon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            play_cost: CardNumber::new(0),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        let t = ctx.pick_digimon(crate::FilterData::any_digimon(), false)?;
                        Ok(match t {
                            Some(iid) => {
                                crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                                    iid: ctx.game.test_reference(iid),
                                }])
                            }
                            None => crate::OutcomeData::Nothing,
                        })
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &DELETER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 10;
        g.players[0].battle.push(inst(1, &["BT14-075"])); // Devimon (p0 controls it)
        g.players[1].battle.push(inst(2, &["T-DEL"])); // p1's deleter
        g.players[1].hand = vec!["H0".into(), "H1".into()]; // p1 = Devimon controller's opponent
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[1].hand.len(),
            1,
            "1 card blind-trashed from the opponent's hand"
        );
        assert_eq!(
            c.players[1].trash.len(),
            1,
            "the trashed card is now public in the trash"
        );
    }
}
