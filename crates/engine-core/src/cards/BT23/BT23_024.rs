//! BT23-024 Poseidomon（ポセイドモン） — Digimon / Blue·White / Lv.6 / DP 12000 / play 12 / God/Appmon / God /
//!   [Invincible].
//! Digivolve: 青 Lv.5から4; 全 極から4 (rainbow circle; no color restriction).
//! [Special Digivolution Condition]
//!   [App Fusion] [Oujamon] & [Beautymon]: Cost 0
//!   (If 2 such cards are linked together, stack the link card on top and digivolve.)
//! [Effect]
//!   ＜Evade＞ ＜Link +1＞ (Add 1 to this Digimon's maximum links.)
//!   [When Digivolving] [When Attacking] You may link 1 Digimon card with the [Appmon] trait from
//!     your hand or this Digimon's digivolution cards to this Digimon without paying the cost.
//!   [All Turns] [Once Per Turn] When this Digimon gets linked, by unsuspending it, other than
//!     their highest play cost Digimon, none of your opponent's Digimon can suspend until their
//!     turn ends.
//! [Inherited] (none)  [Security] (none)
//!
//! References: Q5246, Q5247-Q5252, Q6025, Q6026, §15-7.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt23_024::LINK_GATE;
use crate::decision::prompt::catalog::bt23_024::LINK_PICK;
use crate::decision::prompt::catalog::bt23_024::UNSUSPEND_GATE;

/// A Digimon card with the [Appmon] trait (the link-effect source; Q5246's ＜Link＞ gate is
/// `link_condition_ok`).
fn appmon_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && crate::card_query::catalog::bt23_024::TRAIT_EXACT_1.matches(&d)
}

