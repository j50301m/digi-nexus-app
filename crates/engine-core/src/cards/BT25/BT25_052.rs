//! BT25-052 Logimon（ロギモン） — Digimon / Green·Red / Lv.4 / DP 6000 / play 5 / Sup./Appmon / Social /
//!   [Login].
//! Digivolve: 緑赤 Lv.3から3; 全 並から2 (rainbow circle; no color restriction).
//! [Special Digivolution Condition] [App Fusion] [Onmon] & [Gatchmon]: Cost 0
//!   (If 2 such cards are linked together, stack the link card on top and digivolve.)
//! [Effect]
//!   [Main] [Once Per Turn] You may link 1 [Social], [Tool] or [Game] trait Digimon card from your
//!     hand or this Digimon's digivolution cards to this Digimon with the cost reduced by 1.
//!   [Your Turn] [Once Per Turn] When this Digimon gets linked, if you have 1 or fewer Tamers, you
//!     may play 1 [Kazuki & Itsuki] from your hand without paying the cost.
//! [Link DP] DP+3000
//! [Link Condition] ＜Link＞ [Appmon] trait: Cost 2
//! [Link Effect] [When Linking] Suspend 1 of your opponent's Digimon or Tamers.
//! [Inherited] (none)
//!
//! References: Q5620, Q6328, §2-3-1-2.

use crate::card_query::catalog::bt25_052 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt25_052::LINK_GATE;
use crate::decision::prompt::catalog::bt25_052::LINK_PICK;
use crate::decision::prompt::catalog::bt25_052::PLAY_TAMER_GATE;
use crate::decision::prompt::catalog::bt25_052::PLAY_TAMER_PICK;
use crate::decision::prompt::catalog::bt25_052::SUSPEND_PICK;

/// "[Social], [Tool] or [Game] trait Digimon card" — the exact-trait link-candidate predicate.
fn social_tool_game_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (crate::card_query::catalog::bt25_052::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::bt25_052::TRAIT_EXACT_2.matches(&d)
            || crate::card_query::catalog::bt25_052::TRAIT_EXACT_3.matches(&d))
}

