//! BT14-065 Vademon（ベーダモン） — Digimon / Black / Lv.5 / DP 7000 / play 7 / digivolve Black 3 from Lv.4 /
//!   Ultimate / Virus / [Alien].
//! [Effect] [On Play][When Digivolving] Your opponent reveals the top 3 cards of their deck.
//!   ＜De-Digivolve 1＞ 1 of your opponent's Digimon for each Digimon card among them. Return the
//!   revealed cards to the top or bottom of the deck.
//! [Inherited] (none)
//! [Security] (none)
//! Q&A: Q2437 — "for each Digimon card among them" = the ＜De-Digivolve 1＞ activates N TIMES (N = the
//!   number of revealed Digimon cards), each time choosing 1 of your opponent's Digimon (NOT a single
//!   3-count De-Digivolve). Q2438 — when returning the revealed cards, the player that ACTIVATED this
//!   effect chooses the order AND whether each card goes to the top or bottom of the opponent's deck.
//!
//! - Both timings reveal into an owned public batch, complete each De-Digivolve on the fresh
//!   board, then ask the remainder's destinations. Pending effects cannot interrupt these stages.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt14_065::DEDIGIV_PICK;

fn reveal_dedigivolve_return(ctx: &Ctx) -> RunResult {
    let opp = 1 - ctx.controller;
    Ok(Outcome::then_sequence(
        vec![Op::BeginReveal { player: opp, n: 3 }],
        |ctx, applied| {
            let Some(batch) = applied.reveal_batch(0) else {
                return Ok(Outcome::Nothing);
            };
            let count = ctx
                .revealed(&batch.clone())
                .iter()
                .filter(|card| card.is_digimon_card())
                .count();
            dedigivolve_before_return(ctx, batch, count)
        },
    ))
}

fn dedigivolve_before_return(ctx: &Ctx, batch: RevealBatch, remaining: usize) -> RunResult {
    let candidates = ctx.all_digimons(Filter::opponent_digimon());
    if remaining == 0 || candidates.is_empty() {
        return return_revealed(ctx, batch);
    }
    let Some(iid) = ctx
        .pick_from_iids_prompt(candidates, 1, 1, &DEDIGIV_PICK)?
        .first()
        .cloned()
    else {
        return return_revealed(ctx, batch);
    };
    Ok(Outcome::then_sequence(
        vec![Op::DeDigivolve { iid, max: 1 }],
        move |ctx, _| dedigivolve_before_return(ctx, batch, remaining - 1),
    ))
}

