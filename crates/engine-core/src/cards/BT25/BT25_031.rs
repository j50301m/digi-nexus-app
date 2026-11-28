//! BT25-031 Patamon（パタモン） — Digimon / Yellow / Lv.3 / DP 2000 / play 3 / Rookie / Data /
//!   [Mammal]/[Iliad]/[ADAMAS]/[TS].
//! Digivolve: Yellow Lv.2: Cost 0.
//! [Special Digivolution Condition] [Digivolve] Lv.2 w/[TS] trait: Cost 0.
//! [Effect]
//!   [On Play] Reveal the top 3 cards of your deck. Add 1 [Angel], [Archangel], [Three Great
//!     Angels] or [Four Great Dragons] trait card and 1 [TS] trait card among them to the hand.
//!     Return the rest to the bottom of the deck.
//! [Inherited]
//!   ＜Barrier＞ (When this Digimon would be deleted in battle, by trashing your top security
//!     card, it isn't deleted.)
//! Security: (none)
//! (ja) 【登場時】自分のデッキの上から3枚オープンする。その中の特徴「天使型」/「大天使型」/
//!   「三大天使」/「四大竜」を持つカード1枚と特徴「TS」を持つカード1枚を手札に加える。
//!   残りはデッキの下に戻す。 [Inherited] ≪防壁≫

use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt25_031::GROUP_ANGEL_FAMILY;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt25_031::GROUP_TS;

use crate::decision::prompt::catalog::bt25_031::ADD_ANGEL;
use crate::decision::prompt::catalog::bt25_031::ADD_TS;

const ANGEL_TRAITS: &[&crate::TraitRef] = &[
    &crate::card_query::catalog::bt25_031::TRAIT_EXACT_2,
    &crate::card_query::catalog::bt25_031::TRAIT_EXACT_3,
    &crate::card_query::catalog::bt25_031::TRAIT_EXACT_4,
    &crate::card_query::catalog::bt25_031::TRAIT_EXACT_5,
];

