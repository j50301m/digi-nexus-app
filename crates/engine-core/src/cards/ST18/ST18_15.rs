//! ST18-15 Anemoi Embrace（アネモイエンブレイス） — Green Option, play cost 5, [LIBERATOR].
//! Effect: [Main] Suspend 1 Digimon. If this effect suspended your Digimon, return 1 of your
//!         opponent's suspended Digimon to the bottom of the deck. Then, unsuspend 1 Digimon.
//! Security: [Security] Return 1 of your opponent's suspended Digimon to the bottom of the deck.
//!
//! - [Main]: apply the suspend before checking whether it suspended your Digimon. Only the
//!   return depends on that result. Q851: the final unsuspend is independent; choose its target
//!   after the return, including when the conditional return did not happen.
//!
//! - effect[1] `[Security]`: return 1 of the opponent's suspended Digimon to the deck bottom.

use crate::cards::prelude::*;

// Three sequential picks within the [Main] effect body — each needs its own prompt so the player
// sees which clause is active. The [Security] body reuses the second pick only.
use crate::decision::prompt::catalog::st18_15::RETURN_PROMPT;
use crate::decision::prompt::catalog::st18_15::SUSPEND_PROMPT;
use crate::decision::prompt::catalog::st18_15::UNSUSPEND_PROMPT;

fn return_opponent_suspended(ctx: &Ctx) -> Result<Option<Op>, NeedDecision> {
    Ok(ctx
        .pick_digimon_prompt(
            Filter::opponent_digimon().suspended(true),
            false,
            &RETURN_PROMPT,
        )?
        .map(|iid| Op::ReturnToDeckBottom { iid, top: false }))
}

fn main_effect(ctx: &Ctx) -> RunResult {
    let Some(target) = ctx.pick_digimon_prompt(Filter::any_digimon(), false, &SUSPEND_PROMPT)?
    else {
        return unsuspend_step(ctx);
    };
    let yours = effect_suspends_your_digimon(ctx, target.clone());
    Ok(Outcome::then_sequence(
        vec![Op::Suspend { iid: target }],
        move |ctx, applied| {
            if yours
                && applied.took_effect(0)
                && let Some(op) = return_opponent_suspended(ctx)?
            {
                return Ok(Outcome::then_sequence(vec![op], |ctx, _| {
                    unsuspend_step(ctx)
                }));
            }
            unsuspend_step(ctx)
        },
    ))
}

fn unsuspend_step(ctx: &Ctx) -> RunResult {
    Ok(
        match ctx.pick_digimon_prompt(Filter::any_digimon(), false, &UNSUSPEND_PROMPT)? {
            Some(iid) => Outcome::Sequence(vec![Op::Unsuspend { iid }]),
            None => Outcome::Nothing,
        },
    )
}

fn security_effect(ctx: &Ctx) -> RunResult {
    Ok(match return_opponent_suspended(ctx)? {
        Some(op) => Outcome::Sequence(vec![op]),
        None => Outcome::Nothing,
    })
}

