//! ST10-04 Gatomon（テイルモン） — Yellow/Purple Digimon, Lv.4, DP 4000, play cost 5, Champion,
//! [Holy Beast], Vaccine.
//! Digivolve: 3 from a Lv.3 Yellow OR Purple.
//! Effect: [On Play] Reveal the top 3 cards of your deck. Add 1 yellow Digimon card and 1 purple
//!         Digimon card among them to your hand. Place the remaining cards at the bottom of your
//!         deck in any order.
//!         [Your Turn] When this Digimon would digivolve into a card with [Archangel] or
//!         [Fallen Angel] in its traits, reduce the memory cost of the digivolution by 2.
//! Inherited: [End of Your Turn] You may DNA digivolve this Digimon and one of your other Digimon
//!            in play into a Digimon card in your hand by paying its DNA digivolve cost.
//! Security: (none)

use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::st10_04::GROUP_YELLOW_DIGIMON;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::st10_04::GROUP_PURPLE_DIGIMON;

use crate::decision::prompt::catalog::st10_04::ADD_PURPLE;
use crate::decision::prompt::catalog::st10_04::ADD_YELLOW;

fn on_play_reveal(ctx: &Ctx) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        3,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let revealed = ctx.revealed(&batch);
            // ONE window: the yellow add and the purple add are roles over the same reveal —
            // "one physical card fills one slot" is the window's unconditional cross-role exclusion.
            let yellow_offsets = revealed_offsets_where(&revealed, |r| {
                r.is_digimon_card() && r.has_color(Color::Yellow)
            });
            let purple_offsets = revealed_offsets_where(&revealed, |r| {
                r.is_digimon_card() && r.has_color(Color::Purple)
            });
            let sets = ctx.pick_roles_from_revealed_prompt(
                &revealed,
                vec![
                    RevealRoleSpec {
                        label: ADD_YELLOW.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_YELLOW_DIGIMON.clone()),
                            eligible: joint_first_role_cands(&yellow_offsets, &purple_offsets),
                            min: 1,
                            max: 1,
                        }],
                    },
                    RevealRoleSpec {
                        label: ADD_PURPLE.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_PURPLE_DIGIMON.clone()),
                            eligible: purple_offsets,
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

/// The TARGET hand card carries [Archangel] or [Fallen Angel] — the cost-cut predicate.
fn into_angel_or_fallen(def: &impl CardTraits) -> bool {
    crate::card_query::catalog::st10_04::TRAIT_EXACT_1.matches(&def)
        || crate::card_query::catalog::st10_04::TRAIT_EXACT_2.matches(&def)
}

