//! [Familiar]（使い魔） Token — Yellow Digimon Token, DP 3000 (BT22 "Cyber Sleuth / Hacker's Memory").
//! Effect:
//!   [On Deletion] 1 of your opponent's Digimon gets -3000 DP for the turn.
//! Created on the field by `Op::CreateToken` (registry key "BT22-Familiar-Token"), e.g. by
//! BT22-040 Cendrillmon's `[On Play] [When Digivolving]` (and its re-activation box). The token is
//! always played on ITS controller's own field, so "your opponent" = that controller's opponent.
//!
//! §4-21: a token — `token: true`, so it leaves the GAME (not the trash) when it leaves the field,
//! and can't be a deck / digivolution / link card. `form` / `level` are display-only and unmodelled;
//! the rules-relevant stats (colour / DP 3000) are authored.
//!
//! - effect[0] `[On Deletion]`: -3000 DP for the turn to 1 of the token controller's opponent's
//!   Digimon. Mandatory (no "may"), so a forced labeled pick when ≥1 candidate exists; a no-op with
//!   no opponent Digimon (`Op::ModifyDp { delta: -3000, ThisTurn }`, the printed for-the-turn debuff).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt22_familiar_token::DEBUFF_PICK;

/// `[On Deletion]`: 1 of the token controller's opponent's Digimon gets -3000 DP for the turn.
fn on_deletion_debuff(ctx: &Ctx) -> RunResult {
    let Some(target) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ModifyDp {
        iid: target,
        delta: -3000,
        duration: Duration::ThisTurn,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT22-Familiar-Token",
    name: "使い魔",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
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
            "[On Deletion] 1 of your opponent's Digimon gets -3000 DP for the turn.",
            "【消滅時】ターン終了まで、相手のデジモン1体をDP-3000。",
            "【消滅時】在回合結束前，對方1隻數碼寶貝的DP值-3000。",
            "【消灭时】直到回合结束为止，对方1只数码宝贝的DP-3000。",
        ),
    }],
    effects: &[Effect::new(
        When::OnDeletion,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_deletion_debuff(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn token_static_data() {
        assert!(CARD.token, "is a token (leaves the game)");
        assert_eq!(CARD.dp, 3000);
        assert!(CARD.colors.contains(&Color::Yellow));
    }

    // [On Deletion]: when the token leaves the field, 1 opponent Digimon gets -3000 DP for the turn.
    #[test]
    fn on_deletion_debuffs_opponent_digimon() {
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
        static FOE: CardDef = CardDef {
            number: "T-FOE",
            name: "Foemon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(5),
            dp: CardNumber::new(8000),
            play_cost: CardNumber::new(7),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &DELETER, &FOE]);
        let mut g = Game::new();
        g.turn = 0; // p0's turn so p0 can activate its [Main] deleter (§6-5: Main = turn player)
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.next_iid = 50;
        // p1 controls the Familiar token + a foe to be debuffed; p0 will delete the token.
        g.players[0].battle.push(inst(1, &["T-DEL"])); // p0 deleter targets p1's token
        g.players[1].battle.push(inst(2, &["BT22-Familiar-Token"]));
        g.players[0].battle.push(inst(3, &["T-FOE"])); // p1's opponent Digimon (from token's POV)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&2) => {
                    e.answer_choice(Answer::Iids(vec![2])) // p0 deletes p1's token
                }
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&3) => {
                    e.answer_choice(Answer::Iids(vec![3])) // token's [On Deletion] debuffs p0's foe
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 2),
            "the token left the game"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 3),
            8000 - 3000,
            "the opponent Digimon got -3000 DP for the turn on the token's deletion"
        );
    }
}
