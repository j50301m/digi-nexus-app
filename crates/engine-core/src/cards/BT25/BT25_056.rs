//! BT25-056 Bootmon（ブートモン） — Digimon / Green·Yellow / Lv.5 / DP 7000 / play 7 / Ult./Appmon / Tool /
//!   [Super Boot].
//! Digivolve: 緑黄 Lv.4から4; 全 超から3 (rainbow circle; no color restriction).
//! [Special Digivolution Condition] [App Fusion] [Logimon] & [Craftmon]: Cost 0
//!   (If 2 such cards are linked together, stack the link card on top and digivolve.)
//! [Effect]
//!   ＜Barrier＞
//!   [On Play] [When Digivolving] [When Attacking] If it's your turn, you may link 1 [Social],
//!     [Tool] or [Game] trait Digimon card from your hand or this Digimon's digivolution cards to
//!     this Digimon with the cost reduced by 2.
//!   [All Turns] When this Digimon gets linked, suspend 1 of your opponent's Digimon or Tamers.
//! [Link DP] DP+4000
//! [Link Condition] ＜Link＞ [Appmon] trait: Cost 3
//! [Link Effect] [When Linking] Return 1 of your opponent's suspended Digimon to the bottom of
//!   the deck.
//! [Inherited] (none)
//!
//! References: Q5620, Q6340, §2-3-2.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt25_056::BOUNCE_PICK;
use crate::decision::prompt::catalog::bt25_056::LINK_GATE;
use crate::decision::prompt::catalog::bt25_056::LINK_PICK;
use crate::decision::prompt::catalog::bt25_056::SUSPEND_PICK;

/// "[Social], [Tool] or [Game] trait Digimon card" — the exact-trait link-candidate predicate.
fn social_tool_game_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (crate::card_query::catalog::bt25_056::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::bt25_056::TRAIT_EXACT_2.matches(&d)
            || crate::card_query::catalog::bt25_056::TRAIT_EXACT_3.matches(&d))
}

/// The ＜Link＞-carrying (Q6340) trait-matching candidates from the hand + own digivolution cards.
fn link_candidates(ctx: &Ctx, host: Iid) -> Vec<(LinkCandidate, CardId)> {
    let accept = |c: &CardId| {
        ctx.registry.get(c).is_some_and(social_tool_game_digimon)
            && ctx.link_condition_ok(c, ctx.controller, &host) // Q6340: must carry ＜Link＞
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
    cands
}

/// `[On Play]/[When Digivolving]/[When Attacking]`: on YOUR turn, link a [Social]/[Tool]/[Game]
/// ＜Link＞-carrying Digimon card onto SELF with the cost reduced by 2.
fn op_wd_wa_link(ctx: &ActivationCtx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // "If it's your turn" — the LIVE turn
    }
    let Some(host) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let cands = link_candidates(ctx, host.clone());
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
            host,
            source,
            discount: 2, // "with the cost reduced by 2"
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// `[All Turns]` `When::AnyLinked` (host == self, EVERY link): suspend 1 opponent Digimon or
/// Tamer (mandatory).
fn when_this_gets_linked(ctx: &Ctx) -> RunResult {
    let Event::Linked { ref members } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !members
        .iter()
        .any(|m| Some(m.host.clone()) == ctx.self_iid.clone())
    {
        return Ok(Outcome::Nothing);
    }
    let cands = opponent_digimon_or_tamer(ctx);
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(t) = ctx
        .pick_from_iids_prompt(cands, 1, 1, &SUSPEND_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Suspend { iid: t }]))
}

/// `[Link Effect] [When Linking]` (host acting): return 1 opponent SUSPENDED Digimon to the deck
/// bottom (mandatory).
fn when_linking_bounce(ctx: &Ctx) -> RunResult {
    match ctx.pick_digimon_prompt(
        Filter::opponent_digimon().suspended(true),
        false,
        &BOUNCE_PICK,
    )? {
        Some(t) => Ok(Outcome::Sequence(vec![Op::ReturnToDeckBottom {
            iid: t,
            top: false,
        }])),
        None => Ok(Outcome::Nothing),
    }
}

