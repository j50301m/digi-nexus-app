//! BT24-032 Pipomon（ピーポモン） — Digimon / Yellow / Lv.3 / DP 1000 / play 3 / Stnd./Appmon / System /
//!   [Warning]/[Leviathan].
//! Digivolve: Yellow Lv.2: Cost 0.
//!   [Special Digivolution Condition] [Digivolve] Lv.2 w/[Appmon] trait: Cost 0.
//! [Effect]
//!   [On Play] Reveal the top 3 cards of your deck. Add 1 card with the [Appmon] trait and 1 card
//!     with the [System] or [Transmutation] trait among them to the hand. Return the rest to the
//!     bottom of the deck.
//! [Link DP] DP+2000
//! [Link Condition] ＜Link＞ [Appmon] trait: Cost 1 (Plug this card from the hand or battle area
//!   sideways into the specified Digimon in the battle area.)
//! [Link Effect] [When Linking] 1 of your opponent's Digimon gets -2000 DP for the turn.
//! [Inherited] (none) / [Security] (none)

use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt24_032::GROUP_APPMON;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt24_032::GROUP_SYSTEM;

use crate::decision::prompt::catalog::bt24_032::ADD_APPMON;
use crate::decision::prompt::catalog::bt24_032::ADD_SYSTEM;
use crate::decision::prompt::catalog::bt24_032::DEBUFF_PICK;

fn on_play_reveal(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        3,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            // ONE window: group A "1 card with the [Appmon] trait", group B "1 card with the
            // [System] or [Transmutation] trait" — "two distinct cards" is the window's unconditional
            // cross-role exclusion.
            let app_offsets = revealed_offsets_where(&reveal, |d| {
                crate::card_query::catalog::bt24_032::TRAIT_EXACT_1.matches(&d)
            });
            let sys_offsets = revealed_offsets_where(&reveal, |d| {
                crate::card_query::catalog::bt24_032::TRAIT_EXACT_2.matches(&d)
                    || crate::card_query::catalog::bt24_032::TRAIT_EXACT_3.matches(&d)
            });
            let app_offsets = common::joint_first_role_cands(&app_offsets, &sys_offsets);
            let sets = ctx.pick_roles_from_revealed_prompt(
                &reveal,
                vec![
                    RevealRoleSpec {
                        label: ADD_APPMON.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_APPMON.clone()),
                            eligible: app_offsets,
                            min: 1,
                            max: 1,
                        }],
                    },
                    RevealRoleSpec {
                        label: ADD_SYSTEM.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_SYSTEM.clone()),
                            eligible: sys_offsets,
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

