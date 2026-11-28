//! BT14-093 Emissary of Hope（希望の使者） — Option / Yellow / play 1
//! [Effect]
//!   [Main] Search your security stack. 1 of your Digimon may digivolve into 1 yellow level 6 or
//!     lower Digimon card with the [Vaccine] trait among them without paying the cost. Then, shuffle
//!     your security stack. If digivolved by this effect, and you have a Tamer with [T.K. Takaishi]
//!     in its name, ＜Recovery +1 (Deck)＞.
//! [Inherited] (none)
//! [Security] You may play 1 [Patamon] from your hand or trash without paying the cost. Then, add
//!     this card to the hand.
//! Q&A: Q2468 you may search security and choose NOT to digivolve (then you still shuffle). Q2469 the
//!   §8-1-3 digivolution bonus draw happens when the security card is placed on top; Q2470 the
//!   digivolved card's [When Digivolving] resolves AFTER the rest-of-effect (the shuffle / Recovery)
//!   — the private inspection remains held through the actual digivolution and bonus draw, then
//!   finishes with a shuffle before the conditional Recovery. Pending When Digivolving effects
//!   wait until this complete parent effect finishes.

use crate::card_query::catalog::bt14_093 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt14_093::DIGIVOLVE_GATE;
use crate::decision::prompt::catalog::bt14_093::SEC_PLAY_GATE;
use crate::decision::prompt::catalog::bt14_093::SOURCE_PICK;
use crate::decision::prompt::catalog::bt14_093::TARGET_PICK;

/// A yellow Lv≤6 [Vaccine] Digimon card (the digivolve-into security target).
fn yellow_le6_vaccine() -> CardFilter {
    CardFilter::any()
        .card_type(CardType::Digimon)
        .color(Color::Yellow)
        .max_level(6)
        .with_trait(&crate::card_query::catalog::bt14_093::TRAIT_EXACT_1)
}

/// A Digimon named [Patamon] (alias-aware) — the security free-play candidate.
fn patamon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon && query::NAME_EXACT_PATAMON.matches(&d)
}

/// A battle-area Tamer with [T.K. Takaishi] in its name.
fn controls_tk(ctx: &Ctx) -> bool {
    controls_field_card(ctx.game, ctx.registry, ctx.controller, |d| {
        d.is_tamer() && d.matches_name(&query::NAME_CONTAINS_2)
    })
}

fn main_digivolve_from_security(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::then_sequence(
        vec![Op::InspectSecurity { player: p }],
        move |ctx, applied| {
            let Some(batch) = applied.reveal_batch(0) else {
                return Ok(Outcome::Nothing);
            };
            let own = ctx.all_digimons(Filter::your_digimon());
            let Some((target, index)) = ctx.pick_inspected_security_where_gated(
                batch.clone(),
                yellow_le6_vaccine(),
                &own,
                |src, card| card.security_digivolution_available(&src),
                &DIGIVOLVE_GATE,
                &SOURCE_PICK,
                &TARGET_PICK,
            )?
            else {
                return Ok(Outcome::Sequence(vec![Op::FinishSecurityInspection {
                    batch,
                }]));
            };
            Ok(Outcome::then_sequence(
                vec![Op::DigivolveInspectedSecurity {
                    batch: batch.clone(),
                    index,
                    target,
                    payment: Payment::WithoutPaying,
                }],
                move |_, applied| {
                    let digivolved = applied.took_effect(0);
                    Ok(Outcome::then_sequence(
                        vec![Op::FinishSecurityInspection { batch }],
                        move |ctx, _| {
                            Ok(if digivolved && controls_tk(ctx) {
                                Outcome::Sequence(vec![Op::ToSecurityFromDeck { player: p, n: 1 }])
                            } else {
                                Outcome::Nothing
                            })
                        },
                    ))
                },
            ))
        },
    ))
}

fn security_play_patamon_add_self(ctx: &ActivationCtx) -> RunResult {
    let play =
        pick_free_play_from_zones_gated(ctx, &[Zone::Hand, Zone::Trash], patamon, &SEC_PLAY_GATE)?;
    Ok(if let Some(play) = play {
        Outcome::then_sequence(vec![play], just(vec![Op::ReturnThisSecurityCard]))
    } else {
        Outcome::Sequence(vec![Op::ReturnThisSecurityCard])
    })
}

