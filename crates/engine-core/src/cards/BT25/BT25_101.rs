//! BT25-101 Divine Arms Version Ω（神の両腕・バージョンΩ） — Option / Black / use cost 3 / [TS] / C / link card.
//! [Effect]
//!   ＜Use Req. ([TS] trait)＞ (Specified cards let you ignore color requirements.)
//!   [Security] Activate this card's [Main] effects.
//!   [Main] By trashing 1 [TS] trait card from your hand, ＜Draw 2＞. After, you may link this
//!     card or 1 [TS] trait card from your trash to 1 of your Digimon on the field without paying
//!     the cost.
//! [Link DP] DP+4000
//! [Link Condition] ＜Link＞ [Vulcanusmon]: Cost 3 (Plug this card from the hand or battle area
//!   sideways into the specified Digimon in the battle area.)
//! [Link Effect] ＜Security A. +1＞ ＜Reboot＞ [All Turns] When this [Vulcanusmon] would leave the
//!   battle area, by trashing 1 of its link cards, it doesn't leave.
//! (ja) ≪使用条件《特徴「TS」》≫【セキュリティ】このカードの【メイン】効果を発揮する。【メイン】
//!   自分の手札から、特徴「TS」を持つカード1枚を破棄することで、≪2ドロー≫。さらに、このカードか、
//!   自分のトラッシュの特徴「TS」を持つカード1枚をエリアの自分のデジモン1体にコストを支払わず
//!   リンクできる。[リンクDP] DP+4000 [リンク条件]〈リンク〉「ウルカヌスモン」:コスト3
//!   [リンク中効果] ≪Sアタック+1≫≪再起動≫【お互いのターン】この「ウルカヌスモン」がバトルエリアを
//!   離れるとき、このデジモンのリンクカード1枚を破棄することで、離れない。
//! Q&A: Q6475, Q6476, Q6477, Q6478, Q6480, Q6479, Q6481.

use crate::card_query::catalog::bt25_101 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt25_101::LINK_CARD_PICK;
use crate::decision::prompt::catalog::bt25_101::LINK_HOST_PICK;
use crate::decision::prompt::catalog::bt25_101::PREVENT_GATE;
use crate::decision::prompt::catalog::bt25_101::TRASH_GATE;
use crate::decision::prompt::catalog::bt25_101::TRASH_PICK;

fn is_ts_card(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::bt25_101::TRAIT_EXACT_1.matches(&d)
}

fn use_requirement(card: &FieldCard<'_>) -> bool {
    is_ts_card(card)
}

/// A link-tail candidate: the card to link and where it links from.
#[derive(Clone, Copy)]
enum LinkFrom {
    /// The in-flight card itself.
    Slf,
    /// A trash card at this index → `Op::LinkCard { source: Trash(i), discount }`.
    Trash(usize),
}

/// The controller's field Digimon — battle ∪ breeding (Q6478) — whose CURRENT top satisfies
/// `card`'s `[Link Condition]`.
fn hosts_for(ctx: &Ctx, card: &CardId) -> Vec<Iid> {
    ctx.game
        .battle(ctx.controller)
        .chain(ctx.game.breeding(ctx.controller))
        .map(|i| i.iid())
        .filter(|iid| ctx.link_condition_ok(card, ctx.controller, iid))
        .collect()
}

const MAIN_BODY_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&TRASH_GATE),
    payment: CostPlan::One(CostPart::TrashHand {
        accept: |_, d| is_ts_card(&d),
        count: CostCardCount::Exact(1),
        auto_single: false,
        prompt: &TRASH_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        let p = ctx.controller;

        Ok(Outcome::then_sequence(
            vec![Op::Draw { player: p, n: 2 }],
            move |ctx, _applied| then_link(ctx),
        ))
    }),
});

