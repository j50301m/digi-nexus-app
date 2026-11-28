//! BT25-064 ToyAgumon（トイアグモン） — Digimon / Black / Lv.3 / DP 2000 / play 3 / Rookie / Vaccine /
//!   [Puppet]/[Iliad]/[TS].
//! Digivolve: Black Lv.2: Cost 0.
//!   [Special Digivolution Condition] [Digivolve] Lv.2 w/[TS] trait: Cost 0.
//! [Effect]
//!   [On Play] Reveal the top 3 cards of your deck. Add 1 Option card and 1 [TS] trait card among
//!     them to the hand. Return the rest to the bottom of the deck.
//! [Inherited]
//!   ＜Reboot＞ (This Digimon also unsuspends in your opponent's unsuspend phase.)
//! Security: (none)
//! Q&A: (no official Q&A)

use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt25_064::GROUP_OPTION_CARD;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt25_064::GROUP_TS;

use crate::decision::prompt::catalog::bt25_064::OPTION_PICK;
use crate::decision::prompt::catalog::bt25_064::TS_PICK;

/// `[On Play]`: reveal top 3; add 1 Option card and 1 [TS] trait card (disjoint picks); rest to
/// the deck bottom.
fn on_play_reveal(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        3,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            if reveal.is_empty() {
                return Ok(Outcome::Nothing);
            }
            // Revealed in display order (offset 0 = deck top = `Vec` tail).
            // ONE window: the Option add and the [TS] add are roles over the same reveal.
            // The pools may overlap (a [TS]-trait Option) — "the same card can't be added twice" is the
            // window's unconditional cross-role exclusion.
            let opt_offsets = revealed_offsets_where(&reveal, |d| d.is_option_card());
            let ts_offsets = revealed_offsets_where(&reveal, |d| {
                crate::card_query::catalog::bt25_064::TRAIT_EXACT_1.matches(&d)
            });
            let sets = ctx.pick_roles_from_revealed_prompt(
                &reveal,
                vec![
                    RevealRoleSpec {
                        label: OPTION_PICK.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_OPTION_CARD.clone()),
                            eligible: joint_first_role_cands(&opt_offsets, &ts_offsets),
                            min: 1,
                            max: 1,
                        }],
                    },
                    RevealRoleSpec {
                        label: TS_PICK.clone(),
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
            let opt_off: Option<DeckOffset> = sets.first().and_then(|s| s.first().copied());
            let ts_off: Option<DeckOffset> = sets.get(1).and_then(|s| s.first().copied());
            let mut taken: Vec<DeckOffset> = opt_off.into_iter().chain(ts_off).collect();
            taken.sort_unstable();
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(taken)],
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT25-064",
    name: "トイアグモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.2 w/[TS] trait: Cost 0.
        DigivolveReq {
            level: Some(2),
            traits: &["TS"],
            cost: 0,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::PUPPET,
        crate::TypeTrait::ILIAD,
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
            "[On Play] Reveal the top 3 cards of your deck. Add 1 Option card and 1 [TS] trait card among them to the hand. Return the rest to the bottom of the deck.",
            "【登場時】自分のデッキの上から3枚オープンする。その中のオプションカード1枚と特徴「TS」を持つカード1枚を手札に加える。残りはデッキの下に戻す。",
            "【登場時】從我方卡組最上面翻開3張卡片。將其中1張行動卡和1張擁有「TS」特徵的卡片加入手牌。其餘卡片放回卡組下面。",
            "【登场时】翻开我方卡组最上方的3张卡牌。将其中1张选项卡牌和1张拥有“TS”特征的卡牌加入手牌。剩余的卡牌放回到卡组最下方。",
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
    // Inherited ＜Reboot＞ — a role-scoped always-on keyword grant while buried (§16-11).
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Reboot)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPT: CardDef = CardDef {
        number: "T-OPT",
        name: "Optionmon",
        card_type: CardType::Option,
        colors: &[Color::Black],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };
    static TS: CardDef = CardDef {
        number: "T-TS",
        name: "Tsmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::TS],
        ..CardDef::EMPTY
    };
    // An Option that ALSO has the [TS] trait — the overlap candidate.
    static TSOPT: CardDef = CardDef {
        number: "T-TSOPT",
        name: "TsOptionmon",
        card_type: CardType::Option,
        colors: &[Color::Black],
        play_cost: CardNumber::new(1),
        traits: &[crate::TypeTrait::TS],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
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

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 6;
        g.next_iid = 30;
        g
    }

    // Main line: one Option and one [TS] card are added; the rest returns to the deck bottom.
    #[test]
    fn on_play_adds_option_and_ts_rest_bottom() {
        let reg = Registry::new(vec![&CARD, &OPT, &TS, &PLAIN]);
        let mut g = base();
        g.players[0].hand = vec!["BT25-064".into()];
        // deck bottom → top: [PLAIN, PLAIN, TS, OPT, PLAIN]; top 3 revealed = PLAIN/OPT/TS.
        g.players[0].deck = vec![
            "T-PLAIN".into(),
            "T-PLAIN".into(),
            "T-TS".into(),
            "T-OPT".into(),
            "T-PLAIN".into(),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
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
                    // Same check on the merged window: each role offers exactly one candidate.
                    assert!(
                        roles.iter().all(|role| role
                            .groups
                            .iter()
                            .map(|gr| gr.eligible.len())
                            .sum::<usize>()
                            == 1),
                        "each pick offers exactly its one candidate"
                    );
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
            c.players[0].hand.iter().any(|h| h == "T-OPT"),
            "Option card added"
        );
        assert!(
            c.players[0].hand.iter().any(|h| h == "T-TS"),
            "[TS] card added"
        );
        assert_eq!(c.players[0].hand.len(), 2);
        assert_eq!(
            c.players[0].deck.len(),
            3,
            "1 revealed card returned to the deck"
        );
        assert_eq!(
            c.players[0].deck.first().map(|card| card.as_str()),
            Some("T-PLAIN"),
            "the unpicked card went to the deck BOTTOM"
        );
    }

    // Overlap edge: a [TS] Option can only be added ONCE (the picks are disjoint).
    #[test]
    fn ts_option_is_never_added_twice() {
        let reg = Registry::new(vec![&CARD, &TSOPT, &PLAIN]);
        let mut g = base();
        g.players[0].hand = vec!["BT25-064".into()];
        // Top 3 revealed = PLAIN / PLAIN / TSOPT — the only Option is also the only [TS] card.
        g.players[0].deck = vec!["T-TSOPT".into(), "T-PLAIN".into(), "T-PLAIN".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut picks = 0;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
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
                    picks += 1;
                    // Greedy gives the overlap card to the Option role; the [TS] role is left
                    // with nothing (the window's cross-role exclusion).
                    e.answer_choice(greedy_role_answer(&roles))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(picks, 1, "the merged window asks exactly once");
        let c = e.committed();
        assert_eq!(
            c.players[0].hand.len(),
            1,
            "the overlap card was added exactly once"
        );
        assert!(c.players[0].hand.iter().any(|h| h == "T-TSOPT"));
    }

    // No matching card at all: no decision; all 3 revealed cards go to the deck bottom.
    #[test]
    fn no_candidates_reveals_and_bottoms_silently() {
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = base();
        g.players[0].hand = vec!["BT25-064".into()];
        g.players[0].deck = vec!["T-PLAIN".into(); 4];
        let mut e = Engine::new(g, &reg);
        let r = act_with_reveal_order(&mut e, Action::PlayFromHand { player: 0, idx: 0 });
        assert_eq!(r, StepResult::Idle, "no pick with zero candidates");
        let c = e.committed();
        assert!(c.players[0].hand.is_empty());
        assert_eq!(
            c.players[0].deck.len(),
            4,
            "everything returned to the deck"
        );
    }

    // Static shape + the inherited ＜Reboot＞ grant while buried.
    #[test]
    fn static_shape_and_inherited_reboot() {
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Black] && r.level == Some(2) && r.cost == 0)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["TS"] && r.cost == 0)
        );

        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT25-064", "T-PLAIN"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Reboot),
            "inherited ＜Reboot＞ while BT25-064 is a digivolution card"
        );
        *g.players[0].battle[0].stack_mut() = vec!["BT25-064".into()];
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::Reboot),
            "no ＜Reboot＞ as the top (it is inherited-only)"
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
            name: "Tidal Test",
            card_type: CardType::Option,
            colors: &[Color::Blue],
            play_cost: CardNumber::new(2),
            traits: &[crate::TypeTrait::TS],
            ..CardDef::EMPTY
        };
        static AONLY: CardDef = CardDef {
            number: "T-AON",
            name: "Plain Option Test",
            card_type: CardType::Option,
            colors: &[Color::Red],
            play_cost: CardNumber::new(2),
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
        g.players[0].hand = vec!["BT25-064".into()];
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
        crate::persistent_test_support::assert_inherited_keyword(&CARD, Property::Reboot);
    }
}
