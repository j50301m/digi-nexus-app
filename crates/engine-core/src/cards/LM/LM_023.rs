//! LM-023 Sakuyamon: Maid Mode ACE（サクヤモン：巫女モードACE） — Digimon / yellow / Lv.6 / DP 11000 / play 6.
//! Mega / Data / Shaman.
//! Digivolve: yellow Lv.5: cost 3.
//! Effect: [Special Digivolution Condition] [Digivolve] [Sakuyamon]: Cost 1
//! [Hand] [Counter] ＜Blast Digivolve＞ (Your Digimon may digivolve into this card without paying the cost.)[On Play] [When Digivolving] You may place 1 yellow Tamer card or 1 single-color use cost 5 or lower Option card from your hand as your top security card.[All Turns] [Once Per Turn] When Option cards are used or security stacks are added to, 1 of your opponent's Digimon gets -6000 DP for the turn.
//! [Special Rule] ＜Overflow (-4)＞ (As this card moves from the field or under a card to an area other than those, lose 4 memory.)
//! Inherited: none
//! Security: none
//! Rules: §15-6, §15-8-3-7, §15-9, §15-10; source: https://digimoncard.com/rule/?card_no=LM-023

//! Official Q&A: Q4024, Q4025, Q5516, Q5517, Q5518.

use crate::cards::prelude::*;
use crate::decision::prompt::catalog::lm_023::*;
fn counter(ctx: &Ctx) -> RunResult {
    let sources = ctx.blast_digivolve_sources("LM-023");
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

fn place_security(ctx: &ActivationCtx) -> RunResult {
    let cands: Vec<_> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry.get(c).is_some_and(|d| {
                (d.is_tamer_card() && d.printed_colors().contains(&Color::Yellow))
                    || (d.is_option_card()
                        && d.option_color_count() == 1
                        && ctx
                            .option_use_cost(ctx.controller, CardZone::Hand, &d)
                            .at_most(5))
            })
        })
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLACE_PICK, |ctx| {
        let Some(pos) = ctx
            .pick_from_cards_prompt(
                cands.iter().map(|(_, c)| c.clone()).collect(),
                1,
                1,
                &PLACE_PICK,
            )?
            .first()
            .copied()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some((index, _)) = cands.get(pos) else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![
            Op::RevealHandCard {
                player: ctx.controller,
                index: *index,
            },
            Op::PlaceHandCardOnSecurityTopFacedown {
                player: ctx.controller,
                index: *index,
                bottom: false,
                face_up: false,
            },
        ]))
    })
    .map(|v| v.unwrap_or(Outcome::Nothing))
}
fn reduce_dp(ctx: &Ctx) -> RunResult {
    Ok(
        match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DP_PICK)? {
            Some(iid) => Outcome::Sequence(vec![Op::ModifyDp {
                iid,
                delta: -6000,
                duration: Duration::ThisTurn,
            }]),
            None => Outcome::Nothing,
        },
    )
}
static OPTION_OR_SECURITY: EffectBox = EffectBox {
    turn: TurnScope::Always,
    active_at: EffectLocation::Top,
    uses_per_turn: 1,
    condition: None,
    run: |ctx| reduce_dp(ctx),
};

