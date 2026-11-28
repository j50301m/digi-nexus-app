//! EX4-024 Renamon（レナモン） — Digimon / Yellow·Blue / Lv.3 / DP 2000 / play cost 4 / Rookie / Data /
//!   [Beastkin]. Digivolve: Yellow/Blue 1 from Lv.2.
//! [Effect]
//!   [Special Digivolution Condition] [Digivolve] [Viximon]: Cost 0
//!   [On Play] Until the end of your opponent's turn, 2 of your opponent's Digimon with 4000 DP or
//!     less can't attack.
//! [Inherited]
//!   [Your Turn] [Once Per Turn] When you use an Option card with a cost of 2 or more, gain 1 memory.
//! [Security] (none)
//! Q3466, Q5487–Q5490: using an Option triggers after its Main resolves; security or Delay
//! activation is not use. A use-cost reduction changes the threshold; a payment-only reduction
//! or using without paying does not change the use cost.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex4_024::RESTRICT_PICK;

fn on_play_restrict(ctx: &Ctx) -> RunResult {
    let cands = ctx.all_digimons(Filter::opponent_digimon().max_dp(4000));
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    // "2 of your opponent's Digimon" — pick 2 (or as many as exist).
    let n = u8::try_from(cands.len().min(2)).unwrap_or(2);
    let chosen = ctx.pick_from_iids_prompt(cands, n, n, &RESTRICT_PICK)?;
    let dur = until_their_turn_end(ctx);
    let ops: Vec<Op> = Simultaneous::Restrict {
        targets: chosen,
        restriction: Restriction::Attack,
        duration: dur,
    }
    .into_ops();
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

/// Inherited `[Your Turn][Once Per Turn]`: you use an Option with a use cost ≥ 2 → gain 1
/// memory.
fn inherited_option_gain(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Event::OptionUsed { player, facts, .. } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if *player != ctx.controller {
        return Ok(Outcome::Nothing); // "you use"
    }
    // "cost of 2 or more" = the current use cost at declaration (Q5488/Q5489/Q5490).
    if facts.use_cost().absent_or(|c| c < 2) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX4-024",
    name: "レナモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Blue],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(4),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        // Special "[Digivolve] 0 from [Viximon]" — bare-name exact source line, cost 0.
        DigivolveReq {
            name_exact: Some("ポコモン"),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::BEASTKIN],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Your Turn][Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn][Once Per Turn] When you use an Option card with a cost of 2 or more, gain 1 memory.",
                "【自分のターン】[ターンに1回]自分が使用コスト2以上のオプションカードを使用したとき、メモリー+1。",
                "【我方回合】［每回合1次］我方使用消耗值2以上的行動卡時，記憶體+1。",
                "【我方的回合】[每回合1次]当我方使用费用为2或更高的选项卡牌时，内存值+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] Until the end of your opponent's turn, 2 of their Digimon with 4000 DP or less can't attack.",
                "【登場時】相手のターン終了まで、DP4000以下の相手のデジモン2体はアタックできない。",
                "【登場時】在對方回合結束前，對方2隻DP值4000以下的數碼寶貝無法攻擊。",
                "【登场时】直到对方的回合结束为止，对方2只DP不高于4000的数码宝贝无法攻击。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_restrict(ctx),
            },
        ),
        Effect::new(
            When::WhenOptionUsed,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_option_gain(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static VIXIMON: CardDef = CardDef {
        number: "T-VIX",
        name: "ポコモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(2),
        dp: CardNumber::ABSENT,
        play_cost: CardNumber::ABSENT,
        ..CardDef::EMPTY
    };
    static SMALL: CardDef = CardDef {
        number: "T-SMALL",
        name: "Smallmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static BIG: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static KYUBI: CardDef = CardDef {
        number: "T-KYU",
        name: "キュウビモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static OPT2: CardDef = CardDef {
        number: "T-OPT2",
        name: "Bigoption",
        card_type: CardType::Option,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(2),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |_| Ok(crate::OutcomeData::Nothing),
        })],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Special digivolution: [Viximon] → Renamon for cost 0.
    #[test]
    fn special_digivolve_from_viximon_costs_0() {
        let reg = Registry::new(vec![&CARD, &VIXIMON, &SMALL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 3;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-VIX"]));
        g.players[0].hand = vec!["EX4-024".into()];
        g.players[0].deck = vec!["T-SMALL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(e.committed().memory, 3, "the [Viximon] line cost 0");
    }

    // [On Play]: restrict 2 opponent Digimon with ≤4000 DP; a 8000-DP one is not eligible.
    #[test]
    fn on_play_restricts_two_low_dp_opponents() {
        let reg = Registry::new(vec![&CARD, &SMALL, &BIG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].hand = vec!["EX4-024".into()];
        g.players[0].deck = vec!["T-SMALL".into()];
        g.players[1].battle.push(inst(2, &["T-SMALL"])); // 3000 (eligible)
        g.players[1].battle.push(inst(3, &["T-SMALL"])); // 3000 (eligible)
        g.players[1].battle.push(inst(4, &["T-BIG"])); // 8000 (not eligible)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2, 3])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let cant_attack = |iid: crate::Iid| {
            crate::collect_modifiers(c, &reg, iid)
                .contains(&Modifier::Restrict(Restriction::Attack))
        };
        assert!(cant_attack(2), "iid 2 can't attack");
        assert!(cant_attack(3), "iid 3 can't attack");
        assert!(!cant_attack(4), "the 8000 one is free");
    }

    // Inherited [Your Turn][OPT]: using a cost-2 Option gains 1 memory (net −1 after the use).
    #[test]
    fn inherited_gains_memory_on_cost2_option() {
        let reg = Registry::new(vec![&CARD, &KYUBI, &OPT2]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        // Renamon buried under a Kyubimon → its inherited box is live.
        g.players[0].battle.push(inst(1, &["EX4-024", "T-KYU"]));
        g.players[0].hand = vec!["T-OPT2".into()];
        let mut e = Engine::new(g, &reg);
        let before = e.committed().memory;
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(
            e.committed().memory,
            before - 1,
            "cost-2 Option → −2 use +1 gain = −1"
        );
    }
    #[test]
    fn latest_renamon_control_current_opponent_deadline_is_already_correct() {
        use crate::card_deadline_test_support as witness;
        let registry = Registry::new(crate::cards::all_cards());
        for owner in [0, 1] {
            let mut game = witness::kaiser_game(owner, "EX4-024", "EX4-018");
            game.players[1 - owner]
                .battle
                .push(witness::instance(11, &["ST1-03"]));
            let mut engine = Engine::new(game, &registry);
            assert_eq!(
                witness::kaiser_play(&mut engine, &registry),
                StepResult::AwaitDecision
            );
            assert_eq!(
                witness::answer(&mut engine, &registry, Answer::Iids(vec![10, 11])),
                StepResult::Idle
            );
            for target in [10, 11] {
                assert!(crate::restriction_active(
                    engine.game(),
                    &registry,
                    target,
                    Restriction::Attack
                ));
            }
            assert_eq!(
                witness::act(&mut engine, &registry, Action::Pass),
                StepResult::Idle
            );
            for target in [10, 11] {
                assert!(!crate::restriction_active(
                    engine.game(),
                    &registry,
                    target,
                    Restriction::Attack
                ));
            }
        }
    }
}
