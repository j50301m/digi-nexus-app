//! BT15-053 HerculesKabuterimon（ヘラクルカブテリモン） — Digimon / Green / Lv.6 / DP 12000 / play 12 / digivolve Green 4
//!   from Lv.5 / Mega / Vaccine
//! Traits: Insectoid
//! [Effect]
//!   [Start of Your Main Phase] [When Digivolving] Suspend 1 of your opponent's Digimon. 1 of your
//!     Digimon gains ＜Piercing＞ for the turn.
//!   [All Turns] While this Digimon is suspended, it isn't affected by the effects of your
//!     opponent's Digimon.
//! [Inherited] (none)
//! [Security] (none)
//! Q&A: Q2536/Q2537 — the [All Turns] suspended immunity negates opponent "can't unsuspend" locks
//!   and opponent Security-Digimon [Security] effects (both opponent Digimon effects).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt15_053::PIERCING_PICK;
use crate::decision::prompt::catalog::bt15_053::SUSPEND_PICK;

fn suspend_then_piercing(ctx: &Ctx) -> RunResult {
    if let Some(iid) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().suspended(false),
        false,
        &SUSPEND_PICK,
    )? {
        return Ok(Outcome::then_sequence(
            vec![Op::Suspend { iid }],
            |ctx, _| grant_piercing(ctx),
        ));
    }
    grant_piercing(ctx)
}

fn grant_piercing(ctx: &Ctx) -> RunResult {
    Ok(
        match ctx.pick_digimon_prompt(Filter::your_digimon(), false, &PIERCING_PICK)? {
            Some(iid) => Outcome::Sequence(vec![Op::GrantKeyword {
                targets: vec![iid],
                keyword: Kw::Piercing,
                duration: Duration::ThisTurn,
            }]),
            None => Outcome::Nothing,
        },
    )
}

/// `[All Turns]` while THIS Digimon is suspended → immune to opponent Digimon effects.
fn while_suspended_immune_condition(pctx: &PersistentCtx) -> bool {
    pctx.this_instance()
        .is_some_and(|instance| instance.suspended())
}

pub static CARD: CardDef = CardDef {
    number: "BT15-053",
    name: "ヘラクルカブテリモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(5),
        cost: 4,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::INSECTOID],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0, 1],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[Start of Your Main Phase] [When Digivolving]",
            "【自分のメインフェイズ開始時】【進化時】",
            "【我方主要階段開始時】【進化時】",
            "【我方的主要阶段开始时】【进化时】",
        )),
        text: PromptText::new(
            "[Start of Your Main Phase] [When Digivolving] Suspend 1 of your opponent's Digimon. 1 your Digimon gains ＜Piercing＞ for the turn.",
            "【自分のメインフェイズ開始時】【進化時】相手のデジモン1体をレストさせる。ターン終了まで、自分のデジモン1体は≪貫通≫を得る。",
            "【我方主要階段開始時】【進化時】使對方1隻數碼寶貝休息。在回合結束前，我方1隻數碼寶貝獲得《貫通》。",
            "【我方的主要阶段开始时】【进化时】将对方的1只数码宝贝转换为休息状态。直到回合结束为止，我方的1只数码宝贝获得《贯通》效果。",
        ),
    }],
    effects: &[
        Effect::new(
            When::StartOf(Phase::Main),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| suspend_then_piercing(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| suspend_then_piercing(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: while_suspended_immune_condition,
            grants: &[Modifier::Immune(Immunity::OpponentDigimonEffects)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC5: CardDef = CardDef {
        number: "T-SRC5",
        name: "Green5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // [When Digivolving]: suspend 1 opponent, then grant ＜Piercing＞ to a chosen own Digimon.
    #[test]
    fn digivolving_suspends_and_grants_piercing() {
        let reg = Registry::new(vec![&CARD, &SRC5, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-SRC5"], false)); // Green Lv.5 source
        g.players[0].hand = vec!["BT15-053".into()];
        g.players[0].deck = vec!["T-FOE".into()];
        g.players[1].battle.push(inst(10, &["T-FOE"], false)); // suspend target
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let label = e.decision().expect("d").prompt.label.clone();
            r = match label {
                l if l.as_ref() == Some(&SUSPEND_PICK) => e.answer_choice(Answer::Iids(vec![10])),
                l if l.as_ref() == Some(&PIERCING_PICK) => {
                    assert!(e.game().players[1].battle[0].suspended);
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .unwrap()
                .suspended,
            "opponent suspended"
        );
        assert!(
            crate::has_keyword(c, &reg, 1, Property::Piercing),
            "HerculesKabuterimon gained ＜Piercing＞"
        );
    }

    // [Start of Your Main Phase]: suspend 1 opponent, then grant ＜Piercing＞ to a chosen own Digimon.
    #[test]
    fn start_of_main_suspends_and_grants_piercing() {
        for initially_suspended in [false, true] {
            let reg = Registry::new(vec![&CARD, &FOE]);
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Breeding; // advancing into Main fires StartOf(Main)
            g.turn_count = 6;
            g.memory = 8;
            g.next_iid = 30;
            g.players[0].battle.push(inst(1, &["BT15-053"], false));
            crate::persistent_test_support::assert_removal_immunity(&g, &reg, 1, false, false);
            g.players[1]
                .battle
                .push(inst(10, &["T-FOE"], initially_suspended));
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::AdvancePhase);
            let mut guard = 0;
            while r == StepResult::AwaitDecision && guard < 20 {
                guard += 1;
                let label = e.decision().expect("d").prompt.label.clone();
                r = match label {
                    l if l.as_ref() == Some(&SUSPEND_PICK) => {
                        e.answer_choice(Answer::Iids(vec![10]))
                    }
                    l if l.as_ref() == Some(&PIERCING_PICK) => {
                        assert!(e.game().players[1].battle[0].suspended);
                        e.answer_choice(Answer::Iids(vec![1]))
                    }
                    _ => e.answer_choice(Answer::Iids(vec![])),
                };
            }
            assert_eq!(r, StepResult::Idle);
            let c = e.committed();
            assert!(
                c.players[1]
                    .battle
                    .iter()
                    .find(|i| i.iid == 10)
                    .unwrap()
                    .suspended,
                "opponent suspended"
            );
            assert!(
                crate::has_keyword(c, &reg, 1, Property::Piercing),
                "HerculesKabuterimon gained ＜Piercing＞"
            );
        }
    }

    // [All Turns]: immune to opponent Digimon effects only while suspended.
    #[test]
    fn immune_only_while_suspended() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.players[0].battle.push(inst(1, &["BT15-053"], false));
        crate::persistent_test_support::assert_removal_immunity(&g, &reg, 1, false, false);
        assert!(
            !crate::collect_modifiers(&g, &reg, 1)
                .contains(&Modifier::Immune(Immunity::OpponentDigimonEffects))
        );
        g.players[0].battle[0].suspended = true;
        crate::persistent_test_support::assert_removal_immunity(&g, &reg, 1, false, true);
        assert!(
            crate::collect_modifiers(&g, &reg, 1)
                .contains(&Modifier::Immune(Immunity::OpponentDigimonEffects))
        );
    }
}
