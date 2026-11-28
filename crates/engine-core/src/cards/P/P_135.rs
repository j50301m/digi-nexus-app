//! P-135 ShoeShoemon (シューシューモン) — digimon; yellow; play 5.
//! Level: 4; DP: 5000; Form: Champion; Attribute: Virus; Traits: パペット型/リベレイター.
//! Digivolve: [{"colors": ["yellow"], "cost": 2, "level": 3}].
//! [効果]: 【進化時】相手のターン終了まで、相手のデジモン1体に≪Sアタック-1≫（このデジモンがチェックする枚数-1）を与え、そのデジモンは自分のデジモンにアタックできない。
//! 【自分のターン】自分の「城之崎有紗」がいる間、このデジモンは≪ジャミング≫（このデジモンはセキュリティデジモンとのバトルでは消滅しない）を得る。
//! [進化元効果]: 【アタック時】[ターンに1回]ターン終了まで、相手のデジモン1体をDP-2000。
//! Inherited / Security: see quoted fields above.

use crate::card_query::catalog::p_135 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_135::*;

fn evolving(ctx: &Ctx) -> RunResult {
    let Some(iid) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &TARGET)? else {
        return Ok(Outcome::Nothing);
    };
    let duration = until_their_turn_end(ctx);
    Ok(Outcome::Sequence(vec![
        Op::GrantKeyword {
            targets: vec![iid.clone()],
            keyword: Kw::SecurityAttack(-1),
            duration: duration.clone(),
        },
        Op::Restrict {
            iid,
            restriction: Restriction::AttackDigimon,
            duration,
        },
    ]))
}
fn has_tamer(ctx: &PersistentCtx) -> bool {
    ctx.game.battle(ctx.controller).any(|i| {
        ctx.game
            .live_top(ctx.registry, &i.iid())
            .is_some_and(|d| d.is_tamer() && query::ARISA.matches(&d))
    })
}
fn attacking(ctx: &Ctx) -> RunResult {
    Ok(
        match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF)? {
            Some(iid) => Outcome::Sequence(vec![Op::ModifyDp {
                iid,
                delta: -2000,
                duration: Duration::ThisTurn,
            }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "P-135",
    name: "シューシューモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    form: Form::Champion,
    attribute: Attribute::Virus,
    play_cost: CardNumber::new(5),
    traits: &[TypeTrait::PUPPET, TypeTrait::LIBERATOR],
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: has_tamer,
            grants: &[Modifier::Keyword(Property::Jamming)],
        },
    }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] Until the end of your opponent's turn, 1 of their Digimon can't attack Digimon and gains ＜Security A. -1＞.",
                "【進化時】相手のターン終了まで、相手のデジモン1体に≪Sアタック-1≫（このデジモンがチェックする枚数-1）を与え、そのデジモンは自分のデジモンにアタックできない。",
                "【進化時】在對方回合結束前，造成對方1隻數碼寶貝《S攻擊-1》（此數碼寶貝進行確認的張數-1），該數碼寶貝無法攻擊我方的數碼寶貝。",
                "【进化时】直到对方的回合结束为止，给予对方1只数码宝贝《安防攻击-1》（此数码宝贝判定的张数-1）效果，且该数码宝贝无法攻击我方的数码宝贝。\n",
            ),
        },
        EffectText {
            passive: &[PassiveEffectRef::Persistent(0)],
            id: "main-2",
            registrations: &[],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] While you have [Arisa Kinosaki], this Digimon gains ＜Jamming＞.",
                "【自分のターン】自分の「城之崎有紗」がいる間、このデジモンは≪ジャミング≫（このデジモンはセキュリティデジモンとのバトルでは消滅しない）を得る。",
                "【我方回合】場上存在我方的「城之崎有紗」時，此數碼寶貝獲得《干擾》（此數碼寶貝與安全區數碼寶貝對戰不會消滅）。",
                "【我方的回合】我方场上存在“城之崎有纱”的期间，此数码宝贝获得《干扰》（此数码宝贝在与安防数码宝贝的战斗中不会被消灭）效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] 1 of your opponent's Digimon gets -2000 DP for the turn.",
                "【アタック時】[ターンに1回]ターン終了まで、相手のデジモン1体をDP-2000。",
                "【攻擊時】［每回合1次］在回合結束前，對方1隻數碼寶貝的DP值-2000。",
                "【攻击时】[每回合1次]直到回合结束为止，对方1只数码宝贝的DP-2000。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| evolving(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| attacking(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state_selection_test_support::{answer, input, instance as inst};
    fn registry() -> Registry {
        Registry::new(crate::cards::all_cards())
    }
    fn board() -> Game {
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 100;
        for p in &mut g.players {
            p.deck = vec!["BT1-010".into(); 20];
            p.security = vec!["BT1-010".into(); 5];
        }
        g
    }
    fn finish<'r>(e: &mut Engine<'r>, r: &'r Registry, mut step: StepResult) {
        for _ in 0..80 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let kind = e.decision().expect("actual pause").kind.clone();
            let raw = match kind.selection_kind() {
                DecisionKind::ChoosePendingEffect { .. } => Answer::Number(0),
                DecisionKind::OrderCards { selected, .. } => Answer::Indices(selected.clone()),
                DecisionKind::ChooseRevealedRoles { roles, .. } => {
                    common::greedy_role_answer(roles)
                }
                _ => crate::card_test_choices::first_complete_selection(&kind),
            };
            step = answer(e, r, raw);
        }
        assert_eq!(step, StepResult::Idle);
    }
    fn act<'r>(e: &mut Engine<'r>, r: &'r Registry, action: Action) {
        let step = input(e, r, Ok(action));
        finish(e, r, step);
    }
    fn has(g: &Game, p: usize, n: &str) -> bool {
        g.players[p]
            .battle
            .iter()
            .any(|i| i.stack_top().is_some_and(|top| top == n))
    }

    #[test]
    fn opponent_can_attack_player_but_cannot_attack_digimon_until_expiry() {
        let r = registry();
        let mut g = board();
        g.players[0].battle = vec![inst(1, &["P-134"], true)];
        g.players[0].hand = vec![CARD.number.into()];
        g.players[1].battle = vec![inst(10, &["ST1-05"], false)];
        let mut e = Engine::new(g, &r);
        act(
            &mut e,
            &r,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
        );
        act(&mut e, &r, Action::Pass);
        let legal = crate::legal_actions(e.game(), &r).unwrap();
        assert!(legal.contains(&Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Player
        }));
        assert!(!legal.contains(&Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Digimon(1)
        }));
        act(
            &mut e,
            &r,
            Action::Attack {
                attacker: 10,
                target: crate::AttackTargetData::Player,
            },
        );
        assert_eq!(e.game().players[0].security.len(), 5);
    }
    #[test]
    fn arisa_jamming_survives_real_security_battle_but_no_tamer_does_not() {
        let r = registry();
        for tamer in [true, false] {
            let mut g = board();
            g.players[0].battle = vec![inst(1, &[CARD.number], false)];
            if tamer {
                g.players[0].battle.push(inst(2, &["ST19-14"], true));
            }
            g.players[1].security = vec!["ST1-11".into()];
            let mut e = Engine::new(g, &r);
            act(
                &mut e,
                &r,
                Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Player,
                },
            );
            assert_eq!(has(e.game(), 0, CARD.number), tamer);
        }
    }
    #[test]
    fn inherited_attack_reduces_actual_dp_and_deletes_the_target() {
        let r = registry();
        let mut g = board();
        g.players[0].battle = vec![inst(1, &[CARD.number, "ST1-05"], false)];
        g.players[1].battle = vec![inst(10, &["ST1-03"], false)];
        let mut e = Engine::new(g, &r);
        act(
            &mut e,
            &r,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
        );
        assert!(e.game().players[1].battle.is_empty());
        assert!(
            e.game().players[1]
                .trash
                .iter()
                .any(|card| card.number() == "ST1-03")
        );
    }

    #[test]
    fn inherited_second_actual_attack_does_not_repeat_the_dp_reduction() {
        let r = registry();
        let mut g = board();
        g.players[0].battle = vec![inst(1, &[CARD.number, "BT1-039"], false)];
        g.players[0].hand = vec!["BT1-010".into(); 6];
        g.players[1].battle = vec![inst(10, &["ST1-05"], false)];
        let mut e = Engine::new(g, &r);
        for _ in 0..2 {
            act(
                &mut e,
                &r,
                Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Player,
                },
            );
            assert_eq!(crate::effective_dp(e.game(), &r, 10), 3000);
        }
        assert_eq!(e.game().players[1].battle.len(), 1);
        assert!(e.game().players[0].hand.is_empty());
    }
}