/// `[On Play]`: reveal 3; add 1 angel-family trait card + 1 [TS] trait card; rest to the bottom.
fn on_play_reveal(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        3,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            // Revealed in display order (offset 0 = deck top = `Vec` tail).
            // ONE window: group A the angel-family traits (EXACT trait names, any card
            // type), group B "1 [TS] trait card". The groups can OVERLAP (Angel+TS cards exist) —
            // "the two adds are distinct" is the window's unconditional cross-role exclusion.
            let angel_offsets = revealed_offsets_where(&reveal, |d| {
                ANGEL_TRAITS.iter().any(|query| query.matches(&d))
            });
            let ts_offsets = revealed_offsets_where(&reveal, |d| {
                crate::card_query::catalog::bt25_031::TRAIT_EXACT_1.matches(&d)
            });
            let sets = ctx.pick_roles_from_revealed_prompt(
                &reveal,
                vec![
                    RevealRoleSpec {
                        label: ADD_ANGEL.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_ANGEL_FAMILY.clone()),
                            eligible: joint_first_role_cands(&angel_offsets, &ts_offsets),
                            min: 1,
                            max: 1,
                        }],
                    },
                    RevealRoleSpec {
                        label: ADD_TS.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_TS.clone()),
                            eligible: ts_offsets,
                            min: 1,
                            max: 1,
                        }],
                    },
                ],
                &REVEAL_ROLES_WINDOW,
            )?;
            let mut to_hand_offsets: Vec<DeckOffset> = sets.first().cloned().unwrap_or_default();
            to_hand_offsets.extend(sets.get(1).cloned().unwrap_or_default());
            if reveal.is_empty() {
                return Ok(Outcome::Nothing);
            }
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(to_hand_offsets)],
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT25-031",
    name: "パタモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.2 w/[TS] trait: Cost 0 (colour-free line).
        DigivolveReq {
            level: Some(2),
            cost: 0,
            traits: &["TS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::MAMMAL,
        crate::TypeTrait::ILIAD,
        crate::TypeTrait::ADAMAS,
        crate::TypeTrait::TS,
    ],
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
            "[On Play] Reveal the top 3 cards of your deck. Add 1 [Angel], [Archangel], [Three Great Angels] or [Four Great Dragons] trait card and 1 [TS] trait card among them to the hand. Return the rest to the bottom of the deck.",
            "【登場時】自分のデッキの上から3枚オープンする。その中の特徴「天使型」/「大天使型」/「三大天使」/「四大竜」を持つカード1枚と特徴「TS」を持つカード1枚を手札に加える。残りはデッキの下に戻す。",
            "【登場時】從我方卡組最上面翻開3張卡片。將其中1張擁有「天使型」/「大天使型」/「三大天使」/「四大龍」特徵的卡片和1張擁有「TS」特徵的卡片加入手牌。其餘卡片放回卡組下面。",
            "【登场时】翻开我方卡组最上方的3张卡牌。将其中1张拥有“天使型”/“大天使型”/“三大天使”/“四大龙”特征的卡牌和1张拥有“TS”特征的卡牌加入手牌。剩余的卡牌放回到卡组最下方。",
        ),
    }],
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_play_reveal(ctx),
        },
    )],
    // [Inherited] ＜Barrier＞ — a role-scoped persistent grant (BT15-037 idiom).
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Barrier)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static ANGEL: CardDef = CardDef {
        number: "T-ANGEL",
        name: "Angelmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::ANGEL],
        ..CardDef::EMPTY
    };
    static TSCARD: CardDef = CardDef {
        number: "T-TS",
        name: "Tsmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::TS],
        ..CardDef::EMPTY
    };
    // A card carrying BOTH group traits (the overlap case — this set prints Angel+TS cards).
    static BOTH: CardDef = CardDef {
        number: "T-BOTH",
        name: "Bothmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::ANGEL, crate::TypeTrait::TS],
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 8;
        g.next_iid = 30;
        g
    }

    // Main line: reveal [ANGEL, TS, FILL] → add the angel + the TS card, the filler goes to
    // the deck bottom.
    #[test]
    fn on_play_adds_one_of_each_group_rest_to_bottom() {
        let reg = Registry::new(vec![&CARD, &ANGEL, &TSCARD, &FILL]);
        let mut g = base_game();
        g.players[0].hand = vec!["BT25-031".into()];
        // Deck tail = top: revealed offsets 0=ANGEL, 1=TS, 2=FILL.
        g.players[0].deck = vec!["T-FILL".into(), "T-TS".into(), "T-ANGEL".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        let d = e.decision().expect("merged reveal window");
        let DecisionKind::ChooseRevealedRoles { roles, .. } = d.kind.selection_kind().clone()
        else {
            panic!("expected the merged reveal window");
        };
        // Both old questions surface as roles, each keeping its own label.
        assert_eq!(
            roles.first().map(|r| r.label.clone()),
            Some(ADD_ANGEL.text().clone())
        );
        assert_eq!(
            roles.get(1).map(|r| r.label.clone()),
            Some(ADD_TS.text().clone())
        );
        // Greedy = the old serial picks: angel takes offset 0, TS takes offset 1.
        assert_eq!(
            e.answer_choice(greedy_role_answer(&roles)),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(c.players[0].hand.iter().any(|h| h == "T-ANGEL"));
        assert!(c.players[0].hand.iter().any(|h| h == "T-TS"));
        assert_eq!(c.players[0].deck.len(), 1);
        assert_eq!(
            c.players[0].deck.first().map(|card| card.as_str()),
            Some("T-FILL"),
            "the rest went to the deck bottom"
        );
    }

    // Overlap: an Angel+TS card taken for group A is NOT offered again for group B (sequential
    // picks keep the two adds distinct); with no other [TS] card, only 1 card is added.
    #[test]
    fn on_play_overlap_card_serves_only_one_group() {
        let reg = Registry::new(vec![&CARD, &BOTH, &FILL]);
        let mut g = base_game();
        g.players[0].hand = vec!["BT25-031".into()];
        // Revealed offsets: 0=BOTH (Angel+TS), 1=FILL, 2=FILL.
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into(), "T-BOTH".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            act_with_reveal_order(&mut e, Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        let d = e.decision().expect("merged reveal window");
        let DecisionKind::ChooseRevealedRoles { roles, .. } = d.kind.selection_kind().clone()
        else {
            panic!("expected the merged reveal window");
        };
        assert_eq!(
            roles.first().map(|r| r.label.clone()),
            Some(ADD_ANGEL.text().clone())
        );
        // Taking the overlap card for group A drains group B — greedy leaves the TS role empty.
        assert_eq!(
            resume_with_reveal_order(&mut e, greedy_role_answer(&roles)),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(c.players[0].hand.iter().any(|h| h == "T-BOTH"));
        assert_eq!(
            c.players[0].hand.len(),
            1,
            "the overlap card fills exactly ONE add"
        );
        assert_eq!(
            c.players[0].deck.len(),
            2,
            "the two fillers went to the bottom"
        );
    }

    // Nothing eligible: no prompt at all, all 3 return to the bottom.
    #[test]
    fn on_play_no_match_reveals_and_returns_all() {
        let reg = Registry::new(vec![&CARD, &FILL]);
        let mut g = base_game();
        g.players[0].hand = vec!["BT25-031".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            act_with_reveal_order(&mut e, Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle,
            "no eligible card in either group → no pick"
        );
        let c = e.committed();
        assert!(c.players[0].hand.is_empty());
        assert_eq!(c.players[0].deck.len(), 3, "all 3 returned to the deck");
    }

    // Joint satisfiability (§1-3-2 "as many as possible"): the overlap card (in BOTH roles'
    // candidate sets) is revealed ON TOP of a first-role-only card while the second role has no
    // other candidate. LOAD-BEARING ordering: without the pre-filter the greedy answer takes the
    // overlap card for role 1 and starves role 2 — with it, both adds happen.
    #[test]
    fn overlap_prefilter_keeps_second_role_fillable() {
        static OVERLAP: CardDef = CardDef {
            number: "T-OVL",
            name: "エンジェモン Test",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            traits: &[crate::TypeTrait::ANGEL, crate::TypeTrait::TS],
            ..CardDef::EMPTY
        };
        static AONLY: CardDef = CardDef {
            number: "T-AON",
            name: "ダルクモン Test",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            traits: &[crate::TypeTrait::ANGEL],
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
        g.players[0].hand = vec!["BT25-031".into()];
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

    #[test]
    fn inherited_keyword_changes_engine_outcome() {
        crate::persistent_test_support::assert_inherited_keyword(&CARD, Property::Barrier);
    }
}