fn return_revealed(ctx: &Ctx, batch: RevealBatch) -> RunResult {
    let revealed = ctx.revealed(&batch.clone());
    // "Return the revealed cards to the top or bottom of the deck." (Q2438: the activating player
    // chooses each card's destination.) Ask per revealed card, in deck order (top to bottom).
    let mut to_top_offsets: Vec<DeckOffset> = Vec::new();
    for card in &revealed {
        let current =
            crate::decision::prompt::catalog::bt14_065::RETURN_REVEALED_POSITION.for_revealed(card);
        if ctx.with_revealed(&revealed, ctx.choose_yesno_prompt(&current))? {
            to_top_offsets.push(card.offset);
        }
    }
    Ok(Outcome::Sequence(vec![Op::ReturnRevealed {
        batch,
        to_top_offsets,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT14-065",
    name: "ベーダモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::ALIEN],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0, 1],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play][When Digivolving]",
            "【登場時】【進化時】",
            "【登場時】【進化時】",
            "【登场时】【进化时】",
        )),
        text: PromptText::new(
            "[On Play][When Digivolving] Your opponent reveals the top 3 cards of their deck. ＜De-Digivolve 1＞ 1 of your opponent's Digimon for each Digimon card among them. Return the revealed cards to the top or bottom of the deck.",
            "【登場時】【進化時】相手のデッキの上から3枚オープンする。相手のデジモン1体を、その中のデジモンカード1枚ごとに≪退化1≫。オープンしたカードはデッキの上か下だけに戻す。",
            "【登場時】【進化時】從對方卡組最上面翻開3張卡片。其中每有1張數碼寶貝卡，將對方1隻數碼寶貝《退化1》。將翻開的卡片只放回卡組上面或下面。",
            "【登场时】【进化时】翻开对方卡组最上方的3张卡牌。其中每有1张数码宝贝卡牌，将对方的1只数码宝贝《退化1》。将翻开的卡牌仅放回到其卡组最上方或最下方。",
        ),
    }],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| reveal_dedigivolve_return(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| reveal_dedigivolve_return(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Digimon card the opponent's deck can hold (the De-Digivolve count source).
    static DECK_DIGI: CardDef = CardDef {
        number: "T-DD",
        name: "DeckDigimon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A non-Digimon (Option) deck card — does NOT add to the De-Digivolve count.
    static DECK_OPT: CardDef = CardDef {
        number: "T-DO",
        name: "DeckOption",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // An opponent FIELD Digimon (Lv.4 over a Lv.3 base) so a De-Digivolve 1 peels its top.
    static OPP_BASE: CardDef = CardDef {
        number: "T-OB",
        name: "OppBase",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP_TOP: CardDef = CardDef {
        number: "T-OT",
        name: "OppTop",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    // A Tamer card sitting in a digivolution stack (effects place one as a bottom source).
    static OPP_TAMER: CardDef = CardDef {
        number: "T-OTM",
        name: "OppTamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn reg() -> Registry {
        Registry::new(vec![
            &CARD, &DECK_DIGI, &DECK_OPT, &OPP_BASE, &OPP_TOP, &OPP_TAMER,
        ])
    }

    /// Real On Play action with synthetic deck cards; duplicate copies need distinct prompts.
    #[test]
    fn public_return_questions_identify_each_revealed_copy() {
        let reg = reg();
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].hand = vec![CARD.number.into()];
        g.players[1].deck = vec!["T-OB".into(), "T-DO".into(), "T-DD".into(), "T-DD".into()];
        let mut e = Engine::new(g, &reg);
        let action = Action::PlayFromHand { player: 0, idx: 0 };
        assert!(
            crate::legal_actions(e.game(), &reg)
                .expect("board query settles")
                .contains(&action)
        );
        let mut result = act_with_reveal_order(&mut e, action);
        for (index, (card, top)) in [("T-DD", true), ("T-DD", false), ("T-DO", true)]
            .into_iter()
            .enumerate()
        {
            assert_eq!(result, StepResult::AwaitDecision);
            let decision = e.decision().expect("required return destination");
            assert_eq!(decision.chooser, 0);
            assert_eq!(decision.kind, DecisionKind::YesNo);
            assert_eq!(
                decision
                    .prompt
                    .revealed
                    .iter()
                    .map(|v| v.card.as_str())
                    .collect::<Vec<_>>(),
                vec!["T-DD", "T-DD", "T-DO"],
                "all public cards must be visible before every answer"
            );
            let label = decision.prompt.label.as_ref().expect("current card label");
            for text in [&label.en, &label.ja, &label.zh_hant, &label.zh_hans] {
                assert!(text.contains(card), "current card missing: {text}");
                assert!(
                    text.contains(&(index + 1).to_string()),
                    "one-based deck order missing: {text}"
                );
            }
            result = resume_with_reveal_order(&mut e, Answer::Bool(top));
        }
        assert_eq!(result, StepResult::Idle);
        assert_eq!(
            e.committed().players[1].deck,
            vec!["T-DD", "T-OB", "T-DO", "T-DD"],
            "true returns to top, false to bottom"
        );
    }

    // [On Play]: opponent reveals top 3 (2 Digimon + 1 Option). De-Digivolve 1 fires TWICE (Q2437);
    // the controller returns the revealed cards to top/bottom of the opponent's deck.
    #[test]
    fn on_play_dedigivolve_per_revealed_digimon_and_return() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10; // high enough that the 7-cost play keeps memory on p0's side (no turn flip)
        g.next_iid = 50;
        g.players[0].hand = vec!["BT14-065".into()];
        // Opponent deck: bottom→top = [filler, T-DO(opt), T-DD(digi), T-DD(digi)] so the top 3 are
        // T-DD, T-DD, T-DO → 2 Digimon → De-Digivolve fires twice.
        g.players[1].deck = vec!["T-OB".into(), "T-DO".into(), "T-DD".into(), "T-DD".into()];
        // Opponent has 2 field Digimon (Lv.4 over Lv.3 base) to De-Digivolve.
        g.players[1].battle.push(inst(10, &["T-OB", "T-OT"]));
        g.players[1].battle.push(inst(11, &["T-OB", "T-OT"]));
        let opp_deck_before = g.players[1].deck.len();
        let mut e = Engine::new(g, &reg);
        let mut r = act_with_reveal_order(&mut e, Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        let dedigiv_targets = [10, 11];
        let mut di = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => {
                    let t = dedigiv_targets.get(di).copied().unwrap_or(10);
                    di += 1;
                    resume_with_reveal_order(&mut e, Answer::Iids(vec![t]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    resume_with_reveal_order(&mut e, Answer::Bool(true))
                } // return each to the TOP
                DecisionKind::ChoosePendingEffect { options } => {
                    resume_with_reveal_order(&mut e, Answer::Number(options.len() as i32))
                }
                _ => resume_with_reveal_order(&mut e, Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // Both opponent field Digimon were De-Digivolved (peeled back to their 1-card Lv.3 base).
        assert_eq!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .map(|i| i.stack().len()),
            Some(1),
            "opp Digimon 10 De-Digivolved (top peeled)"
        );
        assert_eq!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 11)
                .map(|i| i.stack().len()),
            Some(1),
            "opp Digimon 11 De-Digivolved (top peeled)"
        );
        // The 3 revealed cards returned to the opponent's deck (count unchanged — none trashed).
        assert_eq!(
            c.players[1].deck.len(),
            opp_deck_before,
            "all revealed cards returned to the deck"
        );
    }

    // Q2982: each round chooses on the board the PREVIOUS round left. Here the first peel surfaces
    // a Tamer digivolution card ("De-Digivolve" No.3/No.4: the Tamer is trashable as a source and
    // a surfaced one stays on the field, §8-3-2-1) — the instance is no longer a Digimon, so the
    // second round must not be offered it.
    #[test]
    fn a_target_that_stopped_being_a_digimon_is_not_offered_to_the_second_round() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT14-065".into()];
        // Top 3 = 2 Digimon + 1 Option → two ＜De-Digivolve 1＞ rounds.
        g.players[1].deck = vec!["T-OB".into(), "T-DO".into(), "T-DD".into(), "T-DD".into()];
        // 10 sits on a Tamer as its only digivolution card; peeled, the Tamer is what is left.
        g.players[1].battle.push(inst(10, &["T-OTM", "T-OT"]));
        g.players[1].battle.push(inst(11, &["T-OB", "T-OT"]));
        let mut e = Engine::new(g, &reg);
        let mut r = act_with_reveal_order(&mut e, Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        let mut rounds: Vec<Vec<crate::Iid>> = Vec::new();
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } => {
                    rounds.push(options.clone());
                    // Round 1 takes the one about to stop being a Digimon.
                    let t = if options.contains(&10) { 10 } else { 11 };
                    resume_with_reveal_order(&mut e, Answer::Iids(vec![t]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    resume_with_reveal_order(&mut e, Answer::Bool(true))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    resume_with_reveal_order(&mut e, Answer::Number(options.len() as i32))
                }
                _ => resume_with_reveal_order(&mut e, Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .map(|i| i.stack().to_vec()),
            Some(vec!["T-OTM".to_string()]),
            "precondition: the first peel left a Tamer on the field"
        );
        assert_eq!(rounds.len(), 2, "two rounds were asked: {rounds:?}");
        assert!(
            rounds[0].contains(&10) && rounds[0].contains(&11),
            "round 1 sees both: {rounds:?}"
        );
        assert_eq!(
            rounds[1],
            vec![11],
            "round 2 must read the board round 1 left, not the candidates it saw: {rounds:?}"
        );
    }

    // No Digimon among the revealed 3 → De-Digivolve fires ZERO times; the cards still return.
    #[test]
    fn no_revealed_digimon_no_dedigivolve() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT14-065".into()];
        g.players[1].deck = vec!["T-DO".into(), "T-DO".into(), "T-DO".into()]; // all Options
        g.players[1].battle.push(inst(10, &["T-OB", "T-OT"])); // an opp Digimon that must NOT change
        let opp_deck_before = g.players[1].deck.len();
        let mut e = Engine::new(g, &reg);
        let mut r = act_with_reveal_order(&mut e, Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = resume_with_reveal_order(&mut e, Answer::Bool(false)); // return each revealed card to the BOTTOM
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .map(|i| i.stack().len()),
            Some(2),
            "no revealed Digimon → no De-Digivolve → opp stack unchanged"
        );
        assert_eq!(
            c.players[1].deck.len(),
            opp_deck_before,
            "revealed cards returned"
        );
    }

    static SRC4: CardDef = CardDef {
        number: "T-S4",
        name: "Src4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    // [When Digivolving]: same reveal + De-Digivolve + return effect, fired via digivolving.
    #[test]
    fn when_digivolving_dedigivolve_per_revealed_digimon_and_return() {
        let reg = Registry::new(vec![
            &CARD, &DECK_DIGI, &DECK_OPT, &OPP_BASE, &OPP_TOP, &SRC4,
        ]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-S4"]));
        g.players[0].hand = vec!["BT14-065".into()];
        g.players[0].deck = vec!["T-OB".into(); 2]; // §8-1-3 draw filler
        g.players[1].deck = vec!["T-OB".into(), "T-DO".into(), "T-DD".into(), "T-DD".into()];
        g.players[1].battle.push(inst(10, &["T-OB", "T-OT"]));
        let opp_deck_before = g.players[1].deck.len();
        let mut e = Engine::new(g, &reg);
        let mut r = act_with_reveal_order(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
        );
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => {
                    resume_with_reveal_order(&mut e, Answer::Iids(vec![10]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    resume_with_reveal_order(&mut e, Answer::Bool(true))
                } // return each to the TOP
                DecisionKind::ChoosePendingEffect { options } => {
                    resume_with_reveal_order(&mut e, Answer::Number(options.len() as i32))
                }
                _ => resume_with_reveal_order(&mut e, Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .map(|i| i.stack().len()),
            Some(1),
            "opp Digimon 10 De-Digivolved (top peeled)"
        );
        assert_eq!(
            c.players[1].deck.len(),
            opp_deck_before,
            "all revealed cards returned to the deck"
        );
    }
    // Q2982: the ＜De-Digivolve 1＞ per revealed Digimon card are separate resolutions processed one
    // at a time, so the SECOND round chooses on the board the first peel left — the Digimon the
    // first round peeled is already one card shorter in the window the second round opens.
    // REVERT-PROOF: collect both picks before the ops (one batch off the pre-effect snapshot) and
    // round 2's window opens on a board where nothing has been peeled yet.
    #[test]
    fn the_second_de_digivolve_reads_the_board_the_first_one_left() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT14-065".into()];
        // Top 3 = two Digimon cards + one Option → 2 rounds.
        g.players[1].deck = vec!["T-OB".into(), "T-DO".into(), "T-DD".into(), "T-DD".into()];
        // iid 20 holds exactly 1 digivolution card; iid 21 holds 2.
        g.players[1].battle.push(inst(20, &["T-OB", "T-OT"]));
        g.players[1]
            .battle
            .push(inst(21, &["T-OB", "T-OT", "T-OT"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut round = 0;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| &d.kind)
            {
                let order = constraints
                    .complete_order(selected, selected)
                    .expect("valid default order");
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }

            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&20) => {
                    round += 1;
                    // The board the window is raised on — what the player is looking at while
                    // deciding.
                    let seen = e.game().players[1]
                        .battle
                        .iter()
                        .find(|i| i.iid == 20)
                        .map(|i| i.stack().len())
                        .unwrap_or(0);
                    if round == 1 {
                        assert_eq!(seen, 2, "round 1 opens before anything was peeled");
                        e.answer_choice(Answer::Iids(vec![20]))
                    } else {
                        assert_eq!(
                            seen, 1,
                            "round 2 opens on the board round 1 left: iid 20 is already peeled"
                        );
                        e.answer_choice(Answer::Iids(vec![21]))
                    }
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(round, 2, "2 revealed Digimon cards = 2 rounds");
        let c = e.committed();
        let stack_len = |iid: crate::Iid| {
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == iid)
                .map(|i| i.stack().len())
                .unwrap_or(0)
        };
        assert_eq!(stack_len(20), 1, "iid 20 lost its only digivolution card");
        assert_eq!(stack_len(21), 2, "iid 21 lost one of its two");
    }
    #[test]
    fn owned_real_dedigivolve_precedes_return_questions() {
        let reg = Registry::new(
            ["BT14-065", "ST1-02", "ST1-03", "ST1-04", "ST1-07", "ST1-16"]
                .into_iter()
                .map(|card| crate::cards::card(card).unwrap())
                .collect(),
        );
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.turn_count = 4;
        game.memory = 10;
        game.next_iid = 20;
        game.players[0].hand = vec!["BT14-065".into()];
        game.players[1].deck = (["ST1-02", "ST1-16", "ST1-03", "ST1-04"]
            .map(String::from)
            .to_vec())
        .into_iter()
        .map(Into::into)
        .collect();
        game.players[1].battle = vec![
            inst(10, &["ST1-03", "ST1-07"]),
            inst(11, &["ST1-03", "ST1-07"]),
        ];
        let mut engine = Engine::new(game, &reg);
        let action = Action::PlayFromHand { player: 0, idx: 0 };
        assert!(
            legal_actions(engine.committed(), &reg)
                .expect("board query settles")
                .contains(&action)
        );
        assert_eq!(engine.act(action), StepResult::AwaitDecision);
        for iid in [10, 11] {
            assert!(matches!(
                engine.decision().map(|d| &d.kind),
                Some(DecisionKind::ChooseDigimon { .. })
            ));
            assert_eq!(engine.game().players[1].deck, ["ST1-02"]);
            assert_eq!(
                player_view(engine.game(), 0, &reg)
                    .expect("board query settles")
                    .players[1]
                    .deck_count,
                4
            );
            assert_eq!(
                engine.answer_choice(Answer::Iids(vec![iid])),
                StepResult::AwaitDecision
            );
        }
        assert!(
            engine.game().players[1]
                .battle
                .iter()
                .all(|i| i.stack().len() == 1)
        );
        let snapshot = serde_json::to_string(&engine.snapshot()).unwrap();
        let mut restored = Engine::restore(serde_json::from_str(&snapshot).unwrap(), &reg);
        for top in [true, false, false] {
            assert_eq!(engine.decision().unwrap().kind, DecisionKind::YesNo);
            assert_eq!(
                resume_with_reveal_order(&mut engine, Answer::Bool(top)),
                resume_with_reveal_order(&mut restored, Answer::Bool(top))
            );
        }
        assert!(engine.decision().is_none());
        assert_eq!(
            serde_json::to_string(engine.committed()).unwrap(),
            serde_json::to_string(restored.committed()).unwrap()
        );
        assert_eq!(engine.events(), restored.events());
        assert_eq!(engine.committed().players[1].deck.len(), 4);
    }
}
