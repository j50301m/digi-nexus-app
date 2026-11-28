//! P-113 RustTyrannomon Ace（ラストティラノモンACE） — digimon / green / play 7.
//! Level: 6; DP: 12000; Form: Mega; Attribute: Virus; Traits: サイボーグ型.
//! Digivolve: [{"colors": ["green"], "cost": 4, "level": 5}].
//! Effect (en): [Special Digivolution Condition] [Digivolve] Lv.5 w/[Tyrannomon] in name: Cost 3
//! Effect (en): {Hand}[Counter] ＜Blast Digivolve＞ (One of your Digimon may digivolve into this card without paying the cost.)[When Digivolving] Suspend all of your opponent's Digimon with DP less than or equal to this Digimon's DP.[All Turns][Once Per Turn] When an opponent's Digimon is deleted in battle, trash the top card of your opponent's security stack.
//! Effect (en): [Special Rule] ＜Overflow (-4)＞ (When this card would move from the battle area or under a card to another area, lose 4 memory.)
//! Effect (ja): [特殊進化] 〔進化〕名称に「ティラノモン」を含むLv.5:コスト3
//! Effect (ja): {手札}【カウンター】≪ブラスト進化≫（自分のデジモンをこのカードにコストを支払わずに進化できる）【進化時】このデジモンのDP以下の相手のデジモン全てをレストさせる。【お互いのターン】[ターンに1回]相手のデジモンがバトルで消滅したとき、相手のセキュリティを上から1枚破棄する。
//! Effect (ja): [特別ルール] ≪オーバーフロー《-4》≫（バトルエリアかカードの下から、それ以外の場所に送られる場合、メモリー-4）
//! Inherited (en): none
//! Inherited (ja): none
//! Security (en): none
//! Security (ja): none

