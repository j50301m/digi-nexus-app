//! P-139 Leomon (X Antibody) (レオモンX抗体) — digimon; yellow/green; play 6.
//! Level: 4; DP: 6000; Form: Champion; Attribute: Vaccine; Traits: 獣人型/X抗体.
//! Digivolve: [{"colors": ["yellow", "green"], "cost": 3, "level": 3}].
//! [特殊進化]: 〔進化〕「レオモン」:コスト0
//! [効果]: 【登場時】【進化時】ターン終了まで、相手のデジモン1体をDP-3000。
//! 【お互いのターン】このデジモンの進化元に「レオモン」/「X抗体」がある間、このデジモンは≪ブロッカー≫と≪不屈≫を得る。
//! [進化元効果]: 【消滅時】≪リカバリー+1《デッキ》≫（自分のデッキの上から1枚をセキュリティの上に置く）
//! Inherited / Security: see quoted fields above.
//! Q&A: Q4246.

use crate::card_query::catalog::p_139 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::p_139::*;

fn debuff(ctx: &Ctx) -> RunResult {
    Ok(
        match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &TARGET)? {
            Some(iid) => Outcome::Sequence(vec![Op::ModifyDp {
                iid,
                delta: -3000,
                duration: Duration::ThisTurn,
            }]),
            None => Outcome::Nothing,
        },
    )
}
static DEBUFF: EffectBox = EffectBox {
    turn: TurnScope::Unmarked,
    active_at: EffectLocation::Top,
    uses_per_turn: 0,
    condition: None,
    run: |ctx| debuff(ctx),
};
fn under_named(ctx: &PersistentCtx) -> bool {
    ctx.this_instance().is_some_and(|i| {
        i.under_cards(ctx.registry)
            .any(|(_, card)| query::LEOMON.matches(&card) || query::X_ANTIBODY.matches(&card))
    })
}

