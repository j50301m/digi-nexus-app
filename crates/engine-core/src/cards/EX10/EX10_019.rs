//! EX10-019 Warudamon（ワルダモン） — Digimon / Green·Purple / Lv.5 / DP 8000 / play cost 8 / Ult./Appmon /
//!   System / [Strategy]/[Leviathan].
//! Digivolve: 緑紫 Lv.4から4; 全 超から4 (rainbow circle; no color restriction).
//! [Special Digivolution Condition]
//!   [App Fusion] [Mienumon] & [Sakusimon]: Cost 0
//!   (If 2 such cards are linked together, stack the link card on top and digivolve.)
//! [Effect]
//!   ＜Fortitude＞
//!   [On Play] [When Digivolving] You may link 1 level 4 or lower Digimon card from your trash or
//!     this Digimon's digivolution cards to this Digimon without paying the cost.
//!   [All Turns] [Once Per Turn] When this Digimon gets linked, you may suspend 1 of your
//!     opponent's Digimon or Tamers. It can't unsuspend in their next unsuspend phase.
//! [Link DP] +4000 DP
//! [Link Condition] ＜Link＞ [Appmon] trait: Cost 3
//! [Link Effect]
//!   [All Turns] When any of your opponent's Digimon suspend, by trashing 1 of this Digimon's link
//!     cards, trash your opponent's top security card.
//!
//! References: Q5053, Q5054, Q5055, Q5056, §15-7-2, §16-27, §2-6.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex10_019::LINK_GATE;
use crate::decision::prompt::catalog::ex10_019::LINK_PICK;
use crate::decision::prompt::catalog::ex10_019::SUSPEND_GATE;
use crate::decision::prompt::catalog::ex10_019::SUSPEND_PICK;
use crate::decision::prompt::catalog::ex10_019::TRASH_GATE;

/// A level-4-or-lower Digimon card (the free-link candidate; Q5053's ＜Link＞ gate is
/// `link_condition_ok`).
fn le4_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon && d.printed_level().matches(|l| l <= 4)
}

/// The opponent's non-facedown Digimon/Tamer instances (the card-type union `Filter` can't express).
fn opponent_digimon_or_tamers(ctx: &Ctx) -> Vec<Iid> {
    ctx.game
        .battle(1 - ctx.controller)
        .filter(|i| {
            top_card_def(ctx.game, ctx.registry, i.iid())
                .is_some_and(|d| d.is_digimon() || d.is_tamer())
        })
        .map(|i| i.iid())
        .collect()
}

