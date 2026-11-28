//! BT9-097 Metal Storm（メタルストーム） — Blue Option, play cost 7.
//! Effect: When you would use this card, if you have a Digimon with [X Antibody] in its digivolution
//!         cards in play, reduce the memory cost of this card by 2.
//!         [Main] Return 1 of your opponent's level 6 or lower Digimon to its owner's hand. Then,
//!         unsuspend 1 of your Digimon with [Garurumon] in its name.
//! Inherited: (none)
//! Security: [Security] Activate this card's [Main] effect.
//!
//! Whole-card ownership. Boxes:
//!
//! References: Q1902.

use crate::card_query::catalog::bt9_097 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt9_097::DIGIMON_BOUNCE;
use crate::decision::prompt::catalog::bt9_097::UNSUSPEND_PICK;

/// `play_cost_mods`: −2 while you control a Digimon with a card NAMED "X Antibody" among its
/// digivolution cards (Q1902 — NAME check, the [X Antibody] TRAIT does NOT count).
fn cost_reduction(pctx: &PersistentCtx) -> i32 {
    let has = pctx.game.battle(pctx.controller).any(|inst| {
        inst.under_cards(pctx.registry)
            .any(|(_, d)| query::PRINTED_1.matches(&d))
    });
    if has { 2 } else { 0 }
}

fn main_metal_storm(ctx: &Ctx) -> RunResult {
    if let Some(iid) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().max_level(6),
        false,
        &DIGIMON_BOUNCE,
    )? {
        return Ok(Outcome::then_sequence(
            vec![Op::ReturnToHand { iid }],
            |ctx, _| unsuspend_garurumon(ctx),
        ));
    }
    unsuspend_garurumon(ctx)
}

fn unsuspend_garurumon(ctx: &Ctx) -> RunResult {
    let pool =
        ctx.all_digimons(Filter::your_digimon().matches_name(&query::NAME_CONTAINS_GARURUMON));
    if let Some(iid) = ctx
        .pick_from_iids_prompt(pool, 1, 1, &UNSUSPEND_PICK)?
        .first()
        .cloned()
    {
        return Ok(Outcome::Sequence(vec![Op::Unsuspend { iid }]));
    }
    Ok(Outcome::Nothing)
}