pub static CARD: CardDef = CardDef {
    number: "P-139",
    name: "レオモンX抗体",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Green],
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    form: Form::Champion,
    attribute: Attribute::Vaccine,
    play_cost: CardNumber::new(6),
    traits: &[TypeTrait::BEASTKIN, TypeTrait::X_ANTIBODY],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            name_exact: Some("レオモン"),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: under_named,
            grants: &[
                Modifier::Keyword(Property::Blocker),
                Modifier::Keyword(Property::Fortitude),
            ],
        },
    }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Special Digivolution Condition] [Digivolve] [Leomon]",
                "[特殊進化]",
                "",
                "",
            )),
            text: PromptText::new(
                "[Special Digivolution Condition] [Digivolve] [Leomon]: Cost 0\n[On Play] [When Digivolving] 1 of your opponent's Digimon gets -3000 DP for the turn.",
                "[特殊進化] 〔進化〕「レオモン」:コスト0\n【登場時】【進化時】ターン終了まで、相手のデジモン1体をDP-3000。",
                "〔進化〕「獅子獸」:消耗值0【登場時】【進化時】在回合結束前，對方1隻數碼寶貝的DP值-3000。",
                "〔进化〕“狮子兽”：费用0\n【登场时】【进化时】直到回合结束为止，对方1只数码宝贝DP-3000。\n",
            ),
        },
        EffectText {
            passive: &[PassiveEffectRef::Persistent(0)],
            id: "main-2",
            registrations: &[],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] While this Digimon has [Leomon] or [X Antibody] in its digivolution cards, it gains ＜Blocker＞ and ＜Fortitude＞.",
                "【お互いのターン】このデジモンの進化元に「レオモン」/「X抗体」がある間、このデジモンは≪ブロッカー≫と≪不屈≫を得る。",
                "【雙方回合】在此數碼寶貝的進化元中有「獅子獸」/「X抗體」時，此數碼寶貝獲得《格擋》和《不屈》。",
                "【双方的回合】此数码宝贝的进化源中存在“狮子兽”/“X抗体”期间，此数码宝贝获得《阻挡者》和《不屈》效果。",
            ),
        },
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
                "[On Deletion] ＜Recovery +1 ≪Deck≫＞. (Place the top card of your deck on top of your security stack.)",
                "【消滅時】≪リカバリー+1《デッキ》≫（自分のデッキの上から1枚をセキュリティの上に置く）",
                "【消滅時】《復活+1《卡組》》（從我方卡組最上面將1張卡片放置在安全區上面）",
                "【消灭时】《恢复+1<卡组>》（将我方卡组最上方的1张卡牌置于安防区最上方）",
            ),
        },
    ],
    effects: &[
        DEBUFF.at(When::OnPlay),
        DEBUFF.at(When::WhenDigivolving),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(Outcome::Sequence(vec![Op::ToSecurityFromDeck {
                        player: ctx.controller,
                        n: 1,
                    }]))
                },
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
    fn debuff_on_play_and_named_zero_cost_evolution_causes_actual_dp_deletion() {
        let r = registry();
        for evolution in [false, true] {
            let mut g = board();
            g.players[0].hand = vec![CARD.number.into()];
            if evolution {
                g.players[0].battle = vec![inst(1, &["BT4-055"], false)];
            }
            g.players[1].battle = vec![inst(10, &["ST1-03"], false)];
            let mut e = Engine::new(g, &r);
            act(
                &mut e,
                &r,
                if evolution {
                    Action::Digivolve {
                        player: 0,
                        hand_idx: 0,
                        target: 1,
                    }
                } else {
                    Action::PlayFromHand { player: 0, idx: 0 }
                },
            );
            assert!(e.game().players[1].battle.is_empty());
            assert_eq!(e.game().memory, if evolution { 10 } else { 4 });
        }
    }
    #[test]
    fn exact_x_antibody_name_earns_blocker_and_fortitude_but_trait_does_not() {
        let r = registry();
        for (under, enabled) in [("BT9-109", true), ("BT4-055", true), ("BT9-008", false)] {
            let mut g = board();
            g.players[0].battle = vec![inst(1, &[under, CARD.number], false)];
            assert_eq!(crate::has_keyword(&g, &r, 1, Property::Blocker), enabled);
            assert_eq!(crate::has_keyword(&g, &r, 1, Property::Fortitude), enabled);
            let mut e = Engine::new(g, &r);
            act(&mut e, &r, Action::Pass);
        }
    }
    #[test]
    fn actual_deletion_replays_top_by_fortitude_and_inherited_recovery_belongs_to_host() {
        let r = registry();
        for fortitude in [true, false] {
            let mut g = board();
            g.turn = 1;
            g.memory = -10;
            g.players[1].battle = vec![inst(10, &["ST1-03"], false)];
            g.players[1].hand = vec!["ST1-16".into()];
            let stack = if fortitude {
                vec!["BT9-109", CARD.number]
            } else {
                vec![CARD.number, "ST4-10"]
            };
            g.players[0].battle = vec![inst(1, &stack, false)];
            let before = g.players[0].security.len();
            let mut e = Engine::new(g, &r);
            act(
                &mut e,
                &r,
                Action::UseOption {
                    player: 1,
                    hand_idx: 0,
                },
            );
            assert_eq!(has(e.game(), 0, CARD.number), fortitude);
            assert_eq!(
                e.game().players[0].security.len(),
                before + usize::from(!fortitude)
            );
        }
    }

    #[test]
    fn inherited_name_condition_gives_an_actual_block_against_an_opposing_attack() {
        let r = registry();
        let mut g = board();
        g.turn = 1;
        g.memory = -10;
        g.players[0].battle = vec![inst(1, &["BT9-109", CARD.number], false)];
        g.players[1].battle = vec![inst(10, &["ST1-03"], false)];
        let mut e = Engine::new(g, &r);
        act(
            &mut e,
            &r,
            Action::Attack {
                attacker: 10,
                target: crate::AttackTargetData::Player,
            },
        );
        assert!(e.game().players[1].battle.is_empty());
        assert_eq!(e.game().players[0].security.len(), 5);
        assert!(e.game().players[0].battle[0].suspended);
    }
}
