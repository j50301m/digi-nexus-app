//! BT22-069 Lunamon（ルナモン） — Digimon / Purple·Blue / Lv.3 / DP 1000 / play 3 / Rookie / Data /
//!   [Mammal]/[Night Claw]/[CS].
//! Digivolve: Purple/Blue Lv.2: Cost 1 (§4-24 two single-colour OR lines).
//!   [Special Digivolution Condition] [Digivolve] Lv.2 w/[Night Claw]/[Light Fang]/[CS] trait: Cost 0.
//! [Effect]
//!   [On Play] Reveal the top 3 cards of your deck. Add 1 card with the [Night Claw] trait and 1 card
//!     with the [Light Fang] or [Galaxy] trait among them to the hand. Return the rest to the bottom
//!     of the deck.
//! [Inherited]
//!   [Main] [Once Per Turn] By placing this [Night Claw] or [Light Fang] trait Digimon's top stacked
//!     card as its bottom digivolution card, ＜Draw 1＞.
//! [Security] (none)
//! (no official Q&A for this card)
//!
//! - digivolve: "Purple/Blue Lv.2 cost 1" = TWO single-colour OR lines (§4-24); the special condition
//!   "Lv.2 w/[Night Claw]/[Light Fang]/[CS]" is an OR-of-traits → THREE single-trait lines cost 0
//!   (`DigivolveReq.traits` ANDs, so an OR is separate lines).
//!
//! - effect[0] `[On Play]` reveal-add (BT21-033 idiom): reveal top 3, group A = 1 card with the
//!   [Night Claw] trait, group B = 1 card with the [Light Fang] or [Galaxy] trait over the REMAINING
//!   offsets (distinct), the rest to the deck bottom via one owned reveal batch.

use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt22_069::GROUP_NIGHT_CLAW;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt22_069::GROUP_LIGHT_FANG;

use crate::decision::prompt::catalog::bt22_069::REVEAL_LIGHT_FANG_PROMPT;
use crate::decision::prompt::catalog::bt22_069::REVEAL_NIGHT_CLAW_PROMPT;

fn on_play_reveal(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        3,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            // ONE window: group A a [Night Claw]-trait card, group B a [Light Fang]/[Galaxy]
            // card — each mandatory when present; "two DISTINCT cards" is the window's unconditional
            // cross-role exclusion.
            let night_offsets = revealed_offsets_where(&reveal, |d| {
                crate::card_query::catalog::bt22_069::TRAIT_EXACT_1.matches(&d)
            });
            let fang_offsets = revealed_offsets_where(&reveal, |d| {
                crate::card_query::catalog::bt22_069::TRAIT_EXACT_2.matches(&d)
                    || crate::card_query::catalog::bt22_069::TRAIT_EXACT_3.matches(&d)
            });
            let sets = ctx.pick_roles_from_revealed_prompt(
                &reveal,
                vec![
                    RevealRoleSpec {
                        label: REVEAL_NIGHT_CLAW_PROMPT.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_NIGHT_CLAW.clone()),
                            eligible: night_offsets,
                            min: 1,
                            max: 1,
                        }],
                    },
                    RevealRoleSpec {
                        label: REVEAL_LIGHT_FANG_PROMPT.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_LIGHT_FANG.clone()),
                            eligible: fang_offsets,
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

