//! BT21-023 Globemon（グローブモン） — Digimon / Red·Yellow / Lv.5 / DP 10000 / play 9 / Ult./Appmon / Social /
//!   [Global]/[Hero].
//! Digivolve: 赤黄 Lv.4から4; 全 超から4 (rainbow circle; no color restriction).
//! [Effect]
//!   [Special Digivolution Condition] [App Fusion] [DoGatchmon] & [Timemon]: Cost 0
//!   ＜Security A. +1＞
//!   [On Play] [When Digivolving] You may link 1 level 4 or lower Digimon card from your hand or this
//!     Digimon's digivolution cards to this Digimon without paying the cost.
//!   [Your Turn] [Once Per Turn] When this Digimon gets linked, delete 1 of your opponent's Digimon
//!     with as much or less DP as this Digimon.
//!   [Link DP] +4000 DP
//! [Link Effect] ＜Link＞ [Appmon] trait: Cost 3. [When Linking] Delete 1 of your opponent's Digimon with
//!   as much or less DP as this Digimon.
//! [Security] (none)
//!
//! References: Q4527, Q4528, Q4533.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt21_023::DELETE_PICK;
use crate::decision::prompt::catalog::bt21_023::LINK_GATE;
use crate::decision::prompt::catalog::bt21_023::LINK_PICK;