pub static CARD: CardDef = CardDef {
    number: "BT25-056",
    name: "ブートモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green, Color::Yellow],
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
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
        // Printed rainbow circle: any-color 超, cost 3. Form is a trait.
        DigivolveReq {
            traits: &["超"],
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::SUPER_BOOT],
    attribute: Attribute::Tool,
    form: Form::AppUltimate,
    app_fusion: &[
        AppFusionReq {
            link_card: "ロギモン",
            from_name: "クラフトモン",
            cost: 0,
        },
        AppFusionReq {
            link_card: "クラフトモン",
            from_name: "ロギモン",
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
    properties: &[Property::Barrier],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When this Digimon gets linked, suspend 1 of your opponent's Digimon or Tamers.",
                "【お互いのターン】このデジモンがリンクしたとき、相手のデジモン/テイマー1体をレストさせる。",
                "【雙方回合】此數碼寶貝連線時，使對方1隻數碼寶貝/馴獸師休息。",
                "【双方的回合】当此数码宝贝进行链接时，将对方的1只数码宝贝/驯兽师转换为休息状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving] [When Attacking]",
                "【登場時】【進化時】【アタック時】",
                "【登場時】【進化時】【攻擊時】",
                "【登场时】【进化时】【攻击时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] [When Attacking] If it's your turn, you may link 1 [Social], [Tool] or [Game] trait Digimon card from your hand or this Digimon's digivolution cards to this Digimon with the cost reduced by 2.",
                "【登場時】【進化時】【アタック時】自分のターンなら、自分の手札かこのデジモンの進化元から、特徴「ソーシャル」/「ツール」/「ゲーム」を持つデジモンカード1枚をこのデジモンに支払うコスト-2でリンクできる。",
                "【登場時】【進化時】【攻擊時】若是我方回合，從我方手牌中或從此數碼寶貝的進化元中，1張擁有「社交」/「工具」/「遊戲」特徵的數碼寶貝卡耗費消耗值-2即可與此數碼寶貝連線。",
                "【登场时】【进化时】【攻击时】若在我方的回合中，则可以从我方手牌中或此数码宝贝的进化源中，将1张拥有“社交”/“工具”/“游戏”特征的数码宝贝卡牌以需支付的费用-2与此数码宝贝链接。",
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
                "[When Linking] Return 1 of your opponent's suspended Digimon to the bottom of the deck.",
                "【リンク時】レスト状態の相手のデジモン1体をデッキの下に戻す。",
                "【連線時】將對方1隻休息狀態的數碼寶貝放回卡組下面。",
                "【链接时】将对方1只休息状态的数码宝贝放回到其卡组最下方。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenPlayedDigivolvingOrAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| op_wd_wa_link(ctx),
            },
        ),
        Effect::new(
            When::AnyLinked,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0, // [All Turns], no OPT — every link fires it
                condition: None,
                run: |ctx| when_this_gets_linked(ctx),
            },
        ),
        Effect::new(
            When::WhenLinking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Link,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_linking_bounce(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resting_control_all_rested_targets_remain_selectable() {
        use crate::card_deadline_test_support as witness;
        let registry = Registry::new(crate::cards::all_cards());
        for owner in [0, 1] {
            let mut game = witness::mixed_suspension_game(owner);
            game.players[owner].hand = vec!["EX10-016".into()];
            game.players[owner].battle = vec![witness::instance(1, &["BT25-056"])];
            game.players[1 - owner].battle[1].suspended = true;
            let mut engine = Engine::new(game, &registry);
            assert_eq!(
                witness::act(
                    &mut engine,
                    &registry,
                    Action::Link {
                        player: owner,
                        source: crate::LinkSource::Hand(0),
                        target: 1
                    }
                ),
                StepResult::AwaitDecision
            );
            witness::assert_iid_pick(&engine, SUSPEND_PICK.text(), &[10, 11]);
            assert_eq!(
                witness::answer(&mut engine, &registry, Answer::Iids(vec![11])),
                StepResult::Idle
            );
            assert!(
                engine.committed().players[1 - owner]
                    .battle
                    .iter()
                    .all(|i| i.suspended)
            );
            assert_eq!(engine.committed().memory.abs(), 9);
            assert!(!engine.events().iter().any(|event| matches!(
                event,
                ClientEvent::SuspendChanged {
                    suspended: true,
                    ..
                }
            )));
        }
    }

    #[test]
    fn resting_control_immune_mechanism_target_is_selectable_but_not_suspended() {
        use crate::card_deadline_test_support as witness;
        // Mechanism-only fixture; this is not an official card.
        static IMMUNE_CONTROL: CardDef = CardDef {
            number: "T-IMMUNE-SUSPEND-CONTROL",
            name: "Immune control",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(3),
            dp: CardNumber::new(1000),
            play_cost: CardNumber::new(3),
            persistent: &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::This,
                turn: TurnScope::Always,
                apply: PersistentApply::Conditional {
                    condition: |_| true,
                    grants: &[Modifier::Immune(Immunity::OpponentDigimonEffects)],
                },
            }],
            ..CardDef::EMPTY
        };
        let mut cards = crate::cards::all_cards();
        cards.push(&IMMUNE_CONTROL);
        let registry = Registry::new(cards);
        for owner in [0, 1] {
            let mut game = witness::mixed_suspension_game(owner);
            game.players[owner].hand = vec!["EX10-016".into()];
            game.players[owner].battle = vec![witness::instance(1, &["BT25-056"])];
            game.players[1 - owner].battle[0] = witness::instance(10, &[IMMUNE_CONTROL.number]);
            let mut engine = Engine::new(game, &registry);
            assert_eq!(
                witness::act(
                    &mut engine,
                    &registry,
                    Action::Link {
                        player: owner,
                        source: crate::LinkSource::Hand(0),
                        target: 1
                    }
                ),
                StepResult::AwaitDecision
            );
            witness::assert_iid_pick(&engine, SUSPEND_PICK.text(), &[10, 11]);
            assert_eq!(
                witness::answer(&mut engine, &registry, Answer::Iids(vec![10])),
                StepResult::Idle
            );
            assert!(
                engine.committed().players[1 - owner]
                    .battle
                    .iter()
                    .all(|i| !i.suspended)
            );
            assert_eq!(engine.committed().memory.abs(), 9);
            assert!(!engine.events().iter().any(|event| matches!(
                event,
                ClientEvent::SuspendChanged {
                    suspended: true,
                    ..
                }
            )));
        }
    }

    #[test]
    fn resting_target_public_link_preserves_the_active_tamer() {
        use crate::card_deadline_test_support as witness;
        let registry = Registry::new(crate::cards::all_cards());
        for owner in [0, 1] {
            let mut game = witness::game(owner);
            game.players[owner].hand = vec!["EX10-016".into()];
            game.players[owner].battle = vec![witness::instance(1, &["BT25-056"])];
            let mut rested = witness::instance(10, &["ST5-02"]);
            rested.suspended = true;
            game.players[1 - owner].battle = vec![rested, witness::instance(11, &["ST1-12"])];
            let mut engine = Engine::new(game, &registry);
            assert_eq!(
                witness::act(
                    &mut engine,
                    &registry,
                    Action::Link {
                        player: owner,
                        source: crate::LinkSource::Hand(0),
                        target: 1,
                    }
                ),
                StepResult::AwaitDecision
            );
            let question = engine.decision().unwrap();
            assert_eq!(question.prompt.label.as_ref(), Some(SUSPEND_PICK.text()));
            assert!(
                matches!(question.kind.selection_kind(), DecisionKind::ChooseDigimon { options, .. } if options == &vec![10, 11])
            );
            assert_eq!(
                witness::answer(&mut engine, &registry, Answer::Iids(vec![10])),
                StepResult::Idle
            );
            assert!(
                engine.committed().players[1 - owner]
                    .battle
                    .iter()
                    .any(|i| i.iid == 11 && !i.suspended)
            );
            assert_eq!(engine.committed().memory.abs(), 4);
            assert_eq!(crate::effective_dp(engine.committed(), &registry, 1), 9000);
            assert!(!engine.events().iter().any(|event| matches!(event, ClientEvent::SuspendChanged { card, suspended: true } if card.iid == Some(10) || card.iid == Some(11))));
        }
    }

    // A [Tool] Appmon link card (＜Link＞ cost 2 onto an [Appmon]).
    static TOOL: CardDef = CardDef {
        number: "T-TOOL",
        name: "Toolmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::APPMON],
        attribute: Attribute::Tool,
        link: Some(LinkReq {
            min_level: None,
            traits: &["アプモン"],
            name: None,
            cost: 2,
            name_exact: None,
            in_text: None,
        }),
        link_dp: 2000,
        ..CardDef::EMPTY
    };
    // A [Tool] Digimon WITHOUT a ＜Link＞ box — Q6340: never a candidate.
    static NOLINK: CardDef = CardDef {
        number: "T-NL",
        name: "NoLinkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[],
        attribute: Attribute::Tool,
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::APPMON],
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 12;
        g.next_iid = 40;
        g
    }

    #[test]
    fn static_shape() {
        assert!(CARD.properties.contains(&Property::Barrier));
        assert_eq!(CARD.app_fusion.len(), 2, "both App Fusion pair orders");
        assert!(CARD.app_fusion.iter().all(|r| r.cost == 0));
        assert_eq!(CARD.link.as_ref().map(|l| l.cost), Some(3));
        assert_eq!(CARD.link_dp, 4000);
        assert_eq!(
            CARD.digivolve.len(),
            3,
            "includes the printed rainbow form route"
        );
        assert!(CARD.digivolve.iter().all(|r| r.colors.len() <= 1));
        assert!(test_base_traits(&CARD).any(|t| t == "アプモン"));
        assert!(
            social_tool_game_digimon(LiveCard::loose(&CARD)),
            "§2-3-2: [Tool] is Bootmon's attribute cell, and the attribute cell is a trait — the \
             predicate sees it. (Bootmon is the link HOST here, never its own candidate: \
             `link_candidates` reads the hand and its own digivolution cards.)"
        );
    }

    // [On Play] (your turn): link the [Tool] hand card at cost 2 − 2 = 0 (the ＜Link＞-less one is
    // not offered, Q6340); the self-link then fires the MANDATORY [All Turns] gets-linked suspend.
    #[test]
    fn on_play_links_discounted_and_suspends_on_gets_linked() {
        let reg = Registry::new(vec![&CARD, &TOOL, &NOLINK, &OPP]);
        let mut g = base();
        g.players[0].hand = vec!["BT25-056".into(), "T-NL".into(), "T-TOOL".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { options, .. } => {
                    assert_eq!(
                        options,
                        vec!["T-TOOL".to_string()],
                        "Q6340: the ＜Link＞-less [Tool] card is not offered"
                    );
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.memory,
            12 - 7,
            "play cost 7 paid; the link cost 2 − 2 = 0"
        );
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().is_some_and(|t| t == "BT25-056"))
            .expect("Bootmon on the field");
        assert_eq!(me.links().len(), 1, "the [Tool] card linked onto Bootmon");
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .is_some_and(|i| i.suspended),
            "the gets-linked box suspended the opponent's Digimon"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, me.iid),
            7000 + 2000,
            "the linked card's [Link DP] rides Bootmon"
        );
    }

    // [Link Effect] [When Linking]: linking Bootmon onto an [Appmon] host returns 1 opponent
    // SUSPENDED Digimon to the deck bottom (the unsuspended one is not a candidate).
    #[test]
    fn when_linking_bounces_suspended_digimon_to_deck_bottom() {
        let reg = Registry::new(vec![&CARD, &HOST, &OPP, &FILL]);
        let mut g = base();
        g.memory = 5;
        g.players[0].battle.push(inst(1, &["T-HOST"], false));
        g.players[0].hand = vec!["BT25-056".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"], true)); // suspended — the only candidate
        g.players[1].battle.push(inst(11, &["T-OPP"], false));
        g.players[1].deck = vec!["T-FILL".into(); 2];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Link {
            player: 0,
            source: LinkSource::Hand(0),
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(options, vec![10], "only the SUSPENDED opponent Digimon");
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.memory,
            5 - 3,
            "the ＜Link＞ cost 3 was paid (a normal link)"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the suspended one left"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the unsuspended one stayed"
        );
        assert_eq!(
            c.players[1].deck.first().map(|card| card.as_str()),
            Some("T-OPP"),
            "returned to the BOTTOM of the deck"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            7000 + 4000,
            "Bootmon's [Link DP] +4000 rides the host"
        );
    }
}
