//! BT25-072 Shutmon（シャットモン） — Digimon / Black·Purple / Lv.5 / DP 7000 / play 7 / Ult./Appmon / Tool /
//!   [Forced Termination].
//! Digivolve: 黒紫 Lv.4から4; 全 超から3 (rainbow circle; no color restriction).
//! [Special Digivolution Condition]
//!   [App Fusion] [Logamon] & [Timemon]: Cost 0
//!   (If 2 such cards are linked together, stack the link card on top and digivolve.)
//! [Effect]
//!   ＜Jamming＞
//!   [On Play] [When Digivolving] [When Attacking] If it's your turn, you may link 1 [Social],
//!     [Tool] or [Game] trait Digimon card from your trash or this Digimon's digivolution cards
//!     to this Digimon with the cost reduced by 2.
//!   [All Turns] [Once Per Turn] When this Digimon gets linked, 1 of your opponent's Digimon or
//!     Tamers can't digivolve until their turn ends.
//! [Link DP] DP+4000
//! [Link Condition] ＜Link＞ [Appmon] trait: Cost 3
//! [Link Effect] [When Linking] 2 of your opponent's Digimon or Tamers can't unsuspend until
//!   their turn ends.
//!
//! References: Q4581, Q6368, §10-1, §15-10-2-1.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt25_072::LINK_GATE;
use crate::decision::prompt::catalog::bt25_072::LINK_PICK;
use crate::decision::prompt::catalog::bt25_072::NO_DIGIVOLVE_PICK;
use crate::decision::prompt::catalog::bt25_072::NO_UNSUSPEND_PICK;

/// A [Social], [Tool] or [Game] trait Digimon card.
fn social_tool_game_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (crate::card_query::catalog::bt25_072::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::bt25_072::TRAIT_EXACT_2.matches(&d)
            || crate::card_query::catalog::bt25_072::TRAIT_EXACT_3.matches(&d))
}

/// The opponent's non-facedown Digimon/Tamer instances (the card-type union `Filter` can't
/// express).
fn opponent_digimon_or_tamers(ctx: &Ctx) -> Vec<Iid> {
    ctx.game
        .battle(ctx.controller ^ 1)
        .filter(|i| {
            top_card_def(ctx.game, ctx.registry, i.iid())
                .is_some_and(|d| d.is_digimon() || d.is_tamer())
        })
        .map(|i| i.iid())
        .collect()
}

