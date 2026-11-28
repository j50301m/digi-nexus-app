//! BT22-017 Gabumon（ガブモン） — Digimon / Blue / Lv.3 / DP 1000 / play 3 / Rookie / Data / [Reptile]·[CS].
//! Digivolve: Blue/Red Lv.2: Cost 0.
//! [Effect]
//!   [Special Digivolution Condition] [Digivolve] [Tsunomon]/Lv.2 w/[CS] trait: Cost 0
//!   [On Play] Reveal the top 3 cards of your deck. Add 1 card with [Omnimon] in its text and 1 card
//!     with the [CS] trait among them to the hand. Return the rest to the bottom of the deck.
//! [Inherited] [End of Your Turn] This Digimon and any of your other Digimon may DNA digivolve into a
//!   Digimon card in the hand.
//! [Security] (none)
//! Q&A: Q4872 — "[X] in its text" = the token appears in a card's name / traits / effects / inherited
//!   effects / (Rule) / digivolution / DNA / DigiXros / burst / App Fusion / Link / Assembly reqs.
//!
//! References: §4-24.

use crate::card_query::catalog::bt22_017 as query;
use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt22_017::GROUP_OMNIMON;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt22_017::GROUP_CS;

use crate::decision::prompt::catalog::bt22_017::ADD_CS;
use crate::decision::prompt::catalog::bt22_017::ADD_OMNIMON;

fn is_cs(d: &impl CardTraits) -> bool {
    query::CS.matches(d)
}

