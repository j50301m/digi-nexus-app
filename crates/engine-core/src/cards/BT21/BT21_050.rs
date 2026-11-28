//! BT21-050 Cherrymon（ジュレイモン） — Digimon / Green / Lv.5 / DP 7000 / play 7 / Ultimate / Virus / [Vegetation]·[WG].
//! Digivolve: Green Lv.4: Cost 3.
//! [Effect]
//!   [Special Digivolution Condition] [Digivolve] Lv.4 w/[WG] trait: Cost 3
//!   [On Play] [When Digivolving] You may suspend 1 Digimon.
//!   [Opponent's Turn] [Once Per Turn] When one of your opponent's Digimon attacks, if this Digimon is
//!     suspended, you may change the attack target to 1 of your Digimon with the [WG] trait.
//! [Inherited] [All Turns] [Once Per Turn] When any of your [WG] trait Digimon are played, you may
//!   suspend 1 of your opponent's Digimon.
//! [Security] (none)
//! Q&A: Q4555 — the [Opponent's Turn] box can react when this Digimon switches from unsuspended to
//!      suspended. Q4556 — the [On Play][When Digivolving] may suspend EITHER side's Digimon.
//!
//! - digivolve: the printed Green Lv.4 cost-3 line PLUS the special `[Digivolve] Lv.4 w/[WG] trait:
//!   Cost 3` line.
//!
//! - effect[0]/[1] `[On Play]`+`[When Digivolving]`: "you may suspend 1 Digimon" (Q4556 either side).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt21_050::REACT_SUSPEND_GATE;
use crate::decision::prompt::catalog::bt21_050::REACT_SUSPEND_PICK;
use crate::decision::prompt::catalog::bt21_050::SUSPEND_GATE;
use crate::decision::prompt::catalog::bt21_050::SUSPEND_PICK;
use crate::decision::prompt::catalog::bt21_050::SWITCH_GATE;
use crate::decision::prompt::catalog::bt21_050::SWITCH_PICK;

fn wg(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::bt21_050::TRAIT_EXACT_1.matches(&d)
}

/// Whether the carrier `me` is on the field AND suspended.
fn self_suspended(ctx: &Ctx) -> bool {
    ctx.self_iid
        .clone()
        .and_then(|me| ctx.game.instance(&me))
        .is_some_and(|i| i.suspended())
}