pub static CARD: CardDef = CardDef {
    number: "LM-023",
    name: "サクヤモン：巫女モードACE",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    form: Form::Mega,
    attribute: Attribute::Data,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(6),
    traits: &[crate::TypeTrait::SHAMAN],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            name_exact: Some("サクヤモン"),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
    ],
    also_named: &["サクヤモン：巫女モード"],
    properties: &[Property::BlastDigivolve, Property::Overflow(4)],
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
                run: |ctx| place_security(ctx),
            },
        ),
        OPTION_OR_SECURITY.at(When::WhenOptionUsed),
        OPTION_OR_SECURITY.at(When::CardAddedToSecurity),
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
                "[On Play] [When Digivolving] You may place 1 yellow Tamer card or 1 single-color use cost 5 or lower Option card from your hand as your top security card.",
                "【登場時】【進化時】自分の手札から、黄のテイマーカードか1色の使用コスト5以下のオプションカード1枚を自分のセキュリティの上に置ける。",
                "【登場時】【進化時】從我方手牌中，可將1張黃色馴獸師卡或單一顏色消耗值5以下的行動卡放置在我方安全區上面。",
                "【登场时】【进化时】可以从我方的手牌中，将1张黄色驯兽师卡牌或1张费用不高于5的1色选项卡牌置于我方的安防区最上方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2, 3],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When Option cards are used or security stacks are added to, 1 of your opponent's Digimon gets -6000 DP for the turn.",
                "【お互いのターン】[ターンに1回]オプションカードを使用したときか、セキュリティが増えたとき、ターン終了まで、相手のデジモン1体をDP-6000。",
                "【雙方回合】［每回合1次］使用行動卡時、或安全區卡片增加時，在回合結束前，對方1隻數碼寶貝的DP值-6000。",
                "【双方的回合】[每回合1次]当使用选项卡牌时，或安防卡牌增加时，直到回合结束为止，对方1只数码宝贝的DP-6000。",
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

    static OPTION: CardDef = CardDef {
        number: "T-OPTION",
        name: "Recovery option",
        card_type: CardType::Option,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(1),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(Outcome::Sequence(vec![Op::ToSecurityFromDeck {
                    player: ctx.controller,
                    n: 1,
                }]))
            },
        })],
        ..CardDef::EMPTY
    };
    static RED_OPTION: CardDef = CardDef {
        number: "T-REDOPT",
        name: "Red option",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    #[test]
    fn optional_security_add_triggers_dp_reduction_and_accepts_non_yellow_option() {
        let reg = registry(vec![&RED_OPTION]);
        let mut g = game();
        g.players[0].hand = vec!["LM-023".into(), "T-REDOPT".into()];
        g.players[1].battle.push(instance(20, &["T-HIGH"]));
        let mut e = Engine::new(g, &reg);
        scripted(
            &mut e,
            play(),
            &[Answer::Indices(vec![0]), Answer::Iids(vec![20])],
        );
        assert_eq!(e.committed().players[0].security.len(), 4);
        assert_eq!(crate::effective_dp(e.committed(), &reg, 20), 8000);
        assert!(e.committed().players[0].hand.is_empty());
    }
    #[test]
    fn declined_security_add_does_not_trigger_and_preserves_hand() {
        let reg = registry(vec![]);
        let mut g = game();
        g.players[0].hand = vec!["LM-023".into(), "T-TAMER".into()];
        g.players[1].battle.push(instance(20, &["T-HIGH"]));
        let mut e = Engine::new(g, &reg);
        scripted(&mut e, play(), &[Answer::Bool(false)]);
        assert_eq!(e.committed().players[0].security.len(), 3);
        assert_eq!(e.committed().players[0].hand.len(), 1);
        assert_eq!(crate::effective_dp(e.committed(), &reg, 20), 14000);
    }
    #[test]
    fn option_use_and_recovery_share_one_turn_limit() {
        let reg = registry(vec![&OPTION]);
        let mut g = game();
        g.players[0].battle.push(instance(1, &["LM-023"]));
        g.players[0].hand = vec!["T-OPTION".into(), "T-OPTION".into()];
        g.players[1].battle.push(instance(20, &["T-HIGH"]));
        let mut e = Engine::new(g, &reg);
        scripted(
            &mut e,
            Action::UseOption {
                player: 0,
                hand_idx: 0,
            },
            &[Answer::Iids(vec![20])],
        );
        assert_eq!(crate::effective_dp(e.committed(), &reg, 20), 8000);
        scripted(
            &mut e,
            Action::UseOption {
                player: 0,
                hand_idx: 0,
            },
            &[],
        );
        assert_eq!(crate::effective_dp(e.committed(), &reg, 20), 8000);
        assert_eq!(e.committed().players[0].security.len(), 5);
    }

    #[test]
    fn option_use_before_recovery_triggers_once_on_either_players_turn() {
        for player in [0, 1] {
            let reg = registry(vec![
                &crate::cards::card_st3_15::CARD,
                &crate::cards::card_bt1_107::CARD,
            ]);
            let mut g = game();
            g.turn = player;
            let memory_sign = if player == 0 { 1 } else { -1 };
            g.memory = 10 * memory_sign;
            g.players[0].battle.push(instance(1, &["LM-023"]));
            g.players[1].battle = vec![instance(20, &["T-HIGH"]), instance(21, &["T-TAMER"])];
            g.players[player].hand = vec!["ST3-15".into(), "BT1-107".into()];
            let mut e = Engine::new(g, &reg);
            let card_ids = |cards: &[crate::CardInstance]| {
                cards
                    .iter()
                    .map(|card| {
                        let card = serde_json::to_value(card).unwrap();
                        card["identity"]["cid"].as_u64().unwrap()
                    })
                    .collect::<Vec<_>>()
            };
            let used_cards = card_ids(&e.committed().players[player].hand);
            assert!(used_cards.iter().all(|cid| *cid != 0));
            assert_ne!(used_cards[0], used_cards[1]);
            let security_before = e.committed().players[player].security.len();
            let option_target = if player == 0 { 20 } else { 1 };

            scripted(
                &mut e,
                Action::UseOption {
                    player,
                    hand_idx: 0,
                },
                &[Answer::Iids(vec![option_target]), Answer::Iids(vec![20])],
            );
            assert_eq!(e.committed().turn, player);
            assert_eq!(e.committed().memory, 8 * memory_sign);
            assert_eq!(
                e.committed().players[player].security.len(),
                security_before
            );
            assert_eq!(
                card_ids(&e.committed().players[player].trash),
                used_cards[..1]
            );
            assert_eq!(e.committed().players[player].trash[0].number(), "ST3-15");
            assert_eq!(crate::effective_dp(e.committed(), &reg, 20), 8000);
            assert_eq!(
                e.events().iter().filter(|event| matches!(event,
                    ClientEvent::EffectActivated { source, owner: 0, effect_ref: Some(effect_ref), .. }
                    if source.iid == Some(1)
                        && source.card.as_deref() == Some("LM-023")
                        && effect_ref.card == "LM-023"
                        && effect_ref.id == "main-3"
                )).count(),
                1
            );
            assert!(e.events().iter().any(|event| matches!(event,
                ClientEvent::DpChanged { card, to: Some(8000) }
                    if card.iid == Some(20) && card.card.as_deref() == Some("T-HIGH")
            )));

            scripted(
                &mut e,
                Action::UseOption {
                    player,
                    hand_idx: 0,
                },
                &[],
            );
            assert_eq!(e.committed().turn, player);
            assert_eq!(e.committed().memory, 2 * memory_sign);
            assert_eq!(
                e.committed().players[player].security.len(),
                security_before + 1
            );
            assert_eq!(card_ids(&e.committed().players[player].trash), used_cards);
            assert_eq!(e.committed().players[player].trash[1].number(), "BT1-107");
            assert!(e.committed().players[player].hand.is_empty());
            assert_eq!(crate::effective_dp(e.committed(), &reg, 20), 8000);
            assert!(!e.events().iter().any(|event| matches!(event,
                ClientEvent::EffectActivated { source, .. }
                    if source.iid == Some(1) && source.card.as_deref() == Some("LM-023")
            )));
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
            g.players[0].hand = vec!["LM-023".into()];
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
                Some(if accept { "LM-023" } else { "T-BLAST" })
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
        g.players[0].battle = vec![instance(1, &["LM-023"]), instance(90, &["T-BOUNCE"])];
        let mut e = Engine::new(g, &reg);
        scripted(&mut e, Action::ActivateMain { iid: 90 }, &[]);
        assert_eq!(e.committed().memory, 10 - 4);
        assert!(e.committed().players[0].hand.iter().any(|c| c == "LM-023"));
        assert_eq!(e.committed().players[0].battle.len(), 1);
    }

    #[test]
    fn security_choice_reads_current_option_cost_in_hand() {
        for tamers in [3, 4] {
            let reg = registry(vec![&crate::cards::card_bt2_099::CARD]);
            let mut g = game();
            g.players[0].hand = vec!["LM-023".into(), "BT2-099".into()];
            for i in 0..tamers {
                g.players[0].battle.push(instance(10 + i, &["T-TAMER"]));
            }
            let mut e = Engine::new(g, &reg);
            let choices = if tamers == 4 {
                vec![Answer::Indices(vec![0])]
            } else {
                vec![]
            };
            scripted(&mut e, play(), &choices);
            assert_eq!(
                e.committed().players[0].security.len(),
                if tamers == 4 { 4 } else { 3 }
            );
            assert_eq!(
                e.committed().players[0].hand.len(),
                usize::from(tamers == 3)
            );
        }
    }
    static MULTI: CardDef = CardDef {
        number: "T-MULTI",
        name: "Two color option",
        card_type: CardType::Option,
        colors: &[Color::Yellow, Color::Red],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };
    #[test]
    fn two_color_option_is_not_a_security_candidate() {
        let reg = registry(vec![&MULTI]);
        let mut g = game();
        g.players[0].hand = vec!["LM-023".into(), "T-MULTI".into()];
        let mut e = Engine::new(g, &reg);
        scripted(&mut e, play(), &[]);
        assert_eq!(e.committed().players[0].security.len(), 3);
        assert_eq!(e.committed().players[0].hand.len(), 1);
    }

    #[test]
    fn opponents_option_and_security_add_also_trigger_the_shared_box() {
        let reg = registry(vec![&OPTION]);
        let mut g = game();
        g.turn = 1;
        g.memory = -10;
        g.players[0].battle.push(instance(1, &["LM-023"]));
        g.players[1].battle = vec![instance(20, &["T-HIGH"]), instance(21, &["T-TAMER"])];
        g.players[1].hand = vec!["T-OPTION".into()];
        let mut e = Engine::new(g, &reg);
        scripted(
            &mut e,
            Action::UseOption {
                player: 1,
                hand_idx: 0,
            },
            &[Answer::Iids(vec![20])],
        );
        assert_eq!(crate::effective_dp(e.committed(), &reg, 20), 8000);
        assert_eq!(e.committed().players[1].security.len(), 7);
    }

    static SAKUYAMON: CardDef = CardDef {
        number: "T-SAKU",
        name: "サクヤモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        ..CardDef::EMPTY
    };
    static MAID: CardDef = CardDef {
        number: "T-MAID",
        name: "サクヤモン：巫女モード",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        ..CardDef::EMPTY
    };
    #[test]
    fn special_sakuyamon_line_is_exact_name_and_cost_one() {
        for base in ["T-SAKU", "T-MAID"] {
            let reg = registry(vec![&SAKUYAMON, &MAID]);
            let mut g = game();
            g.players[0].battle.push(instance(1, &[base]));
            g.players[0].hand = vec!["LM-023".into()];
            let mut e = Engine::new(g, &reg);
            let action = Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            };
            assert_eq!(
                crate::legal_actions(e.committed(), &reg)
                    .unwrap()
                    .contains(&action),
                base == "T-SAKU"
            );
            if base == "T-SAKU" {
                scripted(&mut e, action, &[]);
                assert_eq!(e.committed().memory, 9);
            }
        }
    }
}
