//! EX13-060 Alphamon / アルファモン — digimon; black / yellow; Lv.6; DP 13000; play cost 13.
//! Form: Mega; Attribute: Vaccine; Traits: 聖騎士型 / X抗体 / ロイヤルナイツ / クロニクル.
//! Digivolve: [{"colors": ["black", "yellow"], "cost": 5, "level": 5}].
//! effect (en): [Special Digivolution Condition] [Digivolve] [Grademon]/Lv.5 w/[Chronicle] trait: Cost 4
//! [When Digivolving] 1 of your opponent's Digimon gets -8000 DP until their turn ends. Then, if they have 5 or more memory, gain 2 memory.[Your Turn] [Once Per Turn] When any of your [Chronicle] trait Digimon or Tamers are played, 1 of your Digimon may attack. Then, you may activate 1 of this Digimon's [When Digivolving] effects.[End of Your Turn] [Once Per Turn] You may play 1 [Chronicle] trait card without [Alphamon] in its name from your hand with the cost reduced by 6. It gains ＜Rush＞ for the turn.
//! [Special Play Condition] Assembly -5: Lv.5 × Lv.4 × Lv.3, all w/[Chronicle] trait
//! inherited_effect (en): none
//! security_effect (en): none
//! effect (ja): [特殊進化] 〔進化〕「グレイドモン」/特徴「クロニクル」を持つLv.5:コスト4
//! 【進化時】相手のターン終了まで、相手のデジモン1体をDP-8000。その後、メモリーが相手側の5以上なら、メモリー+2。【自分のターン】[ターン1回]特徴「クロニクル」を持つ自分のデジモン/テイマーが登場したとき、自分のデジモン1体でアタックできる。その後、このデジモンの【進化時】効果1つを発揮できる。【自分のターン終了時】[ターン1回]自分の手札から、名称に「アルファモン」を含まず、特徴「クロニクル」を持つカード1枚を支払うコスト-6で登場できる。ターン終了まで、この効果で登場したデジモンは≪速攻≫を得る。
//! [特殊登場] アセンブリ-5:特徴「クロニクル」を持つ、Lv.5×Lv.4×Lv.3
//! inherited_effect (ja): none
//! security_effect (ja): none
//! effect (zh-Hant): 〔進化〕「等級獸」/擁有「編年史」特徵Lv.5:消耗值4【進化時】在對方回合結束前，對方1隻數碼寶貝的DP值-8000。之後，若記憶體在對方的5以上，記憶體+2。【我方回合】［每回合1次］我方擁有「編年史」特徵的數碼寶貝/馴獸師登場時，可以使用我方1隻數碼寶貝進行攻擊。之後，可以發揮此數碼寶貝1項【進化時】的效果。【我方回合結束時】［每回合1次］從我方手牌中，1張名稱不包含「阿爾法獸」擁有「編年史」特徵的卡片耗費登場消耗值-6即可登場。在回合結束前，以此效果登場的數碼寶貝獲得《速攻》。集結-5:擁有「編年史」特徵Lv.5×Lv.4×Lv.3
//! inherited_effect (zh-Hant): -
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 〔进化〕“等级兽”/拥有“Chronicle”特征的Lv.5：费用4
//! 【进化时】直到对方的回合结束为止，对方1只数码宝贝的DP-8000。此后，若内存值为对方的5或更多，则内存值+2。
//! 【我方的回合】[每回合1次]当我方拥有“Chronicle”特征的数码宝贝/驯兽师登场时，可以用我方的1只数码宝贝进行攻击。此后，可以发动此数码宝贝的1个【进化时】效果。
//! 【我方的回合结束时】[每回合1次]可以从我方的手牌中，以需支付的费用-6登场1张名称中不包含“阿尔法兽”且拥有“Chronicle”特征的卡牌。直到回合结束为止，通过此效果登场的数码宝贝获得《速攻》效果。
//! 【组装-5：拥有“Chronicle”特征，且Lv.5×Lv.4×Lv.3】
//! inherited_effect (zh-Hans): none
//! security_effect (zh-Hans): none
//! Q&A: Q7392, Q7393, Q7394, Q7395, Q7396.
use crate::card_query::catalog::ex13_060 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::ex13_060::*;

