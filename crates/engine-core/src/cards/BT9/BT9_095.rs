//! BT9-095 Gaia Force ZERO（ガイアフォースZERO） — Red Option, play cost 8.
//! Effect: When you would use this card, if you have a Digimon with [X Antibody] in its digivolution
//!         cards in play, reduce the memory cost of this card by 2.
//!         [Main] Delete 1 of your opponent's Digimon with 13000 DP or less. Then, 1 of your Digimon
//!         with [Greymon] in its name may attack your opponent.
//! Inherited: (none)
//! Security: [Security] Delete 1 of your opponent's Digimon.
//! Q1899: the required digivolution card is named [X Antibody]; the trait alone does not count.
//! Q1898/Q1900/Q1901: the chosen Digimon must be able to attack; its attacking effects trigger;
//! the attack targets the player only.

use crate::card_query::catalog::bt9_095 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt9_095::ATTACKER_PICK;
use crate::decision::prompt::catalog::bt9_095::DELETE_PICK;
use crate::decision::prompt::catalog::bt9_095::SEC_DELETE_PICK;

/// `play_cost_mods`: −2 while you control a Digimon with a card NAMED "X Antibody" among its
/// digivolution cards (Q1899 — a NAME check, the [X Antibody] TRAIT does NOT count).
fn cost_reduction(pctx: &PersistentCtx) -> i32 {
    let has = pctx.game.battle(pctx.controller).any(|inst| {
        inst.under_cards(pctx.registry)
            .any(|(_, d)| query::PRINTED_1.matches(&d))
    });
    if has { 2 } else { 0 }
}

fn main_gaia_force(ctx: &Ctx) -> RunResult {
    let mut ops: Vec<Op> = Vec::new();
    // (1) delete 1 opponent Digimon ≤13000 DP (+cap).
    let cap = CardNumber::new(13000_i32).plus(ctx.dp_deletion_cap_bonus());
    if let Some(iid) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon().max_dp(cap), false, &DELETE_PICK)?
    {
        ops.push(Op::Delete { iid });
    }
    if ops.is_empty() {
        attack_after_delete(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, |ctx, _| {
            attack_after_delete(ctx)
        }))
    }
}