pub static CARD: CardDef = CardDef {
    number: "BT22-069",
    name: "ルナモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Blue],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        // §4-24 DUAL: two single-colour OR lines (NOT &[Purple, Blue]).
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.2 w/[Night Claw]/[Light Fang]/[CS]: Cost 0 (OR = 3 lines).
        DigivolveReq {
            level: Some(2),
            cost: 0,
            traits: &["ナイトクロウ"],
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(2),
            cost: 0,
            traits: &["ライトファング"],
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(2),
            cost: 0,
            traits: &["CS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::MAMMAL,
        crate::TypeTrait::NIGHT_CLAW,
        crate::TypeTrait::CS,
    ],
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
                "[On Play] Reveal the top 3 cards of your deck. Add 1 card with the [Night Claw] trait and 1 card with the [Light Fang] or [Galaxy] trait among them to the hand. Return the rest to the bottom of the deck.",
                "【登場時】自分のデッキの上から3枚オープンする。その中の特徴に「ナイトクロウ」を持つカード1枚と特徴に「ライトファング」/「銀河型」を持つカード1枚を手札に加える。残りはデッキの下に戻す。",
                "【登場時】從我方卡組最上面翻開3張卡片。將其中1張擁有「夜之鴉」特徵的卡片和1張擁有「光之牙」/「銀河型」特徵的卡片加入手牌。其餘卡片放回卡組下面。",
                "【登场时】翻开我方卡组最上方的3张卡牌。将其中1张拥有“夜之爪”特征的卡牌和1张拥有“光之牙”/“银河型”特征的卡牌加入手牌。剩余的卡牌放回到卡组最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Main] [Once Per Turn]",
                "【メイン】[ターンに1回]",
                "【主要】［每回合1次］",
                "【主要】[每回合1次]",
            )),
            text: PromptText::new(
                "[Main] [Once Per Turn] By placing this [Night Claw] or [Light Fang] trait Digimon's top stacked card as its bottom digivolution card, ＜Draw 1＞.",
                "【メイン】[ターンに1回]特徴に「ナイトクロウ」/「ライトファング」を持つこのデジモンに重ねられているカードを上から1枚このデジモンの進化元の下に置くことで、≪1ドロー≫。",
                "【主要】［每回合1次］將1張疊放在擁有「夜之鴉」/「光之牙」特徵的此數碼寶貝最上面的卡片放置在此數碼寶貝的進化元下面，並《1抽》。",
                "【主要】[每回合1次]可将重叠在拥有“夜之爪”/“光之牙”特征的此数码宝贝最上方的1张卡牌置于此数码宝贝进化源最下方，并《抽1张卡》。",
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
        Effect::staged(
            When::Main,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: Some(EffectCondition::AtActivation(|argument_0| {
                    cs_cycle_cond_night_claw_light_fang(
                        argument_0,
                        &crate::card_query::catalog::bt22_069::TRAIT_EXACT_1,
                        &crate::card_query::catalog::bt22_069::TRAIT_EXACT_2,
                    )
                })),
                stages: &CS_CYCLE_DRAW_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static NIGHT: CardDef = CardDef {
        number: "T-NC",
        name: "Nightmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::NIGHT_CLAW],
        ..CardDef::EMPTY
    };
    static FANG: CardDef = CardDef {
        number: "T-LF",
        name: "ファングモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::LIGHT_FANG],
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

    #[test]
    fn digivolve_or_lines() {
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "no dual-colour AND line"
        );
        // three single-trait cost-0 lines (Night Claw / Light Fang / CS).
        assert_eq!(
            CARD.digivolve
                .iter()
                .filter(|r| r.cost == 0 && r.level == Some(2))
                .count(),
            3
        );
    }

    // [On Play]: reveal top 3, add one [Night Claw] + one [Light Fang]/[Galaxy], rest to bottom.
    #[test]
    fn on_play_adds_one_of_each_group() {
        let reg = Registry::new(vec![&CARD, &NIGHT, &FANG, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 6;
        g.next_iid = 40;
        g.players[0].hand = vec!["BT22-069".into()];
        // Deck tail = top: [FILL, LF, NC] so the top-3 reveal is NC, LF, FILL.
        g.players[0].deck = vec!["T-FILL".into(), "T-LF".into(), "T-NC".into()];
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
            c.players[0].hand.iter().any(|x| x == "T-NC"),
            "added the [Night Claw]"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-LF"),
            "added the [Light Fang]"
        );
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-FILL"),
            "the rest went to deck bottom"
        );
    }

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // G2/G3 inherited [Main] ＜CS-cycle＞: activate it via the carrier ([Night Claw] top) → top→bottom
    // + ＜Draw 1＞.
    #[test]
    fn inherited_cs_cycle_draws() {
        let reg = Registry::new(vec![&CARD, &NIGHT, &FANG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 6;
        g.next_iid = 40;
        // Carrier: [Lunamon (inherited [Main]), NIGHT ([Night Claw] top)] → the CS-cycle is activatable.
        g.players[0].battle.push(inst(1, &["BT22-069", "T-NC"]));
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let hand_before = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| &d.kind)
            {
                let order = constraints
                    .complete_order(selected, selected)
                    .expect("valid default order");
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }

            guard += 1;
            r = e.answer_choice(Answer::Bool(true)); // accept the CS-cycle gate
        }
        let c = e.committed();
        let stack = &c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host")
            .stack();
        assert_eq!(
            stack.first().map(String::as_str),
            Some("T-NC"),
            "old top moved to the bottom"
        );
        assert_eq!(
            stack.last().map(String::as_str),
            Some("BT22-069"),
            "Lunamon is the new top"
        );
        assert_eq!(
            c.players[0].hand.len(),
            hand_before + 1,
            "＜Draw 1＞ from the CS-cycle"
        );
    }
}
