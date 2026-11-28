//! BT1-089 Mimi Tachikawa（太刀川ミミ） — Green Tamer, play cost 4.
//! Effect: [Start of Your Turn] If you have 2 or less memory, set your memory to 3.
//!         [Main] If you have a level 5 or higher green Digimon in play, you can suspend this
//!         Tamer to hatch 1 Digi-Egg card to an empty space in your breeding area, or move 1
//!         level 3 or higher Digimon from your breeding area to your battle area.
//! Inherited: (none)
//! Security: [Security] Play this card without paying its memory cost.
//!
//! References: §6-4.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt1_089::MODE_HATCH;
use crate::decision::prompt::catalog::bt1_089::MODE_MOVE;
use crate::decision::prompt::catalog::bt1_089::MODE_PROMPT;
use crate::decision::prompt::catalog::bt1_089::SUSPEND_GATE;

fn start_of_turn(ctx: &Ctx) -> RunResult {
    if ctx.memory_for(ctx.controller) > 2 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::SetMemory {
        player: ctx.controller,
        value: 3,
    }]))
}

/// (may hatch a new Digi-Egg, may move the breeding Digimon out).
fn breeding_options(ctx: &Ctx) -> (bool, bool) {
    let p = ctx.controller;
    let can_hatch = ctx.game.breeding(p).next().is_none() && ctx.game.egg_deck_len(p) > 0;
    let can_move = ctx.game.breeding(p).any(|i| {
        field_top_card_def(ctx.game, ctx.registry, i.iid())
            .map_or(CardNumber::ABSENT, |d| d.effective_level())
            .matches(|l| l >= 3)
    });
    (can_hatch, can_move)
}

const MAIN_EFFECT_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx
            .all_digimons(Filter::your_digimon().min_level(5).color(Color::Green))
            .is_empty()
        {
            return false; // "If you have a level 5 or higher green Digimon in play"
        }
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // §15-7-5: only the suspend decides whether to ask — a breeding area that can neither hatch
        // nor release just leaves the half after the cost with nothing to do.
        if is_suspended(ctx.game, &me) || ctx.restricted(&me, Restriction::Suspend) {
            return false;
        }

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&SUSPEND_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            let p = ctx.controller;

            // §15-8-3-7: the breeding area is read after the suspend was paid.
            let (can_hatch, can_move) = breeding_options(ctx);
            if !can_hatch && !can_move {
                return Ok(Outcome::Nothing);
            }
            let action = if can_hatch && can_move {
                match ctx.pick_mode_prompt(&[&MODE_HATCH, &MODE_MOVE], &MODE_PROMPT)? {
                    0 => Op::HatchDigiEgg { player: p },
                    _ => Op::MoveBreedingToBattle { player: p },
                }
            } else if can_hatch {
                Op::HatchDigiEgg { player: p }
            } else {
                Op::MoveBreedingToBattle { player: p }
            };
            Ok(Outcome::Sequence(vec![action]))
        }),
    }),
};

fn security_play(_ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::PlayThisSecurityCard]))
}