/// `[Link Effect] [When Linking]`: 1 of your opponent's Digimon gets -2000 DP for the turn.
fn when_linking_debuff(ctx: &Ctx) -> RunResult {
    let Some(target) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_PICK)?
    else {
        return Ok(Outcome::Nothing); // no opponent Digimon — nothing to debuff
    };
    Ok(Outcome::Sequence(vec![Op::ModifyDp {
        iid: target,
        delta: -2000,
        duration: Duration::ThisTurn,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT24-032",
    name: "ピーポモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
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
    traits: &[crate::TypeTrait::WARNING, crate::TypeTrait::LEVIATHAN],
    attribute: Attribute::System,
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
                "[On Play] Reveal the top 3 cards of your deck. Add 1 card with the [Appmon] trait and 1 card with the [System] or [Transmutation] trait among them to the hand. Return the rest to the bottom of the deck.",
                "【登場時】自分のデッキの上から3枚オープンする。その中の特徴に「アプモン」を持つカード1枚と特徴に「システム」/「変化」を持つカード1枚を手札に加える。残りはデッキの下に戻す。",
                "【登場時】從我方卡組最上面翻開3張卡片。將其中1張擁有「APP獸」特徵的卡片和1張擁有「系統」/「變化」特徵的卡片加入手牌。其餘卡片放回卡組下面。",
                "【登场时】翻开我方卡组最上方的3张卡牌。将其中1张拥有“应用兽”特征的卡牌和1张拥有“系统”/“变化”特征的卡牌加入手牌。剩余的卡牌放回到卡组最下方。",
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
                "[When Linking] 1 of your opponent's Digimon gets -2000 DP for the turn.",
                "【リンク時】ターン終了まで、相手のデジモン1体をDP-2000。",
                "【連線時】在回合結束前，對方1隻數碼寶貝的DP值-2000。",
                "【链接时】直到回合结束为止，对方1只数码宝贝的DP-2000。",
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
        // [Link Effect] [When Linking]: 1 opponent Digimon −2000 DP for the turn.
        Effect::new(
            When::WhenLinking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Link,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_linking_debuff(ctx),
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
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::APPMON],
        ..CardDef::EMPTY
    };
    static SYS: CardDef = CardDef {
        number: "T-SYS",
        name: "Sysmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::TRANSMUTATION],
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPPMON: CardDef = CardDef {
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

    // [On Play]: reveal 3 — one [Appmon] + one [System]/[Transmutation] to hand, rest bottom.
    #[test]
    fn on_play_adds_appmon_and_system() {
        let reg = Registry::new(vec![&CARD, &APP, &SYS, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT24-032".into()];
        // deck tail = top: reveal window (top→down) = APP, SYS, FILL.
        g.players[0].deck = vec!["T-FILL".into(), "T-SYS".into(), "T-APP".into()];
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
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-APP"),
            "added the [Appmon] card"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-SYS"),
            "added the [Transmutation] card"
        );
        assert_eq!(
            c.players[0].deck.len(),
            1,
            "the lone non-match at the bottom"
        );
    }

    // [When Linking]: Pipomon linked from hand onto an [Appmon] host → an opponent Digimon gets
    // −2000 DP for the turn; the host carries the +2000 [Link DP].
    #[test]
    fn when_linking_debuffs_an_opponent_digimon() {
        let reg = Registry::new(vec![&CARD, &APP, &OPPMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-APP"])); // the [Appmon] link host
        g.players[1].battle.push(inst(2, &["T-OPP"]));
        g.players[0].hand = vec!["BT24-032".into()];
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
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options.into_iter().take(1).collect()))
                }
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
                .is_some_and(|i| i.links().contains(&"BT24-032".to_string())),
            "Pipomon linked onto the [Appmon] host"
        );
        assert_eq!(c.memory, 4, "the link cost 1 was paid");
        assert_eq!(
            crate::effective_dp(c, &reg, 2),
            3000,
            "the opponent Digimon got -2000 DP for the turn"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            4000 + 2000,
            "the host carries the +2000 [Link DP]"
        );
    }

    #[test]
    fn first_role_cannot_starve_the_second() {
        for seat in [0, 1] {
            let reg = Registry::new(vec![&CARD, &APP, &FILL]);
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 4;
            g.memory = 10;
            g.next_iid = 100;
            g.players[0].hand = vec![CARD.number.into()];
            g.players[0].deck = vec!["T-FILL".into(), "T-APP".into(), CARD.number.into()];
            let mut e = Engine::new(crate::cards::common::choice_obligation_seat(g, seat), &reg);
            assert_eq!(
                e.act(Action::PlayFromHand {
                    player: seat,
                    idx: 0
                }),
                StepResult::AwaitDecision
            );
            assert!(matches!(
                e.decision().map(|d| d.kind.selection_kind()),
                Some(DecisionKind::ChooseRevealedRoles { .. })
            ));
            let decision = serde_json::to_value(e.decision()).unwrap();
            assert_eq!(
                e.answer_choice(Answer::RoleIndices(vec![vec![0], vec![]])),
                StepResult::AwaitDecision
            );
            assert_eq!(serde_json::to_value(e.decision()).unwrap(), decision);
            assert_eq!(
                e.answer_choice(Answer::RoleIndices(vec![vec![1], vec![0]])),
                StepResult::Idle
            );
            assert_eq!(e.committed().players[seat].hand.len(), 2);
            assert_eq!(e.committed().players[seat].deck, vec!["T-FILL".to_string()]);
        }
    }
}
