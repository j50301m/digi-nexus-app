//! BT6-112 BeelStarmon（ベルスターモン） — Purple Digimon, Lv.6, DP 11000, play cost 12, Mega, [Wizard]/[Three
//!         Musketeers], Virus.
//! Digivolve: cost 3 from a Lv.5 Purple.
//! Effect: When playing this card from your hand, reduce its play cost by 1 for each [Three
//!           Musketeers] Digimon card and Option card with a memory cost of 7 in your trash.
//!         [On Play] Return 1 Option card with a memory cost of 7 from your trash to your hand. Then,
//!           use 1 Option card with a memory cost of 7 in your hand without paying its memory cost.
//! Inherited: (none)
//! Security: (none)
//!
//! Q1494: the returned Option is eligible for the subsequent use.
//! Q1500: color requirements still apply.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt6_112::RETURN_PICK;
use crate::decision::prompt::catalog::bt6_112::USE_PICK;

fn three_musketeers_digimon(def: LiveCard<'_>) -> bool {
    def.printed_card_type() == CardType::Digimon
        && (crate::card_query::catalog::bt6_112::TRAIT_EXACT_1.matches(&def))
}

fn option_cost7<'a>(
    game: impl ScopedBoardRead<'a>,
    registry: CardReader<'a>,
    owner: Pid,
    zone: CardZone,
    def: LiveCard<'_>,
) -> bool {
    def.is_option_card()
        && game
            .option_use_cost(registry, owner, zone, &def)
            .equal_to(7)
}

fn play_cost_reduction(c: &PersistentCtx) -> i32 {
    c.game
        .trash(c.controller)
        .iter()
        .filter(|card| {
            c.registry.get(card).is_some_and(|d| {
                three_musketeers_digimon(d)
                    || option_cost7(c.game, c.registry, c.controller, CardZone::Trash, d)
            })
        })
        .count() as i32
}

fn on_play(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    // (1) "Return 1 Option card with a memory cost of 7 from your trash to your hand." — mandatory
    //     when one exists.
    let return_cands: Vec<(usize, CardId)> = ctx
        .game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry.get(c).is_some_and(|d| {
                option_cost7(ctx.game, ctx.registry, ctx.controller, CardZone::Trash, d)
            })
        })
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if return_cands.is_empty() {
        return use_one_cost7_option(ctx);
    }
    let opts: Vec<CardId> = return_cands.iter().map(|(_, c)| c.clone()).collect();
    let Some((trash_idx, _)) = ctx
        .pick_from_cards_prompt(opts, 1, 1, &RETURN_PICK)?
        .first()
        .and_then(|&pos| return_cands.get(pos))
        .cloned()
    else {
        return use_one_cost7_option(ctx);
    };
    // (2) "Then, use 1 …" resolves on the hand the return left (Q1494), so the returned Option is
    //     an ordinary candidate — no predicted index.
    Ok(Outcome::then_sequence(
        vec![Op::MoveToHand {
            player: p,
            zone: CardZone::Trash,
            indices: vec![trash_idx],
        }],
        move |ctx, _applied| use_one_cost7_option(ctx),
    ))
}

