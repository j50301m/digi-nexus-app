//! BT20-044 Breakdramon（ブレイクドラモン） — Digimon / Green·Red (DUAL) / Lv.6 / DP 12000 / play cost 12 / Mega /
//!   Virus / [Machine Dragon].
//! Digivolve: Green·Red Lv.5: Cost 4.
//! [Special Digivolution Condition] [Digivolve] [Groundramon]/[Wingdramon]: Cost 3.
//! [Effect]
//!   ＜Blocker＞
//!   [On Play] [When Digivolving] Suspend 2 of your opponent's Digimon or Tamers. Then, 1 of your
//!     Digimon may attack.
//!   [All Turns] [Once Per Turn] When any of your Digimon with [Dracomon] or [Examon] in their texts
//!     delete your opponent's Digimon in battle, delete 1 of their suspended Digimon or Tamers.
//! [Inherited]
//!   [All Turns] [Once Per Turn] When any of your Digimon with [Dracomon] or [Examon] in their texts
//!     delete your opponent's Digimon in battle, delete 1 of their suspended Digimon or Tamers.
//! [Security] (none)
//!
//! References: Q4363, Q4364, Q4365, Q4366, Q4367, §14, §14-2-1, §16-5, §4-24.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt20_044::ATTACKER_PICK;
use crate::decision::prompt::catalog::bt20_044::DELETE_PICK;
use crate::decision::prompt::catalog::bt20_044::SUSPEND_PICK;

/// Opponent Digimon OR Tamer field instances.
fn opp_digimon_or_tamer() -> Filter {
    Filter::opponent_digimon().digimon_or_tamer()
}

fn able_attackers(ctx: &Ctx) -> Vec<Iid> {
    ctx.all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|iid| ctx.can_effect_attack(iid, OptionalAttackScope::Any))
        .collect()
}

/// `[On Play]`/`[When Digivolving]`: suspend 2 opponent Digimon/Tamers, then 1 of your Digimon
/// may attack.
fn suspend_two_then_attack(ctx: &Ctx) -> RunResult {
    let mut ops: Vec<Op> = Vec::new();
    // "Suspend 2 of your opponent's Digimon or Tamers" — §15-10-2-1: suspend as many as you can, capped
    // at 2. A mandatory multi-pick of min(2, available) (0 available → no prompt, no op).
    let available = ctx.all_digimons(opp_digimon_or_tamer()).len();
    let n = available.min(2) as u8;
    if n > 0 {
        let batch_targets =
            ctx.pick_digimons_prompt(opp_digimon_or_tamer(), n, n, &SUSPEND_PICK)?;
        ops.extend(
            Simultaneous::Suspend {
                targets: batch_targets,
            }
            .into_ops(),
        );
    }
    if ops.is_empty() {
        may_attack(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, |ctx, _| may_attack(ctx)))
    }
}

