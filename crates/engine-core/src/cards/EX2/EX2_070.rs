//! EX2-070 Digivolution Plug-In S（超進化プラグインS） — Option / Green / play 2.
//! [Effect]
//!   While you have a Tamer in play, you may use this card without meeting its color requirements.
//!   [Main] ＜Draw 1＞. Then, you may digivolve 1 of your Digimon into a Digimon card in your hand
//!     that can digivolve for a digivolution cost of 3 or less without paying its digivolution cost.
//! [Inherited] (none)
//! [Security] [Security] Reveal the top 3 cards of your deck. Add 1 Digimon card among them to your
//!   hand. Place the remaining cards at the bottom of your deck in any order. Then, add this card to
//!   your hand.
//! Q&A: Q3354 — a special digivolution costing ≤3 is allowed. Q3355 — cannot DNA Digivolve (the text
//!   is "digivolve 1 of your Digimon"). Q3356 — cannot digivolve a Tamer (only "your Digimon").
//!   Q3357 — does NOT ignore digivolution requirements. Q3358 — a hand card's own "digivolve into
//!   this for cost 3" line qualifies. Q3360 — the requirement APPLIED must itself cost ≤3 (a cost-4
//!   line does not qualify even if the card also has a cost-3 line).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex2_070::DV_TARGET;

use crate::decision::prompt::catalog::ex2_070::DV_SOURCE;

/// A "Digimon card" (the [Security] add-to-hand filter) — strictly `CardType::Digimon`.
fn is_digimon_card(d: &impl CardFacts) -> bool {
    d.is_digimon_card()
}

/// The card's OWN restriction: "a Digimon card … that can digivolve for a digivolution cost of 3
/// or less". Q3360 scopes it to the line actually applied, so the cost of a satisfied line — not
/// just its existence — is part of what this card allows, and the line query stays here.
/// The hand slots this source could digivolve into — the engine's own enumeration, capped at a
/// digivolution cost of 3 (Q3360: the requirement APPLIED must itself cost 3 or less).
fn eligible_slots(ctx: &Ctx, source_iid: Iid) -> Vec<usize> {
    ctx.effect_digivolve_candidates(
        &source_iid,
        CardZone::Hand,
        &crate::effect_evolution::catalog::ex2_070::RESPECT.mode(),
        LineScope::PrintedRequirements,
        Some(3),
        &|d| is_digimon_card(&d),
    )
}

/// The op this effect issues once a source and a slot are chosen. Q3357: only the payment is
/// skipped. Q3360: 「進化コスト3以下で進化できる」 restricts WHICH line may be used, not what is
/// finally paid, so the cap rides on the op.
fn digivolve_op(controller: Pid, target: Iid, hand_index: usize) -> Op {
    Op::EffectDigivolveFromHand {
        controller,
        target,
        hand_index,
        payment: Payment::WithoutPaying,
        requirements: crate::effect_evolution::catalog::ex2_070::RESPECT.mode(),
        lines: LineScope::PrintedRequirements,
        line_cost_cap: Some(3),
    }
}

fn main_effect(ctx: &Ctx) -> RunResult {
    Ok(Outcome::then_sequence(
        vec![Op::Draw {
            player: ctx.controller,
            n: 1,
        }],
        |ctx, _applied| {
            let hand_ids: Vec<CardId> = ctx.game.own_hand().to_vec();
            // Sources: your battle Digimon with at least one eligible hand target (Q3356 — no Tamers).
            let eligible_sources: Vec<Iid> = ctx
                .all_digimons(Filter::your_digimon())
                .into_iter()
                .filter(|src| !eligible_slots(ctx, src.clone()).is_empty())
                .collect();
            if eligible_sources.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let Some(source) = ctx
                .pick_from_iids_prompt(eligible_sources, 0, 1, &DV_SOURCE)?
                .first()
                .cloned()
            else {
                return Ok(Outcome::Nothing);
            };
            let hand_cands: Vec<usize> = eligible_slots(ctx, source.clone());
            let opts: Vec<CardId> = hand_cands
                .iter()
                .filter_map(|&i| hand_ids.get(i).cloned())
                .collect();
            let Some(&pos) = ctx.pick_from_cards_prompt(opts, 1, 1, &DV_TARGET)?.first() else {
                return Ok(Outcome::Nothing);
            };
            let Some(&hand_index) = hand_cands.get(pos) else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![digivolve_op(
                ctx.controller,
                source,
                hand_index,
            )]))
        },
    ))
}

