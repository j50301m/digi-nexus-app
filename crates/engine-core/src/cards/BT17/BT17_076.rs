//! BT17-076 Eosmon（エオスモン） — Digimon / White / Lv.6 / DP 12000 / play 12 / Mega / Unknown / [Unknown].
//! Special Digivolution Condition: [Digivolve] Lv.5 [Eosmon]: Cost 4
//! Effect: [When Digivolving] [When Attacking] [Once Per Turn] You may play 1 level 5 or lower [Eosmon]
//!           from your hand without paying the cost.
//!         [All Turns] [Once Per Turn] When one of your [Eosmon] is played, delete 1 of your
//!           opponent's Digimon with as much or less DP as that Digimon.
//!         [Your Turn] For each Tamer, all of your [Eosmon] get +1000 DP.
//! Inherited: (none)
//! Security: (none)
//! Q&A:
//!   Q2844 — the `[Your Turn]` +1000/Tamer DP also applies to THIS card when it itself is played.
//!   Q2845/Q2846 — the `[All Turns]` delete reads the played [Eosmon]'s DP at the time the effect
//!     RESOLVES (its CURRENT DP, Q2845); if the played [Eosmon] has left the battle area before the
//!     effect resolves, there is no DP reference, so nothing can be deleted (Q2846).
//!
//! Q&A references: Q2173, Q1816.

use crate::card_query::catalog::bt17_076 as query;

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt17_076::DELETE_PICK;
use crate::decision::prompt::catalog::bt17_076::PLAY_GATE;

/// "a level 5 or lower [Eosmon] card."
fn lv5_eosmon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_level().matches(|l| l <= 5)
        && query::PRINTED_1.matches(&d)
}

/// `Scope::YourMatching` predicate: "your [Eosmon]" (name-contains, §2-3-1-3). Read off
/// the recipient instance, so aliases and a §15-12-2 rename both count.
fn is_eosmon(d: &FieldCard<'_>) -> bool {
    d.matches_name(&query::PRINTED_1)
}

fn play_lv5_eosmon(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(ctx, &[Zone::Hand], lv5_eosmon, &PLAY_GATE)
}

fn on_eosmon_played_trigger(ctx: &Ctx) -> bool {
    ctx.event.digimon_plays().any(|play| {
        let CardPlayFacts { iid, player, .. } = play.receipt();
        // "one of YOUR [Eosmon] is played" — the controller's side, and the played top is [Eosmon].
        if *player != ctx.controller {
            return false;
        }
        let played_is_eosmon = ctx
            .game
            .battle(ctx.controller)
            .find(|i| i.iid() == *iid)
            .and_then(|i| top_card_def(ctx.game, ctx.registry, i.iid()))
            .is_some_and(|d| d.matches_name(&query::PRINTED_1));
        if !played_is_eosmon {
            return false;
        }
        true
    })
}