/// "you may use 1 Option card with a memory cost of 7 in your hand without paying its cost" —
/// Q1500: §4-22 colours are NOT waived, so each candidate passes `option_usable_free`.
fn use_one_cost7_option(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry.get(c).is_some_and(|d| {
                option_cost7(ctx.game, ctx.registry, ctx.controller, CardZone::Hand, d)
            }) && ctx.option_usable_free(p, c)
        })
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
    let Some(&(hand_idx, _)) = ctx
        .pick_from_cards_prompt(opts, 0, 1, &USE_PICK)?
        .first()
        .and_then(|&pos| cands.get(pos))
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::UseOptionFree {
        player: p,
        source: OptionUseSource::Hand(hand_idx),
        payment: Payment::WithoutPaying, // "without paying the cost" — the original free use
        used_to_security: false,         // no trash redirect for this card
        waive_color: false,              // §4-22 colour still binds
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT6-112",
    name: "ベルスターモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(5),
        cost: 3,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::WIZARD, crate::TypeTrait::THREE_MUSKETEERS],
    play_cost_mods: &[PlayCostMod {
        reduction: play_cost_reduction,
    }],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play]",
            "【登場時】",
            "【登場時】",
            "【登场时】",
        )),
        text: PromptText::new(
            "[On Play] Return 1 Option card with a memory cost of 7 from your trash to your hand. Then, use 1 Option card with a memory cost of 7 in your hand without paying its memory cost.",
            "【登場時】自分のトラッシュから、使用コスト7のオプションカード1枚を手札に戻す。その後、手札から、使用コスト７のオプションカード1枚をコストを支払わずに使用する。",
            "【登場時】從我方廢卡區中，將1張消耗值7的行動卡放回手牌。之後，手牌中1張消耗值7的行動卡不需耗費消耗值即可使用。",
            "【登场时】从我方的废弃区中，将1张费用为7的选项卡牌放回到手牌中。此后，从手牌中不支付费用使用1张费用为7的选项卡牌。",
        ),
    }],
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_play(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn current_hand_cost_seven_differs_from_trash_and_payment() {
        let registry = Registry::new(crate::cards::all_cards());
        let mut g = Game::new();
        g.players[0].battle = vec![
            Instance::new(1, vec!["ST3-12".into()]),
            Instance::new(2, vec!["ST3-12".into()]),
        ];
        g.players[0].security = vec![SecCard::down("ST1-03".into()); 7];
        let ctx = Ctx::test_new(
            &g,
            &registry,
            None,
            None,
            0,
            crate::LiveEvent::TurnEnded,
            When::Main,
            None,
            None,
            None,
            &[],
            0,
        );
        let burst = ctx.registry.get("BT2-099").unwrap();
        assert!(option_cost7(
            ctx.game,
            ctx.registry,
            0,
            CardZone::Hand,
            burst
        ));
        assert!(!option_cost7(
            ctx.game,
            ctx.registry,
            0,
            CardZone::Trash,
            burst
        ));
        assert!(!option_cost7(
            ctx.game,
            ctx.registry,
            0,
            CardZone::Hand,
            ctx.registry.get("BT7-100").unwrap()
        ));
    }

    static MUSK_DIGI: CardDef = CardDef {
        number: "T-MD",
        name: "Muskmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::THREE_MUSKETEERS],
        ..CardDef::EMPTY
    };
    // A purple cost-7 Option whose [Main] draws 1 (the "used" canary).
    static OPT7: CardDef = CardDef {
        number: "T-O7",
        name: "Option7",
        card_type: CardType::Option,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(7),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                    player: ctx.controller,
                    n: 1,
                }]))
            },
        })],
        ..CardDef::EMPTY
    };
    // A RED cost-7 Option — used to exercise Q1500's colour gate: BeelStarmon (purple) is on the
    // field after it is played, so it satisfies a PURPLE Option's §4-22 colour requirement; only a
    // non-purple Option (with no matching field colour) actually fails the requirement.
    static OPT7_RED: CardDef = CardDef {
        number: "T-O7R",
        name: "Option7Red",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(7),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                    player: ctx.controller,
                    n: 1,
                }]))
            },
        })],
        ..CardDef::EMPTY
    };
    static LV5: CardDef = CardDef {
        number: "T-LV5",
        name: "Lv5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // play_cost_mods: 1 [Three Musketeers] Digimon + 2 cost-7 Options in trash → −3 play cost
    // (12 → 9). Played from hand: memory 0 → −9 (p0-signed).
    #[test]
    fn play_cost_reduced_per_trash_count() {
        let reg = Registry::new(vec![&CARD, &MUSK_DIGI, &OPT7, &LV5, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 0;
        g.next_iid = 50;
        // Trash: 1 [Three Musketeers] Digimon + 2 cost-7 Options = 3 matches → −3.
        g.players[0].trash = vec!["T-MD".into(), "T-O7".into(), "T-O7".into()];
        g.players[0].hand = vec!["BT6-112".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        // Playing BeelStarmon: [On Play] returns a cost-7 Option then may use one — drive through.
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut decision_steps = 0;
        while r == StepResult::AwaitDecision {
            decision_steps += 1;
            assert!(decision_steps <= 32, "decision loop did not advance");
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)), // skip the use (test the cost only)
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        // play cost 12 − 3 = 9 paid (p0-signed memory drops by 9).
        assert_eq!(e.committed().memory, -9, "play cost reduced by 3 (12 → 9)");
    }

    // The return is its own step and the use reads the hand it left (Q1494) — no predicted index.
    #[test]
    fn the_use_reads_the_hand_the_return_left() {
        let reg = Registry::new(vec![&CARD, &OPT7, &LV5, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.next_iid = 50;
        g.players[0].battle.push(stack_of(1, &["BT6-112"])); // the purple §4-22 source
        g.players[0].trash = vec!["T-O7".into()];
        // The Ctx board is the PRE-op one, so this hand stands in for what the return leaves.
        g.players[0].hand = vec!["T-O7".into()];
        let answers = [
            Answer::Indices(vec![0]), // the trash Option to return
            Answer::Indices(vec![0]), // the Option to use
        ];
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("BT6-112".into()),
            0,
            crate::LiveEvent::InvokedOnPlay { iid: 1 },
            When::OnPlay,
            None,
            None,
            None,
            &answers,
            0,
        );
        let crate::OutcomeData::ThenSequence { ops, then } = on_play(&ctx).expect("no pause")
        else {
            panic!("expected the two-step return-then-use shape");
        };
        assert!(
            matches!(
                ops.as_slice(),
                [crate::OpData::MoveToHand {
                    player: 0,
                    zone: CardZone::Trash,
                    ..
                }]
            ),
            "step 1 is the return alone, got {ops:?}"
        );
        let outcome = then(
            &ctx,
            &crate::AppliedData::test_from_reports(vec![crate::OpReportData::Took]),
        )
        .expect("no pause");
        assert!(
            matches!(outcome, crate::OutcomeData::Sequence(ref o) if matches!(o.as_slice(), [crate::OpData::UseOptionFree { source: crate::OptionUseSourceData::Hand(0), .. }])),
            "the use names the slot the card is really in, got {outcome:?}"
        );
    }

    // [On Play]: return a cost-7 Option from trash, then use it for free (its [Main] draws 1).
    #[test]
    fn on_play_returns_then_uses_cost7_option() {
        let reg = Registry::new(vec![&CARD, &OPT7, &LV5, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 12;
        g.next_iid = 50;
        // A purple Lv.5 in play so the used purple Option meets its §4-22 colour requirement (Q1500).
        g.players[0].battle.push(stack_of(1, &["T-LV5"]));
        g.players[0].trash = vec!["T-O7".into()]; // the cost-7 Option to return + use
        g.players[0].hand = vec!["BT6-112".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut decision_steps = 0;
        while r == StepResult::AwaitDecision {
            decision_steps += 1;
            assert!(decision_steps <= 32, "decision loop did not advance");
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // return / use the Option
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // yes, use it
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        let c = e.committed();
        // The returned Option was used for free (its own [Main] drew 1) and re-trashed (§9-1-5).
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-O7"),
            "the used Option is re-trashed"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-FILL"),
            "the option's own draw fired"
        );
    }

    // Q1500: a cost-7 Option whose colour requirement is NOT met can't be the use target. The
    // returned Option is RED with no red field source — BeelStarmon (purple, now on the field) does
    // NOT satisfy its red §4-22 requirement, so the use step offers nothing (no gate); the [On Play]
    // still returns it. (A PURPLE Option would pass — BeelStarmon itself is a purple colour source —
    // so the colour-FAILING case must use a non-purple Option.)
    #[test]
    fn on_play_use_respects_colour_requirement() {
        let reg = Registry::new(vec![&CARD, &OPT7_RED, &LV5, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 12;
        g.next_iid = 50;
        // NO red field card → the red cost-7 Option fails §4-22, so it can't be used.
        g.players[0].trash = vec!["T-O7R".into()];
        g.players[0].hand = vec!["BT6-112".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut saw_use_gate = false;
        let mut decision_steps = 0;
        while r == StepResult::AwaitDecision {
            decision_steps += 1;
            assert!(decision_steps <= 32, "decision loop did not advance");
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            if crate::card_test_choices::has_offered_selection(&e) {
                saw_use_gate = true;
            }
            r = match kind {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // return it
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    saw_use_gate = true;
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert!(
            !saw_use_gate,
            "no use gate — the colour-failing Option isn't a use candidate (Q1500)"
        );
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-O7R"),
            "still returned to hand"
        );
    }
}
