//! BT7-096 Starlight Velocity（スターライトベロシティ） — Blue Option, play cost 3.
//! Effect: [Main] You may play 1 Tamer card or 1 Digimon card with [Hybrid] in its traits from one of
//!         your Digimon's digivolution cards as a Tamer or another Digimon without paying its memory
//!         cost.
//! Inherited: (none)
//! Security: [Security] You may play 1 [Koji Minamoto] from your hand or trash without paying its
//!           memory cost.
//!
//! Whole-card ownership: two boxes.
//!
//! References: §4-3-2.

use crate::card_query::catalog::bt7_096 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt7_096::PLAY_KOJI_GATE;
use crate::decision::prompt::catalog::bt7_096::PLAY_UNDER_GATE;
use crate::decision::prompt::catalog::bt7_096::PLAY_UNDER_PICK;

/// All `(host_iid, stack_index, card)` triples where a Tamer OR a [Hybrid]-trait Digimon sits UNDER
/// the top of one of the controller's battle-area Digimon (a §4-3-2 digivolution card).
fn under_candidates(ctx: &Ctx) -> Vec<(Iid, usize, CardId)> {
    let mut out = Vec::new();
    for inst in digimon_instances(ctx, Filter::your_digimon()) {
        for (i, source_id, d) in inst.under_cards_with_ids(ctx.registry) {
            let eligible = d.printed_card_type() == CardType::Tamer
                || (d.printed_card_type() == CardType::Digimon
                    && crate::card_query::catalog::bt7_096::TRAIT_EXACT_1.matches(&d));
            if eligible {
                out.push((inst.iid(), i, source_id.to_string()));
            }
        }
    }
    out
}