fn may_attack(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    let attackers = able_attackers(ctx);
    if !attackers.is_empty()
        && let Some(attacker) = ctx
            .pick_from_iids_prompt(attackers, 0, 1, &ATTACKER_PICK)?
            .first()
            .cloned()
    {
        ops.push(Op::ForceAttack {
            attacker,
            end_of_turn: false,
            suspend: true,
            digimon_only: false,
        });
    }
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

fn on_dracomon_examon_battle_deletion(ctx: &Ctx) -> RunResult {
    // "delete 1 of their suspended Digimon or Tamers" — forced when a candidate exists (none → skip).
    let Some(target) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon()
            .suspended(true)
            .digimon_or_tamer(),
        false,
        &DELETE_PICK,
    )?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Delete { iid: target }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT20-044",
    name: "ブレイクドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green, Color::Red],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        // DUAL digivolve requirement = two single-colour OR lines: Green/Red Lv.5 cost 4.
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [Groundramon]: Cost 3.
        DigivolveReq {
            cost: 3,
            name_exact: Some("グラウンドラモン"),
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [Wingdramon]: Cost 3.
        DigivolveReq {
            cost: 3,
            name_exact: Some("ウイングドラモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::MACHINE_DRAGON],
    properties: &[Property::Blocker],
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
                "[On Play] [When Digivolving] Suspend 2 of your opponent's Digimon or Tamers. Then, 1 of your Digimon may attack.",
                "【登場時】【進化時】相手のデジモン/テイマー2体をレストさせる。その後、自分のデジモン1体でアタックできる。",
                "【登場時】【進化時】使對方2隻數碼寶貝/馴獸師休息。之後，可以使用我方1隻數碼寶貝進行攻擊。",
                "【登场时】【进化时】将对方的2只数码宝贝/驯兽师转换为休息状态。此后，可以用我方的1只数码宝贝进行攻击。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When any of your Digimon with [Dracomon] or [Examon] in their texts delete your opponent's Digimon in battle, delete 1 of their suspended Digimon or Tamers.",
                "【お互いのターン】[ターンに1回]「ドラコモン」/「エグザモン」の記述がある自分のデジモンがバトルで相手のデジモンを消滅させたとき、レスト状態の相手のデジモン/テイマー1体を消滅させる。",
                "【雙方回合】［每回合1次］我方有記載「天龍獸」/「艾克薩獸」的數碼寶貝在對戰中消滅對方的數碼寶貝時，消滅對方1隻休息狀態的數碼寶貝/馴獸師。",
                "【双方的回合】[每回合1次]当我方记述有“龙仔兽”/“艾可萨兽”的数码宝贝通过战斗消灭对方数码宝贝时，消灭对方1只休息状态的数码宝贝/驯兽师。",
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
                "[All Turns] [Once Per Turn] When any of your Digimon with [Dracomon] or [Examon] in their texts delete your opponent's Digimon in battle, delete 1 of their suspended Digimon or Tamers.",
                "【お互いのターン】[ターンに1回]「ドラコモン」/「エグザモン」の記述がある自分のデジモンがバトルで相手のデジモンを消滅させたとき、レスト状態の相手のデジモン/テイマー1体を消滅させる。",
                "【雙方回合】［每回合1次］我方有記載「天龍獸」/「艾克薩獸」的數碼寶貝在對戰中消滅對方的數碼寶貝時，消滅對方1隻休息狀態的數碼寶貝/馴獸師。",
                "【双方的回合】[每回合1次]当我方记述有“龙仔兽”/“艾可萨兽”的数码宝贝通过战斗消灭对方数码宝贝时，消灭对方1只休息状态的数码宝贝/驯兽师。",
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
                run: |ctx| suspend_two_then_attack(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| suspend_two_then_attack(ctx),
            },
        ),
        Effect::new(
            When::OnAnyDeletion,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: Some(EffectCondition::AtTrigger(|ctx| {
                    common::opponent_digimon_deleted_in_battle_by(ctx, |facts| {
                        crate::card_query::catalog::bt20_044::TEXT_DRACOMONEXAMON
                            .matches_event(facts)
                    })
                })),
                run: |ctx| on_dracomon_examon_battle_deletion(ctx),
            },
        ),
        Effect::new(
            When::OnAnyDeletion,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: Some(EffectCondition::AtTrigger(|ctx| {
                    common::opponent_digimon_deleted_in_battle_by(ctx, |facts| {
                        crate::card_query::catalog::bt20_044::TEXT_DRACOMONEXAMON
                            .matches_event(facts)
                    })
                })),
                run: |ctx| on_dracomon_examon_battle_deletion(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Dracomon]-name winner (has [Dracomon] in its text by name) — strong enough to win a battle.
    static DRACOMON: CardDef = CardDef {
        number: "T-DRAC",
        name: "ドラコモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A non-[Dracomon]/[Examon] winner (control: no fire).
    static PLAINWIN: CardDef = CardDef {
        number: "T-PWIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static OPP_TAMER: CardDef = CardDef {
        number: "T-OT",
        name: "OppTamer",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // DUAL OR lines + the two name special lines + ＜Blocker＞.
    #[test]
    fn dual_or_lines_special_lines_and_blocker() {
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "no AND requirement"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("グラウンドラモン") && r.cost == 3)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("ウイングドラモン") && r.cost == 3)
        );
        assert!(CARD.properties.contains(&Property::Blocker));
    }

    // [On Play]: suspend 2 opponent Digimon/Tamers (here 1 Digimon + 1 Tamer), then decline the attack.
    #[test]
    fn on_play_suspends_two_opponent_targets() {
        let reg = Registry::new(vec![&CARD, &FOE, &OPP_TAMER, &PLAINWIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(2, &["T-PWIN"], false));
        g.players[0].hand = vec!["BT20-044".into()];
        g.players[1].battle.push(inst(10, &["T-FOE"], false)); // opponent Digimon
        g.players[1].battle.push(inst(11, &["T-OT"], false)); // opponent Tamer
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        let mut saw_attack_gate = false;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon {
                    options, max: 2, ..
                } => e.answer_choice(Answer::Iids(options.into_iter().take(2).collect())),
                DecisionKind::ChooseDigimon { min: 0, .. } => {
                    saw_attack_gate = true;
                    assert_eq!(e.game().memory, -2);
                    assert!(e.game().players[1].battle.iter().all(|i| i.suspended));
                    e.answer_choice(Answer::Iids(vec![]))
                } // decline the attack
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            saw_attack_gate,
            "effect attack is offered across memory zero"
        );
        for iid in [10, 11] {
            assert!(e.events().iter().any(|ev| matches!(ev,
                ClientEvent::SuspendChanged { card, suspended: true } if card.iid == Some(iid)
            )));
        }
        let c = e.committed();
        assert_eq!(c.turn, 1);
        assert_eq!(c.players[1].battle.len(), 2);
        assert!(
            c.players[1].battle.iter().all(|i| !i.suspended),
            "handover unsuspends both targets"
        );
    }

    // box1 [When Digivolving] (same body as box0 [On Play]): suspend 2 opponent Digimon/Tamers, via a
    // real digivolve.
    #[test]
    fn when_digivolving_suspends_two_opponent_targets() {
        static SRC5: CardDef = CardDef {
            number: "T-S5",
            name: "Src5mon",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(5),
            dp: CardNumber::new(9000),
            play_cost: CardNumber::new(9),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SRC5, &FOE, &OPP_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-S5"], false)); // the digivolve source (Green Lv.5)
        g.players[0].hand = vec!["BT20-044".into()];
        g.players[0].deck = vec!["T-S5".into()];
        g.players[1].battle.push(inst(10, &["T-FOE"], false));
        g.players[1].battle.push(inst(11, &["T-OT"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(options.into_iter().take(2).collect()))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    assert!(e.game().players[1].battle.iter().all(|i| i.suspended));
                    e.answer_choice(Answer::Bool(false))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .is_some_and(|i| i.suspended),
            "Digimon suspended"
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 11)
                .is_some_and(|i| i.suspended),
            "Tamer suspended"
        );
    }

    // box3 the inherited [All Turns][OPT] (same body as box2): a [Dracomon]-text ally wins a battle
    // while Breakdramon is BURIED under a carrier. `ActiveAt::Inherited` boxes are dormant while the
    // card is the top of its own stack, so this needs the buried setup.
    #[test]
    fn inherited_dracomon_text_win_deletes_opponent_suspended() {
        static CARRIER: CardDef = CardDef {
            number: "T-CARR",
            name: "Carriermon",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(7),
            dp: CardNumber::new(15000),
            play_cost: CardNumber::new(15),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &CARRIER, &DRACOMON, &FOE, &OPP_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 3;
        g.next_iid = 30;
        // Breakdramon buried under a carrier — its inherited box is live.
        g.players[0]
            .battle
            .push(inst(1, &["BT20-044", "T-CARR"], false));
        g.players[0].battle.push(inst(2, &["T-DRAC"], false)); // 9000 attacker, [Dracomon] in text
        g.players[1].battle.push(inst(10, &["T-FOE"], true)); // 3000, suspended → legal attack target
        g.players[1].battle.push(inst(11, &["T-OT"], true)); // suspended Tamer (delete target)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&11) => {
                    e.answer_choice(Answer::Iids(vec![11]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options.into_iter().take(1).collect()))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "loser deleted in battle"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "opponent's suspended Tamer deleted by the inherited reactor"
        );
    }

    // [All Turns][OPT]: a [Dracomon]-text ally wins a battle → delete 1 of the opponent's suspended
    // Digimon/Tamers. Drives the real battle path (revert-proof on the reactor).
    #[test]
    fn dracomon_text_win_deletes_opponent_suspended() {
        let reg = Registry::new(vec![&CARD, &DRACOMON, &FOE, &OPP_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 3;
        g.next_iid = 30;
        // p0's board: Breakdramon (the [All Turns] reactor, iid 1) + a [Dracomon] attacker (iid 2).
        g.players[0].battle.push(inst(1, &["BT20-044"], false));
        g.players[0].battle.push(inst(2, &["T-DRAC"], false)); // 9000 attacker, [Dracomon] in text
        // p1: a weak Digimon to lose the battle (iid 10) + a SUSPENDED opponent Tamer to delete (iid 11).
        g.players[1].battle.push(inst(10, &["T-FOE"], true)); // 3000, suspended → legal attack target
        g.players[1].battle.push(inst(11, &["T-OT"], true)); // suspended Tamer (delete target)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&11) => {
                    e.answer_choice(Answer::Iids(vec![11])) // delete the suspended Tamer
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options.into_iter().take(1).collect()))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "loser deleted in battle"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "opponent's suspended Tamer deleted by the reactor"
        );
    }

    // A NON-[Dracomon]/[Examon] winner does NOT fire the reactor (no extra delete).
    #[test]
    fn plain_winner_does_not_fire() {
        let reg = Registry::new(vec![&CARD, &PLAINWIN, &FOE, &OPP_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT20-044"], false));
        g.players[0].battle.push(inst(2, &["T-PWIN"], false)); // plain 9000 attacker
        g.players[1].battle.push(inst(10, &["T-FOE"], true));
        g.players[1].battle.push(inst(11, &["T-OT"], true)); // suspended Tamer — must SURVIVE
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options.into_iter().take(1).collect()))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "loser deleted in battle"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "a non-[Dracomon]/[Examon] winner does NOT trigger the delete (the Tamer survives)"
        );
    }
}