pub static CARD: CardDef = CardDef {
    number: "BT14-093",
    name: "希望の使者",
    card_type: CardType::Option,
    colors: &[Color::Yellow],
    play_cost: CardNumber::new(1),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-1",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] You may play 1 [Patamon] from your hand or trash without paying the cost. Then, add this card to the hand.",
                "【セキュリティ】自分の手札かトラッシュから、「パタモン」1枚をコストを支払わずに登場できる。その後、このカードを手札に加える。",
                "【安全區】從我方的手牌或廢卡區中，1張「巴達獸」不需耗費消耗值即可登場。之後，將這張卡片加入手牌。",
                "【安防】可以从我方的手牌或废弃区中，不支付费用登场1张“巴达兽”。此后，此卡牌加入手牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] Search your security stack. 1 of your Digimon may digivolve into 1 yellow level 6 or lower Digimon card with the [Vaccine] trait among them without paying the cost. Then, shuffle your security stack. If digivolved by this effect, and you have a Tamer with [T.K. Takaishi] in its name, ＜Recovery +1 (Deck)＞.",
                "【メイン】自分のセキュリティを全て確認する。自分のデジモン1体をその中の特徴に「ワクチン種」を持つ黄のLv.6以下のデジモンカード1枚にコストを支払わずに進化できる。その後、自分のセキュリティをシャッフルする。この効果で進化して、名称に「高石タケル」を含む自分のテイマーがいるなら、≪リカバリー+1《デッキ》≫。",
                "【主要】確認我方安全區全數卡片。我方1隻數碼寶貝不需耗費消耗值即可進化成其中1張擁有「疫苗種」特徵黃色Lv.6以下的數碼寶貝卡。之後，將我方安全區卡片洗牌。若場上存在我方以此效果進化名稱包含「高石岳」的馴獸師，《復活+1《卡組》》。",
                "【主要】确认我方所有的安防卡牌内容。可以不支付费用将我方1只数码宝贝进化成其中1张拥有“疫苗种”特征且等级不高于Lv.6的黄色数码宝贝卡牌。此后，将我方的安防卡牌进行洗牌。若选择通过此效果进化，且我方场上存在名称中包含“高石岳”的驯兽师，则《恢复+1〈卡组〉》。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_digivolve_from_security(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_play_patamon_add_self(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.3 [Patamon] (the field source + security free-play candidate).
    static PATAMON: CardDef = CardDef {
        number: "T-PATA",
        name: "パタモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        attribute: Attribute::Vaccine,
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A yellow Lv.4 [Vaccine] Angemon whose line accepts [Patamon] — the digivolve-into security card.
    // Its [When Digivolving] draws 1 (the signal the digivolve chain ran).
    static ANGEMON: CardDef = CardDef {
        number: "T-ANGE",
        name: "エンジェモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        attribute: Attribute::Vaccine,
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        // "[Vaccine] trait" is read via `base_traits` (the traits list), the BT14 convention.
        traits: &[crate::TypeTrait::ANGEL],
        digivolve: &[DigivolveReq {
            name: Some("パタモン"),
            cost: 2,
            ..DigivolveReq::EMPTY
        }],
        effects: &[Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                        player: ctx.controller,
                        n: 1,
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static TK: CardDef = CardDef {
        number: "T-TK",
        name: "高石タケル",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Main]: digivolve a field [Patamon] into the [Angemon] in security; the [When Digivolving]
    // draws (chain ran); the security card left; with T.K. → ＜Recovery +1＞.
    #[test]
    fn main_digivolves_from_security_with_tk_recovery() {
        let reg = Registry::new(vec![&CARD, &PATAMON, &ANGEMON, &TK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-PATA"])); // the field source
        g.players[0].battle.push(inst(2, &["T-TK"])); // T.K. Tamer (also yellow §4-22 colour)
        g.players[0].hand = vec!["BT14-093".into()];
        g.players[0].security = vec![SecCard::down("T-ANGE".into())];
        g.players[0].deck = vec!["T-PATA".into(); 6]; // §8-1-3 draw + Recovery fuel
        let sec_before = g.players[0].security.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        let src = c.players[0].battle.iter().find(|i| i.iid == 1).unwrap();
        assert_eq!(
            src.stack_top().map(String::as_str),
            Some("T-ANGE"),
            "digivolved into the security card"
        );
        // ＜Recovery +1＞ replaced the consumed security card: net security count unchanged (−1 the
        // digivolved card, +1 the Recovery). So it equals `sec_before`.
        assert_eq!(
            c.players[0].security.len(),
            sec_before,
            "Recovery +1 (Deck) replaced the used security card"
        );
    }

    /// One legal source: there is nothing to ask about it, so the sequence is the gate and the
    /// security card — the same two windows this card has always shown. A widened or narrowed
    /// candidate list reshapes it, which a reactive "answer index 0" test cannot see.
    #[test]
    fn one_source_asks_only_for_the_security_card() {
        let reg = Registry::new(vec![&CARD, &PATAMON, &ANGEMON, &TK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-PATA"])); // the field source
        g.players[0].battle.push(inst(2, &["T-TK"])); // T.K. Tamer (also yellow §4-22 colour)
        g.players[0].hand = vec!["BT14-093".into()];
        g.players[0].security = vec![SecCard::down("T-ANGE".into())];
        g.players[0].deck = vec!["T-PATA".into(); 6]; // §8-1-3 draw + Recovery fuel
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut prompts: Vec<String> = Vec::new();
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            prompts.push(match &kind {
                DecisionKind::YesNo | DecisionKind::Confirm => "YesNo".to_string(),
                DecisionKind::ChooseCards {
                    options, min, max, ..
                } => format!("Cards{options:?} {min}..{max}"),
                DecisionKind::ChooseDigimon {
                    options, min, max, ..
                } => {
                    format!("Digimon{options:?} {min}..{max}")
                }
                DecisionKind::ChooseMode { labels, .. } => format!("Mode({})", labels.len()),
                other => format!("{other:?}"),
            });
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options.iter().take(1).copied().collect()))
                }
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Indices(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(prompts, ["YesNo", "Cards[\"T-ANGE\"] 1..1"]);
    }

    /// Two of your Digimon can reach the same security card. The card comes first — "Search your
    /// security stack" is what the text authorises before it names the digivolving Digimon
    /// (§15-1-2) — and only then the source, on the board: a `ChooseCards` option is a card FACE,
    /// so offering the pair as cards would show the same Angemon twice with nothing on either tile
    /// to say which stack it belongs to. The digivolve lands on the source that was named.
    #[test]
    fn two_sources_for_one_security_card_are_told_apart_on_the_board() {
        let reg = Registry::new(vec![&CARD, &PATAMON, &ANGEMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-PATA"]));
        g.players[0].battle.push(inst(3, &["T-PATA"])); // the second legal source
        g.players[0].hand = vec!["BT14-093".into()];
        g.players[0].security = vec![SecCard::down("T-ANGE".into())];
        g.players[0].deck = vec!["T-PATA".into(); 6];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut prompts: Vec<String> = Vec::new();
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            prompts.push(match &kind {
                DecisionKind::YesNo | DecisionKind::Confirm => "YesNo".to_string(),
                DecisionKind::ChooseCards {
                    options, min, max, ..
                } => format!("Cards{options:?} {min}..{max}"),
                DecisionKind::ChooseDigimon {
                    options, min, max, ..
                } => {
                    format!("Digimon{options:?} {min}..{max}")
                }
                other => format!("{other:?}"),
            });
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                // Name the SECOND Patamon — the one an ambiguous card list could not point at.
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![3])),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Indices(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            prompts,
            ["YesNo", "Cards[\"T-ANGE\"] 1..1", "Digimon[1, 3] 1..1"]
        );
        let c = e.committed();
        let chosen = c.players[0].battle.iter().find(|i| i.iid == 3).unwrap();
        assert_eq!(
            chosen.stack_top().map(String::as_str),
            Some("T-ANGE"),
            "the named source digivolved"
        );
        let other = c.players[0].battle.iter().find(|i| i.iid == 1).unwrap();
        assert_eq!(
            other.stack(),
            vec!["T-PATA".to_string()],
            "the source that was not named is untouched"
        );
    }

    fn inspection_survives_followup_pause(target_pause: usize, duplicate: bool) {
        let reg = crate::card_registry();
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle = vec![inst(1, &["ST3-04"]), inst(3, &["ST3-04"])];
        g.players[0].hand = vec![CARD.number.into()];
        let cards = if duplicate {
            vec!["ST3-07", "ST2-13", "ST3-07"]
        } else {
            vec!["ST3-07", "ST2-13"]
        };
        g.players[0].security = cards.iter().map(|c| SecCard::down((*c).into())).collect();
        g.players[0].deck = vec!["ST3-01".into(); 4];
        let mut e = Engine::new(g, &reg);
        let action = Action::UseOption {
            player: 0,
            hand_idx: 0,
        };
        assert!(
            crate::legal_actions(e.game(), &reg)
                .expect("board query settles")
                .contains(&action)
        );
        assert_eq!(e.act(action), StepResult::AwaitDecision);
        for pause in 0..=target_pause {
            let before = e.decision().unwrap().clone();
            let saved = serde_json::to_string(&e.snapshot()).unwrap();
            e = Engine::restore(serde_json::from_str(&saved).unwrap(), &reg);
            assert_eq!(e.decision(), Some(&before));
            let d = e.decision().unwrap();
            assert_eq!(d.chooser, 0);
            assert!(
                d.prompt.revealed.is_empty(),
                "private view must not become public reveal"
            );
            if pause == 0 || pause == target_pause || duplicate {
                let view = d
                    .prompt
                    .inspection
                    .as_ref()
                    .expect("full private inspection at every restored pause");
                assert_eq!(view.zone, CardZone::Security);
                assert_eq!(
                    view.cards
                        .iter()
                        .map(|c| c.card.as_str())
                        .collect::<Vec<_>>(),
                    cards
                );
                let mapping = view
                    .cards
                    .iter()
                    .map(|c| c.option_index)
                    .collect::<Vec<_>>();
                assert_eq!(
                    mapping,
                    if pause == 1 {
                        if duplicate {
                            vec![Some(0), None, Some(1)]
                        } else {
                            vec![Some(0), None]
                        }
                    } else {
                        vec![None; cards.len()]
                    }
                );
            }
            let answer = match pause {
                0 => {
                    assert_eq!(d.kind, DecisionKind::YesNo);
                    Answer::Bool(true)
                }
                1 => {
                    assert_eq!(
                        d.kind,
                        DecisionKind::ChooseCards {
                            locations: Vec::new(),
                            hidden: Vec::new(),
                            piles: Vec::new(),
                            positions: Vec::new(),
                            options: vec!["ST3-07".into(); if duplicate { 2 } else { 1 }],
                            min: 1,
                            max: 1,
                            zones: vec![],
                            name_keys: vec![],
                            allow_none: false,
                        }
                    );
                    Answer::Indices(vec![if duplicate { 1 } else { 0 }])
                }
                _ => {
                    assert_eq!(
                        d.kind,
                        DecisionKind::ChooseDigimon {
                            options: vec![1, 3],
                            min: 1,
                            max: 1,
                            allow_none: false,
                        }
                    );
                    Answer::Iids(vec![3])
                }
            };
            let result = e.answer_choice(answer);
            if pause < 2 {
                assert_eq!(result, StepResult::AwaitDecision);
            } else {
                assert_eq!(result, StepResult::Idle);
                assert_eq!(
                    e.committed().players[0]
                        .battle
                        .iter()
                        .find(|i| i.iid == 3)
                        .unwrap()
                        .stack()
                        .last()
                        .map(String::as_str),
                    Some("ST3-07")
                );
            }
        }
    }

    #[test]
    fn inspection_survives_required_card_restore() {
        inspection_survives_followup_pause(1, false);
    }
    #[test]
    fn inspection_survives_required_source_restore() {
        inspection_survives_followup_pause(2, false);
    }
    #[test]
    fn inspection_survives_duplicate_card_restore() {
        inspection_survives_followup_pause(2, true);
    }

    // [Main] decline: search but don't digivolve → just shuffle (the source stays, the security card stays).
    #[test]
    fn main_may_decline_just_shuffles() {
        let reg = Registry::new(vec![&CARD, &PATAMON, &ANGEMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-PATA"]));
        g.players[0].hand = vec!["BT14-093".into()];
        g.players[0].security = vec![SecCard::down("T-ANGE".into())];
        g.players[0].deck = vec!["T-PATA".into(); 6];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)), // decline (Q2468)
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        let src = c.players[0].battle.iter().find(|i| i.iid == 1).unwrap();
        assert_eq!(
            src.stack(),
            vec!["T-PATA".to_string()],
            "did NOT digivolve (declined)"
        );
        assert!(
            c.players[0].security.iter().any(|s| s.card == "T-ANGE"),
            "the security card stayed"
        );
    }

    // [Security]: play a [Patamon] free, then add Emissary to hand.
    #[test]
    fn security_plays_patamon_and_adds_self() {
        let reg = Registry::new(vec![&CARD, &PATAMON]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, &["T-PATA"])); // p1 attacker
        g.players[0].hand = vec!["T-PATA".into()];
        g.players[0].security = vec!["BT14-093".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-PATA")),
            "[Patamon] played for free from hand"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"BT14-093".to_string()),
            "Emissary added to hand"
        );
    }
}
