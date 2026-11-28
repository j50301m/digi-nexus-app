//! BT22-047 Kuwagamon（クワガーモン） — Digimon / Green / Lv.4 / DP 6000 / play 6 / Champion / Virus / [Insectoid][CS].
//! Digivolve: Green Lv.3: Cost 2. [Special Digivolution Condition] [Digivolve] Lv.3 w/[CS] trait: Cost 2.
//! [Effect]
//!   [On Play] [When Digivolving] Suspend 1 of your opponent's Digimon. Then, if this Digimon's stack
//!     has 2 or more same-level cards, 1 of your opponent's Digimon can't unsuspend until their turn
//!     ends.
//! [Inherited] [All Turns] [Once Per Turn] When this Digimon deletes your opponent's Digimon in
//!   battle, gain 1 memory.
//! [Security] (none)
//! Q&A: Q4898 "2 or more same-level cards" = 2+ stacked cards sharing a level (top + digivolution
//!   cards, §counted together). Q4899 — the "can't unsuspend" target may DIFFER from the suspended one
//!   (two independent picks). Q4900 — the inherited box does NOT fire if this Digimon and the opponent
//!   Digimon are deleted at the SAME timing.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt22_047::LOCK_PICK;
use crate::decision::prompt::catalog::bt22_047::SUSPEND_PICK;

/// Q4898: does this instance's stack contain 2+ cards that share a level (top + digivolution cards)?
fn stack_has_two_same_level(ctx: &Ctx, iid: Iid) -> bool {
    stack_has_same_level_pair(ctx.game, ctx.registry, iid)
}

/// `[On Play]/[When Digivolving]`: suspend 1 opponent Digimon; then (if 2+ same-level stack cards) lock
/// 1 opponent Digimon out of unsuspending until their turn ends.
fn on_play(ctx: &Ctx) -> RunResult {
    let mut ops: Vec<Op> = Vec::new();
    if let Some(target) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &SUSPEND_PICK)?
    {
        ops.push(Op::Suspend { iid: target });
    }
    if ops.is_empty() {
        lock_opponent(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, |ctx, _| lock_opponent(ctx)))
    }
}

fn lock_opponent(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    let has_pair = ctx
        .self_iid
        .clone()
        .clone()
        .is_some_and(|m| stack_has_two_same_level(ctx, m));
    if has_pair
        && let Some(lock) =
            ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &LOCK_PICK)?
    {
        ops.push(Op::Restrict {
            iid: lock,
            restriction: Restriction::Unsuspend,
            duration: until_their_turn_end(ctx),
        });
    }
    Ok(Outcome::Sequence(ops))
}

