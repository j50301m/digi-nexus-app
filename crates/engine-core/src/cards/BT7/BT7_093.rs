//! BT7-093 Firedrake Strike（炎龍撃） — Red Option, play cost 4.
//! Effect: [Main] Choose 1 of your Digimon with [Hybrid] in its traits. Delete 1 of your opponent's
//!         Digimon with DP less than or equal to the chosen Digimon's DP.
//! Inherited: (none)
//! Security: [Security] You may play 1 [Takuya Kanbara] from your hand or trash without paying its
//!           memory cost.
//!
//! Whole-card ownership: two boxes.
//!
//! References: §2-5.

use crate::card_query::catalog::bt7_093 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt7_093::DELETE_PICK;
use crate::decision::prompt::catalog::bt7_093::HYBRID_PICK;
use crate::decision::prompt::catalog::bt7_093::PLAY_TAKUYA_GATE;

fn main_delete(ctx: &Ctx) -> RunResult {
    // Pick 1 of your [Hybrid]-trait Digimon; its effective DP bounds the deletion.
    let Some(chosen) = ctx.pick_digimon_prompt(
        Filter::your_digimon().with_trait(&crate::card_query::catalog::bt7_093::TRAIT_EXACT_1),
        false,
        &HYBRID_PICK,
    )?
    else {
        return Ok(Outcome::Nothing); // no [Hybrid] Digimon → nothing to do
    };
    let cap = ctx.dp(&chosen);
    let Some(target) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon().max_dp(cap), false, &DELETE_PICK)?
    else {
        return Ok(Outcome::Nothing); // no opponent Digimon at or below the cap
    };
    Ok(Outcome::Sequence(vec![Op::Delete { iid: target }]))
}

fn security_play_takuya(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(
        ctx,
        &[Zone::Hand, Zone::Trash],
        |d| query::NAME_EXACT_TAKUYA_KANBARA.matches(&d),
        &PLAY_TAKUYA_GATE,
    )
}

pub static CARD: CardDef = CardDef {
    number: "BT7-093",
    name: "炎龍撃",
    card_type: CardType::Option,
    colors: &[Color::Red],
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
                "[Security] You may play 1 [Takuya Kanbara] from your hand or trash without paying its memory cost.",
                "【セキュリティ】自分の手札かトラッシュから、「神原拓也」1枚をコストを支払わずに登場できる。",
                "【安全區】從我方的手牌或廢卡區中，1張「神原拓也」不需耗費消耗值即可登場。",
                "【安防】可以从我方的手牌或废弃区中，不支付费用登场1张“神原拓也”。",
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
                "[Main] Choose 1 of your Digimon with [Hybrid] in its traits. Delete 1 of your opponent's Digimon with DP less than or equal to the chosen Digimon's DP.",
                "【メイン】特徴に「ハイブリッド体」を持つ自分のデジモン1体を選ぶ。そのデジモンのDP以下の相手のデジモン1体を消滅させる。",
                "【主要】選擇我方1隻擁有「混合體」特徵的數碼寶貝。消滅對方1隻DP值低於該數碼寶貝的數碼寶貝。",
                "【主要】选择我方1只拥有“混合体”特征的数码宝贝。消灭对方1只DP不高于该数码宝贝DP的数码宝贝。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_delete(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_play_takuya(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static HYBRID: CardDef = CardDef {
        number: "T-HYB",
        name: "アグニモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        attribute: Attribute::Unknown,
        form: Form::Hybrid,
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        traits: &[],
        ..CardDef::EMPTY
    };
    static NONHYBRID: CardDef = CardDef {
        number: "T-NH",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static FOE_SMALL: CardDef = CardDef {
        number: "T-FS",
        name: "Smallfoe",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000), // == 6000 cap → deletable
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FOE_BIG: CardDef = CardDef {
        number: "T-FB",
        name: "Bigfoe",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(9000), // > 6000 cap → NOT deletable
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static TAKUYA: CardDef = CardDef {
        number: "T-TAK",
        name: "神原拓也",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Main]: pick a 6000 [Hybrid] → only the ≤6000 opponent Digimon is a deletable candidate.
    #[test]
    fn main_deletes_opponent_at_or_below_chosen_dp() {
        let reg = Registry::new(vec![&CARD, &HYBRID, &FOE_SMALL, &FOE_BIG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(stack_of(1, &["T-HYB"])); // 6000 [Hybrid]
        g.players[1].battle.push(stack_of(10, &["T-FS"])); // 6000 ≤ cap → deletable
        g.players[1].battle.push(stack_of(11, &["T-FB"])); // 9000 > cap → not
        g.players[0].hand = vec!["BT7-093".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1])) // the [Hybrid]
                }
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(
                        options,
                        vec![10],
                        "only the ≤6000 opponent is a deletable target"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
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
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the 6000 opponent was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the 9000 opponent survived"
        );
    }

    // [Main]: no [Hybrid] Digimon → the effect does nothing (no deletion).
    #[test]
    fn main_no_hybrid_does_nothing() {
        let reg = Registry::new(vec![&CARD, &NONHYBRID, &FOE_SMALL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(stack_of(1, &["T-NH"])); // not [Hybrid]
        g.players[1].battle.push(stack_of(10, &["T-FS"]));
        g.players[0].hand = vec!["BT7-093".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "no [Hybrid] Digimon → no deletion"
        );
    }

    // [Security]: play a [Takuya Kanbara] from hand for free.
    #[test]
    fn security_plays_takuya_free() {
        let reg = Registry::new(vec![&CARD, &TAKUYA, &HYBRID]);
        let mut g = Game::new();
        g.turn = 1; // p1 attacks; p0's revealed [Security] = this card
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(stack_of(1, &["T-HYB"])); // attacker
        g.players[0].hand = vec!["T-TAK".into()];
        g.players[0].security = vec!["BT7-093".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut opted = false;
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            if crate::card_test_choices::has_offered_selection(&e) && (!opted) {
                opted = true;
            }
            r = match kind {
                DecisionKind::YesNo if !opted => {
                    opted = true;
                    e.answer_choice(Answer::Bool(true)) // opt in to play Takuya
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)), // decline any further security checks
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-TAK")),
            "Takuya Kanbara was played from hand for free"
        );
    }
}
