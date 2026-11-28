//! EX2-008 Guilmon（ギルモン） — Digimon / Red / Lv.3 / DP 1000 / play 3 / Rookie / Virus / [Reptile].
//! Digivolve: Red Lv.2: Cost 0.
//! [Effect]
//!   [On Play] Reveal the top 4 cards of your deck. Add 1 card with [Growlmon] or [Gallantmon] in
//!     its name and 1 [Takato Matsuki] among them to your hand. Place the remaining cards at the
//!     bottom of your deck in any order.
//! [Inherited]
//!   [When Attacking][Once Per Turn] If this Digimon has [Growlmon] or [Gallantmon] in its name,
//!     delete 1 of your opponent's Digimon with 3000 DP or less.
//! [Security] (none)
//! Q&A:
//!   Q3289 — if only ONE of the two criteria is present among the revealed cards, you still add
//!           that one card.
//!   Q3290 — if BOTH are present you must add "as many as possible", i.e. BOTH (you can't keep one
//!           on the deck bottom). Each of the two picks is therefore MANDATORY when a candidate
//!           exists.

use crate::card_query::catalog::ex2_008 as query;
use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::ex2_008::GROUP_GROWLMON_OR_GALLANTMON;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::ex2_008::GROUP_TAKATO_MATSUKI;

use crate::decision::prompt::catalog::ex2_008::INHERITED_DELETE_PROMPT;
use crate::decision::prompt::catalog::ex2_008::REVEAL_NAMED_PROMPT;
use crate::decision::prompt::catalog::ex2_008::REVEAL_TAKATO_PROMPT;

fn is_growlmon_or_gallantmon(d: &impl CardFacts) -> bool {
    d.matches_name(&query::PRINTED_1) || d.matches_name(&query::PRINTED_2)
}
fn is_takato(d: &impl CardFacts) -> bool {
    d.matches_name(&query::NAME_EXACT_1)
}

fn on_play_reveal(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        4,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            // offset 0 = the very top = the last Vec element; o < look <= len so the index is safe.
            if reveal.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let offsets_where = |pred: fn(&RevealedCard) -> bool| -> Vec<DeckOffset> {
                revealed_offsets_where(&reveal, pred)
            };
            // ONE window: the [Growlmon]/[Gallantmon]-name add (mandatory when a candidate
            // exists, Q3290) and the [Takato Matsuki] add are roles over the same reveal — "two distinct
            // cards" is the window's unconditional cross-role exclusion.
            let named_offsets = offsets_where(is_growlmon_or_gallantmon);
            let takato_offsets = offsets_where(is_takato);
            let sets = ctx.pick_roles_from_revealed_prompt(
                &reveal,
                vec![
                    RevealRoleSpec {
                        label: REVEAL_NAMED_PROMPT.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_GROWLMON_OR_GALLANTMON.clone()),
                            eligible: named_offsets,
                            min: 1,
                            max: 1,
                        }],
                    },
                    RevealRoleSpec {
                        label: REVEAL_TAKATO_PROMPT.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_TAKATO_MATSUKI.clone()),
                            eligible: takato_offsets,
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

/// Inherited `[When Attacking][Once Per Turn]`: gate the carrier's name, then delete 1 opp Digimon
/// with ≤(3000 + DP-deletion-cap bonus) DP.
fn inherited_when_attacking_delete(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !(ctx.matches_name(&me, &query::PRINTED_1) || ctx.matches_name(&me, &query::PRINTED_2)) {
        return Ok(Outcome::Nothing);
    }
    let cap = CardNumber::new(3000_i32).plus(ctx.dp_deletion_cap_bonus());
    match ctx.pick_digimon_prompt(
        Filter::opponent_digimon().max_dp(cap),
        false,
        &INHERITED_DELETE_PROMPT,
    )? {
        Some(iid) => Ok(Outcome::Sequence(vec![Op::Delete { iid }])),
        None => Ok(Outcome::Nothing),
    }
}

