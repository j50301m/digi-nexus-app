//! BT16-029 Agumon（アグモン） — Digimon / Yellow / Lv.3 / DP 1000 / play 3 / digivolve Yellow 0 from Lv.2 /
//!   Rookie / Vaccine / [Dinosaur]·[Light Fang].
//! [Special Digivolution Condition] [Digivolve] Lv.2 w/[Light Fang]/[Night Claw] trait: Cost 0
//! [Effect] [On Play] Reveal the top 3 cards of your deck. Add 1 [Light Fang] trait card and 1
//!   [Night Claw] trait or 1 2-color card among them to the hand. Return the rest to the bottom of
//!   the deck.
//! [Inherited] [Your Turn] All of your opponent's Security Digimon get -3000 DP.
//! [Security] (none)
//! Q&A: Q2625 — the two add-slots are (1) one [Light Fang] card and (2) ONE of {a [Night Claw] card,
//!   a 2-color card} — NOT both a [Night Claw] AND a 2-color card. So slot 2 is a single combined pick
//!   over the union of {[Night Claw] trait} ∪ {2-color} (max 1).
//!
//! - digivolve: the printed Yellow Lv.2 cost-0 line PLUS the special "Lv.2 w/[Light Fang] OR
//!   [Night Claw] trait, cost 0" → two trait-scoped lines (an OR of traits = two `DigivolveReq`).
//!
//! - inherited W4: a `SecuritySide::Opponents` `SecurityMod` — on YOUR turn the opponent's Security
//!   Digimon get -3000 DP (ST19-03 idiom).

use crate::card_query::catalog::bt16_029 as query;
use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt16_029::GROUP_LIGHT_FANG;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt16_029::GROUP_NIGHT_CLAW_OR_2COLOR;

use crate::decision::prompt::catalog::bt16_029::ADD_LIGHT_FANG;
use crate::decision::prompt::catalog::bt16_029::ADD_NIGHT_OR_2COLOR;

