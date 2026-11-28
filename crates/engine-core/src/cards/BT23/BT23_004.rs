//! BT23-004 DemiMeramon（プチメラモン） — Digi-Egg / Purple / Lv.2 / In-Training / [Flame]/[LIBERATOR].
//! Effect: (none)
//! Inherited: [On Deletion] 1 of your Digimon with the [Ghost] trait gains ＜Blocker＞ and
//!            ＜Retaliation＞ until your opponent's turn ends.
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt23_004::GHOST_PICK;

/// Inherited `[On Deletion]`: 1 of your [Ghost] Digimon gains ＜Blocker＞ + ＜Retaliation＞ until the
/// opponent's turn ends.
fn inherited_on_deletion_buff_ghost(ctx: &Ctx) -> RunResult {
    let Some(target) = ctx.pick_digimon_prompt(
        Filter::your_digimon().with_trait(&crate::card_query::catalog::bt23_004::TRAIT_EXACT_1),
        false,
        &GHOST_PICK,
    )?
    else {
        return Ok(Outcome::Nothing);
    };
    let duration = until_their_turn_end(ctx);
    Ok(Outcome::Sequence(vec![
        Op::GrantKeyword {
            targets: vec![target.clone()],
            keyword: Kw::Blocker,
            duration: duration.clone(),
        },
        Op::GrantKeyword {
            targets: vec![target],
            keyword: Kw::Retaliation,
            duration,
        },
    ]))
}

pub static CARD: CardDef = CardDef {
    number: "BT23-004",
    name: "プチメラモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Purple],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::FLAME, crate::TypeTrait::LIBERATOR],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[On Deletion]",
            "【消滅時】",
            "【消滅時】",
            "【消灭时】",
        )),
        text: PromptText::new(
            "[On Deletion] 1 of your Digimon with the [Ghost] trait gains ＜Blocker＞ and ＜Retaliation＞ until your opponent's turn ends.",
            "【消滅時】相手のターン終了まで、特徴に「ゴースト型」を持つ自分のデジモン1体は≪ブロッカー≫と≪道連れ≫を得る。",
            "【消滅時】在對方回合結束前，我方1隻擁有「幽靈型」特徵的數碼寶貝獲得《格擋》和《同行》。",
            "【消灭时】直到对方的回合结束为止，我方1只拥有“幽灵型”特征的数码宝贝获得《阻挡者》和《同归于尽》效果。",
        ),
    }],
    effects: &[Effect::new(
        When::OnDeletion,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| inherited_on_deletion_buff_ghost(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static GHOST: CardDef = CardDef {
        number: "T-GHOST",
        name: "ゴースモンmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::GHOST],
        ..CardDef::EMPTY
    };
    // A p1 [Main] deleter (drives a real effect deletion of the carrier).
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Deletermon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(
                        match ctx.pick_digimon(crate::FilterData::opponent_digimon(), false)? {
                            Some(iid) => {
                                crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                                    iid: ctx.game.test_reference(iid),
                                }])
                            }
                            None => crate::OutcomeData::Nothing,
                        },
                    )
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // The carrier (DemiMeramon buried) is deleted on the OPPONENT's turn → the controller's
    // [Ghost] Digimon gains ＜Blocker＞ + ＜Retaliation＞ (their turn = ThisTurn).
    #[test]
    fn on_deletion_grants_blocker_and_retaliation_to_ghost() {
        let reg = Registry::new(vec![&CARD, &TOP, &GHOST, &DELETER]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn — p1's effect deletes p0's carrier
        g.phase = Phase::Main;
        g.turn_count = 4;
        // Memory is tracked from P0's view (`+` = toward p0): p1 acting needs a NEGATIVE
        // value or the turn flips right after the action and wipes the ThisTurn buffs.
        g.memory = -5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT23-004", "T-TOP"])); // the carrier
        g.players[0].battle.push(inst(2, &["T-GHOST"])); // the [Ghost] to buff
        g.players[1].battle.push(inst(10, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 10 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1])) // the deleter targets the carrier
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])), // the Ghost pick
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the carrier was deleted"
        );
        assert!(
            crate::has_keyword(c, &reg, 2, Property::Blocker),
            "the [Ghost] Digimon gained ＜Blocker＞"
        );
        assert!(
            crate::has_keyword(c, &reg, 2, Property::Retaliation),
            "the [Ghost] Digimon gained ＜Retaliation＞"
        );
    }

    // No [Ghost] Digimon → the mandatory pick has no candidate → the effect fizzles cleanly.
    #[test]
    fn on_deletion_fizzles_without_ghost() {
        let reg = Registry::new(vec![&CARD, &TOP, &DELETER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT23-004", "T-TOP"]));
        g.players[1].battle.push(inst(10, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 10 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the carrier was deleted"
        );
    }
}
