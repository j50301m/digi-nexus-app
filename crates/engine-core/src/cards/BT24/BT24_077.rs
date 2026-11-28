//! BT24-077 Revivemon（リバイブモン） — Digimon / Purple·Red / Lv.5 / DP 9000 / play 9 / Ult./Appmon / System /
//!   [Restoration].
//! Digivolve: 紫赤 Lv.4から4; 全 超から4 (rainbow circle; no color restriction).
//! [Special Digivolution Condition]
//!   [App Fusion] [Raidramon] & [Dezipmon]: Cost 0
//!   (If 2 such cards are linked together, stack the link card on top and digivolve.)
//! [Effect]
//!   ＜Blocker＞
//!   [When Digivolving] [On Deletion] You may link 1 level 4 or lower Digimon card from your
//!     trash or this Digimon's digivolution cards to 1 of your Digimon without paying the cost.
//!   [On Deletion] You may play 1 level 4 or lower [Appmon] trait Digimon card from your trash
//!     without paying the cost.
//! [Link DP] DP +4000
//! [Link Condition] ＜Link＞ [Appmon] trait: Cost 3
//! [Link Effect] [When Linking] Delete 1 of your opponent's Digimon with the lowest DP.
//!
//! References: Q5654.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt24_077::DELETE_PICK;
use crate::decision::prompt::catalog::bt24_077::LINK_CARD_PICK;
use crate::decision::prompt::catalog::bt24_077::LINK_GATE;
use crate::decision::prompt::catalog::bt24_077::LINK_HOST_PICK;
use crate::decision::prompt::catalog::bt24_077::PLAY_GATE;

/// "level 4 or lower Digimon card" with a ＜Link＞ box (Q5654) — the link candidate.
fn le4_digimon_with_link(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_level().matches(|l| l <= 4)
        && d.link().is_some()
}

/// "level 4 or lower [Appmon] trait Digimon card" — the free-play candidate.
fn le4_appmon_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_level().matches(|l| l <= 4)
        && crate::card_query::catalog::bt24_077::TRAIT_EXACT_1.matches(&d)
}

