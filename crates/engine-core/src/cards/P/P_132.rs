//! P-132 Galemon (ゲイルモン) — digimon; green; play 5.
//! Level: 4; DP: 5000; Form: Champion; Attribute: Data; Traits: 鳥竜型/リベレイター.
//! Digivolve: [{"colors": ["green"], "cost": 2, "level": 3}].
//! [効果]: 【進化時】デジモン1体をレストさせることで、相手のターン終了まで、このデジモンをDP+2000。
//! 【自分のターン】自分の「風真照人」がいる間、このデジモンは≪貫通≫（このデジモンがアタックしたバトルで相手のデジモンを消滅させたとき、アタック終了前にチェックする）を得る。
//! [進化元効果]: 【自分のターン】このデジモンをDP+2000。
//! Inherited / Security: see quoted fields above.

use crate::card_query::catalog::p_132 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_132::*;

static EVOLVE: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&SUSPEND_GATE),
    payment: CostPlan::One(CostPart::SuspendCards {
        candidates: |ctx| ctx.all_digimons(Filter::any_digimon()),
        count: CostCardCount::Exact(1),
        prompt: &SUSPEND_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        Ok(match ctx.self_iid.clone() {
            Some(iid) => Outcome::Sequence(vec![Op::ModifyDp {
                iid,
                delta: 2000,
                duration: until_their_turn_end(ctx),
            }]),
            None => Outcome::Nothing,
        })
    }),
});
fn has_tamer(ctx: &PersistentCtx) -> bool {
    ctx.game.battle(ctx.controller).any(|i| {
        ctx.game
            .live_top(ctx.registry, &i.iid())
            .is_some_and(|d| d.is_tamer() && query::SHOTO.matches(&d))
    })
}

pub static CARD: CardDef = CardDef {
    number: "P-132",
    name: "ゲイルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    form: Form::Champion,
    attribute: Attribute::Data,
    play_cost: CardNumber::new(5),
    traits: &[TypeTrait::BIRD_DRAGON, TypeTrait::LIBERATOR],
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    persistent: &[
        Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::This,
            turn: TurnScope::YourTurn,
            apply: PersistentApply::Conditional {
                condition: has_tamer,
                grants: &[Modifier::Keyword(Property::Piercing)],
            },
        },
        Persistent {
            active_at: ActiveAt::Inherited,
            scope: Scope::This,
            turn: TurnScope::YourTurn,
            apply: PersistentApply::Conditional {
                condition: |_| true,
                grants: &[Modifier::Dp(2000)],
            },
        },
    ],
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
                "[When Digivolving] By suspending 1 Digimon, this Digimon gets +2000 DP until the end of your opponent's turn.",
                "【進化時】デジモン1体をレストさせることで、相手のターン終了まで、このデジモンをDP+2000。",
                "【進化時】使1隻數碼寶貝休息，在對方回合結束前，此數碼寶貝的DP值+2000。",
                "【进化时】可将1只数码宝贝转换为休息状态，直到对方的回合结束为止，此数码宝贝的DP+2000。\n",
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
                "[Your Turn] While you have [Shoto Kazama], this Digimon gains ＜Piercing＞.",
                "【自分のターン】自分の「風真照人」がいる間、このデジモンは≪貫通≫（このデジモンがアタックしたバトルで相手のデジモンを消滅させたとき、アタック終了前にチェックする）を得る。",
                "【我方回合】場上存在我方的「風真照人」時，此數碼寶貝獲得《貫通》（此數碼寶貝進行攻擊的對戰階段消滅對方數碼寶貝時，在攻擊結束前將進行確認）。",
                "【我方的回合】我方场上存在“风真照人”的期间，此数码宝贝获得《贯通》（当此数码宝贝进行攻击的战斗中对方的数码宝贝被消灭时，在攻击结束前进行判定）效果。",
            ),
        },
        EffectText {
            passive: &[PassiveEffectRef::Persistent(1)],
            id: "inherited-1",
            registrations: &[],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] This Digimon gets +2000 DP.",
                "【自分のターン】このデジモンをDP+2000。",
                "【我方回合】此數碼寶貝的DP值+2000。",
                "【我方的回合】此数码宝贝的DP+2000。",
            ),
        },
    ],
    effects: &[Effect::staged(
        When::WhenDigivolving,
        StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            stages: &EVOLVE,
        },
    )],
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

    #[test]
    fn actual_suspend_fee_changes_dp_and_rested_or_locked_cannot_pay() {
        let r = registry();
        for state in [0, 1, 2] {
            let mut g = board();
            let mut source = inst(1, &["P-131"], state == 1);
            if state == 2 {
                source.buffs_mut().push(Buff::rule(
                    BuffKind::Restrict(Restriction::Suspend),
                    crate::DurationData::ThisTurn,
                ));
            }
            g.players[0].battle = vec![source];
            g.players[0].hand = vec![CARD.number.into()];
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
            assert_eq!(
                crate::effective_dp(e.game(), &r, 1),
                if state == 0 { 9000 } else { 7000 }
            );
            if state == 0 {
                assert!(e.game().players[0].battle[0].suspended);
                act(&mut e, &r, Action::Pass);
                assert_eq!(crate::effective_dp(e.game(), &r, 1), 7000);
                act(&mut e, &r, Action::Pass);
                assert_eq!(crate::effective_dp(e.game(), &r, 1), 7000);
            }
        }
    }
    #[test]
    fn shoto_grants_real_piercing_only_on_your_turn_and_inherited_dp_is_role_scoped() {
        let r = registry();
        let mut g = board();
        g.players[0].battle = vec![inst(1, &[CARD.number], false), inst(2, &["ST18-14"], true)];
        g.players[1].battle = vec![inst(10, &["ST1-03"], true)];
        let mut e = Engine::new(g, &r);
        assert!(crate::has_keyword(e.game(), &r, 1, Property::Piercing));
        act(
            &mut e,
            &r,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(10),
            },
        );
        assert_eq!(e.game().players[1].security.len(), 4);
        act(&mut e, &r, Action::Pass);
        assert!(!crate::has_keyword(e.game(), &r, 1, Property::Piercing));
        let mut g = board();
        g.players[0].battle = vec![inst(1, &[CARD.number, "ST4-10"], false)];
        assert_eq!(crate::effective_dp(&g, &r, 1), 9000);
        g.players[1].battle = vec![inst(10, &["ST1-09"], true)];
        let mut e = Engine::new(g, &r);
        act(
            &mut e,
            &r,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(10),
            },
        );
        assert!(
            e.game().players[0]
                .battle
                .iter()
                .any(|instance| { instance.stack_top().is_some_and(|card| card == "ST4-10") })
        );
        assert!(e.game().players[1].battle.is_empty());
    }
}
