//! BT15-043 Tentomon（テントモン） — Digimon / Green / Lv.3 / DP 1000 / play 3 / digivolve Green 0 from Lv.2
//!   / Rookie / Vaccine
//! Traits: Insectoid
//! [Effect]
//!   [Start of Your Main Phase] By suspending 1 Digimon, 1 of your Digimon with the [Insectoid]
//!     trait gets +3000 DP until the end of your opponent's turn.
//! [Inherited Effect]
//!   [All Turns] [Once Per Turn] When this Digimon deletes an opponent's Digimon in battle, gain 1
//!     memory.
//! [Security] (none)
//!
//! - effect[0] `[Start of Your Main Phase]` (§15-7 cost-then-benefit): the cost is "suspend 1
//!   Digimon" — UNqualified, so ANY field Digimon of EITHER side (an unsuspended one, §1-3-3). If no
//!   unsuspended Digimon exists the cost is unpayable → skip. The benefit: 1 of YOUR [Insectoid]
//!   Digimon gets +3000 DP until the end of the opponent's turn (`until_their_turn_end` → the
//!   `ThisTurn`/`UntilNextTurn` form by which turn fired). The By cost may be declined;
//!   but if no [Insectoid] benefit target exists the buff just has nothing to land on (skip benefit).
//! - inherited `[All Turns][Once Per Turn]` battle-deletion memory: `When::WhenWinningBattle`
//!   (self-trigger on the surviving battle winner, the BT10-028 idiom — winning a battle = "this
//!   Digimon deletes an opponent's Digimon in battle") → +1 memory, keyed per-effect OPT.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt15_043::BUFF_PICK;
use crate::decision::prompt::catalog::bt15_043::SUSPEND_COST;

/// Inherited `[All Turns][Once Per Turn]`: this Digimon won a battle (deleted the opponent's
/// battling Digimon) → +1 memory to the controller. `When::WhenWinningBattle` already self-scopes to
/// the surviving winner, so no extra gate is needed.
fn inherited_battle_win_memory(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

static START_OF_MAIN_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Required,
    payment: CostPlan::One(CostPart::SuspendField {
        may_decline: true,
        candidates: |ctx| ctx.all_digimons(Filter::any_digimon()),
        prompt: &SUSPEND_COST,
    }),
    benefit: &EffectStage::Process(|ctx, _input| {
        {
            let mut ops: Vec<Op> = Vec::new();
            // benefit: 1 of YOUR [Insectoid] Digimon gets +3000 DP until the opponent's turn ends.
            if let Some(target) = ctx.pick_digimon_prompt(
                Filter::your_digimon()
                    .with_trait(&crate::card_query::catalog::bt15_043::TRAIT_EXACT_1),
                false,
                &BUFF_PICK,
            )? {
                ops.push(Op::ModifyDp {
                    iid: target,
                    delta: 3000,
                    duration: until_their_turn_end(ctx),
                });
            }
            Ok(ops_or_nothing(ops))
        }
    }),
});