fn on_play(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        3,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            // offset 0 = the very top = the last `Vec` element; `o < look <= len` ⇒ index safe.
            // Slot 1: "add 1 [Light Fang] trait card" — mandatory when present.
            let light_fang_offsets: Vec<DeckOffset> = revealed_offsets_where(&reveal, |d| {
                d.matches_trait(&query::TRAIT_EXACT_LIGHT_FANG)
            });
            // Slot 2: "and 1 [Night Claw] trait OR 1 2-color card" (Q2625 — ONE of the two, not both).
            let slot2_offsets: Vec<DeckOffset> = revealed_offsets_where(&reveal, |d| {
                d.matches_trait(&query::TRAIT_EXACT_2) || d.printed_colors().len() >= 2
            });
            // ONE window: both slots are roles over the same reveal — "a DIFFERENT revealed
            // card than slot 1" is the window's unconditional cross-role exclusion.
            let sets = ctx.pick_roles_from_revealed_prompt(
                &reveal,
                vec![
                    RevealRoleSpec {
                        label: ADD_LIGHT_FANG.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_LIGHT_FANG.clone()),
                            eligible: joint_first_role_cands(&light_fang_offsets, &slot2_offsets),
                            min: 1,
                            max: 1,
                        }],
                    },
                    RevealRoleSpec {
                        label: ADD_NIGHT_OR_2COLOR.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_NIGHT_CLAW_OR_2COLOR.clone()),
                            eligible: slot2_offsets,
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
    number: "BT16-029",
    name: "アグモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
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
        // [Special Digivolution Condition]: Lv.2 w/[Light Fang] OR [Night Claw] trait, cost 0.
        DigivolveReq {
            level: Some(2),
            cost: 0,
            traits: &["ライトファング"],
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(2),
            cost: 0,
            traits: &["ナイトクロウ"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::DINOSAUR, crate::TypeTrait::LIGHT_FANG],
    effect_texts: &[EffectText {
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
            "[On Play] Reveal the top 3 cards of your deck. Add 1 [Light Fang] trait card and 1 [Night Claw] trait or 1 2-color card among them to the hand. Return the rest to the bottom of the deck.",
            "【登場時】自分のデッキの上から3枚オープンする。その中の特徴に「ライトファング」を持つカードと、特徴に「ナイトクロウ」を持つか2色のカード1枚ずつを手札に加える。残りはデッキの下に戻す。",
            "【登場時】從我方卡組最上面翻開3張卡片。將其中擁有「光之牙」特徵的卡片和擁有「夜之鴉」特徵的卡片或2色卡片各1張加入手牌。其餘卡片放回卡組下面。",
            "【登场时】翻开我方卡组最上方的3张卡牌。将其中1张拥有“光之牙”特征的卡牌，和1张拥有“夜之爪”特征或2色的卡牌加入手牌。剩余的卡牌放回到卡组最下方。",
        ),
    }],
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_play(ctx),
        },
    )],
    security_mods: &[SecurityMod {
        active_at: ActiveAt::Inherited,
        turn: TurnScope::YourTurn,
        side: SecuritySide::Opponents,
        apply: |_| -3000,
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static LIGHT_FANG: CardDef = CardDef {
        number: "T-LF",
        name: "Lightファングモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::LIGHT_FANG],
        ..CardDef::EMPTY
    };
    static NIGHT_CLAW: CardDef = CardDef {
        number: "T-NC",
        name: "NightClawmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::NIGHT_CLAW],
        ..CardDef::EMPTY
    };
    static TWO_COLOR: CardDef = CardDef {
        number: "T-2C",
        name: "Bicolormon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow, Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A 4000-DP host that sits ON TOP of Agumon (so Agumon's INHERITED W4 debuff is live).
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static SEC6000: CardDef = CardDef {
        number: "T-S6",
        name: "Sec6000",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: reveal 3 = Light Fang + Night Claw + Plain → add the Light Fang (slot 1) + the Night
    // Claw (slot 2), Plain to deck bottom.
    #[test]
    fn on_play_adds_light_fang_and_night_claw() {
        let reg = Registry::new(vec![&CARD, &LIGHT_FANG, &NIGHT_CLAW, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT16-029".into()];
        // top→bottom: top = last element. offsets 0/1/2 = LF/NC/PLAIN.
        g.players[0].deck = vec!["T-PLN".into(), "T-NC".into(), "T-LF".into()];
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
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-LF"),
            "[Light Fang] added"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-NC"),
            "[Night Claw] added"
        );
        assert_eq!(
            c.players[0].deck.first().map(|x| x.as_str()),
            Some("T-PLN"),
            "rest to bottom"
        );
    }

    // [On Play]: slot 2 can be satisfied by a 2-color card when no [Night Claw] is revealed.
    #[test]
    fn on_play_slot2_takes_two_color() {
        let reg = Registry::new(vec![&CARD, &LIGHT_FANG, &TWO_COLOR, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT16-029".into()];
        g.players[0].deck = vec!["T-PLN".into(), "T-2C".into(), "T-LF".into()];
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
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-LF"),
            "[Light Fang] added"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-2C"),
            "2-color card added (slot 2)"
        );
    }

    // W4 inherited: on YOUR turn, the opponent's Security Digimon get -3000 DP. A 4000 attacker
    // (Agumon buried) beats a 6000 Security Digimon debuffed to 3000.
    #[test]
    fn inherited_debuffs_opponent_security_digimon() {
        let reg = Registry::new(vec![&CARD, &HOST, &SEC6000]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 3;
        g.next_iid = 10;
        g.players[0].battle = vec![inst(1, &["BT16-029", "T-HOST"])];
        g.players[1].security = vec!["T-S6".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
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

            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "the 4000 attacker survives — W4 debuffed the 6000 Security Digimon to 3000"
        );
        assert!(
            c.players[1].security.is_empty(),
            "the security card was checked/trashed"
        );
    }

    // Joint satisfiability (§1-3-2 "as many as possible"): the overlap card (in BOTH roles'
    // candidate sets) is revealed ON TOP of a first-role-only card while the second role has no
    // other candidate. LOAD-BEARING ordering: without the pre-filter the greedy answer takes the
    // overlap card for role 1 and starves role 2 — with it, both adds happen.
    #[test]
    fn overlap_prefilter_keeps_second_role_fillable() {
        static OVERLAP: CardDef = CardDef {
            number: "T-OVL",
            name: "Apollo Testmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red, Color::Yellow],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            traits: &[crate::TypeTrait::LIGHT_FANG],
            ..CardDef::EMPTY
        };
        static AONLY: CardDef = CardDef {
            number: "T-AON",
            name: "Corona Testmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            traits: &[crate::TypeTrait::LIGHT_FANG],
            ..CardDef::EMPTY
        };
        static FILLX: CardDef = CardDef {
            number: "T-FLX",
            name: "Fillx Testmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &OVERLAP, &AONLY, &FILLX]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 60;
        g.players[0].hand = vec!["BT16-029".into()];
        // tail = top: OVERLAP(o0), AONLY(o1), then filler.
        g.players[0].deck = vec!["T-FLX".into(), "T-AON".into(), "T-OVL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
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
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-AON"),
            "the first-role-only card fills role 1"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-OVL"),
            "the overlap card is kept for (and added by) role 2"
        );
    }
}
