//! BT15-016 Brachiomon（ブラキモン） — digimon / red·blue / Lv.5 / DP 7000 / play 7 / Ultimate / Data / [Plesiosaur].
//! Digivolve: colors red·blue; cost 4; level 4.
//! Effect: 【登場時】【進化時】メモリーが相手側の4以下なら、相手のターン終了まで、DP8000以上の相手のデジモン1体はアタックできない。メモリーが相手側の4以上なら、DP6000以下の相手のデジモン1体を消滅させる。
//! Inherited: 【消滅時】DP7000以下の相手のデジモン1体を手札に戻す。
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt15_016::CANT_ATTACK_PICK;
use crate::decision::prompt::catalog::bt15_016::DELETE_PICK;
use crate::decision::prompt::catalog::bt15_016::RETURN_PICK;

fn on_play_or_digivolving(ctx: &Ctx) -> RunResult {
    if ctx.memory_for(1 - ctx.controller) <= 4
        && let Some(iid) = ctx.pick_digimon_prompt(
            Filter::opponent_digimon().min_dp(8000),
            false,
            &CANT_ATTACK_PICK,
        )?
    {
        return Ok(Outcome::then_sequence(
            vec![Op::Restrict {
                iid,
                restriction: Restriction::Attack,
                duration: until_their_turn_end(ctx),
            }],
            |ctx, _| delete_if_opponent_memory(ctx),
        ));
    }
    delete_if_opponent_memory(ctx)
}

fn delete_if_opponent_memory(ctx: &Ctx) -> RunResult {
    if ctx.memory_for(1 - ctx.controller) < 4 {
        return Ok(Outcome::Nothing);
    }
    Ok(
        match ctx.pick_digimon_prompt(
            Filter::opponent_digimon()
                .max_dp(CardNumber::new(6000_i32).plus(ctx.dp_deletion_cap_bonus())),
            false,
            &DELETE_PICK,
        )? {
            Some(iid) => Outcome::Sequence(vec![Op::Delete { iid }]),
            None => Outcome::Nothing,
        },
    )
}

