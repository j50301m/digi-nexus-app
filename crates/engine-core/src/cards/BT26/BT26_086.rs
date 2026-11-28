//! BT26-086 Dantemon / ダンテモン — digimon; white; Lv.7; DP 14000; play cost 14.
//! Form: 不明/アプモン; Attribute: 不明; Traits: 開放.
//! Digivolve: [{"colors": [], "cost": 4, "level": null}].
//! effect (en): ＜Rush＞ ＜Reboot＞ ＜Blocker＞ ＜Link +6＞[On Play] [When Digivolving] You may link up to 7 [Appmon] trait cards with different names from this Digimon's digivolution cards to this Digimon without paying the costs. Then, this Digimon may attack without suspending.[All Turns] [Once Per Turn] When this Digimon gets linked, you may delete 1 of your opponent's Digimon. Then, if this Digimon has 7 link cards, return your opponent's top security card to the bottom of the deck.
//! [Special Play Condition] Assembly -7: 7 [Seven Code] trait Digimon cards w/different names
//! inherited_effect (en): ー
//! security_effect (en): none
//! effect (ja): ≪速攻≫≪再起動≫≪ブロッカー≫≪リンク+6≫【登場時】【進化時】このデジモンの進化元から、名称の異なる特徴「アプモン」を持つカード7枚までをこのデジモンにコストを支払わずリンクできる。その後、このデジモンでレストせずアタックできる。【お互いのターン】[ターン1回]このデジモンがリンクしたとき、相手のデジモン1体を消滅できる。その後、このデジモンのリンクカードが7枚なら、相手のセキュリティを上から1枚デッキの下に戻す。
//! [特殊登場] アセンブリ-7:名称の異なる特徴「セブンコード」を持つデジモンカード7枚
//! inherited_effect (ja): none
//! security_effect (ja): none
//! effect (zh-Hant): 《速攻》《再起動》《格擋》《連線+6》【登場時】【進化時】從此數碼寶貝的進化元中，至多7張名稱不同擁有「APP獸」特徵的卡片不需耗費消耗值即可與此數碼寶貝連線。之後，此數碼寶貝可以不置為休息狀態進行攻擊。【雙方回合】［每回合1次］此數碼寶貝連線時，可以消滅對方1隻數碼寶貝。之後，若此數碼寶貝的連線卡片有7張，從對方安全區最上面將1張卡片放回卡組下面。集結-7:名稱不同擁有「七代碼」特徵的數碼寶貝卡7張
//! inherited_effect (zh-Hant): -
//! security_effect (zh-Hant): none
//! effect (zh-Hans): 《速攻》《重启》《阻挡者》《链接+6》
//! 【登场时】【进化时】可以从此数码宝贝的进化源中，不支付费用将最多7张名称不同且拥有“应用兽”特征的卡牌与此数码宝贝链接。此后，可以不将此数码宝贝转换为休息状态而进行攻击。
//! 【双方的回合】[每回合1次]当此数码宝贝进行链接时，可以消灭对方的1只数码宝贝。此后，若此数码宝贝持有7张链接卡牌，则将对方安防区最上方的1张卡牌放回到其卡组最下方。
//! 【组装-7：7张名称不同且拥有“七代码”特征的数码宝贝卡牌】
//! inherited_effect (zh-Hans): none
//! security_effect (zh-Hans): none
//! Q&A: Q7131, Q7132, Q7133.
use crate::card_query::catalog::bt26_086 as query;
use crate::cards::prelude::*;
use crate::decision::prompt::catalog::bt26_086::*;
fn after_links(ctx: &Ctx) -> RunResult {
    let Some(attacker) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    ctx.optional_selection(&ATTACK, |_| {
        Ok(Outcome::Sequence(vec![Op::ForceAttack {
            attacker,
            end_of_turn: false,
            suspend: false,
            digimon_only: false,
        }]))
    })
    .map(|o| o.unwrap_or(Outcome::Nothing))
}
fn link(ctx: &Ctx) -> RunResult {
    let Some(host) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let cards = ctx.choose_under_cards_distinct_names_count_prompt(
        &host,
        |d| query::LINK_APPMON.matches(&d) && ctx.link_card_condition_ok(d, ctx.controller, &host),
        (0, 7),
        &LINK,
    )?;
    let placements = cards
        .into_iter()
        .map(|card| LinkPlacement::Digivolution {
            host: host.clone(),
            card,
        })
        .collect();
    let ops = Simultaneous::LinkWithoutPaying { placements }.into_ops();
    if ops.is_empty() {
        after_links(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, |ctx, _| after_links(ctx)))
    }
}
static REACT: EffectStage = EffectStage::Then {
    run: |ctx, _| {
        Ok(ctx
            .pick_from_iids_or_none_prompt(
                ctx.all_digimons(Filter::opponent_digimon()),
                1,
                &DELETE,
            )?
            .into_iter()
            .map(|iid| Op::Delete { iid })
            .collect())
    },
    next: &EffectStage::Process(|ctx, _| {
        let seven = ctx
            .self_iid
            .as_ref()
            .and_then(|id| ctx.game.instance(id))
            .is_some_and(|i| i.link_len() >= 7);
        Ok(if seven {
            Outcome::Sequence(vec![Op::SecurityTopToDeckBottom {
                player: 1 - ctx.controller,
            }])
        } else {
            Outcome::Nothing
        })
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT26-086",
    name: "ダンテモン",
    card_type: CardType::Digimon,
    colors: &[Color::White],
    level: CardNumber::new(7),
    dp: CardNumber::new(14000),
    play_cost: CardNumber::new(14),
    form: Form::AppUnknown,
    attribute: Attribute::Unknown,
    traits: &[TypeTrait::OPEN],
    digivolve: &[DigivolveReq {
        traits: &["神"],
        cost: 4,
        ..DigivolveReq::EMPTY
    }],
    effect_texts: &[
        EffectText {
            passive: &[
                PassiveEffectRef::Property(0),
                PassiveEffectRef::Property(1),
                PassiveEffectRef::Property(2),
                PassiveEffectRef::Property(3),
            ],
            id: "keywords",
            registrations: &[],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "＜Rush＞ ＜Reboot＞ ＜Blocker＞ ＜Link +6＞",
                "≪速攻≫≪再起動≫≪ブロッカー≫≪リンク+6≫",
                "《速攻》《再起動》《格擋》《連線+6》",
                "《速攻》《重启》《阻挡者》《链接+6》",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] You may link up to 7 [Appmon] trait cards with different names from this Digimon's digivolution cards to this Digimon without paying the costs. Then, this Digimon may attack without suspending.",
                "【登場時】【進化時】このデジモンの進化元から、名称の異なる特徴「アプモン」を持つカード7枚までをこのデジモンにコストを支払わずリンクできる。その後、このデジモンでレストせずアタックできる。",
                "【登場時】【進化時】從此數碼寶貝的進化元中，至多7張名稱不同擁有「APP獸」特徵的卡片不需耗費消耗值即可與此數碼寶貝連線。之後，此數碼寶貝可以不置為休息狀態進行攻擊。",
                "【登场时】【进化时】可以从此数码宝贝的进化源中，不支付费用将最多7张名称不同且拥有“应用兽”特征的卡牌与此数码宝贝链接。此后，可以不将此数码宝贝转换为休息状态而进行攻击。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターン1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When this Digimon gets linked, you may delete 1 of your opponent's Digimon. Then, if this Digimon has 7 link cards, return your opponent's top security card to the bottom of the deck.",
                "【お互いのターン】[ターン1回]このデジモンがリンクしたとき、相手のデジモン1体を消滅できる。その後、このデジモンのリンクカードが7枚なら、相手のセキュリティを上から1枚デッキの下に戻す。",
                "【雙方回合】［每回合1次］此數碼寶貝連線時，可以消滅對方1隻數碼寶貝。之後，若此數碼寶貝的連線卡片有7張，從對方安全區最上面將1張卡片放回卡組下面。",
                "【双方的回合】[每回合1次]当此数码宝贝进行链接时，可以消灭对方的1只数码宝贝。此后，若此数码宝贝持有7张链接卡牌，则将对方安防区最上方的1张卡牌放回到其卡组最下方。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlayOrDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| link(ctx),
            },
        ),
        Effect::staged(
            When::AnyLinked,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: Some(EffectCondition::AtTrigger(
                    |ctx| matches!(&ctx.event,Event::Linked{members}if members.iter().any(|m|Some(m.host.clone())==ctx.self_iid)),
                )),
                stages: &REACT,
            },
        ),
    ],
    properties: &[
        Property::Rush,
        Property::Reboot,
        Property::Blocker,
        Property::LinkPlus(6),
    ],
    assembly: Some(AssemblyReq {
        discount: 7,
        distinct_names: true,
        materials: AssemblyMaterials::Slots(&[AssemblySlot {
            level: None,
            count: 7,
            is: |d| d.is_digimon_card() && query::ASSEMBLY_CODE.matches(&d),
        }]),
    }),
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state_selection_test_support::{answer, input};
    const fn body(n: &'static str, level: u8, dp: i32) -> CardDef {
        CardDef {
            number: n,
            name: n,
            card_type: CardType::Digimon,
            colors: &[],
            level: CardNumber::new(level),
            dp: CardNumber::new(dp),
            ..CardDef::EMPTY
        }
    }
    static FILL: CardDef = CardDef {
        colors: &[Color::Purple],
        ..body("T539-086-FILL", 3, 1000)
    };
    const fn material(n: &'static str) -> CardDef {
        CardDef {
            form: Form::AppStandard,
            traits: &[TypeTrait::SEVEN_CODE],
            link: Some(LinkReq {
                min_level: None,
                traits: &["アプモン"],
                name: None,
                cost: 3,
                name_exact: None,
                in_text: None,
            }),
            link_dp: 3000,
            ..body(n, 3, 3000)
        }
    }
    static M1: CardDef = material("T539-086-M1");
    static M2: CardDef = material("T539-086-M2");
    static M3: CardDef = material("T539-086-M3");
    static M4: CardDef = material("T539-086-M4");
    static M5: CardDef = material("T539-086-M5");
    static M6: CardDef = material("T539-086-M6");
    static M7: CardDef = material("T539-086-M7");
    static INVALID_SAME_NAME: CardDef = CardDef {
        number: "T539-086-INVALID",
        name: "T539-086-M1",
        form: Form::AppStandard,
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        card_type: CardType::Digimon,
        ..CardDef::EMPTY
    };
    static GOD: CardDef = CardDef {
        form: Form::AppGod,
        ..body("T539-086-GOD", 6, 12000)
    };
    static SEC: CardDef = CardDef {
        number: "T539-086-SEC",
        card_type: CardType::Tamer,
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
            p.security = vec![SecCard::down(SEC.number.into()); 5];
        }
        g
    }
    fn finish<'r>(e: &mut Engine<'r>, r: &'r Registry, mut step: StepResult, attack: bool) {
        for _ in 0..96 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let d = e.decision().unwrap();
            let a = if matches!(d.kind, DecisionKind::ChoosePendingEffect { .. }) {
                Answer::Number(0)
            } else if d.prompt.label.as_ref() == Some(LINK.text()) {
                let DecisionKind::ChooseCards {
                    options, name_keys, ..
                } = d.kind.selection_kind()
                else {
                    panic!("actual distinct under-card selector")
                };
                let mut keys = vec![];
                let mut ids = vec![];
                for (index, _) in options.iter().enumerate() {
                    let key = name_keys.get(index).unwrap();
                    if !keys.contains(key) {
                        keys.push(key.clone());
                        ids.push(index)
                    }
                    if ids.len() == 7 {
                        break;
                    }
                }
                Answer::Indices(ids)
            } else if d.prompt.label.as_ref() == Some(ATTACK.text()) && !attack {
                Answer::Optional(None)
            } else if let DecisionKind::OrderCards {
                options,
                constraints,
                ..
            } = &d.kind
            {
                let ids = (0..options.len()).collect::<Vec<_>>();
                Answer::Indices(constraints.complete_order(&ids, &ids).unwrap())
            } else if d.prompt.intent == PickIntent::Block {
                if matches!(d.kind.selection_kind(),DecisionKind::ChooseDigimon{min,..}if *min>0) {
                    crate::card_test_choices::first_complete_selection(&d.kind)
                } else {
                    Answer::Iids(vec![])
                }
            } else {
                crate::card_test_choices::first_complete_selection(&d.kind)
            };
            step = answer(e, r, a)
        }
        assert_eq!(step, StepResult::Idle);
    }
    #[test]
    fn real_assembly_links_seven_differently_named_under_cards_free_and_returns_one_security_after_link_reaction()
     {
        let r = Registry::new(vec![&CARD, &FILL, &M1, &M2, &M3, &M4, &M5, &M6, &M7, &SEC]);
        for seat in 0..2 {
            let mut g = setup(seat);
            g.players[seat].hand = vec![CARD.number.into()];
            g.players[seat].trash = vec![
                M1.number.into(),
                M2.number.into(),
                M3.number.into(),
                M4.number.into(),
                M5.number.into(),
                M6.number.into(),
                M7.number.into(),
            ];
            let mut e = Engine::new(g, &r);
            let step = input(
                &mut e,
                &r,
                Ok(Action::Assembly {
                    player: seat,
                    hand_idx: 0,
                    trash_indices: vec![],
                }),
            );
            finish(&mut e, &r, step, false);
            let h = e.committed().players[seat]
                .battle
                .iter()
                .find(|i| i.stack_top().is_some_and(|c| c == CARD.number))
                .unwrap();
            assert_eq!(h.links().len(), 7);
            assert_eq!(h.stack().len(), 1);
            assert_eq!(e.committed().memory, if seat == 0 { 3 } else { -3 });
            assert_eq!(e.committed().players[1 - seat].security.len(), 4);
            assert_eq!(crate::effective_dp(e.game(), &r, h.iid), 35000);
            let attacker = h.iid;
            let step = input(
                &mut e,
                &r,
                Ok(Action::Attack {
                    attacker,
                    target: crate::AttackTargetData::Player,
                }),
            );
            finish(&mut e, &r, step, false);
            assert_eq!(e.committed().players[1 - seat].security.len(), 3);
            assert!(
                e.committed().players[seat]
                    .battle
                    .iter()
                    .find(|i| i.iid == attacker)
                    .unwrap()
                    .suspended
            );
            let step = input(&mut e, &r, Ok(Action::Pass));
            finish(&mut e, &r, step, false);
            assert_eq!(e.committed().turn, 1 - seat);
            assert!(
                !e.committed().players[seat]
                    .battle
                    .iter()
                    .find(|i| i.iid == attacker)
                    .unwrap()
                    .suspended
            );
        }
    }
    #[test]
    fn actual_god_form_evolution_can_attack_without_suspending_and_link_selection_rejects_duplicate_names()
     {
        let r = Registry::new(vec![&CARD, &FILL, &GOD, &M1, &M2, &INVALID_SAME_NAME, &SEC]);
        for seat in 0..2 {
            let mut g = setup(seat);
            g.players[seat].battle = vec![Instance::new(
                1,
                vec![
                    INVALID_SAME_NAME.number.into(),
                    M1.number.into(),
                    M2.number.into(),
                    GOD.number.into(),
                ],
            )];
            g.players[seat].hand = vec![CARD.number.into()];
            let mut e = Engine::new(g, &r);
            let step = input(
                &mut e,
                &r,
                Ok(Action::Digivolve {
                    player: seat,
                    hand_idx: 0,
                    target: 1,
                }),
            );
            finish(&mut e, &r, step, true);
            let h = e.committed().players[seat]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap();
            assert_eq!(h.links().len(), 2);
            assert!(!h.suspended);
            assert_eq!(e.committed().players[1 - seat].security.len(), 4);
            assert_eq!(e.committed().memory, if seat == 0 { 6 } else { -6 });
        }
    }
    #[test]
    fn q7133_link_threshold_accepts_seven_and_eight_with_an_additional_link_limit() {
        // Synthetic capacity grant reproduces the 8-link board specified by Q7133.
        static LINK_GRANTER: CardDef = CardDef {
            persistent: &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::YourOther,
                turn: TurnScope::Always,
                apply: PersistentApply::DpAndKeyword(|_| {
                    vec![Modifier::Keyword(Property::LinkPlus(1))]
                }),
            }],
            ..body("T539-086-LINK-GRANTER", 3, 1000)
        };
        let r = Registry::new(vec![&CARD, &FILL, &M1, &SEC, &LINK_GRANTER]);
        for seat in 0..2 {
            for count in [6, 7, 8] {
                let mut g = setup(seat);
                let host =
                    Instance::new(1, vec![CARD.number.into()])
                        .with_links(vec![M1.number.into(); count - 1]);
                g.players[seat].battle =
                    vec![host, Instance::new(2, vec![LINK_GRANTER.number.into()])];
                g.players[seat].hand = vec![M1.number.into()];
                g.players[1 - seat].battle = vec![Instance::new(3, vec![FILL.number.into()])];
                let deck_before = g.players[1 - seat].deck.len();
                let mut e = Engine::new(g, &r);
                let step = input(
                    &mut e,
                    &r,
                    Ok(Action::Link {
                        player: seat,
                        source: LinkSource::Hand(0),
                        target: 1,
                    }),
                );
                finish(&mut e, &r, step, false);
                let game = e.committed();
                let host = game.players[seat]
                    .battle
                    .iter()
                    .find(|i| i.iid == 1)
                    .unwrap();
                assert_eq!(host.links().len(), count);
                assert!(game.players[1 - seat].battle.is_empty());
                let removed = usize::from(count >= 7);
                assert_eq!(
                    game.players[1 - seat].security.len(),
                    5 - removed,
                    "Q7133: {count} links, controller {seat}"
                );
                assert_eq!(game.players[1 - seat].deck.len(), deck_before + removed);
                if removed != 0 {
                    assert_eq!(
                        game.players[1 - seat]
                            .deck
                            .first()
                            .map(|c| c.number().as_str()),
                        Some(SEC.number)
                    );
                }
            }
        }
    }
    #[test]
    fn printed_blocker_really_intercepts_an_attack_and_is_absent_when_buried_or_suspended() {
        let r = Registry::new(vec![&CARD, &FILL, &SEC]);
        for owner in 0..2 {
            for mode in ["printed", "buried", "suspended", "declined"] {
                let turn = 1 - owner;
                let mut g = setup(turn);
                let pile = if mode == "buried" {
                    vec![CARD.number.into(), FILL.number.into()]
                } else {
                    vec![CARD.number.into()]
                };
                g.players[owner].battle =
                    vec![Instance::new(1, pile).with_suspended(mode == "suspended")];
                g.players[turn].battle = vec![Instance::new(20, vec![FILL.number.into()])];
                let mut e = Engine::new(g, &r);
                let mut step = input(
                    &mut e,
                    &r,
                    Ok(Action::Attack {
                        attacker: 20,
                        target: crate::AttackTargetData::Player,
                    }),
                );
                let mut offered = false;
                for _ in 0..48 {
                    if step != StepResult::AwaitDecision {
                        break;
                    }
                    let d = e.decision().unwrap();
                    let a = if d.prompt.intent == PickIntent::Block {
                        offered = true;
                        assert_eq!(d.chooser, owner);
                        let DecisionKind::ChooseDigimon { options, .. } = d.kind.selection_kind()
                        else {
                            panic!("actual blocker chooser")
                        };
                        assert!(options.contains(&1));
                        Answer::Iids(if mode == "printed" { vec![1] } else { vec![] })
                    } else if matches!(d.kind, DecisionKind::ChoosePendingEffect { .. }) {
                        Answer::Number(0)
                    } else {
                        crate::card_test_choices::first_complete_selection(&d.kind)
                    };
                    step = answer(&mut e, &r, a);
                }
                assert_eq!(step, StepResult::Idle, "{:?}", e.decision());
                let blocked = mode == "printed";
                assert_eq!(offered, mode == "printed" || mode == "declined");
                assert_eq!(
                    e.committed().players[owner].security.len(),
                    if blocked { 5 } else { 4 }
                );
                assert_eq!(
                    e.committed().players[turn]
                        .battle
                        .iter()
                        .any(|i| i.iid == 20),
                    !blocked
                );
                assert_eq!(
                    e.committed().players[owner]
                        .battle
                        .iter()
                        .find(|i| i.iid == 1)
                        .unwrap()
                        .suspended,
                    blocked || mode == "suspended"
                );
            }
        }
    }
}