pub static CARD: CardDef = CardDef {
    number: "BT9-097",
    name: "メタルストーム",
    card_type: CardType::Option,
    colors: &[Color::Blue],
    play_cost: CardNumber::new(7),
    play_cost_mods: &[PlayCostMod {
        reduction: cost_reduction,
    }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-main",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Activate this card's [Main] effect.",
                "【セキュリティ】このカードの【メイン】効果を発揮する。",
                "【安全區】發揮此張卡片的【主要】效果。",
                "【安防】发动此卡牌的【主要】效果。",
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
                "[Main] Return 1 of your opponent’s level 6 or lower Digimon to its owner’s hand. Then, unsuspend 1 of your Digimon with [Garurumon] in its name.",
                "【メイン】Lv.6以下の相手のデジモン1体を手札に戻す。その後、名称に「ガルルモン」を含む自分のデジモン1体をアクティブにする。",
                "【主要】將對方1隻Lv.6以下的數碼寶貝放回手牌。之後，將我方1隻名稱包含「加魯魯獸」的數碼寶貝置為活動狀態。",
                "【主要】将对方1只等级不高于Lv.6的数码宝贝放回到其手牌中。此后，将我方1只名称中包含“加鲁鲁兽”的数码宝贝转换为活跃状态。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_metal_storm(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| main_metal_storm(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BLUE: CardDef = CardDef {
        number: "T-BLU",
        name: "Bluemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static XAB: CardDef = CardDef {
        number: "T-XAB",
        name: "X抗体",
        card_type: CardType::Option,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };
    // A [Garurumon]-name Digimon (the unsuspend target).
    static GARU: CardDef = CardDef {
        number: "T-GARU",
        name: "ワーガルルモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static FOE6: CardDef = CardDef {
        number: "T-F6",
        name: "Sixmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static FOE7: CardDef = CardDef {
        number: "T-F7",
        name: "Sevenmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(7),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(13),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // play_cost_mods (Q1902): an "X Antibody"-NAMED digivolution card grants −2.
    #[test]
    fn cost_reduced_by_x_antibody_named_digivolution_card() {
        let reg = Registry::new(vec![&CARD, &BLUE, &XAB, &GARU]);
        let mut g = Game::new();
        g.players[0]
            .battle
            .push(inst(1, &["T-XAB", "T-BLU"], false));
        let pctx = PersistentCtx::test_unbudgeted(&g, &reg, crate::Iid::MAX, 0);
        assert_eq!(cost_reduction(&pctx), 2);
    }

    // [Main]: bounce a level ≤6 Digimon (Lv.7 excluded) then unsuspend a suspended [Garurumon].
    #[test]
    fn main_bounces_le_6_then_unsuspends_garurumon() {
        let reg = Registry::new(vec![&CARD, &BLUE, &GARU, &FOE6, &FOE7]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 100;
        g.players[0].hand = vec!["BT9-097".into()];
        g.players[0].battle.push(inst(1, &["T-BLU"], false)); // §4-22 colour source
        g.players[0].battle.push(inst(2, &["T-GARU"], true)); // suspended [Garurumon]
        g.players[1].battle.push(inst(10, &["T-F6"], false)); // Lv.6 → bounceable
        g.players[1].battle.push(inst(11, &["T-F7"], false)); // Lv.7 → not bounceable
        let mut e = Engine::new(g, &reg);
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
                    assert!(!options.contains(&11), "Lv.7 not bounceable");
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&2) => {
                    assert!(
                        e.game().players[1].hand.iter().any(|c| c == "T-F6"),
                        "return completed before unsuspend choice"
                    );
                    e.answer_choice(Answer::Iids(vec![2])) // the [Garurumon]
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "Lv.6 bounced"
        );
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .unwrap()
                .suspended,
            "[Garurumon] unsuspended"
        );
    }

    // [Security]: same Main effect runs when hit.
    #[test]
    fn security_activates_main() {
        let reg = Registry::new(vec![&CARD, &BLUE, &FOE6]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 100;
        g.players[1].battle.push(inst(1, &["T-BLU"], false));
        g.players[1].battle.push(inst(10, &["T-F6"], false));
        g.players[0].security = vec!["BT9-097".into()];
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
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(
            !e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "[Security] bounced the Lv.6 Digimon"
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
            colors: &[Color::Blue],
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
        g.players[0].hand = vec!["BT9-097".into()];
        g.players[0]
            .battle
            .push(inst(1, &["T-XAB", "T-CCAR"], false));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::UseOption {
                player: 0,
                hand_idx: 0,
            },
            &[],
        );
        assert_eq!(e.committed().memory, 10 - (7 - 2), "printed 7 − 2 paid");
    }

    // Negative: without an [X Antibody] digivolution card the printed condition is not met and the
    // full use cost is paid. Without this, deleting the name check leaves this file green.
    #[test]
    fn use_cost_is_full_without_an_x_antibody_under_card() {
        static PLAIN_CARRIER: CardDef = CardDef {
            number: "T-PCAR",
            name: "Plainmon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(4),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &PLAIN_CARRIER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 100;
        g.players[0].hand = vec!["BT9-097".into()];
        // A blue §4-22 colour source with NOTHING underneath it.
        g.players[0].battle.push(inst(1, &["T-PCAR"], false));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::UseOption {
                player: 0,
                hand_idx: 0,
            },
            &[],
        );
        assert_eq!(
            e.committed().memory,
            10 - 7,
            "no X Antibody — printed 7 paid"
        );
    }
}
