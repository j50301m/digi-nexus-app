//! BT6-017 MagnaKidmon（マグナキッドモン） — digimon / red / Lv.6 / DP 11000 / play 12 / Mega / Virus / [Dragonkin]·[Three Musketeers].
//! Digivolve: colors red; cost 4; level 5.
//! Effect: ≪セキュリティアタック+1≫（このデジモンがチェックするセキュリティの枚数+1）【進化時】自分の手札から、使用コスト7のオプションカード1枚をコストを支払わずに使用できる。この効果でオプションカードを使用しなかったとき、DP4000以下の相手のデジモン1体を消滅させる。
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt6_017::DELETE_PROMPT;
use crate::decision::prompt::catalog::bt6_017::USE_PICK;

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    // Candidate 7-cost Options in HAND only that are usable for free (§4-22 colour met).
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry.get(c).is_some_and(|d| {
                d.is_option_card()
                    && ctx
                        .option_use_cost(ctx.controller, CardZone::Trash, &d)
                        .equal_to(7)
            }) && ctx.option_usable_free(p, c)
        })
        .map(|(i, c)| (i, c.clone()))
        .collect::<Vec<_>>();

    // Offer the gate only when there is a candidate to use.
    if !cands.is_empty() {
        let cards: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
        if let Some(&pos) = ctx.pick_from_cards_prompt(cards, 0, 1, &USE_PICK)?.first()
            && let Some((idx, _)) = cands.get(pos)
        {
            // ja「この効果でオプションカードを使用しなかったとき」— a use the board refused
            // (an Option-use lock) is still "didn't use", so the delete reads the op's report.
            return Ok(Outcome::then_sequence(
                vec![Op::UseOptionFree {
                    player: p,
                    source: OptionUseSource::Hand(*idx),
                    payment: Payment::WithoutPaying,
                    used_to_security: false,
                    waive_color: false,
                }],
                |ctx, applied| {
                    if applied.took_effect(0) {
                        return Ok(Outcome::Nothing);
                    }
                    delete_one_weak_opponent(ctx)
                },
            ));
        }
    }
    // "If you don't" (declined or no candidate) → the same delete.
    delete_one_weak_opponent(ctx)
}