pub static CARD: CardDef = CardDef {
    number: "ST10-04",
    name: "テイルモン",
    card_type: CardType::Digimon,
    form: Form::Champion,
    colors: &[Color::Yellow, Color::Purple],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 3,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 3,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
    ],
    traits: &[crate::TypeTrait::HOLY_BEAST],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[End of Your Turn]",
                "【自分のターン終了時】",
                "【我方回合結束時】",
                "【我方的回合结束时】",
            )),
            text: PromptText::new(
                "[End of Your Turn] You may DNA digivolve this Digimon and one of your other Digimon in play into a Digimon card in your hand by paying its DNA digivolve cost.",
                "【自分のターン終了時】このデジモンと他の自分のデジモンで、手札のデジモンカードにコストを支払ってジョグレス進化できる。",
                "【我方回合結束時】使用此數碼寶貝和我方其他數碼寶貝，耗費消耗值即可合體進化成手牌中的數碼寶貝卡。",
                "【我方的回合结束时】可以支付费用，将此数码宝贝和我方的其它数码宝贝合步进化成手牌中的数码宝贝卡牌。",
            ),
        },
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
                "[On Play] Reveal the top 3 cards of your deck. Add 1 yellow Digimon card and 1 purple Digimon card among them to your hand. Place the remaining cards at the bottom of your deck in any order.",
                "【登場時】自分のデッキの上から3枚オープンする。その中の黄と紫のデジモンカード1枚ずつを手札に加える。残ったカードは好きな順番でデッキの下に戻す。",
                "【登場時】從我方卡組最上面翻開3張卡片。將其中黃色和紫色數碼寶貝卡各1張加入手牌。其餘卡片依任意順序放回卡組下面。",
                "【登场时】翻开我方卡组最上方的3张卡牌。将其中的1张黄色数码宝贝卡牌和1张紫色数码宝贝卡牌加入手牌。剩余的卡牌可自选顺序放回到卡组最下方。",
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
            When::EndOfTurn,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| end_of_turn_granted_dna(ctx),
            },
        ),
    ],
    digivolve_cost_mods: &[DigivolveCostMod {
        subject: DigivolveCostSubject::Digimon,
        origin: None,
        active_at: ActiveAt::Top,
        turn: TurnScope::YourTurn,
        delta: 2,
        applies: |d| into_angel_or_fallen(&d),
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // Lv.3 yellow/purple bases to digivolve Gatomon from.
    static Y3: CardDef = CardDef {
        number: "T-Y3",
        name: "Yellow3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // An [Archangel] Lv.5 hand card to digivolve INTO (printed digivolve: 3 from Lv.4).
    static ARCH: CardDef = CardDef {
        number: "T-ARCH",
        name: "Archmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        digivolve: &[DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(4),
            cost: 3,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        }],
        traits: &[crate::TypeTrait::ARCHANGEL],
        ..CardDef::EMPTY
    };
    static YD: CardDef = CardDef {
        number: "T-YD",
        name: "YellowDmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static PD: CardDef = CardDef {
        number: "T-PD",
        name: "PurpleDmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPT: CardDef = CardDef {
        number: "T-OPT",
        name: "Optmon",
        card_type: CardType::Option,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &Y3, &ARCH, &YD, &PD, &OPT])
    }

    // Box coverage: effect[1], the inherited `[End of Your Turn]` DNA digivolve (the shared
    // `end_of_turn_granted_dna` body). Gatomon must be BURIED — `ActiveAt::Inherited` is dead while
    // the card is the active top — and the window opens by passing with memory at 0.
    #[test]
    fn inherited_end_of_turn_dna_digivolves_into_hand_card() {
        // A DNA-capable hand card accepting Yellow (the buried Gatomon's stack top) + Purple.
        static DNA_TARGET: CardDef = CardDef {
            number: "T-DNA104",
            name: "DnaTarget104",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            level: CardNumber::new(5),
            dp: CardNumber::new(9000),
            play_cost: CardNumber::new(8),
            dna: &[DnaReq {
                left: DnaSourceSpec {
                    color: Some(Color::Yellow),
                    level: None,
                },
                right: DnaSourceSpec {
                    color: Some(Color::Purple),
                    level: None,
                },
                cost: 0,
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &YD, &PD, &DNA_TARGET]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 0; // Pass hands memory over, opening the end-of-turn window
        g.next_iid = 40;
        g.players[0].battle.push(stack_of(1, &["ST10-04", "T-YD"])); // buried → inherited box live
        g.players[0].battle.push(stack_of(2, &["T-PD"])); // the Purple partner
        g.players[0].hand = vec!["T-DNA104".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Pass,
            &[Answer::Optional(Some(Box::new(Answer::Indices(vec![
                0, 1, 2,
            ]))))],
        );
        let c = e.committed();
        let dna = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().is_some_and(|t| t == "T-DNA104"))
            .expect("the DNA result is on the field");
        assert!(
            dna.stack().iter().any(|t| t == "ST10-04") && dna.stack().iter().any(|t| t == "T-PD"),
            "both sources are stacked underneath"
        );
        assert!(
            c.players[0].battle.iter().all(|i| i.iid != 2),
            "the partner is gone as a separate Digimon"
        );
    }

    #[test]
    fn on_play_adds_one_yellow_and_one_purple() {
        // Reveal window (after no draw): top→down YD (yellow), PD (purple), OPT (option).
        // Exactly one yellow Digimon and one purple Digimon ⇒ both forced into the hand.
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.players[0].hand = vec!["ST10-04".into()];
        // deck index 0 = bottom; top = last. Window top→down = OPT? No: top is last element.
        g.players[0].deck = vec!["T-OPT".into(), "T-PD".into(), "T-YD".into()];
        let mut e = Engine::new(g, &reg);
        // Single yellow + single purple ⇒ ONE merged window; greedy answers both roles with
        // their sole eligible each.
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        let roles = match e.decision().map(|d| d.kind.selection_kind().clone()) {
            Some(DecisionKind::ChooseRevealedRoles { roles, .. }) => roles,
            other => panic!("expected the merged reveal window, got {other:?}"),
        };
        assert_eq!(
            e.answer_choice(greedy_role_answer(&roles)),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(c.players[0].hand.iter().any(|x| x == "T-YD")); // yellow added
        assert!(c.players[0].hand.iter().any(|x| x == "T-PD")); // purple added
        assert!(!c.players[0].hand.iter().any(|x| x == "T-OPT")); // option to the bottom
        assert_eq!(c.players[0].deck.len(), 1); // the lone non-match at the bottom
    }

    #[test]
    fn digivolve_into_archangel_costs_two_less() {
        // Gatomon (Lv.4) on a Lv.3 yellow base; digivolve INTO an [Archangel] (printed 3 from
        // Lv.4) — the [Your Turn] cost mod cuts it to 1.
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10; // headroom so the cheap digivolve doesn't end the turn (assert the delta)
        g.players[0].battle.push(stack_of(1, &["T-Y3", "ST10-04"])); // Gatomon on top
        g.players[0].hand = vec!["T-ARCH".into()];
        g.players[0].deck = vec!["T-OPT".into()]; // §8-1-3 bonus draw
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::Idle // one qualifying (discounted) line ⇒ forced
        );
        let c = e.committed();
        assert_eq!(c.memory, 9); // cost 3 − 2 = 1 paid (10 → 9)
        assert_eq!(
            c.players[0].battle[0].stack_top().map(String::as_str),
            Some("T-ARCH")
        );
    }

    #[test]
    fn cost_mod_does_not_apply_to_non_angel_target() {
        // Digivolve Gatomon's source into a non-[Archangel]/[Fallen Angel] card ⇒ no discount.
        // (Here Gatomon is the hand card digivolving onto a Lv.3 base, into Gatomon itself: its
        // printed line is 3 from Lv.3; Gatomon has neither trait ⇒ full cost 3.)
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10; // headroom; assert the delta
        g.players[0].battle.push(stack_of(1, &["T-Y3"]));
        g.players[0].hand = vec!["ST10-04".into()];
        g.players[0].deck = vec!["T-OPT".into()]; // §8-1-3 bonus draw
        let mut e = Engine::new(g, &reg);
        // Digivolving INTO Gatomon fires `[When Digivolving]`, not `[On Play]` — Gatomon has no
        // `[When Digivolving]`, so no reveal/decision. The cost mod lives on the SOURCE's top
        // card (the Lv.3 base, which has none), so the printed cost 3 is paid in full (10 → 7).
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::Idle
        );
        assert_eq!(e.committed().memory, 7); // full cost 3, no discount
    }

    // box #1 inherited [End of Your Turn] granted DNA digivolve (real drive): Gatomon must sit
    // BURIED (§4-3-3) for its inherited box to be live.
    #[test]
    fn inherited_end_of_turn_grants_dna_into_hand_card() {
        static TOP: CardDef = CardDef {
            number: "T-TOP",
            name: "Topmon",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            ..CardDef::EMPTY
        };
        static PARTNER: CardDef = CardDef {
            number: "T-PART",
            name: "Partnermon",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        static DNARES: CardDef = CardDef {
            number: "T-DNARES",
            name: "DnaResultmon",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow, Color::Purple],
            level: CardNumber::new(5),
            dp: CardNumber::new(8000),
            play_cost: CardNumber::new(8),
            // The left slot matches the host's EFFECTIVE top (T-TOP), not the buried Gatomon.
            dna: &[DnaReq {
                left: DnaSourceSpec {
                    color: Some(Color::Yellow),
                    level: Some(4),
                },
                right: DnaSourceSpec {
                    color: Some(Color::Purple),
                    level: Some(3),
                },
                cost: 0,
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &Y3, &TOP, &PARTNER, &DNARES]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 0; // memory already settled — Pass opens the [End of Your Turn] window
        g.next_iid = 40;
        g.players[0].battle.push(stack_of(1, &["ST10-04", "T-TOP"]));
        g.players[0].battle.push(stack_of(2, &["T-PART"]));
        g.players[0].hand = vec!["T-DNARES".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Pass,
            &[
                Answer::Optional(Some(Box::new(Answer::Indices(vec![0, 1, 2])))), // hand target + host + partner
            ],
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-DNARES")),
            "the granted DNA digivolve produced the hand result on the field"
        );
        assert!(
            c.players[0].hand.iter().all(|x| x != "T-DNARES"),
            "the DNA result left the hand"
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
            name: "マスティモン Test",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow, Color::Purple],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            traits: &[crate::TypeTrait::ANGEL],
            ..CardDef::EMPTY
        };
        static AONLY: CardDef = CardDef {
            number: "T-AON",
            name: "プロットモン Test",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            traits: &[crate::TypeTrait::MAMMAL],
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
        g.players[0].hand = vec!["ST10-04".into()];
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