fn on_play_or_digivolving(ctx: &ActivationCtx) -> RunResult {
    let cands = ctx.all_digimons(Filter::any_digimon().suspended(false));
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&SUSPEND_GATE, |ctx| {
        let Some(iid) = ctx
            .pick_from_iids_prompt(cands, 1, 1, &SUSPEND_PICK)?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::Suspend { iid }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

fn on_opponent_attacks(ctx: &ActivationCtx) -> RunResult {
    if ctx.game.turn() == ctx.controller {
        return Ok(Outcome::Nothing); // [Opponent's Turn]
    }
    let Event::Attacking { .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !self_suspended(ctx) {
        return Ok(Outcome::Nothing); // "if this Digimon is suspended"
    }
    let cands: Vec<Iid> = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|iid| top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| wg(&d)))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&SWITCH_GATE, |ctx| {
        let Some(iid) = ctx
            .pick_from_iids_prompt(cands, 1, 1, &SWITCH_PICK)?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::SwitchAttackTarget {
            target: AttackTarget::Digimon(iid),
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

fn inherited_on_wg_played_trigger(ctx: &Ctx) -> bool {
    ctx.event.digimon_plays().any(|play| {
        let &CardPlayFacts {
            ref iid, player, ..
        } = play.receipt();
        // "any of YOUR [WG] trait Digimon are played".
        if player != ctx.controller
            || !top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| wg(&d))
        {
            return false;
        }
        true
    })
}

fn inherited_on_wg_played(ctx: &ActivationCtx) -> RunResult {
    let cands = ctx.all_digimons(Filter::opponent_digimon().suspended(false));
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&REACT_SUSPEND_GATE, |ctx| {
        let Some(t) = ctx
            .pick_from_iids_prompt(cands, 1, 1, &REACT_SUSPEND_PICK)?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::Suspend { iid: t }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT21-050",
    name: "ジュレイモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] Lv.4 w/[WG] trait: Cost 3.
        DigivolveReq {
            level: Some(4),
            traits: &["WG"],
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::VEGETATION, crate::TypeTrait::WG],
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
                "[On Play] [When Digivolving] You may suspend 1 Digimon.",
                "【登場時】【進化時】デジモン1体をレストできる。",
                "【登場時】【進化時】1隻數碼寶貝可以休息。",
                "【登场时】【进化时】可以将1只数码宝贝转换为休息状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Opponent's Turn] [Once Per Turn]",
                "【相手のターン】[ターンに1回]",
                "【對方回合】［每回合1次］",
                "【对方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Opponent's Turn] [Once Per Turn] When one of your opponent's Digimon attacks, if this Digimon is suspended, you may change the attack target to 1 of your Digimon with the [WG] trait.",
                "【相手のターン】[ターンに1回]相手のデジモンがアタックしたとき、このデジモンがレスト状態なら、アタックの対象を特徴に「WG」を持つ自分のデジモン1体に変更できる。",
                "【對方回合】［每回合1次］對方的數碼寶貝攻擊時，若此數碼寶貝為休息狀態，可將攻擊對象變更為我方1隻擁有「WG」特徵的數碼寶貝。",
                "【对方的回合】[每回合1次]当对方的数码宝贝进行攻击时，若此数码宝贝处于休息状态，则可以将攻击对象变更为我方1只拥有“WG”特征的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[3],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When any of your [WG] trait Digimon are played, you may suspend 1 of your opponent's Digimon.",
                "【お互いのターン】[ターンに1回]特徴に「WG」を持つ自分のデジモンが登場したとき、相手のデジモン1体をレストできる。",
                "【雙方回合】［每回合1次］我方擁有「WG」特徵的數碼寶貝登場時，對方1隻數碼寶貝可以休息。",
                "【双方的回合】[每回合1次]当我方拥有“WG”特征的数码宝贝登场时，可以将对方的1只数码宝贝转换为休息状态。",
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
            When::WhenOpponentAttacks,
            EffectBox {
                turn: TurnScope::OpponentTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1, // [Once Per Turn]
                condition: None,
                run: |ctx| on_opponent_attacks(ctx),
            },
        ),
        Effect::new(
            When::WhenPlayed,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1, // [Once Per Turn]
                condition: Some(EffectCondition::AtTrigger(inherited_on_wg_played_trigger)),
                run: |ctx| inherited_on_wg_played(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static WG4: CardDef = CardDef {
        number: "T-WG4",
        name: "WGmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::WG],
        ..CardDef::EMPTY
    };
    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Attackmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // [On Play]: you may suspend 1 Digimon (either side, Q4556).
    #[test]
    fn on_play_may_suspend_a_digimon() {
        let reg = Registry::new(vec![&CARD, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 7;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT21-050".into()];
        g.players[1].battle.push(inst(10, &["T-ATK"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .is_some_and(|i| i.suspended),
            "the opponent Digimon was suspended on play"
        );
    }

    // [When Digivolving]: you may suspend 1 Digimon (separate effect slot from [On Play]'s identical
    // body).
    #[test]
    fn when_digivolving_may_suspend_a_digimon() {
        static SRC4: CardDef = CardDef {
            number: "T-S4",
            name: "Src4mon",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SRC4, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-S4"], false));
        g.players[0].hand = vec!["BT21-050".into()];
        g.players[0].deck = vec!["T-S4".into()]; // §8-1-3 digivolve draw
        g.players[1].battle.push(inst(10, &["T-ATK"], false));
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
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .is_some_and(|i| i.suspended),
            "the opponent Digimon was suspended on digivolve"
        );
    }

    // [Opponent's Turn]: when an opponent Digimon attacks the player and Cherrymon is suspended, switch
    // the attack to a [WG] Digimon (here Cherrymon itself, which is [WG]).
    #[test]
    fn switches_attack_to_wg_when_suspended() {
        let reg = Registry::new(vec![&CARD, &WG4, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's (p1's) turn
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.next_iid = 40;
        // p0's Cherrymon (suspended, [WG]) as a valid switch target.
        let mut cherry = inst(1, &["BT21-050"], true);
        cherry.entered_turn = 0;
        g.players[0].battle.push(cherry);
        // p1 attacks the player.
        let mut atk = inst(10, &["T-ATK"], false);
        atk.entered_turn = 1;
        g.players[1].battle.push(atk);
        g.players[1].security = vec!["T-WG4".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Player,
        });
        let mut switched = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    switched = true;
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert!(
            switched,
            "the switch-target pick offered the [WG] Cherrymon"
        );
        // The attack was redirected to a battle vs Cherrymon (7000 ≥ 9000? no — Cherrymon is deleted),
        // so the player's security was NOT checked.
        let c = e.committed();
        assert_eq!(
            c.players[1].security.len(),
            1,
            "no security check (attack redirected to a Digimon)"
        );
    }

    // inherited [All Turns]: when YOUR [WG] Digimon is played, you may suspend 1 opponent Digimon.
    #[test]
    fn inherited_suspends_opponent_on_wg_played() {
        let reg = Registry::new(vec![&CARD, &WG4, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 40;
        // Cherrymon buried (its inherited box live) under a [WG] top.
        g.players[0]
            .battle
            .push(inst(1, &["BT21-050", "T-WG4"], false));
        g.players[0].hand = vec!["T-WG4".into()]; // a [WG] Digimon to play
        g.players[1].battle.push(inst(11, &["T-ATK"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&11) => {
                    e.answer_choice(Answer::Iids(vec![11]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(
            e.committed().players[1]
                .battle
                .iter()
                .find(|i| i.iid == 11)
                .is_some_and(|i| i.suspended),
            "playing your [WG] Digimon let Cherrymon's inherited box suspend an opponent"
        );
    }
}
