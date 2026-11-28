//! BT15-092 Revelation of Light（光の天啓） — Option / Yellow / play 4
//! [Effect]
//!   When an effect trashes this card from the security stack, activate this card's [Security]
//!     effects.
//!   [Main] Search your security stack. You may play 1 yellow level 4 or lower Digimon card among it
//!     without paying the cost. Then, shuffle your security stack. If you have a Tamer with [Kari
//!     Kamiya] in its name, place this card on top of your security stack.
//! [Inherited] (none)
//! [Security] All of your opponent's Digimon and security Digimon get -5000 DP until the end of your
//!     turn.
//!
//! References: Q6239, §13, §3-1-3-5, §9-1-5.

use crate::card_query::catalog::bt15_092 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt15_092::SEARCH_GATE;
use crate::decision::prompt::catalog::bt15_092::SEARCH_PICK;

/// "until the end of YOUR turn", from the controller's POV: on your own turn → `ThisTurn`; resolving
/// as a `[Security]` on the opponent's turn → your turn is next → `UntilNextTurn`.
fn until_your_turn_end(ctx: &Ctx) -> Duration {
    if ctx.game.turn() == ctx.controller {
        Duration::ThisTurn
    } else {
        Duration::UntilNextTurn
    }
}

/// The printed `[Security]` -5000 DP, applied via `When::Security` (reveal-check OR effect-trash).
fn security_minus_5000(ctx: &Ctx) -> RunResult {
    let opp = 1 - ctx.controller;
    let dur = until_your_turn_end(ctx);
    let mut ops = vec![Op::AddTimedAura {
        suspended: None,
        recipient: None,
        controller: ctx.controller,
        dp: -5000,
        keyword: None,
        requires_keyword: None,
        attack_unsuspended_scope: None,
        restriction: None,
        immunity: None,
        max_digivolution_cards: None,
        min_level: None,
        max_level: None,
        required_trait: None,
        effect: None,
        side: AuraSide::Opponent,
        duration: dur.clone(),
    }];
    // "and security Digimon" — the opponent's face-down Security Digimon (§13-1-8-3 battle).
    ops.push(Op::ModifySecurityDp {
        player: opp,
        delta: -5000,
        duration: dur,
    });
    Ok(Outcome::Sequence(ops))
}

fn main_search_play_shuffle(ctx: &Ctx) -> RunResult {
    Ok(Outcome::then_sequence(
        vec![Op::InspectSecurity {
            player: ctx.controller,
        }],
        |ctx, applied| {
            let Some(batch) = applied.reveal_batch(0) else {
                return main_kari_tail(ctx);
            };
            let picked = ctx.for_play(
                ctx.controller,
                CardZone::Security,
                ctx.pick_inspected_security_card_gated(
                    batch.clone(),
                    CardFilter::any()
                        .card_type(CardType::Digimon)
                        .color(Color::Yellow)
                        .max_level(4),
                    &SEARCH_GATE,
                    &SEARCH_PICK,
                ),
            )?;
            match picked {
                Some(index) => Ok(Outcome::then_sequence(
                    vec![Op::PlayInspectedSecurity {
                        batch: batch.clone(),
                        index,
                        trigger_on_play: true,
                        enters_suspended: false,
                    }],
                    move |ctx, _| finish_search(ctx, batch),
                )),
                None => finish_search(ctx, batch),
            }
        },
    ))
}

fn finish_search(_ctx: &Ctx, batch: RevealBatch) -> RunResult {
    Ok(Outcome::then_sequence(
        vec![Op::FinishSecurityInspection { batch }],
        |ctx, _| main_kari_tail(ctx),
    ))
}

fn main_kari_tail(ctx: &Ctx) -> RunResult {
    let has_kari = ctx.game.battle(ctx.controller).any(|i| {
        top_card_def(ctx.game, ctx.registry, i.iid())
            .is_some_and(|d| d.is_tamer() && d.matches_name(&query::NAME_CONTAINS_1))
    });
    Ok(if has_kari {
        Outcome::Sequence(vec![Op::PlaceThisCardFaceDownOnSecurity])
    } else {
        Outcome::Nothing
    })
}