pub static CARD: CardDef = CardDef {
    number: "EX2-008",
    name: "ギルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::REPTILE],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] Reveal the top 4 cards of your deck. Add 1 card with [Growlmon] or [Gallantmon] in its name and 1 [Takato Matsuki] among them to your hand. Place the remaining cards at the bottom of your deck in any order.",
                "【登場時】自分のデッキの上から4枚オープンする。その中の名称に「グラウモン」か「デュークモン」を含むカードと「松田啓人」1枚ずつを手札に加える。残ったカードは好きな順番でデッキの下に戻す。",
                "【登場時】從我方卡組最上面翻開4張卡片。將其中名稱包含「古拉獸」或「紅蓮騎士獸」的卡片和「松田啟人」各1張加入手牌。其餘卡片依任意順序放回卡組下面。",
                "【登场时】翻开我方卡组最上方的4张卡牌。将其中1张名称中包含“古拉兽”或“公爵兽”的卡牌和1张“松田启人”加入手牌。剩余的卡牌可自选顺序放回到卡组最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking][Once Per Turn]",
                "【アタック時】［ターンに1回］",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking][Once Per Turn] If this Digimon has [Growlmon] or [Gallantmon] in its name, delete 1 of your opponent's Digimon with 3000 DP or less.",
                "【アタック時】［ターンに1回］このデジモンが名称に「グラウモン」か「デュークモン」を含むとき、DP3000以下の相手のデジモン1体を消滅させる。",
                "【攻擊時】［每回合1次］此數碼寶貝名稱包含「古拉獸」或「紅蓮騎士獸」時，消滅對方1隻DP值3000以下的數碼寶貝。",
                "【攻击时】[每回合1次]当此数码宝贝的名称中包含“古拉兽”或“公爵兽”时，消灭对方1只DP不高于3000的数码宝贝。",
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
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_when_attacking_delete(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static GROWLMON: CardDef = CardDef {
        number: "T-GROWL",
        name: "グラウモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static TAKATO: CardDef = CardDef {
        number: "T-TAKATO",
        name: "松田啓人",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillermon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play] reveal 4: add the [Growlmon]-named card AND the [Takato Matsuki], filler to deck bottom.
    #[test]
    fn on_play_adds_named_and_takato() {
        let reg = Registry::new(vec![&CARD, &GROWLMON, &TAKATO, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["EX2-008".into()];
        // tail = top: revealed top 4 are GROWLMON(o0), TAKATO(o1), FILLER(o2), FILLER(o3).
        g.players[0].deck = vec![
            "T-FILL".into(),
            "T-FILL".into(),
            "T-TAKATO".into(),
            "T-GROWL".into(),
        ];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            act_with_reveal_order(&mut e, Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        // ONE window: the named role takes Growlmon (option 0), the Takato role option 1.
        assert_eq!(
            resume_with_reveal_order(&mut e, Answer::RoleIndices(vec![vec![0], vec![1]])),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-GROWL".to_string()),
            "Growlmon added"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-TAKATO".to_string()),
            "Takato added"
        );
        assert!(
            c.players[0]
                .deck
                .iter()
                .any(|card| card.number() == &"T-FILL".to_string()),
            "filler to deck bottom"
        );
    }

    // Q3289: only the named card present → still add it (Takato criterion just skips, no prompt).
    #[test]
    fn on_play_only_named_present_still_adds() {
        let reg = Registry::new(vec![&CARD, &GROWLMON, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["EX2-008".into()];
        g.players[0].deck = vec![
            "T-FILL".into(),
            "T-FILL".into(),
            "T-FILL".into(),
            "T-GROWL".into(),
        ];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            act_with_reveal_order(&mut e, Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        // The window asks with the Takato role empty (no candidate) — it accepts only the empty set.
        assert_eq!(
            resume_with_reveal_order(&mut e, Answer::RoleIndices(vec![vec![0], vec![]])),
            StepResult::Idle
        );
        assert!(
            e.committed().players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-GROWL".to_string())
        );
    }

    // Inherited [When Attacking][OPT]: a Digimon whose top has [Growlmon] in its name (with a buried
    // EX2-008) attacks → delete 1 opp with ≤3000 DP.
    #[test]
    fn inherited_delete_when_attacking() {
        let reg = Registry::new(vec![&CARD, &GROWLMON, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 30;
        // Attacker: Growlmon (name has "Growlmon") carrying EX2-008 as a digivolution card.
        // Top = last element, so EX2-008 (inherited box) sits UNDER the Growlmon top card.
        g.players[0].battle.push(inst(1, &["EX2-008", "T-GROWL"]));
        g.players[1].battle.push(inst(10, &["T-FILL"])); // 2000 DP ≤ 3000 target
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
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
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert!(
            !e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "≤3000 opponent deleted by the inherited attack effect"
        );
    }
}