fn security_effect(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        3,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let revealed = ctx.revealed(&batch);
            let chosen = pick_one_revealed(ctx, &revealed, |r| r.is_digimon_card())?;
            let to_hand_offsets: Vec<DeckOffset> = chosen.into_iter().collect();
            Ok(Outcome::Sequence(vec![
                Op::RouteRevealed {
                    batch,
                    routes: vec![RevealRoute::Hand(to_hand_offsets)],
                    rest: RevealRemainder::DeckBottom,
                },
                Op::ReturnThisSecurityCard, // "Then, add this card to your hand."
            ]))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "EX2-070",
    name: "超進化プラグインS",
    card_type: CardType::Option,
    colors: &[Color::Green],
    play_cost: CardNumber::new(2),
    color_waiver: Some(tamer_color_waiver),
    effect_texts: &[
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
                "[Main] ＜Draw 1＞. (Draw 1 card from your deck.) Then, you may digivolve 1 of your Digimon into a Digimon card in your hand that can digivolve for a digivolution cost of 3 or less without paying its digivolution cost.",
                "【メイン】≪1ドロー≫（自分のデッキからカードを1枚引く）。その後、自分のデジモン1体を手札の進化コスト3以下で進化できるデジモンカード1枚にコストを支払わずに進化できる。",
                "【主要】《1抽》（從我方的卡組中抽取1張卡片）。之後，我方1隻數碼寶貝不需耗費消耗值即可進化成1張手牌中進化消耗值3以下的數碼寶貝卡。",
                "【主要】《抽1张卡》（从我方的卡组上方抽取1张卡牌）。此后，可以不支付费用将我方1只数码宝贝进化成手牌中能以进化费用不高于3进化的数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-box",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Reveal the top 3 cards of your deck. Add 1 Digimon card among them to your hand. Place the remaining cards at the bottom of your deck in any order. Then, add this card to your hand.",
                "【セキュリティ】自分のデッキの上から3枚オープンする。その中のデジモンカード1枚を手札に加える。残ったカードは自分のデッキの下に好きな順番で戻す。その後、このカードを手札に加える。",
                "【安全區】從我方卡組最上面翻開3張卡片。將其中1張數碼寶貝卡加入手牌。其餘卡片依任意順序放回我方卡組下面。之後，將這張卡片加入手牌。",
                "【安防】翻开我方卡组最上方的3张卡牌。将其中的1张数码宝贝卡牌加入手牌。剩余的卡牌可自选顺序放回到卡组最下方。此后，此卡牌加入手牌。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_effect(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_effect(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.3 Rookie source.
    static ROOKIE: CardDef = CardDef {
        number: "T-RK",
        name: "Rookiemon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A Lv.4 hand target digivolving from Green Lv.3 for cost 2 (≤3 → eligible).
    static CHAMP_CHEAP: CardDef = CardDef {
        number: "T-CH",
        name: "Champmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        digivolve: &[DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // A Lv.4 hand target whose ONLY line costs 4 (>3 → NOT eligible).
    static CHAMP_PRICEY: CardDef = CardDef {
        number: "T-CP",
        name: "Priceymon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        digivolve: &[DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static GREEN_TAMER: CardDef = CardDef {
        number: "T-GTMR",
        name: "Greentamer",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };
    // A NON-green Tamer: it does NOT meet the §4-22 green colour requirement, so a legal UseOption
    // proves the `color_waiver` (any Tamer) is what unlocks the green Option.
    static RED_TAMER: CardDef = CardDef {
        number: "T-RTAM",
        name: "Redtamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Main]: draw 1, then free-digivolve the Lv.3 into a ≤3-cost hand Digimon without paying its cost.
    #[test]
    fn main_draws_then_free_digivolves_cheap_target() {
        let reg = Registry::new(vec![&CARD, &ROOKIE, &CHAMP_CHEAP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-RK"])); // the Lv.3 source
        g.players[0].hand = vec!["EX2-070".into(), "T-CH".into()];
        g.players[0].deck = vec!["T-RK".into(), "T-RK".into(), "T-RK".into()]; // draw + digivolve draw
        let mut e = Engine::new(g, &reg);
        let mem_before = e.committed().memory;
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .stack()
                .last()
                .unwrap(),
            "T-CH",
            "digivolved into the ≤3-cost hand Digimon"
        );
        // Using the Option cost 2; the digivolve was FREE — so memory only dropped by the option cost.
        assert_eq!(
            c.memory,
            mem_before - 2,
            "the digivolution cost was not paid"
        );
    }

    // Q3357: the digivolution requirements are NOT ignored. A cheap hand card whose only line wants
    // a RED Lv.3 refuses the green source, so nothing moves and nothing is paid beyond the Option.
    #[test]
    fn a_source_the_printed_line_rejects_does_not_digivolve() {
        static CHAMP_RED_LINE: CardDef = CardDef {
            number: "T-CHR",
            name: "Champredmon",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
            digivolve: &[DigivolveReq {
                colors: &[Color::Red],
                level: Some(3),
                cost: 2,
                ..DigivolveReq::EMPTY
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &ROOKIE, &CHAMP_RED_LINE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-RK"]));
        g.players[0].hand = vec!["EX2-070".into(), "T-CHR".into()];
        g.players[0].deck = vec!["T-RK".into(), "T-RK".into(), "T-RK".into()];
        let mut e = Engine::new(g, &reg);
        let mem_before = e.committed().memory;
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .map(|i| i.stack().to_vec()),
            Some(vec!["T-RK".to_string()]),
            "the stack is unchanged"
        );
        assert!(
            c.players[0].hand.iter().any(|h| h == "T-CHR"),
            "the card stayed in hand"
        );
        assert_eq!(
            c.memory,
            mem_before - 2,
            "only the Option's own cost was paid"
        );
    }

    // [Main]: a cost-4-only hand target is NOT an eligible digivolution (Q3360) → the option only draws.
    #[test]
    fn main_does_not_offer_cost_four_target() {
        let reg = Registry::new(vec![&CARD, &ROOKIE, &CHAMP_PRICEY]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-RK"]));
        g.players[0].hand = vec!["EX2-070".into(), "T-CP".into()];
        g.players[0].deck = vec!["T-RK".into(), "T-RK".into()];
        let mut e = Engine::new(g, &reg);
        let mut sawgate = false;
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            if crate::card_test_choices::has_offered_selection(&e) {
                sawgate = true;
            }
            r = match kind {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    sawgate = true;
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert!(!sawgate, "no ≤3 target → no digivolve gate offered");
        assert_eq!(
            e.committed().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .stack()
                .last()
                .unwrap(),
            "T-RK",
            "source stays a Lv.3 (no digivolve)"
        );
    }

    // Q3360 at the OP, not only in the list: this card's own candidate query already drops a
    // cost-4-only target, so the cap the op carries is never exercised through the pick. Drive
    // the SAME op from a source that asks nothing first — the cost-4 line stays inadmissible.
    #[test]
    fn the_op_refuses_a_cost_four_line_on_its_own() {
        static DRIVER: CardDef = CardDef {
            number: "T-DRV",
            name: "Drivermon",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            play_cost: CardNumber::new(0),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![super::digivolve_op(
                            ctx.controller,
                            ctx.game.test_reference(1),
                            0,
                        )]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &ROOKIE, &CHAMP_PRICEY, &DRIVER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-RK"]));
        g.players[0].battle.push(inst(3, &["T-DRV"]));
        g.players[0].hand = vec!["T-CP".into()];
        g.players[0].deck = vec!["T-RK".into()]; // §8-1-3 draw, if it ever happened
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 3 }), StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .map(|i| i.stack().to_vec()),
            Some(vec!["T-RK".to_string()]),
            "the source meets the line, but the line itself costs 4"
        );
        assert_eq!(c.players[0].hand, vec!["T-CP".to_string()]);
        assert_eq!(c.memory, 3);
    }

    // Color waiver: with a Tamer in play the green Option is usable even off-colour.
    #[test]
    fn color_waiver_with_tamer() {
        use crate::legal_actions;
        let reg = Registry::new(vec![&CARD, &RED_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["EX2-070".into()];
        g.players[0].battle.push(inst(1, &["T-RTAM"])); // a NON-green Tamer → only the waiver unlocks it
        assert!(
            legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::UseOption {
                    player: 0,
                    hand_idx: 0
                }),
            "a Tamer waives the green colour requirement"
        );
    }

    // [Security]: reveal 3 (Tamer/Digimon/Tamer), add the Digimon to hand, rest to deck bottom, then
    // add this card to the owner's hand.
    #[test]
    fn security_adds_digimon_and_returns_self() {
        let reg = Registry::new(vec![&CARD, &ROOKIE, &GREEN_TAMER]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn — p1 attacks p0, flipping p0's security
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        g.players[1].battle.push(inst(1, &["T-RK"])); // p1 attacker (a Digimon)
        g.players[0].security = vec!["EX2-070".into()];
        // Reveal (offset 0 = deck top = Vec tail): offset0 Tamer, offset1 Digimon, offset2 Tamer.
        g.players[0].deck = vec!["T-GTMR".into(), "T-RK".into(), "T-GTMR".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseCards { options, .. } => {
                    assert!(
                        options.iter().all(|c| c == "T-RK"),
                        "only the Digimon is addable"
                    );
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Indices(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-RK"),
            "the Digimon was added to hand"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "EX2-070"),
            "this card was added to the owner's hand"
        );
    }

    // §3-1-2-2-1 / §3-2-2 (A−): the digivolve target is chosen from the hand the draw produced, so a
    // card still in the deck is never offered. Empty hand + an eligible target on top of the deck →
    // nothing to digivolve into, and no question is asked.
    #[test]
    fn the_digivolve_target_never_comes_from_the_deck() {
        let reg = Registry::new(vec![&CARD, &ROOKIE, &CHAMP_CHEAP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.players[0].battle.push(inst(1, &["T-RK"]));
        g.players[0].hand = vec![];
        g.players[0].deck = vec!["T-CH".into()]; // an eligible ≤3-cost line, still in the deck
        let answers: [Answer; 0] = [];
        let ctx = Ctx::test_new(
            &g,
            &reg,
            None,
            Some("EX2-070".into()),
            0,
            crate::LiveEvent::PhaseStarted(Phase::Main),
            When::Main,
            None,
            None,
            None,
            &answers,
            0,
        );
        let crate::OutcomeData::ThenSequence { ops, then } = main_effect(&ctx).expect("no pause")
        else {
            panic!("expected the two-step draw-then-digivolve shape");
        };
        assert!(matches!(
            ops.as_slice(),
            [crate::OpData::Draw { player: 0, n: 1 }]
        ));
        assert!(
            matches!(
                then(
                    &ctx,
                    &crate::AppliedData::test_from_reports(vec![crate::OpReportData::Took])
                )
                .expect("no pause"),
                crate::OutcomeData::Nothing
            ),
            "the deck top is not a digivolution target until it has been drawn"
        );
    }
}
