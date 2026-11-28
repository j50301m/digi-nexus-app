//! EX3-068 God Flame（ゴッドフレイム） — Yellow Option, play cost 5, rarity U.
//! Effect: [Main] 1 of your opponent's Digimon gets -6000 DP for the turn. Then, you may return 1
//!         card with [Four Great Dragons] in its traits from your trash to your hand.
//! Inherited: (none — Options have no inherited box)
//! Security: [Security] Activate this card's [Main] effect.
//!
//! - `[Main]`/`[Security]` share ONE body: pick 1 opponent Digimon → `Op::ModifyDp { -6000,
//!   ThisTurn }` (a §17 rule check deletes it if this brings it to 0 DP — engine-side). Then an
//!   OPTIONAL "you may return 1 [Four Great Dragons] card from your trash to your hand" — offered
//!   only when the trash holds such a card (labeled yes/no gate → labeled pick → `Op::MoveToHand
//!   { zone: Trash }`).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex3_068::DP_PICK;
use crate::decision::prompt::catalog::ex3_068::RETURN_PICK;

fn return_fgd(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let has_fgd_in_trash = ctx.game.trash(p).iter().any(|c| {
        ctx.registry
            .get(c)
            .is_some_and(|d| crate::card_query::catalog::ex3_068::TRAIT_EXACT_1.matches(&d))
    });
    if !has_fgd_in_trash {
        return Ok(Outcome::Nothing);
    }
    let picked = ctx.pick_zone_cards_prompt(
        p,
        CardZone::Trash,
        CardFilter::any().with_trait(&crate::card_query::catalog::ex3_068::TRAIT_EXACT_1),
        0,
        1,
        &RETURN_PICK,
    )?;
    Ok(ops_or_nothing(if picked.is_empty() {
        Vec::new()
    } else {
        vec![Op::MoveToHand {
            player: p,
            zone: CardZone::Trash,
            indices: picked,
        }]
    }))
}

fn main_effect(ctx: &Ctx) -> RunResult {
    let ops = ctx
        .pick_digimon_prompt(Filter::opponent_digimon(), false, &DP_PICK)?
        .map(|iid| Op::ModifyDp {
            iid,
            delta: -6000,
            duration: Duration::ThisTurn,
        })
        .into_iter()
        .collect::<Vec<_>>();
    if ops.is_empty() {
        return_fgd(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, |ctx, _| return_fgd(ctx)))
    }
}

pub static CARD: CardDef = CardDef {
    number: "EX3-068",
    name: "ゴッドフレイム",
    card_type: CardType::Option,
    colors: &[Color::Yellow],
    play_cost: CardNumber::new(5),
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
                "[Main] 1 of your opponent's Digimon gets -6000 DP for the turn. Then, you may return 1 card with [Four Great Dragons] in its traits from your trash to your hand.",
                "【メイン】このターンの間、相手のデジモン1体をDP-6000。その後、自分のトラッシュから、特徴に「四大竜」を持つカード1枚を手札に戻せる。",
                "【主要】此回合內，對方1隻數碼寶貝的DP值-6000。之後，從我方廢卡區中，將1張擁有「四大龍」特徵的卡片放回手牌。",
                "【主要】本回合中，对方1只数码宝贝的DP-6000。此后，可以从我方的废弃区中，将1张拥有“四大龙”特征的卡牌放回到手牌中。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_effect(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| main_effect(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC: CardDef = CardDef {
        number: "T-SRC",
        name: "Yellowsrc",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A big opponent Digimon (10000 DP → -6000 → 4000, survives).
    static BIG: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(10000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    // A [Four Great Dragons] Digimon (trash-return candidate).
    static FGD: CardDef = CardDef {
        number: "T-FGD",
        name: "ゴッドドラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        traits: &[
            crate::TypeTrait::HOLY_DRAGON,
            crate::TypeTrait::FOUR_GREAT_DRAGONS,
        ],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    // [Main]: -6000 DP to an opponent Digimon (survives) and return a [Four Great Dragons] card
    // from trash to hand.
    #[test]
    fn main_debuffs_dp_and_returns_fgd() {
        let reg = Registry::new(vec![&CARD, &SRC, &BIG, &FGD, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, "T-SRC")); // §4-22 yellow source
        g.players[0].hand = vec!["EX3-068".into()];
        g.players[0].trash = vec!["T-PLN".into(), "T-FGD".into()]; // one FGD candidate
        g.players[1].battle.push(inst(10, "T-BIG"));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    assert_eq!(crate::effective_dp(e.game(), &reg, 10), 4000);
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 10),
            4000,
            "10000 - 6000 = 4000 for the turn"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-FGD".to_string()),
            "the [Four Great Dragons] card returned to hand"
        );
        assert!(
            !c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-FGD".to_string()),
            "it left the trash"
        );
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-PLN".to_string()),
            "the non-FGD trash card stays"
        );
    }

    // Box coverage: effect[1] `[Security]` — p0 attacks the security stack and p1's
    // revealed God Flame runs the same body from p1's seat: the ATTACKER takes the -6000 and p1
    // returns a [Four Great Dragons] card from ITS trash.
    #[test]
    fn security_debuffs_attacker_and_returns_fgd() {
        let reg = Registry::new(vec![&CARD, &BIG, &FGD, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 3;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, "T-BIG")); // the attacker (10000 DP)
        g.players[1].trash = vec!["T-PLN".into(), "T-FGD".into()];
        g.players[1].security = vec!["EX3-068".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[
                Answer::Iids(vec![1]),    // the -6000 target = the attacking Digimon
                Answer::Bool(true),       // opt in to the trash return
                Answer::Indices(vec![0]), // the sole [Four Great Dragons] candidate
            ],
        );
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            4000,
            "the [Security] body took the attacker from 10000 to 4000"
        );
        assert!(
            c.players[1]
                .hand
                .iter()
                .any(|card| card.number() == &"T-FGD".to_string()),
            "the security owner returned the [Four Great Dragons] card to hand"
        );
        assert!(
            c.players[1]
                .trash
                .iter()
                .any(|card| card.number() == &"T-PLN".to_string()),
            "the non-FGD trash card stays"
        );
    }

    // -6000 DP deletes a ≤6000-DP opponent Digimon via the §17 rule check.
    #[test]
    fn main_dp_reduction_deletes_small_digimon() {
        let reg = Registry::new(vec![&CARD, &SRC, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, "T-SRC"));
        g.players[0].hand = vec!["EX3-068".into()];
        g.players[1].battle.push(inst(10, "T-PLN")); // 4000 DP → -6000 → deleted
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert!(
            !e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "the 4000-DP Digimon was reduced to 0 and deleted"
        );
    }

    // No [Four Great Dragons] card in trash → the return gate is never offered; only the -6000 lands.
    #[test]
    fn main_no_fgd_in_trash_skips_return() {
        let reg = Registry::new(vec![&CARD, &SRC, &BIG, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, "T-SRC"));
        g.players[0].hand = vec!["EX3-068".into()];
        g.players[0].trash = vec!["T-PLN".into()]; // no FGD
        g.players[1].battle.push(inst(10, "T-BIG"));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            if matches!(e.decision().expect("d").kind, DecisionKind::YesNo) {
                saw_gate = true;
            }
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(
            !saw_gate,
            "no FGD card in trash → the return gate is not offered"
        );
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 10),
            4000,
            "the -6000 still landed"
        );
    }
}