fn inherited_on_deletion_return(ctx: &Ctx) -> RunResult {
    Ok(
        match ctx.pick_digimon_prompt(
            Filter::opponent_digimon().max_dp(7000),
            false,
            &RETURN_PICK,
        )? {
            Some(iid) => Outcome::Sequence(vec![Op::ReturnToHand { iid }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "BT15-016",
    name: "ブラキモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Blue],
    attribute: Attribute::Data,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::PLESIOSAUR],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] Return 1 of your opponent's Digimon with 7000 DP or less to the hand.",
                "【消滅時】DP7000以下の相手のデジモン1体を手札に戻す。",
                "【消滅時】將對方1隻DP值7000以下的數碼寶貝放回手牌。",
                "【消灭时】将对方1只DP不高于7000的数码宝贝放回到其手牌中。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] If your opponent has 4 or less memory, 1 of your opponent's Digimon with 8000 DP or more can't attack until the end of their turn. If they have 4 or more, delete 1 of their Digimon with 6000 DP or less.",
                "【登場時】【進化時】メモリーが相手側の4以下なら、相手のターン終了まで、DP8000以上の相手のデジモン1体はアタックできない。メモリーが相手側の4以上なら、DP6000以下の相手のデジモン1体を消滅させる。",
                "【登場時】【進化時】若記憶體在對方的4以下，在對方回合結束前，對方1隻DP值8000以上的數碼寶貝無法攻擊。若記憶體在對方的4以上，消滅對方1隻DP值6000以下的數碼寶貝。",
                "【登场时】【进化时】若内存值不多于对方的4，则直到对方的回合结束为止，对方1只DP为8000或更高的数码宝贝无法进行攻击。若内存值为对方的4或更多，则消灭对方1只DP不高于6000的数码宝贝。",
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
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| inherited_on_deletion_return(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static RED4: CardDef = CardDef {
        number: "T-R4",
        name: "Red4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP8K: CardDef = CardDef {
        number: "T-O8",
        name: "Opp8mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static OPP6K: CardDef = CardDef {
        number: "T-O6",
        name: "Opp6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Opponent at EXACTLY 4 memory on their side (Q2501): BOTH clauses fire — the 8000 can't attack,
    // and the 6000 is deleted.
    #[test]
    fn opp_memory_four_fires_both_clauses() {
        let reg = Registry::new(vec![&CARD, &RED4, &OPP8K, &OPP6K]);
        let mut g = Game::new();
        g.turn = 0; // p0 plays Brachiomon; opponent = p1
        g.phase = Phase::Main;
        g.turn_count = 3;
        // The digivolve pays cost 4 (Red Lv.4 line) BEFORE the box resolves, pushing memory to -4 =
        // exactly 4 on the opponent's side at resolution → BOTH clauses fire (Q2501).
        g.memory = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-R4"])); // Lv.4 red source
        g.players[0].hand = vec!["BT15-016".into()];
        g.players[0].deck = vec!["T-R4".into()]; // §8-1-3 draw
        g.players[1].battle.push(inst(10, &["T-O8"])); // 8000 → clause A
        g.players[1].battle.push(inst(11, &["T-O6"])); // 6000 → clause B
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d");
            let label = d.prompt.label.clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } if label.as_ref() == Some(&CANT_ATTACK_PICK) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChooseDigimon { .. } if label.as_ref() == Some(&DELETE_PICK) => {
                    assert!(
                        crate::collect_modifiers(e.game(), &reg, 10)
                            .contains(&Modifier::Restrict(Restriction::Attack))
                    );
                    e.answer_choice(Answer::Iids(vec![11]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            crate::collect_modifiers(c, &reg, 10)
                .contains(&Modifier::Restrict(Restriction::Attack)),
            "clause A: the 8000 can't attack"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "clause B: the 6000 deleted"
        );
    }

    // Opponent with plenty of memory on THEIR side but the marker on YOUR side here (opp_memory < 4):
    // only clause A (can't-attack) fires; the 6000 survives.
    #[test]
    fn opp_low_memory_only_clause_a() {
        let reg = Registry::new(vec![&CARD, &OPP8K, &OPP6K]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5; // p0-signed: 5 on p0's side → opponent memory = -5 (≤4, ≥4 false)
        g.next_iid = 30;
        g.players[0].hand = vec!["BT15-016".into()];
        g.players[1].battle.push(inst(10, &["T-O8"]));
        g.players[1].battle.push(inst(11, &["T-O6"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            crate::collect_modifiers(c, &reg, 10)
                .contains(&Modifier::Restrict(Restriction::Attack)),
            "clause A fires (opp memory ≤ 4)"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "clause B did NOT fire (opp memory < 4)"
        );
    }

    // Inherited [On Deletion]: when the Digimon Brachiomon sits under is deleted, return 1 opponent
    // Digimon ≤7000 to hand.
    #[test]
    fn inherited_on_deletion_returns_le_7000() {
        static DELETER: CardDef = CardDef {
            number: "T-DEL",
            name: "Deletermon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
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
                        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                            iid: ctx.game.test_reference(1),
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &HOST, &OPP6K, &DELETER]);
        let mut g = Game::new();
        g.turn = 1; // p1 acts
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        // Brachiomon buried under a HOST top on p0; the inherited [On Deletion] fires when the HOST is
        // deleted.
        g.players[0].battle.push(inst(1, &["BT15-016", "T-HOST"]));
        g.players[0].battle.push(inst(2, &["T-O6"])); // p0's own 6000 (the deleter targets the HOST, iid 1)
        g.players[1].battle.push(inst(3, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        // p1's deleter targets p0's HOST (iid 1) → Brachiomon's inherited box returns 1 of p1's
        // Digimon ≤7000 (the deleter, 2000) to p1's hand.
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![3])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the HOST (carrying Brachiomon) was deleted"
        );
        assert!(
            c.players[1].hand.iter().any(|x| x == "T-DEL"),
            "opponent's ≤7000 Digimon returned to hand"
        );
    }

    #[test]
    fn no_restrict_target_still_deletes_at_four_opponent_memory() {
        let reg = Registry::new(vec![&CARD, &RED4, &OPP6K]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.memory = 0;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &[RED4.number]));
        g.players[0].hand = vec![CARD.number.into()];
        g.players[0].deck = vec![RED4.number.into(); 2];
        g.players[1].deck = vec![RED4.number.into(); 2];
        g.players[1].battle.push(inst(11, &[OPP6K.number]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.decision().unwrap().prompt.label.as_ref(),
            Some(DELETE_PICK.text())
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![11])), StepResult::Idle);
        assert!(e.committed().players[1].battle.is_empty());
    }
}