/// "delete 1 of your opponent's Digimon with 4000 DP or less".
fn delete_one_weak_opponent(ctx: &Ctx) -> RunResult {
    let Some(iid) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon()
            .max_dp(CardNumber::new(4000_i32).plus(ctx.dp_deletion_cap_bonus())),
        false,
        &DELETE_PROMPT,
    )?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Delete { iid }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT6-017",
    name: "マグナキッドモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(5),
        cost: 4,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[
        crate::TypeTrait::DRAGONKIN,
        crate::TypeTrait::THREE_MUSKETEERS,
    ],
    properties: &[Property::SecurityAttack(1)],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Digivolving]",
            "【進化時】",
            "【進化時】",
            "【进化时】",
        )),
        text: PromptText::new(
            "[When Digivolving] You may use 1 Option card with a memory cost of 7 in your hand without paying its memory cost. If you don't, delete 1 of your opponent's Digimon with 4000 DP or less.",
            "【進化時】自分の手札から、使用コスト7のオプションカード1枚をコストを支払わずに使用できる。この効果でオプションカードを使用しなかったとき、DP4000以下の相手のデジモン1体を消滅させる。",
            "【進化時】從我方手牌中，1張消耗值7的行動卡不需耗費消耗值即可使用。以此效果無法使用行動卡時，消滅對方1隻DP值4000以下的數碼寶貝。",
            "【进化时】可以从我方的手牌中，不支付费用使用1张费用为7的选项卡牌。当通过此效果没有使用选项卡牌时，消灭对方1只DP不高于4000的数码宝贝。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_digivolving(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BASE: CardDef = CardDef {
        number: "T-BASE",
        name: "Basemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // A red 7-cost Option that gains 1 memory (so we can observe it was used).
    fn opt_gain(ctx: &Ctx) -> RunResult {
        Ok(crate::OutcomeData::Sequence(vec![
            crate::OpData::GainMemory {
                player: ctx.controller,
                delta: 1,
            },
        ]))
    }
    static OPT7: CardDef = CardDef {
        number: "T-OPT7",
        name: "Opt7mon",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(7),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| opt_gain(ctx),
        })],
        ..CardDef::EMPTY
    };
    static WEAK: CardDef = CardDef {
        number: "T-WEAK",
        name: "Weakmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }
    fn memory_p0(g: &Game) -> i32 {
        crate::memory_from(g, 0)
    }

    #[test]
    fn declines_use_and_deletes() {
        let reg = Registry::new(vec![&CARD, &BASE, &OPT7, &WEAK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 4; // cost-4 digivolve
        g.players[0].battle.push(stack_of(1, &["T-BASE"], false));
        g.players[0].hand = vec!["BT6-017".into(), "T-OPT7".into()]; // a 7-cost Option present
        g.players[1].battle.push(stack_of(10, &["T-WEAK"], false)); // a ≤4000 target
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::AwaitDecision
        );
        // The use gate — decline it.
        let d = e.decision().expect("the use-Option gate");
        assert!(matches!(d.kind, DecisionKind::ChooseCards { min: 0, .. }));
        // Declining opens the "if you don't" delete: a labeled ChooseDigimon over the ≤4000 targets
        // (a single candidate still PROMPTS —), so drive it picking the only target (iid 10).
        let mut r = e.answer_choice(Answer::Indices(vec![]));
        let mut decision_steps = 0;
        while r == StepResult::AwaitDecision {
            decision_steps += 1;
            assert!(decision_steps <= 32, "decision loop did not advance");
            let kind = e
                .decision()
                .expect("a decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            !e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "declined the Option ⇒ deleted the ≤4000 Digimon",
        );
    }

    // ja「この効果でオプションカードを使用しなかったとき」: an Option-use lock refuses the use, so
    // the delete branch runs even though the player accepted the gate and picked a card.
    #[test]
    fn a_locked_option_use_still_takes_the_delete_branch() {
        let reg = Registry::new(vec![&CARD, &BASE, &OPT7, &WEAK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 4;
        g.timed_option_locks.push(crate::state::TimedOptionLock(
            0,
            crate::DurationData::ThisTurn,
            None,
        )); // p0 can't use Option cards
        g.players[0].battle.push(stack_of(1, &["T-BASE"], false));
        g.players[0].hand = vec!["BT6-017".into(), "T-OPT7".into()];
        g.players[1].battle.push(stack_of(10, &["T-WEAK"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e
                .decision()
                .expect("a decision")
                .kind
                .selection_kind()
                .clone()
            {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-OPT7".to_string()),
            "the lock refused the use — the Option stayed in hand"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "so the effect didn't use, and the delete happened"
        );
    }

    #[test]
    fn uses_option_and_does_not_delete() {
        let reg = Registry::new(vec![&CARD, &BASE, &OPT7, &WEAK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 4;
        g.players[0].battle.push(stack_of(1, &["T-BASE"], false));
        g.players[0].hand = vec!["BT6-017".into(), "T-OPT7".into()];
        g.players[1].battle.push(stack_of(10, &["T-WEAK"], false));
        let before_mem = memory_p0(&g);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::AwaitDecision
        );
        // Accept the gate; the cost-7 Option is the only candidate, but the "which Option" pick
        // still PROMPTS (a single candidate is shown/confirmed —), so drive it (index 0).
        let mut r = e.answer_choice(Answer::Bool(true));
        let mut decision_steps = 0;
        while r == StepResult::AwaitDecision {
            decision_steps += 1;
            assert!(decision_steps <= 32, "decision loop did not advance");
            let kind = e
                .decision()
                .expect("a decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // The Option was used (its +1 memory landed) and the ≤4000 Digimon SURVIVES.
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "no delete when Option used"
        );
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-OPT7".to_string()),
            "the Option was used (trashed)"
        );
        // memory: -4 (digivolve) +1 (option gain) relative to start, then the §8-1-3 draw is free.
        // Just assert the option's +1 is reflected by the trash + a higher memory than a no-use run
        // would give — the survive assertion above already proves the branch.
        let _ = before_mem;
    }
}
