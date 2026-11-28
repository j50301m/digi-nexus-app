//! BT24-071 Raidramon（レイドラモン） — Digimon / Purple·Red / Lv.4 / DP 6000 / play 6 / Sup./Appmon / System /
//!   [Super Hacking].
//! Digivolve: 紫赤 Lv.3から3; 全 並から3 (rainbow circle; no color restriction).
//! [Special Digivolution Condition]
//!   [App Fusion] [Hackmon] & [Protecmon] & [Pipomon]: Cost 0
//!   (If 2 such cards are linked together, stack the link card on top and digivolve.)
//! [Effect]
//!   [On Play] [When Digivolving] 1 of your Digimon with the [System], [Life] or [Transmutation]
//!     trait gains ＜Security A. +1＞ for the turn.
//!   [On Deletion] You may play 1 level 3 Digimon card with the [Appmon] trait from your trash
//!     without paying the cost.
//! [Link DP] DP +3000
//! [Link Condition] ＜Link＞ [Appmon] trait: Cost 2
//! [Link Effect] [On Deletion] You may play 1 level 3 [Appmon] trait Digimon card from your trash
//!   without paying the cost.
//! Q&A: Q5647 — 3 named App-Fusion materials ⇒ all 6 ordered {from, link} pairs are legal.
//!   Q5648 — the [Link Effect][On Deletion] goes pending FOR the deleted host card; if that card
//!     leaves the trash before activation, the pending drops.
//!
//! References: §2-6, §4-3-5.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt24_071::PLAY_GATE;
use crate::decision::prompt::catalog::bt24_071::SECA_PICK;

/// "[System], [Life] or [Transmutation] trait" — the keyword-grant recipient predicate.
fn system_life_transmutation(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::bt24_071::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::bt24_071::TRAIT_EXACT_2.matches(&d)
        || crate::card_query::catalog::bt24_071::TRAIT_EXACT_3.matches(&d)
}

/// "level 3 Digimon card with the [Appmon] trait" — the trash free-play candidate.
fn lv3_appmon_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_level().equal_to(3)
        && crate::card_query::catalog::bt24_071::TRAIT_EXACT_4.matches(&d)
}

/// `[On Play]`/`[When Digivolving]`: 1 of your [System]/[Life]/[Transmutation] Digimon gains
/// ＜Security A. +1＞ for the turn (mandatory).
fn grant_sec_attack(ctx: &Ctx) -> RunResult {
    let cands: Vec<Iid> = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|iid| {
            top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| system_life_transmutation(&d))
        })
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(target) = ctx
        .pick_from_iids_prompt(cands, 1, 1, &SECA_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::GrantKeyword {
        targets: vec![target],
        keyword: Kw::SecurityAttack(1),
        duration: Duration::ThisTurn,
    }]))
}

/// `[On Deletion]` (printed AND the identical `[Link Effect]` box): gated free play of a Lv.3
/// [Appmon] Digimon from the trash.
fn on_deletion_play(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(ctx, &[Zone::Trash], lv3_appmon_digimon, &PLAY_GATE)
}

