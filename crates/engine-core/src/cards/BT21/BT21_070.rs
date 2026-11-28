//! BT21-070 Gossipmon（ゴシップモン） — Digimon / Purple / Lv.4 / DP 4000 / play 4 / Sup./Appmon / Social / [Gossip].
//! Digivolve: 紫 Lv.3から2; 全 並から2 (rainbow circle; no color restriction).
//! [Effect]
//!   [Security] At the end of the battle, play this card without paying the cost.
//!   [On Play] [When Digivolving] You may return 1 Digimon card with the [Appmon] trait from your trash
//!     to the hand.
//!   [Link DP] +3000 DP
//! [Link Effect]
//!   ＜Link＞ [Appmon] trait: Cost 2
//!   [When Linking] You may return 1 Digimon card with the [Appmon] trait from your trash to the hand.
//! [Security] (the [Security] box above)
//! (no official Q&A)
//!
//! - "Social" attribute is not a §2-6 `Attribute` variant → `Attribute::Absent`, the word carried in `traits`. Type [Gossip].
//! - effect[0] `[Security]`: play this card free at the end of the battle (`Op::PlayThisSecurityCardEndOfBattle`).
//! - effect[1]/[2]/link `[When Linking]` share one body: "you may return 1 [Appmon]-trait Digimon
//!   from your trash to the hand" — labeled yes/no gate, then (if several) the which-card pick,
//!   `Op::MoveToHand { Trash }`.
//! - link ＜Link＞: the card's own `[Link]` box ([Appmon], cost 2); `[When Linking]`
//!   (`ActiveAt::Link`, HOST acting).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt21_070::RETURN_GATE;
use crate::decision::prompt::catalog::bt21_070::RETURN_PICK;

fn security_play(_ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::PlayThisSecurityCardEndOfBattle]))
}