fn memory(ctx: &Ctx) -> RunResult {
    Ok(if ctx.memory_for(1 - ctx.controller) >= 5 {
        Outcome::Sequence(vec![Op::GainMemory {
            player: ctx.controller,
            delta: 2,
        }])
    } else {
        Outcome::Nothing
    })
}
fn debuff(ctx: &Ctx) -> RunResult {
    let ops = ctx
        .pick_digimon_prompt(Filter::opponent_digimon(), false, &REDUCE)?
        .into_iter()
        .map(|iid| Op::ModifyDp {
            iid,
            delta: -8000,
            duration: until_their_turn_end(ctx),
        })
        .collect::<Vec<_>>();
    if ops.is_empty() {
        memory(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, |ctx, _| memory(ctx)))
    }
}
fn invoke(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !ctx.has_invocable_held_effect(&me, When::WhenDigivolving)
        || !ctx.pick_yesno_prompt(&INVOKE)?
    {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::ActivateEffectBox {
        target_iid: me,
        invocation: EffectInvocation {
            as_this_effect: None,
            all_boxes: false,
            under_card: None,
            optional: false,
        },
        when: When::WhenDigivolving,
        include_under: false,
        only_bottom: false,
        only_top_under: false,
    }]))
}
fn played(ctx: &ActivationCtx) -> RunResult {
    if !ctx.activation_gate(&REACT_GATE)? {
        return Ok(Outcome::Nothing);
    }
    let attackers = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|iid| ctx.can_effect_attack(iid, OptionalAttackScope::Any))
        .collect();
    let Some(attacker) = ctx
        .pick_from_iids_prompt(attackers, 0, 1, &ATTACK)?
        .into_iter()
        .next()
    else {
        return invoke(ctx);
    };
    Ok(Outcome::then_sequence(
        vec![Op::ForceAttack {
            attacker,
            end_of_turn: false,
            suspend: true,
            digimon_only: false,
        }],
        |ctx, _| invoke(ctx),
    ))
}
static PLAYED: EffectBox = EffectBox {
    turn: TurnScope::YourTurn,
    active_at: EffectLocation::Top,
    uses_per_turn: 1,
    condition: Some(EffectCondition::AtTrigger(|ctx| {
        ctx.event.plays().iter().any(|p| {
            p.player == ctx.controller
                && (p.is_digimon || p.is_tamer)
                && p.facts
                    .as_ref()
                    .is_some_and(|f| f.matches_trait(&query::PLAYED))
        })
    })),
    run: played,
};
fn end_turn(ctx: &ActivationCtx) -> RunResult {
    let mut ops = Vec::new();
    common::gated_play_or_use_discounted(
        ctx,
        &mut ops,
        common::PlayUsePermission::PlayOnly,
        |c| query::PLAY_CHRONICLE.matches(&c) && !c.matches_name(&query::NOT_ALPHA),
        6,
        &PLAY_GATE,
        &PLAY,
    )?;
    if ops.is_empty() {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::then_sequence(ops, |ctx, applied| {
        Ok(ops_or_nothing(
            applied
                .played()
                .iter()
                .filter(|iid| {
                    top_card_def(ctx.game, ctx.registry, *iid).is_some_and(|c| c.is_digimon())
                })
                .cloned()
                .map(|iid| Op::GrantKeyword {
                    targets: vec![iid],
                    keyword: Kw::Rush,
                    duration: Duration::ThisTurn,
                })
                .collect(),
        ))
    }))
}

