//! BT23-039 Perorimon（ペロリモン） — Digimon / Green / Lv.3 / DP 1000 / play 3 / Stnd./Appmon / Entertainment /
//!   [Gourmet].
//! Digivolve: Green Lv.2: Cost 0. [Special Digivolution Condition] [Digivolve] Lv.2 w/[Appmon]
//!   trait: Cost 0.
//! [Effect]
//!   [On Play] Reveal the top 3 cards of your deck. Add 1 card with the [Appmon] trait and 1 card
//!     with the [Game] or [Invincible] trait among them to the hand. Return the rest to the bottom
//!     of the deck.
//! [Link DP] +2000 DP
//! [Link Condition] ＜Link＞ [Appmon] trait: Cost 1
//! [Link Effect] [When Linking] You may suspend 1 of your opponent's Digimon.
//! [Inherited] (none)
//! [Security] (none)
//! (no official Q&A)
//!
//! - effect[0] `[On Play]` (BT22-053 two-group reveal idiom): reveal top 3, add 1 [Appmon]-trait
//!   card AND 1 [Game]/[Invincible]-trait card — two DISTINCT offsets, each mandatory when a
//!   candidate exists — rest to the deck BOTTOM.
//!
//! References: §2-6.

use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt23_039::GROUP_APPMON;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt23_039::GROUP_GAME_INVINCIBLE;

use crate::decision::prompt::catalog::bt23_039::REVEAL_APPMON;
use crate::decision::prompt::catalog::bt23_039::REVEAL_GAME_INV;
use crate::decision::prompt::catalog::bt23_039::SUSPEND_GATE;
use crate::decision::prompt::catalog::bt23_039::SUSPEND_PICK;

/// "a card with the [Appmon] trait".
fn appmon_card(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::bt23_039::TRAIT_EXACT_1.matches(&d)
}
/// "a card with the [Game] or [Invincible] trait".
fn game_or_invincible(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::bt23_039::TRAIT_EXACT_2.matches(&d)
        || crate::card_query::catalog::bt23_039::TRAIT_EXACT_3.matches(&d)
}

/// `[On Play]`: reveal 3 — add 1 [Appmon] card + 1 [Game]/[Invincible] card (distinct offsets),
/// rest to the deck bottom.
fn on_play_reveal(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        3,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            let offsets_where = |pred: fn(&RevealedCard) -> bool| -> Vec<DeckOffset> {
                revealed_offsets_where(&reveal, pred)
            };
            // ONE window: group A "1 card with the [Appmon] trait", group B "1 card with the
            // [Game] or [Invincible] trait" — "two DISTINCT offsets" is the window's unconditional
            // cross-role exclusion.
            let app_offsets = offsets_where(appmon_card);
            let gi_offsets = offsets_where(game_or_invincible);
            let sets = ctx.pick_roles_from_revealed_prompt(
                &reveal,
                vec![
                    RevealRoleSpec {
                        label: REVEAL_APPMON.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_APPMON.clone()),
                            eligible: app_offsets,
                            min: 1,
                            max: 1,
                        }],
                    },
                    RevealRoleSpec {
                        label: REVEAL_GAME_INV.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_GAME_INVINCIBLE.clone()),
                            eligible: gi_offsets,
                            min: 1,
                            max: 1,
                        }],
                    },
                ],
                &REVEAL_ROLES_WINDOW,
            )?;
            let mut to_hand_offsets: Vec<DeckOffset> = sets.first().cloned().unwrap_or_default();
            to_hand_offsets.extend(sets.get(1).cloned().unwrap_or_default());
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(to_hand_offsets)],
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
}

