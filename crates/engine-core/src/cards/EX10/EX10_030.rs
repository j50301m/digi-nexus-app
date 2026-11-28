//! EX10-030 Cometmon（コメットモン） — Digimon / Black·Yellow / Lv.5 / DP 8000 / play cost 8 / Ult./Appmon /
//!   Navi / [Astronomy]/[Leviathan].
//! Digivolve: 黒黄 Lv.4から4; 全 超から4 (rainbow circle; no color restriction).
//! [Special Digivolution Condition]
//!   [App Fusion] [Warpmon] & [Weatherdramon]: Cost 0
//!   (If 2 such cards are linked together, stack the link card on top and digivolve.)
//! [Effect]
//!   ＜Collision＞
//!   [On Play] [When Digivolving] You may link 1 level 4 or lower Digimon card from your hand or
//!     this Digimon's digivolution cards to this Digimon without paying the cost.
//!   [All Turns] [Once Per Turn] When effects trash any of this Digimon's link cards, 1 of your
//!     opponent's Digimon gets -8000 DP for the turn.
//! [Link DP] +4000 DP
//! [Link Condition] ＜Link＞ [Appmon] trait: Cost 3
//! [Link Effect]
//!   [All Turns] [Once Per Turn] When this Digimon would leave the battle area, by trashing 1 of
//!     its link cards, it doesn't leave.
//!
//! References: Q5086, Q5087, Q5088, Q5089, §16-30.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex10_030::DEBUFF_PICK;
use crate::decision::prompt::catalog::ex10_030::LINK_GATE;
use crate::decision::prompt::catalog::ex10_030::LINK_PICK;
use crate::decision::prompt::catalog::ex10_030::PREVENT_GATE;

/// A level-4-or-lower Digimon card (the free-link candidate; Q5087's ＜Link＞ gate is
/// `link_condition_ok`).
fn le4_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon && d.printed_level().matches(|l| l <= 4)
}

