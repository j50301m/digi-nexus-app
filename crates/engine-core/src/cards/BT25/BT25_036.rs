//! BT25-036 Craftmon（クラフトモン） — Digimon / Yellow / Lv.4 / DP 5000 / play 5 / Sup./Appmon / Tool / [Design].
//! Digivolve: 黄 Lv.3から2; 全 並から2 (rainbow circle; no color restriction).
//! [Special Digivolution Condition] [App Fusion] [Kabemon] & [Gomimon] & [Ecomon] & [Puzzlemon]:
//!   Cost 0 (If 2 such cards are linked together, stack the link card on top and digivolve.)
//! [Effect]
//!   [Security] At the end of the battle, play this card without paying the cost.
//!   [On Play] [When Digivolving] Add your top security card to the hand. Then, ＜Recovery +1＞.
//! [Link DP] DP+3000
//! [Link Condition] ＜Link＞ [Appmon] trait: Cost 2
//! [Link Effect] [When Linking] By trashing 1 [Appmon] trait card from your hand, ＜Draw 2＞.
//! [Inherited] (none) / (ja) 【セキュリティ】バトル終了後、このカードをコストを支払わずに登場させる。
//!   【登場時】【進化時】自分のセキュリティを上から1枚手札に加える。その後、≪リカバリー+1≫。
//! Q&A: Q6302 — the [On Play]/[When Digivolving] effect activates with 0 security cards; the add
//!   is simply skipped and ＜Recovery +1＞ still resolves. Q6303 — App Fusion works with EVERY
//!   ordered pair of the 4 names (12 combinations).
//!
//! - App-card convention: the form words ("Sup.", "Appmon") fold into `traits` on top of the
//!   printed [Design] type; the App attribute ("Tool") is not an engine [`Attribute`] → omitted.
//! - `[App Fusion]` over 4 names = ALL ordered (base, link-card) pairs → 12 `AppFusionReq`
//!   orientations (Q6303, the BT23-033 idiom).
//! - `[Security]` = the O3 end-of-battle self-play (`Op::PlayThisSecurityCardEndOfBattle`,
//!   ST7-06 idiom): the revealed Craftmon fights its §13-1-8-3 security battle first, then enters
//!   for free — firing its `[On Play]` (which then runs the add + Recovery).
//! - `[On Play]/[When Digivolving]`: mandatory — top security → hand (`Op::MoveToHand`, skipped
//!   when the stack is empty, Q6302), THEN ＜Recovery +1＞ (`Op::ToSecurityFromDeck`). "Then"
//!   sequencing: the add resolves before the Recovery card lands on top.
//! - `[Link Effect] [When Linking]` (`ActiveAt::Link`, host acting): the §15-7 optional
//!   "by trashing 1 [Appmon] trait card from your hand" cost → ＜Draw 2＞ (gate → mandatory pick).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt25_036::LINK_DRAW_GATE;
use crate::decision::prompt::catalog::bt25_036::LINK_DRAW_PICK;

/// `[On Play]/[When Digivolving]`: add your top security card to the hand (skipped at 0 security,
/// Q6302), then ＜Recovery +1＞ (always).
fn add_top_security_then_recovery(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let mut ops = Vec::new();
    let sec = ctx.game.security_len(p);
    if sec > 0 {
        // The TOP security card = the Vec tail (the §13 check side).
        ops.push(Op::MoveToHand {
            player: p,
            zone: CardZone::Security,
            indices: vec![sec - 1],
        });
    }
    // "Then, ＜Recovery +1＞." — sequential and independent (resolves even at 0 security, Q6302).
    ops.push(Op::ToSecurityFromDeck { player: p, n: 1 });
    Ok(Outcome::Sequence(ops))
}

