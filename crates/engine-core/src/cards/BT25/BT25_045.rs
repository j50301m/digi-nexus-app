//! BT25-045 Onmon（オンモン） — Digimon / Green / Lv.3 / DP 2000 / play 3 / Stnd./Appmon / Game / [Online].
//! Digivolve: Green Lv.2: Cost 0.
//!   [Special Digivolution Condition] [Digivolve] Lv.2 w/[Appmon] trait: Cost 0.
//! [Effect]
//!   [Your Turn] [Once Per Turn] When a [Social], [Tool] or [Game] trait card would link to this
//!     Digimon, you may reduce the cost by 1.
//! [Link DP] DP+2000
//! [Link Condition] ＜Link＞ [Appmon] trait: Cost 1 (Plug this card from the hand or battle area
//!   sideways into the specified Digimon in the battle area.)
//! [Link Effect] [When Linking] Suspend 1 of your opponent's Digimon.
//! [Inherited] (none) / [Security] (none)
//! JA: 【自分のターン】[ターン1回]このデジモンに特徴「ソーシャル」/「ツール」/「ゲーム」を持つ
//!     カードがリンクするとき、支払うコスト-1できる。
//!     [リンク中効果]【リンク時】相手のデジモン1体をレストさせる。
//! Q&A: none (official dump 2026-05: "no official Q&A for this card").
//!
//! - Traits: "Stnd./Appmon" form words + the "Game" ATTRIBUTE fold into `traits` (the BT25 Appmon
//!   scope ruling — JA 特徴 spans form/attribute/type words; the [Appmon] digivolve/link lines and
//!   BT25-004-family [Game] trait windows must see this card).
//!
//! References: §1-3-3, §1-3-9, §10-1-2-3, §15-14-1.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt25_045::REDUCE_GATE;
use crate::decision::prompt::catalog::bt25_045::SUSPEND_PICK;

/// `[Your Turn][OPT]` would-link window: a [Social]/[Tool]/[Game] trait card is about to link
/// to this Digimon — you may reduce the link cost by 1.
fn would_link_reduce(ctx: &ActivationCtx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Event::WouldLink { members } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if !members.iter().any(|member| {
        Some(member.host.clone()) == ctx.self_iid.clone()
            && ctx.registry.get(&member.card).is_some_and(|d| {
                crate::card_query::catalog::bt25_045::TRAIT_EXACT_1.matches(&d)
                    || crate::card_query::catalog::bt25_045::TRAIT_EXACT_2.matches(&d)
                    || crate::card_query::catalog::bt25_045::TRAIT_EXACT_3.matches(&d)
            })
    }) {
        return Ok(Outcome::Nothing);
    }
    if !ctx.activation_gate(&REDUCE_GATE)? {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::replace(Replace::ReduceLinkCost(1)))
}

