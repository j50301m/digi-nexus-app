//! BT12-047 Wormmon（ワームモン） — Green Digimon, Lv.3, DP 1000, play cost 3, Rookie, [Larva], Free.
//! Digivolve: Green/Blue Lv.2: Cost 0.
//! Effect: [On Play] Reveal the top 3 cards of your deck. Add 1 Digimon card with [Imperialdramon] in
//!           its name or the [Free] trait and 1 Tamer card with [Ken Ichijoji] in its name among them
//!           to your hand. Place the rest at the bottom of your deck in any order.
//! Inherited: [End of Your Turn] This Digimon and one of your other Digimon in play may DNA digivolve
//!            into a Digimon card in your hand for the cost.
//! Security: (none)
//!
//! - effect[0] `[On Play]`: reveal top 3, add 1 Digimon with [Imperialdramon] in name OR the [Free]
//!   trait AND 1 [Ken Ichijoji] Tamer (Q2178/Q2179 — add as many as possible; either clause alone
//!   still adds), rest to deck bottom (the owned reveal batch, two sequential single-group picks — BT11-023
//!   idiom).

use crate::card_query::catalog::bt12_047 as query;
use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt12_047::GROUP_IMPERIAL_FREE;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt12_047::GROUP_KEN_TAMER;

use crate::decision::prompt::catalog::bt12_047::ADD_FREE_PROMPT;
use crate::decision::prompt::catalog::bt12_047::ADD_KEN_PROMPT;

/// "[Imperialdramon] in its name or the [Free] trait" — §2-3-2 makes the [Free] attribute cell a trait (no card prints
/// it as a digi-type), plus a rule-trait "Free".
fn imperialdramon_or_free_digimon(d: &impl CardTraits) -> bool {
    d.is_digimon_card()
        && (d.matches_name(&query::NAME_CONTAINS_1)
            || crate::card_query::catalog::bt12_047::TRAIT_EXACT_1.matches(&d))
}
fn ken_tamer(d: &impl CardFacts) -> bool {
    d.is_tamer_card() && d.matches_name(&query::NAME_CONTAINS_2)
}

