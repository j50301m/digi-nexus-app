//! LM-025 Cyberdramon ACE（サイバードラモンACE） — Digimon / black / Lv.5 / DP 8000 / play 5.
//! Ultimate / Vaccine / Cyborg.
//! Digivolve: black Lv.4: cost 3.
//! Effect: [Hand] [Counter] ＜Blast Digivolve＞ (Your Digimon may digivolve into this card without paying the cost.)[On Play] [When Digivolving] Reveal the top 5 cards of your deck. You may play 1 black Tamer card with a play cost of 4 or less among them without paying the cost. Return the rest to the top or bottom of the deck. Then, if you have a Tamer, ＜De-Digivolve 1＞ 1 of your opponent's Digimon.
//! [Special Rule] ＜Overflow (-3)＞ (As this card moves from the field or under a card to an area other than those, lose 3 memory.)
//! Inherited: [When Attacking] [Once Per Turn] ＜De-Digivolve 1＞ 1 of your opponent's Digimon.
//! Security: none
//! Rules: §15-6, §15-8-3-7, §15-9, §15-10; source: https://digimoncard.com/rule/?card_no=LM-025

//! Official Q&A: none published.

use crate::cards::prelude::*;
use crate::decision::prompt::catalog::lm_025::*;
fn counter(ctx: &Ctx) -> RunResult {
    let sources = ctx.blast_digivolve_sources("LM-025");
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
fn reveal_play(ctx: &Ctx) -> RunResult {
    Ok(Outcome::then_sequence(
        vec![Op::BeginReveal {
            player: ctx.controller,
            n: 5,
        }],
        |ctx, applied| {
            let Some(batch) = applied.reveal_batch(0) else {
                return Ok(Outcome::Nothing);
            };
            let revealed = ctx.revealed(&batch);
            let picked = ctx
                .for_play(
                    ctx.controller,
                    CardZone::Deck,
                    pick_cards_from_revealed_where(
                        ctx,
                        &revealed,
                        |d| {
                            d.is_tamer_card()
                                && d.has_color(Color::Black)
                                && d.is_play_cost_at_most(4)
                        },
                        0,
                        1,
                        &PLAY_PICK,
                    ),
                )?
                .first()
                .copied();
            if let Some(offset) = picked {
                Ok(Outcome::then_sequence(
                    vec![Op::PlayRevealedCardWithPayment {
                        batch: batch.clone(),
                        offset,
                        payment: Payment::WithoutPaying,
                        trigger_on_play: true,
                        enters_suspended: false,
                    }],
                    move |ctx, _| return_revealed(ctx, batch),
                ))
            } else {
                return_revealed(ctx, batch)
            }
        },
    ))
}
fn return_revealed(ctx: &Ctx, batch: RevealBatch) -> RunResult {
    let op = return_owned_revealed_top_or_bottom_op(ctx, batch)?;
    Ok(Outcome::then_sequence(vec![op], |ctx, _| {
        if has_tamer(ctx) {
            dedigivolve(ctx)
        } else {
            Ok(Outcome::Nothing)
        }
    }))
}
fn dedigivolve(ctx: &Ctx) -> RunResult {
    Ok(
        match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEDIGIVOLVE_PICK)? {
            Some(iid) => Outcome::Sequence(vec![Op::DeDigivolve { iid, max: 1 }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "LM-025",
    name: "サイバードラモンACE",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    form: Form::Ultimate,
    attribute: Attribute::Vaccine,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(5),
    traits: &[crate::TypeTrait::CYBORG],
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    also_named: &["サイバードラモン"],
    properties: &[Property::BlastDigivolve, Property::Overflow(3)],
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
                run: |ctx| reveal_play(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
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
                "[On Play] [When Digivolving] Reveal the top 5 cards of your deck. You may play 1 black Tamer card with a play cost of 4 or less among them without paying the cost. Return the rest to the top or bottom of the deck. Then, if you have a Tamer, ＜De-Digivolve 1＞ 1 of your opponent's Digimon.",
                "【登場時】【進化時】自分のデッキの上から5枚オープンする。その中の黒の登場コスト4以下のテイマーカード1枚をコストを支払わずに登場できる。残りはデッキの上か下だけに戻す。その後、自分のテイマーがいるなら、相手のデジモン1体を≪退化1≫。",
                "【登場時】【進化時】從我方卡組最上面翻開5張卡片。其中1張黑色登場消耗值4以下的馴獸師卡不需耗費消耗值即可登場。其餘卡片只放回卡組上面或下面。之後，若場上存在我方馴獸師，將對方1隻數碼寶貝《退化1》。",
                "【登场时】【进化时】翻开我方卡组最上方的5张卡牌。可以不支付费用登场其中1张登场费用不高于4的黑色驯兽师卡牌。剩余的卡牌仅放回到卡组最上方或最下方。此后，若我方的场上存在驯兽师，则将对方的1只数码宝贝《退化1》。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] ＜De-Digivolve 1＞ 1 of your opponent's Digimon.",
                "【アタック時】[ターンに1回]相手のデジモン1体を≪退化1≫。",
                "【攻擊時】［每回合1次］將對方1隻數碼寶貝《退化1》。",
                "【攻击时】[每回合1次]将对方的1只数码宝贝《退化1》。",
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
    fn reveal_plays_tamer_before_checking_then_condition() {
        let reg = registry(vec![]);
        let mut g = game();
        g.players[0].hand = vec!["LM-025".into()];
        g.players[0].deck = vec![
            "T-FILL".into(),
            "T-FILL".into(),
            "T-FILL".into(),
            "T-FILL".into(),
            "T-TAMER".into(),
        ];
        g.players[1].battle.push(instance(20, &["T-LOW", "T-HIGH"]));
        let mut e = Engine::new(g, &reg);
        scripted(
            &mut e,
            play(),
            &[
                Answer::Indices(vec![0]),
                Answer::RoleIndices(vec![vec![], vec![0, 1, 2, 3]]),
                Answer::Iids(vec![20]),
            ],
        );
        assert_eq!(e.committed().players[0].battle.len(), 2);
        assert_eq!(e.committed().players[0].deck.len(), 4);
        assert_eq!(
            e.committed().players[1].battle[0]
                .stack_top()
                .map(String::as_str),
            Some("T-LOW")
        );
    }
    #[test]
    fn declining_reveal_play_returns_every_card_and_skips_without_tamer() {
        let reg = registry(vec![]);
        let mut g = game();
        g.players[0].hand = vec!["LM-025".into()];
        g.players[0].deck = vec!["T-TAMER".into()];
        g.players[1].battle.push(instance(20, &["T-LOW", "T-HIGH"]));
        let mut e = Engine::new(g, &reg);
        scripted(
            &mut e,
            play(),
            &[
                Answer::Indices(vec![]),
                Answer::RoleIndices(vec![vec![0], vec![]]),
            ],
        );
        assert_eq!(e.committed().players[0].deck.len(), 1);
        assert_eq!(e.committed().players[1].battle[0].stack().len(), 2);
    }
    #[test]
    fn inherited_attack_dedigivolves_without_tamer() {
        let reg = registry(vec![]);
        let mut g = game();
        g.players[0].battle.push(instance(1, &["LM-025", "T-HIGH"]));
        g.players[1].battle.push(instance(20, &["T-LOW", "T-HIGH"]));
        let mut e = Engine::new(g, &reg);
        scripted(&mut e, attack(), &[Answer::Iids(vec![20])]);
        assert_eq!(
            e.committed().players[1].battle[0]
                .stack_top()
                .map(String::as_str),
            Some("T-LOW")
        );
        assert_eq!(e.committed().players[1].security.len(), 5);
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
        level: CardNumber::new(4),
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
            g.players[0].hand = vec!["LM-025".into()];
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
                Some(if accept { "LM-025" } else { "T-BLAST" })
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
        g.players[0].battle = vec![instance(1, &["LM-025"]), instance(90, &["T-BOUNCE"])];
        let mut e = Engine::new(g, &reg);
        scripted(&mut e, Action::ActivateMain { iid: 90 }, &[]);
        assert_eq!(e.committed().memory, 10 - 3);
        assert!(e.committed().players[0].hand.iter().any(|c| c == "LM-025"));
        assert_eq!(e.committed().players[0].battle.len(), 1);
    }
}