/// `[On Play]/[When Digivolving]`: optionally link 1 Lv≤4 Digimon to SELF for free.
fn link_le4_free(ctx: &ActivationCtx) -> RunResult {
    let Some(host) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };

    let accept = |c: &CardId| {
        ctx.registry.get(c).is_some_and(|d| {
            d.printed_card_type() == CardType::Digimon && d.printed_level().matches(|l| l <= 4)
        }) && ctx.link_condition_ok(c, ctx.controller, &host) // Q4533: must carry ＜Link＞
    };
    let mut cands: Vec<(LinkCandidate, CardId)> = Vec::new();
    {
        for (i, c) in ctx.game.own_hand().iter().enumerate() {
            if accept(c) {
                cands.push((LinkCandidate::Hand(i), c.clone()));
            }
        }
    }
    if let Some(inst) = ctx.game.instance(&host) {
        for (si, source_id, _d) in inst.under_cards_with_ids(ctx.registry) {
            let c = &source_id.to_string();
            if accept(c) {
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
            host,
            source,
            payment: Payment::WithoutPaying, // 「コストを支払わずに」
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// "Delete 1 of your opponent's Digimon with DP ≤ `host`'s effective DP" — shared by the `[When
/// Linking]` (link-card side) and N7 (host side) boxes.
fn delete_le_dp(ctx: &Ctx, host: Iid) -> RunResult {
    let cap = ctx.dp(&host);
    match ctx.pick_digimon_prompt(Filter::opponent_digimon().max_dp(cap), false, &DELETE_PICK)? {
        Some(iid) => Ok(Outcome::Sequence(vec![Op::Delete { iid }])),
        None => Ok(Outcome::Nothing),
    }
}

/// link `[When Linking]` (`ActiveAt::Link`): when Globemon links into a host, that host deletes 1
/// opponent Digimon with DP ≤ the HOST's effective DP.
fn when_linking_delete(ctx: &Ctx) -> RunResult {
    let Some(host) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    delete_le_dp(ctx, host)
}

/// N7 `[Your Turn][Once Per Turn]` "when THIS Digimon (the host) gets linked, delete 1 opp ≤ own DP".
fn when_linked_delete(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Event::Linked { ref members } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Some(host) = ctx
        .self_iid
        .clone()
        .clone()
        .filter(|host| members.iter().any(|m| m.host == *host))
    else {
        return Ok(Outcome::Nothing);
    };
    delete_le_dp(ctx, host)
}

pub static CARD: CardDef = CardDef {
    number: "BT21-023",
    name: "グローブモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Yellow],
    level: CardNumber::new(5),
    dp: CardNumber::new(10000),
    play_cost: CardNumber::new(9),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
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
    traits: &[crate::TypeTrait::GLOBAL, crate::TypeTrait::HERO],
    attribute: Attribute::Social,
    form: Form::AppUltimate,
    app_fusion: &[
        AppFusionReq {
            link_card: "タイムモン",
            from_name: "ドガッチモン",
            cost: 0,
        },
        AppFusionReq {
            link_card: "ドガッチモン",
            from_name: "タイムモン",
            cost: 0,
        },
    ],
    link_dp: 4000,
    link: Some(LinkReq {
        min_level: None,
        traits: &["アプモン"],
        name: None,
        cost: 3,
        name_exact: None,
        in_text: None,
    }),
    properties: &[Property::SecurityAttack(1)],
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
            registrations: &[3],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn] [Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn] [Once Per Turn] When this Digimon gets linked, delete 1 of your opponent’s Digimon with as much or less DP as this Digimon.",
                "【自分のターン】[ターンに1回]このデジモンがリンクしたとき、このデジモンのDP以下の相手のデジモン1体を消滅させる。",
                "【我方回合】［每回合1次］此數碼寶貝連線時，消滅對方1隻DP值低於等於此數碼寶貝的數碼寶貝。",
                "【我方的回合】[每回合1次]当此数码宝贝进行链接时，消灭对方1只DP不高于此数码宝贝DP的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "link-1",
            registrations: &[2],
            section: EffectSection::Link,
            heading: Some(PromptText::new(
                "[When Linking]",
                "【リンク時】",
                "【連線時】",
                "【链接时】",
            )),
            text: PromptText::new(
                "[When Linking] Delete 1 of your opponent's Digimon with as much or less DP as this Digimon.",
                "【リンク時】このデジモンのDP以下の相手のデジモン1体を消滅させる。",
                "【連線時】消滅對方1隻DP值低於等於此數碼寶貝的數碼寶貝。",
                "【链接时】消灭对方1只DP不高于此数码宝贝DP的数码宝贝。",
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
            When::WhenLinking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Link,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_linking_delete(ctx),
            },
        ),
        Effect::new(
            When::AnyLinked,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| when_linked_delete(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // An [Appmon] Lv.4 Digimon with a ＜Link＞ box ([Appmon] host trait) — a valid link candidate.
    static APP4: CardDef = CardDef {
        number: "T-A4",
        name: "App4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::APPMON],
        link: Some(LinkReq {
            min_level: None,
            traits: &["アプモン"],
            name: None,
            cost: 2,
            name_exact: None,
            in_text: None,
        }),
        ..CardDef::EMPTY
    };
    static FOE10: CardDef = CardDef {
        number: "T-F10",
        name: "Foe10mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(10000),
        play_cost: CardNumber::new(10),
        ..CardDef::EMPTY
    };
    static FOE15: CardDef = CardDef {
        number: "T-F15",
        name: "Foe15mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(7),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(15),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn app_fusion_two_ordered_pairs_and_security_attack() {
        assert_eq!(CARD.app_fusion.len(), 2);
        assert!(CARD.app_fusion.iter().all(|r| r.cost == 0));
        let pairs: Vec<(&str, &str)> = CARD
            .app_fusion
            .iter()
            .map(|r| (r.link_card, r.from_name))
            .collect();
        assert!(pairs.contains(&("タイムモン", "ドガッチモン")));
        assert!(pairs.contains(&("ドガッチモン", "タイムモン")));
        assert!(CARD.properties.contains(&Property::SecurityAttack(1)));
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "no dual-colour AND line"
        );
    }

    #[test]
    fn base_dp_does_not_include_link_bonus() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT21-023"]));
        assert_eq!(crate::effective_dp(&g, &reg, 1), 10000, "base DP on top");
    }

    // [On Play]: link a Lv.4 [Appmon] from hand to Globemon for free (memory only paid for the play).
    #[test]
    fn on_play_links_le4_free() {
        let reg = Registry::new(vec![&CARD, &APP4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 9;
        g.memory = 9;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT21-023".into(), "T-A4".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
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
        let glob = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("BT21-023"))
            .expect("Globemon on field");
        assert!(
            glob.links().iter().any(|l| l == "T-A4"),
            "the Lv.4 [Appmon] linked for free"
        );
        assert_eq!(
            c.memory, 0,
            "only the play cost 9 was paid (9 → 0); the link was free"
        );
    }

    // [When Digivolving]: same free-link body driven by an actual digivolve (separate effect slot).
    #[test]
    fn when_digivolving_links_le4_free() {
        static SOURCE: CardDef = CardDef {
            number: "T-SRC23",
            name: "Sourcemon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(6000),
            play_cost: CardNumber::new(6),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SOURCE, &APP4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 9;
        g.memory = 9;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-SRC23"]));
        g.players[0].hand = vec!["BT21-023".into(), "T-A4".into()];
        g.players[0].deck = vec!["T-SRC23".into()]; // §8-1-3 digivolve draw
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
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let glob = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("Globemon on field");
        assert!(
            glob.links().iter().any(|l| l == "T-A4"),
            "the Lv.4 [Appmon] linked for free on digivolve"
        );
    }

    // DP ≤ the host's DP. Drive it by linking Globemon (a fresh in-game link) onto a host.
    static BIGHOST: CardDef = CardDef {
        number: "T-BH",
        name: "BigHostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(10000),
        play_cost: CardNumber::new(10),
        traits: &[crate::TypeTrait::APPMON],
        ..CardDef::EMPTY
    };

    #[test]
    fn when_linking_deletes_le_host_dp() {
        let reg = Registry::new(vec![&CARD, &APP4, &FOE10, &FOE15, &BIGHOST]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 9;
        g.memory = 9;
        g.next_iid = 30;
        // host = a 10000-DP [Appmon] (the cap is the HOST's DP, so only ≤10000 foes die).
        g.players[0].battle.push(inst(1, &["T-BH"])); // a 10000-DP [Appmon] host
        g.players[0].hand = vec!["BT21-023".into()]; // Globemon as a link card in hand
        g.players[1].battle.push(inst(10, &["T-F10"])); // 10000 ≤ host 10000 → eligible
        g.players[1].battle.push(inst(11, &["T-F15"])); // 15000 > 10000 → not eligible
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
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&10) && !options.contains(&11),
                        "only ≤ host-DP foe"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the ≤ host-DP foe deleted on link"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the >host-DP foe survives"
        );
    }

    // N7: a card linked ONTO Globemon (host, 14000) → delete an opp Digimon with DP ≤ 14000.
    #[test]
    fn linked_host_deletes_le_own_dp() {
        let reg = Registry::new(vec![&CARD, &APP4, &FOE10, &FOE15]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 9;
        g.memory = 9;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT21-023"])); // Globemon host (14000)
        g.players[0].hand = vec!["T-A4".into()]; // an [Appmon] link card
        g.players[1].battle.push(inst(10, &["T-F10"])); // 10000 ≤ 14000 → eligible
        g.players[1].battle.push(inst(11, &["T-F15"])); // 15000 > 14000 → not eligible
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
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&10) && !options.contains(&11),
                        "only ≤ own-DP foe"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the ≤own-DP foe deleted when Globemon got linked"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the >own-DP foe survives"
        );
    }
}