use crate::cards::prelude::*;
fn blast(ctx: &Ctx) -> RunResult {
    let Some(target) = ctx
        .pick_from_iids_prompt(
            ctx.blast_digivolve_sources(CARD.number),
            0,
            1,
            &BLAST_DIGIVOLVE_PROMPT,
        )?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    let Some(hand_index) = ctx.activating_hand_idx() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::BlastDigivolve {
        target,
        hand_index,
        payment: Payment::WithoutPaying,
    }]))
}
fn suspend(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let dp = ctx.dp(&me);
    let targets = ctx
        .all_digimons(Filter::opponent_digimon())
        .into_iter()
        .filter(|i| ctx.dp(i).at_most(dp))
        .collect();
    Ok(ops_or_nothing(Simultaneous::Suspend { targets }.into_ops()))
}
fn opponent_battle_deleted(ctx: &Ctx) -> bool {
    ctx.event.deletions().iter().any(|m| {
        m.owner != ctx.controller
            && m.cause == Cause::Battle
            && m.facts.as_ref().is_some_and(|f| f.is_digimon)
    })
}
fn trash_security(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::TrashSecurityTop {
        player: 1 - ctx.controller,
        n: 1,
    }]))
}
pub static CARD: CardDef = CardDef {
    number: "P-113",
    name: "ラストティラノモンACE",
    also_named: &["ラストティラノモン"],
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(7),
    form: Form::Mega,
    attribute: Attribute::Virus,
    traits: &[TypeTrait::CYBORG],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(5),
            name: Some("ティラノモン"),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    properties: &[Property::BlastDigivolve, Property::Overflow(4)],
    effect_texts: &[
        EffectText {
            passive: &[PassiveEffectRef::Property(0)],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "{Hand}[Counter]",
                "{手札}【カウンター】",
                "［手牌］【反擊】",
                "[手牌]【反击】",
            )),
            text: PromptText::new(
                "{Hand}[Counter] ＜Blast Digivolve＞ (One of your Digimon may digivolve into this card without paying the cost.)",
                "{手札}【カウンター】≪ブラスト進化≫（自分のデジモンをこのカードにコストを支払わずに進化できる）",
                "［手牌］【反擊】《BLAST進化》（我方數碼寶貝不需耗費消耗值即可進化成這張卡片）",
                "[手牌]【反击】《突风进化》（我方的数码宝贝可以不支付费用进化成此卡牌）",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] Suspend all of your opponent's Digimon with DP less than or equal to this Digimon's DP.",
                "【進化時】このデジモンのDP以下の相手のデジモン全てをレストさせる。",
                "【進化時】使對方DP值低於等於此數碼寶貝的數碼寶貝全數休息。",
                "【进化时】将对方所有DP不高于此数码宝贝DP的数码宝贝转换为休息状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns][Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns][Once Per Turn] When an opponent's Digimon is deleted in battle, trash the top card of your opponent's security stack.",
                "【お互いのターン】[ターンに1回]相手のデジモンがバトルで消滅したとき、相手のセキュリティを上から1枚破棄する。",
                "【雙方回合】［每回合1次］對方的數碼寶貝在對戰中消滅時，從對方安全區最上面廢除1張卡片。",
                "【双方的回合】[每回合1次]当对方的数码宝贝因战斗被消灭时，丢弃对方安防区最上方的1张卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::hand(
            HandTiming::Counter,
            EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| blast(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| suspend(ctx),
            },
        ),
        Effect::new(
            When::OnAnyDeletion,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: Some(EffectCondition::AtTrigger(opponent_battle_deleted)),
                run: |ctx| trash_security(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};
#[cfg(test)]
mod tests {
    use super::*;
    static FILL: CardDef = CardDef {
        number: "T535-FILL",
        name: "Fill",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static SOURCE: CardDef = CardDef {
        number: "T535-SOURCE",
        name: "Source",
        card_type: CardType::Digimon,
        colors: &[
            Color::Red,
            Color::Blue,
            Color::Yellow,
            Color::Green,
            Color::Black,
            Color::Purple,
        ],
        level: CardNumber::new(5),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T535-TAMER",
        name: "Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::White],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static EQUAL: CardDef = CardDef {
        number: "T535-EQUAL",
        name: "Equal",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static MISSING: CardDef = CardDef {
        number: "T535-MISSING",
        name: "Missing",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static TYRANNO: CardDef = CardDef {
        number: "T535-TYRANNO",
        name: "メタルティラノモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static DELETE: CardDef = CardDef {
        number: "T535-DELETE",
        name: "Delete",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(ops_or_nothing(
                    ctx.all_digimons(Filter::your_digimon())
                        .into_iter()
                        .take(1)
                        .map(|iid| Op::Delete { iid })
                        .collect(),
                ))
            },
        })],
        ..CardDef::EMPTY
    };
    static READY: CardDef = CardDef {
        number: "T535-READY",
        name: "Ready",
        card_type: CardType::Option,
        colors: &[Color::White],
        play_cost: CardNumber::new(0),
        color_waiver: Some(|_| true),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(ops_or_nothing(
                    ctx.all_digimons(Filter::your_digimon())
                        .into_iter()
                        .map(|iid| Op::Unsuspend { iid })
                        .collect(),
                ))
            },
        })],
        ..CardDef::EMPTY
    };

    fn registry() -> Registry {
        Registry::new(vec![
            &READY, &CARD, &FILL, &SOURCE, &TAMER, &EQUAL, &MISSING, &TYRANNO, &DELETE,
        ])
    }

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|s| s.to_string()).collect())
    }
    fn base() -> Game {
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 100;
        for p in &mut g.players {
            p.deck = vec![FILL.number.into(); 20];
            p.security = vec![FILL.number.into(); 5];
        }
        g
    }
    fn compare_run(left: &Engine<'_>, right: &Engine<'_>, r: &Registry) {
        assert_eq!(
            serde_json::to_value(left.snapshot()).unwrap(),
            serde_json::to_value(right.snapshot()).unwrap()
        );
        assert_eq!(left.decision(), right.decision());
        assert_eq!(left.events(), right.events());
        for seat in 0..2 {
            assert_eq!(
                serde_json::to_value(crate::player_view(left.game(), seat, r).unwrap()).unwrap(),
                serde_json::to_value(crate::player_view(right.game(), seat, r).unwrap()).unwrap()
            );
            assert_eq!(
                left.event_log().project(EventViewer::Seat(seat)),
                right.event_log().project(EventViewer::Seat(seat))
            );
            let l: Vec<_> = left
                .completed_steps()
                .iter()
                .map(|step| {
                    (
                        &step.action,
                        step.actor,
                        step.turn_count,
                        step.events.project(EventViewer::Seat(seat)),
                    )
                })
                .collect();
            let r: Vec<_> = right
                .completed_steps()
                .iter()
                .map(|step| {
                    (
                        &step.action,
                        step.actor,
                        step.turn_count,
                        step.events.project(EventViewer::Seat(seat)),
                    )
                })
                .collect();
            assert_eq!(l, r);
        }
    }
    fn assert_projection(e: &Engine<'_>, r: &Registry) {
        let save = serde_json::to_vec(&e.snapshot()).unwrap();
        let restored = Engine::restore(serde_json::from_slice(&save).unwrap(), r);
        assert_eq!(e.decision(), restored.decision());
        if e.decision().is_some() {
            assert_eq!(
                serde_json::to_value(e.events()).unwrap(),
                serde_json::to_value(restored.events()).unwrap()
            );
        } else {
            assert!(restored.events().is_empty());
        }
        for seat in 0..2 {
            if e.decision().is_some() {
                assert_eq!(
                    e.event_log().project(EventViewer::Seat(seat)),
                    restored.event_log().project(EventViewer::Seat(seat))
                );
            }
            assert_eq!(
                serde_json::to_value(crate::player_view(e.game(), seat, r).unwrap()).unwrap(),
                serde_json::to_value(crate::player_view(restored.game(), seat, r).unwrap())
                    .unwrap()
            );
        }
    }
    fn answer<'a>(e: &mut Engine<'a>, r: &'a Registry, raw: Answer) -> StepResult {
        assert_projection(e, r);
        let a = if matches!(raw, Answer::Optional(None)) {
            raw
        } else {
            e.decision().unwrap().kind.selected_answer(raw)
        };
        let save = serde_json::to_vec(&e.snapshot()).unwrap();
        let mut restored = Engine::restore(serde_json::from_slice(&save).unwrap(), r);
        let result = e.resume(a.clone());
        assert_eq!(restored.resume(a), result);
        assert_eq!(
            serde_json::to_value(e.snapshot()).unwrap(),
            serde_json::to_value(restored.snapshot()).unwrap()
        );
        assert_eq!(
            serde_json::to_value(e.events()).unwrap(),
            serde_json::to_value(restored.events()).unwrap()
        );
        compare_run(e, &restored, r);
        assert_projection(e, r);
        result
    }
    fn finish<'a>(e: &mut Engine<'a>, r: &'a Registry, mut step: StepResult) {
        for _ in 0..80 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let k = e.decision().unwrap().kind.clone();
            let raw = match k.selection_kind() {
                DecisionKind::ChoosePendingEffect { .. } => Answer::Number(0),
                DecisionKind::OrderCards { selected, .. } => Answer::Indices(selected.clone()),
                DecisionKind::ChooseRevealedRoles { roles, .. } => {
                    common::greedy_role_answer(roles)
                }
                _ => crate::card_test_choices::first_complete_selection(&k),
            };
            step = answer(e, r, raw);
        }
        assert_eq!(step, StepResult::Idle);
        // Compare the completed action before checking an idle restore's intentionally empty feed.
        assert_projection(e, r);
    }
    fn act<'a>(e: &mut Engine<'a>, r: &'a Registry, a: Action) -> StepResult {
        assert!(
            crate::legal_actions(e.committed(), r).unwrap().contains(&a),
            "{a:?}"
        );
        let saved = serde_json::to_vec(&e.snapshot()).unwrap();
        let mut twin = Engine::restore(serde_json::from_slice(&saved).unwrap(), r);
        let result = e.act(a.clone());
        assert_eq!(twin.act(a), result);
        compare_run(e, &twin, r);
        result
    }
    fn present(g: &Game, n: &str) -> bool {
        g.players[0]
            .battle
            .iter()
            .any(|i| i.stack_top().is_some_and(|s| s == n))
    }

    #[test]
    fn evolution_suspends_all_dp_bearing_opponents_at_or_below_self() {
        let r = registry();
        let mut g = base();
        g.players[0].battle = vec![inst(1, &[TYRANNO.number])];
        g.players[0].hand = vec![CARD.number.into()];
        g.players[1].battle = vec![
            inst(10, &[FILL.number]),
            inst(11, &[EQUAL.number]),
            inst(12, &[SOURCE.number]),
            inst(13, &[MISSING.number]),
        ];
        let mut e = Engine::new(g, &r);
        let step = act(
            &mut e,
            &r,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
        );
        finish(&mut e, &r, step);
        assert_eq!(e.committed().memory, 7);
        assert!(
            e.committed().players[1]
                .battle
                .iter()
                .filter(|i| i.iid == 10 || i.iid == 11)
                .all(|i| i.suspended)
        );
        assert!(
            e.committed().players[1]
                .battle
                .iter()
                .filter(|i| i.iid == 12 || i.iid == 13)
                .all(|i| !i.suspended)
        );
    }
    #[test]
    fn opponent_dying_to_your_security_digimon_trashes_opponent_security() {
        let r = registry();
        let mut g = base();
        g.turn = 1;
        g.memory = -10;
        g.players[0].battle = vec![inst(1, &[CARD.number])];
        g.players[0].security = vec![SOURCE.number.into()];
        g.players[1].battle = vec![inst(2, &[FILL.number])];
        let mut e = Engine::new(g, &r);
        let step = act(
            &mut e,
            &r,
            Action::Attack {
                attacker: 2,
                target: crate::AttackTargetData::Player,
            },
        );
        finish(&mut e, &r, step);
        assert!(e.committed().players[1].battle.is_empty());
        assert_eq!(e.committed().players[1].security.len(), 4);
        assert_eq!(e.committed().memory, -10);
    }
    #[test]
    fn effect_deletion_does_not_trigger_and_own_battle_loss_only_pays_overflow() {
        let r = registry();
        let mut g = base();
        g.turn = 1;
        g.memory = -10;
        g.players[0].battle = vec![inst(1, &[CARD.number])];
        g.players[1].battle = vec![inst(2, &[FILL.number])];
        g.players[1].hand = vec![DELETE.number.into()];
        let mut e = Engine::new(g, &r);
        let step = act(
            &mut e,
            &r,
            Action::UseOption {
                player: 1,
                hand_idx: 0,
            },
        );
        finish(&mut e, &r, step);
        assert_eq!(e.committed().players[1].security.len(), 5);
        let mut g = base();
        g.players[0].battle = vec![inst(1, &[CARD.number])];
        g.players[1].battle = vec![inst(2, &[SOURCE.number]).with_suspended(true)];
        let mut e = Engine::new(g, &r);
        let step = act(
            &mut e,
            &r,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(2),
            },
        );
        finish(&mut e, &r, step);
        assert_eq!(e.committed().players[1].security.len(), 5);
        assert_eq!(e.committed().memory, 6);
    }
    #[test]
    fn counter_blast_is_free_and_runs_its_evolution_effect() {
        let r = registry();
        let mut g = base();
        g.turn = 1;
        g.memory = -10;
        g.players[0].battle = vec![inst(1, &[SOURCE.number])];
        g.players[0].hand = vec![CARD.number.into()];
        g.players[1].battle = vec![inst(2, &[EQUAL.number])];
        let mut e = Engine::new(g, &r);
        let step = act(
            &mut e,
            &r,
            Action::Attack {
                attacker: 2,
                target: crate::AttackTargetData::Player,
            },
        );
        finish(&mut e, &r, step);
        assert!(present(e.committed(), CARD.number));
        assert!(e.committed().players[1].battle[0].suspended);
        assert_eq!(e.committed().memory, -10);
    }

    #[test]
    fn printed_fields_and_all_formal_boxes_match_current_authority() {
        assert_eq!(CARD.number, "P-113");
        assert_eq!(CARD.name, "ラストティラノモンACE");
        assert_eq!(CARD.card_type, CardType::Digimon);
        assert_eq!(CARD.colors, &[Color::Green]);
        assert_eq!(CARD.play_cost, CardNumber::new(7));
        assert_eq!(CARD.level, CardNumber::new(6));
        assert_eq!(CARD.dp, CardNumber::new(12000));
        assert_eq!(CARD.form.as_trait(), Form::Mega.as_trait());
        assert_eq!(CARD.attribute.as_trait(), Attribute::Virus.as_trait());
        assert_eq!(CARD.traits, &[TypeTrait::CYBORG]);
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Green] && r.level == Some(5) && r.cost == 4)
        );
        assert_eq!(CARD.effect_texts.len(), 3);
        let b = CARD.effect_texts.iter().find(|b| b.id == "main-1").unwrap();
        assert_eq!(b.registrations, &[0]);
        assert_eq!(b.passive, &[PassiveEffectRef::Property(0)]);
        let b = CARD.effect_texts.iter().find(|b| b.id == "main-2").unwrap();
        assert_eq!(b.registrations, &[1]);
        assert!(b.passive.is_empty());
        let b = CARD.effect_texts.iter().find(|b| b.id == "main-3").unwrap();
        assert_eq!(b.registrations, &[2]);
        assert!(b.passive.is_empty());
    }
    #[test]
    fn two_actual_opponent_battle_deletions_spend_only_one_security_trash() {
        let r = registry();
        let mut g = base();
        g.turn = 1;
        g.memory = -10;
        g.players[0].battle = vec![inst(1, &[CARD.number])];
        g.players[0].security = vec![SOURCE.number.into(), SOURCE.number.into()];
        g.players[1].battle = vec![inst(2, &[FILL.number]), inst(3, &[FILL.number])];
        let mut e = Engine::new(g, &r);
        for attacker in [2, 3] {
            let step = act(
                &mut e,
                &r,
                Action::Attack {
                    attacker,
                    target: crate::AttackTargetData::Player,
                },
            );
            finish(&mut e, &r, step);
        }
        assert_eq!(e.committed().players[1].security.len(), 4);
        assert!(e.committed().players[1].battle.is_empty());
    }
    #[test]
    fn ace_suffix_is_not_part_of_the_rules_name() {
        let r = registry();
        let base = NameRef::test_exact("ラストティラノモン");
        let printed = r.read_registry().get(CARD.number).unwrap();
        assert!(base.matches(&printed));
        assert_eq!(CARD.name, "ラストティラノモンACE");
    }
}