pub static CARD: CardDef = CardDef {
    number: "ST18-15",
    name: "アネモイエンブレイス",
    card_type: CardType::Option,
    colors: &[Color::Green],
    play_cost: CardNumber::new(5),
    traits: &[crate::TypeTrait::LIBERATOR],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-1",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Return 1 of your opponent's suspended Digimon to the bottom of the deck.",
                "【セキュリティ】レスト状態の相手のデジモン1体をデッキの下に戻す。",
                "【安全區】將對方1隻休息狀態的數碼寶貝放回卡組下面。",
                "【安防】将对方1只休息状态的数码宝贝放回到其卡组最下方。",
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
                "[Main] Suspend 1 Digimon. If this effect suspended your Digimon, return 1 of your opponent's suspended Digimon to the bottom of the deck. Then, unsuspend 1 Digimon.",
                "【メイン】デジモン1体をレストさせる。この効果で自分のデジモンがレストしたなら、レスト状態の相手のデジモン1体をデッキの下に戻す。その後、デジモン1体をアクティブにする。",
                "【主要】使1隻數碼寶貝休息。若我方數碼寶貝因此效果休息，將對方1隻休息狀態的數碼寶貝放回卡組下面。之後，將1隻數碼寶貝置為活動狀態。",
                "【主要】将1只数码宝贝转换为休息状态。若我方的数码宝贝因此效果转换为休息状态，则将对方1只休息状态的数码宝贝放回到其卡组最下方。此后，将1只数码宝贝转换为活跃状态。",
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
                run: |ctx| security_effect(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static MINE: CardDef = CardDef {
        number: "T-MINE",
        name: "Minemon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // Suspend YOUR own Digimon → return an opponent's suspended Digimon to the deck bottom, then
    // unsuspend your Digimon back.
    #[test]
    fn main_suspends_your_then_returns_and_unsuspends() {
        let reg = Registry::new(vec![&CARD, &MINE, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 10;
        g.players[0].hand = vec!["ST18-15".into()];
        g.players[0].battle = vec![inst(2, &["T-MINE"], false)]; // your green Digimon (also the colour req)
        g.players[1].battle = vec![inst(3, &["T-OPP"], true)]; // opponent's SUSPENDED Digimon
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. }
                    if options.contains(&2) && options.contains(&3) =>
                {
                    // First pick: "suspend 1 Digimon" (any) → suspend YOUR Minemon (iid 2).
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                DecisionKind::ChooseDigimon { options, .. } if options == vec![3] => {
                    // "return 1 opponent SUSPENDED Digimon" → iid 3 (only suspended opponent).
                    e.answer_choice(Answer::Iids(vec![3]))
                }
                DecisionKind::ChooseDigimon { .. } => {
                    // The returned opponent is already gone before this independent choice.
                    assert!(e.game().players[1].battle.iter().all(|i| i.iid != 3));
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                other => panic!("unexpected {other:?}"),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 3),
            "the opponent's suspended Digimon left the field"
        );
        assert_eq!(
            c.players[1].deck.first().map(|s| s.as_str()),
            Some("T-OPP"),
            "returned to the deck bottom"
        );
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .unwrap()
                .suspended,
            "your Digimon was unsuspended back"
        );
    }

    // If the suspend hit an OPPONENT's Digimon (not yours), the conditional consequence is skipped.
    #[test]
    fn suspending_opponent_skips_the_conditional() {
        let reg = Registry::new(vec![&CARD, &MINE, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 10;
        g.players[0].hand = vec!["ST18-15".into()];
        g.players[0].battle = vec![inst(2, &["T-MINE"], false)];
        g.players[1].battle = vec![inst(3, &["T-OPP"], false), inst(4, &["T-OPP"], true)];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut picks = 0;
        while r == StepResult::AwaitDecision {
            picks += 1;
            // Always pick the unsuspended opponent Digimon (iid 3) for the FIRST (suspend) pick.
            r = e.answer_choice(Answer::Iids(vec![3]));
        }
        assert_eq!(
            picks, 2,
            "no return, but independent unsuspend still happens"
        );
        let c = e.committed();
        assert!(
            !c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 3)
                .unwrap()
                .suspended
        );
        // The pre-existing suspended opponent Digimon (iid 4) was NOT returned.
        assert!(c.players[1].battle.iter().any(|i| i.iid == 4));
    }

    // §B-2's family: your only Digimon CAN'T be suspended (`Restriction::Suspend`). It is
    // still the chosen target, the suspend op does nothing, and "if this effect suspended your
    // Digimon" is read from the applied report. Only the return is skipped.
    #[test]
    fn a_suspend_that_did_not_happen_skips_the_conditional() {
        static NO_SUSPEND: CardDef = CardDef {
            number: "T-NOSUS",
            name: "Nosusmon",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            persistent: &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::This,
                turn: TurnScope::Always,
                apply: PersistentApply::DpAndKeyword(|_| {
                    vec![Modifier::Restrict(Restriction::Suspend)]
                }),
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &NO_SUSPEND, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 10;
        g.players[0].hand = vec!["ST18-15".into()];
        g.players[0].battle = vec![inst(2, &["T-NOSUS"], false)]; // yours, but it can't be suspended
        g.players[1].battle = vec![inst(3, &["T-OPP"], true)]; // would have been returned
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut picks = 0;
        // Answer the independent unsuspend after the failed suspend; bound unexpected repeats.
        while r == StepResult::AwaitDecision && picks < 5 {
            picks += 1;
            r = e.answer_choice(Answer::Iids(vec![if picks == 1 { 2 } else { 3 }]));
        }
        assert_eq!(
            picks, 2,
            "failed suspend skips return, but not independent unsuspend"
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .is_some_and(|i| !i.suspended),
            "the restricted Digimon stayed unsuspended"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 3),
            "the opponent's suspended Digimon was not returned"
        );
        assert!(
            !c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 3)
                .unwrap()
                .suspended
        );
    }

    // Box coverage: effect[1] `[Security]` — p0 attacks the security stack and p1's
    // revealed card returns one of p0's SUSPENDED Digimon (the attacker, suspended on declaration)
    // to the bottom of its owner's deck.
    #[test]
    fn security_returns_the_attacker_to_the_deck_bottom() {
        let reg = Registry::new(vec![&CARD, &MINE, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 3;
        g.next_iid = 40;
        g.players[0].battle = vec![inst(1, &["T-MINE"], false)]; // the attacker
        g.players[1].security = vec!["ST18-15".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[Answer::Iids(vec![1])],
        );
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the attacker left the battle area"
        );
        assert_eq!(
            c.players[0].deck.first().map(|s| s.as_str()),
            Some("T-MINE"),
            "…and went to the bottom of its owner's deck"
        );
    }
}