/// The ＜Link＞-carrying (Q6328) trait-matching candidates from the hand + own digivolution cards.
fn link_candidates(ctx: &Ctx, host: Iid) -> Vec<(LinkCandidate, CardId)> {
    let accept = |c: &CardId| {
        ctx.registry.get(c).is_some_and(social_tool_game_digimon)
            && ctx.link_condition_ok(c, ctx.controller, &host) // Q6328: must carry ＜Link＞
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

/// `[Main][OPT]`: link a [Social]/[Tool]/[Game] ＜Link＞-carrying Digimon card onto SELF with the
/// cost reduced by 1.
fn main_link(ctx: &ActivationCtx) -> RunResult {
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
            discount: 1, // "with the cost reduced by 1"
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// Your battle-area Tamer tops.
fn your_tamer_count(ctx: &Ctx) -> usize {
    ctx.game
        .battle(ctx.controller)
        .filter(|i| top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| d.is_tamer()))
        .count()
}

/// `[Your Turn][OPT]` `When::AnyLinked` (host == self): with ≤1 of your Tamers, you may play 1
/// [Kazuki & Itsuki] from your hand for free.
fn when_this_gets_linked(ctx: &ActivationCtx) -> RunResult {
    let Event::Linked { ref members } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !members
        .iter()
        .any(|m| Some(m.host.clone()) == ctx.self_iid.clone())
    {
        return Ok(Outcome::Nothing);
    }
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // "this Digimon" + [Your Turn]
    }
    if your_tamer_count(ctx) > 1 {
        return Ok(Outcome::Nothing); // "if you have 1 or fewer Tamers"
    }
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry
                .get(c)
                .is_some_and(|d| query::PRINTED_1.matches(&d))
        })
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY_TAMER_GATE, |ctx| {
        let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
        let Some((index, _)) = ctx
            .for_play(
                ctx.controller,
                CardZone::Hand,
                ctx.pick_from_cards_prompt(opts, 1, 1, &PLAY_TAMER_PICK),
            )?
            .first()
            .and_then(|&j| cands.get(j).cloned())
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
            payment: Payment::WithoutPaying,
            player: ctx.controller,
            zone: Zone::Hand,
            index,
            trigger_on_play: true,
            then_grant: None,
            enters_suspended: false,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// `[Link Effect] [When Linking]` (host acting): suspend 1 opponent Digimon or Tamer (mandatory).
fn when_linking_suspend(ctx: &Ctx) -> RunResult {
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

pub static CARD: CardDef = CardDef {
    number: "BT25-052",
    name: "ロギモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green, Color::Red],
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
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
        // Printed rainbow circle: any-color 並, cost 2. Form is a trait.
        DigivolveReq {
            traits: &["並"],
            cost: 2,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::LOGIN],
    attribute: Attribute::Social,
    form: Form::AppSuper,
    app_fusion: &[
        AppFusionReq {
            link_card: "オンモン",
            from_name: "ガッチモン",
            cost: 0,
        },
        AppFusionReq {
            link_card: "ガッチモン",
            from_name: "オンモン",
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
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main] [Once Per Turn]",
                "【メイン】[ターン1回]",
                "【主要】［每回合1次］",
                "【主要】[每回合1次]",
            )),
            text: PromptText::new(
                "[Main] [Once Per Turn] You may link 1 [Social], [Tool] or [Game] trait Digimon card from your hand or this Digimon's digivolution cards to this Digimon with the cost reduced by 1.",
                "【メイン】[ターン1回]自分の手札かこのデジモンの進化元から、特徴「ソーシャル」/「ツール」/「ゲーム」を持つデジモンカード1枚をこのデジモンに支払うコスト-1でリンクできる。",
                "【主要】［每回合1次］從我方手牌中或從此數碼寶貝的進化元中，1張擁有「社交」/「工具」/「遊戲」特徵的數碼寶貝卡耗費消耗值-1即可與此數碼寶貝連線。",
                "【主要】[每回合1次]可以从我方手牌中或此数码宝贝的进化源中，将1张拥有“社交”/“工具”/“游戏”特征的数码宝贝卡牌以需支付的费用-1与此数码宝贝链接。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn] [Once Per Turn]",
                "【自分のターン】[ターン1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn] [Once Per Turn] When this Digimon gets linked, if you have 1 or fewer Tamers, you may play 1 [Kazuki & Itsuki] from your hand without paying the cost.",
                "【自分のターン】[ターン1回]このデジモンがリンクしたとき、自分のテイマーが1体以下なら、自分の手札から、「カズキ&イツキ」1枚をコストを支払わず登場できる。",
                "【我方回合】［每回合1次］此數碼寶貝連線時，若我方馴獸師在1隻以下，從我方手牌中，1張「一樹＆五月」不需耗費消耗值即可登場。",
                "【我方的回合】[每回合1次]当此数码宝贝进行链接时，若我方场上存在的驯兽师不多于1张，则可以从我方的手牌中，不支付费用登场1张“一辉＆一希”。",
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
                "[When Linking] Suspend 1 of your opponent's Digimon or Tamers.",
                "【リンク時】相手のデジモン/テイマー1体をレストさせる。",
                "【連線時】使對方1隻數碼寶貝/馴獸師休息。",
                "【链接时】将对方的1只数码宝贝/驯兽师转换为休息状态。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| main_link(ctx),
            },
        ),
        Effect::new(
            When::AnyLinked,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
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
                run: |ctx| when_linking_suspend(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resting_target_public_link_selects_a_rested_digimon() {
        use crate::card_deadline_test_support as witness;
        let registry = Registry::new(crate::cards::all_cards());
        for owner in [0, 1] {
            let mut game = witness::mixed_suspension_game(owner);
            game.players[owner].hand = vec!["BT25-052".into()];
            game.players[owner].battle = vec![witness::instance(1, &["EX10-017"])];
            let mut engine = Engine::new(game, &registry);
            let step = witness::act(
                &mut engine,
                &registry,
                Action::Link {
                    player: owner,
                    source: crate::LinkSource::Hand(0),
                    target: 1,
                },
            );
            assert_eq!(
                witness::default_pending_order(&mut engine, &registry, step),
                StepResult::AwaitDecision
            );
            assert!(
                engine.game().players[1 - owner]
                    .battle
                    .iter()
                    .any(|i| i.iid == 10 && i.suspended)
            );
            assert!(
                engine.game().players[1 - owner]
                    .battle
                    .iter()
                    .any(|i| i.iid == 11 && !i.suspended)
            );
            witness::assert_iid_pick(&engine, SUSPEND_PICK.text(), &[10, 11]);
            let step = witness::answer(&mut engine, &registry, Answer::Iids(vec![10]));
            assert_eq!(
                witness::default_pending_order(&mut engine, &registry, step),
                StepResult::Idle
            );
            assert!(
                engine.committed().players[1 - owner]
                    .battle
                    .iter()
                    .any(|i| i.iid == 11 && !i.suspended)
            );
            assert_eq!(engine.committed().memory.abs(), 8);
            assert_eq!(
                engine.committed().players[owner].battle[0].links(),
                &["BT25-052".to_string()]
            );
            assert!(!engine.events().iter().any(|event| matches!(event, ClientEvent::SuspendChanged { card, suspended: true } if card.iid == Some(10) || card.iid == Some(11))));
        }
    }

    // A [Social] Appmon link card (＜Link＞ cost 2 onto an [Appmon]).
    static SOC: CardDef = CardDef {
        number: "T-SOC",
        name: "Socmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::APPMON],
        attribute: Attribute::Social,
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
    // A [Social] Digimon WITHOUT a ＜Link＞ box — Q6328: never a candidate.
    static NOLINK: CardDef = CardDef {
        number: "T-NL",
        name: "NoLinkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[],
        attribute: Attribute::Social,
        ..CardDef::EMPTY
    };
    static KI: CardDef = CardDef {
        number: "T-KI",
        name: "カズキ＆イツキ",
        card_type: CardType::Tamer,
        colors: &[Color::Green, Color::Red],
        play_cost: CardNumber::new(3),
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

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 40;
        g
    }

    // [Main][OPT]: link the [Social] hand card at cost 2 − 1 = 1 (the ＜Link＞-less [Social] card
    // is not offered, Q6328); the self-link then fires the [Your Turn] gets-linked box → play
    // [Kazuki & Itsuki] for free (0 Tamers ≤ 1).
    #[test]
    fn main_link_discounted_then_plays_kazuki_itsuki() {
        let reg = Registry::new(vec![&CARD, &SOC, &NOLINK, &KI]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT25-052"]));
        g.players[0].hand = vec!["T-NL".into(), "T-SOC".into(), "T-KI".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            let d = e.decision().expect("d");
            let label = d.prompt.label.clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { options, .. } => {
                    if label.as_ref() == Some(&LINK_PICK) {
                        assert_eq!(
                            options,
                            vec!["T-SOC".to_string()],
                            "Q6328: the ＜Link＞-less [Social] card is not offered"
                        );
                    } else {
                        assert_eq!(label.as_ref(), Some(PLAY_TAMER_PICK.text()));
                        assert_eq!(options, vec!["T-KI".to_string()]);
                    }
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.memory,
            5 - 1,
            "link cost 2 − 1 discount = 1 paid; the Tamer play was free"
        );
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("ロギモン");
        assert_eq!(me.links().len(), 1, "the [Social] card linked onto Logimon");
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().is_some_and(|t| t == "T-KI")),
            "[Kazuki & Itsuki] was played from the hand"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            6000 + 2000,
            "the linked card's [Link DP] rides Logimon"
        );
    }

    // The gets-linked box is gated on "1 or fewer Tamers": with 2 Tamers already in play the play
    // half never offers (the link still lands).
    #[test]
    fn gets_linked_skipped_with_two_tamers() {
        let reg = Registry::new(vec![&CARD, &SOC, &KI]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT25-052"]));
        g.players[0].battle.push(inst(2, &["T-KI"]));
        g.players[0].battle.push(inst(3, &["T-KI"]));
        g.players[0].hand = vec!["T-SOC".into(), "T-KI".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut offered_play = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            let d = e.decision().expect("d");
            let label = d.prompt.label.clone();
            if label.as_ref() == Some(&PLAY_TAMER_GATE) {
                offered_play = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(!offered_play, "2 Tamers > 1 — the play half is skipped");
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("ロギモン");
        assert_eq!(me.links().len(), 1, "the link itself still landed");
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-KI"),
            "the hand Tamer stayed"
        );
    }

    // [Link Effect] [When Linking]: linking Logimon onto an [Appmon] host suspends 1 opponent
    // Digimon or Tamer (mandatory).
    #[test]
    fn when_linking_as_link_card_suspends() {
        let reg = Registry::new(vec![&CARD, &HOST, &OPP, &KI]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-HOST"]));
        g.players[0].hand = vec!["BT25-052".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        g.players[1].battle.push(inst(11, &["T-KI"])); // an opponent Tamer — also a candidate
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
                    assert!(
                        options.contains(&10) && options.contains(&11),
                        "Digimon AND Tamer"
                    );
                    e.answer_choice(Answer::Iids(vec![11]))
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
            5 - 2,
            "the ＜Link＞ cost 2 was paid (a normal link)"
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 11)
                .is_some_and(|i| i.suspended),
            "[When Linking] suspended the picked opponent Tamer"
        );
    }

    // The official per-card circle text is independently retained in
    // crates/engine-core/src/fixtures/appmon-ordinary-form-routes.json. Level 99 isolates the form
    // requirement from every printed colored level route, including same-grade negatives.
    const fn form_source(form: Form, colors: &'static [Color]) -> CardDef {
        CardDef {
            number: "T438-FORM",
            name: "Form source",
            card_type: CardType::Digimon,
            colors,
            form,
            level: CardNumber::new(99),
            dp: CardNumber::new(1000),
            ..CardDef::EMPTY
        }
    }

    const fn form_in_every_color(form: Form) -> [CardDef; 7] {
        [
            form_source(form, &[Color::Red]),
            form_source(form, &[Color::Blue]),
            form_source(form, &[Color::Yellow]),
            form_source(form, &[Color::Green]),
            form_source(form, &[Color::Black]),
            form_source(form, &[Color::Purple]),
            form_source(form, &[Color::White]),
        ]
    }

    static FORM_SOURCES: [[CardDef; 7]; 5] = [
        form_in_every_color(Form::AppStandard),
        form_in_every_color(Form::AppSuper),
        form_in_every_color(Form::AppUltimate),
        form_in_every_color(Form::AppGod),
        form_in_every_color(Form::Rookie),
    ];

    #[test]
    fn all_printed_app_form_circles_accept_any_color_and_reject_other_forms() {
        let targets: &[(&CardDef, Form, i32)] = &[
            (&crate::cards::card_ad1_005::CARD, Form::AppUltimate, 4),
            (&crate::cards::card_ex10_017::CARD, Form::AppStandard, 3),
            (&crate::cards::card_bt21_018::CARD, Form::AppStandard, 3),
            (&crate::cards::card_bt21_023::CARD, Form::AppSuper, 4),
            (&crate::cards::card_bt21_043::CARD, Form::AppStandard, 2),
            (&crate::cards::card_bt21_059::CARD, Form::AppStandard, 2),
            (&crate::cards::card_bt21_070::CARD, Form::AppStandard, 2),
            (&crate::cards::card_bt21_071::CARD, Form::AppStandard, 2),
            (&crate::cards::card_bt21_073::CARD, Form::AppSuper, 4),
            (&crate::cards::card_bt21_074::CARD, Form::AppSuper, 4),
            (&crate::cards::card_bt21_101::CARD, Form::AppUltimate, 5),
            (&crate::cards::card_bt22_009::CARD, Form::AppStandard, 2),
            (&crate::cards::card_bt22_033::CARD, Form::AppStandard, 3),
            (&crate::cards::card_bt22_035::CARD, Form::AppSuper, 4),
            (&crate::cards::card_bt22_039::CARD, Form::AppUltimate, 4),
            (&crate::cards::card_bt22_050::CARD, Form::AppStandard, 2),
            (&crate::cards::card_bt22_058::CARD, Form::AppStandard, 2),
            (&crate::cards::card_bt22_075::CARD, Form::AppSuper, 4),
            (&crate::cards::card_bt23_009::CARD, Form::AppStandard, 2),
            (&crate::cards::card_bt23_021::CARD, Form::AppStandard, 3),
            (&crate::cards::card_bt23_022::CARD, Form::AppSuper, 4),
            (&crate::cards::card_bt23_024::CARD, Form::AppUltimate, 4),
            (&crate::cards::card_bt23_028::CARD, Form::AppStandard, 2),
            (&crate::cards::card_bt23_033::CARD, Form::AppSuper, 4),
            (&crate::cards::card_bt23_052::CARD, Form::AppStandard, 2),
            (&crate::cards::card_bt24_036::CARD, Form::AppStandard, 2),
            (&crate::cards::card_bt24_038::CARD, Form::AppSuper, 4),
            (&crate::cards::card_bt24_056::CARD, Form::AppStandard, 2),
            (&crate::cards::card_bt24_057::CARD, Form::AppStandard, 2),
            (&crate::cards::card_bt24_071::CARD, Form::AppStandard, 3),
            (&crate::cards::card_bt24_077::CARD, Form::AppSuper, 4),
            (&crate::cards::card_bt24_079::CARD, Form::AppUltimate, 4),
            (&crate::cards::card_bt25_036::CARD, Form::AppStandard, 2),
            (&crate::cards::card_bt25_052::CARD, Form::AppStandard, 2),
            (&crate::cards::card_bt25_056::CARD, Form::AppSuper, 3),
            (&crate::cards::card_bt25_060::CARD, Form::AppUltimate, 4),
            (&crate::cards::card_bt25_070::CARD, Form::AppStandard, 2),
            (&crate::cards::card_bt25_072::CARD, Form::AppSuper, 3),
            (&crate::cards::card_ex10_014::CARD, Form::AppStandard, 2),
            (&crate::cards::card_ex10_019::CARD, Form::AppSuper, 4),
            (&crate::cards::card_ex10_029::CARD, Form::AppStandard, 2),
            (&crate::cards::card_ex10_030::CARD, Form::AppSuper, 4),
            (&crate::cards::card_ex10_043::CARD, Form::AppStandard, 2),
            (&crate::cards::card_ex10_073::CARD, Form::AppUltimate, 5),
            (&crate::cards::card_st22_12::CARD, Form::AppStandard, 3),
        ];
        for &(target, required_form, cost) in targets {
            for source in FORM_SOURCES.iter().flatten() {
                let reg = Registry::new(vec![target, source]);
                let mut g = Game::new();
                g.turn = 0;
                g.phase = Phase::Main;
                g.turn_count = 5;
                g.memory = 10;
                g.next_iid = 30;
                // These are ordinary circles: breeding evolution is legal and suppresses
                // unrelated When Digivolving effects, isolating actual payment and draw.
                g.players[0].breeding.push(inst(1, &[source.number]));
                g.players[0].hand = vec![target.number.into()];
                g.players[0].deck = vec![source.number.into(); 2];
                let action = Action::Digivolve {
                    player: 0,
                    hand_idx: 0,
                    target: 1,
                };
                let eligible = source.form.as_trait() == required_form.as_trait();
                assert_eq!(
                    crate::legal_actions(&g, &reg)
                        .expect("board query settles")
                        .contains(&action),
                    eligible,
                    "{} from {:?} {:?}",
                    target.number,
                    source.form,
                    source.colors
                );
                if !eligible {
                    continue;
                }
                let mut engine = Engine::new(g, &reg);
                act_scripted(&mut engine, action, &[]);
                let committed = engine.committed();
                assert_eq!(committed.memory, 10 - cost, "{}", target.number);
                assert_eq!(
                    committed.players[0].breeding[0]
                        .stack_top()
                        .map(String::as_str),
                    Some(target.number)
                );
                assert_eq!(committed.players[0].hand, vec![source.number.to_string()]);
            }
        }
    }

    #[test]
    fn real_gatchmon_can_choose_the_colored_or_rainbow_logimon_cost() {
        let source = &crate::cards::card_bt21_009::CARD;
        let reg = Registry::new(vec![&CARD, source]);
        for (choice, cost) in [(0, 2), (1, 3)] {
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 5;
            g.memory = 10;
            g.next_iid = 30;
            g.players[0].breeding.push(inst(1, &[source.number]));
            g.players[0].hand = vec![CARD.number.into()];
            g.players[0].deck = vec![source.number.into(); 2];
            let mut engine = Engine::new(g, &reg);
            assert_eq!(
                engine.act(Action::Digivolve {
                    player: 0,
                    hand_idx: 0,
                    target: 1
                }),
                StepResult::AwaitDecision
            );
            let decision = engine
                .decision()
                .expect("both printed circles are satisfied");
            assert_eq!(decision.prompt.intent, crate::PickIntent::DigivolveCost);
            assert!(
                matches!(decision.kind.selection_kind(), DecisionKind::ChooseMode { labels, .. } if labels.len() == 2)
            );
            let mut engine = Engine::restore(engine.snapshot(), &reg);
            assert_eq!(
                engine.answer_choice(Answer::Number(choice)),
                StepResult::Idle
            );
            assert_eq!(engine.committed().memory, 10 - cost);
            assert_eq!(
                engine.committed().players[0].breeding[0]
                    .stack_top()
                    .map(String::as_str),
                Some(CARD.number)
            );
            assert_eq!(
                engine.committed().players[0].hand,
                vec![source.number.to_string()]
            );
        }
    }
}