/// `[Link Effect] [When Linking]`: by trashing 1 [Appmon] trait card from your hand, ＜Draw 2＞.
const WHEN_LINKING_DRAW_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&LINK_DRAW_GATE),
    payment: CostPlan::One(CostPart::TrashHand {
        accept: |_, d| crate::card_query::catalog::bt25_036::TRAIT_EXACT_1.matches(&d),
        count: CostCardCount::Exact(1),
        auto_single: false,
        prompt: &LINK_DRAW_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        let p = ctx.controller;
        Ok(Outcome::Sequence(vec![Op::Draw { player: p, n: 2 }]))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "BT25-036",
    name: "クラフトモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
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
    traits: &[crate::TypeTrait::DESIGN],
    attribute: Attribute::Tool,
    form: Form::AppSuper,
    // Q6303: every ordered (base, link-card) pair of the 4 names — 12 orientations.
    app_fusion: &[
        AppFusionReq {
            link_card: "ゴミモン",
            from_name: "カベモン",
            cost: 0,
        },
        AppFusionReq {
            link_card: "エコモン",
            from_name: "カベモン",
            cost: 0,
        },
        AppFusionReq {
            link_card: "パズルモン",
            from_name: "カベモン",
            cost: 0,
        },
        AppFusionReq {
            link_card: "カベモン",
            from_name: "ゴミモン",
            cost: 0,
        },
        AppFusionReq {
            link_card: "エコモン",
            from_name: "ゴミモン",
            cost: 0,
        },
        AppFusionReq {
            link_card: "パズルモン",
            from_name: "ゴミモン",
            cost: 0,
        },
        AppFusionReq {
            link_card: "カベモン",
            from_name: "エコモン",
            cost: 0,
        },
        AppFusionReq {
            link_card: "ゴミモン",
            from_name: "エコモン",
            cost: 0,
        },
        AppFusionReq {
            link_card: "パズルモン",
            from_name: "エコモン",
            cost: 0,
        },
        AppFusionReq {
            link_card: "カベモン",
            from_name: "パズルモン",
            cost: 0,
        },
        AppFusionReq {
            link_card: "ゴミモン",
            from_name: "パズルモン",
            cost: 0,
        },
        AppFusionReq {
            link_card: "エコモン",
            from_name: "パズルモン",
            cost: 0,
        },
    ],
    link: Some(LinkReq {
        min_level: None,
        traits: &["アプモン"],
        name: None,
        cost: 2,
        name_exact: None,
        in_text: None,
    }),
    link_dp: 3000,
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] Add your top security card to the hand. Then, ＜Recovery +1＞.",
                "【登場時】【進化時】自分のセキュリティを上から1枚手札に加える。その後、≪リカバリー+1≫。",
                "【登場時】【進化時】從我方安全區最上面將1張卡片加入手牌。之後，《復活+1》。",
                "【登场时】【进化时】将我方安防区最上方的1张卡牌加入手牌。此后，《恢复+1》。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-box",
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
                "【セキュリティ】バトル終了時、このカードをコストを支払わず登場させる。",
                "【安全區】對戰結束時，這張卡片不需耗費消耗值即可登場。",
                "【安防】当战斗结束时，不支付费用登场此卡牌。",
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
                "[When Linking] By trashing 1 [Appmon] trait card from your hand, ＜Draw 2＞.",
                "【リンク時】自分の手札から、特徴「アプモン」を持つカード1枚を破棄することで、≪2ドロー≫。",
                "【連線時】從我方手牌中，廢除1張擁有「APP獸」特徵的卡片，《2抽》。",
                "【链接时】可从我方的手牌中，丢弃1张拥有“应用兽”特征的卡牌，并《抽2张卡》。",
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
                run: |_| Ok(Outcome::Sequence(vec![Op::PlayThisSecurityCardEndOfBattle])),
            },
        ),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| add_top_security_then_recovery(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| add_top_security_then_recovery(ctx),
            },
        ),
        Effect::staged(
            When::WhenLinking,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Link,
                uses_per_turn: 0,
                condition: None,
                stages: &WHEN_LINKING_DRAW_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // An [Appmon] trait card for the link-cost trash.
    static APPCARD: CardDef = CardDef {
        number: "T-APPC",
        name: "Appcardmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        traits: &[crate::TypeTrait::APPMON],
        ..CardDef::EMPTY
    };
    // A link host with the [Appmon] trait.
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::APPMON],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 8;
        g.next_iid = 30;
        g
    }

    #[test]
    fn data_lines() {
        assert_eq!(CARD.app_fusion.len(), 12, "Q6303: all 12 ordered pairs");
        assert!(CARD.app_fusion.iter().all(|r| r.cost == 0));
        assert_eq!(
            CARD.digivolve.len(),
            2,
            "includes the printed rainbow form route"
        );
        assert_eq!(CARD.link.as_ref().map(|l| l.cost), Some(2));
        assert_eq!(CARD.link_dp, 3000);
        assert!(test_base_traits(&CARD).any(|t| t == "アプモン"));
    }

    // [On Play]: top security → hand, then Recovery — no decisions (both mandatory).
    #[test]
    fn on_play_adds_top_security_then_recovers() {
        let reg = Registry::new(vec![&CARD, &FILL]);
        let mut g = base_game();
        g.players[0].hand = vec!["BT25-036".into()];
        g.players[0].security = vec![
            SecCard::down("T-FILL".into()),
            SecCard::down("T-APPC".into()),
        ];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(c.memory, 8 - 5, "play cost 5 paid");
        assert_eq!(
            c.players[0].hand,
            vec!["T-APPC".to_string()],
            "the TOP security card (the Vec tail) went to the hand"
        );
        assert_eq!(
            c.players[0].security.len(),
            2,
            "one removed, then Recovery added one back on top"
        );
        assert_eq!(c.players[0].deck.len(), 2, "Recovery consumed the deck top");
    }

    // Q6302: with 0 security cards the add is skipped and Recovery still resolves.
    #[test]
    fn on_play_with_zero_security_still_recovers() {
        let reg = Registry::new(vec![&CARD, &FILL]);
        let mut g = base_game();
        g.players[0].hand = vec!["BT25-036".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(c.players[0].hand.is_empty(), "nothing to add");
        assert_eq!(
            c.players[0].security.len(),
            1,
            "Recovery still resolved (Q6302)"
        );
    }

    // [When Digivolving] (effect index 2): digivolving into Craftmon also adds top security to
    // hand, then Recovery +1.
    #[test]
    fn when_digivolving_adds_top_security_then_recovers() {
        static SRC3: CardDef = CardDef {
            number: "T-SRC3",
            name: "Src3mon",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SRC3, &FILL]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-SRC3"]));
        g.players[0].hand = vec!["BT25-036".into()];
        g.players[0].security = vec![
            SecCard::down("T-FILL".into()),
            SecCard::down("T-FILL".into()),
        ];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[],
        );
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|h| h == "T-FILL"),
            "the top security card went to the hand"
        );
        assert_eq!(
            c.players[0].security.len(),
            2,
            "one removed, then Recovery added one back on top"
        );
    }

    // [When Linking]: linking Craftmon onto an [Appmon] host — pay the hand trash, draw 2.
    #[test]
    fn when_linking_trashes_appmon_card_and_draws_two() {
        let reg = Registry::new(vec![&CARD, &FILL, &APPCARD, &HOST]);
        let mut g = base_game();
        g.memory = 5;
        g.players[0].battle.push(inst(1, &["T-HOST"]));
        g.players[0].hand = vec!["BT25-036".into(), "T-APPC".into(), "T-FILL".into()];
        g.players[0].deck = vec!["T-FILL".into(); 5];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Link {
            player: 0,
            source: LinkSource::Hand(0),
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { options, .. } => {
                    assert_eq!(
                        options,
                        vec!["T-APPC".to_string()],
                        "only the [Appmon] trait hand card is a trash candidate"
                    );
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 5 - 2, "the ＜Link＞ cost 2 was paid");
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(host.links().len(), 1, "Craftmon linked");
        assert!(
            c.players[0].trash.iter().any(|t| t == "T-APPC"),
            "cost card trashed"
        );
        assert_eq!(
            c.players[0].hand,
            vec![
                "T-FILL".to_string(),
                "T-FILL".to_string(),
                "T-FILL".to_string()
            ],
            "1 non-Appmon card kept + 2 drawn"
        );
    }

    // [When Linking] declined: no trash, no draw.
    #[test]
    fn when_linking_declined_is_a_no_op() {
        let reg = Registry::new(vec![&CARD, &FILL, &APPCARD, &HOST]);
        let mut g = base_game();
        g.memory = 5;
        g.players[0].battle.push(inst(1, &["T-HOST"]));
        g.players[0].hand = vec!["BT25-036".into(), "T-APPC".into()];
        g.players[0].deck = vec!["T-FILL".into(); 5];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Link {
            player: 0,
            source: LinkSource::Hand(0),
            target: 1,
        });
        assert_eq!(r, StepResult::AwaitDecision, "the by-cost gate");
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0].hand,
            vec!["T-APPC".to_string()],
            "nothing trashed or drawn"
        );
        assert!(c.players[0].trash.is_empty());
    }

    // [Security] O3: the security Craftmon fights the §13-1-8-3 battle (deleting the weaker
    // checker), is then played for free, and its [On Play] runs (0 security left → Recovery only).
    #[test]
    fn security_end_of_battle_play_then_on_play() {
        let reg = Registry::new(vec![&CARD, &FILL]);
        let mut g = base_game();
        g.turn_count = 3;
        g.players[0].battle.push(inst(1, &["T-FILL"])); // 3000 attacker
        g.players[1].security = vec![SecCard::down("BT25-036".into())];
        g.players[1].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the 3000 attacker lost the security battle to Craftmon (5000)"
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT25-036")),
            "Craftmon was played to its owner's field after the battle"
        );
        assert!(!c.players[1].trash.iter().any(|t| t == "BT25-036"));
        assert_eq!(
            c.players[1].security.len(),
            1,
            "[On Play]: the add was skipped (0 security), Recovery placed 1"
        );
        assert_eq!(c.players[1].deck.len(), 2);
    }
}