fn on_play(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        3,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            let offsets_where = |pred: &dyn Fn(&RevealedCard) -> bool| -> Vec<DeckOffset> {
                revealed_offsets_where(&reveal, pred)
            };
            // ONE window: "add 1 [Imperialdramon]-name OR [Free]-trait Digimon and 1
            // [Ken Ichijoji] Tamer" (each mandatory when a candidate exists) — "two distinct cards" is
            // the window's unconditional cross-role exclusion.
            let free_offsets = offsets_where(&imperialdramon_or_free_digimon);
            let ken_offsets = offsets_where(&ken_tamer);
            let sets = ctx.pick_roles_from_revealed_prompt(
                &reveal,
                vec![
                    RevealRoleSpec {
                        label: ADD_FREE_PROMPT.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_IMPERIAL_FREE.clone()),
                            eligible: free_offsets,
                            min: 1,
                            max: 1,
                        }],
                    },
                    RevealRoleSpec {
                        label: ADD_KEN_PROMPT.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_KEN_TAMER.clone()),
                            eligible: ken_offsets,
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
    number: "BT12-047",
    name: "ワームモン",
    card_type: CardType::Digimon,
    // One colour, off the printed card. The two-colour digivolve requirement below is a
    // CHOICE of source colour, not part of this card's own identity; folding it in here made
    // the card answer yes to the wrong colour reads.
    colors: &[Color::Green],
    attribute: Attribute::Free,
    form: Form::Rookie,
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
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::LARVA],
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
                "[End of Your Turn] This Digimon and one of your other Digimon in play may DNA digivolve into a Digimon card in your hand for the cost.",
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
                "[On Play] Reveal the top 3 cards of your deck. Add 1 Digimon card with [Imperialdramon] in its name or the [Free] trait and 1 Tamer card with [Ken Ichijoji] in its name among them to your hand. Place the rest at the bottom of your deck in any order.",
                "【登場時】自分のデッキの上から3枚オープンする。その中の名称に「インペリアルドラモン」を含むか特徴に「フリー」を持つデジモンカードと名称に「一乗寺賢」を含むテイマーカード1枚ずつを手札に加える。残りは好きな順番でデッキの下に戻す。",
                "【登場時】從我方卡組最上面翻開3張卡片。將其中名稱包含「帝皇龍甲獸」或擁有「自由種」特徵的數碼寶貝卡和名稱包含「一乘寺賢」的馴獸師卡各1張加入手牌。其餘卡片依任意順序放回卡組下面。",
                "【登场时】翻开我方卡组最上方的3张卡牌。将其中1张名称中包含“帝皇龙甲兽”或拥有“自由”特征的数码宝贝卡牌和1张名称中包含“一乘寺贤”的驯兽师卡牌加入手牌。剩余的卡牌可自选顺序放回到卡组最下方。",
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

    static IMPERIAL: CardDef = CardDef {
        number: "T-IMP",
        name: "インペリアルドラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static KEN: CardDef = CardDef {
        number: "T-KEN",
        name: "一乗寺賢",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    // [On Play]: reveal 3 = Imperialdramon + Ken + filler → add both, rest to deck bottom.
    #[test]
    fn on_play_adds_imperial_and_ken() {
        let reg = Registry::new(vec![&CARD, &IMPERIAL, &KEN, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT12-047".into()];
        // tail = top: Imperial (o0), Ken (o1), filler (o2).
        g.players[0].deck = vec!["T-FILL".into(), "T-KEN".into(), "T-IMP".into()];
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
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-IMP".to_string()),
            "Imperialdramon added"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-KEN".to_string()),
            "Ken added"
        );
        assert!(
            c.players[0]
                .deck
                .iter()
                .any(|card| card.number() == &"T-FILL".to_string()),
            "the rest to deck bottom"
        );
    }

    // The [Free] branch: a Digimon carrying the §2-6 Free ATTRIBUTE (no "Free" digi-type, no
    // Imperialdramon name) is a valid Digimon-group candidate — a trait-only predicate whiffs on it.
    #[test]
    fn on_play_adds_a_free_attribute_digimon() {
        static FREEMON: CardDef = CardDef {
            number: "T-FREE",
            name: "Freemon",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            attribute: Attribute::Free,
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &FREEMON, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT12-047".into()];
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into(), "T-FREE".into()];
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
        assert!(
            e.committed().players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-FREE".to_string()),
            "the Free-ATTRIBUTE Digimon was added"
        );
    }

    #[test]
    fn inherited_box_is_end_of_turn_dna() {
        // The inherited box is wired to the shared DNA helper at end of turn.
        let inh = CARD
            .effects
            .iter()
            .find(|e| e.active_at == ActiveAt::Inherited)
            .expect("inherited box");
        assert_eq!(inh.when, When::EndOfTurn);
    }

    // effect[1] inherited [End of Your Turn]: shared granted-DNA body offers a DNA digivolve.
    #[test]
    fn end_of_turn_offers_a_dna_digivolve() {
        static GREEN4: CardDef = CardDef {
            number: "T-GR4",
            name: "Green4mon",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            ..CardDef::EMPTY
        };
        static BLUE4: CardDef = CardDef {
            number: "T-BL4",
            name: "Blue4mon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            ..CardDef::EMPTY
        };
        static DNAMON: CardDef = CardDef {
            number: "T-DNA",
            name: "Dnamon",
            card_type: CardType::Digimon,
            colors: &[Color::Green, Color::Blue],
            level: CardNumber::new(5),
            dp: CardNumber::new(8000),
            play_cost: CardNumber::new(8),
            dna: &[DnaReq {
                left: DnaSourceSpec {
                    color: Some(Color::Green),
                    level: Some(4),
                },
                right: DnaSourceSpec {
                    color: Some(Color::Blue),
                    level: Some(4),
                },
                cost: 0,
            }],
            ..CardDef::EMPTY
        };
        static FILL: CardDef = CardDef {
            number: "T-FILL2",
            name: "Fillermon2",
            card_type: CardType::Option,
            colors: &[Color::Green],
            play_cost: CardNumber::new(0),
            ..CardDef::EMPTY
        };

        fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
            Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
        }

        let reg = Registry::new(vec![&CARD, &GREEN4, &BLUE4, &DNAMON, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 0; // §6-6-4: turn end is postponed (stays p0), so we can observe the result
        g.next_iid = 100;
        // Wormmon (iid 1) sits under a green Lv.4 host; a blue Lv.4 is the other source (iid 2).
        g.players[0]
            .battle
            .push(stack_of(1, &["BT12-047", "T-GR4"]));
        g.players[0].battle.push(stack_of(2, &["T-BL4"]));
        g.players[0].hand = vec!["T-DNA".into()];
        g.players[0].deck = vec!["T-FILL2".into()];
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
        assert!(dna.stack().iter().any(|c| c == "BT12-047"));
        assert!(dna.stack().iter().any(|c| c == "T-BL4"));
        assert!(!c.players[0].hand.iter().any(|x| x == "T-DNA"));
    }
}
