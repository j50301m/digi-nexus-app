//! LM-026 Megidramon ACE（メギドラモンACE） — Digimon / purple/red / Lv.6 / DP 12000 / play 7.
//! Mega / Virus / Evil Dragon / Four Great Dragons.
//! Digivolve: purple/red Lv.5: cost 4.
//! Effect: [Special Digivolution Condition] [Digivolve] Lv.5 w/[Growlmon] in name: Cost 3
//! [Hand] [Counter] ＜Blast Digivolve＞ (Your Digimon may digivolve into this card without paying the cost.)[On Play] [When Digivolving] Delete 1 of your opponent's 11000 DP or lower Digimon.[All Turns] When this Digimon would leave the battle area, play 1 [Guilmon] from its digivolution cards or your trash without paying the cost. If this effect played, place this Digimon as the played Digimon's bottom digivolution card.(Rule) Name: Also treated as [ChaosGallantmon].
//! [Special Rule] ＜Overflow (-4)＞ (As this card moves from the field or under a card to an area other than those, lose 4 memory.)
//! Inherited: [All Turns] Add 5000 to this Digimon's DP deletion effects' maximums.
//! Security: none
//! Rules: §15-6, §15-8-3-7, §15-9, §15-10; source: https://digimoncard.com/rule/?card_no=LM-026

//! Official Q&A: Q4029, Q4030, Q4031, Q4032.

use crate::card_query::catalog::lm_026 as query;

