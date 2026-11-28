//! BT24-050 WereGarurumon（ワーガルルモン） — Digimon / Green·Blue / Lv.5 / DP 7000 / play 7 / Ultimate / Vaccine /
//!   [Beastkin]/[Iliad]/[TS].
//! Digivolve: Green/Blue Lv.4: Cost 4 (§4-24 dual colour = two single-colour OR lines).
//! [Special Digivolution Condition] [Digivolve] Lv.4 w/[Garurumon] in name or w/[TS] trait: Cost 3
//! [Effect]
//!   ＜Evade＞
//!   [On Play] [When Digivolving] 1 of your Digimon may unsuspend. Then, 1 of your opponent's
//!     Digimon or Tamers can't unsuspend until their turn ends.
//! [Inherited]
//!   [When Attacking] [Once Per Turn] You may play 1 4000 DP or lower Digimon card with the [Iliad]
//!     trait or [Beast], [Animal] or [Sovereign], other than [Sea Animal], in any of its traits from
//!     your hand without paying the cost.
//! [Security] (none)
//! Q&A: Q5640 — the playable set is exactly "≤4000 DP Digimon with [Iliad]" OR "≤4000 DP Digimon
//!   with [Beast]/[Animal]/[Sovereign] (other than [Sea Animal]) in ANY of its traits".

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt24_050::NO_UNSUSPEND_PICK;
use crate::decision::prompt::catalog::bt24_050::PLAY_GATE;
use crate::decision::prompt::catalog::bt24_050::UNSUSPEND_PICK;

/// Q5640: 「DP4000以下の、特徴に「獣」を含むか特徴に「イリアス」を持つデジモンカード」.
/// 水棲哺乳類型 carries no 「獣」 — the English "other than [Sea Animal]".
fn iliad_or_beastly_le4000(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.dp().matches(|dp| dp <= 4000)
        && (crate::card_query::catalog::bt24_050::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::bt24_050::TRAIT_CONTAINS_1.matches(&d))
}

/// `[On Play]`/`[When Digivolving]`: 1 of your Digimon may unsuspend; then 1 opponent Digimon or
/// Tamer can't unsuspend until their turn ends.
fn on_play_or_digivolving(ctx: &Ctx) -> RunResult {
    let mut ops: Vec<Op> = Vec::new();
    // (1) "1 of your Digimon may unsuspend." — optional single: gate, then pick.
    let own_digimons = ctx.all_digimons(Filter::your_digimon());
    if !own_digimons.is_empty()
        && let Some(target) = ctx
            .pick_from_iids_prompt(own_digimons, 0, 1, &UNSUSPEND_PICK)?
            .first()
            .cloned()
    {
        ops.push(Op::Unsuspend { iid: target });
    }
    let next = move |ctx: &Ctx| -> RunResult {
        let mut ops = Vec::new();
        // (2) "Then, 1 of your opponent's Digimon or Tamers can't unsuspend until their turn ends."
        // — mandatory; Digimon-or-Tamer OR pool (any suspend state — the lock bars FUTURE unsuspends).
        let opp = 1 - ctx.controller;
        let pool: Vec<Iid> = ctx
            .game
            .battle(opp)
            .filter(|i| {
                top_card_def(ctx.game, ctx.registry, i.iid())
                    .is_some_and(|d| d.is_digimon() || d.is_tamer())
            })
            .map(|i| i.iid())
            .collect();
        if let Some(target) = ctx
            .pick_from_iids_prompt(pool, 1, 1, &NO_UNSUSPEND_PICK)?
            .first()
            .cloned()
        {
            ops.push(Op::Restrict {
                iid: target,
                restriction: Restriction::Unsuspend,
                duration: until_their_turn_end(ctx),
            });
        }
        Ok(if ops.is_empty() {
            Outcome::Nothing
        } else {
            Outcome::Sequence(ops)
        })
    };
    if ops.is_empty() {
        next(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, move |ctx, _| next(ctx)))
    }
}

/// Inherited `[When Attacking][OPT]`: optionally play 1 qualifying Digimon card from the hand free.
fn inherited_when_attacking(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(ctx, &[Zone::Hand], iliad_or_beastly_le4000, &PLAY_GATE)
}

