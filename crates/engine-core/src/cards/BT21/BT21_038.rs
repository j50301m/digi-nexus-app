//! BT21-038 Deramon（デラモン） — Digimon / Blue / Lv.5 / DP 7000 / play 6 / Ultimate / Data / [Avian]·[WG].
//! Digivolve: Blue Lv.4: Cost 3. [Special Digivolution Condition] [Digivolve] Lv.4 w/[WG] trait: Cost 3.
//! [Effect]
//!   ＜Evade＞
//!   [On Play] [When Digivolving] 1 of your Digimon with the [WG] trait may unsuspend.
//! [Inherited] [Your Turn] This Digimon's attack target can't change.
//! [Security] (none)
//! (no official Q&A)
//!
//! Rules: §11-2-7-2/3; Q2280/Q6081 prohibit block, Raid and effect-driven target changes.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt21_038::UNSUSPEND_GATE;
use crate::decision::prompt::catalog::bt21_038::UNSUSPEND_PICK;

/// `[On Play]`/`[When Digivolving]`: 1 of your [WG] Digimon MAY unsuspend.
fn may_unsuspend_wg(ctx: &ActivationCtx) -> RunResult {
    let cands = ctx.all_digimons(
        Filter::your_digimon().with_trait(&crate::card_query::catalog::bt21_038::TRAIT_EXACT_1),
    );
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&UNSUSPEND_GATE, |ctx| {
        let Some(target) = ctx
            .pick_from_iids_prompt(cands, 1, 1, &UNSUSPEND_PICK)?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: target }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT21-038",
    name: "デラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(6),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.4 w/[WG] trait: Cost 3.
        DigivolveReq {
            level: Some(4),
            cost: 3,
            traits: &["WG"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::AVIAN, crate::TypeTrait::WG],
    properties: &[Property::Evade],
    effect_texts: &[EffectText {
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
            "[On Play] [When Digivolving] 1 of your Digimon with the [WG] trait may unsuspend.",
            "【登場時】【進化時】特徴に「WG」を持つ自分のデジモン1体をアクティブにできる。",
            "【登場時】【進化時】我方1隻擁有「WG」特徵的數碼寶貝可置為活動狀態。",
            "【登场时】【进化时】可以将我方1只拥有“WG”特征的数码宝贝转换为活跃状态。",
        ),
    }],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| may_unsuspend_wg(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| may_unsuspend_wg(ctx),
            },
        ),
    ],
    // The printed `[Inherited] [Your Turn] This Digimon's attack target can't change`
    // box, in the one shared spelling (§11-2-7-2/3, Q6081 — bars EVERY switch, not just a block).
    persistent: &[INHERITED_YOUR_TURN_ATTACK_TARGET_LOCK],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static WG_DIGI: CardDef = CardDef {
        number: "T-WG",
        name: "フローラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::WG],
        ..CardDef::EMPTY
    };
    static SRC4: CardDef = CardDef {
        number: "T-S4",
        name: "Src4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::WG],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [When Digivolving]: a suspended [WG] Digimon unsuspends.
    #[test]
    fn when_digivolving_unsuspends_a_wg() {
        let reg = Registry::new(vec![&CARD, &WG_DIGI, &SRC4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-S4"], false)); // Lv.4 [WG] source to digivolve onto
        g.players[0].battle.push(inst(2, &["T-WG"], true)); // a SUSPENDED [WG] Digimon
        g.players[0].hand = vec!["BT21-038".into()];
        g.players[0].deck = vec!["T-WG".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        assert_eq!(r, StepResult::AwaitDecision);
        let decision = e.decision().unwrap();
        assert_eq!(decision.prompt.intent, PickIntent::DigivolveCost);
        assert!(
            matches!(&decision.kind, DecisionKind::ChooseMode { labels, .. }
            if labels.len() == 2 && labels[0].en.contains("Blue") && labels[1].en.contains("WG"))
        );
        r = e.answer_choice(Answer::Number(0));
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&2) => {
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        let wg = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("the [WG]");
        assert!(!wg.suspended, "the [WG] Digimon unsuspended");
    }

    // [On Play]: a suspended [WG] Digimon unsuspends (separate effect slot from [When Digivolving]).
    #[test]
    fn on_play_unsuspends_a_wg() {
        let reg = Registry::new(vec![&CARD, &WG_DIGI]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].battle.push(inst(2, &["T-WG"], true)); // a SUSPENDED [WG] Digimon
        g.players[0].hand = vec!["BT21-038".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&2) => {
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let wg = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("the [WG]");
        assert!(!wg.suspended, "the [WG] Digimon unsuspended on play");
    }

    // inherited [Your Turn] lock: an attack by a carrier over a buried Deramon resolves cleanly
    // while the persistent lock is live (the lock refuses switches; it must not refuse the attack).
    #[test]
    fn inherited_lock_leaves_a_plain_attack_resolvable() {
        static CARRIER: CardDef = CardDef {
            number: "T-CAR38",
            name: "Carriermon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(6),
            dp: CardNumber::new(12000),
            play_cost: CardNumber::new(12),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &CARRIER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.next_iid = 30;
        g.players[0]
            .battle
            .push(inst(1, &["BT21-038", "T-CAR38"], false));
        g.players[1].battle.push(inst(10, &["T-CAR38"], true)); // suspended attack target
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle, "the attack resolved cleanly");
    }

    // (the Venusmon divergence): BT10-042's `Restriction::WhenAttackingEffects` bars the
    // attacker's OWN `[When Attacking]` enqueue (`sim/triggers.rs`, ActiveAt-blind). While this box
    // WAS a `[When Attacking]` effect that aura switched the lock off — a §15-1-3 prohibition being
    // silenced by "can't activate its [When Attacking] effects", which it never was. As a persistent
    // there is no activation to bar: the ＜Blocker＞ is still refused the §12-1-1 switch.
    #[test]
    fn the_lock_survives_a_cant_activate_when_attacking_aura() {
        static CARRIER: CardDef = CardDef {
            number: "T-CAR38V",
            name: "Carriermon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(6),
            dp: CardNumber::new(12000),
            play_cost: CardNumber::new(12),
            ..CardDef::EMPTY
        };
        static BLOCKER: CardDef = CardDef {
            number: "T-BLK38",
            name: "Blockmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(6000),
            play_cost: CardNumber::new(4),
            properties: &[Property::Blocker],
            ..CardDef::EMPTY
        };
        static SEC: CardDef = CardDef {
            number: "T-SEC38",
            name: "Secmon",
            card_type: CardType::Tamer,
            colors: &[Color::Red],
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &CARRIER, &BLOCKER, &SEC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.next_iid = 30;
        let mut carrier = inst(1, &["BT21-038", "T-CAR38V"], false);
        // Stand in for BT10-042 Venusmon's `[Opponent's Turn]` aura on the attacker.
        carrier.buffs_mut().push(Buff::rule(
            BuffKind::Restrict(Restriction::WhenAttackingEffects),
            crate::DurationData::ThisTurn,
        ));
        g.players[0].battle.push(carrier);
        g.players[1].battle.push(inst(2, &["T-BLK38"], false));
        g.players[1].security = vec!["T-SEC38".into(), "T-SEC38".into()];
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
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .is_some_and(|i| !i.suspended),
            "the ＜Blocker＞ was never offered — a can't-activate aura does not reach a persistent"
        );
        assert_eq!(
            c.players[1].security.len(),
            1,
            "the attack reached the player and checked security"
        );
    }

    // inherited [Your Turn] "this Digimon's attack target can't change": a CONTINUOUS
    // persistent on the carrier, live only on the controller's turn. The switch-refusal behaviour
    // itself is engine-tested at `sim::attack_retarget_restrictions_tests`; here we assert the box is the shared lock
    // AND that `[Your Turn]` actually gates it — the retired `[When Attacking]` wiring emitted the
    // op with no turn check at all.
    //
    // The gate is faithful to the print, but UNREACHABLE in today's pool: `Sim::attack_legal`
    // (`sim/attack.rs`) refuses any attack whose attacker is not the turn player's, and every
    // keyword that widens the attack window (§16-38 ＜Execute＞ at the end of YOUR turn, §16-16
    // ＜Blitz＞ held open before your turn ends) still attacks on the controller's own turn. So no
    // board reachable today can make `TurnScope::YourTurn` change a switch verdict. The assertion
    // below therefore reads `collect_modifiers` directly rather than driving an attack: it pins
    // the printed span of the modifier, which is what the player sees and what a future
    // opponent-turn attack window would consume.
    #[test]
    fn inherited_lock_is_your_turn_only() {
        static CARRIER: CardDef = CardDef {
            number: "T-CAR38B",
            name: "Carriermon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(6),
            dp: CardNumber::new(12000),
            play_cost: CardNumber::new(12),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &CARRIER]);
        let mut g = Game::new();
        g.turn = 0; // controller's (p0's) turn
        g.players[0]
            .battle
            .push(inst(1, &["BT21-038", "T-CAR38B"], false));
        assert!(
            crate::collect_modifiers(&g, &reg, 1)
                .contains(&Modifier::Restrict(Restriction::AttackTargetChange)),
            "[Your Turn] the §11-2-7-2/3 attack-target lock is live"
        );
        g.turn = 1; // opponent's turn → [Your Turn] is inactive
        assert!(
            !crate::collect_modifiers(&g, &reg, 1)
                .contains(&Modifier::Restrict(Restriction::AttackTargetChange)),
            "inactive on the opponent's turn"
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
    fn state_selection_active_qualified_recipient_can_be_selected_or_declined()
    -> Result<(), Box<dyn std::error::Error>> {
        let registry = Registry::new(crate::cards::all_cards());
        for (rested, accept) in [(false, true), (true, true), (true, false)] {
            // Trusted snapshot: each named recipient satisfies this card's printed trait and level restrictions.
            let mut game = Game::new();
            game.phase = Phase::Main;
            game.turn_count = 3;
            game.memory = 10;
            game.next_iid = 30;
            game.players[0].deck = vec!["ST1-03".into(); 4];
            game.players[1].deck = vec!["ST1-03".into(); 4];

            game.players[0].battle = vec![
                state_instance(2, &["BT21-038"], rested),
                state_instance(3, &["BT21-038"], true),
                state_instance(4, &["ST1-03"], true),
            ];
            game.players[0].hand = vec![CARD.number.into()];
            let mut engine = Engine::new(game, &registry);
            assert_eq!(
                state_input(
                    &mut engine,
                    &registry,
                    Ok(Action::PlayFromHand { player: 0, idx: 0 })
                ),
                StepResult::AwaitDecision
            );
            let d = engine.decision().ok_or("own unsuspend selection")?;
            let DecisionKind::ChooseDigimon { options, .. } = d.kind.selection_kind() else {
                return Err("own selection".into());
            };
            assert_eq!(options, &vec![2, 3, 30]);
            let answer = if accept {
                Answer::Iids(vec![2])
            } else {
                Answer::Optional(None)
            };
            assert_eq!(
                state_selection_answer(&mut engine, &registry, answer)?,
                StepResult::Idle
            );
            assert_eq!(engine.committed().memory, 4);
            assert_eq!(
                engine.committed().players[0]
                    .battle
                    .iter()
                    .find(|i| i.iid == 2)
                    .map(|i| i.suspended),
                Some(rested && !accept)
            );
            for iid in [3, 4] {
                assert_eq!(
                    engine.committed().players[0]
                        .battle
                        .iter()
                        .find(|i| i.iid == iid)
                        .map(|i| i.suspended),
                    Some(true)
                );
            }
        }
        Ok(())
    }
}