/// `[When Digivolving]`/`[When Attacking]`: link 1 [Appmon] Digimon card (hand / own digivolution
/// cards) onto THIS Digimon for free.
fn link_appmon_free(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let p = ctx.controller;

    let mut cands: Vec<(LinkCandidate, CardId)> = Vec::new();
    {
        for (i, c) in ctx.game.own_hand().iter().enumerate() {
            if ctx.registry.get(c).is_some_and(appmon_digimon) && ctx.link_condition_ok(c, p, &me) {
                cands.push((LinkCandidate::Hand(i), c.clone()));
            }
        }
    }
    if let Some(inst) = ctx.game.instance(&me) {
        for (si, source_id, _d) in inst.under_cards_with_ids(ctx.registry) {
            let c = &source_id.to_string();
            if ctx.registry.get(c).is_some_and(appmon_digimon) && ctx.link_condition_ok(c, p, &me) {
                cands.push((LinkCandidate::OwnStack(si), c.clone()));
            }
        }
    }
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&LINK_GATE, |ctx| {
        let requests: Vec<_> = cands.iter().map(|(source, _)| source.clone()).collect();
        let Some((_, source)) = ctx
            .choose_link_sources_prompt(ctx.self_iid.clone(), &requests, (1, 1), &LINK_PICK)?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };

        Ok(Outcome::Sequence(vec![Op::LinkCardWithPayment {
            host: me,
            source,
            payment: Payment::WithoutPaying, // 「コストを支払わずに」
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// `[All Turns][OPT]` `When::AnyLinked` (gate host == self): by unsuspending this Digimon, lock the
/// opponent's non-highest-play-cost Digimon out of suspending until their turn ends (N5).
const SELF_LINKED_SUSPEND_LOCK_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Event::Linked { ref members } = ctx.event.clone() else {
            return false;
        };
        let Some(host) = ctx
            .self_iid
            .clone()
            .clone()
            .filter(|host| members.iter().any(|m| m.host == *host))
        else {
            return false;
        };
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        if host != me {
            return false; // "when THIS Digimon gets linked"
        }
        // §15-7 "by unsuspending it" — payable only while suspended (optional; fail-closed).
        if !is_suspended(ctx.game, me) {
            return false;
        }
        // "until their turn ends": on your turn the opponent's turn is NEXT (turn_count + 1); fired on
        // their own turn it ends with the CURRENT count. (The engine also clears at their handover.)

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&UNSUSPEND_GATE),
        payment: CostPlan::One(CostPart::UnsuspendSelf),
        benefit: &EffectStage::Process(|ctx, _input| {
            let until = if ctx.game.turn() == ctx.controller {
                ctx.game.turn_count().saturating_add(1)
            } else {
                ctx.game.turn_count()
            };

            Ok(Outcome::Sequence(vec![
                Op::SetOpponentCantSuspendExceptHighestCost {
                    player: 1 - ctx.controller,
                    until: crate::TurnEnd::at(until),
                },
            ]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT23-024",
    name: "ポセイドモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue, Color::White],
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // Printed rainbow circle: any-color 極, cost 4. Form is a trait.
        DigivolveReq {
            traits: &["極"],
            cost: 4,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::INVINCIBLE],
    attribute: Attribute::God,
    form: Form::AppGod,
    app_fusion: &[
        AppFusionReq {
            link_card: "ビューティモン",
            from_name: "オウジャモン",
            cost: 0,
        },
        AppFusionReq {
            link_card: "オウジャモン",
            from_name: "ビューティモン",
            cost: 0,
        },
    ],
    properties: &[Property::Evade, Property::LinkPlus(1)],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving] [When Attacking]",
                "【進化時】【アタック時】",
                "【進化時】【攻擊時】",
                "【进化时】【攻击时】",
            )),
            text: PromptText::new(
                "[When Digivolving] [When Attacking] You may link 1 Digimon card with the [Appmon] trait from your hand or this Digimon's digivolution cards to this Digimon without paying the cost.",
                "【進化時】【アタック時】自分の手札かこのデジモンの進化元から、特徴に「アプモン」を持つデジモンカード1枚をこのデジモンにコストを支払わずにリンクできる。",
                "【進化時】【攻擊時】從我方手牌中或從此數碼寶貝的進化元中，1張擁有「APP獸」特徵的數碼寶貝卡不需耗費消耗值即可與此數碼寶貝連線。",
                "【进化时】【攻击时】可以从我方手牌中或此数码宝贝的进化源中，不支付费用将1张拥有“应用兽”特征的数码宝贝卡牌与此数码宝贝链接。",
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
                "[All Turns] [Once Per Turn] When this Digimon gets linked, by unsuspending it, other than their highest play cost Digimon, none of your opponent's Digimon can suspend until their turn ends.",
                "【お互いのターン】[ターンに1回]このデジモンがリンクしたとき、このデジモンをアクティブにすることで、相手のターン終了まで、最も登場コストの高い相手のデジモン以外の相手のデジモン全てはレストできない。",
                "【雙方回合】［每回合1次］此數碼寶貝連線時，將此數碼寶貝置為活動狀態，在對方回合結束前，對方全數登場消耗值最高的數碼寶貝以外的數碼寶貝無法休息。",
                "【双方的回合】[每回合1次]当此数码宝贝进行链接时，可将此数码宝贝转换为活跃状态，直到对方的回合结束为止，对方登场费用最高的数码宝贝以外的所有数码宝贝无法转换为休息状态。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| link_appmon_free(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| link_appmon_free(ctx),
            },
        ),
        Effect::staged(
            When::AnyLinked,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                stages: &SELF_LINKED_SUSPEND_LOCK_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // An Appmon link card with an unconditional ＜Link＞ box.
    static APP: CardDef = CardDef {
        number: "T-APP",
        name: "Appmon0",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::APPMON],
        link: Some(LinkReq {
            min_level: None,
            traits: &[],
            name: None,
            cost: 0,
            name_exact: None,
            in_text: None,
        }),
        ..CardDef::EMPTY
    };
    static OPP5: CardDef = CardDef {
        number: "T-OPP5",
        name: "Opp5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    #[test]
    fn data_lines() {
        assert_eq!(CARD.app_fusion.len(), 2);
        let pairs: Vec<(&str, &str)> = CARD
            .app_fusion
            .iter()
            .map(|r| (r.from_name, r.link_card))
            .collect();
        assert!(pairs.contains(&("オウジャモン", "ビューティモン")));
        assert!(pairs.contains(&("ビューティモン", "オウジャモン")));
        assert!(CARD.properties.contains(&Property::Evade));
        assert!(CARD.properties.contains(&Property::LinkPlus(1)));
        assert!(
            CARD.link.is_none(),
            "Poseidomon has no [Link Condition] of its own"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Blue] && r.level == Some(5) && r.cost == 4)
        );
    }

    // AnyLinked (suspended): pay the unsuspend → the N5 board lock lands on the opponent.
    #[test]
    fn getting_linked_unsuspends_and_sets_suspend_lock() {
        let reg = Registry::new(vec![&CARD, &APP, &OPP5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT23-024"], true)); // SUSPENDED — can pay the cost
        g.players[0].hand = vec!["T-APP".into()];
        g.players[1].battle.push(inst(10, &["T-OPP5"], false));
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
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| !i.suspended),
            "Poseidomon unsuspended (the §15-7 cost)"
        );
        assert_eq!(
            c.opp_cant_suspend_except_highest,
            Some((1, 7)),
            "the N5 lock is live on the opponent until their turn ends (turn_count 6 + 1)"
        );
    }

    // AnyLinked while UNSUSPENDED: the cost is unpayable → no lock.
    #[test]
    fn unpayable_cost_means_no_lock() {
        let reg = Registry::new(vec![&CARD, &APP, &OPP5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT23-024"], false)); // unsuspended — can't pay
        g.players[0].hand = vec!["T-APP".into()];
        g.players[1].battle.push(inst(10, &["T-OPP5"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Link {
            player: 0,
            source: LinkSource::Hand(0),
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.links().iter().any(|l| l == "T-APP")),
            "the link itself still happened"
        );
        assert_eq!(
            c.opp_cant_suspend_except_highest, None,
            "no lock — the unsuspend cost was unpayable"
        );
    }

    // [When Digivolving]: link an [Appmon] from hand onto Poseidomon for free, on digivolve.
    #[test]
    fn when_digivolving_links_appmon_free() {
        static SRC5: CardDef = CardDef {
            number: "T-SRC5",
            name: "Src5mon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(5),
            dp: CardNumber::new(8000),
            play_cost: CardNumber::new(8),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SRC5, &APP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 12;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-SRC5"], false));
        g.players[0].hand = vec!["BT23-024".into(), "T-APP".into()];
        g.players[0].deck = vec!["T-SRC5".into(); 3]; // §8-1-3 digivolve draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(
            host.stack_top().map(String::as_str),
            Some("BT23-024"),
            "digivolved"
        );
        assert!(
            host.links().iter().any(|l| l == "T-APP"),
            "the [Appmon] linked onto Poseidomon for free while digivolving"
        );
    }

    // [When Attacking]: link an [Appmon] from hand onto Poseidomon for free mid-attack.
    #[test]
    fn when_attacking_links_appmon_free() {
        let reg = Registry::new(vec![&CARD, &APP, &OPP5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT23-024"], false));
        g.players[0].hand = vec!["T-APP".into()];
        g.players[1].security = vec!["T-OPP5".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.links().iter().any(|l| l == "T-APP")),
            "the [Appmon] linked onto Poseidomon for free while attacking"
        );
    }
}
