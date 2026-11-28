//! BT26-050 Rosemon: Burst Mode / ロゼモン：バーストモード — digimon; green / red; Lv.7; DP 15000; play cost None.
//! Form: 究極体; Attribute: データ種; Traits: 妖精型 / セイバーズ.
//! Digivolve: [{"colors": ["green"], "cost": 5, "level": 6}].
//! effect (en): [Special Digivolution Condition] [Digivolve] Lv.6 w/[DATA SQUAD] trait: Cost 5[Burst Digivolve] [Rosemon]: Cost 0 by returning 1 [Yoshino Fujieda] to the hand.
//! [When Digivolving] You may suspend 2 Digimon or Tamers. Then, 2 of your opponent's Digimon or Tamers can't unsuspend until their turn ends.[When Digivolving] [When Attacking] By returning 1 other suspended Digimon to the bottom of the deck, trash your opponent's top security card.
//! [DUAL Effect] ＜Use Req. ([DATA SQUAD] trait)＞ (Specified cards let you ignore color requirements.) [Main] Suspend 2 of your opponent's Digimon or Tamers. Then, until their turn ends, none of their suspended Digimon or Tamers can digivolve or unsuspend.
//! [DUAL Rule] ＜Arts Digivolve＞ (Instead of trashing after use, your cards may digivolve into this card without paying the cost.)
//! inherited_effect (en): none
//! security_effect (en): none
//! effect (ja): [特殊進化] 〔進化〕特徴「セイバーズ」を持つLv.6:コスト5〔バースト進化〕「ロゼモン」:「藤枝淑乃」1体を手札に戻すことで、コスト0
//! 【進化時】デジモン/テイマー2体をレストできる。その後、相手のターン終了まで、相手のデジモン/テイマー2体はアクティブにならない。【進化時】【アタック時】レスト状態の他のデジモン1体をデッキの下に戻すことで、相手のセキュリティを上から1枚破棄する。
//! [デュアル効果] ≪使用条件《特徴「セイバーズ」》≫（指定のカードで色条件を無視できる）【メイン】相手のデジモン/テイマー2体をレストさせる。その後、相手のターン終了まで、レスト状態の相手のデジモン/テイマー全ては進化できず、アクティブにならない。
//! [デュアルルール] ≪アーツ進化≫（使用後、破棄する代わりに自分のカードをこのカードにコストを支払わず進化できる）
//! inherited_effect (ja): none
//! security_effect (ja): none
//! effect (zh-Hant): 〔進化〕擁有「拯救隊」特徵Lv.6:消耗值5〔爆裂進化〕「薔薇獸」:將1隻「藤枝淑乃」放回手牌，消耗值0【進化時】可使2隻數碼寶貝/馴獸師休息。之後，在對方回合結束前，對方2隻數碼寶貝/馴獸師無法為活動狀態。【進化時】【攻擊時】將1隻其他休息狀態的數碼寶貝放回卡組下面，從對方安全區最上面廢除1張卡片。
//! [DUAL顔色]綠[DUAL消耗値]6《使用條件《「拯救隊」特徵》》（以指定的卡片可以無視顏色條件）【主要】使對方2隻數碼寶貝/馴獸師休息。之後，在對方回合結束前，對方全數休息狀態的數碼寶貝/馴獸師無法進化、無法為活動狀態。《技藝進化》（使用後，我方卡片不需耗費消耗值即可進化成這張卡片，而非廢除。）
//! inherited_effect (zh-Hant): none
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 〔进化〕拥有“拯救队”特征的Lv.6：费用5
//! 〔爆裂进化〕“蔷薇兽”：可将我方场上的1张“藤枝淑乃”放回到手牌中，并以费用0
//! 【进化时】可以将2只数码宝贝/驯兽师转换为休息状态。此后，直到对方的回合结束为止，对方的2只数码宝贝/驯兽师无法转换为活跃状态。
//! 【进化时】【攻击时】可将另1只休息状态的数码宝贝放回到卡组最下方，并丢弃对方安防区最上方的1张卡牌。
//! 选项：性感之唇
//! 《使用条件《特征“拯救队”》》（我方存在指定的卡牌可以无视颜色条件）
//! 【主要】将对方的2只数码宝贝/驯兽师转换为休息状态。此后，直到对方的回合结束为止，对方所有休息状态的数码宝贝/驯兽师无法进化，且无法转换为活跃状态。
//! inherited_effect (zh-Hans): none
//! security_effect (zh-Hans): none
//! Q&A: Q7052, Q7053, Q7054, Q7055.
use crate::card_query::catalog::bt26_050 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::bt26_050::*;
fn fields(ctx: &Ctx, opponent: bool) -> Vec<Iid> {
    (0..2)
        .filter(|p| !opponent || *p != ctx.controller)
        .flat_map(|p| ctx.game.battle(p))
        .filter(|i| {
            top_card_def(ctx.game, ctx.registry, i.iid())
                .is_some_and(|d| d.is_digimon() || d.is_tamer())
        })
        .map(|i| i.iid())
        .collect()
}
fn lock(ctx: &Ctx) -> RunResult {
    Ok(ops_or_nothing(
        ctx.pick_from_iids_prompt(fields(ctx, true), 2, 2, &LOCK)?
            .into_iter()
            .map(|iid| Op::Restrict {
                iid,
                restriction: Restriction::Unsuspend,
                duration: until_their_turn_end(ctx),
            })
            .collect(),
    ))
}
fn evolve(ctx: &Ctx) -> RunResult {
    let ops = Simultaneous::Suspend {
        targets: ctx.pick_from_iids_or_none_prompt(fields(ctx, false), 2, &SUSPEND)?,
    }
    .into_ops();
    if ops.is_empty() {
        lock(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, |ctx, _| lock(ctx)))
    }
}
static PAY: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&COST),
    payment: CostPlan::One(CostPart::ReturnFieldToDeckBottom {
        may_decline: false,
        candidates: |ctx| {
            ctx.all_digimons(
                Filter::any_digimon()
                    .suspended(true)
                    .exclude(ctx.self_iid.clone()),
            )
        },
        prompt: &RETURN,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        Ok(Outcome::Sequence(vec![Op::TrashSecurityTop {
            player: 1 - ctx.controller,
            n: 1,
        }]))
    }),
});
fn whole_lock(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(
        [Restriction::Digivolve, Restriction::Unsuspend]
            .into_iter()
            .map(|restriction| Op::AddTimedFieldRestriction {
                controller: ctx.controller,
                restriction,
                side: AuraSide::Opponent,
                recipient: FieldRecipient::Suspended,
                duration: until_their_turn_end(ctx),
            })
            .collect(),
    ))
}
fn dual(ctx: &Ctx) -> RunResult {
    let ops = Simultaneous::Suspend {
        targets: ctx.pick_from_iids_prompt(fields(ctx, true), 2, 2, &DUAL_SUSPEND)?,
    }
    .into_ops();
    if ops.is_empty() {
        whole_lock(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, |ctx, _| whole_lock(ctx)))
    }
}
fn use_requirement(card: &FieldCard<'_>) -> bool {
    (card.is_digimon() || card.is_tamer()) && query::USE_DS.matches(card)
}