pub static CARD: CardDef = CardDef {
    number: "EX13-060",
    name: "アルファモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Yellow],
    level: CardNumber::new(6),
    dp: CardNumber::new(13000),
    play_cost: CardNumber::new(13),
    form: Form::Mega,
    attribute: Attribute::Vaccine,
    traits: &[
        TypeTrait::HOLY_WARRIOR,
        TypeTrait::X_ANTIBODY,
        TypeTrait::ROYAL_KNIGHT,
        TypeTrait::CHRONICLE,
    ],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 5,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            name_exact: Some("グレイドモン"),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(5),
            traits: &["クロニクル"],
            cost: 4,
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
                "[When Digivolving] 1 of your opponent's Digimon gets -8000 DP until their turn ends. Then, if they have 5 or more memory, gain 2 memory.",
                "【進化時】相手のターン終了まで、相手のデジモン1体をDP-8000。その後、メモリーが相手側の5以上なら、メモリー+2。",
                "【進化時】在對方回合結束前，對方1隻數碼寶貝的DP值-8000。之後，若記憶體在對方的5以上，記憶體+2。",
                "【进化时】直到对方的回合结束为止，对方1只数码宝贝的DP-8000。此后，若内存值为对方的5或更多，则内存值+2。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn] [Once Per Turn]",
                "【自分のターン】[ターン1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn] [Once Per Turn] When any of your [Chronicle] trait Digimon or Tamers are played, 1 of your Digimon may attack. Then, you may activate 1 of this Digimon's [When Digivolving] effects.",
                "【自分のターン】[ターン1回]特徴「クロニクル」を持つ自分のデジモン/テイマーが登場したとき、自分のデジモン1体でアタックできる。その後、このデジモンの【進化時】効果1つを発揮できる。",
                "【我方回合】［每回合1次］我方擁有「編年史」特徵的數碼寶貝/馴獸師登場時，可以使用我方1隻數碼寶貝進行攻擊。之後，可以發揮此數碼寶貝1項【進化時】的效果。",
                "【我方的回合】[每回合1次]当我方拥有“Chronicle”特征的数码宝贝/驯兽师登场时，可以用我方的1只数码宝贝进行攻击。此后，可以发动此数码宝贝的1个【进化时】效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[3],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Your Turn] [Once Per Turn]",
                "【自分のターン終了時】[ターン1回]",
                "【我方回合結束時】［每回合1次］",
                "【我方的回合结束时】[每回合1次]",
            )),
            text: PromptText::new(
                "[End of Your Turn] [Once Per Turn] You may play 1 [Chronicle] trait card without [Alphamon] in its name from your hand with the cost reduced by 6. It gains ＜Rush＞ for the turn.",
                "【自分のターン終了時】[ターン1回]自分の手札から、名称に「アルファモン」を含まず、特徴「クロニクル」を持つカード1枚を支払うコスト-6で登場できる。ターン終了まで、この効果で登場したデジモンは≪速攻≫を得る。",
                "【我方回合結束時】［每回合1次］從我方手牌中，1張名稱不包含「阿爾法獸」擁有「編年史」特徵的卡片耗費登場消耗值-6即可登場。在回合結束前，以此效果登場的數碼寶貝獲得《速攻》。",
                "【我方的回合结束时】[每回合1次]可以从我方的手牌中，以需支付的费用-6登场1张名称中不包含“阿尔法兽”且拥有“Chronicle”特征的卡牌。直到回合结束为止，通过此效果登场的数码宝贝获得《速攻》效果。",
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
                run: |ctx| debuff(ctx),
            },
        ),
        PLAYED.at(When::WhenPlayed),
        PLAYED.at(When::WhenTamerPlayed),
        Effect::new(
            When::EndOfTurn,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: end_turn,
            },
        ),
    ],
    assembly: Some(AssemblyReq {
        discount: 5,
        distinct_names: false,
        materials: AssemblyMaterials::Slots(&[
            AssemblySlot {
                level: Some(5),
                count: 1,
                is: |c| query::MATERIAL.matches(&c),
            },
            AssemblySlot {
                level: Some(4),
                count: 1,
                is: |c| query::MATERIAL.matches(&c),
            },
            AssemblySlot {
                level: Some(3),
                count: 1,
                is: |c| query::MATERIAL.matches(&c),
            },
        ]),
    }),
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state_selection_test_support::{answer, input};
    const fn body(number: &'static str, name: &'static str, level: u8) -> CardDef {
        CardDef {
            number,
            name,
            card_type: CardType::Digimon,
            colors: &[],
            level: CardNumber::new(level),
            dp: CardNumber::new(3000),
            ..CardDef::EMPTY
        }
    }
    static FILL: CardDef = CardDef {
        colors: &[Color::Purple],
        ..body("T541-EGG-FILL", "Fill", 3)
    };
    static SEC: CardDef = CardDef {
        number: "T541-EGG-SEC",
        card_type: CardType::Tamer,
        ..CardDef::EMPTY
    };
    fn setup(actor: Pid) -> Game {
        let mut game = Game::new();
        game.turn = actor;
        game.phase = Phase::Main;
        game.turn_count = 5;
        game.memory = if actor == 0 { 10 } else { -10 };
        game.next_iid = 100;
        for player in &mut game.players {
            player.deck = vec![FILL.number.into(); 24];
            player.security = vec![SecCard::down(SEC.number.into()); 5];
        }
        game
    }

    #[derive(Clone, Copy)]
    struct Choices {
        attack: bool,
        invoke: bool,
        play: bool,
        observe: bool,
    }
    const YES: Choices = Choices {
        attack: true,
        invoke: true,
        play: true,
        observe: true,
    };
    fn drive<'r>(e: &mut Engine<'r>, r: &'r Registry, mut step: StepResult, c: Choices) {
        for _ in 0..128 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let d = e.decision().unwrap();
            let k = d.kind.selection_kind();
            let frame = d
                .prompt
                .effect_ref
                .as_ref()
                .map(|f| (f.card.as_str(), f.id.as_str()));
            let label = d.prompt.label.as_ref().map_or("", |l| l.en.as_ref());
            let choice = if frame == Some(("EX13-060", "main-3"))
                && !c.play
                && matches!(d.kind, DecisionKind::Optional { .. })
            {
                Answer::Optional(None)
            } else if d.prompt.intent == PickIntent::Block {
                Answer::Iids(vec![])
            } else if let DecisionKind::ChooseReaction { options } = k {
                Answer::Number(options.len() as i32)
            } else if let DecisionKind::ChoosePendingEffect { options } = k {
                let permitted = |o: &crate::PendingEffectView| match o
                    .effect_ref
                    .as_ref()
                    .map(|f| (f.card.as_str(), f.id.as_str()))
                {
                    Some(("EX13-060", "main-2")) => c.observe,
                    Some(("EX13-060", "main-3")) => c.play,
                    _ => true,
                };
                let take = options
                    .iter()
                    .position(|o| {
                        permitted(o)
                            && o.effect_ref
                                .as_ref()
                                .is_some_and(|f| f.card == CARD.number && f.id == "main-2")
                    })
                    .or_else(|| options.iter().position(permitted));
                Answer::Number(take.unwrap_or(options.len()) as i32)
            } else if matches!(k, DecisionKind::YesNo | DecisionKind::Confirm) {
                let yes = match frame {
                    Some(("EX13-060", "main-2")) => {
                        if label.starts_with("Activate 1") {
                            c.invoke
                        } else {
                            c.observe
                        }
                    }
                    Some(("EX13-060", "main-3")) => c.play,
                    Some(("EX13-057", "main-2")) => false,
                    _ => true,
                };
                Answer::Bool(yes)
            } else if let DecisionKind::ChooseDigimon { options, min, .. } = k {
                if frame == Some(("EX13-060", "main-2")) && *min == 0 && !c.attack {
                    Answer::Iids(vec![])
                } else if let Some(iid) = options.iter().max() {
                    Answer::Iids(vec![*iid])
                } else {
                    Answer::Iids(vec![])
                }
            } else if let DecisionKind::ChooseMode {
                labels, decline, ..
            } = k
            {
                Answer::Number((0..labels.len()).find(|i| Some(*i) != *decline).unwrap() as i32)
            } else if let DecisionKind::OrderCards {
                options,
                constraints,
                ..
            } = k
            {
                let order = (0..options.len()).collect::<Vec<_>>();
                Answer::Indices(constraints.complete_order(&order, &order).unwrap())
            } else {
                crate::card_test_choices::first_complete_selection(&d.kind)
            };
            let choice = if matches!(d.kind, DecisionKind::Optional { .. })
                && !matches!(choice, Answer::Optional(_))
            {
                Answer::Optional(Some(Box::new(choice)))
            } else {
                choice
            };
            step = answer(e, r, choice);
        }
        assert_eq!(step, StepResult::Idle, "{:?}", e.decision());
    }
    const SOURCE: CardDef = CardDef {
        colors: &[Color::Black],
        ..body("T541-060-SOURCE", "Source", 5)
    };
    static CHRONICLE_SOURCE: CardDef = CardDef {
        number: "T541-060-CHR-SOURCE",
        traits: &[TypeTrait::CHRONICLE],
        ..SOURCE
    };
    static NAMED_SOURCE: CardDef = CardDef {
        number: "T541-060-NAME-SOURCE",
        name: "グレイドモン",
        colors: &[Color::Purple],
        ..SOURCE
    };
    const ENEMY: CardDef = CardDef {
        play_cost: CardNumber::new(10),
        dp: CardNumber::new(25000),
        ..body("T541-060-ENEMY", "Enemy", 6)
    };
    static SMALL_ENEMY: CardDef = CardDef {
        number: "T541-060-SMALL-ENEMY",
        dp: CardNumber::new(6000),
        effects: &[Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(Outcome::Sequence(vec![Op::GainMemory {
                        player: ctx.controller,
                        delta: 2,
                    }]))
                },
            },
        )],
        ..ENEMY
    };
    const CHILD: CardDef = CardDef {
        traits: &[TypeTrait::CHRONICLE],
        play_cost: CardNumber::new(0),
        ..body("T541-060-CHILD", "Child", 3)
    };
    static TAMER: CardDef = CardDef {
        number: "T541-060-TAMER",
        card_type: CardType::Tamer,
        level: CardNumber::ABSENT,
        dp: CardNumber::ABSENT,
        ..CHILD
    };
    static WRONG: CardDef = CardDef {
        number: "T541-060-WRONG",
        traits: &[],
        ..CHILD
    };
    static OPTION: CardDef = CardDef {
        number: "T541-060-OPTION",
        card_type: CardType::Option,
        level: CardNumber::ABSENT,
        dp: CardNumber::ABSENT,
        ..CHILD
    };
    static ALPHA_NAME: CardDef = CardDef {
        number: "T541-060-ALPHA-NAME",
        name: "アルファモン：王竜剣",
        ..CHILD
    };
    static DISCOUNT_CHILD: CardDef = CardDef {
        number: "T541-060-DISCOUNT-CHILD",
        play_cost: CardNumber::new(8),
        ..CHILD
    };
    #[test]
    fn real_normal_or_special_evolution_reduces_dp_and_checks_memory_before_dp_zero_deletion() {
        let registry = Registry::new(vec![
            &CARD,
            &SOURCE,
            &CHRONICLE_SOURCE,
            &NAMED_SOURCE,
            &ENEMY,
            &SMALL_ENEMY,
            &FILL,
            &SEC,
        ]);
        for seat in 0..2 {
            for (source, cost) in [(&SOURCE, 5), (&CHRONICLE_SOURCE, 4), (&NAMED_SOURCE, 4)] {
                for start in [0, 1, 10] {
                    for enemy in [&ENEMY, &SMALL_ENEMY] {
                        let mut g = setup(seat);
                        g.memory = if seat == 0 { start } else { -start };
                        g.players[seat].battle = vec![Instance::new(1, vec![source.number.into()])];
                        g.players[seat].hand = vec![CARD.number.into()];
                        g.players[1 - seat].battle =
                            vec![Instance::new(20, vec![enemy.number.into()])];
                        let mut e = Engine::new(g, &registry);
                        let step = input(
                            &mut e,
                            &registry,
                            Ok(Action::Digivolve {
                                player: seat,
                                hand_idx: 0,
                                target: 1,
                            }),
                        );
                        drive(
                            &mut e,
                            &registry,
                            step,
                            Choices {
                                observe: false,
                                ..YES
                            },
                        );
                        let gain = if cost - start >= 5 { 2 } else { 0 };
                        let deleted = enemy.number == SMALL_ENEMY.number;
                        assert_eq!(
                            crate::memory_from(e.committed(), seat),
                            start - cost + gain - if deleted { 2 } else { 0 },
                            "seat{seat} source{} start{start} enemy{}",
                            source.number,
                            enemy.number
                        );
                        assert_eq!(
                            e.committed().players[1 - seat].battle.len(),
                            usize::from(!deleted)
                        );
                        if !deleted {
                            assert_eq!(crate::effective_dp(e.committed(), &registry, 20), 17000);
                        }
                    }
                }
            }
        }
    }
    #[test]
    fn own_digimon_and_tamer_plays_trigger_once_and_skipping_the_attack_still_allows_invocation() {
        for candidate in [&CHILD, &TAMER, &WRONG] {
            let registry = Registry::new(vec![&CARD, candidate, &ENEMY, &FILL, &SEC]);
            for seat in 0..2 {
                for own in [false, true] {
                    let actor = if own { seat } else { 1 - seat };
                    let mut g = setup(actor);
                    g.players[seat].battle = vec![Instance::new(1, vec![CARD.number.into()])];
                    g.players[1 - seat].battle = vec![Instance::new(20, vec![ENEMY.number.into()])];
                    g.players[actor].hand = vec![candidate.number.into(); 2];
                    let mut e = Engine::new(g, &registry);
                    for _ in 0..2 {
                        let step = input(
                            &mut e,
                            &registry,
                            Ok(Action::PlayFromHand {
                                player: actor,
                                idx: 0,
                            }),
                        );
                        drive(
                            &mut e,
                            &registry,
                            step,
                            Choices {
                                attack: false,
                                ..YES
                            },
                        );
                        assert_eq!(
                            crate::effective_dp(e.committed(), &registry, 20),
                            if own && candidate.number != WRONG.number {
                                17000
                            } else {
                                25000
                            }
                        );
                        assert_eq!(e.committed().players[1 - seat].security.len(), 5);
                    }
                }
            }
        }
    }
    #[test]
    fn q7394_self_play_can_invoke_its_evolution_effect_even_without_an_able_attacker() {
        let registry = Registry::new(vec![&CARD, &ENEMY, &FILL, &SEC]);
        for seat in 0..2 {
            let mut g = setup(seat);
            g.players[seat].hand = vec![CARD.number.into()];
            g.players[1 - seat].battle = vec![Instance::new(20, vec![ENEMY.number.into()])];
            let mut e = Engine::new(g, &registry);
            let step = input(
                &mut e,
                &registry,
                Ok(Action::PlayFromHand {
                    player: seat,
                    idx: 0,
                }),
            );
            drive(&mut e, &registry, step, YES);
            assert_eq!(crate::effective_dp(e.committed(), &registry, 20), 17000);
            assert_eq!(e.committed().players[1 - seat].security.len(), 5);
        }
    }
    #[test]
    fn end_turn_discount_only_plays_eligible_digimon_or_tamers_and_a_new_digimon_can_attack_with_rush()
     {
        for (candidate, eligible) in [
            (&DISCOUNT_CHILD, true),
            (&TAMER, true),
            (&WRONG, false),
            (&OPTION, false),
            (&ALPHA_NAME, false),
        ] {
            let registry = Registry::new(vec![&CARD, candidate, &FILL, &SEC]);
            for seat in 0..2 {
                for own_turn in [false, true] {
                    for accept in [false, true] {
                        let actor = if own_turn { seat } else { 1 - seat };
                        let mut g = setup(actor);
                        g.players[seat].battle =
                            vec![Instance::new(1, vec![CARD.number.into()]).with_suspended(true)];
                        g.players[seat].hand = vec![candidate.number.into()];
                        let mut e = Engine::new(g, &registry);
                        let step = input(&mut e, &registry, Ok(Action::Pass));
                        drive(
                            &mut e,
                            &registry,
                            step,
                            Choices {
                                play: accept,
                                invoke: false,
                                ..YES
                            },
                        );
                        let played = own_turn && accept && eligible;
                        assert_eq!(
                            e.committed().players[seat].hand.len(),
                            usize::from(!played) + usize::from(!own_turn),
                            "seat{seat} own{own_turn} accept{accept} {}",
                            candidate.number
                        );
                        assert_eq!(
                            e.committed().players[seat].battle.len(),
                            1 + usize::from(played)
                        );
                        assert_eq!(
                            e.committed().players[1 - seat].security.len(),
                            if played && candidate.number == DISCOUNT_CHILD.number {
                                4
                            } else {
                                5
                            },
                            "seat{seat} own{own_turn} accept{accept} {}",
                            candidate.number
                        );
                        if played {
                            let child = e.committed().players[seat]
                                .battle
                                .iter()
                                .find(|i| i.iid != 1)
                                .unwrap();
                            assert!(!crate::has_keyword(
                                e.committed(),
                                &registry,
                                child.iid,
                                Property::Rush
                            ));
                            if candidate.number == DISCOUNT_CHILD.number {
                                assert_eq!(crate::memory_from(e.committed(), seat), -5);
                            }
                        }
                    }
                }
            }
        }
    }
    const MATERIAL3: CardDef = CardDef {
        ..body("T541-060-MAT3", "Material3", 3)
    };
    const MATERIAL4: CardDef = CardDef {
        ..body("T541-060-MAT4", "Material4", 4)
    };
    const MATERIAL5: CardDef = CardDef {
        ..body("T541-060-MAT5", "Material5", 5)
    };
    static CHR3: CardDef = CardDef {
        traits: &[TypeTrait::CHRONICLE],
        ..MATERIAL3
    };
    static CHR4: CardDef = CardDef {
        traits: &[TypeTrait::CHRONICLE],
        ..MATERIAL4
    };
    static CHR5: CardDef = CardDef {
        traits: &[TypeTrait::CHRONICLE],
        ..MATERIAL5
    };
    #[test]
    fn q7395_assembly_requires_the_trait_on_each_of_the_three_distinct_levels() {
        for wrong in 0..4 {
            let mats = [
                if wrong == 0 { &MATERIAL3 } else { &CHR3 },
                if wrong == 1 { &MATERIAL4 } else { &CHR4 },
                if wrong == 2 { &MATERIAL5 } else { &CHR5 },
            ];
            let registry = Registry::new(vec![&CARD, mats[0], mats[1], mats[2], &FILL, &SEC]);
            for seat in 0..2 {
                let mut g = setup(seat);
                g.players[seat].hand = vec![CARD.number.into()];
                g.players[seat].trash = mats.iter().map(|c| c.number.into()).collect();
                let offered = crate::legal_actions(&g, &registry)
                    .unwrap()
                    .into_iter()
                    .find(|a| matches!(a, Action::Assembly { .. }));
                assert_eq!(offered.is_some(), wrong == 3);
                if let Some(action) = offered {
                    let mut e = Engine::new(g, &registry);
                    let step = input(&mut e, &registry, Ok(action));
                    drive(
                        &mut e,
                        &registry,
                        step,
                        Choices {
                            observe: false,
                            ..YES
                        },
                    );
                    assert_eq!(e.committed().players[seat].battle[0].stack().len(), 4);
                    assert!(e.committed().players[seat].trash.is_empty());
                    assert_eq!(crate::memory_from(e.committed(), seat), 2);
                }
            }
        }
    }
    #[test]
    fn q7396_real_end_turn_grademon_attack_keeps_attack_context_until_its_delayed_on_play_effect() {
        let grade = &crate::cards::card_ex13_057::CARD;
        let registry = Registry::new(vec![&CARD, grade, &ENEMY, &FILL, &SEC]);
        for seat in 0..2 {
            let mut g = setup(seat);
            g.players[seat].battle =
                vec![Instance::new(1, vec![CARD.number.into()]).with_suspended(true)];
            g.players[seat].hand = vec![grade.number.into()];
            g.players[1 - seat].battle = vec![Instance::new(20, vec![ENEMY.number.into()])];
            let mut e = Engine::new(g, &registry);
            let step = input(&mut e, &registry, Ok(Action::Pass));
            drive(&mut e, &registry, step, YES);
            let child = e.committed().players[seat]
                .battle
                .iter()
                .find(|i| i.stack_top().map(String::as_str) == Some(grade.number))
                .unwrap()
                .iid;
            assert_eq!(e.committed().players[1 - seat].security.len(), 4);
            assert_eq!(
                crate::effective_dp(e.committed(), &registry, child),
                12000,
                "Q7396: delayed On Play still resolves during the attack"
            );
            assert!(crate::has_keyword(
                e.committed(),
                &registry,
                child,
                Property::Reboot
            ));
            assert!(crate::has_keyword(
                e.committed(),
                &registry,
                child,
                Property::Blocker
            ));
            assert!(e.committed().current_attack.is_none());
            let step = input(&mut e, &registry, Ok(Action::Pass));
            drive(
                &mut e,
                &registry,
                step,
                Choices {
                    observe: false,
                    play: false,
                    ..YES
                },
            );
            assert_eq!(crate::effective_dp(e.committed(), &registry, child), 7000);
            assert!(!crate::has_keyword(
                e.committed(),
                &registry,
                child,
                Property::Blocker
            ));
        }
    }
}
