//! EX1-037 Kuwagamon（クワガーモン） — Digimon / Green / Lv.4 / DP 5000 / play 5 / Champion / Virus / [Insectoid].
//! Digivolve: Green Lv.3: Cost 2.
//! [Effect]
//!   [Start of Your Turn] Suspend 1 of your opponent's Digimon with 3000 DP or less.
//! [Inherited]
//!   [Your Turn] When this Digimon deletes one of your opponent's Digimon in battle and survives, 1
//!     of your opponent's suspended Digimon doesn't unsuspend during their next unsuspend phase.
//! [Security] (none)
//!
//! - effect[0] `[Start of Your Turn]` (`When::StartOf(Phase::Unsuspend)`, §6-2-1-1 — the turn
//!   player's unsuspend phase is the "start of your turn"): gated to the controller's own turn, pick
//!   1 opponent Digimon with EFFECTIVE DP ≤ 3000 (`Filter::opponent_digimon().max_dp(3000)`) and
//!   suspend it (`Op::Suspend`). No eligible target ⇒ nothing.
//! - inherited `[Your Turn]` (`When::WhenWinningBattle`, self on the surviving battle winner — the
//!   ST4-11 idiom): gated to the controller's own turn (a blocker win on the opponent's turn does
//!   NOT trigger), pick 1 of the opponent's SUSPENDED Digimon
//!   (`Filter::opponent_digimon().suspended(true)`) → `Op::SkipNextUnsuspend` (consumed in that
//!   owner's next unsuspend sweep, §6-2-1). No suspended opponent Digimon ⇒ nothing.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex1_037::SKIP_PICK;
use crate::decision::prompt::catalog::ex1_037::SUSPEND_PICK;

fn start_of_turn_suspend(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Start of YOUR Turn]
    }
    let Some(target) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().max_dp(3000),
        false,
        &SUSPEND_PICK,
    )?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Suspend { iid: target }]))
}

fn inherited_on_win_skip_unsuspend(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Some(target) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().suspended(true),
        false,
        &SKIP_PICK,
    )?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::SkipNextUnsuspend {
        iid: target,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX1-037",
    name: "クワガーモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::INSECTOID],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Turn]",
                "【自分のターン開始時】",
                "【我方回合開始時】",
                "【我方的回合开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Turn] Suspend 1 of your opponent's Digimon with 3000 DP or less.",
                "【自分のターン開始時】DP3000以下の相手のデジモン1体をレストさせる。",
                "【我方回合開始時】使對方1隻DP值3000以下的數碼寶貝休息。",
                "【我方的回合开始时】将对方1只DP不高于3000的数码宝贝转换为休息状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When this Digimon deletes one of your opponent's Digimon in battle and survives, 1 of your opponent's suspended Digimon doesn't unsuspend during their next unsuspend phase.",
                "【自分のターン】このデジモンがバトルで相手のデジモンだけを消滅させたとき、レスト状態の相手のデジモン1体は、次の相手のアクティブフェイズではアクティブにならない。",
                "【我方回合】此數碼寶貝在對戰中只消滅對方的數碼寶貝時，對方1隻休息狀態的數碼寶貝，在對方下一個活動階段無法為活動狀態。",
                "【我方的回合】当此数码宝贝通过战斗仅有对方的数码宝贝被消灭时，对方1只处于休息状态的数码宝贝在下个对方的激活阶段中无法转换为活跃状态。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::StartOf(Phase::Unsuspend),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| start_of_turn_suspend(ctx),
            },
        ),
        Effect::new(
            When::WhenWinningBattle,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| inherited_on_win_skip_unsuspend(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BASE: CardDef = CardDef {
        number: "T-G3",
        name: "Green3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static SMALL: CardDef = CardDef {
        number: "T-SMALL",
        name: "Smallmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000), // ≤3000 ⇒ targetable
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static BIG: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000), // >3000 ⇒ not targetable
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A 12000 top over a buried Kuwagamon (so its inherited battle-win box is live and it wins).
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static SECOPT: CardDef = CardDef {
        number: "T-OPT",
        name: "Optmon",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [Start of Your Turn]: at the unsuspend phase, suspend a ≤3000 opponent Digimon (only the
    // 3000 one is eligible ⇒ forced).
    #[test]
    fn start_of_turn_suspends_small_opponent() {
        let reg = Registry::new(vec![&CARD, &BASE, &SMALL, &BIG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Unsuspend; // [Start of Your Turn] fires at the start of Unsuspend
        g.turn_count = 3;
        g.next_iid = 30;
        g.players[0].battle.push(stack_of(1, &["EX1-037"], false));
        g.players[1].battle.push(stack_of(10, &["T-SMALL"], false)); // 3000 ⇒ targetable
        g.players[1].battle.push(stack_of(11, &["T-BIG"], false)); // 5000 ⇒ not
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .unwrap()
                .suspended
        );
        assert!(
            !c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 11)
                .unwrap()
                .suspended
        );
    }

    // Inherited [Your Turn]: winning a battle marks a chosen suspended opponent Digimon to skip its
    // next unsuspend.
    #[test]
    fn inherited_win_skips_opponent_unsuspend() {
        let reg = Registry::new(vec![&CARD, &TOP, &SMALL, &BIG, &SECOPT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        // p0 attacker: a 12000 top over buried Kuwagamon; attacks the suspended 3000 target.
        g.players[0]
            .battle
            .push(stack_of(1, &["EX1-037", "T-TOP"], false));
        g.players[1].battle.push(stack_of(10, &["T-SMALL"], true)); // deleted in battle
        g.players[1].battle.push(stack_of(11, &["T-BIG"], true)); // another suspended opp Digimon
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![11])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "battle target deleted"
        );
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "winner survives"
        );
        let marked = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 11)
            .expect("still on field");
        assert!(
            marked
                .buffs()
                .iter()
                .any(|b| matches!(b.kind, BuffKind::SkipUnsuspend)),
            "the chosen suspended opponent Digimon is marked to skip its next unsuspend"
        );
    }
}