pub static CARD: CardDef = CardDef {
    number: "BT26-050",
    name: "ロゼモン：バーストモード",
    card_type: CardType::Digimon,
    colors: &[Color::Green, Color::Red],
    level: CardNumber::new(7),
    dp: CardNumber::new(15000),
    form: Form::Mega,
    attribute: Attribute::Data,
    traits: &[TypeTrait::FAIRY, TypeTrait::DATA_SQUAD],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(6),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            traits: &["セイバーズ"],
            level: Some(6),
            cost: 5,
            ..DigivolveReq::EMPTY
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
                "[When Digivolving] You may suspend 2 Digimon or Tamers. Then, 2 of your opponent's Digimon or Tamers can't unsuspend until their turn ends.",
                "【進化時】デジモン/テイマー2体をレストできる。その後、相手のターン終了まで、相手のデジモン/テイマー2体はアクティブにならない。",
                "【進化時】可使2隻數碼寶貝/馴獸師休息。之後，在對方回合結束前，對方2隻數碼寶貝/馴獸師無法為活動狀態。",
                "【进化时】可以将2只数码宝贝/驯兽师转换为休息状态。此后，直到对方的回合结束为止，对方的2只数码宝贝/驯兽师无法转换为活跃状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving] [When Attacking]",
                "【進化時】【アタック時】",
                "【進化時】【攻擊時】",
                "【进化时】【攻击时】",
            )),
            text: PromptText::new(
                "[When Digivolving] [When Attacking] By returning 1 other suspended Digimon to the bottom of the deck, trash your opponent's top security card.",
                "【進化時】【アタック時】レスト状態の他のデジモン1体をデッキの下に戻すことで、相手のセキュリティを上から1枚破棄する。",
                "【進化時】【攻擊時】將1隻其他休息狀態的數碼寶貝放回卡組下面，從對方安全區最上面廢除1張卡片。",
                "【进化时】【攻击时】可将另1只休息状态的数码宝贝放回到卡组最下方，并丢弃对方安防区最上方的1张卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "dual-main",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] Suspend 2 of your opponent's Digimon or Tamers. Then, until their turn ends, none of their suspended Digimon or Tamers can digivolve or unsuspend.",
                "【メイン】相手のデジモン/テイマー2体をレストさせる。その後、相手のターン終了まで、レスト状態の相手のデジモン/テイマー全ては進化できず、アクティブにならない。",
                "【主要】使對方2隻數碼寶貝/馴獸師休息。之後，在對方回合結束前，對方全數休息狀態的數碼寶貝/馴獸師無法進化、無法為活動狀態。",
                "【主要】将对方的2只数码宝贝/驯兽师转换为休息状态。此后，直到对方的回合结束为止，对方所有休息状态的数码宝贝/驯兽师无法进化，且无法转换为活跃状态。",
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
                run: |ctx| evolve(ctx),
            },
        ),
        Effect::staged(
            When::WhenDigivolvingOrAttacking,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &PAY,
            },
        ),
    ],
    burst: Some(BurstReq {
        from_name: "ロゼモン",
        return_tamer: "藤枝淑乃",
        cost: 0,
    }),
    properties: &[Property::ArtsDigivolve],
    use_requirement: Some(use_requirement),
    dual: Some(DualSide {
        name: "アギシャンレーヴル",
        colors: &[Color::Green],
        use_cost: CardNumber::new(6),
        option_effect: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| dual(ctx),
        })],
    }),
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state_selection_test_support::{answer, input};
    static FILL: CardDef = CardDef {
        number: "T538-050-FILL",
        name: "Fill",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T538-050-HOST",
        name: "Host",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(5),
        traits: &[TypeTrait::SHAMAN, TypeTrait::TB, TypeTrait::TS],
        ..CardDef::EMPTY
    };
    static DELETE: CardDef = CardDef {
        number: "T538-050-DELETE",
        name: "Delete",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(Outcome::Sequence(vec![Op::Delete {
                        iid: ctx.game.test_reference(1),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    fn setup(seat: Pid) -> Game {
        let mut g = Game::new();
        g.turn = seat;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = if seat == 0 { 10 } else { -10 };
        g.next_iid = 100;
        for p in &mut g.players {
            p.deck = vec![FILL.number.into(); 12];
            p.security = vec![SecCard::down(FILL.number.into()); 5];
        }
        g
    }
    fn finish<'r>(e: &mut Engine<'r>, r: &'r Registry, mut step: StepResult, accept: bool) {
        for _ in 0..48 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let d = e.decision().expect("actual pause");
            let choice = if matches!(d.kind, DecisionKind::ChoosePendingEffect { .. }) {
                Answer::Number(0)
            } else if d.prompt.intent == PickIntent::Block {
                Answer::Iids(vec![])
            } else if !accept && matches!(d.kind, DecisionKind::Optional { .. }) {
                Answer::Optional(None)
            } else {
                crate::card_test_choices::first_complete_selection(&d.kind)
            };
            step = answer(e, r, choice);
        }
        assert_eq!(step, StepResult::Idle);
    }

    static ROSE: CardDef = CardDef {
        number: "T538-050-ROSE",
        name: "ロゼモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        traits: &[TypeTrait::DATA_SQUAD],
        ..CardDef::EMPTY
    };
    static YOSHINO: CardDef = CardDef {
        number: "T538-050-YOSHINO",
        name: "藤枝淑乃",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        traits: &[TypeTrait::DATA_SQUAD],
        ..CardDef::EMPTY
    };
    static SUSPENDER: CardDef = CardDef {
        number: "T538-050-SUSPENDER",
        name: "Suspend",
        card_type: CardType::Digimon,
        dp: CardNumber::new(3000),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(Outcome::Sequence(vec![Op::Suspend {
                        iid: ctx.game.test_reference(22),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    fn registry() -> Registry {
        Registry::new(vec![
            &CARD, &FILL, &HOST, &DELETE, &ROSE, &YOSHINO, &SUSPENDER,
        ])
    }
    #[test]
    fn dual_locks_mixed_suspended_fields_including_a_target_suspended_later() {
        let r = registry();
        for seat in 0..2 {
            let mut g = setup(seat);
            g.players[seat].battle = vec![
                Instance::new(1, vec![YOSHINO.number.into()]),
                Instance::new(2, vec![SUSPENDER.number.into()]),
            ];
            g.players[seat].hand = vec![CARD.number.into()];
            g.players[1 - seat].battle = vec![
                Instance::new(20, vec![YOSHINO.number.into()]),
                Instance::new(21, vec![HOST.number.into()]),
                Instance::new(22, vec![HOST.number.into()]),
            ];
            let mut e = Engine::new(g, &r);
            let step = input(
                &mut e,
                &r,
                Ok(Action::UseOption {
                    player: seat,
                    hand_idx: 0,
                }),
            );
            finish(&mut e, &r, step, true);
            assert_eq!(e.committed().memory, if seat == 0 { 4 } else { -4 });
            let b = CardBoard::test_full(e.game(), seat);
            assert!(b.restricted(&r, &b.test_reference(20), Restriction::Digivolve));
            assert!(b.restricted(&r, &b.test_reference(21), Restriction::Unsuspend));
            assert!(!b.restricted(&r, &b.test_reference(22), Restriction::Digivolve));
            let step = input(&mut e, &r, Ok(Action::ActivateMain { iid: 2 }));
            finish(&mut e, &r, step, true);
            let b = CardBoard::test_full(e.game(), seat);
            assert!(b.restricted(&r, &b.test_reference(22), Restriction::Digivolve));
            assert!(b.restricted(&r, &b.test_reference(22), Restriction::Unsuspend));
        }
    }
    #[test]
    fn burst_returns_the_named_tamer_pays_zero_and_has_independent_suspend_and_lock() {
        let r = registry();
        for seat in 0..2 {
            let mut g = setup(seat);
            g.players[seat].battle = vec![
                Instance::new(1, vec![ROSE.number.into()]),
                Instance::new(2, vec![YOSHINO.number.into()]),
            ];
            g.players[seat].hand = vec![CARD.number.into()];
            g.players[1 - seat].battle = vec![
                Instance::new(20, vec![YOSHINO.number.into()]),
                Instance::new(21, vec![HOST.number.into()]),
            ];
            let mut e = Engine::new(g, &r);
            let step = input(
                &mut e,
                &r,
                Ok(Action::BurstDigivolve {
                    player: seat,
                    hand_idx: 0,
                    target: 1,
                    tamer: 2,
                }),
            );
            finish(&mut e, &r, step, false);
            assert_eq!(e.committed().memory, if seat == 0 { 10 } else { -10 });
            assert_eq!(
                e.committed().players[seat].battle[0]
                    .stack_top()
                    .map(String::as_str),
                Some(CARD.number)
            );
            assert!(
                e.committed().players[seat]
                    .hand
                    .iter()
                    .any(|c| c.as_str() == YOSHINO.number)
            );
            let b = CardBoard::test_full(e.game(), seat);
            assert!(b.restricted(&r, &b.test_reference(20), Restriction::Unsuspend));
        }
    }
    #[test]
    fn attack_returns_another_suspended_digimon_as_payment_then_trashes_security() {
        let r = registry();
        for seat in 0..2 {
            let mut g = setup(seat);
            g.players[seat].battle = vec![Instance::new(1, vec![CARD.number.into()])];
            let mut other = Instance::new(20, vec![HOST.number.into()]);
            other.suspended = true;
            g.players[1 - seat].battle = vec![other];
            g.players[1 - seat].security = vec![SecCard::down(YOSHINO.number.into()); 5];
            let mut e = Engine::new(g, &r);
            let step = input(
                &mut e,
                &r,
                Ok(Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Player,
                }),
            );
            finish(&mut e, &r, step, true);
            assert!(e.committed().players[1 - seat].battle.is_empty());
            assert_eq!(e.committed().players[1 - seat].security.len(), 3);
            assert_eq!(
                e.committed().players[1 - seat].deck[0].as_str(),
                HOST.number
            );
        }
    }
    static NORMAL_EVOLUTION: CardDef = CardDef {
        number: "T538-050-NORMAL-EVO",
        name: "Normal evolution",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 1,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static SPIRIT_EVOLUTION: CardDef = CardDef {
        number: "T538-050-SPIRIT-EVO",
        name: "Spirit evolution",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        digivolve: &[DigivolveReq {
            colors: &[Color::Blue],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        }],
        digivolve_onto_tamer: &[SpiritEvolution {
            method: TamerEvolutionMethod::TreatAsDigimon { level: 3 },
            color: Some(Color::Blue),
            cost: SpiritCost::PrintedLine,
            ..SpiritEvolution::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static TRY_UNSUSPEND: CardDef = CardDef {
        number: "T538-050-TRY-UNSUSPEND",
        name: "Unsuspend partner",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(Outcome::Sequence(vec![Op::Unsuspend {
                        iid: ctx.game.test_reference(20),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    #[test]
    fn actual_dual_lock_blocks_normal_and_tamer_spirit_evolution_and_unsuspend_then_expires() {
        let r = Registry::new(vec![
            &CARD,
            &FILL,
            &HOST,
            &YOSHINO,
            &NORMAL_EVOLUTION,
            &SPIRIT_EVOLUTION,
            &TRY_UNSUSPEND,
        ]);
        for seat in 0..2 {
            let opp = 1 - seat;
            let mut g = setup(seat);
            g.players[seat].battle = vec![Instance::new(1, vec![YOSHINO.number.into()])];
            g.players[seat].hand = vec![CARD.number.into()];
            g.players[opp].battle = vec![
                Instance::new(20, vec![YOSHINO.number.into()]),
                Instance::new(21, vec![FILL.number.into()]),
                Instance::new(22, vec![TRY_UNSUSPEND.number.into()]),
            ];
            g.players[opp].hand = vec![
                SPIRIT_EVOLUTION.number.into(),
                NORMAL_EVOLUTION.number.into(),
            ];
            let mut e = Engine::new(g, &r);
            let step = input(
                &mut e,
                &r,
                Ok(Action::UseOption {
                    player: seat,
                    hand_idx: 0,
                }),
            );
            finish(&mut e, &r, step, false);
            let step = input(&mut e, &r, Ok(Action::Pass));
            finish(&mut e, &r, step, false);
            assert_eq!(e.committed().turn, opp);
            let spirit = Action::Digivolve {
                player: opp,
                hand_idx: 0,
                target: 20,
            };
            let normal = Action::Digivolve {
                player: opp,
                hand_idx: 1,
                target: 21,
            };
            let allowed = crate::legal_actions(e.game(), &r).expect("locked public actions");
            assert!(!allowed.contains(&spirit));
            assert!(!allowed.contains(&normal));
            let step = input(&mut e, &r, Ok(Action::ActivateMain { iid: 22 }));
            finish(&mut e, &r, step, false);
            assert!(
                e.committed().players[opp]
                    .battle
                    .iter()
                    .find(|i| i.iid == 20)
                    .expect("locked Tamer")
                    .suspended,
                "actual unsuspend effect is refused while its holder is suspended and locked"
            );
            for _ in 0..2 {
                let step = input(&mut e, &r, Ok(Action::Pass));
                finish(&mut e, &r, step, false);
            }
            assert_eq!(e.committed().turn, opp);
            let allowed = crate::legal_actions(e.game(), &r).expect("post-expiry actions");
            assert!(allowed.contains(&spirit));
            assert!(allowed.contains(&normal));
            assert_eq!(input(&mut e, &r, Ok(spirit)), StepResult::Idle);
            assert_eq!(
                e.committed().players[opp]
                    .battle
                    .iter()
                    .find(|i| i.iid == 20)
                    .expect("spirit")
                    .stack_top()
                    .map(String::as_str),
                Some(SPIRIT_EVOLUTION.number)
            );
            let normal = Action::Digivolve {
                player: opp,
                hand_idx: e.committed().players[opp]
                    .hand
                    .iter()
                    .position(|card| card.as_str() == NORMAL_EVOLUTION.number)
                    .expect("still-held normal evolution"),
                target: 21,
            };
            assert_eq!(input(&mut e, &r, Ok(normal)), StepResult::Idle);
            assert_eq!(
                e.committed().players[opp]
                    .battle
                    .iter()
                    .find(|i| i.iid == 21)
                    .expect("normal evolution")
                    .stack_top()
                    .map(String::as_str),
                Some(NORMAL_EVOLUTION.number)
            );
        }
    }
}