fn main_play_under(ctx: &ActivationCtx) -> RunResult {
    let cands = under_candidates(ctx);
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY_UNDER_GATE, |ctx| {
        let Some(selected) = ctx
            .for_play(
                ctx.controller,
                CardZone::Under,
                ctx.choose_under_locations_prompt(
                    &cands
                        .iter()
                        .map(|&(ref host, position, _)| (host.clone(), position))
                        .collect::<Vec<_>>(),
                    (1, 1),
                    &PLAY_UNDER_PICK,
                ),
            )?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::PlayUnderCardAsDigimon {
            card: selected,
            payment: Payment::WithoutPaying,
            trigger_on_play: true,
            then_grant: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

fn security_play_koji(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(
        ctx,
        &[Zone::Hand, Zone::Trash],
        |d| query::NAME_EXACT_KOJI_MINAMOTO.matches(&d),
        &PLAY_KOJI_GATE,
    )
}

pub static CARD: CardDef = CardDef {
    number: "BT7-096",
    name: "スターライトベロシティ",
    card_type: CardType::Option,
    colors: &[Color::Blue],
    play_cost: CardNumber::new(3),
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
                "[Security] You may play 1 [Koji Minamoto] from your hand or trash without paying its memory cost.",
                "【セキュリティ】自分の手札かトラッシュから、「源輝二」1枚をコストを支払わずに登場できる。",
                "【安全區】從我方的手牌或廢卡區中，1張「源輝二」不需耗費消耗值即可登場。",
                "【安防】可以从我方的手牌或废弃区中，不支付费用登场1张“源辉二”。",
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
                "[Main] You may play 1 Tamer card or 1 Digimon card with [Hybrid] in its traits from one of your Digimon's digivolution cards as a Tamer or another Digimon without paying its memory cost.",
                "【メイン】自分のデジモン1体の進化元から、テイマーカードか特徴に「ハイブリッド体」を持つデジモンカード1枚を、コストを支払わずにテイマーまたは別のデジモンとして登場できる。",
                "【主要】從我方1隻數碼寶貝的進化元中，1張馴獸師卡或擁有「混合體」特徵的數碼寶貝卡，不需耗費消耗值即可以馴獸師或是新的數碼寶貝登場。",
                "【主要】可以从我方1只数码宝贝的进化源中，将1张驯兽师卡牌或拥有“混合体”特征的数码宝贝卡牌，不支付费用作为驯兽师或另1只数码宝贝登场。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_play_under(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_play_koji(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // A [Hybrid] Digimon sitting as a digivolution card (playable as another Digimon).
    static HYBRID: CardDef = CardDef {
        number: "T-HYB",
        name: "ヴォルフモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        attribute: Attribute::Unknown,
        form: Form::Hybrid,
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(6),
        traits: &[],
        ..CardDef::EMPTY
    };
    // A Tamer sitting as a digivolution card (playable AS a Tamer — the op extension).
    static TAMER_UNDER: CardDef = CardDef {
        number: "T-TU",
        name: "源輝二",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A plain (non-Hybrid, non-Tamer) under-card that must NOT be a candidate.
    static PLAIN: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // [Main]: play a [Hybrid] under-card as a fresh Digimon for free; the plain under-card is excluded.
    #[test]
    fn main_plays_hybrid_under_card() {
        let reg = Registry::new(vec![&CARD, &HOST, &HYBRID, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        // host over [PLAIN(o0), HYBRID(o1), HOST top] → only the [Hybrid] under-card is a candidate.
        g.players[0]
            .battle
            .push(inst(1, &["T-PLN", "T-HYB", "T-HOST"], true));
        g.players[0].hand = vec!["BT7-096".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseMaterials {
                    constraints, min, ..
                } => {
                    let answer = Answer::Indices(
                        constraints
                            .complete_selection(&[0], min.max(1))
                            .expect("pay with the first available material"),
                    );
                    e.answer_choice(answer)
                }
                kind @ DecisionKind::ChooseGrouped { .. } => {
                    let answer = crate::card_test_choices::first_complete_selection(&kind);
                    e.answer_choice(answer)
                }
                DecisionKind::ChooseCards { options, .. } => {
                    assert_eq!(
                        options,
                        vec!["T-HYB".to_string()],
                        "only the [Hybrid] under-card is offered"
                    );
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let played = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack() == vec!["T-HYB".to_string()])
            .expect("the [Hybrid] under-card was played as a fresh Digimon");
        assert!(
            !played.suspended,
            "the played under-card enters unsuspended"
        );
    }

    // [Main]: play a Tamer under-card AS a Tamer (the op extension).
    #[test]
    fn main_plays_tamer_under_card_as_tamer() {
        let reg = Registry::new(vec![&CARD, &HOST, &TAMER_UNDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        // host over [TAMER_UNDER(o0), HOST top].
        g.players[0]
            .battle
            .push(inst(1, &["T-TU", "T-HOST"], false));
        g.players[0].hand = vec!["BT7-096".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseMaterials {
                    constraints, min, ..
                } => {
                    let answer = Answer::Indices(
                        constraints
                            .complete_selection(&[0], min.max(1))
                            .expect("pay with the first available material"),
                    );
                    e.answer_choice(answer)
                }
                kind @ DecisionKind::ChooseGrouped { .. } => {
                    let answer = crate::card_test_choices::first_complete_selection(&kind);
                    e.answer_choice(answer)
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // The Tamer under-card now stands as its OWN Tamer instance.
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-TU".to_string()]
                    && reg.get("T-TU").map(|d| d.card_type) == Some(CardType::Tamer)),
            "the Tamer under-card was played as a Tamer"
        );
    }

    // BUG 5: a Tamer played from under a stack fires its OWN `[On Play]` (just like a Tamer played
    // by `enter_played_card`). `TAMER_ONPLAY` has an `[On Play]` that draws 1 — the canary. Played
    // as a Tamer via the BT7-096 `Op::PlayUnderCardAsDigimon` path, the draw MUST happen. Revert the
    // fix (drop the `Event::Played` emit in the Tamer arm of `play_under_card_as_digimon`) and the
    // `[On Play]` never fires → no draw → this fails.
    static TAMER_ONPLAY: CardDef = CardDef {
        number: "T-TONP",
        name: "源輝二",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(3),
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
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    #[test]
    fn tamer_under_card_fires_on_play() {
        let reg = Registry::new(vec![&CARD, &HOST, &TAMER_ONPLAY, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        // host over [TAMER_ONPLAY(o0), HOST top].
        g.players[0]
            .battle
            .push(inst(1, &["T-TONP", "T-HOST"], false));
        g.players[0].hand = vec!["BT7-096".into()];
        g.players[0].deck = vec!["T-FILL".into()]; // a card for the [On Play] draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseMaterials {
                    constraints, min, ..
                } => {
                    let answer = Answer::Indices(
                        constraints
                            .complete_selection(&[0], min.max(1))
                            .expect("pay with the first available material"),
                    );
                    e.answer_choice(answer)
                }
                kind @ DecisionKind::ChooseGrouped { .. } => {
                    let answer = crate::card_test_choices::first_complete_selection(&kind);
                    e.answer_choice(answer)
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // The Tamer under-card now stands as its own Tamer instance.
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-TONP".to_string()]),
            "the Tamer under-card was played as a Tamer"
        );
        // Its `[On Play]` fired: the deck shrank by 1 (the canary draw).
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-FILL"),
            "the played Tamer's [On Play] drew a card"
        );
        assert!(
            c.players[0].deck.is_empty(),
            "the [On Play] draw consumed the deck card"
        );
    }

    // [Security]: play a [Koji Minamoto] from hand for free.
    #[test]
    fn security_plays_koji_free() {
        let reg = Registry::new(vec![&CARD, &TAMER_UNDER, &HOST]);
        let mut g = Game::new();
        g.turn = 1; // p1 attacks; p0's revealed [Security] = this card
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 60;
        g.players[1].battle.push(inst(1, &["T-HOST"], false)); // attacker
        g.players[0].hand = vec!["T-TU".into()]; // a Koji Minamoto Tamer
        g.players[0].security = vec!["BT7-096".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut opted = false;
        while r == StepResult::AwaitDecision {
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            if crate::card_test_choices::has_offered_selection(&e) && (!opted) {
                opted = true;
            }
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm if !opted => {
                    opted = true;
                    e.answer_choice(Answer::Bool(true)) // opt in to play Koji
                }
                DecisionKind::ChooseMaterials {
                    constraints, min, ..
                } => {
                    let answer = Answer::Indices(
                        constraints
                            .complete_selection(&[0], min.max(1))
                            .expect("pay with the first available material"),
                    );
                    e.answer_choice(answer)
                }
                kind @ DecisionKind::ChooseGrouped { .. } => {
                    let answer = crate::card_test_choices::first_complete_selection(&kind);
                    e.answer_choice(answer)
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-TU")),
            "Koji Minamoto was played from hand for free"
        );
    }
    #[test]
    fn source_selection_reads_live_host_identity_but_printed_under_card_type() {
        let reg = Registry::new(crate::cards::all_cards());
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.memory = 10;
        g.turn_count = 2;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT7-096".into()];
        g.players[0]
            .battle
            .push(Instance::new(1, vec!["BT1-087".into(), "ST2-07".into()]));
        g.players[0]
            .battle
            .push(Instance::new(2, vec!["BT1-087".into(), "BT1-086".into()]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        match e.decision().unwrap().kind.selection_kind() {
            DecisionKind::ChooseCards {
                options, locations, ..
            } => {
                assert_eq!(options, &["BT1-087"]);
                assert_eq!(
                    locations[0],
                    Some(crate::PickLocationData {
                        iid: 1,
                        position: Some(0)
                    })
                );
            }
            other => panic!("unexpected decision: {other:?}"),
        }
        assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle);
        assert_eq!(
            e.committed().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .unwrap()
                .stack()
                .len(),
            2
        );
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["BT1-087"])
        );
    }
}