/// `[Link Effect] [When Linking]`: suspend 1 of the opponent's (unsuspended, §1-3-3) Digimon.
fn when_linking_suspend(ctx: &Ctx) -> RunResult {
    let cands = ctx.all_digimons(Filter::opponent_digimon().suspended(false));
    let Some(target) = ctx
        .pick_from_iids_prompt(cands, 1, 1, &SUSPEND_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing); // no suspendable opponent Digimon — the clause fizzles
    };
    Ok(Outcome::Sequence(vec![Op::Suspend { iid: target }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT25-045",
    name: "オンモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.2 w/[Appmon] trait: Cost 0.
        DigivolveReq {
            level: Some(2),
            traits: &["アプモン"],
            cost: 0,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::ONLINE],
    attribute: Attribute::Game,
    form: Form::AppStandard,
    link: Some(LinkReq {
        min_level: None,
        traits: &["アプモン"],
        name: None,
        cost: 1,
        name_exact: None,
        in_text: None,
    }),
    link_dp: 2000,
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "link-1",
            registrations: &[1],
            section: EffectSection::Link,
            heading: Some(PromptText::new(
                "[When Linking]",
                "【リンク時】",
                "【連線時】",
                "【链接时】",
            )),
            text: PromptText::new(
                "[When Linking] Suspend 1 of your opponent's Digimon.",
                "【リンク時】相手のデジモン1体をレストさせる。",
                "【連線時】使對方1隻數碼寶貝休息。",
                "【链接时】将对方的1只数码宝贝转换为休息状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-registration-0",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn] [Once Per Turn]",
                "【自分のターン】[ターン1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn] [Once Per Turn] When a [Social], [Tool] or [Game] trait card would link to this Digimon, you may reduce the cost by 1.",
                "【自分のターン】[ターン1回]このデジモンに特徴「ソーシャル」/「ツール」/「ゲーム」を持つカードがリンクするとき、支払うコスト-1できる。",
                "【我方回合】［每回合1次］擁有「社交」/「工具」/「遊戲」特徵的卡片與此數碼寶貝連線時，可以耗費消耗值-1。",
                "【我方的回合】[每回合1次]当此数码宝贝将要与拥有“社交”/“工具”/“游戏”特征的卡牌链接时，需支付的费用可以-1。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WouldLink,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| would_link_reduce(ctx),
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

    // A [Game]-trait linkable card, link cost 2, no host requirement.
    static GAME_LINK: CardDef = CardDef {
        number: "T-GAME",
        name: "Gamemon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[],
        attribute: Attribute::Game,
        link: Some(LinkReq {
            min_level: None,
            traits: &[],
            name: None,
            cost: 2,
            name_exact: None,
            in_text: None,
        }),
        link_dp: 1000,
        ..CardDef::EMPTY
    };
    // A linkable card WITHOUT any of the three traits → the window never opens.
    static PLAIN_LINK: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        link: Some(LinkReq {
            min_level: None,
            traits: &[],
            name: None,
            cost: 2,
            name_exact: None,
            in_text: None,
        }),
        link_dp: 1000,
        ..CardDef::EMPTY
    };
    // An [Appmon]-trait host for Onmon's own ＜Link＞ line.
    static APP_HOST: CardDef = CardDef {
        number: "T-APP",
        name: "Appmonmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::APPMON],
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 30;
        g
    }

    // Accepting reduces the [Game] card's link cost 2 → 1; declining on a later engine pays the
    // full 2 and never burns the OPT (the decline path returns `Nothing`).
    #[test]
    fn would_link_window_reduces_cost_on_accept() {
        let reg = Registry::new(vec![&CARD, &GAME_LINK, &PLAIN_LINK, &APP_HOST, &FOE]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT25-045"], false)); // Onmon = the link host
        g.players[0].hand = vec!["T-GAME".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Link {
            player: 0,
            source: LinkSource::Hand(0),
            target: 1,
        });
        assert_eq!(r, StepResult::AwaitDecision, "the 'you may' gate pauses");
        assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle);
        assert_eq!(e.committed().memory, 9, "paid 2 − 1 = 1");

        // Decline variant: full cost, no OPT burn observable (fresh engine keeps it simple).
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT25-045"], false));
        g.players[0].hand = vec!["T-GAME".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Link {
                player: 0,
                source: LinkSource::Hand(0),
                target: 1,
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle);
        assert_eq!(e.committed().memory, 8, "declined — the full 2 paid");
    }

    // A linking card WITHOUT [Social]/[Tool]/[Game]: no window, full cost, no pause.
    #[test]
    fn non_matching_trait_never_opens_the_window() {
        let reg = Registry::new(vec![&CARD, &GAME_LINK, &PLAIN_LINK, &APP_HOST, &FOE]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT25-045"], false));
        g.players[0].hand = vec!["T-PLAIN".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Link {
                player: 0,
                source: LinkSource::Hand(0),
                target: 1,
            }),
            StepResult::Idle,
            "no decision for a non-matching card"
        );
        assert_eq!(e.committed().memory, 8, "full cost 2 paid");
    }

    // [When Linking]: Onmon linked from hand onto an [Appmon] host (its own ＜Link＞ line, cost 1)
    // → 1 unsuspended opponent Digimon is suspended (an already-suspended one is not offered).
    #[test]
    fn when_linking_suspends_an_opponent_digimon() {
        let reg = Registry::new(vec![&CARD, &GAME_LINK, &PLAIN_LINK, &APP_HOST, &FOE]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-APP"], false));
        g.players[1].battle.push(inst(5, &["T-FOE"], false));
        g.players[1].battle.push(inst(6, &["T-FOE"], true)); // already suspended — not offered
        g.players[0].hand = vec!["BT25-045".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Link {
            player: 0,
            source: LinkSource::Hand(0),
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().map(|d| d.kind.selection_kind().clone()) {
                Some(DecisionKind::ChooseDigimon { options, .. }) => {
                    assert_eq!(options, vec![5], "only the unsuspended Digimon is offered");
                    e.answer_choice(Answer::Iids(vec![5]))
                }
                Some(DecisionKind::ChoosePendingEffect { options }) => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 5)
                .is_some_and(|i| i.suspended),
            "the picked opponent Digimon was suspended"
        );
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(
            host.links(),
            vec!["BT25-045".to_string()],
            "Onmon linked to the host"
        );
        assert_eq!(c.memory, 9, "link cost 1 paid");
    }
}
