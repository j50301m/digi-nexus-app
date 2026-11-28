//! EX11-026 Pteromon（プテロモン） — Digimon / Green / Lv.3 / DP 1000 / play 3 / Rookie / Data /
//!   [Bird Dragon]/[LIBERATOR].
//! Digivolve: Green Lv.2: Cost 0.
//! [Effect]
//!   [When Moving] [On Play] You may suspend 1 Digimon. If this effect suspended your Digimon, 1 of
//!     your Digimon with [Avian] or [Bird] in any of its traits or the [Vortex Warriors] trait gets
//!     +3000 DP until your opponent's turn ends.
//! [Inherited Effect]
//!   [Your Turn] [Once Per Turn] When this Digimon wins a battle, gain 1 memory.
//! [Security] (none)
//!
//! References: Q5816, Q5817, Q5818, Q5819, Q5820, Q5821, §1-3-3, §15-8-3.

use crate::card_query::catalog::ex11_026 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex11_026::DP_PICK;
use crate::decision::prompt::catalog::ex11_026::SUSPEND_PICK;

/// 「特徴に「鳥」を含むか特徴に「ヴォルテクスウォリアー」を持つ自分のデジモン」 — a fragment read
/// for the 含む half, an exact read for the 持つ half.
fn avian_bird_vortex(d: &FieldCard<'_>) -> bool {
    d.is_digimon()
        && (d.matches_trait(&query::TRAIT_CONTAINS_AVIAN_BIRD)
            || d.matches_trait(&query::TRAIT_EXACT_VORTEX_WARRIORS))
}

