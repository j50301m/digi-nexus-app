//! LM-043 Darkdramon ACE（ダークドラモンACE） — Digimon / black/purple / Lv.6 / DP 12000 / play 7.
//! Mega / Virus / Cyborg / D-Brigade / ACCEL.
//! Digivolve: black/purple Lv.5: cost 4.
//! Effect: [Special Digivolution Condition] [Digivolve] Lv.5 w/[D-Brigade]/[ACCEL] trait: Cost 3
//! {Hand} [Counter] ＜Blast Digivolve＞ (Your Digimon may digivolve into this card without paying the cost.)＜Scapegoat＞[On Play] [When Digivolving] ＜De-Digivolve 1＞ 1 of your opponent's Digimon. Then, delete all of their Digimon with the lowest play cost.
//! [Special Rule] ＜Overflow (-4)＞ (As this card moves from the field or under a card to an area other than those, lose 4 memory.)
//! Inherited: ＜Collision＞ (During this Digimon's attack, give all of your opponent's Digimon ＜Blocker＞, and the opponent blocks if able.)
//! Security: none
//! Rules: §15-6, §15-8-3-7, §15-9, §15-10; source: https://digimoncard.com/rule/?card_no=LM-043

//! Official Q&A: none published.

use crate::cards::prelude::*;
use crate::decision::prompt::catalog::lm_043::*;
fn counter(ctx: &Ctx) -> RunResult {
    let sources = ctx.blast_digivolve_sources("LM-043");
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

fn dedigivolve(ctx: &Ctx) -> RunResult {
    if let Some(iid) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEDIGIVOLVE_PICK)?
    {
        Ok(Outcome::then_sequence(
            vec![Op::DeDigivolve { iid, max: 1 }],
            |ctx, _| delete_lowest(ctx),
        ))
    } else {
        delete_lowest(ctx)
    }
}
fn delete_lowest(ctx: &Ctx) -> RunResult {
    let cands = ctx.all_digimons(Filter::opponent_digimon());
    let lowest = CardNumber::lowest(
        cands
            .iter()
            .map(|i| ctx.game.effective_play_cost(ctx.registry, i)),
    );
    let targets = cands
        .into_iter()
        .filter(|i| {
            ctx.game
                .effective_play_cost(ctx.registry, i)
                .equal_to(lowest)
        })
        .collect();
    Ok(Outcome::Sequence(
        Simultaneous::Delete { targets }.into_ops(),
    ))
}