/// `[On Play]`/`[When Digivolving][OPT]`: free-link 1 Lv.4-or-lower Digimon card (trash / own
/// digivolution cards) onto THIS Digimon — the BT23-022 `link_le4_free` idiom, Q5053 ＜Link＞ gate.
fn link_le4_free(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let p = ctx.controller;

    let mut cands: Vec<(LinkCandidate, CardId)> = Vec::new();
    {
        for (i, c) in ctx.game.trash(p).iter().enumerate() {
            if ctx.registry.get(c).is_some_and(le4_digimon) && ctx.link_condition_ok(c, p, &me) {
                cands.push((LinkCandidate::Trash(i), c.clone()));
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

/// `[All Turns][Once Per Turn]` `When::AnyLinked` (gate host == self): you may suspend 1 opponent
/// Digimon/Tamer; the chosen target also can't unsuspend in their next unsuspend phase (Q5054/Q5055).
fn self_linked_suspend_and_lock(ctx: &ActivationCtx) -> RunResult {
    let Event::Linked { ref members } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Some(host) = ctx
        .self_iid
        .clone()
        .filter(|host| members.iter().any(|m| m.host == *host))
    else {
        return Ok(Outcome::Nothing);
    };
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if host != me {
        return Ok(Outcome::Nothing); // "when THIS Digimon gets linked"
    }
    let cands = opponent_digimon_or_tamers(ctx);
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&SUSPEND_GATE, |ctx| {
        let Some(target) = ctx
            .pick_from_iids_prompt(cands, 1, 1, &SUSPEND_PICK)?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        // Q5054/Q5055: one chosen target gets BOTH the suspend and the mandatory "can't unsuspend" rider.
        Ok(Outcome::Sequence(vec![
            Op::Suspend {
                iid: target.clone(),
            },
            Op::SkipNextUnsuspend { iid: target },
        ]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// `[Link Effect] [All Turns]` `When::WhenSuspended` (host = the acting instance carrying this link
/// card): when an OPPONENT's Digimon suspends, by trashing 1 of the host's link cards, trash the
/// opponent's top security card.
static LINK_OPPONENT_SUSPENDED_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Event::Suspended { members } = &ctx.event else {
            return false;
        };
        if !members
            .iter()
            .any(|m| m.owner != ctx.controller && m.facts.is_digimon)
        {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&TRASH_GATE),
        payment: CostPlan::One(CostPart::TrashLinks {
            host: CostPlacementHost::This,
            count: 1,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            Ok(Outcome::Sequence(vec![Op::TrashSecurityTop {
                player: 1 - ctx.controller,
                n: 1,
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "EX10-019",
    name: "ワルダモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green, Color::Purple],
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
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
    traits: &[crate::TypeTrait::STRATEGY, crate::TypeTrait::LEVIATHAN],
    attribute: Attribute::System,
    form: Form::AppUltimate,
    app_fusion: &[
        AppFusionReq {
            link_card: "サクシモン",
            from_name: "ミエーヌモン",
            cost: 0,
        },
        AppFusionReq {
            link_card: "ミエーヌモン",
            from_name: "サクシモン",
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
    properties: &[Property::Fortitude],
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
                "[On Play] [When Digivolving] You may link 1 level 4 or lower Digimon card from your trash or this Digimon's digivolution cards to this Digimon without paying the cost.",
                "【登場時】【進化時】自分のトラッシュかこのデジモンの進化元から、Lv.4以下のデジモンカード1枚をこのデジモンにコストを支払わずにリンクできる。",
                "【登場時】【進化時】從我方廢卡區中或從此數碼寶貝的進化元中，1張Lv.4以下的數碼寶貝卡不需耗費消耗值即可與此數碼寶貝連線。",
                "【登场时】【进化时】可以从我方废弃区中或此数码宝贝的进化源中，不支付费用将1张等级不高于Lv.4的数码宝贝卡牌与此数码宝贝链接。",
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
                "[All Turns] [Once Per Turn] When this Digimon gets linked, you may suspend 1 of your opponent's Digimon or Tamers. It can't unsuspend in their next unsuspend phase.",
                "【お互いのターン】[ターンに1回]このデジモンがリンクしたとき、相手のデジモン/テイマー1体をレストできる。次の相手のアクティブフェイズでは、そのデジモン/テイマーはアクティブにならない。",
                "【雙方回合】［每回合1次］此數碼寶貝連線時，可使對方1隻數碼寶貝/馴獸師休息。在下一個對方活動階段，該數碼寶貝/馴獸師無法為活動狀態。",
                "【双方的回合】[每回合1次]当此数码宝贝进行链接时，可以将对方的1只数码宝贝/驯兽师转换为休息状态。在下个对方的激活阶段中，该数码宝贝/驯兽师无法转换为活跃状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "link-1",
            registrations: &[3],
            section: EffectSection::Link,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When any of your opponent's Digimon suspend, by trashing 1 of this Digimon's link cards, trash your opponent's top security card.",
                "【お互いのターン】相手のデジモンがレストしたとき、このデジモンのリンクカード1枚を破棄することで、相手のセキュリティを上から1枚破棄する。",
                "【雙方回合】對方的數碼寶貝休息時，廢除1張此數碼寶貝的連線卡片，並從對方安全區最上面廢除1張卡片。",
                "【双方的回合】当对方的数码宝贝转换为休息状态时，可丢弃此数码宝贝的1张链接卡牌，并丢弃对方安防区最上方的1张卡牌。",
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
            When::AnyLinked,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| self_linked_suspend_and_lock(ctx),
            },
        ),
        // [Link Effect] [All Turns] when opponent suspends → trash 1 link → trash opp top security.
        Effect::staged(
            When::WhenSuspended,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Link,
                uses_per_turn: 0,
                condition: None,
                stages: &LINK_OPPONENT_SUSPENDED_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A plain Appmon link card with a ＜Link＞ box (le4 candidate / trashable link card).
    static LINK: CardDef = CardDef {
        number: "T-LINK",
        name: "T-LINK",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::APPMON],
        properties: &[Property::LinkPlus(1)],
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
    // An opponent Digimon (the AnyLinked suspend target).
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
    // A p0 [Main] Option that suspends p1's iid 10 by effect (drives the [Link Effect] reactor).
    static OPP_SUSPENDER: CardDef = CardDef {
        number: "T-SUSP",
        name: "T-SUSP",
        card_type: CardType::Option,
        colors: &[Color::Green],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Suspend {
                    iid: ctx.game.test_reference(10),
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
        g.next_iid = 100;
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
        assert!(pairs.contains(&("ミエーヌモン", "サクシモン")));
        assert!(pairs.contains(&("サクシモン", "ミエーヌモン")));
        assert!(CARD.properties.contains(&Property::Fortitude));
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

    // box #0 [On Play]: playing Warudamon may free-link a ≤Lv.4 Digimon from the trash.
    #[test]
    fn on_play_links_le4_from_trash_free() {
        let reg = Registry::new(vec![&CARD, &LINK]);
        let mut g = base();
        g.players[0].hand = vec!["EX10-019".into()];
        g.players[0].trash = vec!["T-LINK".into()];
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
                .any(|i| i.stack_top().map(String::as_str) == Some("EX10-019")
                    && i.links().contains(&"T-LINK".to_string())),
            "the trash card was linked onto the played Warudamon for free"
        );
        assert!(!c.players[0].trash.iter().any(|x| x == "T-LINK"));
    }

    // box #1 [When Digivolving]: digivolving into Warudamon may free-link a ≤Lv.4 Digimon from the
    // trash.
    #[test]
    fn when_digivolving_links_le4_from_trash_free() {
        static SRC4: CardDef = CardDef {
            number: "T-SRC4",
            name: "Src4mon",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(4),
            dp: CardNumber::new(6000),
            play_cost: CardNumber::new(6),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SRC4, &LINK]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-SRC4"], &[])); // the digivolve source
        g.players[0].hand = vec!["EX10-019".into()];
        g.players[0].deck = vec!["T-SRC4".into()]; // §8-1-3 draw
        g.players[0].trash = vec!["T-LINK".into()];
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
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.links().contains(&"T-LINK".to_string())),
            "the trash card was linked onto Warudamon for free"
        );
        assert!(!c.players[0].trash.iter().any(|x| x == "T-LINK"));
    }

    // [All Turns][OPT] AnyLinked: a suspended-then-linked Warudamon suspends an opponent Digimon AND
    // marks it skip-next-unsuspend (Q5054/Q5055: one chosen target gets both riders).
    #[test]
    fn getting_linked_suspends_and_locks_opponent() {
        let reg = Registry::new(vec![&CARD, &LINK, &OPP]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["EX10-019"], &[])); // the host getting linked
        g.players[0].hand = vec!["T-LINK".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"], &[]));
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
                .is_some_and(|i| i.links().contains(&"T-LINK".to_string())),
            "the link card attached"
        );
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("opp alive");
        assert!(opp.suspended, "the opponent Digimon was suspended");
        assert!(
            opp.buffs()
                .iter()
                .any(|b| matches!(b.kind, BuffKind::SkipUnsuspend)),
            "the same target also can't unsuspend next unsuspend phase (Q5054/Q5055)"
        );
    }

    // [Link Effect] [All Turns]: while Warudamon is a link card on a host, an OPPONENT Digimon
    // suspending lets the host trash 1 link card to trash the opponent's top security.
    #[test]
    fn link_effect_trashes_opp_security_on_opp_suspend() {
        let reg = Registry::new(vec![&CARD, &LINK, &OPP, &OPP_SUSPENDER]);
        let mut g = base();
        // The Appmon host has Link +1, so Warudamon and the spare link both survive rule checks.
        g.players[0]
            .battle
            .push(inst(1, &["T-LINK"], &["EX10-019", "T-LINK"]));
        g.players[0].hand = vec!["T-SUSP".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"], &[]));
        g.players[1].security = vec!["T-OPP".into(), "T-OPP".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d");
            if d.prompt.label.as_ref() == Some(&TRASH_GATE) {
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                // The `Op::TrashLinks { picked: true }` cost (2 links > count 1) asks WHICH link.
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(
            saw_gate,
            "the trash-a-link gate was offered on the opponent's suspend"
        );
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .is_some_and(|i| i.suspended)
        );
        assert_eq!(
            c.players[1].security.len(),
            1,
            "the opponent's top security card was trashed"
        );
    }
}