/// "After, you may link this card or 1 [TS] trait card from your trash to 1 of your Digimon on the
/// field without paying the cost." Read on the trash the cost left, so the card it just trashed is
/// an ordinary candidate at its real index.
fn then_link(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let mut cands: Vec<(LinkFrom, CardId)> = Vec::new();
    if !hosts_for(ctx, &CARD.number.to_string()).is_empty() {
        cands.push((LinkFrom::Slf, CARD.number.to_string()));
    }
    for (i, c) in ctx.game.trash(p).iter().enumerate() {
        // Q6479: only a card that HAS <Link> can be linked; [TS] trait filter per the text.
        let Some(d) = ctx.registry.get(c) else {
            continue;
        };
        let Some(_) = &d.link() else {
            continue;
        };
        if is_ts_card(&d) && !hosts_for(ctx, c).is_empty() {
            cands.push((LinkFrom::Trash(i), c.clone()));
        }
    }
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let card_opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
    let zones = cands
        .iter()
        .map(|(from, _)| match from {
            LinkFrom::Slf => CardZone::Resolving,
            LinkFrom::Trash(_) => CardZone::Trash,
        })
        .collect();
    let Some((from, card)) = ctx
        .pick_from_cards_zoned_prompt(card_opts, zones, 0, 1, &LINK_CARD_PICK)?
        .first()
        .and_then(|&j| cands.get(j).cloned())
    else {
        return Ok(Outcome::Nothing);
    };
    let hosts = hosts_for(ctx, &card);
    let Some(host) = ctx
        .pick_from_iids_prompt(hosts, 1, 1, &LINK_HOST_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![match from {
        LinkFrom::Slf => Op::LinkThisCard { target: host },
        LinkFrom::Trash(i) => Op::LinkCardWithPayment {
            host,
            source: LinkCardSource::Trash(i),
            payment: Payment::WithoutPaying,
        },
    }]))
}