/// Tri-timing `[On Play]`/`[When Digivolving]`/`[When Attacking]`: if it's your turn, you may
/// link 1 [Social]/[Tool]/[Game] Digimon card (trash / own digivolution cards) to this Digimon
/// with the cost reduced by 2.
fn link_discounted(ctx: &ActivationCtx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // "If it's your turn"
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let p = ctx.controller;

    let mut cands: Vec<(LinkCandidate, CardId)> = Vec::new();
    {
        for (i, c) in ctx.game.trash(p).iter().enumerate() {
            // Q6368: only a card that HAS a ＜Link＞ box, whose [Link Condition] self accepts.
            if ctx.registry.get(c).is_some_and(social_tool_game_digimon)
                && ctx.link_condition_ok(c, p, &me)
            {
                cands.push((LinkCandidate::Trash(i), c.clone()));
            }
        }
    }
    if let Some(inst) = ctx.game.instance(&me) {
        for (si, source_id, _d) in inst.under_cards_with_ids(ctx.registry) {
            let c = &source_id.to_string();
            if ctx.registry.get(c).is_some_and(social_tool_game_digimon)
                && ctx.link_condition_ok(c, p, &me)
            {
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

        Ok(Outcome::Sequence(vec![Op::LinkCard {
            host: me,
            source,
            discount: 2,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// `[All Turns][OPT]` `When::AnyLinked` (gate host == self): 1 opponent Digimon or Tamer can't
/// digivolve until their turn ends (mandatory; none → nothing).
fn when_linked_lock_digivolve(ctx: &Ctx) -> RunResult {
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
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if host != me {
        return Ok(Outcome::Nothing); // "when THIS Digimon gets linked"
    }
    let cands = opponent_digimon_or_tamers(ctx);
    let dur = until_their_turn_end(ctx);
    match ctx
        .pick_from_iids_prompt(cands, 1, 1, &NO_DIGIVOLVE_PICK)?
        .first()
    {
        Some(target) => Ok(Outcome::Sequence(vec![Op::Restrict {
            iid: target.clone(),
            restriction: Restriction::Digivolve,
            duration: dur,
        }])),
        None => Ok(Outcome::Nothing),
    }
}

/// `[Link Effect] [When Linking]` (host = acting instance): 2 opponent Digimon or Tamers can't
/// unsuspend until their turn ends (mandatory mass pick, §15-10-2-1 do-what-you-can).
fn when_linking_lock_unsuspend(ctx: &Ctx) -> RunResult {
    let cands = opponent_digimon_or_tamers(ctx);
    let n = cands.len().min(2) as u8;
    if n == 0 {
        return Ok(Outcome::Nothing);
    }
    let dur = until_their_turn_end(ctx);
    let picked = ctx.pick_from_iids_prompt(cands, n, n, &NO_UNSUSPEND_PICK)?;
    let ops: Vec<Op> = Simultaneous::Restrict {
        targets: picked,
        restriction: Restriction::Unsuspend,
        duration: dur,
    }
    .into_ops();
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

pub static CARD: CardDef = CardDef {
    number: "BT25-072",
    name: "シャットモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Purple],
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        // §4-24: the printed Black·Purple line = two single-colour OR lines.
        DigivolveReq {
            colors: &[Color::Black],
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
        // Printed rainbow circle: any-color 超, cost 3. Form is a trait.
        DigivolveReq {
            traits: &["超"],
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::FORCED_TERMINATION],
    attribute: Attribute::Tool,
    form: Form::AppUltimate,
    app_fusion: &[
        AppFusionReq {
            link_card: "ロガモン",
            from_name: "タイムモン",
            cost: 0,
        },
        AppFusionReq {
            link_card: "タイムモン",
            from_name: "ロガモン",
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
    properties: &[Property::Jamming],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving] [When Attacking]",
                "【登場時】【進化時】【アタック時】",
                "【登場時】【進化時】【攻擊時】",
                "【登场时】【进化时】【攻击时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] [When Attacking] If it's your turn, you may link 1 [Social], [Tool] or [Game] trait Digimon card from your trash or this Digimon's digivolution cards to this Digimon with the cost reduced by 2.",
                "【登場時】【進化時】【アタック時】自分のターンなら、自分のトラッシュかこのデジモンの進化元から、特徴「ソーシャル」/「ツール」/「ゲーム」を持つデジモンカード1枚をこのデジモンに支払うコスト-2でリンクできる。",
                "【登場時】【進化時】【攻擊時】若是我方回合，從我方廢卡區中或從此數碼寶貝的進化元中，1張擁有「社交」/「工具」/「遊戲」特徵的數碼寶貝卡耗費消耗值-2即可與此數碼寶貝連線。",
                "【登场时】【进化时】【攻击时】若在我方的回合中，则可以从我方废弃区中或此数码宝贝的进化源中，将1张拥有“社交”/“工具”/“游戏”特征的数码宝贝卡牌以需支付的费用-2与此数码宝贝链接。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[3],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターン1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When this Digimon gets linked, 1 of your opponent's Digimon or Tamers can't digivolve until their turn ends.",
                "【お互いのターン】[ターン1回]このデジモンがリンクしたとき、相手のターン終了まで、相手のデジモン/テイマー1体は進化できない。",
                "【雙方回合】［每回合1次］此數碼寶貝連線時，在對方回合結束前，對方1隻數碼寶貝/馴獸師無法進化。",
                "【双方的回合】[每回合1次]当此数码宝贝进行链接时，直到对方的回合结束为止，对方的1只数码宝贝/驯兽师无法进化。",
            ),
        },
        EffectText {
            passive: &[],
            id: "link-1",
            registrations: &[4],
            section: EffectSection::Link,
            heading: Some(PromptText::new(
                "[When Linking]",
                "【リンク時】",
                "【連線時】",
                "【链接时】",
            )),
            text: PromptText::new(
                "[When Linking] 2 of your opponent's Digimon or Tamers can't unsuspend until their turn ends.",
                "【リンク時】相手のターン終了まで、相手のデジモン/テイマー2体はアクティブにならない。",
                "【連線時】在對方回合結束前，對方2隻數碼寶貝/馴獸師無法為活動狀態。",
                "【链接时】直到对方的回合结束为止，对方的2只数码宝贝/驯兽师无法转换为活跃状态。",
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
                run: |ctx| link_discounted(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| link_discounted(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| link_discounted(ctx),
            },
        ),
        Effect::new(
            When::AnyLinked,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| when_linked_lock_digivolve(ctx),
            },
        ),
        // [Link Effect] [When Linking].
        Effect::new(
            When::WhenLinking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Link,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_linking_lock_unsuspend(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Tool] Digimon with a ＜Link＞ box (cost 3) accepting any host — the linkable candidate.
    static TOOL: CardDef = CardDef {
        number: "T-TOOL",
        name: "Toolmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[],
        attribute: Attribute::Tool,
        link: Some(LinkReq {
            min_level: None,
            traits: &[],
            name: None,
            cost: 3,
            name_exact: None,
            in_text: None,
        }),
        link_dp: 1000,
        ..CardDef::EMPTY
    };
    // A [Tool] Digimon WITHOUT a ＜Link＞ box — Q6368: never linkable.
    static NOLINK: CardDef = CardDef {
        number: "T-NOLNK",
        name: "Nolinkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[],
        attribute: Attribute::Tool,
        ..CardDef::EMPTY
    };
    // An [Appmon] host Shutmon can be linked TO (its own [Link Condition] needs [Appmon]).
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::APPMON],
        ..CardDef::EMPTY
    };
    static OPPTAMER: CardDef = CardDef {
        number: "T-OTAMER",
        name: "Oppmon Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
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

    // [On Play]: link the [Tool] card from the trash at cost 3 − 2 = 1; the no-＜Link＞ [Tool]
    // card is not offered (Q6368). The gets-linked box then locks the opponent's Tamer.
    #[test]
    fn on_play_links_from_trash_discounted_then_locks_digivolve() {
        let reg = Registry::new(vec![&CARD, &TOOL, &NOLINK, &OPPTAMER, &FILL]);
        let mut g = base();
        g.players[0].hand = vec!["BT25-072".into()];
        g.players[0].trash = vec!["T-NOLNK".into(), "T-TOOL".into()];
        g.players[1].battle.push(inst(10, &["T-OTAMER"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 12 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { options, .. } => {
                    assert_eq!(
                        options,
                        vec!["T-TOOL".to_string()],
                        "Q6368: only the card WITH a ＜Link＞ box is offered"
                    );
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![10])),
            };
        }
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().is_some_and(|t| t == "BT25-072"))
            .expect("Shutmon in play");
        assert!(
            me.links().contains(&"T-TOOL".to_string()),
            "the trash card linked"
        );
        assert_eq!(c.memory, 10 - 7 - 1, "play 7 + link cost 3−2 = 1");
        assert!(
            crate::state::restriction_active(c, &reg, 10, Restriction::Digivolve),
            "the gets-linked box locked the opponent Tamer's digivolution"
        );
        // The linked card's own [Link DP] is live on the host: 7000 + 1000.
        assert_eq!(crate::effective_dp(c, &reg, me.iid), 7000 + 1000);
    }

    // [When Digivolving] (effect index 1): digivolving into Shutmon also offers the link.
    #[test]
    fn when_digivolving_links_from_trash_discounted() {
        static SRC4: CardDef = CardDef {
            number: "T-SRC4",
            name: "Src4mon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SRC4, &TOOL]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-SRC4"], false));
        g.players[0].hand = vec!["BT25-072".into()];
        g.players[0].trash = vec!["T-TOOL".into()];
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
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("シャットモン");
        assert!(
            me.links().contains(&"T-TOOL".to_string()),
            "the trash card linked"
        );
    }

    // [When Attacking] (effect index 2): attacking also offers the link.
    #[test]
    fn when_attacking_links_from_trash_discounted() {
        let reg = Registry::new(vec![&CARD, &TOOL, &FILL]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT25-072"], false));
        g.players[0].trash = vec!["T-TOOL".into()];
        g.players[1].security = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[Answer::Optional(Some(Box::new(Answer::Indices(vec![0]))))],
        );
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("シャットモン");
        assert!(
            me.links().contains(&"T-TOOL".to_string()),
            "the trash card linked"
        );
    }

    // "If it's your turn": an effect-play of Shutmon on the OPPONENT's turn (P0 acts, Shutmon
    // enters on P1's side) skips the link box — controller p1's turn check fails.
    #[test]
    fn link_box_skipped_on_opponents_turn() {
        // A P0 [Main] Tamer that plays the OPPONENT's trash card 0 for free.
        static REVIVER: CardDef = CardDef {
            number: "T-REV",
            name: "リバイブモン",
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
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::PlayCardFromZone {
                                player: ctx.controller ^ 1,
                                zone: Zone::Trash,
                                index: 0,
                                payment: Payment::WithoutPaying,
                                trigger_on_play: true,
                                then_grant: None,
                                enters_suspended: false,
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &TOOL, &REVIVER, &FILL]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-REV"], false));
        g.players[1].trash = vec!["BT25-072".into(), "T-TOOL".into()];
        let mut e = Engine::new(g, &reg);
        // P0's turn: Shutmon enters on P1's side with a linkable [Tool] card in P1's trash —
        // "If it's your turn" fails for its controller (p1), so no gate is offered.
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            if matches!(e.decision().expect("d").kind, DecisionKind::YesNo) {
                panic!("the link gate must not be offered on the controller's opponent's turn");
            }
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.stack_top().is_some_and(|t| t == "BT25-072")),
            "Shutmon was effect-played onto the opponent's board"
        );
    }

    // [Link Effect] [When Linking]: linking Shutmon (from hand) onto an [Appmon] host locks 2
    // opponent Digimon/Tamers out of unsuspending.
    #[test]
    fn when_linking_locks_two_opponents() {
        let reg = Registry::new(vec![&CARD, &HOST, &OPPTAMER, &FILL]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-HOST"], false));
        g.players[0].hand = vec!["BT25-072".into()];
        g.players[1].battle.push(inst(10, &["T-FILL"], false));
        g.players[1].battle.push(inst(11, &["T-OTAMER"], false));
        g.players[1].battle.push(inst(12, &["T-FILL"], false));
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
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&11),
                        "the opponent Tamer is among the lock targets"
                    );
                    e.answer_choice(Answer::Iids(vec![10, 11]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![10, 11])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].battle[0]
                .links()
                .contains(&"BT25-072".to_string()),
            "Shutmon attached as a link card"
        );
        assert_eq!(c.memory, 10 - 3, "the ＜Link＞ cost 3 paid");
        assert!(crate::state::restriction_active(
            c,
            &reg,
            10,
            Restriction::Unsuspend
        ));
        assert!(crate::state::restriction_active(
            c,
            &reg,
            11,
            Restriction::Unsuspend
        ));
        assert!(
            !crate::state::restriction_active(c, &reg, 12, Restriction::Unsuspend),
            "only the 2 picked are locked"
        );
    }
}