pub static CARD: CardDef = CardDef {
    number: "BT15-043",
    name: "テントモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Vaccine,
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
    traits: &[crate::TypeTrait::INSECTOID],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】［ターンに1回］",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When this Digimon deletes an opponent's Digimon in battle, gain 1 memory.",
                "【お互いのターン】［ターンに1回］このデジモンがバトルで相手のデジモンを消滅させたとき、メモリー+1。",
                "【雙方回合】［每回合1次］此數碼寶貝在對戰中消滅對方的數碼寶貝時，記憶體+1。",
                "【双方的回合】[每回合1次]当此数码宝贝通过战斗消灭对方的数码宝贝时，内存值+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Main Phase]",
                "【自分のメインフェイズ開始時】",
                "【我方主要階段開始時】",
                "【我方的主要阶段开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] By suspending 1 Digimon, 1 of your Digimon with the [Insectoid] trait gets +3000 DP until the end of your opponent's turn.",
                "【自分のメインフェイズ開始時】デジモン1体をレストさせることで、相手のターン終了まで、特徴に「昆虫型」を持つ自分のデジモン1体をDP+3000。",
                "【我方主要階段開始時】使1隻的數碼寶貝休息，並在對方回合結束前，我方1隻擁有「昆蟲型」特徵的數碼寶貝的DP值+3000。",
                "【我方的主要阶段开始时】可将1只数码宝贝转换为休息状态，直到对方的回合结束为止，我方1只拥有“昆虫型”特征的数码宝贝DP+3000。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::StartOf(Phase::Main),
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &START_OF_MAIN_STAGES,
            },
        ),
        // [Inherited][All Turns][Once Per Turn] battle-win → +1 memory.
        Effect::new(
            When::WhenWinningBattle,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_battle_win_memory(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BUG: CardDef = CardDef {
        number: "T-BUG",
        name: "Bugmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::INSECTOID],
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // [Start of Your Main Phase]: suspend a Digimon (cost), then +3000 DP to an [Insectoid] Digimon.
    #[test]
    fn start_of_main_suspends_then_buffs_insectoid() {
        let reg = Registry::new(vec![&CARD, &BUG, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding; // advancing into Main fires StartOf(Main)
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT15-043"], false)); // Tentomon (also [Insectoid])
        g.players[0].battle.push(inst(2, &["T-BUG"], false)); // an [Insectoid] benefit target
        g.players[1].battle.push(inst(10, &["T-FOE"], false)); // a legal suspend-cost target (opp)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let label = e.decision().expect("d").prompt.label.clone();
            r = match label {
                l if l.as_ref() == Some(&SUSPEND_COST) => e.answer_choice(Answer::Iids(vec![10])), // cost
                l if l.as_ref() == Some(&BUFF_PICK) => e.answer_choice(Answer::Iids(vec![2])), // +3000 target
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .unwrap()
                .suspended,
            "the suspend cost was paid (any Digimon)"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 2),
            6000,
            "+3000 DP on the [Insectoid] target"
        );
    }

    // No unsuspended Digimon anywhere ⇒ the cost is unpayable ⇒ the whole effect is skipped.
    #[test]
    fn no_unsuspended_digimon_skips() {
        let reg = Registry::new(vec![&CARD, &BUG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT15-043"], true)); // suspended already
        g.players[0].battle.push(inst(2, &["T-BUG"], true)); // suspended already
        let mut e = Engine::new(g, &reg);
        // No decision: the cost can't be paid → no prompt, just advance to Main.
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 2),
            3000,
            "no buff (effect skipped)"
        );
    }

    static HOST: CardDef = CardDef {
        number: "T-HOST43",
        name: "Hostmon43",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static WEAK: CardDef = CardDef {
        number: "T-WEAK43",
        name: "Weakmon43",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    // Inherited [All Turns][OPT]: winning a battle (deleting the opponent) gains 1 memory. Tentomon
    // must be BURIED under a top card for the inherited box to be live.
    #[test]
    fn inherited_battle_win_gains_memory() {
        let reg = Registry::new(vec![&CARD, &HOST, &WEAK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0]
            .battle
            .push(inst(1, &["BT15-043", "T-HOST43"], false));
        // §11-2-7-1: the attack target must be SUSPENDED.
        g.players[1].battle.push(inst(10, &["T-WEAK43"], true));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the weaker opponent Digimon was deleted"
        );
        assert_eq!(c.memory, 6, "the inherited battle-win box gained 1 memory");
    }
    #[test]
    fn may_decline_the_suspend_cost_with_a_benefit_available() {
        let reg = Registry::new(vec![&CARD, &BUG, &FOE]);
        let mut g = Game::new();
        g.phase = Phase::Breeding;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &[CARD.number], false));
        g.players[0].battle.push(inst(2, &[BUG.number], false));
        g.players[1].battle.push(inst(10, &[FOE.number], false));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::AwaitDecision);
        assert!(matches!(
            e.decision().unwrap().kind,
            DecisionKind::ChooseDigimon { min: 0, max: 1, .. }
        ));
        assert_eq!(e.answer_choice(Answer::Iids(vec![])), StepResult::Idle);
        assert!(
            e.committed()
                .players
                .iter()
                .all(|p| p.battle.iter().all(|i| !i.suspended))
        );
        assert_eq!(crate::effective_dp(e.committed(), &reg, 2), 3000);
    }
}