fn on_play(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        3,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            // ONE window: slot 1 a card with [Omnimon] in its text, slot 2 a [CS]-trait card —
            // each mandatory when present; "a DIFFERENT revealed card" is the window's unconditional
            // cross-role exclusion. Slot 1 is pre-filtered so it can't take slot 2's only candidate —
            // the BT22 [CS] Agumon line prints [Omnimon] in its text and sits in BOTH sets, and "each
            // mandatory when present" forces the 2-add maximum.
            let omni_offsets: Vec<DeckOffset> =
                revealed_offsets_where(&reveal, |card| query::OMNIMON.matches(card));
            let cs_offsets: Vec<DeckOffset> = revealed_offsets_where(&reveal, is_cs);
            let sets = ctx.pick_roles_from_revealed_prompt(
                &reveal,
                vec![
                    RevealRoleSpec {
                        label: ADD_OMNIMON.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_OMNIMON.clone()),
                            eligible: joint_first_role_cands(&omni_offsets, &cs_offsets),
                            min: 1,
                            max: 1,
                        }],
                    },
                    RevealRoleSpec {
                        label: ADD_CS.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_CS.clone()),
                            eligible: cs_offsets,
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
    number: "BT22-017",
    name: "ガブモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        // DB "Blue/Red Lv.2 cost 0" = §4-24 OR → two single-colour lines.
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] "[Tsunomon] / Lv.2 w/[CS] trait: Cost 0" — two alternatives.
        DigivolveReq {
            name_exact: Some("ツノモン"),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(2),
            cost: 0,
            traits: &["CS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::REPTILE, crate::TypeTrait::CS],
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
                "[End of Your Turn] This Digimon and any of your other Digimon may DNA digivolve into a Digimon card in the hand.",
                "【自分のターン終了時】このデジモンと他の自分のデジモンで、手札のデジモンカードにジョグレス進化できる。",
                "【我方回合結束時】使用此數碼寶貝和我方其他數碼寶貝，可以合體進化成手牌中的數碼寶貝卡。",
                "【我方的回合结束时】可以将此数码宝贝和我方的其它数码宝贝合步进化成手牌中的数码宝贝卡牌。",
            ),
        },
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
                "[On Play] Reveal the top 3 cards of your deck. Add 1 card with [Omnimon] in its text and 1 card with the [CS] trait among them to the hand. Return the rest to the bottom of the deck.",
                "【登場時】自分のデッキの上から3枚オープンする。その中の「オメガモン」の記述があるカード1枚と特徴に「CS」を持つカード1枚を手札に加える。残りはデッキの下に戻す。",
                "【登場時】從我方卡組最上面翻開3張卡片。將其中1張有記載「奧米加獸」的卡片和1張擁有「CS」特徵的卡片加入手牌。其餘卡片放回卡組下面。",
                "【登场时】翻开我方卡组最上方的3张卡牌。将其中1张记述有“奥米加兽”的卡牌和1张拥有“CS”特征的卡牌加入手牌。剩余的卡牌放回到卡组最下方。",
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
                run: |ctx| on_play(ctx),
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
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static WARGREY: CardDef = CardDef {
        number: "T-WG",
        name: "ウォーグレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static CS_CARD: CardDef = CardDef {
        number: "T-CS",
        name: "Csmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::CS],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    // "[Omnimon] in its text" = name-contains [Omnimon] UNION the curated list; [CS] = a real trait.
    #[test]
    fn omnimon_and_cs_predicates() {
        // name-contains half (an Omnimon-named card):
        static OMNI: CardDef = CardDef {
            number: "T-OMNI",
            name: "オメガモン",
            ..CardDef::EMPTY
        };
        assert!(
            crate::TextRef::test_family(crate::TextFamily::Omnimon).matches(&OMNI),
            "name-contains half"
        );
        // curated half (a real card whose text references Omnimon but whose name doesn't):
        static BT5_007: CardDef = CardDef {
            number: "BT5-007",
            name: "アグモン",
            ..CardDef::EMPTY
        };
        assert!(
            crate::TextRef::test_family(crate::TextFamily::Omnimon).matches(&BT5_007),
            "curated card-number half"
        );
        // a non-Omnimon, non-listed card matches neither half:
        assert!(
            !crate::TextRef::test_family(crate::TextFamily::Omnimon).matches(&WARGREY),
            "T-WG (test proxy, not listed) does not match"
        );
        assert!(is_cs(&crate::LiveCard::loose(&CS_CARD)));
        assert!(!is_cs(&crate::LiveCard::loose(&PLAIN)));
    }

    // [On Play]: reveal Omnimon-named + CS + plain → add both matches; plain to deck bottom.
    #[test]
    fn on_play_adds_omnimon_and_cs() {
        static OMNI: CardDef = CardDef {
            number: "T-OMNI",
            name: "オメガモン",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(6),
            dp: CardNumber::new(13000),
            play_cost: CardNumber::new(13),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &OMNI, &CS_CARD, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT22-017".into()];
        // offsets 0/1/2 = OMNI / CS / PLAIN (top = last element).
        g.players[0].deck = vec!["T-PLN".into(), "T-CS".into(), "T-OMNI".into()];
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
            c.players[0].hand.iter().any(|x| x == "T-OMNI"),
            "[Omnimon] added"
        );
        assert!(c.players[0].hand.iter().any(|x| x == "T-CS"), "[CS] added");
        assert_eq!(
            c.players[0].deck.first().map(|x| x.as_str()),
            Some("T-PLN"),
            "rest to bottom"
        );
    }

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Inherited [End of Your Turn] (effect index 1): this Digimon and another friendly Digimon
    // may DNA digivolve into a DNA-capable hand card (`common::end_of_turn_granted_dna`).
    static PARTNER: CardDef = CardDef {
        number: "T-PART",
        name: "Partnermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static DNA_TARGET: CardDef = CardDef {
        number: "T-DNA",
        name: "Dnamon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue, Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        dna: &[DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Blue),
                level: Some(3),
            },
            right: DnaSourceSpec {
                color: Some(Color::Red),
                level: Some(4),
            },
            cost: 0,
        }],
        ..CardDef::EMPTY
    };
    static HOST_TOP: CardDef = CardDef {
        number: "T-HTOP",
        name: "HostTopmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillermon",
        card_type: CardType::Option,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };

    #[test]
    fn end_of_turn_offers_a_dna_digivolve() {
        let reg = Registry::new(vec![&CARD, &PARTNER, &HOST_TOP, &DNA_TARGET, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 0;
        g.next_iid = 100;
        // Gabumon buried under a Blue Lv.3 top card — inherited box active, top identity matches
        // the DNA req's left slot.
        g.players[0].battle.push(inst(1, &["BT22-017", "T-HTOP"]));
        g.players[0].battle.push(inst(2, &["T-PART"]));
        g.players[0].hand = vec!["T-DNA".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::AwaitDecision);

        assert_eq!(
            e.answer_choice(Answer::Indices(vec![0, 1, 2])),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(!c.players[0].battle.iter().any(|i| i.iid == 1));
        assert!(!c.players[0].battle.iter().any(|i| i.iid == 2));
        let dna = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("T-DNA"))
            .expect("DNA-digivolved Dnamon on the field");
        assert!(dna.stack().iter().any(|c| c == "BT22-017"));
        assert!(dna.stack().iter().any(|c| c == "T-PART"));
    }

    #[test]
    fn digivolve_lines_no_dual_and() {
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "no dual-colour AND line"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("ツノモン")),
            "[Tsunomon] line"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["CS"] && r.level == Some(2)),
            "Lv.2 w/[CS] line"
        );
    }

    // Joint satisfiability ("each mandatory when present"): the reveal holds an overlap card (an
    // [Omnimon]-text card that ALSO carries [CS] — the BT22 Agumon-line shape) and an Omnimon-text-
    // only card; slot 2 has NO other candidate. LOAD-BEARING ordering: the overlap card is ON TOP,
    // so the greedy answer takes it for slot 1 and starves slot 2 unless the pre-filter removes it.
    #[test]
    fn overlap_prefilter_keeps_cs_slot_fillable() {
        // In BOTH sets: name contains [Omnimon] AND carries the [CS] trait.
        static OMNI_CS: CardDef = CardDef {
            number: "T-OMCS",
            name: "オメガモン Alter",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(6),
            dp: CardNumber::new(12000),
            play_cost: CardNumber::new(12),
            traits: &[crate::TypeTrait::CS],
            ..CardDef::EMPTY
        };
        static OMNI_ONLY: CardDef = CardDef {
            number: "T-OMNI2",
            name: "オメガモン",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(6),
            dp: CardNumber::new(13000),
            play_cost: CardNumber::new(13),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &OMNI_CS, &OMNI_ONLY, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT22-017".into()];
        // offsets 0/1/2 (top→down) = OMNI_CS (overlap) / OMNI_ONLY (slot-1-only) / PLAIN.
        g.players[0].deck = vec!["T-PLN".into(), "T-OMNI2".into(), "T-OMCS".into()];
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
            c.players[0].hand.iter().any(|x| x == "T-OMNI2"),
            "the Omnimon-text-only card fills slot 1"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-OMCS"),
            "the overlap card is kept for (and added by) the [CS] slot"
        );
    }
}
