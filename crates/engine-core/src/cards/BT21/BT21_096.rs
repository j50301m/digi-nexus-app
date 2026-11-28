//! BT21-096 The Champion Ultimate Fighter!（日本一のケンカ番長！） — Option / Yellow·Red / play cost 4.
//! [Effect]
//!   [Main] For the turn, 1 of your [Marcus Damon]s is also treated as a 12000 DP Digimon, can't
//!     digivolve and gains ＜Rush＞. Then, that Digimon may attack your opponent's Digimon. Your
//!     opponent's unsuspended Digimon can also be attacked with this effect.
//! [Inherited] (none)
//! [Security] [Security] You may play 1 [Marcus Damon] from your hand or trash without paying the
//!   cost. Then, add this card to the hand.
//! Q&A:
//!   Q4615/Q4616/Q4617 — "is also treated as a Digimon with X000 DP": the Tamer is treated as BOTH a
//!     Digimon and a Tamer (attacks like a Digimon, gains inherited effects). Q4615: a Tamer PLAYED
//!     this turn then treated as a Digimon still can't attack that turn (summoning sickness) — the
//!     ＜Rush＞ grant is what waives that for a just-played Marcus Damon.
//!   Q4618 — reduced to 0 DP → deleted at the rule check.
//!   Q4619/Q4620 — the "then … may attack" part is OPTIONAL (you can choose not to attack).
//!
//! - Treat/Rush are actual turn-long grants, followed by an optional Digimon-only attack.
//!   The unsuspended-target permission is local to that effect attack, not a persistent buff.
//!
//! - Security's optional play finishes before the independent return to hand, including on No.

use crate::card_query::catalog::bt21_096 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt21_096::MAIN_PICK;

/// "1 of your [Marcus Damon]s" — a Tamer named [Marcus Damon] (also treatable when already treated).
fn marcus_damon(d: &impl CardFacts) -> bool {
    d.is_tamer_card() && d.matches_name(&query::PRINTED_1)
}

/// effect[0] `[Main]`: treat 1 of your [Marcus Damon]s as a 12000-DP Digimon (can't digivolve, ＜Rush＞,
/// may attack opponent's unsuspended Digimon) for the turn.
fn main_treat(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    // Your battle-area [Marcus Damon] Tamers.
    let marcus: Vec<Iid> = ctx
        .game
        .battle(p)
        .filter(|i| top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| marcus_damon(&d)))
        .map(|i| i.iid())
        .collect();
    if marcus.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(iid) = ctx
        .pick_from_iids_prompt(marcus, 1, 1, &MAIN_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::then_sequence(
        vec![
            Op::TreatTamerAsDigimon {
                iid: iid.clone(),
                dp: 12000,
                duration: Duration::ThisTurn,
            },
            Op::GrantKeyword {
                targets: vec![iid.clone()],
                keyword: Kw::Rush,
                duration: Duration::ThisTurn,
            },
        ],
        move |_, _| {
            Ok(Outcome::Sequence(vec![Op::OptionalDigimonAttack {
                attacker: iid,
                scope: OptionalAttackScope::DigimonIncludingUnsuspended,
                end_of_turn: false,
            }]))
        },
    ))
}

/// effect[1] `[Security]`: optionally play 1 [Marcus Damon] from hand or trash for free, then ADD THIS
/// CARD TO THE HAND.
fn security(ctx: &Ctx) -> RunResult {
    match play_one_card_from_zones_step(ctx, &[Zone::Hand, Zone::Trash], |card| {
        marcus_damon(&card)
    })? {
        Outcome::Sequence(ops) if !ops.is_empty() => Ok(Outcome::then_sequence(ops, |_, _| {
            Ok(Outcome::Sequence(vec![Op::ReturnThisSecurityCard]))
        })),
        Outcome::Nothing | Outcome::Sequence(_) => {
            Ok(Outcome::Sequence(vec![Op::ReturnThisSecurityCard]))
        }
        other => Ok(other),
    }
}