/// inherited `[All Turns][OPT]` `When::WhenWinningBattle`: gain 1 memory.
fn inherited_win_gain_memory(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT22-047",
    name: "クワガーモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(6),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(3),
            cost: 2,
            traits: &["CS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::INSECTOID, crate::TypeTrait::CS],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When this Digimon deletes your opponent's Digimon in battle, gain 1 memory.",
                "【お互いのターン】[ターンに1回]このデジモンがバトルで相手のデジモンを消滅させたとき、メモリー+1。",
                "【雙方回合】［每回合1次］此數碼寶貝在對戰中消滅對方的數碼寶貝時，記憶體+1。",
                "【双方的回合】[每回合1次]当此数码宝贝通过战斗消灭对方的数码宝贝时，内存值+1。",
            ),
        },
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
                "[On Play] [When Digivolving] Suspend 1 of your opponent's Digimon. Then, if this Digimon's stack has 2 or more same-level cards, 1 of your opponent's Digimon can't unsuspend until their turn ends.",
                "【登場時】【進化時】相手のデジモン1体をレストさせる。その後、このデジモンにLv.の同じカードが2枚以上重ねられているなら、相手のターン終了まで、相手のデジモン1体はアクティブにならない。",
                "【登場時】【進化時】使對方1隻數碼寶貝休息。之後，若疊放在此數碼寶貝、相同Lv.的卡片有2張以上，在對方回合結束前，對方1隻數碼寶貝無法為活動狀態。",
                "【登场时】【进化时】将对方的1只数码宝贝转换为休息状态。此后，若此数码宝贝中重叠有2张或更多Lv.数值相同的卡牌，则直到对方的回合结束为止，对方的1只数码宝贝无法转换为活跃状态。",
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
                run: |ctx| on_play(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play(ctx),
            },
        ),
        Effect::new(
            When::WhenWinningBattle,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_win_gain_memory(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC3: CardDef = CardDef {
        number: "T-SRC3",
        name: "Source3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3), // the Lv.3 digivolve source
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::CS],
        ..CardDef::EMPTY
    };
    static BURIED4: CardDef = CardDef {
        number: "T-B4",
        name: "Buried4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4), // a Lv.4 digivolution card → after Kuwagamon (Lv.4) stacks = same-level pair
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
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [When Digivolving]: digivolve Kuwagamon (Lv.4) onto a Lv.3 source that already has a Lv.4
    // digivolution card → the resulting stack has two Lv.4 cards (a same-level pair) → suspend one
    // opponent Digimon AND lock a DIFFERENT one from unsuspending.
    #[test]
    fn suspend_then_lock_on_same_level_pair() {
        let reg = Registry::new(vec![&CARD, &SRC3, &BURIED4, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0]
            .battle
            .push(inst(1, &["T-B4", "T-SRC3"], false)); // Lv.4 dvc + Lv.3 top source
        g.players[0].hand = vec!["BT22-047".into()];
        g.players[0].deck = vec!["T-OPP".into(); 3]; // §8-1-3 draw
        g.players[1].battle.push(inst(20, &["T-OPP"], false));
        g.players[1].battle.push(inst(21, &["T-OPP"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut picks = [20, 21].into_iter();
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseMode { labels, .. } => {
                    assert_eq!(
                        e.decision().unwrap().prompt.intent,
                        PickIntent::DigivolveCost
                    );
                    assert_eq!(labels.len(), 2);
                    e.answer_choice(Answer::Number(0))
                }
                DecisionKind::ChooseDigimon { .. } => {
                    if e.decision().unwrap().prompt.label.as_ref() == Some(&LOCK_PICK) {
                        assert!(
                            e.game().players[1]
                                .battle
                                .iter()
                                .find(|i| i.iid == 20)
                                .unwrap()
                                .suspended
                        );
                        e = Engine::restore(e.snapshot(), &reg);
                    }
                    e.answer_choice(Answer::Iids(vec![picks.next().expect("two picks")]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 20)
                .unwrap()
                .suspended,
            "opp suspended"
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 21)
                .unwrap()
                .buffs()
                .iter()
                .any(|b| matches!(b.kind, BuffKind::Restrict(Restriction::Unsuspend))),
            "the other opponent Digimon was locked from unsuspending"
        );
    }

    // [On Play] (effect index 0): playing Kuwagamon suspends 1 opponent Digimon (no same-level
    // pair on a bare stack — no lock clause).
    #[test]
    fn on_play_suspends_opponent() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 6;
        g.next_iid = 40;
        g.players[0].hand = vec!["BT22-047".into()];
        g.players[1].battle.push(inst(20, &["T-OPP"], false));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Iids(vec![20])],
        );
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 20)
                .unwrap()
                .suspended
        );
    }

    static TOP_CARD: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    static WEAK_FOE: CardDef = CardDef {
        number: "T-WF",
        name: "Weakfoemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    // Inherited [All Turns][Once Per Turn] (effect index 2): deleting an opponent Digimon in
    // battle gains 1 memory.
    #[test]
    fn inherited_win_gains_memory() {
        let reg = Registry::new(vec![&CARD, &TOP_CARD, &WEAK_FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 0;
        g.next_iid = 60;
        g.players[0]
            .battle
            .push(inst(1, &["BT22-047", "T-TOP"], false)); // buried under a strong top card
        g.players[1].battle.push(inst(20, &["T-WF"], true)); // suspended weak defender — attackable
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(20),
            },
            &[],
        );
        let c = e.committed();
        assert!(!c.players[1].battle.iter().any(|i| i.iid == 20));
        assert_eq!(crate::memory_from(c, 0), 1, "gained 1 memory on the win");
    }

    // No same-level pair (Lv.3 source under Lv.4 Kuwagamon): only the suspend clause fires.
    #[test]
    fn suspend_only_without_pair() {
        let reg = Registry::new(vec![&CARD, &SRC3, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-SRC3"], false)); // Lv.3 only
        g.players[0].hand = vec!["BT22-047".into()];
        g.players[0].deck = vec!["T-OPP".into(); 3];
        g.players[1].battle.push(inst(20, &["T-OPP"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseMode { labels, .. } => {
                    assert_eq!(
                        e.decision().unwrap().prompt.intent,
                        PickIntent::DigivolveCost
                    );
                    assert_eq!(labels.len(), 2);
                    e.answer_choice(Answer::Number(0))
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![20])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 20)
                .unwrap()
                .suspended
        );
        assert!(
            !c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 20)
                .unwrap()
                .buffs()
                .iter()
                .any(|b| matches!(b.kind, BuffKind::Restrict(Restriction::Unsuspend))),
            "no same-level pair → no unsuspend lock"
        );
    }

    #[test]
    fn data_lines() {
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["CS"] && r.cost == 2)
        );
    }
}