/// `[When Moving]`/`[On Play]`: you may suspend 1 Digimon; if it suspended YOUR Digimon, grant 1 of
/// your [Avian]/[Bird]/[Vortex Warriors] Digimon +3000 DP until the opponent's turn ends.
fn suspend_then_grant_dp(ctx: &Ctx) -> RunResult {
    // "you may suspend 1 Digimon" — a real optional; skipped when no unsuspended Digimon exists.
    let cands = ctx.all_digimons(Filter::any_digimon().suspended(false));
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(target) =
        ctx.pick_digimon_prompt(Filter::any_digimon().suspended(false), true, &SUSPEND_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    let own_target = effect_suspends_your_digimon(ctx, target.clone());
    Ok(Outcome::then_sequence(
        vec![Op::Suspend { iid: target }],
        move |ctx, applied| {
            if own_target && applied.took_effect(0) {
                let recips: Vec<Iid> = ctx
                    .all_digimons(Filter::your_digimon())
                    .into_iter()
                    .filter(|iid| {
                        top_card_def(ctx.game, ctx.registry, iid)
                            .is_some_and(|d| avian_bird_vortex(&d))
                    })
                    .collect();
                // "1 of your … Digimon" — mandatory once the benefit is reached (do-what-you-can: none = skip).
                if !recips.is_empty() {
                    let iid = if recips.len() == 1 {
                        recips.first().cloned()
                    } else {
                        ctx.pick_from_iids_prompt(recips, 1, 1, &DP_PICK)?
                            .first()
                            .cloned()
                    };
                    if let Some(iid) = iid {
                        return Ok(Outcome::Sequence(vec![Op::ModifyDp {
                            iid,
                            delta: 3000,
                            duration: until_their_turn_end(ctx),
                        }]));
                    }
                }
            }
            Ok(Outcome::Nothing)
        },
    ))
}

/// Inherited `[Your Turn][Once Per Turn]`: when this Digimon wins a battle, gain 1 memory.
fn win_gain_memory(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX11-026",
    name: "プテロモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::BIRD_DRAGON, crate::TypeTrait::LIBERATOR],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Your Turn] [Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn] [Once Per Turn] When this Digimon wins a battle, gain 1 memory.",
                "【自分のターン】[ターンに1回]このデジモンがバトルに勝ったとき、メモリー+1。",
                "【我方回合】［每回合1次］此數碼寶貝在對戰中獲勝時，記憶體+1。",
                "【我方的回合】[每回合1次]当此数码宝贝在战斗中胜利时，内存值+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Moving] [On Play]",
                "【移動時】【登場時】",
                "【移動時】【登場時】",
                "【移动时】【登场时】",
            )),
            text: PromptText::new(
                "[When Moving] [On Play] You may suspend 1 Digimon. If this effect suspended your Digimon, 1 of your Digimon with [Avian] or [Bird] in any of its traits or the [Vortex Warriors] trait gets +3000 DP until your opponent's turn ends.",
                "【移動時】【登場時】デジモン1体をレストできる。この効果で自分のデジモンがレストしたなら、相手のターン終了まで、特徴に「鳥」を含むか特徴に「ヴォルテクスウォリアー」を持つ自分のデジモン1体をDP+3000。",
                "【移動時】【登場時】可使1隻數碼寶貝休息。若我方數碼寶貝因此效果休息，在對方回合結束前，我方1隻含有「鳥」特徵或擁有「渦旋戰士」特徵的數碼寶貝的DP值+3000。",
                "【移动时】【登场时】可以将1只数码宝贝转换为休息状态。若通过此效果将我方的数码宝贝转换为休息状态，则直到对方的回合结束为止，我方1只特征中包含“鸟”或拥有“旋风战士”特征的数码宝贝DP+3000。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenMoving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| suspend_then_grant_dp(ctx),
            },
        ),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| suspend_then_grant_dp(ctx),
            },
        ),
        Effect::new(
            When::WhenBattleWinDetermined,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| win_gain_memory(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BIRD: CardDef = CardDef {
        number: "T-BIRD",
        name: "Birdmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::BIRD_DRAGON], // contains 「鳥」
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static WEAK: CardDef = CardDef {
        number: "T-WEAK",
        name: "Weakmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 40;
        g
    }

    // [On Play]: suspend YOUR own Bird Digimon → that side unlocks +3000 DP (granted to the Bird).
    #[test]
    fn suspend_own_grants_plus_3000_to_bird() {
        let reg = Registry::new(vec![&CARD, &BIRD]);
        let mut g = base();
        g.players[0].hand = vec!["EX11-026".into()];
        g.players[0].battle.push(inst(2, &["T-BIRD"], false)); // the suspend target + the recipient
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 12 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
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
                .find(|i| i.iid == 2)
                .is_some_and(|i| i.suspended),
            "the own Bird was suspended"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 2),
            7000,
            "the Bird got +3000 DP (4000 -> 7000)"
        );
    }

    // [When Moving] (effect index 0): the §6-4 breeding→battle move fires the same body. The egg
    // deck is empty, so the breeding choice is [nothing, move] and index 1 performs the move.
    #[test]
    fn when_moving_suspends_own_and_grants_plus_3000() {
        let reg = Registry::new(vec![&CARD, &BIRD]);
        let mut g = base();
        g.phase = Phase::Breeding;
        g.players[0].deck = vec!["T-BIRD".into(); 3];
        g.players[0].battle.push(inst(2, &["T-BIRD"], false));
        g.players[0].breeding.push(inst(7, &["EX11-026"], false));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::AdvancePhase,
            &[
                Answer::Number(1),     // breeding: "move"
                Answer::Bool(true),    // "you may suspend 1 Digimon"
                Answer::Iids(vec![2]), // suspend YOUR Bird
                Answer::Iids(vec![2]), // …and give the +3000 to it
            ],
        );
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 7),
            "Pteromon moved into the battle area"
        );
        assert!(c.players[0].breeding.is_empty(), "…leaving breeding empty");
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .is_some_and(|i| i.suspended),
            "the own Bird was suspended"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 2),
            4000 + 3000,
            "a YOUR-side suspend unlocked the +3000 DP"
        );
    }

    // [On Play] via the real play action: suspend the OPPONENT's Digimon → the benefit does NOT
    // trigger (no +3000). Drives the shared body through Event::Played.
    #[test]
    fn suspend_opponent_no_benefit() {
        let reg = Registry::new(vec![&CARD, &BIRD, &OPP]);
        let mut g = base();
        g.players[0].hand = vec!["EX11-026".into()];
        g.players[0].battle.push(inst(2, &["T-BIRD"], false)); // a Bird that would get +3000 IF unlocked
        g.players[1].battle.push(inst(10, &["T-OPP"], false)); // the suspend target (opponent)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 12 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .is_some_and(|i| i.suspended),
            "the opponent's Digimon was suspended"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 2),
            4000,
            "no +3000 (suspend was NOT your Digimon)"
        );
    }

    // Inherited [Your Turn][OPT]: winning a battle gains 1 memory.
    #[test]
    fn inherited_win_gains_memory() {
        let reg = Registry::new(vec![&CARD, &TOP, &WEAK]);
        let mut g = base();
        g.memory = 3;
        // Pteromon buried under a 9000 top; attacks a suspended 3000 opponent.
        g.players[0]
            .battle
            .push(inst(1, &["EX11-026", "T-TOP"], false));
        g.players[1].battle.push(inst(10, &["T-WEAK"], true));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut decision_steps = 0;
        while r == StepResult::AwaitDecision {
            decision_steps += 1;
            assert!(decision_steps <= 32, "decision loop did not advance");
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "target deleted"
        );
        assert_eq!(c.memory, 4, "+1 memory from the battle win");
    }

    // Regression (Q5818): "wins a battle" fires at the WIN DETERMINATION — a win over a
    // SECURITY Digimon also triggers (+1 memory). Revert the box to `When::WhenWinningBattle`
    // (deletion-gated, Digimon-vs-Digimon only) → no trigger on the security battle → this fails.
    #[test]
    fn inherited_win_fires_on_security_digimon_battle() {
        let reg = Registry::new(vec![&CARD, &TOP, &WEAK]);
        let mut g = base();
        g.memory = 3;
        let mut atk = inst(1, &["EX11-026", "T-TOP"], false);
        atk.entered_turn = 0;
        g.players[0].battle.push(atk);
        // The opponent's security: a WEAK Digimon card → a §13-1-8-3 Security-Digimon battle the
        // 9000-DP attacker wins.
        g.players[1].security = vec!["T-WEAK".into(), "T-WEAK".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert_eq!(
            e.committed().memory,
            4,
            "+1 memory from the Security-Digimon battle win (Q5818)"
        );
    }
    #[test]
    fn security_played_pteromon_actual_suspend_buff_ends_this_opponent_turn() {
        use crate::card_deadline_test_support as witness;
        let registry = Registry::new(crate::cards::all_cards());
        for owner in [0, 1] {
            let game = witness::kaiser_game(owner, "EX11-026", "ST4-06");
            let mut engine = Engine::new(game, &registry);
            assert_eq!(
                witness::kaiser_play(&mut engine, &registry),
                StepResult::AwaitDecision
            );
            assert_eq!(
                witness::answer(&mut engine, &registry, Answer::Iids(vec![100])),
                StepResult::Idle
            );
            assert!(
                engine.game().players[owner]
                    .battle
                    .iter()
                    .find(|i| i.iid == 100)
                    .unwrap()
                    .suspended
            );
            assert_eq!(crate::effective_dp(engine.game(), &registry, 100), 4000);
            assert_eq!(
                witness::act(&mut engine, &registry, Action::Pass),
                StepResult::Idle
            );
            assert_eq!(
                crate::effective_dp(engine.game(), &registry, 100),
                1000,
                "actual self-suspend grants only through the current opponent end"
            );
        }
    }
}