pub static CARD: CardDef = CardDef {
    number: "BT21-096",
    name: "日本一のケンカ番長！",
    card_type: CardType::Option,
    colors: &[Color::Yellow, Color::Red],
    play_cost: CardNumber::new(4),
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
                "[Security] You may play 1 [Marcus Damon] from your hand or trash without paying the cost. Then, add this card to the hand.",
                "【セキュリティ】自分の手札/トラッシュから、「大門大」1枚をコストを支払わずに登場できる。その後、このカードを手札に加える。",
                "【安全區】從我方手牌/廢卡區中，1張「大門大」不需耗費消耗值即可登場。之後，將這張卡片加入手牌。",
                "【安防】可以从我方的手牌/废弃区中，不支付费用登场1张“大门大”。此后，此卡牌加入手牌。",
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
                "[Main] For the turn, 1 of your [Marcus Damon]s is also treated as a 12000 DP Digimon, can't digivolve and gains ＜Rush＞. Then, that Digimon may attack your opponent's Digimon. Your opponent's unsuspended Digimon can also be attacked with this effect.",
                "【メイン】ターン終了まで、自分の「大門大」1体はデジモン・DP12000としても扱い、進化できず、≪速攻≫を得る。その後、そのデジモンで相手のデジモンにアタックできる。この効果では、アクティブ状態の相手のデジモンにもアタックできる。",
                "【主要】在回合結束前，我方1隻「大門大」可視為數碼寶貝・DP12000，無法進化，獲得《速攻》。之後，可以使用該數碼寶貝攻擊對方的數碼寶貝。使用此效果，也可攻擊對方活動狀態的數碼寶貝。",
                "【主要】直到回合结束为止，我方场上的1张“大门大”也视为数码宝贝·DP12000，且无法进化，并获得《速攻》效果。此后，可以用该数码宝贝攻击对方的数码宝贝。通过此效果也可以攻击对方活跃状态的数码宝贝。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_treat(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static MARCUS: CardDef = CardDef {
        number: "T-MARC",
        name: "大門大",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static YELLOW: CardDef = CardDef {
        number: "T-Y",
        name: "Yellowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static RED: CardDef = CardDef {
        number: "T-R",
        name: "Redmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    // [Main]: a [Marcus Damon] becomes a 12000-DP Digimon that can't digivolve and has ＜Rush＞ + the
    // immediate attack, without retaining its target permission.
    #[test]
    fn main_treats_marcus_as_12000_digimon_with_rush() {
        let reg = Registry::new(vec![&CARD, &MARCUS, &YELLOW, &RED]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 50;
        // Yellow·Red Option → §4-22 needs a yellow AND a red field card.
        g.players[0].battle.push(inst(1, "T-MARC")); // the Marcus Damon (yellow)
        g.players[0].battle.push(inst(2, "T-R")); // a red field card
        g.players[0].hand = vec!["BT21-096".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![1]));
        }
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            12000,
            "treated as a 12000-DP Digimon"
        );
        assert!(
            crate::has_keyword(c, &reg, 1, Property::Rush),
            "gains ＜Rush＞"
        );
        let mods = crate::collect_modifiers(c, &reg, 1);
        assert!(
            mods.contains(&Modifier::Restrict(Restriction::Digivolve)),
            "can't digivolve"
        );
        assert!(
            !mods
                .iter()
                .any(|m| matches!(m, Modifier::AttackUnsuspended(_))),
            "the effect's target permission is not a turn-long modifier"
        );
    }

    // No [Marcus Damon] on the field → the [Main] is a no-op.
    #[test]
    fn main_without_marcus_is_noop() {
        let reg = Registry::new(vec![&CARD, &YELLOW, &RED]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, "T-Y"));
        g.players[0].battle.push(inst(2, "T-R"));
        g.players[0].hand = vec!["BT21-096".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::Idle,
            "no Marcus Damon → nothing to treat"
        );
        assert_eq!(e.committed().memory, 6, "only the use cost 4 was paid");
    }

    // [Security]: play a [Marcus Damon] from hand for free, then ADD THIS CARD to the hand.
    #[test]
    fn security_plays_marcus_free_then_returns_self() {
        let reg = Registry::new(vec![&CARD, &MARCUS, &RED]);
        let mut g = Game::new();
        g.turn = 1; // p1 attacks p0 (security owner)
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, "T-R"));
        g.players[0].security = vec!["BT21-096".into()];
        g.players[0].hand = vec!["T-MARC".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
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
                .any(|i| i.stack_top().map(String::as_str) == Some("T-MARC")),
            "the [Marcus Damon] played for free"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "BT21-096"),
            "this card added to the hand"
        );
    }
    #[test]
    fn treated_marcus_is_offered_an_immediate_attack_then_keeps_only_rush() {
        let reg = Registry::new(vec![&CARD, &MARCUS, &RED]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        let mut marcus = inst(1, MARCUS.number);
        marcus.played_this_turn = true;
        g.players[0].battle.extend([marcus, inst(2, RED.number)]);
        g.players[1].battle.push(inst(3, RED.number));
        g.players[0].hand.push(CARD.number.into());
        let mut engine = Engine::new(g, &reg);
        assert_eq!(
            engine.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        if engine.decision().unwrap().prompt.label.as_ref() == Some(&MAIN_PICK) {
            assert_eq!(
                engine.answer_choice(Answer::Iids(vec![1])),
                StepResult::AwaitDecision
            );
        }
        assert_eq!(crate::effective_dp(engine.game(), &reg, 1), 12000);
        assert!(matches!(&engine.decision().unwrap().kind,
            DecisionKind::ChooseDigimon { options, .. } if options == &[3]));
        assert_eq!(engine.answer_choice(Answer::Iids(vec![])), StepResult::Idle);
        let reader = crate::sim::Reader::new(engine.committed(), &reg);
        assert!(reader.can_attack(1, crate::AttackTargetData::Player));
        assert!(!reader.can_attack(1, crate::AttackTargetData::Digimon(3)));
    }
}