/// `[Link Effect] [All Turns]`: when this [Vulcanusmon] would leave the battle area, by trashing
/// 1 of its link cards, it doesn't leave. The box rides on the HOST's link scan;
/// dormant unless the host's current top is named Vulcanusmon.
static LINK_WOULD_LEAVE_PREVENT_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(host) = ctx.self_iid.clone() else {
            return false;
        };
        // "this [Vulcanusmon]" — the guard reads the host's CURRENT (effective) name.
        if !ctx.matches_name(&host, &query::NAME_EXACT_1) {
            return false;
        }
        // §15-7: the chosen link card is the processing cost.
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PREVENT_GATE),
        payment: CostPlan::One(CostPart::TrashLinks {
            host: CostPlacementHost::This,
            count: 1,
        }),
        benefit: &EffectStage::Replace(|_, _| Replace::PreventLeave),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT25-101",
    name: "神の両腕・バージョンΩ",
    card_type: CardType::Option,
    colors: &[Color::Black],
    play_cost: CardNumber::new(3),
    traits: &[crate::TypeTrait::TS],
    link: Some(LinkReq {
        min_level: None,
        traits: &[],
        name_exact: Some("ウルカヌスモン"),
        cost: 3,
        ..LinkReq::EMPTY
    }),
    link_dp: 4000,
    use_requirement: Some(use_requirement),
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
                "[Security] Activate this card's [Main] effects.",
                "【セキュリティ】このカードの【メイン】効果を発揮する。",
                "【安全區】發揮這張卡片的【主要】效果。",
                "【安防】发动此卡牌的【主要】效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] By trashing 1 [TS] trait card from your hand, ＜Draw 2＞. After, you may link this card or 1 [TS] trait card from your trash to 1 of your Digimon on the field without paying the cost.",
                "【メイン】自分の手札から、特徴「TS」を持つカード1枚を破棄することで、≪2ドロー≫。さらに、このカードか、自分のトラッシュの特徴「TS」を持つカード1枚をエリアの自分のデジモン1体にコストを支払わずリンクできる。",
                "【主要】從我方手牌中，廢除1張擁有「TS」特徵的卡片，《2抽》。而且，這張卡片、或1張我方廢卡區中擁有「TS」特徵的卡片不需耗費消耗值即可與我方1隻區域的數碼寶貝連線。",
                "【主要】可从我方的手牌中，丢弃1张拥有“TS”特征的卡牌，并《抽2张卡》。接着，可以不支付费用将此卡牌，或我方废弃区中1张拥有“TS”特征的卡牌与我方区域中1只数码宝贝链接。",
            ),
        },
        EffectText {
            passive: &[],
            id: "link-1",
            registrations: &[2],
            section: EffectSection::Link,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When this [Vulcanusmon] would leave the battle area, by trashing 1 of its link cards, it doesn't leave.",
                "【お互いのターン】この「ウルカヌスモン」がバトルエリアを離れるとき、このデジモンのリンクカード1枚を破棄することで、離れない。",
                "【雙方回合】此「伏爾坎獸」即將離開戰鬥區時，廢除1張此數碼寶貝的連線卡片，即不會離開。",
                "【双方的回合】当此“武尔坎努斯兽”将要离开战斗区时，可丢弃此数码宝贝的1张链接卡牌，并使其不会离开。",
            ),
        },
    ],
    effects: &[
        Effect::staged_option_use(StagedProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            stages: &MAIN_BODY_STAGES,
        }),
        Effect::staged(
            When::Security,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                stages: &MAIN_BODY_STAGES,
            },
        ),
        Effect::staged(
            When::WouldLeave,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Link,
                uses_per_turn: 0,
                condition: None,
                stages: &LINK_WOULD_LEAVE_PREVENT_STAGES,
            },
        ),
    ],
    persistent: &[
        // [Link Effect] <Security A. +1> <Reboot> — constant keywords on the HOST while linked.
        Persistent {
            active_at: ActiveAt::Link,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::Conditional {
                condition: |_| true,
                grants: &[
                    Modifier::Keyword(Property::SecurityAttack(1)),
                    Modifier::Keyword(Property::Reboot),
                ],
            },
        },
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static VULC: CardDef = CardDef {
        number: "T-VULC",
        name: "ウルカヌスモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        traits: &[crate::TypeTrait::OLYMPOS_XII, crate::TypeTrait::TS],
        ..CardDef::EMPTY
    };
    static TS3: CardDef = CardDef {
        number: "T-TS3",
        name: "Tsmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::TS],
        ..CardDef::EMPTY
    };
    // A [TS] link card in the trash (any-host condition, cost 2).
    static TSLINK: CardDef = CardDef {
        number: "T-TSLINK",
        name: "TSLinkmon",
        card_type: CardType::Option,
        colors: &[Color::Black],
        play_cost: CardNumber::new(2),
        traits: &[crate::TypeTrait::TS],
        link: Some(LinkReq {
            min_level: None,
            traits: &[],
            name: None,
            cost: 2,
            name_exact: None,
            in_text: None,
        }),
        link_dp: 1000,
        ..CardDef::EMPTY
    };
    // A p1 Tamer whose [Main] deletes iid 5 (the B3 killer fixture).
    static KILLER: CardDef = CardDef {
        number: "T-KILLER",
        name: "Killermon",
        card_type: CardType::Tamer,
        colors: &[Color::Black],
        play_cost: CardNumber::new(2),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(5),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    static BREEDING_EGG: CardDef = CardDef {
        number: "T-LINK-EGG",
        name: "LinkEgg",
        card_type: CardType::DigiEgg,
        colors: &[Color::Black],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn reg() -> Registry {
        Registry::new(vec![
            &CARD,
            &VULC,
            &TS3,
            &TSLINK,
            &KILLER,
            &FILL,
            &BREEDING_EGG,
        ])
    }

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 60;
        g
    }

    // [Main]: trash a [TS] hand card → draw 2 → self-link onto the [Vulcanusmon] host for free.
    // The self candidate exists ONLY because the host is named Vulcanusmon (the [Link Condition]).
    #[test]
    fn main_trashes_draws_then_self_links_to_vulcanusmon() {
        let reg = reg();
        let mut g = game();
        g.players[0].hand = vec!["BT25-101".into(), "T-TS3".into()];
        g.players[0].battle.push(inst(5, &["T-VULC"]));
        g.players[0].deck = vec!["T-FILL".into(); 4];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        // trash gate
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![0])),
            StepResult::AwaitDecision
        ); // trash T-TS3
        assert_eq!(
            e.answer_choice(Answer::Bool(true)),
            StepResult::AwaitDecision
        ); // link gate
        // Link-card pick: only the self candidate (T-TS3 has no [Link] box, Q6479).
        match e.decision().expect("card pick").kind.selection_kind() {
            DecisionKind::ChooseCards { options, .. } => {
                assert_eq!(
                    options,
                    &vec!["BT25-101".to_string()],
                    "self is the sole candidate"
                );
            }
            other => panic!("expected ChooseCards, got {other:?}"),
        }
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![0])),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![5])), StepResult::Idle); // host pick
        let c = e.committed();
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-TS3".to_string()),
            "the [TS] card was trashed"
        );
        assert_eq!(c.players[0].hand.len(), 2, "＜Draw 2＞ drew two");
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 5)
            .expect("host");
        assert_eq!(
            host.links(),
            vec!["BT25-101".to_string()],
            "self-linked to the Vulcanusmon"
        );
        assert_eq!(c.memory, 10 - 3, "only the use cost 3 was paid");
        // The link persistents are live on the host.
        assert!(crate::has_keyword(c, &reg, 5, Property::SecurityAttack(1)));
        assert!(crate::has_keyword(c, &reg, 5, Property::Reboot));
    }

    // [Main] with a NON-Vulcanusmon host: the self candidate is excluded (its [Link Condition]
    // fails), but a [TS] link card in the trash (any-host condition) still links for free.
    #[test]
    fn main_links_ts_card_from_trash_when_self_condition_fails() {
        let reg = reg();
        let mut g = game();
        g.players[0].hand = vec!["BT25-101".into(), "T-TS3".into()];
        g.players[0].battle.push(inst(5, &["T-TS3"])); // NOT a Vulcanusmon
        g.players[0].trash = vec!["T-TSLINK".into()];
        g.players[0].deck = vec!["T-FILL".into(); 4];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        // trash gate
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![0])),
            StepResult::AwaitDecision
        ); // trash T-TS3
        assert_eq!(
            e.answer_choice(Answer::Bool(true)),
            StepResult::AwaitDecision
        ); // link gate
        match e.decision().expect("card pick").kind.selection_kind() {
            DecisionKind::ChooseCards { options, .. } => {
                assert_eq!(
                    options,
                    &vec!["T-TSLINK".to_string()],
                    "self excluded (host isn't [Vulcanusmon]); the trash [TS] link card offered"
                );
            }
            other => panic!("expected ChooseCards, got {other:?}"),
        }
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![0])),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![5])), StepResult::Idle); // host pick
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 5)
            .expect("host");
        assert_eq!(
            host.links(),
            vec!["T-TSLINK".to_string()],
            "linked from the trash for free"
        );
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"BT25-101".to_string()),
            "the used Option itself was trashed (§9-1-5 — it did not link)"
        );
        assert_eq!(c.memory, 10 - 3, "no link cost paid");
    }

    #[test]
    fn trash_link_uses_the_card_just_paid_and_can_land_in_breeding() {
        let reg = reg();
        for (breeding, host_card) in [(false, "T-TS3"), (true, "T-TS3"), (true, "T-LINK-EGG")] {
            let mut g = game();
            g.players[0].hand = vec!["BT25-101".into(), "T-TSLINK".into()];
            g.players[0].deck = vec!["T-FILL".into(); 4];
            if breeding {
                g.players[0].breeding.push(inst(5, &[host_card]));
            } else {
                g.players[0].battle.push(inst(5, &[host_card]));
            }
            let mut e = Engine::new(g, &reg);
            assert_eq!(
                e.act(Action::UseOption {
                    player: 0,
                    hand_idx: 0
                }),
                StepResult::AwaitDecision
            );

            assert_eq!(
                e.answer_choice(Answer::Indices(vec![0])),
                StepResult::AwaitDecision
            );
            assert_eq!(e.game().players[0].trash, vec!["T-TSLINK".to_string()]);
            assert_eq!(
                e.answer_choice(Answer::Bool(true)),
                StepResult::AwaitDecision
            );
            match e.decision().unwrap().kind.selection_kind() {
                DecisionKind::ChooseCards { options, zones, .. } => {
                    assert_eq!(options, &vec!["T-TSLINK".to_string()]);
                    assert_eq!(zones, &vec![CardZone::Trash]);
                }
                other => panic!("expected the actual trash card, got {other:?}"),
            }
            e = Engine::restore(e.snapshot(), &reg);
            assert_eq!(
                e.answer_choice(Answer::Indices(vec![0])),
                StepResult::AwaitDecision
            );
            assert_eq!(e.answer_choice(Answer::Iids(vec![5])), StepResult::Idle);
            let side = &e.committed().players[0];
            let host = side
                .battle
                .iter()
                .chain(side.breeding.iter())
                .find(|i| i.iid == 5)
                .unwrap();
            assert_eq!(host.links(), vec!["T-TSLINK".to_string()]);
            assert_eq!(side.trash, vec!["BT25-101".to_string()]);
            assert_eq!(side.hand, vec!["T-FILL".to_string(); 2]);
            assert_eq!(e.committed().memory, 7, "only the Option use cost");
            if host_card == "T-LINK-EGG" {
                assert!(
                    !crate::has_dp(e.committed(), &reg, 5),
                    "Q6480: link DP does not give an egg DP"
                );
            }
        }
    }

    // Q6475: declining the "by" cost skips the WHOLE [Main] — no draw, no link offer.
    #[test]
    fn declining_the_trash_cost_does_nothing() {
        let reg = reg();
        let mut g = game();
        g.players[0].hand = vec!["BT25-101".into(), "T-TS3".into()];
        g.players[0].battle.push(inst(5, &["T-VULC"]));
        g.players[0].deck = vec!["T-FILL".into(); 4];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle); // decline the by-cost
        let c = e.committed();
        assert_eq!(
            c.players[0].hand,
            vec!["T-TS3".to_string()],
            "no trash, no draw"
        );
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 5)
            .expect("host");
        assert!(host.links().is_empty(), "the link clause never ran (Q6475)");
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"BT25-101".to_string()),
            "the Option was trashed"
        );
    }

    // [Security] (effect index 1): the checked card activates its [Main] — the by-cost trash plus
    // ＜Draw 2＞. The trashed [TS] card has no [Link] box and the trash is otherwise empty, so the
    // "After" clause finds no candidate because there is no legal host.
    #[test]
    fn security_activates_main_trash_and_draw() {
        let reg = reg();
        let mut g = game();
        g.turn = 1;
        g.memory = -5; // P0-VIEW axis: player 1 acts → negative
        g.players[1].battle.push(inst(9, &["T-FILL"]));
        g.players[0].security = vec![SecCard::down("BT25-101".into())];
        g.players[0].hand = vec!["T-TS3".into()];
        g.players[0].deck = vec!["T-FILL".into(); 4];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 9,
                target: crate::AttackTargetData::Player,
            },
            &[
                Answer::Optional(Some(Box::new(Answer::Indices(vec![0])))), // trash T-TS3
            ],
        );
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-TS3"),
            "the [TS] hand card paid the by-cost"
        );
        assert_eq!(
            c.players[0].hand.len(),
            2,
            "＜Draw 2＞ (the cost card left the hand first)"
        );
        assert_eq!(c.players[0].deck.len(), 2, "…taken off the deck");
        assert!(
            c.players[0].trash.iter().any(|x| x == "BT25-101"),
            "§13-1-8-4: the checked Option went to the trash — it never became a link card"
        );
        assert_eq!(c.memory, -5, "a [Security] resolution costs nothing");
    }

    #[test]
    fn security_distinguishes_this_card_from_a_same_named_trash_card() {
        let reg = reg();
        for selected in [0, 1] {
            let mut g = game();
            g.turn = 1;
            g.memory = -5;
            g.players[1].battle.push(inst(9, &["T-FILL"]));
            g.players[0].battle.push(inst(5, &["T-VULC"]));
            g.players[0].security = vec![SecCard::down("BT25-101".into())];
            g.players[0].hand = vec!["BT25-101".into()];
            g.players[0].deck = vec!["T-FILL".into(); 4];
            let mut e = Engine::new(g, &reg);
            assert_eq!(
                e.act(Action::Attack {
                    attacker: 9,
                    target: crate::AttackTargetData::Player
                }),
                StepResult::AwaitDecision
            );

            assert_eq!(
                e.answer_choice(Answer::Indices(vec![0])),
                StepResult::AwaitDecision
            );
            assert_eq!(e.game().players[0].hand.len(), 2);
            assert_eq!(e.game().players[0].trash, vec!["BT25-101".to_string()]);
            assert_eq!(
                e.answer_choice(Answer::Bool(true)),
                StepResult::AwaitDecision
            );
            match e.decision().unwrap().kind.selection_kind() {
                DecisionKind::ChooseCards { options, zones, .. } => {
                    assert_eq!(options, &vec!["BT25-101".to_string(); 2]);
                    assert_eq!(zones, &vec![CardZone::Resolving, CardZone::Trash]);
                }
                other => panic!("expected distinct sources, got {other:?}"),
            }
            e = Engine::restore(e.snapshot(), &reg);
            assert_eq!(
                e.answer_choice(Answer::Indices(vec![selected])),
                StepResult::AwaitDecision
            );
            assert_eq!(e.answer_choice(Answer::Iids(vec![5])), StepResult::Idle);
            assert_eq!(
                e.committed().players[0].battle[0].links(),
                vec!["BT25-101".to_string()]
            );
            assert_eq!(e.committed().players[0].trash, vec!["BT25-101".to_string()]);
            assert_eq!(e.committed().memory, -5);
            let expected = if selected == 0 {
                Zone::BattleArea
            } else {
                Zone::Trash
            };
            assert!(e.events().iter().any(|event| matches!(event,
                crate::ClientEvent::SecurityCardMoved { card, to, .. }
                    if card == "BT25-101" && *to == expected
            )));
        }
    }

    // [Link Effect][All Turns]: the linked box prevents the Vulcanusmon host's deletion by
    // trashing 1 of its link cards (here: Divine Arms itself — self-consuming, §15-4-4).
    #[test]
    fn link_box_prevents_host_leave_by_trashing_a_link() {
        let reg = reg();
        let mut g = game();
        g.turn = 1;
        g.memory = -10; // P0-view axis: p1 acts
        g.players[1].battle.push(inst(1, &["T-KILLER"]));
        let mut host = inst(5, &["T-VULC"]);
        *host.links_mut() = vec!["BT25-101".into()];
        g.players[0].battle.push(host);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true)); // the prevent gate
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 5)
            .expect("host survived");
        assert!(
            host.links().is_empty(),
            "the link card was trashed as the cost"
        );
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"BT25-101".to_string()),
            "it reached the trash"
        );
    }

    // "this [Vulcanusmon]": a host NOT currently named Vulcanusmon gets no protection — the box
    // is dormant and the deletion goes through without any decision.
    #[test]
    fn link_box_dormant_on_a_non_vulcanusmon_host() {
        let reg = reg();
        let mut g = game();
        g.turn = 1;
        g.memory = -10;
        g.players[1].battle.push(inst(1, &["T-KILLER"]));
        let mut host = inst(5, &["T-TS3"]); // not a Vulcanusmon
        *host.links_mut() = vec!["BT25-101".into()];
        g.players[0].battle.push(host);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::Idle,
            "no prevent gate — the guard is dormant"
        );
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 5),
            "the non-[Vulcanusmon] host was deleted"
        );
    }
}