pub static CARD: CardDef = CardDef {
    number: "LM-043",
    name: "ダークドラモンACE",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Purple],
    form: Form::Mega,
    attribute: Attribute::Virus,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(7),
    traits: &[
        crate::TypeTrait::CYBORG,
        crate::TypeTrait::D_BRIGADE,
        crate::TypeTrait::ACCEL,
    ],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(5),
            traits: &["D-ブリガード"],
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(5),
            traits: &["アクセル"],
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    also_named: &["ダークドラモン"],
    properties: &[
        Property::BlastDigivolve,
        Property::Overflow(4),
        Property::Scapegoat,
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Collision)],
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
                run: |ctx| dedigivolve(ctx),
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
                "{Hand} [Counter]",
                "{手札}【カウンター】",
                "｛手牌｝【反擊】",
                "[手牌]【反击】",
            )),
            text: PromptText::new(
                "{Hand} [Counter] ＜Blast Digivolve＞ (Your Digimon may digivolve into this card without paying the cost.)",
                "{手札}【カウンター】≪ブラスト進化≫（自分のデジモンをこのカードにコストを支払わずに進化できる）",
                "｛手牌｝【反擊】《BLAST進化》（我方數碼寶貝不需耗費消耗值即可進化成這張卡片）",
                "[手牌]【反击】《突风进化》（我方的数码宝贝可以不支付费用进化成此卡牌）",
            ),
        },
        EffectText {
            passive: &[PassiveEffectRef::Property(2)],
            id: "main-2",
            registrations: &[],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new("＜Scapegoat＞", "≪スケープゴート≫", "《替身》", "《替罪》"),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] ＜De-Digivolve 1＞ 1 of your opponent's Digimon. Then, delete all of their Digimon with the lowest play cost.",
                "【登場時】【進化時】相手のデジモン1体を≪退化1≫。その後、最も登場コストの低い相手のデジモン全てを消滅させる。",
                "【登場時】【進化時】將對方1隻數碼寶貝《退化1》。之後，消滅對方全數登場消耗值最低的數碼寶貝。",
                "【登场时】【进化时】将对方的1只数码宝贝《退化1》。此后，消灭对方所有登场费用最低的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[PassiveEffectRef::Persistent(0)],
            id: "inherited-1",
            registrations: &[],
            section: EffectSection::Inherited,
            heading: None,
            text: PromptText::new(
                "＜Collision＞ (During this Digimon's attack, give all of your opponent's Digimon ＜Blocker＞, and the opponent blocks if able.)",
                "≪衝突≫（このデジモンのアタック中、相手のデジモン全てに≪ブロッカー≫を与え、相手は可能ならブロックする）",
                "《衝突》（此數碼寶貝進行攻擊中，對方全體數碼寶貝獲得《格擋》，且對方應盡可能進行格擋）",
                "《冲突》（此数码宝贝的攻击中，给与对方所有数码宝贝《阻挡者》效果，对方要尽可能阻挡）",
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

    #[test]
    fn deletion_recomputes_lowest_cost_after_dedigivolution_and_deletes_all_ties() {
        let reg = registry(vec![]);
        let mut g = game();
        g.players[0].hand = vec!["LM-043".into()];
        g.players[1].battle = vec![
            instance(20, &["T-LOW", "T-HIGH"]),
            instance(21, &["T-LOW"]),
            instance(22, &["T-HIGH"]),
        ];
        let mut e = Engine::new(g, &reg);
        scripted(&mut e, play(), &[Answer::Iids(vec![20])]);
        assert_eq!(e.committed().players[1].battle.len(), 1);
        assert_eq!(e.committed().players[1].battle[0].iid, 22);
    }
    #[test]
    fn no_sources_to_dedigivolve_still_deletes_lowest() {
        let reg = registry(vec![]);
        let mut g = game();
        g.players[0].hand = vec!["LM-043".into()];
        g.players[1].battle.push(instance(20, &["T-LOW"]));
        let mut e = Engine::new(g, &reg);
        scripted(&mut e, play(), &[Answer::Iids(vec![20])]);
        assert!(e.committed().players[1].battle.is_empty());
    }
    #[test]
    fn inherited_collision_forces_available_blocker() {
        let reg = registry(vec![]);
        let mut g = game();
        g.players[0].battle.push(instance(1, &["LM-043", "T-HIGH"]));
        g.players[1].battle.push(instance(20, &["T-LOW"]));
        let mut e = Engine::new(g, &reg);
        scripted(&mut e, attack(), &[Answer::Iids(vec![20])]);
        assert!(e.committed().players[1].battle.is_empty());
        assert_eq!(e.committed().players[1].security.len(), 6);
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
            g.players[0].hand = vec!["LM-043".into()];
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
                Some(if accept { "LM-043" } else { "T-BLAST" })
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
        g.players[0].battle = vec![instance(1, &["LM-043"]), instance(90, &["T-BOUNCE"])];
        let mut e = Engine::new(g, &reg);
        scripted(&mut e, Action::ActivateMain { iid: 90 }, &[]);
        assert_eq!(e.committed().memory, 10 - 4);
        assert!(e.committed().players[0].hand.iter().any(|c| c == "LM-043"));
        assert_eq!(e.committed().players[0].battle.len(), 1);
    }

    static STRONG: CardDef = CardDef {
        number: "T-STRONG",
        name: "Strong opponent",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(7),
        dp: CardNumber::new(20000),
        play_cost: CardNumber::new(15),
        ..CardDef::EMPTY
    };
    #[test]
    fn scapegoat_can_pay_with_another_digimon_or_decline() {
        for protect in [false, true] {
            let reg = registry(vec![&STRONG]);
            let mut g = game();
            g.players[0].battle = vec![instance(1, &["LM-043"]), instance(2, &["T-FILL"])];
            g.players[1]
                .battle
                .push(instance(20, &["T-STRONG"]).with_suspended(true));
            let mut e = Engine::new(g, &reg);
            scripted(
                &mut e,
                Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Digimon(20),
                },
                &[Answer::Iids(if protect { vec![2] } else { vec![] })],
            );
            assert_eq!(e.committed().players[0].battle.len(), 1);
            assert_eq!(
                e.committed().players[0].battle[0].iid,
                if protect { 1 } else { 2 }
            );
            assert_eq!(e.committed().memory, if protect { 10 } else { 6 });
        }
    }

    static BRIGADE: CardDef = CardDef {
        number: "T-BRIGADE",
        name: "Brigade source",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        traits: &[crate::TypeTrait::D_BRIGADE],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        ..CardDef::EMPTY
    };
    static ACCEL: CardDef = CardDef {
        number: "T-ACCEL",
        name: "Accel source",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        traits: &[crate::TypeTrait::ACCEL],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        ..CardDef::EMPTY
    };
    #[test]
    fn brigade_or_accel_special_line_digivolves_for_three() {
        for base in ["T-BRIGADE", "T-ACCEL"] {
            let reg = registry(vec![&BRIGADE, &ACCEL]);
            let mut g = game();
            g.players[0].battle.push(instance(1, &[base]));
            g.players[0].hand = vec!["LM-043".into()];
            let mut e = Engine::new(g, &reg);
            scripted(
                &mut e,
                Action::Digivolve {
                    player: 0,
                    hand_idx: 0,
                    target: 1,
                },
                &[],
            );
            assert_eq!(e.committed().memory, 7);
            assert_eq!(
                e.committed().players[0].battle[0]
                    .stack_top()
                    .map(String::as_str),
                Some("LM-043")
            );
        }
    }
}