/// `[When Digivolving]`/`[On Deletion]`: gated free link of a Lv.≤4 Digimon card (trash / own
/// digivolution cards) to 1 of your Digimon.
fn link_le4_free(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;

    let hosts: Vec<Iid> = ctx.all_digimons(Filter::your_digimon());
    if hosts.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let mut cands: Vec<(LinkCandidate, CardId)> = Vec::new();
    // Trash sources: any host passing that card's [Link Condition] keeps it a candidate.
    for (i, c) in ctx.game.trash(p).iter().enumerate() {
        if ctx.registry.get(c).is_some_and(le4_digimon_with_link)
            && hosts.iter().any(|h| ctx.link_condition_ok(c, p, h))
        {
            cands.push((LinkCandidate::Trash(i), c.clone()));
        }
    }
    // Own digivolution cards — only while this instance is still on the field (the [On Deletion]
    // half finds them in the trash instead). M19 `SourceStack { src, stack_idx }` links a card from
    // THIS Digimon's stack onto ANY of your Digimon ("to 1 of your Digimon"), so a card qualifies if
    // ANY host passes its [Link Condition] — the same rule as the trash source above.
    if let Some(me) = ctx.self_iid.clone()
        && let Some(inst) = ctx.game.instance(&me)
    {
        for (si, source_id, _d) in inst.under_cards_with_ids(ctx.registry) {
            let c = &source_id.to_string();
            if ctx.registry.get(c).is_some_and(le4_digimon_with_link)
                && hosts.iter().any(|h| ctx.link_condition_ok(c, p, h))
            {
                cands.push((
                    LinkCandidate::SourceStack {
                        src: me.clone(),
                        stack_idx: si,
                    },
                    c.clone(),
                ));
            }
        }
    }
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&LINK_GATE, |ctx| {
        let requests: Vec<_> = cands.iter().map(|(source, _)| source.clone()).collect();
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

/// Second `[On Deletion]`: gated free play of a Lv.≤4 [Appmon] Digimon from the trash.
fn on_deletion_play(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(ctx, &[Zone::Trash], le4_appmon_digimon, &PLAY_GATE)
}

/// `[Link Effect][When Linking]`: delete 1 of the opponent's LOWEST-DP Digimon (mandatory).
fn when_linking_delete_lowest(ctx: &Ctx) -> RunResult {
    let opp_ds = ctx.all_digimons(Filter::opponent_digimon());
    let min = CardNumber::lowest(opp_ds.iter().map(|i| ctx.dp(i)));
    if !min.exists() {
        return Ok(Outcome::Nothing);
    }
    let cands: Vec<Iid> = opp_ds.into_iter().filter(|i| ctx.dp(i) == min).collect();
    let Some(target) = ctx
        .pick_from_iids_prompt(cands, 1, 1, &DELETE_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Delete { iid: target }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT24-077",
    name: "リバイブモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Red],
    level: CardNumber::new(5),
    dp: CardNumber::new(9000),
    play_cost: CardNumber::new(9),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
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
    traits: &[crate::TypeTrait::RESTORATION],
    attribute: Attribute::System,
    form: Form::AppUltimate,
    app_fusion: &[
        AppFusionReq {
            link_card: "デジップモン",
            from_name: "レイドラモン",
            cost: 0,
        },
        AppFusionReq {
            link_card: "レイドラモン",
            from_name: "デジップモン",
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
    properties: &[Property::Blocker],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving] [On Deletion]",
                "【進化時】【消滅時】",
                "【進化時】【消滅時】",
                "【进化时】【消灭时】",
            )),
            text: PromptText::new(
                "[When Digivolving] [On Deletion] You may link 1 level 4 or lower Digimon card from your trash or this Digimon's digivolution cards to 1 of your Digimon without paying the cost.",
                "【進化時】【消滅時】自分のトラッシュかこのデジモンの進化元から、Lv.4以下のデジモンカード1枚を自分のデジモン1体にコストを支払わずにリンクできる。",
                "【進化時】【消滅時】從我方廢卡區中或從此數碼寶貝的進化元中，1張Lv.4以下的數碼寶貝卡不需耗費消耗值即可與我方1隻數碼寶貝連線。",
                "【进化时】【消灭时】可以从我方废弃区中或此数码宝贝的进化源中，不支付费用将1张等级不高于Lv.4的数码宝贝卡牌与我方1只数码宝贝链接。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] You may play 1 level 4 or lower [Appmon] trait Digimon card from your trash without paying the cost.",
                "【消滅時】自分のトラッシュから、特徴に「アプモン」を持つLv.4以下のデジモンカード1枚をコストを支払わずに登場できる。",
                "【消滅時】從我方廢卡區中，1張擁有「APP獸」特徵Lv.4以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【消灭时】可以从我方的废弃区中，不支付费用登场1张拥有“应用兽”特征且等级不高于Lv.4的数码宝贝卡牌。",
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
                "[When Linking] Delete 1 of your opponent's Digimon with the lowest DP.",
                "【リンク時】最もDPの低い相手のデジモン1体を消滅させる。",
                "【連線時】消滅對方1隻DP值最低的數碼寶貝。",
                "【链接时】消灭对方1只DP最低的数码宝贝。",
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
                run: |ctx| link_le4_free(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| link_le4_free(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion_play(ctx),
            },
        ),
        Effect::new(
            When::WhenLinking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Link,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_linking_delete_lowest(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.3 Appmon link card whose ＜Link＞ hosts onto anything (empty condition).
    static L3: CardDef = CardDef {
        number: "T-L3",
        name: "Link3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        traits: &[crate::TypeTrait::APPMON],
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
    // Lv.4, NO ＜Link＞ box — never a link candidate (Q5654).
    static NOLINK4: CardDef = CardDef {
        number: "T-NL4",
        name: "NoLink4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::APPMON],
        ..CardDef::EMPTY
    };
    static P4: CardDef = CardDef {
        number: "T-P4",
        name: "Purple4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP_LOW: CardDef = CardDef {
        number: "T-OLOW",
        name: "OppLowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static OPP_HIGH: CardDef = CardDef {
        number: "T-OHIGH",
        name: "OppHighmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn data_lines() {
        assert_eq!(
            CARD.app_fusion.len(),
            2,
            "2 named materials = 2 ordered pairs"
        );
        let pairs: Vec<(&str, &str)> = CARD
            .app_fusion
            .iter()
            .map(|r| (r.from_name, r.link_card))
            .collect();
        assert!(pairs.contains(&("レイドラモン", "デジップモン")));
        assert!(pairs.contains(&("デジップモン", "レイドラモン")));
        assert_eq!(CARD.link_dp, 4000);
        assert!(
            CARD.link
                .as_ref()
                .is_some_and(|l| l.traits == ["アプモン"] && l.cost == 3)
        );
        assert!(CARD.properties.contains(&Property::Blocker));
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "dual colour = OR lines"
        );
    }

    // [When Digivolving]: links a Lv.≤4 ＜Link＞-carrying card from the TRASH onto another of your
    // Digimon for free (the no-＜Link＞ Lv.4 is never offered, Q5654).
    #[test]
    fn when_digivolving_links_from_trash_to_a_digimon() {
        let reg = Registry::new(vec![&CARD, &L3, &NOLINK4, &P4, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-P4"])); // the digivolve source
        g.players[0].battle.push(inst(2, &["T-FILL"])); // the link host
        g.players[0].hand = vec!["BT24-077".into()];
        g.players[0].trash = vec!["T-NL4".into(), "T-L3".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2];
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
                DecisionKind::ChooseGrouped {
                    options,
                    groups,
                    locations,
                    zones,
                    ..
                } => {
                    let sources: Vec<_> = groups[0]
                        .eligible
                        .iter()
                        .map(|&index| options[index].clone())
                        .collect();
                    assert_eq!(
                        sources,
                        vec!["T-L3".to_string()],
                        "only the Link-carrying level 4 or lower card can link"
                    );
                    let source = groups[0].eligible[0];
                    assert_eq!(zones[source], CardZone::Trash);
                    let host = groups[1]
                        .eligible
                        .iter()
                        .copied()
                        .find(|&index| {
                            locations[index]
                                .as_ref()
                                .is_some_and(|location| location.iid == 2)
                        })
                        .expect("intended host");
                    e.answer_choice(Answer::Indices(vec![source, host]))
                }
                DecisionKind::ChooseCards { options, .. } => {
                    assert_eq!(
                        options,
                        vec!["T-L3".to_string()],
                        "only the ＜Link＞-carrying Lv.≤4 is a candidate (Q5654)"
                    );
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("host");
        assert!(
            host.links().iter().any(|l| l == "T-L3"),
            "linked from the trash for free"
        );
        assert_eq!(
            c.memory,
            8 - 4,
            "only the digivolve cost was paid (link free)"
        );
    }

    // [On Deletion] (both boxes): the link half CAN act from the trash pool, and the play half
    // plays a Lv.≤4 [Appmon] from the trash.
    #[test]
    fn on_deletion_link_and_play_halves() {
        static BIG: CardDef = CardDef {
            number: "T-BIG",
            name: "Bigmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(6),
            dp: CardNumber::new(12000),
            play_cost: CardNumber::new(12),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &L3, &NOLINK4, &P4, &FILLER, &BIG]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = -5;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["BT24-077"]));
        g.players[0].battle[0].suspended = true;
        g.players[0].battle.push(inst(2, &["T-P4"])); // link host + on-board survivor
        g.players[0].trash = vec!["T-L3".into(), "T-NL4".into()];
        g.players[1].battle.push(inst(10, &["T-BIG"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Digimon(1),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseGrouped {
                    options,
                    groups,
                    locations,
                    zones,
                    ..
                } => {
                    let sources: Vec<_> = groups[0]
                        .eligible
                        .iter()
                        .map(|&index| options[index].clone())
                        .collect();
                    assert_eq!(
                        sources,
                        vec!["T-L3".to_string()],
                        "only the Link-carrying level 4 or lower card can link"
                    );
                    let source = groups[0].eligible[0];
                    assert_eq!(zones[source], CardZone::Trash);
                    let host = groups[1]
                        .eligible
                        .iter()
                        .copied()
                        .find(|&index| {
                            locations[index]
                                .as_ref()
                                .is_some_and(|location| location.iid == 2)
                        })
                        .expect("intended host");
                    e.answer_choice(Answer::Indices(vec![source, host]))
                }
                DecisionKind::ChooseCards { options, .. } => {
                    // link half offers T-L3; play half offers T-NL4 ([Appmon] Lv.4).
                    let pick = options
                        .iter()
                        .position(|c| c == "T-L3" || c == "T-NL4")
                        .unwrap_or(0);
                    e.answer_choice(Answer::Indices(vec![pick]))
                }
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options.into_iter().take(1).collect()))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("host");
        assert!(
            host.links().iter().any(|l| l == "T-L3"),
            "the [On Deletion] link half linked from the trash"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-NL4")),
            "the [On Deletion] play half played the Lv.≤4 [Appmon]"
        );
    }

    // [Link Effect][When Linking]: linking Revivemon (from hand) onto a host deletes the
    // opponent's LOWEST-DP Digimon (never the higher one).
    #[test]
    fn when_linking_deletes_opponent_lowest_dp() {
        // The host must carry [Appmon] for Revivemon's ＜Link＞ condition.
        static APP_HOST: CardDef = CardDef {
            number: "T-AHOST",
            name: "AppHostmon",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
            traits: &[crate::TypeTrait::APPMON],
            ..CardDef::EMPTY
        };
        let reg2 = Registry::new(vec![&CARD, &FILLER, &OPP_LOW, &OPP_HIGH, &APP_HOST]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-AHOST"]));
        g.players[0].hand = vec!["BT24-077".into()];
        g.players[1].battle.push(inst(10, &["T-OLOW"]));
        g.players[1].battle.push(inst(11, &["T-OHIGH"]));
        let mut e = Engine::new(g, &reg2);
        let mut r = e.act(Action::Link {
            player: 0,
            source: LinkSource::Hand(0),
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(options, vec![10], "only the lowest-DP Digimon is a target");
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the lowest-DP died"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the higher-DP survives"
        );
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert!(host.links().iter().any(|l| l == "BT24-077"));
    }
}
