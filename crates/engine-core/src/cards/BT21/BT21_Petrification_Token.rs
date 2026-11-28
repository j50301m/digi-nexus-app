//! [Petrification]（石化） Token — White Digimon Token, DP 3000.
//! Effect:
//!   [Your Turn] This Digimon can't suspend.
//!   [On Deletion] Trash your top security card.
//!
//! §4-21: tokens cannot be stacked with or linked. A token leaving the field is removed from
//! the game, but is still considered to have been placed in the destination area.
//!
//! Q&A references: Q4538.

use crate::cards::prelude::*;

/// `[On Deletion]`: trash the token controller's top security card.
fn on_deletion_trash_own_security(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::TrashSecurityTop {
        player: ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT21-Petrification-Token",
    name: "石化",
    card_type: CardType::Digimon,
    colors: &[Color::White],
    dp: CardNumber::new(3000),
    token: true,
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Deletion]",
            "【消滅時】",
            "【消滅時】",
            "【消灭时】",
        )),
        text: PromptText::new(
            "[On Deletion] Trash your top security card.",
            "【消滅時】自分のセキュリティを上から1枚破棄する。",
            "【消滅時】從我方安全區最上面廢除1張卡片。",
            "【消灭时】丢弃我方安防区最上方的1张卡牌。",
        ),
    }],
    effects: &[Effect::new(
        When::OnDeletion,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_deletion_trash_own_security(ctx),
        },
    )],
    // [Your Turn] This Digimon can't suspend.
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Restrict(Restriction::Suspend)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    #[test]
    fn token_static_data() {
        assert!(CARD.token, "is a token (leaves the game)");
        assert_eq!(CARD.dp, 3000);
        assert!(CARD.colors.contains(&Color::White));
    }

    // [Your Turn] the token can't suspend (so it can't attack); on the opponent's turn it can.
    #[test]
    fn cant_suspend_on_its_controllers_turn() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.next_iid = 50;
        // The token is on p1's field (played as the Medusamon player's opponent's Digimon).
        g.players[1]
            .battle
            .push(inst(1, &["BT21-Petrification-Token"], false));
        // p1's turn → the restriction is live.
        g.turn = 1;
        assert!(
            crate::collect_modifiers(&g, &reg, 1)
                .contains(&Modifier::Restrict(Restriction::Suspend)),
            "can't suspend on its controller's turn"
        );
        // p0's turn → not restricted (it may be suspended by an opponent effect).
        g.turn = 0;
        assert!(
            !crate::collect_modifiers(&g, &reg, 1)
                .contains(&Modifier::Restrict(Restriction::Suspend)),
            "no restriction on the opponent's turn"
        );
    }

    // [On Deletion]: when the token leaves the field, its controller trashes their top security card.
    #[test]
    fn on_deletion_trashes_controllers_top_security() {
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
        let reg = Registry::new(vec![&CARD, &DELETER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.next_iid = 50;
        // p0 has a deleter; p1 controls the token + has 2 security cards.
        g.players[0].battle.push(inst(1, &["T-DEL"], false));
        g.players[1]
            .battle
            .push(inst(2, &["BT21-Petrification-Token"], false));
        g.players[1].security = vec!["T-DEL".into(), "T-DEL".into()];
        let sec_before = g.players[1].security.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 2),
            "token left the game"
        );
        assert_eq!(
            c.players[1].security.len(),
            sec_before - 1,
            "the token controller trashed their own top security card on deletion"
        );
    }
}