pub static CARD: CardDef = CardDef {
    number: "BT24-050",
    name: "ワーガルルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green, Color::Blue],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        // §4-24 dual colour = two single-colour OR lines.
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.4 w/[Garurumon] in name (§2-3-1-3 name-contains)
        // or w/[TS] trait: Cost 3 — two OR lines.
        DigivolveReq {
            level: Some(4),
            cost: 3,
            name: Some("ガルルモン"),
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(4),
            cost: 3,
            traits: &["TS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::BEASTKIN,
        crate::TypeTrait::ILIAD,
        crate::TypeTrait::TS,
    ],
    properties: &[Property::Evade],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] 1 of your Digimon may unsuspend. Then, 1 of your opponent's Digimon or Tamers can't unsuspend until their turn ends.",
                "【登場時】【進化時】自分のデジモン1体をアクティブにできる。その後、相手のターン終了まで、相手のデジモン/テイマー1体はアクティブにならない。",
                "【登場時】【進化時】我方1隻數碼寶貝可置為活動狀態。之後，在對方回合結束前，對方1隻數碼寶貝/馴獸師無法為活動狀態。",
                "【登场时】【进化时】可以将我方的1只数码宝贝转换为活跃状态。此后，直到对方的回合结束为止，对方的1只数码宝贝/驯兽师无法转换为活跃状态。",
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
                "[When Attacking] [Once Per Turn] You may play 1 4000 DP or lower Digimon card with the [Iliad] trait or [Beast], [Animal] or [Sovereign], other than [Sea Animal], in any of its traits from your hand without paying the cost.",
                "【アタック時】[ターンに1回]自分の手札から、DP4000以下の、特徴に「獣」を含むか特徴に「イリアス」を持つデジモンカード1枚をコストを支払わずに登場できる。",
                "【攻擊時】［每回合1次］從我方手牌中，1張DP值4000以下、含有「獸」特徵或擁有「伊利亞斯」特徵的數碼寶貝卡不需耗費消耗值即可登場。",
                "【攻击时】[每回合1次]可以从我方的手牌中，不支付费用登场1张DP不高于4000，且特征中包含“兽”或拥有“伊利亚斯”特征的数码宝贝卡牌。",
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
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_when_attacking(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static TAMER: CardDef = CardDef {
        number: "T-TAM",
        name: "Tamermon",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OWN: CardDef = CardDef {
        number: "T-OWN",
        name: "Ownmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static TOP12K: CardDef = CardDef {
        number: "T-T12",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    // ≤4000 DP with 獣人型 (contains 「獣」) — a Q5640 qualifier.
    static BEASTY: CardDef = CardDef {
        number: "T-BST",
        name: "Beastymon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::BEASTKIN],
        ..CardDef::EMPTY
    };
    // A [Sea Animal]-ONLY Digimon — excluded by Q5640.
    static SEA: CardDef = CardDef {
        number: "T-SEA",
        name: "Seamon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::SEA_ANIMAL],
        ..CardDef::EMPTY
    };
    // Green Lv.4 digivolve target for the printed line (cost 4).
    static HOST4: CardDef = CardDef {
        number: "T-HOST4",
        name: "Host4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    #[test]
    fn q5640_predicate() {
        assert!(
            iliad_or_beastly_le4000(LiveCard::loose(&BEASTY)),
            "[Beastkin] contains Beast"
        );
        assert!(
            !iliad_or_beastly_le4000(LiveCard::loose(&SEA)),
            "[Sea Animal]-only is excluded"
        );
        assert!(
            !iliad_or_beastly_le4000(LiveCard::loose(&OWN)),
            "no qualifying trait"
        );
        assert!(
            !iliad_or_beastly_le4000(LiveCard::loose(&TAMER)),
            "not a Digimon card"
        );
    }

    // [On Play]: unsuspend 1 of your Digimon, then lock 1 opponent Digimon-or-Tamer's unsuspension.
    #[test]
    fn on_play_unsuspends_own_then_locks_opponent_tamer() {
        for (take, blocked) in [(true, false), (false, false), (true, true)] {
            let reg = Registry::new(vec![&CARD, &OWN, &TAMER]);
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 3;
            g.memory = 8;
            g.next_iid = 40;
            g.players[0].hand = vec!["BT24-050".into()];
            g.players[0].battle.push(inst(1, &["T-OWN"], true)); // your suspended Digimon
            g.players[1].battle.push(inst(10, &["T-TAM"], false)); // the opponent's Tamer
            if blocked {
                g.players[0]
                    .battle
                    .iter_mut()
                    .find(|i| i.iid == 1)
                    .expect("host")
                    .buffs_mut()
                    .push(Buff::rule(
                        BuffKind::Restrict(Restriction::Unsuspend),
                        crate::DurationData::Permanent,
                    ));
            }
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
            let mut guard = 0;
            while r == StepResult::AwaitDecision && guard < 15 {
                guard += 1;
                if e.decision().expect("d").prompt.label.as_ref() == Some(&NO_UNSUSPEND_PICK) {
                    assert_eq!(
                        !e.game().players[0]
                            .battle
                            .iter()
                            .find(|i| i.iid == 1)
                            .expect("host")
                            .suspended,
                        take && !blocked
                    );
                }
                r = match e.decision().expect("d").kind.selection_kind().clone() {
                    DecisionKind::YesNo | DecisionKind::Confirm => {
                        e.answer_choice(Answer::Bool(take))
                    }
                    DecisionKind::ChooseDigimon { min: 0, .. } => {
                        e.answer_choice(Answer::Iids(if take { vec![1] } else { vec![] }))
                    }
                    DecisionKind::ChooseDigimon { options, .. } => {
                        // First pick = your suspended Digimon (1); second = the opponent pool (10).
                        let pick = if options.contains(&1) { 1 } else { 10 };
                        e.answer_choice(Answer::Iids(vec![pick]))
                    }
                    DecisionKind::ChoosePendingEffect { options } => {
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    _ => e.answer_choice(Answer::Bool(true)),
                };
            }
            let c = e.committed();
            let own = c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .expect("own");
            assert_eq!(!own.suspended, take && !blocked);
            let tam = c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .expect("tamer");
            assert!(
                tam.buffs()
                    .iter()
                    .any(|b| matches!(b.kind, BuffKind::Restrict(Restriction::Unsuspend))),
                "the opponent's Tamer can't unsuspend until their turn ends"
            );
        }
    }

    // Inherited [When Attacking][OPT]: free-play a qualifying ≤4000 Digimon from the hand; the
    // [Sea Animal]-only card is never offered (Q5640).
    #[test]
    fn inherited_attack_plays_beast_from_hand() {
        let reg = Registry::new(vec![&CARD, &TOP12K, &OWN, &BEASTY, &SEA]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 40;
        // WereGarurumon buried under a 12000 top — the inherited box carrier.
        g.players[0]
            .battle
            .push(inst(1, &["BT24-050", "T-T12"], false));
        g.players[0].hand = vec!["T-SEA".into(), "T-BST".into()];
        g.players[1].battle.push(inst(10, &["T-OWN"], true)); // suspended 4000 target
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { options, .. } => {
                    assert_eq!(
                        options,
                        vec!["T-BST".to_string()],
                        "only the Beast qualifies (Q5640)"
                    );
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-BST")),
            "the Beast entered the field for free"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-SEA".to_string()),
            "the [Sea Animal] stayed in hand"
        );
    }

    // Box coverage: [When Digivolving] (effect[1], same body as [On Play]) — digivolving
    // into WereGarurumon unsuspends your Digimon, then locks the opponent's Tamer's unsuspension.
    #[test]
    fn when_digivolving_unsuspends_own_then_locks_opponent_tamer() {
        let reg = Registry::new(vec![&CARD, &HOST4, &OWN, &TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-HOST4"], false));
        g.players[0].battle.push(inst(2, &["T-OWN"], true)); // your suspended Digimon
        g.players[0].hand = vec!["BT24-050".into()];
        g.players[1].battle.push(inst(10, &["T-TAM"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } => {
                    let pick = if options.contains(&2) { 2 } else { 10 };
                    e.answer_choice(Answer::Iids(vec![pick]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let own = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("own");
        assert!(!own.suspended, "your Digimon unsuspended");
        let tam = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("tamer");
        assert!(
            tam.buffs()
                .iter()
                .any(|b| matches!(b.kind, BuffKind::Restrict(Restriction::Unsuspend))),
            "the opponent's Tamer can't unsuspend until their turn ends"
        );
    }
    use crate::state_selection_test_support::{input as state_input, instance as state_instance};

    fn state_selection_answer<'r>(
        engine: &mut Engine<'r>,
        registry: &'r Registry,
        raw: Answer,
    ) -> Result<StepResult, Box<dyn std::error::Error>> {
        let d = engine.decision().ok_or("expected a real pause")?;
        assert!(d.is_explained());
        let answer = match raw {
            Answer::Optional(_) => raw,
            Answer::Bool(false) if matches!(d.kind, DecisionKind::Optional { .. }) => {
                Answer::Optional(None)
            }
            other => d.kind.selected_answer(other),
        };
        Ok(crate::state_selection_test_support::input(
            engine,
            registry,
            Err(answer),
        ))
    }

    #[test]
    fn state_selection_active_target_or_decline_keeps_independent_opponent_lock()
    -> Result<(), Box<dyn std::error::Error>> {
        let registry = Registry::new(crate::cards::all_cards());
        for (rested, accept) in [(false, true), (true, true), (true, false)] {
            // Trusted snapshot: ordinary Digimon recipients and an opponent green Tamer.
            let mut game = Game::new();
            game.phase = Phase::Main;
            game.turn_count = 3;
            game.memory = 10;
            game.next_iid = 30;
            game.players[0].deck = vec!["ST1-03".into(); 4];
            game.players[1].deck = vec!["ST1-03".into(); 4];

            game.players[0].battle = vec![
                state_instance(2, &["ST1-03"], rested),
                state_instance(3, &["ST1-03"], true),
            ];
            game.players[0].hand = vec![CARD.number.into()];
            game.players[1].battle = vec![
                state_instance(10, &["ST1-03"], false),
                state_instance(20, &["BT1-089"], true),
            ];
            let mut engine = Engine::new(game, &registry);
            assert_eq!(
                state_input(
                    &mut engine,
                    &registry,
                    Ok(Action::PlayFromHand { player: 0, idx: 0 })
                ),
                StepResult::AwaitDecision
            );
            let d = engine.decision().ok_or("own unsuspend")?;
            let DecisionKind::ChooseDigimon { options, .. } = d.kind.selection_kind() else {
                return Err("own selection".into());
            };
            assert_eq!(options, &vec![2, 3, 30]);
            assert_eq!(
                state_selection_answer(
                    &mut engine,
                    &registry,
                    Answer::Iids(if accept { vec![2] } else { vec![] })
                )?,
                StepResult::AwaitDecision
            );
            assert_eq!(
                engine
                    .decision()
                    .ok_or("independent lock")?
                    .prompt
                    .label
                    .as_ref(),
                Some(&*NO_UNSUSPEND_PICK)
            );
            assert_eq!(
                state_selection_answer(&mut engine, &registry, Answer::Iids(vec![20]))?,
                StepResult::Idle
            );
            assert_eq!(engine.committed().memory, 3);
            assert_eq!(
                engine.committed().players[0]
                    .battle
                    .iter()
                    .find(|i| i.iid == 2)
                    .map(|i| i.suspended),
                Some(rested && !accept)
            );
            assert_eq!(
                engine.committed().players[0]
                    .battle
                    .iter()
                    .find(|i| i.iid == 3)
                    .map(|i| i.suspended),
                Some(true)
            );
            assert!(
                crate::collect_modifiers(engine.committed(), &registry, 20)
                    .contains(&Modifier::Restrict(Restriction::Unsuspend))
            );
            assert!(
                !crate::collect_modifiers(engine.committed(), &registry, 10)
                    .contains(&Modifier::Restrict(Restriction::Unsuspend))
            );
        }
        Ok(())
    }
}