fn attack_after_delete(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    let attackers = greymon_player_attackers(ctx);
    if !attackers.is_empty()
        && let Some(attacker) = ctx
            .pick_from_iids_prompt(attackers, 0, 1, &ATTACKER_PICK)?
            .first()
            .cloned()
    {
        ops.push(Op::OptionalDigimonAttack {
            attacker,
            scope: OptionalAttackScope::Player,
            end_of_turn: false,
        });
    }
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

/// Your [Greymon]-name Digimon that could legally declare an attack on the PLAYER right now
/// Effect declarations waive the ordinary memory boundary, retaining sickness and prohibitions.
fn greymon_player_attackers(ctx: &Ctx) -> Vec<Iid> {
    ctx.all_digimons(Filter::your_digimon().matches_name(&query::NAME_CONTAINS_GREYMON))
        .into_iter()
        .filter(|a| ctx.can_effect_attack(a, OptionalAttackScope::Player))
        .collect()
}

fn security_delete(ctx: &Ctx) -> RunResult {
    Ok(
        match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &SEC_DELETE_PICK)? {
            Some(iid) => Outcome::Sequence(vec![Op::Delete { iid }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "BT9-095",
    name: "ガイアフォースZERO",
    card_type: CardType::Option,
    colors: &[Color::Red],
    play_cost: CardNumber::new(8),
    play_cost_mods: &[PlayCostMod {
        reduction: cost_reduction,
    }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-1",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Delete 1 of your opponent's Digimon.",
                "【セキュリティ】相手のデジモン1体を消滅させる。",
                "【安全區】消滅對方1隻數碼寶貝。",
                "【安防】消灭对方的1只数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] Delete 1 of your opponent's Digimon with 13000 DP or less. Then, 1 of your Digimon with [Greymon] in its name may attack your opponent.",
                "【メイン】DP13000以下の相手のデジモン1体を消滅させる。その後、名称に「グレイモン」を含む自分のデジモン1体でプレイヤーにアタックできる。",
                "【主要】消滅對方1隻DP值13000以下的數碼寶貝。之後，可以使用我方1隻名稱包含「暴龍獸」的數碼寶貝攻擊玩家。",
                "【主要】消灭对方1只DP不高于13000的数码宝贝。此后，可以用我方1只名称中包含“暴龙兽”的数码宝贝攻击玩家。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_gaia_force(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_delete(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static RED: CardDef = CardDef {
        number: "T-RED",
        name: "Redmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A card NAMED "X Antibody" (the cost-reduction trigger, used as a digivolution card).
    static XAB: CardDef = CardDef {
        number: "T-XAB",
        name: "X抗体",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };
    // A [Greymon]-name Lv.5 Digimon — the attacker.
    static GREYMON: CardDef = CardDef {
        number: "T-GREY",
        name: "メタルグレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static FOE12000: CardDef = CardDef {
        number: "T-F12",
        name: "Twelvemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static FOE14000: CardDef = CardDef {
        number: "T-F14",
        name: "Fourteenmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(7),
        dp: CardNumber::new(14000),
        play_cost: CardNumber::new(14),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // play_cost_mods (Q1899): an "X Antibody"-NAMED digivolution card under a Digimon reduces the
    // use cost by 2.
    #[test]
    fn cost_reduced_by_x_antibody_named_digivolution_card() {
        let reg = Registry::new(vec![&CARD, &RED, &XAB, &GREYMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 100;
        g.players[0].hand = vec!["BT9-095".into()];
        // A Digimon with "X Antibody" UNDER its top (a digivolution card).
        g.players[0].battle.push(inst(1, &["T-XAB", "T-RED"]));
        let pctx = PersistentCtx::test_unbudgeted(&g, &reg, crate::Iid::MAX, 0);
        assert_eq!(
            cost_reduction(&pctx),
            2,
            "the under-card named X Antibody grants −2"
        );
    }

    // play_cost_mods negative: the [X Antibody] TRAIT (not the name) does NOT reduce the cost (Q1899).
    #[test]
    fn cost_not_reduced_by_x_antibody_trait_only() {
        // A Digimon with the [X-Antibody] TRAIT among its under-cards but NOT the NAME "X Antibody".
        static XTRAIT: CardDef = CardDef {
            number: "T-XT",
            name: "グレイモン",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(4),
            traits: &[crate::TypeTrait::DINOSAUR, crate::TypeTrait::X_ANTIBODY],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &RED, &XTRAIT, &GREYMON]);
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, &["T-XT", "T-RED"])); // X-Antibody TRAIT under-card, not the name
        let pctx = PersistentCtx::test_unbudgeted(&g, &reg, crate::Iid::MAX, 0);
        assert_eq!(
            cost_reduction(&pctx),
            0,
            "the [X Antibody] TRAIT alone does NOT reduce the cost (Q1899)"
        );
    }

    // [Main]: delete a ≤13000 opponent Digimon (14000 excluded), then a [Greymon] attacks the player.
    #[test]
    fn main_deletes_le_13000_then_greymon_may_attack() {
        let reg = Registry::new(vec![&CARD, &RED, &GREYMON, &FOE12000, &FOE14000]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 100;
        g.players[0].hand = vec!["BT9-095".into()];
        g.players[0].battle.push(inst(1, &["T-RED"])); // §4-22 colour source
        let mut grey = inst(2, &["T-GREY"]); // a [Greymon] that can attack (not summoning-sick)
        grey.entered_turn = 1;
        g.players[0].battle.push(grey);
        g.players[1].battle.push(inst(10, &["T-F12"])); // 12000 ≤ 13000 → deletable
        g.players[1].battle.push(inst(11, &["T-F14"])); // 14000 > 13000 → not deletable
        g.players[1].security = vec!["T-RED".into(); 2];
        let mut e = Engine::new(g, &reg);
        let mut saw_attack_gate = false;
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    assert!(!options.contains(&11), "14000 not offered (cap 13000)");
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChooseDigimon { min: 0, .. } => {
                    saw_attack_gate = true;
                    assert!(
                        e.game().players[1].battle.iter().all(|i| i.iid != 10),
                        "delete before attack gate"
                    );
                    e.answer_choice(Answer::Iids(vec![])) // decline the attack (keep the test deterministic)
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(saw_attack_gate, "the [Greymon] attack gate was offered");
        assert!(
            !e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "12000 deleted"
        );
    }

    #[test]
    fn cross_zero_player_attack_keeps_decline_and_completed_delete_after_restore() {
        let reg = Registry::new(vec![&CARD, &RED, &GREYMON, &FOE12000]);
        for attack in [false, true] {
            let mut g = Game::new();
            g.turn_count = 3;
            g.phase = Phase::Main;
            g.memory = 1;
            g.next_iid = 20;
            g.players[0].hand = vec![CARD.number.into()];
            g.players[0].battle.push(inst(1, &[RED.number]));
            let mut grey = inst(2, &[GREYMON.number]);
            grey.entered_turn = 1;
            g.players[0].battle.push(grey);
            g.players[1].battle.push(inst(10, &[FOE12000.number]));
            g.players[1].security = vec![RED.number.into(); 2];
            let action = Action::UseOption {
                player: 0,
                hand_idx: 0,
            };
            assert!(
                crate::legal_actions(&g, &reg)
                    .expect("board query settles")
                    .contains(&action)
            );
            let mut e = Engine::new(g, &reg);
            assert_eq!(e.act(action), StepResult::AwaitDecision);
            assert_eq!(
                e.answer_choice(Answer::Iids(vec![10])),
                StepResult::AwaitDecision
            );
            assert_eq!(e.game().memory, -7);
            assert!(e.game().players[1].battle.is_empty());
            assert!(
                matches!(&e.decision().unwrap().kind, DecisionKind::ChooseDigimon { options, min: 0, .. } if options == &[2])
            );
            e = Engine::restore(e.snapshot(), &reg);
            let result = e.answer_choice(Answer::Iids(if attack { vec![2] } else { vec![] }));
            assert_eq!(result, StepResult::Idle);
            assert_eq!(
                e.committed().players[1].security.len(),
                if attack { 1 } else { 2 }
            );
            assert_eq!(
                e.committed().players[1]
                    .trash
                    .iter()
                    .filter(|c| *c == FOE12000.number)
                    .count(),
                1
            );
        }
    }

    // [Security]: delete 1 opponent Digimon (no DP cap — a 14000 is deletable here).
    #[test]
    fn security_deletes_any_opponent_digimon() {
        let reg = Registry::new(vec![&CARD, &RED, &FOE14000]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 100;
        g.players[1].battle.push(inst(1, &["T-RED"]));
        g.players[1].battle.push(inst(11, &["T-F14"])); // 14000 — still deletable (no cap)
        g.players[0].security = vec!["BT9-095".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&11) => {
                    e.answer_choice(Answer::Iids(vec![11]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert!(
            !e.committed().players[1].battle.iter().any(|i| i.iid == 11),
            "[Security] deleted the 14000 Digimon (no cap)"
        );
    }

    // `play_cost_mods`, actually charged: the reduction is a claim about memory, so it is asserted
    // on memory after a real use — not by calling `cost_reduction` and agreeing with it.
    #[test]
    fn use_cost_is_reduced_when_the_condition_holds() {
        static COST_CARRIER: CardDef = CardDef {
            number: "T-CCAR",
            name: "Carriermon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(4),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &XAB, &COST_CARRIER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 100;
        g.players[0].hand = vec!["BT9-095".into()];
        g.players[0].battle.push(inst(1, &["T-XAB", "T-CCAR"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::UseOption {
                player: 0,
                hand_idx: 0,
            },
            &[],
        );
        assert_eq!(e.committed().memory, 10 - (8 - 2), "printed 8 − 2 paid");
    }
}