/// `[When Linking]`: you MAY suspend 1 of the opponent's Digimon (gate, then a mandatory pick).
fn when_linking_suspend(ctx: &ActivationCtx) -> RunResult {
    let cands = ctx.all_digimons(Filter::opponent_digimon().suspended(false));
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&SUSPEND_GATE, |ctx| {
        let Some(iid) = ctx
            .pick_from_iids_prompt(cands, 1, 1, &SUSPEND_PICK)?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::Suspend { iid }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT23-039",
    name: "ペロリモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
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
            cost: 0,
            traits: &["アプモン"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::GOURMET],
    attribute: Attribute::Entertainment,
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
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] Reveal the top 3 cards of your deck. Add 1 card with the [Appmon] trait and 1 card with the [Game] or [Invincible] trait among them to the hand. Return the rest to the bottom of the deck.",
                "【登場時】自分のデッキの上から3枚オープンする。その中の特徴に「アプモン」を持つカード1枚と特徴に「ゲーム」/「無敵」を持つカード1枚を手札に加える。残りはデッキの下に戻す。",
                "【登場時】從我方卡組最上面翻開3張卡片。將其中1張擁有「APP獸」特徵的卡片和1張擁有「遊戲」/「無敵」特徵的卡片加入手牌。其餘卡片放回卡組下面。",
                "【登场时】翻开我方卡组最上方的3张卡牌。将其中1张拥有“应用兽”特征的卡牌和1张拥有“游戏”/“无敌”特征的卡牌加入手牌。剩余的卡牌放回到卡组最下方。",
            ),
        },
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
                "[When Linking] You may suspend 1 of your opponent's Digimon.",
                "【リンク時】相手のデジモン1体をレストできる。",
                "【連線時】可使對方1隻數碼寶貝休息。",
                "【链接时】可以将对方的1只数码宝贝转换为休息状态。",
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
                run: |ctx| on_play_reveal(ctx),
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

    static APP: CardDef = CardDef {
        number: "T-APP",
        name: "Appmonmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::APPMON],
        ..CardDef::EMPTY
    };
    static GAME: CardDef = CardDef {
        number: "T-GAME",
        name: "Gamemon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(4),
        traits: &[],
        attribute: Attribute::Game,
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // An [Appmon] host to plug Perorimon into.
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        traits: &[crate::TypeTrait::APPMON],
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn form_traits_and_link_data() {
        assert_eq!(CARD.form.as_trait(), ["並", "アプモン"]);
        assert_eq!(CARD.attribute.as_trait(), ["エンタメ"]);
        assert!(
            test_base_traits(&CARD).any(|t| t == "エンタメ"),
            "§2-3-2: `Entertainment` is the attribute cell, which is a trait; no `Attribute` \
             variant types it, so it lives in `traits`"
        );
        assert_eq!(
            CARD.link.as_ref().map(|l| (l.traits, l.cost)),
            Some((&["アプモン"][..], 1))
        );
        assert_eq!(CARD.link_dp, 2000);
    }

    // [On Play]: reveal 3 → add the [Appmon] card + the [Game] card, filler to the bottom.
    #[test]
    fn on_play_adds_appmon_and_game_card() {
        let reg = Registry::new(vec![&CARD, &APP, &GAME, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].hand = vec!["BT23-039".into()];
        // tail = top: revealed top 3 = APP(o0), GAME(o1), FILL(o2).
        g.players[0].deck = vec!["T-FILL".into(), "T-GAME".into(), "T-APP".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseRevealedRoles { roles, .. } => {
                    e.answer_choice(greedy_role_answer(&roles))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Indices(vec![0])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-APP".to_string()),
            "the [Appmon] card added"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-GAME".to_string()),
            "the [Game] card added"
        );
        assert_eq!(
            c.players[0].deck.first().map(|card| card.as_str()),
            Some("T-FILL"),
            "rest to the bottom"
        );
    }

    // [When Linking]: linking from hand offers the optional suspend; accepting suspends the foe and
    // the +2000 [Link DP] applies to the host.
    #[test]
    fn when_linking_may_suspend_opponent() {
        let reg = Registry::new(vec![&CARD, &HOST, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-HOST"]));
        g.players[0].hand = vec!["BT23-039".into()];
        g.players[1].battle.push(inst(10, &["T-FOE"]));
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
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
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
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .is_some_and(|i| i.suspended),
            "the opponent Digimon was suspended on link"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            6000 + 2000,
            "[Link DP] +2000 applied"
        );
        assert_eq!(c.memory, 4, "link cost 1 paid");
    }

    // "You may" — declining the gate leaves the opponent Digimon unsuspended.
    #[test]
    fn when_linking_suspend_is_declinable() {
        let reg = Registry::new(vec![&CARD, &HOST, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-HOST"]));
        g.players[0].hand = vec!["BT23-039".into()];
        g.players[1].battle.push(inst(10, &["T-FOE"]));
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
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)), // decline
                DecisionKind::ChoosePendingEffect { options } => {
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
                .find(|i| i.iid == 10)
                .is_some_and(|i| !i.suspended),
            "declined — the opponent Digimon stays unsuspended"
        );
    }
}