/// Shared "you may return 1 [Appmon]-trait Digimon from trash to hand" body.
fn return_appmon_from_trash(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    let cands: Vec<usize> = ctx
        .game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry.get(c).is_some_and(|d| {
                d.printed_card_type() == CardType::Digimon
                    && crate::card_query::catalog::bt21_070::TRAIT_EXACT_1.matches(&d)
            })
        })
        .map(|(i, _)| i)
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&RETURN_GATE, |ctx| {
        let idx = match cands.as_slice() {
            [only] => *only,
            _ => {
                let opts: Vec<CardId> = cands
                    .iter()
                    .filter_map(|&i| ctx.game.trash(p).get(i).cloned())
                    .collect();
                let Some(&pos) = ctx
                    .pick_from_cards_prompt(opts, 1, 1, &RETURN_PICK)?
                    .first()
                else {
                    return Ok(Outcome::Nothing);
                };
                match cands.get(pos) {
                    Some(&i) => i,
                    None => return Ok(Outcome::Nothing),
                }
            }
        };
        Ok(Outcome::Sequence(vec![Op::MoveToHand {
            player: p,
            zone: CardZone::Trash,
            indices: vec![idx],
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT21-070",
    name: "ゴシップモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        // Printed rainbow circle: any-color 並, cost 2. Form is a trait.
        DigivolveReq {
            traits: &["並"],
            cost: 2,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::GOSSIP],
    attribute: Attribute::Social,
    form: Form::AppSuper,
    link_dp: 3000,
    link: Some(LinkReq {
        min_level: None,
        traits: &["アプモン"],
        name: None,
        cost: 2,
        name_exact: None,
        in_text: None,
    }),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-play-after-battle",
            registrations: &[0],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] At the end of the battle, play this card without paying the cost.",
                "【セキュリティ】バトル終了時、このカードをコストを支払わずに登場させる。",
                "【安全區】對戰結束時，這張卡片不需耗費消耗值即可登場。",
                "【安防】当战斗结束时，不支付费用登场此卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] You may return 1 Digimon card with the [Appmon] trait from your trash to the hand.",
                "【登場時】【進化時】自分のトラッシュから、特徴に「アプモン」を持つデジモンカード1枚を手札に戻せる。",
                "【登場時】【進化時】從我方廢卡區中，可將1張擁有「APP獸」特徵的數碼寶貝卡放回手牌。",
                "【登场时】【进化时】可以从我方的废弃区中，将1张拥有“应用兽”特征的数码宝贝卡牌放回到手牌中。",
            ),
        },
        EffectText {
            passive: &[],
            id: "link-1",
            registrations: &[3],
            section: EffectSection::Link,
            heading: Some(PromptText::new(
                "[When Linking]",
                "【リンク時】",
                "【連線時】",
                "【链接时】",
            )),
            text: PromptText::new(
                "[When Linking] You may return 1 Digimon card with the [Appmon] trait from your trash to the hand.",
                "【リンク時】自分のトラッシュから、特徴に「アプモン」を持つデジモンカード1枚を手札に戻せる。",
                "【連線時】從我方廢卡區中，可將1張擁有「APP獸」特徵的數碼寶貝卡放回手牌。",
                "【链接时】可以从我方的废弃区中，将1张拥有“应用兽”特征的数码宝贝卡牌放回到手牌中。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_play(ctx),
            },
        ),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| return_appmon_from_trash(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| return_appmon_from_trash(ctx),
            },
        ),
        Effect::new(
            When::WhenLinking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Link,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| return_appmon_from_trash(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static APPMON: CardDef = CardDef {
        number: "T-APP",
        name: "Appmonish",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::APPMON],
        ..CardDef::EMPTY
    };
    static SRC: CardDef = CardDef {
        number: "T-SRC",
        name: "Srcmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        digivolve: &[DigivolveReq {
            colors: &[Color::Purple],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn data_lines() {
        assert_eq!(
            CARD.link.as_ref().map(|l| (l.traits, l.cost)),
            Some((&["アプモン"][..], 2))
        );
        assert!(
            test_base_traits(&CARD).any(|t| t == "ソーシャル"),
            "§2-3-2: [Social] is the attribute cell, and the attribute cell is a trait"
        );
    }

    // [Security]: play this card without paying the cost, at the end of the battle.
    #[test]
    fn security_plays_at_end_of_battle() {
        static BIG: CardDef = CardDef {
            number: "T-BG70",
            name: "Bigmon70",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(5),
            dp: CardNumber::new(9000),
            play_cost: CardNumber::new(9),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &BIG]);
        let mut g = Game::new();
        g.turn = 1; // opponent (p1) attacks p0
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 0;
        g.next_iid = 30;
        g.players[1].battle.push(inst(1, &["T-BG70"])); // p1 attacker, DP 9000
        g.players[0].security = vec!["BT21-070".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT21-070")),
            "Gossipmon was played from security at the end of the battle"
        );
    }

    // [When Digivolving]: return an [Appmon] Digimon from trash to hand (separate effect slot from
    // [On Play]'s identical body).
    #[test]
    fn when_digivolving_returns_appmon() {
        let reg = Registry::new(vec![&CARD, &APPMON, &SRC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-SRC"]));
        g.players[0].hand = vec!["BT21-070".into()];
        g.players[0].deck = vec!["T-SRC".into()]; // §8-1-3 digivolve draw
        g.players[0].trash = vec!["T-APP".into()];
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
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-APP"),
            "[Appmon] returned to hand on digivolve"
        );
    }

    #[test]
    fn when_linking_returns_appmon() {
        static HOST70: CardDef = CardDef {
            number: "T-H70",
            name: "Host70mon",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(5),
            dp: CardNumber::new(7000),
            play_cost: CardNumber::new(7),
            traits: &[crate::TypeTrait::APPMON],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &HOST70, &APPMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-H70"])); // an [Appmon] host
        g.players[0].hand = vec!["BT21-070".into()]; // Gossipmon as a link card
        g.players[0].trash = vec!["T-APP".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Link {
            player: 0,
            source: LinkSource::Hand(0),
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-APP"),
            "[Appmon] returned to hand when Gossipmon got linked"
        );
    }

    // [On Play]: return an [Appmon] Digimon from trash to hand; +3000 DP on top.
    #[test]
    fn on_play_returns_appmon_and_dp() {
        let reg = Registry::new(vec![&CARD, &APPMON, &SRC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT21-070".into()];
        g.players[0].trash = vec!["T-APP".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-APP"),
            "[Appmon] returned to hand"
        );
        let gos = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("BT21-070"))
            .unwrap();
        assert_eq!(
            crate::effective_dp(c, &reg, gos.iid),
            4000,
            "base DP on top"
        );
    }
}
