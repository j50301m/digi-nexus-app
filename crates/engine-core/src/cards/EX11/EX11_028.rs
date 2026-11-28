//! EX11-028 Galemon（ゲイルモン） — Digimon / Green / Lv.4 / DP 4000 / play 4 / Champion / Data /
//!   [Bird Dragon]/[LIBERATOR].
//! Digivolve: Green Lv.3: Cost 2.
//! [Effect]
//!   [On Play] [When Digivolving] You may suspend 1 Digimon.
//!   [All Turns] [Once Per Turn] When any of your Digimon suspend, if you have 1 or fewer Tamers,
//!     you may play 1 [Shoto Kazama] from your hand without paying the cost.
//! [Inherited Effect]
//!   [Your Turn] [Once Per Turn] When this Digimon wins a battle, gain 1 memory.
//! [Security] (none)
//! Q&A:
//!   Q5825 — the [On Play][When Digivolving] suspend may target EITHER your own or your opponent's
//!     Digimon (`Filter::any_digimon()`).
//!   Q5826 — after playing EX11-062 [Shoto Kazama] via the [All Turns] box, Shoto's own [Your Turn]
//!     effect may then re-target an attack to a player (that interaction is Shoto's; no code here).
//!   Q5827/Q5828 — the inherited "wins a battle" fires at the WIN DETERMINATION, INCLUDING vs a
//!     Security Digimon and a prevented loser deletion (`When::WhenBattleWinDetermined`,
//!     — the D1 family; the winner must still be on the field).
//!   Q5829/Q5830/Q5831 — simultaneous/ordering rulings the engine's §15-8-3 queue + surviving-winner
//!     gate already satisfy.
//!
//! - effect[0]/[1] `[On Play]`/`[When Digivolving]` (shared body): "you MAY suspend 1 Digimon" — a
//!   labeled yes/no gate (skipped when no unsuspended Digimon), then a pick over EITHER side
//!   (`Op::Suspend`).
//! - effect[2] `[All Turns][Once Per Turn]` `When::WhenSuspended` (broadcast, `ActiveAt::Top`,
//!   EX10-017 idiom): scope to "any of YOUR Digimon" via `Event::Suspended.owner == controller`, then
//!   "if you have 1 or fewer Tamers" (battle-area non-facedown Tamer tops), then the OPTIONAL free
//!   play of 1 [Shoto Kazama] (EX11-062) from HAND — `common::play_one_card_from_zones_gated` (its own
//!   labeled gate/pick). `once_per_turn: true`.
//! - inherited `[Your Turn][Once Per Turn]` `When::WhenBattleWinDetermined` (`ActiveAt::Inherited`,
//!   BT3-050 idiom): surviving-winner only; the `[Your Turn]` gate → `Op::GainMemory(+1)`.

use crate::card_query::catalog::ex11_028 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex11_028::PLAY_GATE;
use crate::decision::prompt::catalog::ex11_028::SUSPEND_GATE;
use crate::decision::prompt::catalog::ex11_028::SUSPEND_PICK;

/// The controller's non-facedown battle-area Tamer count ("if you have 1 or fewer Tamers").
fn own_tamer_count(ctx: &Ctx) -> usize {
    ctx.game
        .battle(ctx.controller)
        .filter(|i| top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| d.is_tamer()))
        .count()
}

/// "1 [Shoto Kazama]" — a card named Shoto Kazama (alias-aware via printed name).
fn is_shoto_kazama(d: LiveCard<'_>) -> bool {
    query::NAME_EXACT_1.matches(&d)
}

