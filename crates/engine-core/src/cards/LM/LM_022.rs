//! LM-022 Gabumon - Bond of Friendship ACE（ガブモン -友情の絆-ACE） — Digimon / blue / Lv.7 / DP 14000 / play 8.
//! Mega / Unknown / Unknown.
//! Digivolve: blue Lv.6: cost 3.
//! Effect: [Special Digivolution Condition] [Digivolve] While you have 2 or fewer security cards, [Gabumon]: Cost 3
//! [Hand] [Counter] ＜Blast Digivolve＞ (Your Digimon may digivolve into this card without paying the cost.)[On Play] [When Digivolving] Return 2 of your opponent's Digimon with as many or fewer digivolution cards as this Digimon to the bottom of the deck.[When Attacking] [Once Per Turn] If you have a Tamer, this Digimon unsuspends.
//! [Special Rule] ＜Overflow (-5)＞ (As this card moves from the field or under a card to an area other than those, lose 5 memory.)
//! Inherited: none
//! Security: none
//! Rules: §15-6, §15-8-3-7, §15-9, §15-10; source: https://digimoncard.com/rule/?card_no=LM-022

//! Official Q&A: Q4019, Q4020, Q4021, Q4022, Q4023.

use crate::cards::prelude::*;
use crate::decision::prompt::catalog::lm_022::*;
fn counter(ctx: &Ctx) -> RunResult {
    let sources = ctx.blast_digivolve_sources("LM-022");
    let Some(target) = ctx
        .pick_from_iids_prompt(sources, 0, 1, &BLAST_DIGIVOLVE_PROMPT)?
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

fn has_tamer(ctx: &Ctx) -> bool {
    ctx.game.battle(ctx.controller).any(|i| {
        ctx.game
            .live_top(ctx.registry, &i.iid())
            .is_some_and(|d| d.is_tamer())
    })
}
fn return_two(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let count = digivolution_card_count(ctx.game, me);
    let cands: Vec<_> = ctx
        .all_digimons(Filter::opponent_digimon())
        .into_iter()
        .filter(|i| digivolution_card_count(ctx.game, i) <= count)
        .collect();
    let n = cands.len().min(2) as u8;
    let targets = ctx.pick_from_iids_prompt(cands, n, n, &RETURN_PICK)?;
    Ok(Outcome::Sequence(
        Simultaneous::ReturnToDeck {
            targets,
            top: false,
        }
        .into_ops(),
    ))
}
fn attack(ctx: &Ctx) -> RunResult {
    Ok(match ctx.self_iid.clone() {
        Some(iid) => Outcome::Sequence(vec![Op::Unsuspend { iid }]),
        None => Outcome::Nothing,
    })
}

pub static CARD: CardDef = CardDef {
    number: "LM-022",
    name: "ガブモン -友情の絆-ACE",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    form: Form::Mega,
    attribute: Attribute::Unknown,
    level: CardNumber::new(7),
    dp: CardNumber::new(14000),
    play_cost: CardNumber::new(8),
    traits: &[crate::TypeTrait::UNKNOWN],
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(6),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    also_named: &["ガブモン -友情の絆-"],
    properties: &[Property::BlastDigivolve, Property::Overflow(5)],
    conditional_digivolve_from: &[ConditionalDigivolveFrom {
        from_name: Some("ガブモン"),
        cost: 3,
        condition: |pctx| pctx.game.security_len(pctx.controller) <= 2,
        ..ConditionalDigivolveFrom::CONDITION
    }],
    effects: &[
        Effect::hand(
            HandTiming::Counter,
            EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| counter(ctx),
            },
        ),
        Effect::new(
            When::OnPlayOrDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| return_two(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: Some(EffectCondition::AtActivation(has_tamer)),
                run: |ctx| attack(ctx),
            },
        ),
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Hand] [Counter]",
                "［手札］【カウンター】",
                "［手牌］【反擊】",
                "[手牌]【反击】",
            )),
            text: PromptText::new(
                "[Hand] [Counter] ＜Blast Digivolve＞ (Your Digimon may digivolve into this card without paying the cost.)",
                "［手札］【カウンター】≪ブラスト進化≫（自分のデジモンをこのカードにコストを支払わずに進化できる）",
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
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] Return 2 of your opponent's Digimon with as many or fewer digivolution cards as this Digimon to the bottom of the deck.",
                "【登場時】【進化時】進化元の枚数がこのデジモン以下の相手のデジモン2体をデッキの下に戻す。",
                "【登場時】【進化時】將對方2隻進化元卡張數少於等於此數碼寶貝的數碼寶貝放回卡組下面。",
                "【登场时】【进化时】将对方2只进化源张数不多于此数码宝贝进化源张数的数码宝贝放回到其卡组最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] If you have a Tamer, this Digimon unsuspends.",
                "【アタック時】[ターンに1回]自分のテイマーがいるなら、このデジモンをアクティブにする。",
                "【攻擊時】［每回合1次］若場上存在我方馴獸師，將此數碼寶貝置為活動狀態。",
                "【攻击时】[每回合1次]若我方的场上存在驯兽师，则将此数码宝贝转换为活跃状态。",
            ),
        },
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Filler",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static BASE: CardDef = CardDef {
        number: "T-BASE",
        name: "Base",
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
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static LOW: CardDef = CardDef {
        number: "T-LOW",
        name: "Low target",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static HIGH: CardDef = CardDef {
        number: "T-HIGH",
        name: "High target",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(14000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-TAMER",
        name: "Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow, Color::Black],
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    fn instance(iid: crate::Iid, stack: &[&str]) -> Instance {
        Instance::new(iid, stack.iter().map(|c| c.to_string()).collect())
    }
    fn game() -> Game {
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.memory = 10;
        g.turn_count = 3;
        g.players[0].deck = vec!["T-FILL".into(); 12];
        g.players[1].deck = vec!["T-FILL".into(); 12];
        g.players[0].security = vec!["T-FILL".into(); 3];
        g.players[1].security = vec!["T-FILL".into(); 6];
        g.ensure_next_iid(100);
        g
    }
    fn registry(extra: Vec<&'static CardDef>) -> Registry {
        let mut cards = vec![&CARD, &FILL, &BASE, &LOW, &HIGH, &TAMER];
        cards.extend(extra);
        Registry::new(cards)
    }
    fn play() -> Action {
        Action::PlayFromHand { player: 0, idx: 0 }
    }
    fn digivolve() -> Action {
        Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        }
    }
    fn attack() -> Action {
        Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        }
    }
    fn scripted(e: &mut Engine, action: Action, answers: &[Answer]) {
        assert!(
            crate::legal_actions(e.committed(), e.registry())
                .unwrap()
                .contains(&action)
        );
        let mut step = e.act(action);
        let mut cursor = 0;
        for _ in 0..40 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let answer = match e.decision().unwrap().kind.selection_kind() {
                DecisionKind::ChoosePendingEffect { options } => {
                    Answer::Number(options.len() as i32)
                }
                DecisionKind::OrderCards { selected, .. } => Answer::Indices(selected.clone()),
                _ => {
                    let value = answers
                        .get(cursor)
                        .unwrap_or_else(|| panic!("unexpected decision {:?}", e.decision()))
                        .clone();
                    cursor += 1;
                    value
                }
            };
            let saved = serde_json::to_vec(&e.snapshot()).unwrap();
            *e = Engine::restore(serde_json::from_slice(&saved).unwrap(), e.registry());
            step = e.answer_choice(answer);
        }
        assert_eq!(step, StepResult::Idle);
        assert_eq!(cursor, answers.len());
    }

    static GABUMON: CardDef = CardDef {
        number: "T-GABU",
        name: "ガブモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        ..CardDef::EMPTY
    };
    #[test]
    fn return_requires_two_and_uses_digivolution_count() {
        let reg = registry(vec![]);
        let mut g = game();
        g.players[0].hand = vec!["LM-022".into()];
        g.players[1].battle = vec![
            instance(20, &["T-LOW"]),
            instance(21, &["T-HIGH"]),
            instance(22, &["T-FILL", "T-LOW"]),
        ];
        let mut e = Engine::new(g, &reg);
        assert!(
            crate::legal_actions(e.committed(), &reg)
                .unwrap()
                .contains(&play())
        );
        assert_eq!(e.act(play()), StepResult::AwaitDecision);
        let saved = serde_json::to_vec(&e.snapshot()).unwrap();
        let mut e = Engine::restore(serde_json::from_slice(&saved).unwrap(), &reg);
        match e.decision().unwrap().kind.selection_kind() {
            DecisionKind::ChooseDigimon {
                options, min, max, ..
            } => {
                assert_eq!(options, &[20, 21]);
                assert_eq!((*min, *max), (2, 2));
            }
            other => panic!("unexpected return decision {other:?}"),
        }
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![20])),
            StepResult::AwaitDecision
        );
        let saved = serde_json::to_vec(&e.snapshot()).unwrap();
        let mut e = Engine::restore(serde_json::from_slice(&saved).unwrap(), &reg);
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![20, 21])),
            StepResult::AwaitDecision
        );
        let saved = serde_json::to_vec(&e.snapshot()).unwrap();
        let mut e = Engine::restore(serde_json::from_slice(&saved).unwrap(), &reg);
        let decision = e.decision().unwrap();
        assert_eq!(decision.chooser, 0);
        match decision.kind.selection_kind() {
            DecisionKind::OrderCards {
                options, selected, ..
            } => {
                assert_eq!(options, &["T-LOW", "T-HIGH"]);
                assert_eq!(selected, &[0, 1]);
            }
            other => panic!("unexpected placement decision {other:?}"),
        }
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![1, 0])),
            StepResult::Idle
        );
        assert_eq!(&e.committed().players[1].deck[..2], &["T-LOW", "T-HIGH"]);
        assert_eq!(e.committed().players[1].battle.len(), 1);
        assert_eq!(e.committed().players[1].battle[0].iid, 22);
    }
    #[test]
    fn attack_unsuspend_is_once_per_turn_and_requires_tamer() {
        for tamer in [false, true] {
            let reg = registry(vec![]);
            let mut g = game();
            g.players[0].battle.push(instance(1, &["LM-022"]));
            if tamer {
                g.players[0].battle.push(instance(2, &["T-TAMER"]));
            }
            let mut e = Engine::new(g, &reg);
            scripted(&mut e, attack(), &[]);
            assert_eq!(e.committed().players[0].battle[0].suspended, !tamer);
            if tamer {
                scripted(&mut e, attack(), &[]);
                assert!(e.committed().players[0].battle[0].suspended);
                assert_eq!(e.committed().players[1].security.len(), 4);
            }
        }
    }
    #[test]
    fn gabumon_line_rejects_three_security_and_works_at_two() {
        for count in [2, 3] {
            let reg = registry(vec![&GABUMON]);
            let mut g = game();
            g.players[0].security = vec!["T-FILL".into(); count];
            g.players[0].battle.push(instance(1, &["T-GABU"]));
            g.players[0].hand = vec!["LM-022".into()];
            let mut e = Engine::new(g, &reg);
            let legal = crate::legal_actions(e.committed(), &reg)
                .unwrap()
                .contains(&digivolve());
            assert_eq!(legal, count == 2);
            if legal {
                scripted(&mut e, digivolve(), &[]);
                assert_eq!(e.committed().memory, 7);
            }
        }
    }

    static BLAST_SOURCE: CardDef = CardDef {
        number: "T-BLAST",
        name: "Blast source",
        card_type: CardType::Digimon,
        colors: &[
            Color::Red,
            Color::Blue,
            Color::Yellow,
            Color::Green,
            Color::Black,
            Color::Purple,
        ],
        level: CardNumber::new(6),
        dp: CardNumber::new(7000),
        ..CardDef::EMPTY
    };
    #[test]
    fn counter_blast_and_decline_use_real_attack_window() {
        for accept in [false, true] {
            let reg = registry(vec![&BLAST_SOURCE]);
            let mut g = game();
            g.turn = 1;
            g.memory = -3;
            g.players[0].security = vec!["T-FILL".into(); 2];
            g.players[0].battle.push(instance(1, &["T-BLAST"]));
            g.players[0].hand = vec!["LM-022".into()];
            g.players[1].battle.push(instance(20, &["T-LOW"]));
            let mut e = Engine::new(g, &reg);
            assert_eq!(
                e.act(Action::Attack {
                    attacker: 20,
                    target: crate::AttackTargetData::Player
                }),
                StepResult::AwaitDecision
            );
            let snapshot = serde_json::to_vec(&e.snapshot()).unwrap();
            let mut e = Engine::restore(serde_json::from_slice(&snapshot).unwrap(), &reg);
            let mut step = e.answer_choice(Answer::Indices(if accept { vec![0] } else { vec![] }));
            let mut chose_source = false;
            for _ in 0..25 {
                if step != StepResult::AwaitDecision {
                    break;
                }
                let answer = match e.decision().unwrap().kind.selection_kind() {
                    DecisionKind::ChoosePendingEffect { options } => {
                        Answer::Number(options.len() as i32)
                    }
                    DecisionKind::ChooseDigimon { options, .. }
                        if !chose_source && options.contains(&1) =>
                    {
                        chose_source = true;
                        Answer::Iids(vec![1])
                    }
                    DecisionKind::ChooseDigimon { options, min, .. } => {
                        Answer::Iids(if *min == 0 {
                            vec![]
                        } else {
                            options.iter().take(usize::from(*min)).copied().collect()
                        })
                    }
                    DecisionKind::ChooseDigimonSumCapped { options, .. } => {
                        Answer::Iids(options.iter().take(1).copied().collect())
                    }
                    DecisionKind::ChooseRevealedRoles { options, .. } => {
                        Answer::RoleIndices(vec![vec![], (0..options.len()).collect()])
                    }
                    DecisionKind::OrderCards { selected, .. } => Answer::Indices(selected.clone()),
                    other => panic!("unexpected blast decision {other:?}"),
                };
                step = e.answer_choice(answer);
            }
            assert_eq!(step, StepResult::Idle);
            assert_eq!(chose_source, accept);
            assert_eq!(
                e.committed().players[0].battle[0]
                    .stack_top()
                    .map(String::as_str),
                Some(if accept { "LM-022" } else { "T-BLAST" })
            );
            assert_eq!(e.committed().memory, -3);
        }
    }
    static BOUNCE: CardDef = CardDef {
        number: "T-BOUNCE",
        name: "Bounce own Digimon",
        card_type: CardType::Tamer,
        colors: &[Color::White],
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(
                        match ctx.all_digimons(Filter::your_digimon()).first().cloned() {
                            Some(iid) => Outcome::Sequence(vec![Op::ReturnToHand { iid }]),
                            None => Outcome::Nothing,
                        },
                    )
                },
            },
        )],
        ..CardDef::EMPTY
    };
    #[test]
    fn overflow_applies_when_card_leaves_field_for_hand() {
        let reg = registry(vec![&BOUNCE]);
        let mut g = game();
        g.players[0].battle = vec![instance(1, &["LM-022"]), instance(90, &["T-BOUNCE"])];
        let mut e = Engine::new(g, &reg);
        scripted(&mut e, Action::ActivateMain { iid: 90 }, &[]);
        assert_eq!(e.committed().memory, 10 - 5);
        assert!(e.committed().players[0].hand.iter().any(|c| c == "LM-022"));
        assert_eq!(e.committed().players[0].battle.len(), 1);
    }
}