pub static CARD: CardDef = CardDef {
    number: "BT24-071",
    name: "レイドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Red],
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(6),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // Printed rainbow circle: any-color 並, cost 3. Form is a trait.
        DigivolveReq {
            traits: &["並"],
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::SUPER_HACKING],
    attribute: Attribute::System,
    form: Form::AppSuper,
    // Q5647: 3 named materials ⇒ all 6 ordered {from, link} pairs.
    app_fusion: &[
        AppFusionReq {
            link_card: "プロテクモン",
            from_name: "ハックモン",
            cost: 0,
        },
        AppFusionReq {
            link_card: "ピーポモン",
            from_name: "ハックモン",
            cost: 0,
        },
        AppFusionReq {
            link_card: "ハックモン",
            from_name: "プロテクモン",
            cost: 0,
        },
        AppFusionReq {
            link_card: "ピーポモン",
            from_name: "プロテクモン",
            cost: 0,
        },
        AppFusionReq {
            link_card: "ハックモン",
            from_name: "ピーポモン",
            cost: 0,
        },
        AppFusionReq {
            link_card: "プロテクモン",
            from_name: "ピーポモン",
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
                "[On Play] [When Digivolving] 1 of your Digimon with the [System], [Life] or [Transmutation] trait gains ＜Security A. +1＞ for the turn.",
                "【登場時】【進化時】ターン終了まで、特徴に「システム」/「ライフ」/「変化」を持つ自分のデジモン1体は≪Sアタック+1≫を得る。",
                "【登場時】【進化時】在回合結束前，我方1隻擁有「系統」/「生活」/「變化」特徵的數碼寶貝獲得《S攻擊+1》。",
                "【登场时】【进化时】直到回合结束为止，我方1只拥有“系统”/“生活”/“变化”特征的数码宝贝获得《安防攻击+1》效果。",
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
                "[On Deletion] You may play 1 level 3 Digimon card with the [Appmon] trait from your trash without paying the cost.",
                "【消滅時】自分のトラッシュから、特徴に「アプモン」を持つLv.3のデジモンカード1枚をコストを支払わずに登場できる。",
                "【消滅時】從我方廢卡區中，1張擁有「APP獸」特徵Lv.3的數碼寶貝卡不需耗費消耗值即可登場。",
                "【消灭时】可以从我方的废弃区中，不支付费用登场1张拥有“应用兽”特征的Lv.3数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "link-1",
            registrations: &[3],
            section: EffectSection::Link,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] You may play 1 level 3 [Appmon] trait Digimon card from your trash without paying the cost.",
                "【消滅時】自分のトラッシュから、特徴に「アプモン」を持つLv.3のデジモンカード1枚をコストを支払わずに登場できる。",
                "【消滅時】從我方廢卡區中，1張擁有「APP獸」特徵Lv.3的數碼寶貝卡不需耗費消耗值即可登場。",
                "【消灭时】可以从我方的废弃区中，不支付费用登场1张拥有“应用兽”特征的Lv.3数码宝贝卡牌。",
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
                run: |ctx| grant_sec_attack(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| grant_sec_attack(ctx),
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
        // [Link Effect][On Deletion] — see the header GAP note (unwired until the deletion sweep
        // scans `inst.links`; authored so that sweep addition makes it live).
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Link,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion_play(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SYS3: CardDef = CardDef {
        number: "T-SYS3",
        name: "System3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::APPMON],
        attribute: Attribute::System,
        ..CardDef::EMPTY
    };
    static PLAIN3: CardDef = CardDef {
        number: "T-PLN3",
        name: "Plain3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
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
    // Purple Lv.3 digivolve target for the printed line (cost 3).
    static HOST3: CardDef = CardDef {
        number: "T-HOST3",
        name: "Host3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A p1 [Main] driver deleting the fixed iid 1 by effect (the Link OnDeletion driver;
    // red so §4-22 is satisfied by T-OPP already on p1's board).
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Deleter",
        card_type: CardType::Option,
        colors: &[Color::Red],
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

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Q5647: all 6 ordered App-Fusion pairs; the ＜Link＞ box + link DP; §4-24 OR lines.
    // §8-4 App Fusion, 完全同一名称 ②: the line reads 「ハックモン」 and THIS card carries
    // [Appmon], so the ハックモン it names is the [Appmon] one. A non-[Appmon] ハックモン holding
    // the same link card is a different name and the fusion is not a legal action. Revert the
    // family comparison in `state.rs::name_matches_is_for` → both are offered and the first half
    // fails.
    #[test]
    fn the_fusion_line_reaches_only_its_own_family_of_huckmon() {
        fn offered(host: &'static CardDef) -> bool {
            let reg = Registry::new(vec![
                &CARD,
                host,
                &crate::cards::card_bt24_053::CARD, // プロテクモン, the link card
            ]);
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 4;
            g.memory = 8;
            g.next_iid = 30;
            let mut base = inst(1, &[host.number]);
            *base.links_mut() = vec!["BT24-053".into()];
            g.players[0].battle.push(base);
            g.players[0].hand = vec!["BT24-071".into()];
            crate::legal_actions(&g, &reg)
                .expect("board query settles")
                .iter()
                .any(|a| {
                    matches!(
                        a,
                        Action::AppFusion {
                            player: 0,
                            hand_idx: 0,
                            target: 1,
                            link_from: 1
                        }
                    )
                })
        }
        assert!(
            !offered(&crate::cards::card_bt13_009::CARD),
            "the non-[Appmon] ハックモン is a different name from the one this [Appmon] line names"
        );
        assert!(
            offered(&crate::cards::card_bt24_067::CARD),
            "the [Appmon] ハックモン is the card the line names"
        );
    }

    #[test]
    fn data_lines() {
        assert_eq!(
            CARD.app_fusion.len(),
            6,
            "3 named materials = 6 ordered pairs (Q5647)"
        );
        let pairs: Vec<(&str, &str)> = CARD
            .app_fusion
            .iter()
            .map(|r| (r.from_name, r.link_card))
            .collect();
        for (from, link) in [
            ("ハックモン", "プロテクモン"),
            ("ハックモン", "ピーポモン"),
            ("プロテクモン", "ハックモン"),
            ("プロテクモン", "ピーポモン"),
            ("ピーポモン", "ハックモン"),
            ("ピーポモン", "プロテクモン"),
        ] {
            assert!(
                pairs.contains(&(from, link)),
                "missing pair {from} + {link} link"
            );
        }
        assert!(CARD.app_fusion.iter().all(|r| r.cost == 0));
        assert_eq!(CARD.link_dp, 3000);
        assert!(
            CARD.link
                .as_ref()
                .is_some_and(|l| l.traits == ["アプモン"] && l.cost == 2)
        );
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "dual colour = OR lines"
        );
        assert!(
            test_base_traits(&CARD).any(|t| t == "アプモン"),
            "the form cell's second word is a trait"
        );
    }

    // [On Play]: the [System] Digimon can be granted ＜Security A. +1＞ (the trait-less one is
    // never a candidate).
    #[test]
    fn on_play_grants_sec_attack_to_system_digimon() {
        let reg = Registry::new(vec![&CARD, &SYS3, &PLAIN3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 7;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-SYS3"]));
        g.players[0].battle.push(inst(2, &["T-PLN3"]));
        g.players[0].hand = vec!["BT24-071".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    // §2-3-2: Raidramon's OWN attribute cell reads `System`, so the card that
                    // just entered (iid 20) is a legal target for its own [On Play] alongside the
                    // planted [System] Digimon (iid 1). Before the attribute cell was a trait it
                    // could not see itself.
                    assert_eq!(
                        options,
                        vec![1, 20],
                        "the planted [System] Digimon AND Raidramon itself"
                    );
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(crate::has_keyword(c, &reg, 1, Property::SecurityAttack(1)));
        assert!(!crate::has_keyword(c, &reg, 2, Property::SecurityAttack(1)));
    }

    // Printed [On Deletion]: plays a Lv.3 [Appmon] from the trash for free.
    #[test]
    fn on_deletion_plays_lv3_appmon_from_trash() {
        let reg = Registry::new(vec![&CARD, &SYS3, &PLAIN3, &FILLER, &BIG]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = -5;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["BT24-071"]));
        g.players[0].battle[0].suspended = true; // attackable
        g.players[0].trash = vec!["T-PLN3".into(), "T-SYS3".into()];
        g.players[1].battle.push(inst(10, &["T-BIG"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Digimon(1),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { options, .. } => {
                    assert_eq!(
                        options,
                        vec!["T-SYS3".to_string()],
                        "only the Lv.3 [Appmon] is a candidate"
                    );
                    e.answer_choice(Answer::Indices(vec![0]))
                }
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
                .any(|i| i.stack_top().map(String::as_str) == Some("T-SYS3")),
            "the Lv.3 [Appmon] was played from the trash for free"
        );
    }

    // Box coverage: [When Digivolving] (effect[1], same body as [On Play]) — digivolving
    // into Raidramon grants ＜Security A. +1＞ to the [System] Digimon.
    #[test]
    fn when_digivolving_grants_sec_attack_to_system_digimon() {
        let reg = Registry::new(vec![&CARD, &HOST3, &SYS3, &PLAIN3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 7;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-HOST3"]));
        g.players[0].battle.push(inst(2, &["T-SYS3"]));
        g.players[0].hand = vec!["BT24-071".into()];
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
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(crate::has_keyword(c, &reg, 2, Property::SecurityAttack(1)));
    }

    // Box coverage: the [Link Effect][On Deletion] box (effect[3], ActiveAt::Link) —
    // deleting the host that carries Raidramon as a link card fires the trash free-play (M18).
    #[test]
    fn link_on_deletion_plays_lv3_appmon_from_trash() {
        let reg = Registry::new(vec![&CARD, &SYS3, &FILLER, &DELETER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = -3;
        g.next_iid = 40;
        // Player 0's host (iid 1) carries BT24-071 as a link card; player 1 deletes it.
        let mut host = inst(1, &["T-FILL"]);
        host.links_mut().push("BT24-071".into());
        g.players[0].battle.push(host);
        g.players[0].trash = vec!["T-SYS3".into()];
        g.players[1].battle.push(inst(20, &["T-FILL"])); // §4-22 red source
        g.players[1].hand = vec!["T-DEL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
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
                .any(|i| i.stack_top().map(String::as_str) == Some("T-SYS3")),
            "the Lv.3 [Appmon] was played from the trash for free (M18 link-deletion sweep)"
        );
    }
}
