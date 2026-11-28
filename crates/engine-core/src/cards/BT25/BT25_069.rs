//! BT25-069 Raremon（レアモン） — Digimon / Black / Lv.4 / DP 4000 / play 4 / Champion / Virus /
//!   [Undead]/[Titan]/[TS] (+ (Rule) [Cyborg]).
//! Digivolve: Black Lv.3: Cost 2.
//!   [Special Digivolution Condition] [Digivolve] Lv.3 w/[TS] trait: Cost 2.
//! [Effect]
//!   ＜Jamming＞
//!   [On Play] [When Digivolving] You may link 1 [TS] trait card from your trash to 1 of your
//!     Digimon without paying the cost.
//!   (Rule) Trait: Has [Cyborg] Type.
//! [Inherited]
//!   [All Turns] This Digimon gets +1000 DP.
//! Security: (none)
//!
//! Q&A references: Q6366, Q4581.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt25_069::LINK_CARD_PICK;
use crate::decision::prompt::catalog::bt25_069::LINK_GATE;
use crate::decision::prompt::catalog::bt25_069::LINK_HOST_PICK;

/// `[On Play]`/`[When Digivolving]`: gated free link of a [TS] trash card to 1 of your Digimon.
fn link_ts_from_trash(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    let hosts: Vec<Iid> = ctx.all_digimons(Filter::your_digimon());
    if hosts.is_empty() {
        return Ok(Outcome::Nothing);
    }

    // Q6366/Q4581: only a [TS] card whose printed ＜Link＞ condition accepts SOME host qualifies.
    let cands: Vec<(usize, CardId)> =
        ctx.game
            .trash(p)
            .iter()
            .enumerate()
            .filter(|(_, c)| {
                ctx.registry.get(c).is_some_and(|d| {
                    crate::card_query::catalog::bt25_069::TRAIT_EXACT_1.matches(&d)
                }) && hosts.iter().any(|h| ctx.link_condition_ok(c, p, h))
            })
            .map(|(i, c)| (i, c.clone()))
            .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&LINK_GATE, |ctx| {
        let requests: Vec<_> = cands
            .iter()
            .map(|(index, _)| LinkCandidate::Trash(*index))
            .collect();
        let pairs: Vec<_> = cands
            .iter()
            .enumerate()
            .flat_map(|(index, (_, card))| {
                hosts
                    .iter()
                    .filter(|&host| ctx.link_condition_ok(card, p, host))
                    .map(move |host| (index, host.clone()))
            })
            .collect();
        let Some((source, host)) = ctx.choose_link_pair_prompt(
            ctx.self_iid.clone(),
            &requests,
            &pairs,
            &LINK_CARD_PICK,
            &LINK_HOST_PICK,
        )?
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::LinkCardWithPayment {
            host,
            source,
            payment: Payment::WithoutPaying, // 「コストを支払わずに」
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT25-069",
    name: "レアモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.3 w/[TS] trait: Cost 2.
        DigivolveReq {
            level: Some(3),
            traits: &["TS"],
            cost: 2,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::UNDEAD,
        crate::TypeTrait::TITAN,
        crate::TypeTrait::TS,
    ],
    // (Rule) Trait: Has [Cyborg] Type.
    rule_traits: &["サイボーグ型"],
    properties: &[Property::Jamming],
    effect_texts: &[EffectText {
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
            "[On Play] [When Digivolving] You may link 1 [TS] trait card from your trash to 1 of your Digimon without paying the cost.",
            "【登場時】【進化時】自分のトラッシュから、特徴「TS」を持つカード1枚を自分のデジモン1体にコストを支払わずリンクできる。",
            "【登場時】【進化時】從我方廢卡區中，1張擁有「TS」特徵的卡片不需耗費消耗值即可與我方1隻數碼寶貝連線。",
            "【登场时】【进化时】可以从我方的废弃区中，不支付费用将1张拥有“TS”特征的卡牌与我方1只数码宝贝链接。",
        ),
    }],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| link_ts_from_trash(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| link_ts_from_trash(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Dp(1000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [TS] Digimon card WITH a ＜Link＞ box (unconstrained condition, cost 2).
    static TSLINK: CardDef = CardDef {
        number: "T-TSLINK",
        name: "TsLinkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::TS],
        link: Some(LinkReq {
            min_level: None,
            traits: &[],
            name: None,
            cost: 2,
            name_exact: None,
            in_text: None,
        }),
        ..CardDef::EMPTY
    };
    // A [TS] card WITHOUT a ＜Link＞ box — Q6366: never offerable.
    static TSNOLINK: CardDef = CardDef {
        number: "T-TSNOLINK",
        name: "TsPlainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::TS],
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 6;
        g.next_iid = 30;
        g
    }

    // [On Play]: the [TS] trash card links to the chosen Digimon for free.
    #[test]
    fn on_play_links_ts_card_free() {
        let reg = Registry::new(vec![&CARD, &TSLINK, &HOST]);
        let mut g = base();
        g.players[0].hand = vec!["BT25-069".into()];
        g.players[0].trash = vec!["T-TSLINK".into()];
        g.players[0].battle.push(inst(10, &["T-HOST"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseGrouped {
                    options,
                    groups,
                    locations,
                    ..
                } => {
                    let source = groups[0]
                        .eligible
                        .iter()
                        .copied()
                        .find(|&index| options[index] == "T-TSLINK")
                        .expect("link card");
                    let host = groups[1]
                        .eligible
                        .iter()
                        .copied()
                        .find(|&index| {
                            locations[index]
                                .as_ref()
                                .is_some_and(|location| location.iid == 10)
                        })
                        .expect("intended host");
                    e.answer_choice(Answer::Indices(vec![source, host]))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let host = c.players[0].battle.iter().find(|i| i.iid == 10);
        assert!(
            host.is_some_and(|i| i.links().iter().any(|l| l == "T-TSLINK")),
            "the [TS] card is linked to the chosen host"
        );
        assert!(c.players[0].trash.is_empty(), "removed from the trash");
        // 6 − 4 (Raremon play) = 2; the link itself is free (discount ≥ its cost 2).
        assert_eq!(crate::memory_from(c, 0), 2, "no link cost paid");
    }

    // [When Digivolving] (effect index 1): digivolving into Raremon also offers the trash-link.
    #[test]
    fn when_digivolving_links_ts_card_free() {
        static SRC3: CardDef = CardDef {
            number: "T-SRC3",
            name: "Src3mon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SRC3, &TSLINK, &HOST]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-SRC3"]));
        g.players[0].hand = vec!["BT25-069".into()];
        g.players[0].trash = vec!["T-TSLINK".into()];
        g.players[0].battle.push(inst(10, &["T-HOST"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Indices(vec![0, 2])],
        );
        let c = e.committed();
        let host = c.players[0].battle.iter().find(|i| i.iid == 10);
        assert!(
            host.is_some_and(|i| i.links().iter().any(|l| l == "T-TSLINK")),
            "the [TS] card is linked to the chosen host"
        );
        assert!(c.players[0].trash.is_empty(), "removed from the trash");
    }

    // Q6366: a [TS] card without a ＜Link＞ box is not offerable — no gate at all.
    #[test]
    fn no_link_box_means_no_offer() {
        let reg = Registry::new(vec![&CARD, &TSNOLINK, &HOST]);
        let mut g = base();
        g.players[0].hand = vec!["BT25-069".into()];
        g.players[0].trash = vec!["T-TSNOLINK".into()];
        g.players[0].battle.push(inst(10, &["T-HOST"]));
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        assert_eq!(r, StepResult::Idle, "Q6366 — no candidates, no decision");
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|t| t == "T-TSNOLINK"),
            "stays in the trash"
        );
    }

    // Declining the gate links nothing.
    #[test]
    fn declining_links_nothing() {
        let reg = Registry::new(vec![&CARD, &TSLINK, &HOST]);
        let mut g = base();
        g.players[0].hand = vec!["BT25-069".into()];
        g.players[0].trash = vec!["T-TSLINK".into()];
        g.players[0].battle.push(inst(10, &["T-HOST"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|t| t == "T-TSLINK"),
            "kept in the trash"
        );
        assert!(c.players[0].battle.iter().all(|i| i.links().is_empty()));
    }

    // Static shape: ＜Jamming＞ + (Rule) [Cyborg] + digivolve lines + inherited DP.
    #[test]
    fn static_shape_and_rule_trait() {
        assert!(CARD.properties.contains(&Property::Jamming));
        assert!(
            test_base_traits(&CARD).any(|t| t == "サイボーグ型"),
            "(Rule) [Cyborg] via rule_traits"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Black] && r.level == Some(3) && r.cost == 2)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["TS"] && r.cost == 2)
        );

        let reg = Registry::new(vec![&CARD, &HOST]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT25-069", "T-HOST"]));
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 5000 + 1000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            5000 + 1000,
            "[All Turns] +1000"
        );
    }
}