pub static CARD: CardDef = CardDef {
    number: "BT15-092",
    name: "光の天啓",
    card_type: CardType::Option,
    colors: &[Color::Yellow],
    play_cost: CardNumber::new(4),
    security_effects_on_effect_trash: true,
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] Search your security stack. You may play 1 yellow level 4 or lower Digimon card among it without paying the cost. Then, shuffle your security stack. If you have a Tamer with [Kari Kamiya] in its name, place this card on top of your security stack.",
                "【メイン】自分のセキュリティを全て確認する。その中の黄のLv.4以下のデジモンカード1枚をコストを支払わずに登場できる。その後、自分のセキュリティをシャッフルする。名称に「八神ヒカリ」を含む自分のテイマーがいるなら、このカードを自分のセキュリティの上に置く。",
                "【主要】確認我方安全區全數卡片。其中1張黃色Lv.4以下的數碼寶貝卡不需耗費消耗值即可登場。之後，將我方安全區卡片洗牌。若場上存在我方名稱包含「八神嘉兒」的馴獸師，將這張卡片放置在安全區上面。",
                "【主要】确认我方所有的安防卡牌内容。可以不支付费用登场其中1张等级不高于Lv.4的黄色数码宝贝卡牌。此后，将我方的安防卡牌进行洗牌。若我方场上存在名称中包含“八神光”的驯兽师，则将此卡牌置于我方的安防区最上方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-box",
            registrations: &[0],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] All of your opponent's Digimon and security Digimon get -5000 DP until the end of your turn.",
                "【セキュリティ】自分のターン終了まで、相手のデジモンとセキュリティデジモン全てをDP-5000。",
                "【安全區】效果。\n【安全區】在我方回合結束前，對方的數碼寶貝和安全區數碼寶貝全體的DP值-5000。",
                "【安防】直到我方的回合结束为止，对方的所有数码宝贝和安防数码宝贝DP-5000。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_minus_5000(ctx),
            },
        ),
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_search_play_shuffle(ctx),
        }),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static YELLOW4: CardDef = CardDef {
        number: "T-Y4",
        name: "Yellowfourmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static YEL3: CardDef = CardDef {
        number: "T-Y3",
        name: "Yelmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static KARI: CardDef = CardDef {
        number: "T-KARI",
        name: "八神ヒカリ",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    // [Main]: play a yellow Lv.≤4 Digimon from security for free, then shuffle.
    #[test]
    fn main_plays_yellow_le4_from_security_and_shuffles() {
        let reg = Registry::new(vec![&CARD, &YELLOW4, &YEL3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, "T-Y3")); // yellow §4-22
        g.players[0].hand = vec!["BT15-092".into()];
        g.players[0].security = vec!["T-Y4".into()]; // a yellow Lv.4 in security to play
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
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-Y4")),
            "the yellow Lv.4 played from security for free"
        );
        assert!(
            !c.players[0].security.iter().any(|s| s.card == "T-Y4"),
            "it left the security stack"
        );
    }

    // [Main]: decline the optional play → just shuffle (no play).
    #[test]
    fn main_may_decline_the_play() {
        let reg = Registry::new(vec![&CARD, &YELLOW4, &YEL3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, "T-Y3"));
        g.players[0].hand = vec!["BT15-092".into()];
        g.players[0].security = vec!["T-Y4".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false)); // decline the play gate
        }
        let c = e.committed();
        assert!(
            c.players[0].security.iter().any(|s| s.card == "T-Y4"),
            "declined → the card stays in security"
        );
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-Y4"))
        );
    }

    /// The prompt sequence this search shows: a widened or narrowed candidate list
    /// reshapes it, which a reactive "answer index 0" test cannot see.
    #[test]
    fn the_search_offers_only_yellow_le4_digimon() {
        let reg = Registry::new(vec![&CARD, &YELLOW4, &YEL3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, "T-Y3"));
        g.players[0].hand = vec!["BT15-092".into()];
        g.players[0].security = vec!["T-Y4".into()];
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
        assert_eq!(prompts, ["YesNo", "Cards[\"T-Y4\"] 1..1"]);
    }

    // [Main] tail: with a [Kari Kamiya] Tamer, the used Option lands FACE DOWN on top of security
    // (marker) instead of the §9-1-5 trash. Decline the optional play to isolate the redirect.
    #[test]
    fn kari_redirects_used_card_facedown_to_security_top() {
        let reg = Registry::new(vec![&CARD, &YEL3, &KARI]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, "T-KARI")); // the [Kari Kamiya] Tamer
        g.players[0].hand = vec!["BT15-092".into()];
        g.players[0].security = vec!["T-Y3".into()]; // eligible yellow Lv.3; decline the optional play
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
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)), // decline the optional play
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[0].security.len(),
            sec_before + 1,
            "the used Revelation of Light was placed on top of security (Kari)"
        );
        // Face down → the top security card is NOT revealed (private placement, §3-1-3-5).
        assert!(
            !c.players[0].security.last().is_some_and(|s| s.faceup),
            "it was placed FACE DOWN"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "BT15-092"),
            "NOT trashed (§9-1-5 superseded)"
        );
    }

    // [Security] (reveal-check): all opponent battle Digimon get -5000 DP.
    #[test]
    fn security_minus_5000_to_opponent_digimon() {
        let reg = Registry::new(vec![&CARD, &FOE]);
        let mut g = Game::new();
        g.memory = -10;
        g.turn = 1; // p1's turn — p0's [Security] resolves during p1's attack
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, "T-FOE")); // p1 attacker (opponent of the security owner)
        g.players[0].security = vec!["BT15-092".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        assert_eq!(r, StepResult::Idle);
        assert!(!c.players[1].battle.iter().any(|i| i.iid == 1));
        assert_eq!(
            c.players[1]
                .trash
                .iter()
                .filter(|c| *c == FOE.number)
                .count(),
            1
        );
        assert!(c.players[0].trash.iter().any(|c| c == CARD.number));
        let mut g = c.clone();
        g.players[1].hand = vec![FOE.number.into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 1, idx: 0 }),
            StepResult::Idle
        );
        assert!(
            e.committed().players[1].battle.is_empty(),
            "later entrant also receives -5000 after the Option has left"
        );
        assert_eq!(
            e.committed().players[1]
                .trash
                .iter()
                .filter(|c| *c == FOE.number)
                .count(),
            2
        );
    }
    #[test]
    fn empty_candidate_search_still_inspects_and_restores_without_revealing() {
        let reg = Registry::new(vec![&CARD, &YEL3, &FOE]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.memory = 10;
        g.next_iid = 10;
        g.players[0].battle.push(inst(1, YEL3.number));
        g.players[0].hand = vec![CARD.number.into()];
        g.players[0].security = vec![FOE.number.into(); 3];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        let decision = e.decision().unwrap().clone();
        assert!(matches!(
            decision.kind,
            DecisionKind::ChooseCards { min: 0, max: 0, .. }
        ));
        assert_eq!(decision.prompt.inspection.as_ref().unwrap().cards.len(), 3);
        assert!(
            !e.events()
                .iter()
                .any(|event| matches!(event, ClientEvent::Revealed { .. }))
        );
        let mut e = Engine::restore(e.snapshot(), &reg);
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![0])),
            StepResult::AwaitDecision
        );
        assert_eq!(e.decision(), Some(&decision));
        assert_eq!(e.answer_choice(Answer::Indices(vec![])), StepResult::Idle);
        assert_eq!(e.committed().players[0].security.len(), 3);
        assert_eq!(e.committed().memory, 6);
        assert_eq!(e.committed().players[0].trash, [CARD.number]);
    }

    #[test]
    fn inspected_play_failure_keeps_card_and_still_finishes_kari_tail() {
        let reg = Registry::new(vec![&CARD, &YELLOW4, &KARI]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.memory = 10;
        g.next_iid = 10;
        g.players[0].battle.push(inst(1, KARI.number));
        g.players[0].hand = vec![CARD.number.into()];
        g.players[0].security = vec![YELLOW4.number.into()];
        g.cant_play_digimon_by_effect = Some(0);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert!(e.decision().unwrap().prompt.inspection.is_some());
        assert_eq!(
            e.answer_choice(Answer::Bool(true)),
            StepResult::AwaitDecision
        );
        let mut e = Engine::restore(e.snapshot(), &reg);
        assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle);
        assert_eq!(e.committed().players[0].security.len(), 2);
        assert_eq!(
            e.committed().players[0].security.last().unwrap().card,
            CARD.number
        );
        assert!(e.committed().players[0].trash.is_empty());
        assert_eq!(e.committed().players[0].battle.len(), 1);
    }
    /// Synthetic Would responder: the protected pool survives foreign security removal,
    /// while the real Kari deletion changes the parent's later condition.
    #[test]
    fn inspected_play_resumes_would_then_finishes_before_on_play() {
        static DRAWER: CardDef = CardDef {
            number: "T-SEC81-DRAW",
            name: "Security drawer",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(5),
            effects: &[Effect::new(
                When::OnPlay,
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
        static WITNESS: CardDef = CardDef {
            number: "T-SEC81-WOULD",
            name: "Would witness",
            card_type: CardType::Tamer,
            effects: &[Effect::new(
                When::WouldBePlayed,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        if !ctx.pick_yesno()? {
                            return Ok(crate::OutcomeData::Nothing);
                        }
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::TrashSecurityTop { player: 0, n: 1 },
                            crate::OpData::Delete {
                                iid: ctx.game.test_reference(1),
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &DRAWER, &WITNESS, &KARI, &FOE]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.memory = 10;
        g.next_iid = 10;
        g.players[0].battle.push(inst(1, KARI.number));
        g.players[1].battle.push(inst(2, WITNESS.number));
        g.players[0].hand = vec![CARD.number.into()];
        g.players[0].security = vec![DRAWER.number.into(), FOE.number.into()];
        g.players[0].deck = vec![FOE.number.into(); 2];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Bool(true)),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![0])),
            StepResult::AwaitDecision
        );
        let decision = e.decision().unwrap().clone();
        assert_eq!(decision.prompt.source.as_deref(), Some(WITNESS.number));
        assert!(
            !e.events()
                .iter()
                .any(|event| matches!(event, ClientEvent::Played { .. }))
        );
        let mut e = Engine::restore(e.snapshot(), &reg);
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![999])),
            StepResult::AwaitDecision
        );
        assert_eq!(e.decision(), Some(&decision));
        assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.players[0].security.len(), 1);
        assert_eq!(c.players[0].security[0].card, FOE.number);
        assert_eq!(c.players[0].hand, [FOE.number]);
        assert_eq!(c.players[0].trash, [KARI.number, CARD.number]);
        assert_eq!(c.players[0].battle.len(), 1);
        assert_eq!(c.players[0].battle[0].stack_top().unwrap(), DRAWER.number);
        let events = e.events();
        let played = events
            .iter()
            .position(|e| matches!(e, ClientEvent::Played { player: 0, .. }))
            .unwrap();
        let shuffled = events
            .iter()
            .position(|e| matches!(e, ClientEvent::SecurityShuffled { player: 0 }))
            .unwrap();
        let drew = events
            .iter()
            .position(|e| matches!(e, ClientEvent::Drew { player: 0, n: 1 }))
            .unwrap();
        assert!(played < shuffled && shuffled < drew);
        assert_eq!(
            events
                .iter()
                .filter(|e| matches!(e, ClientEvent::Played { player: 0, .. }))
                .count(),
            1
        );
        assert!(
            !events
                .iter()
                .any(|e| matches!(e, ClientEvent::SecurityChecked { .. }))
        );
    }
}
