//! LM-024 Shivamon ACE（シーヴァモンACE） — Digimon / green / Lv.6 / DP 11000 / play 6.
//! Mega / Data / Insectoid.
//! Digivolve: green Lv.5: cost 3.
//! Effect: [Special Digivolution Condition] [Digivolve] Lv.5 w/[Pulsemon] in text: Cost 3
//! [Hand] [Counter] ＜Blast Digivolve＞ (Your Digimon may digivolve into this card without paying the cost.)[On Play] [When Digivolving] If you have 3 or more security cards, suspend 1 Digimon, and 1 of your Digimon gets +3000 DP until the end of your opponent's turn. If you have 3 or fewer, return 1 of your opponent's suspended Digimon to the bottom of the deck.[All Turns] While this Digimon is suspended, it isn't affected by your opponent's Digimon's effects.
//! [Special Rule] ＜Overflow (-4)＞ (As this card moves from the field or under a card to an area other than those, lose 4 memory.)
//! Inherited: none
//! Security: none
//! Rules: §15-6, §15-8-3-7, §15-9, §15-10; source: https://digimoncard.com/rule/?card_no=LM-024

//! Official Q&A: Q4026, Q4027, Q4028.

use crate::cards::prelude::*;
use crate::decision::prompt::catalog::lm_024::*;
fn counter(ctx: &Ctx) -> RunResult {
    let sources = ctx.blast_digivolve_sources("LM-024");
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

fn suspend_buff_return(ctx: &Ctx) -> RunResult {
    if ctx.game.security_len(ctx.controller) < 3 {
        return return_suspended(ctx);
    }
    let mut ops = Vec::new();
    if let Some(iid) = ctx.pick_digimon_prompt(Filter::any_digimon(), false, &SUSPEND_PICK)? {
        ops.push(Op::Suspend { iid });
    }
    if ops.is_empty() {
        return buff_then_return(ctx);
    }
    Ok(Outcome::then_sequence(ops, |ctx, _| buff_then_return(ctx)))
}
fn buff_then_return(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    if let Some(iid) = ctx.pick_digimon_prompt(Filter::your_digimon(), false, &DP_PICK)? {
        ops.push(Op::ModifyDp {
            iid,
            delta: 3000,
            duration: until_their_turn_end(ctx),
        });
    }
    if ops.is_empty() {
        return return_suspended(ctx);
    }
    Ok(Outcome::then_sequence(ops, |ctx, _| return_suspended(ctx)))
}
fn return_suspended(ctx: &Ctx) -> RunResult {
    if ctx.game.security_len(ctx.controller) > 3 {
        return Ok(Outcome::Nothing);
    }
    Ok(
        match ctx.pick_digimon_prompt(
            Filter::opponent_digimon().suspended(true),
            false,
            &RETURN_PICK,
        )? {
            Some(iid) => Outcome::Sequence(vec![Op::ReturnToDeckBottom { iid, top: false }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "LM-024",
    name: "シーヴァモンACE",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    form: Form::Mega,
    attribute: Attribute::Data,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(6),
    traits: &[crate::TypeTrait::INSECTOID],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(5),
            in_text: Some(TextToken::Pulsemon),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    also_named: &["シーヴァモン"],
    properties: &[Property::BlastDigivolve, Property::Overflow(4)],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |pctx| pctx.this_instance().is_some_and(|i| i.suspended()),
            grants: &[Modifier::Immune(Immunity::OpponentDigimonEffects)],
        },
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
                run: |ctx| suspend_buff_return(ctx),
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
                "[On Play] [When Digivolving] If you have 3 or more security cards, suspend 1 Digimon, and 1 of your Digimon gets +3000 DP until the end of your opponent's turn. If you have 3 or fewer, return 1 of your opponent's suspended Digimon to the bottom of the deck.",
                "【登場時】【進化時】自分のセキュリティが3枚以上なら、デジモン1体をレストさせ、相手のターン終了まで、自分のデジモン1体をDP+3000。自分のセキュリティが3枚以下なら、レスト状態の相手のデジモン1体をデッキの下に戻す。",
                "【登場時】【進化時】若我方安全區卡片有3張以上，使1隻數碼寶貝休息，在對方回合結束前，我方1隻數碼寶貝的DP值+3000。若我方安全區卡片在3張以下，將對方1隻休息狀態的數碼寶貝放回卡組下面。",
                "【登场时】【进化时】若我方持有3张或更多安防卡牌，则将1只数码宝贝转换为休息状态，且直到对方的回合结束为止，我方1只数码宝贝的DP+3000。若我方持有的安防卡牌不多于3张，则将对方1只休息状态的数码宝贝放回到其卡组最下方。",
            ),
        },
        EffectText {
            passive: &[PassiveEffectRef::Persistent(0)],
            id: "main-3",
            registrations: &[],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] While this Digimon is suspended, it isn't affected by your opponent's Digimon's effects.",
                "【お互いのターン】このデジモンがレスト状態の間、このデジモンは相手のデジモンの効果を受けない。",
                "【雙方回合】此數碼寶貝在休息狀態時，此數碼寶貝不受對方數碼寶貝的效果影響。",
                "【双方的回合】此数码宝贝处于休息状态的期间，此数码宝贝不受到对方数码宝贝的效果影响。",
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

    #[test]
    fn exactly_three_security_runs_suspend_buff_and_return() {
        let reg = registry(vec![]);
        let mut g = game();
        g.players[0].hand = vec!["LM-024".into()];
        g.players[1].battle.push(instance(20, &["T-HIGH"]));
        let mut e = Engine::new(g, &reg);
        scripted(
            &mut e,
            play(),
            &[
                Answer::Iids(vec![20]),
                Answer::Iids(vec![100]),
                Answer::Iids(vec![20]),
            ],
        );
        assert!(e.committed().players[1].battle.is_empty());
        assert_eq!(crate::effective_dp(e.committed(), &reg, 100), 14000);
    }
    #[test]
    fn four_security_cannot_return_and_two_cannot_suspend_or_buff() {
        for count in [2, 4] {
            let reg = registry(vec![]);
            let mut g = game();
            g.players[0].security = vec!["T-FILL".into(); count];
            g.players[0].hand = vec!["LM-024".into()];
            g.players[1]
                .battle
                .push(instance(20, &["T-HIGH"]).with_suspended(true));
            let mut e = Engine::new(g, &reg);
            let answers = if count == 4 {
                vec![Answer::Iids(vec![100]), Answer::Iids(vec![100])]
            } else {
                vec![Answer::Iids(vec![20])]
            };
            scripted(&mut e, play(), &answers);
            assert_eq!(
                e.committed().players[1].battle.len(),
                usize::from(count == 4)
            );
            assert_eq!(
                crate::effective_dp(e.committed(), &reg, 100),
                if count == 4 { 14000 } else { 11000 }
            );
        }
    }
    static REMOVE: CardDef = CardDef {
        number: "T-REMOVE",
        name: "Removal source",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    let iid = ctx
                        .all_digimons(Filter::opponent_digimon())
                        .first()
                        .cloned()
                        .unwrap();
                    Ok(Outcome::Sequence(vec![Op::ReturnToHand { iid }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    #[test]
    fn suspended_shivamon_ignores_opposing_digimon_effects() {
        for suspended in [false, true] {
            let reg = registry(vec![&REMOVE]);
            let mut g = game();
            g.turn = 1;
            g.memory = -3;
            g.players[0]
                .battle
                .push(instance(1, &["LM-024"]).with_suspended(suspended));
            g.players[1].battle.push(instance(90, &["T-REMOVE"]));
            let mut e = Engine::new(g, &reg);
            scripted(&mut e, Action::ActivateMain { iid: 90 }, &[]);
            assert_eq!(
                e.committed().players[0].battle.len(),
                usize::from(suspended)
            );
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
        level: CardNumber::new(5),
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
            g.players[0].hand = vec!["LM-024".into()];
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
                Some(if accept { "LM-024" } else { "T-BLAST" })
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
        g.players[0].battle = vec![instance(1, &["LM-024"]), instance(90, &["T-BOUNCE"])];
        let mut e = Engine::new(g, &reg);
        scripted(&mut e, Action::ActivateMain { iid: 90 }, &[]);
        assert_eq!(e.committed().memory, 10 - 4);
        assert!(e.committed().players[0].hand.iter().any(|c| c == "LM-024"));
        assert_eq!(e.committed().players[0].battle.len(), 1);
    }

    #[test]
    fn dp_bonus_expires_only_when_opponents_turn_ends() {
        let reg = registry(vec![]);
        let mut g = game();
        g.players[0].security = vec!["T-FILL".into(); 4];
        g.players[0].hand = vec!["LM-024".into()];
        let mut e = Engine::new(g, &reg);
        scripted(
            &mut e,
            play(),
            &[Answer::Iids(vec![100]), Answer::Iids(vec![100])],
        );
        assert_eq!(crate::effective_dp(e.committed(), &reg, 100), 14000);
        scripted(&mut e, Action::Pass, &[]);
        assert_eq!(e.committed().turn, 1);
        assert_eq!(crate::effective_dp(e.committed(), &reg, 100), 14000);
        scripted(&mut e, Action::Pass, &[]);
        assert_eq!(e.committed().turn, 0);
        assert_eq!(crate::effective_dp(e.committed(), &reg, 100), 11000);
    }

    #[test]
    fn special_pulsemon_text_line_can_be_chosen_for_dual_color_boutmon() {
        let reg = registry(vec![&crate::cards::card_bt17_036::CARD]);
        let mut g = game();
        g.players[0].security = vec!["T-FILL".into(); 2];
        g.players[0].battle.push(instance(1, &["BT17-036"]));
        g.players[0].hand = vec!["LM-024".into()];
        let mut e = Engine::new(g, &reg);
        scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Number(1)],
        );
        assert_eq!(e.committed().memory, 7);
        assert_eq!(
            e.committed().players[0].battle[0]
                .stack_top()
                .map(String::as_str),
            Some("LM-024")
        );
    }
}