pub static CARD: CardDef = CardDef {
    number: "BT1-089",
    name: "太刀川ミミ",
    card_type: CardType::Tamer,
    colors: &[Color::Green],
    play_cost: CardNumber::new(4),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-play",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Play this card without paying its memory cost.",
                "【セキュリティ】このカードをコストを支払わずに登場させる。",
                "【安全區】不需耗費消耗值即可登場。",
                "【安防】不支付费用登场此卡牌。",
            ),
        },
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
                "[Start of Your Turn] If you have 2 or less memory, set your memory to 3.",
                "【自分のターン開始時】メモリーが2以下のとき、3にする。",
                "【我方回合開始時】記憶體在2以下時，會變成3。",
                "【我方的回合开始时】当内存值不多于2时，将内存值变为3。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] If you have a level 5 or higher green Digimon in play, you can suspend this Tamer to hatch 1 Digi-Egg card to an empty space in your breeding area, or move 1 level 3 or higher Digimon from your breeding area to your battle area.",
                "【メイン】緑のLv.5以上の自分のデジモンがいるとき、このテイマーをレストさせることで、空いている自分の育成エリアにデジタマカード1枚を孵化させるか、育成エリアのLv.3以上の自分のデジモン1体をバトルエリアに移動する。",
                "【主要】當場上存在綠色Lv.5以上的我方數碼寶貝時，使此馴獸師休息，並在我方育成區空位孵化1張數碼蛋卡片，或從育成區移動1隻我方Lv.3以上的數碼寶貝到戰鬥區。",
                "【主要】当我方场上存在Lv.5或更高等级的绿色数码宝贝时，可将此驯兽师转换为休息状态，并在我方空闲的养成区中孵化1张数码蛋卡牌，或是将养成区中Lv.3或更高等级的1只数码宝贝移动至战斗区。",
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
                run: |ctx| start_of_turn(ctx),
            },
        ),
        Effect::staged(
            When::Main,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                // §15-8-4-4-1: an activation-type box may only be declared while its cost can be
                // performed — an already-suspended or suspend-locked Tamer cannot pay.
                condition: Some(EffectCondition::AtActivation(|ctx| {
                    ctx.self_iid.clone().is_some_and(|me| {
                        !is_suspended(ctx.game, &me) && !ctx.restricted(&me, Restriction::Suspend)
                    })
                })),
                stages: &MAIN_EFFECT_STAGES,
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_play(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static GREEN5: CardDef = CardDef {
        number: "T-G5",
        name: "Green5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static EGG: CardDef = CardDef {
        number: "T-EGG",
        name: "Eggmon",
        card_type: CardType::DigiEgg,
        colors: &[Color::Green],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static ROOKIE: CardDef = CardDef {
        number: "T-RKE",
        name: "Rookiemon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Main] with an empty breeding area + a Digi-Egg in the egg deck → hatch (forced mode).
    #[test]
    fn main_hatches_into_empty_breeding() {
        let reg = Registry::new(vec![&CARD, &GREEN5, &EGG, &ROOKIE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(inst(1, &["BT1-089"])); // Mimi
        g.players[0].battle.push(inst(2, &["T-G5"])); // Lv.5 green enabler
        g.players[0].egg_deck = vec!["T-EGG".into()];
        // breeding empty → hatch is the only legal mode.
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle);
        let c = e.committed();
        assert!(c.players[0].battle[0].suspended, "Mimi suspended as cost");
        assert_eq!(
            c.players[0].breeding.len(),
            1,
            "Digi-Egg hatched into breeding"
        );
        assert!(c.players[0].egg_deck.is_empty(), "egg deck consumed");
    }

    // [Main] with a Lv.3+ Digimon in breeding (so hatch is illegal) → move it to battle.
    #[test]
    fn main_moves_breeding_digimon_to_battle() {
        let reg = Registry::new(vec![&CARD, &GREEN5, &EGG, &ROOKIE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(inst(1, &["BT1-089"])); // Mimi
        g.players[0].battle.push(inst(2, &["T-G5"])); // Lv.5 green enabler
        g.players[0].breeding.push(inst(3, &["T-RKE"])); // Lv.3 in breeding
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle);
        let c = e.committed();
        assert!(c.players[0].battle[0].suspended, "Mimi suspended as cost");
        assert!(
            c.players[0].breeding.is_empty(),
            "breeding Digimon moved out"
        );
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 3),
            "the Lv.3 Digimon is now in the battle area"
        );
    }

    // §15-7-5 (ruling 99): with an EMPTY egg deck and an EMPTY breeding area neither mode can
    // run, and the suspend is still offered. Saying yes really suspends Mimi, the breeding half
    // is skipped, and no §15-7-2 "not executed" line appears.
    #[test]
    fn the_suspend_gate_is_offered_with_neither_breeding_mode_available() {
        let reg = Registry::new(vec![&CARD, &GREEN5, &EGG, &ROOKIE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(inst(1, &["BT1-089"]));
        g.players[0].battle.push(inst(2, &["T-G5"]));
        // No egg deck (can't hatch) and an empty breeding area (nothing to move).
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision,
            "the suspend cost is payable, so the gate is asked"
        );
        let d = e.decision().expect("the gate");
        assert!(matches!(d.kind, DecisionKind::Optional { .. }));
        assert_eq!(d.prompt.intent, PickIntent::MayActivate);
        assert_eq!(
            e.answer_choice(Answer::Bool(true)),
            StepResult::Idle,
            "no mode pick — neither hatch nor move is available"
        );
        let c = e.committed();
        assert!(c.players[0].battle[0].suspended, "the cost really was paid");
        assert!(c.players[0].breeding.is_empty());
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was executed — no §15-7-2 line"
        );
    }

    // box0 [Start of Your Turn]: p1 passes, opening p0's turn with memory already ≤2 (−3 on the
    // p0 axis) — the box sets it to 3.
    #[test]
    fn start_of_turn_sets_memory_to_3_when_low() {
        // `Action::Pass` (§6-5-1) always forces memory to exactly 3 on the receiving side, which
        // would make this box's own "≤2" gate a no-op — so cross the memory marker NATURALLY
        // instead, by having p1 overspend on a play: memory -4 (p1's side) + cost 6 = +2 (p0's
        // side, ≤2), ending p1's turn with that carried-over value (no forced reset).
        let reg = Registry::new(vec![&CARD, &GREEN5]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = -4;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT1-089"]));
        g.players[1].hand = vec!["T-G5".into()]; // play cost 6
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::PlayFromHand { player: 1, idx: 0 }, &[]);
        let c = e.committed();
        assert_eq!(
            c.turn, 0,
            "memory crossed to p0's side — the turn handed over"
        );
        assert_eq!(crate::memory_from(c, 0), 3, "memory was set to 3");
    }

    // box2 [Security]: revealed off an attack, this Tamer plays itself for free.
    #[test]
    fn security_plays_itself_for_free() {
        let reg = Registry::new(vec![&CARD, &GREEN5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 3;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-G5"]));
        g.players[1].security = vec!["BT1-089".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[],
        );
        let c = e.committed();
        assert!(c.players[1].security.is_empty(), "checked");
        assert!(
            c.players[1].trash.is_empty(),
            "NOT trashed — played instead"
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["BT1-089".to_string()]),
            "Mimi placed herself as a Tamer for free"
        );
    }

    // §15-8-4-4-1: an activation-type box is not declarable while its cost cannot be performed.
    #[test]
    fn main_not_offered_while_suspend_locked() {
        let reg = Registry::new(vec![&CARD, &GREEN5, &EGG, &ROOKIE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        let mut mimi = inst(1, &["BT1-089"]);
        mimi.buffs_mut().push(Buff::rule(
            BuffKind::Restrict(Restriction::Suspend),
            crate::DurationData::ThisTurn,
        ));
        g.players[0].battle.push(mimi);
        g.players[0].battle.push(inst(2, &["T-G5"]));
        g.players[0].egg_deck = vec!["T-EGG".into()];
        let legal = crate::legal_actions(&g, &reg).expect("board query settles");
        assert!(
            !legal
                .iter()
                .any(|a| matches!(a, Action::ActivateMain { iid: 1 })),
            "a suspend-locked Tamer cannot declare the [Main]: {legal:?}"
        );
    }
}