use crate::cards::prelude::*;
use crate::decision::prompt::catalog::lm_026::*;
fn counter(ctx: &Ctx) -> RunResult {
    let sources = ctx.blast_digivolve_sources("LM-026");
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

fn delete(ctx: &Ctx) -> RunResult {
    Ok(
        match ctx.pick_digimon_prompt(
            Filter::opponent_digimon()
                .max_dp(CardNumber::new(11000_i32).plus(ctx.dp_deletion_cap_bonus())),
            false,
            &DELETE_PICK,
        )? {
            Some(iid) => Outcome::Sequence(vec![Op::Delete { iid }]),
            None => Outcome::Nothing,
        },
    )
}
fn leave(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let mut sources: Vec<_> = ctx
        .game
        .instance(&me)
        .into_iter()
        .flat_map(|i| i.under_cards(ctx.registry))
        .filter(|(_, d)| query::GUILMON.matches(d))
        .map(|(position, _)| SelectionSource::Under {
            host: me.clone(),
            position,
        })
        .collect();
    sources.extend(
        ctx.game
            .trash(ctx.controller)
            .iter()
            .enumerate()
            .filter(|(_, c)| {
                ctx.registry
                    .get(c)
                    .is_some_and(|d| query::GUILMON.matches(&d))
            })
            .map(|(i, _)| SelectionSource::Trash(i)),
    );
    let Some(source) = ctx
        .choose_card_sources_prompt(&sources, (1, 1), &PLAY_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    let op = match source {
        SelectedSource::Under(card) => Op::PlayUnderCardAsDigimon {
            card,
            payment: Payment::WithoutPaying,
            trigger_on_play: true,
            then_grant: None,
        },
        SelectedSource::Trash(index) => Op::PlayCardFromZone {
            player: ctx.controller,
            zone: Zone::Trash,
            index,
            payment: Payment::WithoutPaying,
            trigger_on_play: true,
            then_grant: None,
            enters_suspended: false,
        },
        _ => return Ok(Outcome::Nothing),
    };
    Ok(Outcome::then_sequence(vec![op], move |_ctx, applied| {
        Ok(match applied.played().first().cloned() {
            Some(host) => {
                Outcome::Sequence(vec![Op::PlaceUnderAsDigivolution { source: me, host }])
            }
            None => Outcome::Nothing,
        })
    }))
}

pub static CARD: CardDef = CardDef {
    number: "LM-026",
    name: "メギドラモンACE",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Red],
    form: Form::Mega,
    attribute: Attribute::Virus,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(7),
    traits: &[
        crate::TypeTrait::EVIL_DRAGON,
        crate::TypeTrait::FOUR_GREAT_DRAGONS,
    ],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(5),
            name: Some("グラウモン"),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    properties: &[Property::BlastDigivolve, Property::Overflow(4)],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::DpDeletionCapBonus {
                amount: 5000,
                scope: DpDeletionCapScope::ThisDigimon,
            }],
        },
    }],
    also_named: &["メギドラモン", "カオスデュークモン"],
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
                run: |ctx| delete(ctx),
            },
        ),
        Effect::new(
            When::WouldLeaveSelf,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| leave(ctx),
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
                "[On Play] [When Digivolving] Delete 1 of your opponent's 11000 DP or lower Digimon.",
                "【登場時】【進化時】DP11000以下の相手のデジモン1体を消滅させる。",
                "【登場時】【進化時】消滅對方1隻DP值11000以下的數碼寶貝。",
                "【登场时】【进化时】消灭对方1只DP不高于11000的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When this Digimon would leave the battle area, play 1 [Guilmon] from its digivolution cards or your trash without paying the cost. If this effect played, place this Digimon as the played Digimon's bottom digivolution card.",
                "【お互いのターン】このデジモンがバトルエリアを離れるとき、このデジモンの進化元か自分のトラッシュから、「ギルモン」1枚をコストを支払わずに登場させる。この効果で登場したなら、このデジモンを登場したデジモンの進化元の下に置く。",
                "【雙方回合】此數碼寶貝即將離開戰鬥區時，從此數碼寶貝的進化元中或我方廢卡區中，1張「基爾獸」不需耗費消耗值即可登場。若以此效果登場，將此數碼寶貝放置在登場的數碼寶貝的進化元下面。",
                "【双方的回合】当此数码宝贝将要离开战斗区时，从此数码宝贝的进化源中或我方废弃区中，不支付费用登场1张“基尔兽”。若通过此效果登场，则将此数码宝贝置于登场数码宝贝的进化源最下方。",
            ),
        },
        EffectText {
            passive: &[PassiveEffectRef::Persistent(0)],
            id: "inherited-1",
            registrations: &[],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] Add 5000 to this Digimon's DP deletion effects' maximums.",
                "【お互いのターン】このデジモンのDP消滅効果の上限+5000。",
                "【雙方回合】此數碼寶貝的DP消滅效果的上限+5000。",
                "【双方的回合】此数码宝贝的DP消灭效果的上限+5000。",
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
    fn digivolve() -> Action {
        Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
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

    static GUILMON: CardDef = CardDef {
        number: "T-GUIL",
        name: "ギルモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static REMOVE: CardDef = CardDef {
        number: "T-REMOVE",
        name: "Removal",
        card_type: CardType::Option,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let iid = ctx
                    .all_digimons(Filter::your_digimon())
                    .first()
                    .cloned()
                    .unwrap();
                Ok(Outcome::Sequence(vec![Op::ReturnToHand { iid }]))
            },
        })],
        ..CardDef::EMPTY
    };
    #[test]
    fn leaving_plays_under_guilmon_then_places_only_top_without_overflow() {
        let reg = registry(vec![&GUILMON, &REMOVE]);
        let mut g = game();
        g.players[0]
            .battle
            .push(instance(1, &["T-FILL", "T-GUIL", "LM-026"]));
        g.players[0].hand = vec!["T-REMOVE".into()];
        let mut e = Engine::new(g, &reg);
        scripted(
            &mut e,
            Action::UseOption {
                player: 0,
                hand_idx: 0,
            },
            &[Answer::Indices(vec![0])],
        );
        let b = &e.committed().players[0].battle;
        assert_eq!(b.len(), 1);
        assert_eq!(b[0].stack(), ["LM-026", "T-GUIL"]);
        assert_eq!(e.committed().memory, 10);
        assert!(e.committed().players[0].trash.iter().any(|c| c == "T-FILL"));
    }
    #[test]
    fn leave_selection_is_mandatory_and_trash_source_works_after_restore() {
        let reg = registry(vec![&GUILMON, &REMOVE]);
        let mut g = game();
        g.players[0].battle.push(instance(1, &["LM-026"]));
        g.players[0].trash.push("T-GUIL".into());
        g.players[0].hand = vec!["T-REMOVE".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        let saved = serde_json::to_vec(&e.snapshot()).unwrap();
        let mut e = Engine::restore(serde_json::from_slice(&saved).unwrap(), &reg);
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![])),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle);
        assert_eq!(
            e.committed().players[0].battle[0].stack(),
            ["LM-026", "T-GUIL"]
        );
        assert_eq!(e.committed().memory, 10);
    }
    #[test]
    fn missing_guilmon_allows_original_leave_and_overflow() {
        let reg = registry(vec![&REMOVE]);
        let mut g = game();
        g.players[0].battle.push(instance(1, &["LM-026"]));
        g.players[0].hand = vec!["T-REMOVE".into()];
        let mut e = Engine::new(g, &reg);
        scripted(
            &mut e,
            Action::UseOption {
                player: 0,
                hand_idx: 0,
            },
            &[],
        );
        assert!(e.committed().players[0].battle.is_empty());
        assert!(e.committed().players[0].hand.iter().any(|c| c == "LM-026"));
        assert_eq!(e.committed().memory, 6);
    }
    #[test]
    fn inherited_bonus_extends_numeric_deletion_on_actual_digivolution() {
        let reg = registry(vec![]);
        let mut g = game();
        g.players[0].battle.push(instance(1, &["LM-026", "T-BASE"]));
        g.players[0].hand = vec!["LM-026".into()];
        g.players[1].battle.push(instance(20, &["T-HIGH"]));
        let mut e = Engine::new(g, &reg);
        scripted(&mut e, digivolve(), &[Answer::Iids(vec![20])]);
        assert!(e.committed().players[1].battle.is_empty());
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
            g.players[0].hand = vec!["LM-026".into()];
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
                Some(if accept { "LM-026" } else { "T-BLAST" })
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
        g.players[0].battle = vec![instance(1, &["LM-026"]), instance(90, &["T-BOUNCE"])];
        let mut e = Engine::new(g, &reg);
        scripted(&mut e, Action::ActivateMain { iid: 90 }, &[]);
        assert_eq!(e.committed().memory, 10 - 4);
        assert!(e.committed().players[0].hand.iter().any(|c| c == "LM-026"));
        assert_eq!(e.committed().players[0].battle.len(), 1);
    }

    #[test]
    fn failed_guilmon_play_does_not_move_megidramon_under_an_unrelated_card() {
        let reg = registry(vec![&GUILMON, &REMOVE, &crate::cards::card_bt9_047::CARD]);
        let mut g = game();
        g.players[0].battle.push(instance(1, &["T-GUIL", "LM-026"]));
        g.players[1].battle.push(instance(20, &["BT9-047"]));
        g.players[0].hand = vec!["T-REMOVE".into()];
        let mut e = Engine::new(g, &reg);
        scripted(
            &mut e,
            Action::UseOption {
                player: 0,
                hand_idx: 0,
            },
            &[Answer::Indices(vec![0])],
        );
        assert!(e.committed().players[0].battle.is_empty());
        assert!(e.committed().players[0].hand.iter().any(|c| c == "LM-026"));
        assert!(e.committed().players[0].trash.iter().any(|c| c == "T-GUIL"));
        assert_eq!(e.committed().memory, 6);
    }

    static GROWLMON: CardDef = CardDef {
        number: "T-GROWL",
        name: "メガログラウモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        ..CardDef::EMPTY
    };
    #[test]
    fn special_growlmon_name_fragment_digivolves_for_three() {
        let reg = registry(vec![&GROWLMON]);
        let mut g = game();
        g.players[0].battle.push(instance(1, &["T-GROWL"]));
        g.players[0].hand = vec!["LM-026".into()];
        let mut e = Engine::new(g, &reg);
        scripted(&mut e, digivolve(), &[]);
        assert_eq!(e.committed().memory, 7);
        assert_eq!(
            e.committed().players[0].battle[0]
                .stack_top()
                .map(String::as_str),
            Some("LM-026")
        );
    }
}