/// `[On Play]`/`[When Digivolving][OPT]`: link 1 Lv.4-or-lower Digimon card (hand / own digivolution
/// cards) onto THIS Digimon for free — the BT23-022 `link_le4_free` idiom, Q5087 ＜Link＞ gate.
fn link_le4_free(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let p = ctx.controller;

    let mut cands: Vec<(LinkCandidate, CardId)> = Vec::new();
    {
        for (i, c) in ctx.game.own_hand().iter().enumerate() {
            if ctx.registry.get(c).is_some_and(le4_digimon) && ctx.link_condition_ok(c, p, &me) {
                cands.push((LinkCandidate::Hand(i), c.clone()));
            }
        }
    }
    if let Some(inst) = ctx.game.instance(&me) {
        for (si, source_id, _d) in inst.under_cards_with_ids(ctx.registry) {
            let c = &source_id.to_string();
            if ctx.registry.get(c).is_some_and(le4_digimon) && ctx.link_condition_ok(c, p, &me) {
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

/// NEW-1 `[All Turns][Once Per Turn]` `When::LinkCardsTrashed` (subject-keyed to THIS host — no host
/// gate needed): 1 opponent Digimon gets -8000 DP for the turn.
fn link_trashed_debuff(ctx: &Ctx) -> RunResult {
    let Some(target) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ModifyDp {
        iid: target,
        delta: -8000,
        duration: Duration::ThisTurn,
    }]))
}

/// `[Link Effect] [All Turns][Once Per Turn]`: when this Digimon (the HOST) would leave the battle
/// area, by trashing 1 of its link cards, it doesn't leave (B3, BT25-101 idiom).
static LINK_WOULD_LEAVE_PREVENT_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Event::WouldLeave { iid, .. } = ctx.event.clone() else {
            return false;
        };
        let Some(host) = ctx.self_iid.clone() else {
            return false;
        };
        // "when THIS Digimon would leave" — the `WouldLeave` poll also visits other instances (the M7
        // board sweep); only the host carrying this link card acts, else the [Once Per Turn] would burn.
        if iid != host {
            return false;
        }
        // §15-7-2 card-layer optionality. The cost is always payable: this box lives on one of the
        // host's link cards, so the host holds ≥1 link card.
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
    number: "EX10-030",
    name: "コメットモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Yellow],
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // Printed rainbow circle: any-color 超, cost 4. Form is a trait.
        DigivolveReq {
            traits: &["超"],
            cost: 4,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::ASTRONOMY, crate::TypeTrait::LEVIATHAN],
    attribute: Attribute::Navi,
    form: Form::AppUltimate,
    app_fusion: &[
        AppFusionReq {
            link_card: "ウェザドラモン",
            from_name: "ワープモン",
            cost: 0,
        },
        AppFusionReq {
            link_card: "ワープモン",
            from_name: "ウェザドラモン",
            cost: 0,
        },
    ],
    link: Some(LinkReq {
        min_level: None,
        traits: &["アプモン"],
        name: None,
        cost: 3,
        name_exact: None,
        in_text: None,
    }),
    link_dp: 4000,
    properties: &[Property::Collision],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] You may link 1 level 4 or lower Digimon card from your hand or this Digimon's digivolution cards to this Digimon without paying the cost.",
                "【登場時】【進化時】自分の手札かこのデジモンの進化元から、Lv.4以下のデジモンカード1枚をこのデジモンにコストを支払わずにリンクできる。",
                "【登場時】【進化時】從我方手牌中或此數碼寶貝的進化元中，1張Lv.4以下的數碼寶貝卡不需耗費消耗值即可與此數碼寶貝連線。",
                "【登场时】【进化时】可以从我方手牌中或此数码宝贝的进化源中，不支付费用将1张等级不高于Lv.4的数码宝贝卡牌与此数码宝贝链接。",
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
                "[All Turns] [Once Per Turn] When effects trash any of this Digimon's link cards, 1 of your opponent's Digimon gets -8000 DP for the turn.",
                "【お互いのターン】[ターンに1回]このデジモンのリンクカードが効果で破棄されたとき、ターン終了まで、相手のデジモン1体をDP-8000。",
                "【雙方回合】［每回合1次］此數碼寶貝的連線卡片因效果而被廢除時，在回合結束前，對方1隻數碼寶貝的DP值-8000。",
                "【双方的回合】[每回合1次]当此数码宝贝的链接卡牌因效果被丢弃时，直到回合结束为止，对方1只数码宝贝的DP-8000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "link-1",
            registrations: &[3],
            section: EffectSection::Link,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When this Digimon would leave the battle area, by trashing 1 of its link cards, it doesn't leave.",
                "【お互いのターン】[ターンに1回]このデジモンがバトルエリアを離れるとき、このデジモンのリンクカード1枚を破棄することで、離れない。",
                "【雙方回合】［每回合1次］此數碼寶貝即將離開戰鬥區時，廢除1張此數碼寶貝的連線卡片，即不會離開。",
                "【双方的回合】[每回合1次]当此数码宝贝将要离开战斗区时，可丢弃此数码宝贝的1张链接卡牌，并使其不会离开。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| link_le4_free(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| link_le4_free(ctx),
            },
        ),
        Effect::new(
            When::LinkCardsTrashed,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| link_trashed_debuff(ctx),
            },
        ),
        Effect::staged(
            When::WouldLeave,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Link,
                uses_per_turn: 1,
                condition: None,
                stages: &LINK_WOULD_LEAVE_PREVENT_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A plain Appmon link card (has a ＜Link＞ box so `link_condition_ok`/`le4_digimon` pass).
    static LINK: CardDef = CardDef {
        number: "T-LINK",
        name: "T-LINK",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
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
    // An opponent Digimon (the -8000 debuff target).
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "T-OPP",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // A p0 Tamer whose [Main] trashes link-card index 0 off battle iid 1 (drives NEW-1).
    static LINK_TRASHER: CardDef = CardDef {
        number: "T-LTRASH",
        name: "T-LTRASH",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        play_cost: CardNumber::new(2),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::TrashLinkAt {
                            iid: ctx.game.test_reference(1),
                            index: 0,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    // A p0 [Main] Option that deletes iid 1 (opens the WouldLeave prevent window by effect).
    static DEL: CardDef = CardDef {
        number: "T-DEL",
        name: "T-DEL",
        card_type: CardType::Option,
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                    iid: ctx.game.test_reference(1),
                }]))
            },
        })],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], links: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
            .with_links(links.iter().map(|c| c.to_string()).collect())
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 40;
        g
    }

    #[test]
    fn data_lines() {
        assert_eq!(CARD.app_fusion.len(), 2);
        let pairs: Vec<(&str, &str)> = CARD
            .app_fusion
            .iter()
            .map(|r| (r.from_name, r.link_card))
            .collect();
        assert!(pairs.contains(&("ワープモン", "ウェザドラモン")));
        assert!(pairs.contains(&("ウェザドラモン", "ワープモン")));
        assert!(CARD.properties.contains(&Property::Collision));
        assert_eq!(CARD.link_dp, 4000);
        assert!(
            CARD.link
                .as_ref()
                .is_some_and(|l| l.traits == ["アプモン"] && l.cost == 3)
        );
        assert!(
            test_base_traits(&CARD).any(|t| t == "アプモン"),
            "linkable as an Appmon for App Fusion"
        );
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "dual-colour = OR lines"
        );
        assert!(
            CARD.digivolve
                .iter()
                .filter(|r| !r.colors.is_empty())
                .all(|r| r.cost == 4 && r.level == Some(4))
        );
    }

    // box #0 [On Play]: playing Cometmon may free-link a ≤Lv.4 Digimon from the hand.
    #[test]
    fn on_play_links_le4_from_hand_free() {
        let reg = Registry::new(vec![&CARD, &LINK]);
        let mut g = base();
        g.players[0].hand = vec!["EX10-030".into(), "T-LINK".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Optional(Some(Box::new(Answer::Indices(vec![0]))))],
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("EX10-030")
                    && i.links().contains(&"T-LINK".to_string())),
            "the hand card was linked onto the played Cometmon for free"
        );
        assert!(!c.players[0].hand.iter().any(|x| x == "T-LINK"));
    }

    // box #1 [When Digivolving]: the same free link, reached by a real digivolve (Black Lv.4: 4).
    #[test]
    fn when_digivolving_links_le4_from_hand_free() {
        // A black Lv.4 source, so the §4-24 Black OR-line accepts it.
        static SRC4: CardDef = CardDef {
            number: "T-SRC4",
            name: "Src4mon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(4),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &LINK, &SRC4]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-SRC4"], &[]));
        g.players[0].hand = vec!["EX10-030".into(), "T-LINK".into()];
        g.players[0].deck = vec!["T-SRC4".into()]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Optional(Some(Box::new(Answer::Indices(vec![0]))))],
        );
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("the digivolved host");
        assert_eq!(host.stack_top().map(String::as_str), Some("EX10-030"));
        assert!(
            host.links().contains(&"T-LINK".to_string()),
            "[When Digivolving] linked the hand card for free"
        );
    }

    // NEW-1: when an effect trashes one of Cometmon's link cards, 1 opponent Digimon gets -8000.
    #[test]
    fn link_trashed_gives_opp_minus_8000() {
        let reg = Registry::new(vec![&CARD, &LINK, &LINK_TRASHER, &OPP]);
        let mut g = base();
        let mut host = inst(1, &["EX10-030"], &["T-LINK"]);
        host.suspended = false;
        g.players[0].battle.push(host);
        g.players[0].battle.push(inst(2, &["T-LTRASH"], &[]));
        g.players[1].battle.push(inst(10, &["T-OPP"], &[]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 12 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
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
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.links().is_empty()),
            "the link card was trashed"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 10),
            1000,
            "the opponent Digimon lost 8000 DP (9000 -> 1000) for the turn"
        );
    }

    // [Link Effect] would-leave prevent: while Cometmon is a link card on a host, a deletion of the
    // host is bought off by trashing 1 of the host's link cards.
    #[test]
    fn link_effect_prevents_host_leave() {
        let reg = Registry::new(vec![&CARD, &LINK, &DEL]);
        let mut g = base();
        // Host holds Cometmon (as a link card) + a plain link card; getting deleted by T-DEL.
        g.players[0]
            .battle
            .push(inst(1, &["T-LINK"], &["EX10-030", "T-LINK"]));
        g.players[0].hand = vec!["T-DEL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 12 {
            guard += 1;
            let d = e.decision().expect("d");
            if d.prompt.label.as_ref() == Some(&PREVENT_GATE) {
                saw_gate = true;
            }
            // The `Op::TrashLinks { picked: true }` cost (2 links > count 1) asks WHICH link to
            // trash — a ChooseCards pick answered with the first eligible index.
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(saw_gate, "the prevent gate was offered");
        let c = e.committed();
        let me = c.players[0].battle.iter().find(|i| i.iid == 1);
        assert!(me.is_some(), "the host didn't leave");
        assert!(
            me.is_some_and(|i| i.links().len() == 1),
            "exactly 1 link card was trashed as the prevent cost"
        );
    }
}