fn on_eosmon_played(ctx: &Ctx) -> RunResult {
    // Q2845/Q2846: use current DP only for qualifying members still on the field.
    let dp = CardNumber::highest(
        ctx.event
            .digimon_plays()
            .filter(|play| {
                play.player == ctx.controller
                    && play
                        .facts
                        .as_ref()
                        .is_some_and(|facts| facts.matches_name(&query::PRINTED_1))
            })
            .filter(|play| ctx.game.instance(&play.iid).is_some())
            .map(|play| ctx.dp(&play.iid)),
    );
    if !dp.exists() {
        return Ok(Outcome::Nothing);
    }
    Ok(
        match ctx.pick_digimon_prompt(Filter::opponent_digimon().max_dp(dp), false, &DELETE_PICK)? {
            Some(target) => Outcome::Sequence(vec![Op::Delete { iid: target }]),
            None => Outcome::Nothing,
        },
    )
}
pub static CARD: CardDef = CardDef {
    number: "BT17-076",
    name: "エオスモン",
    card_type: CardType::Digimon,
    traits: &[crate::TypeTrait::UNKNOWN],
    colors: &[Color::White],
    attribute: Attribute::Unknown,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    // [Special Digivolution Condition] [Digivolve] Lv.5 [Eosmon]: Cost 4.
    digivolve: &[DigivolveReq {
        name_exact: Some("エオスモン"),
        level: Some(5),
        cost: 4,
        ..DigivolveReq::EMPTY
    }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving] [When Attacking] [Once Per Turn]",
                "【進化時】【アタック時】[ターンに1回]",
                "【進化時】【攻擊時】［每回合1次］",
                "【进化时】【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Digivolving] [When Attacking] [Once Per Turn] You may play 1 level 5 or lower [Eosmon] from your hand without paying the cost.",
                "【進化時】【アタック時】[ターンに1回]自分の手札から、Lv.5以下の「エオスモン」1枚をコストを支払わずに登場できる。",
                "【進化時】【攻擊時】［每回合1次］從我方手牌中，1張Lv.5以下的「厄俄斯獸」不需耗費消耗值即可登場。",
                "【进化时】【攻击时】[每回合1次]可以从我方的手牌中，不支付费用登场1张等级不高于Lv.5的“厄俄斯兽”。",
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
                "[All Turns] [Once Per Turn] When one of your [Eosmon] is played, delete 1 of your opponent's Digimon with as much or less DP as that Digimon.",
                "【お互いのターン】[ターンに1回]自分の「エオスモン」が登場したとき、そのデジモンのDP以下の相手のデジモン1体を消滅させる。",
                "【雙方回合】［每回合1次］我方「厄俄斯獸」登場時，消滅對方1隻DP值低於等於該數碼寶貝的數碼寶貝。",
                "【双方的回合】[每回合1次]当我方的“厄俄斯兽”登场时，消灭对方1只DP不高于该数码宝贝DP的数码宝贝。",
            ),
        },
    ],
    effects: {
        static BOX_0: EffectBox = EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| play_lv5_eosmon(ctx),
        };
        &[
            BOX_0.at(When::WhenDigivolving),
            BOX_0.at(When::WhenAttacking),
            Effect::new(
                When::WhenPlayed,
                EffectBox {
                    turn: TurnScope::Always,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 1,
                    condition: Some(EffectCondition::AtTrigger(on_eosmon_played_trigger)),
                    run: |ctx| on_eosmon_played(ctx),
                },
            ),
        ]
    },
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::YourMatching(is_eosmon),
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Counted {
            count: |pctx| {
                pctx.count_battle(Side::Either, |i| {
                    top_card_def(pctx.game, pctx.registry, i.iid()).is_some_and(|d| d.is_tamer())
                })
                .nonzero()
            },
            grants: &[CountedModifier::Dp(1000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static EOSMON5: CardDef = CardDef {
        number: "T-E5",
        name: "エオスモン",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-TAM",
        name: "Tamermon",
        card_type: CardType::Tamer,
        colors: &[Color::White],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static FOE_BIG: CardDef = CardDef {
        number: "T-FOEB",
        name: "Foebigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(13),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 30;
        g
    }

    #[test]
    fn special_line_present() {
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("エオスモン") && r.level == Some(5) && r.cost == 4)
        );
    }

    // [Your Turn]: +1000 DP per Tamer to all your [Eosmon] (incl. this card, Q2844).
    #[test]
    fn per_tamer_dp_buffs_your_eosmon() {
        let reg = Registry::new(vec![&CARD, &EOSMON5, &TAMER]);
        let mut g = game();
        g.players[0].battle.push(inst(1, &["BT17-076"])); // Eosmon Lv.6
        g.players[0].battle.push(inst(2, &["T-E5"])); // another Eosmon
        // 0 Tamers → base DP.
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 12000);
        assert_eq!(crate::effective_dp(&g, &reg, 1), 12000);
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 2, 6000);
        assert_eq!(crate::effective_dp(&g, &reg, 2), 6000);
        // add 2 Tamers → +2000 to each Eosmon.
        g.players[0].battle.push(inst(3, &["T-TAM"]));
        g.players[0].battle.push(inst(4, &["T-TAM"]));
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 14000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            14000,
            "Lv.6 Eosmon +2000 (2 Tamers)"
        );
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 2, 8000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 2),
            8000,
            "Lv.5 Eosmon +2000 (2 Tamers)"
        );
    }

    // "For each Tamer" names no controller, so the OPPONENT's Tamers raise your [Eosmon] too.
    #[test]
    fn opponent_tamers_also_buff_your_eosmon() {
        let reg = Registry::new(vec![&CARD, &EOSMON5, &TAMER]);
        let mut g = game();
        g.players[0].battle.push(inst(1, &["BT17-076"]));
        g.players[1].battle.push(inst(3, &["T-TAM"])); // the opponent's Tamer
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 13000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            13000,
            "the opponent's single Tamer is +1000"
        );
        g.players[0].battle.push(inst(4, &["T-TAM"])); // one each side
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 14000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            14000,
            "both battle areas are counted"
        );
    }

    // [All Turns]: playing an [Eosmon] deletes an opponent Digimon with DP ≤ the played Eosmon's DP.
    #[test]
    fn playing_eosmon_deletes_opp_with_le_dp() {
        let reg = Registry::new(vec![&CARD, &EOSMON5, &FOE, &FOE_BIG]);
        let mut g = game();
        g.players[0].battle.push(inst(1, &["BT17-076"])); // the [All Turns] reactor on the board
        g.players[0].hand = vec!["T-E5".into()]; // a Lv.5 Eosmon (6000 DP) to play
        g.players[1].battle.push(inst(10, &["T-FOE"])); // 6000 DP → ≤ 6000 → deletable
        g.players[1].battle.push(inst(11, &["T-FOEB"])); // 13000 DP → not deletable
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&10) && !options.contains(&11),
                        "only DP ≤ 6000"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "opp 6000 DP deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "opp 13000 DP survives"
        );
    }

    // box0 [When Digivolving][OPT]: may play 1 Lv≤5 [Eosmon] from hand free, via a real digivolve.
    #[test]
    fn when_digivolving_plays_lv5_eosmon_free() {
        let reg = Registry::new(vec![&CARD, &EOSMON5]);
        let mut g = game();
        g.players[0].battle.push(inst(1, &["T-E5"])); // Lv5 [Eosmon] digivolve source
        g.players[0].hand = vec!["BT17-076".into(), "T-E5".into()]; // a second Lv5 [Eosmon] to play free
        g.players[0].deck = vec!["T-E5".into(); 3]; // §8-1-3 digivolve draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { options, .. } => {
                    let pos = options
                        .iter()
                        .position(|c| c == "T-E5")
                        .expect("Eosmon offered");
                    e.answer_choice(Answer::Indices(vec![pos]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(
            host.stack_top().map(String::as_str),
            Some("BT17-076"),
            "digivolved"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.iid != 1 && i.stack_top().map(String::as_str) == Some("T-E5")),
            "a second [Eosmon] was played free from hand"
        );
    }

    // box1 [When Attacking][OPT] (same body as box0): may play 1 Lv≤5 [Eosmon] from hand free.
    #[test]
    fn when_attacking_plays_lv5_eosmon_free() {
        let reg = Registry::new(vec![&CARD, &EOSMON5, &FOE]);
        let mut g = game();
        let mut atk = inst(1, &["BT17-076"]);
        atk.entered_turn = 0; // not freshly played → may attack
        g.players[0].battle.push(atk);
        g.players[0].hand = vec!["T-E5".into()]; // a Lv5 [Eosmon] to play free
        g.players[1].battle.push(inst(10, &["T-FOE"])); // a target
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                // box2 [All Turns] delete-≤DP fires too (a played [Eosmon] triggers it) — take it.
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
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-E5")),
            "the [Eosmon] was played free from hand"
        );
    }
}