/// `[On Play]`/`[When Digivolving]`: you may suspend 1 Digimon (either side).
fn may_suspend(ctx: &ActivationCtx) -> RunResult {
    let cands = ctx.all_digimons(Filter::any_digimon().suspended(false));
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&SUSPEND_GATE, |ctx| {
        let Some(target) =
            ctx.pick_digimon_prompt(Filter::any_digimon().suspended(false), false, &SUSPEND_PICK)?
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::Suspend { iid: target }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// `[All Turns][Once Per Turn]`: when any of YOUR Digimon suspend, if ≤1 Tamer, you may free-play 1
/// [Shoto Kazama] from hand.
fn on_own_suspend_play_shoto(ctx: &ActivationCtx) -> RunResult {
    let Event::Suspended { members } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if !members
        .iter()
        .any(|m| m.owner == ctx.controller && m.facts.is_digimon)
    {
        return Ok(Outcome::Nothing);
    }
    if own_tamer_count(ctx) > 1 {
        return Ok(Outcome::Nothing); // "if you have 1 or fewer Tamers"
    }
    play_one_card_from_zones_gated(ctx, &[Zone::Hand], is_shoto_kazama, &PLAY_GATE)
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
    number: "EX11-028",
    name: "ゲイルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::BIRD_DRAGON, crate::TypeTrait::LIBERATOR],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] You may suspend 1 Digimon.",
                "【登場時】【進化時】デジモン1体をレストできる。",
                "【登場時】【進化時】可使1隻數碼寶貝休息。",
                "【登场时】【进化时】可以将1只数码宝贝转换为休息状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[3],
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
            id: "main-2",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When any of your Digimon suspend, if you have 1 or fewer Tamers, you may play 1 [Shoto Kazama] from your hand without paying the cost.",
                "【お互いのターン】[ターンに1回]自分のデジモンがレストしたとき、自分のテイマーが1体以下なら、自分の手札から、「風真照人」1枚をコストを支払わずに登場できる。",
                "【雙方回合】［每回合1次］我方數碼寶貝休息時，若我方馴獸師在1隻以下，從我方手牌中，1張「風真照人」不需耗費消耗值即可登場。",
                "【双方的回合】[每回合1次]当我方的数码宝贝转换为休息状态时，若我方场上存在的驯兽师不多于1张，则可以从我方的手牌中，不支付费用登场1张“风真照人”。",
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
                run: |ctx| may_suspend(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| may_suspend(ctx),
            },
        ),
        Effect::new(
            When::WhenSuspended,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_own_suspend_play_shoto(ctx),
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

    // EX11-062 [Shoto Kazama] stand-in Tamer (the free-play target).
    static SHOTO: CardDef = CardDef {
        number: "T-SHOTO",
        name: "風真照人",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static MYDIGI: CardDef = CardDef {
        number: "T-MY",
        name: "Mymon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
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
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 40;
        g
    }

    // A Green Lv.3 body — the printed digivolve line's source.
    static SRC3: CardDef = CardDef {
        number: "T-SRC3",
        name: "Src3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    // [When Digivolving] (effect index 1): the same "you may suspend 1 Digimon" body off the
    // digivolve registration. The suspend lands on the OPPONENT, so effect[2]'s owner scope keeps
    // it silent.
    #[test]
    fn when_digivolving_may_suspend_opponent() {
        let reg = Registry::new(vec![&CARD, &OPP, &SRC3]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-SRC3"], false));
        g.players[0].hand = vec!["EX11-028".into()];
        g.players[0].deck = vec!["T-SRC3".into(); 3]; // §8-1-3 digivolve draw
        g.players[1].battle.push(inst(10, &["T-OPP"], false));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[
                Answer::Optional(Some(Box::new(Answer::Iids(vec![10])))), // the opponent's Digimon
            ],
        );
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
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("EX11-028"),
            "Galemon sits on its source"
        );
        assert_eq!(c.memory, 6 - 2, "the Green Lv.3 line cost 2");
    }

    // [On Play]: suspend the opponent's Digimon → THEN the [All Turns] box fires (owner is the
    // opponent, so it does NOT play Shoto). Verifies the [On Play] suspend + owner-scope gate.
    #[test]
    fn on_play_may_suspend_opponent() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = base();
        g.players[0].hand = vec!["EX11-028".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"], false));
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
            "opponent's Digimon suspended"
        );
    }

    // [All Turns]: suspending YOUR OWN Digimon (via the [On Play]) with ≤1 Tamer → free-play Shoto.
    #[test]
    fn own_suspend_plays_shoto_free() {
        let reg = Registry::new(vec![&CARD, &SHOTO, &MYDIGI]);
        let mut g = base();
        g.players[0].hand = vec!["EX11-028".into(), "T-SHOTO".into()];
        g.players[0].battle.push(inst(2, &["T-MY"], false)); // your own unsuspended Digimon
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                // Suspend gate + Shoto play gate are both YesNo → yes; suspend target = own iid 2.
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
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
                .any(|i| i.stack_top().map(String::as_str) == Some("T-SHOTO")),
            "Shoto Kazama was played for free from hand after your Digimon suspended"
        );
    }

    // Inherited [Your Turn][OPT]: winning a battle gains 1 memory.
    #[test]
    fn inherited_win_gains_memory() {
        let reg = Registry::new(vec![&CARD, &TOP, &WEAK]);
        let mut g = base();
        g.memory = 3;
        g.players[0]
            .battle
            .push(inst(1, &["EX11-028", "T-TOP"], false));
        g.players[1].battle.push(inst(10, &["T-WEAK"], true));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "target deleted"
        );
        assert_eq!(c.memory, 4, "+1 memory from the battle win");
    }

    // Regression (Q5828): "wins a battle" fires at the WIN DETERMINATION — a win over a
    // SECURITY Digimon also triggers (+1 memory). Revert the box to `When::WhenWinningBattle` →
    // no trigger on the security battle → this fails.
    #[test]
    fn inherited_win_fires_on_security_digimon_battle() {
        let reg = Registry::new(vec![&CARD, &TOP, &WEAK]);
        let mut g = base();
        g.memory = 3;
        let mut atk = inst(1, &["EX11-028", "T-TOP"], false);
        atk.entered_turn = 0;
        g.players[0].battle.push(atk);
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
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(
            e.committed().memory,
            4,
            "+1 memory from the Security-Digimon battle win (Q5828)"
        );
    }
}
