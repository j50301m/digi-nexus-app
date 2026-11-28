//! BT12-021 Veemon（ブイモン） — Blue Digimon, Lv.3, DP 1000, play cost 3, Rookie, [Mini Dragon], Free.
//! Digivolve: Blue/Green Lv.2: Cost 0.
//! Effect: [On Play] Reveal the top 3 cards of your deck. Add 1 Digimon card with [Imperialdramon]
//!         in its name or the [Free] trait and 1 Tamer card with [Davis Motomiya] in its name among
//!         them to your hand. Place the rest at the bottom of your deck in any order.
//! Inherited: [End of Your Turn] This Digimon and one of your other Digimon in play may DNA digivolve
//!            into a Digimon card in your hand for the cost.
//! Security: (none)
//!
//! - digivolve: "Blue/Green Lv.2 cost 0" — a Lv.2 source of EITHER colour (§8-1-2-1 OR) = two
//!   single-colour lines.
//!
//! References: Q2148, Q2149, Q2150.

use crate::card_query::catalog::bt12_021 as query;
use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt12_021::GROUP_IMPERIALDRAMON_OR_FREE;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt12_021::GROUP_DAVIS_TAMER;

use crate::decision::prompt::catalog::bt12_021::REVEAL_PROMPT;

/// "[Imperialdramon] in its name or the [Free] trait" — §2-3-2 makes the [Free] attribute cell a trait (no card prints
/// it as a digi-type), plus a rule-trait "Free".
fn imperialdramon_or_free(d: &impl CardTraits) -> bool {
    d.is_digimon_card()
        && (d.matches_name(&query::NAME_CONTAINS_1)
            || crate::card_query::catalog::bt12_021::TRAIT_EXACT_1.matches(&d))
}

fn davis_tamer(d: &impl CardFacts) -> bool {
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
            let eligible_where = |pred: &dyn Fn(&RevealedCard) -> bool| -> Vec<DeckOffset> {
                revealed_offsets_where(&reveal, pred)
            };
            let groups = vec![
                RevealGroup {
                    label: GroupLabel::Text(GROUP_IMPERIALDRAMON_OR_FREE.clone()),
                    eligible: eligible_where(&imperialdramon_or_free),
                    min: 1,
                    max: 1,
                },
                RevealGroup {
                    label: GroupLabel::Text(GROUP_DAVIS_TAMER.clone()),
                    eligible: eligible_where(&davis_tamer),
                    min: 1,
                    max: 1,
                },
            ];
            let offsets = ctx.pick_grouped_from_revealed_prompt(&reveal, groups, &REVEAL_PROMPT)?;
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(offsets)],
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT12-021",
    name: "ブイモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Free,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::MINI_DRAGON],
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
                "[On Play] Reveal the top 3 cards of your deck. Add 1 Digimon card with [Imperialdramon] in its name or the [Free] trait and 1 Tamer card with [Davis Motomiya] in its name among them to your hand. Place the rest at the bottom of your deck in any order.",
                "【登場時】自分のデッキの上から3枚オープンする。その中の名称に「インペリアルドラモン」を含むか特徴に「フリー」を持つデジモンカードと名称に「本宮大輔」を含むテイマーカード1枚ずつを手札に加える。残りは好きな順番でデッキの下に戻す。",
                "【登場時】從我方卡組最上面翻開3張卡片。將其中名稱包含「帝皇龍甲獸」或擁有「自由種」特徵的數碼寶貝卡和名稱包含「本宮大輔」的馴獸師卡各1張加入手牌。其餘卡片依任意順序放回卡組下面。",
                "【登场时】翻开我方卡组最上方的3张卡牌。将其中1张名称中包含“帝皇龙甲兽”或拥有“自由”特征的数码宝贝卡牌和1张名称中包含“本宫大辅”的驯兽师卡牌加入手牌。剩余的卡牌可自选顺序放回到卡组最下方。",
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

    static IMP: CardDef = CardDef {
        number: "T-IMP",
        name: "インペリアルドラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static DAVIS: CardDef = CardDef {
        number: "T-DAV",
        name: "本宮大輔",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn game_with_deck(deck: &[&str]) -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT12-021".into()];
        g.players[0].deck = deck
            .iter()
            .rev()
            .map(|c| c.to_string())
            .map(Into::into)
            .collect();
        g
    }

    // [On Play]: adds the Imperialdramon Digimon AND the Davis Tamer; the filler goes to deck bottom.
    #[test]
    fn adds_imperialdramon_and_davis() {
        let reg = Registry::new(vec![&CARD, &IMP, &DAVIS, &FILLER]);
        let g = game_with_deck(&["T-IMP", "T-DAV", "T-FILL"]); // top 3 (offsets 0,1,2)
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Indices(vec![0, 1])),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(c.players[0].hand.iter().any(|x| x == "T-IMP"));
        assert!(c.players[0].hand.iter().any(|x| x == "T-DAV"));
        assert_eq!(
            c.players[0].deck.first().map(|card| card.number()),
            Some(&"T-FILL".to_string()),
            "filler to deck bottom"
        );
    }

    // The [Free] branch: a Digimon carrying the §2-6 Free ATTRIBUTE (no "Free" digi-type, no
    // Imperialdramon name) is a valid group-A candidate — a trait-only predicate whiffs on it.
    #[test]
    fn adds_a_free_attribute_digimon() {
        static FREEMON: CardDef = CardDef {
            number: "T-FREE",
            name: "Freemon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            attribute: Attribute::Free,
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &FREEMON, &FILLER]);
        let g = game_with_deck(&["T-FREE", "T-FILL", "T-FILL"]);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            act_with_reveal_order(&mut e, Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            resume_with_reveal_order(&mut e, Answer::Indices(vec![0])),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-FREE"),
            "the Free-ATTRIBUTE Digimon was added"
        );
    }

    // Q2148: only the Digimon revealed → add just it (the Tamer group is empty, skipped).
    #[test]
    fn adds_only_the_digimon_when_no_davis() {
        let reg = Registry::new(vec![&CARD, &IMP, &FILLER]);
        let g = game_with_deck(&["T-IMP", "T-FILL", "T-FILL"]);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            act_with_reveal_order(&mut e, Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            resume_with_reveal_order(&mut e, Answer::Indices(vec![0])),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(c.players[0].hand.iter().any(|x| x == "T-IMP"));
        assert!(!c.players[0].hand.iter().any(|x| x == "T-DAV"));
    }

    // effect[1] inherited [End of Your Turn]: shared granted-DNA body offers a DNA digivolve.
    #[test]
    fn end_of_turn_offers_a_dna_digivolve() {
        static BLUE4: CardDef = CardDef {
            number: "T-B4",
            name: "Blue4mon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            ..CardDef::EMPTY
        };
        static GREEN4: CardDef = CardDef {
            number: "T-G4",
            name: "Green4mon",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            ..CardDef::EMPTY
        };
        static DNAMON: CardDef = CardDef {
            number: "T-DNA",
            name: "Dnamon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue, Color::Green],
            level: CardNumber::new(5),
            dp: CardNumber::new(8000),
            play_cost: CardNumber::new(8),
            dna: &[DnaReq {
                left: DnaSourceSpec {
                    color: Some(Color::Blue),
                    level: Some(4),
                },
                right: DnaSourceSpec {
                    color: Some(Color::Green),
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
            colors: &[Color::Blue],
            play_cost: CardNumber::new(0),
            ..CardDef::EMPTY
        };

        fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
            Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
        }

        let reg = Registry::new(vec![&CARD, &BLUE4, &GREEN4, &DNAMON, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 0; // §6-6-4: turn end is postponed (stays p0), so we can observe the result
        g.next_iid = 100;
        // Veemon (iid 1) sits under a blue Lv.4 host; a green Lv.4 is the other source (iid 2).
        g.players[0].battle.push(stack_of(1, &["BT12-021", "T-B4"]));
        g.players[0].battle.push(stack_of(2, &["T-G4"]));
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
        assert!(dna.stack().iter().any(|c| c == "BT12-021"));
        assert!(dna.stack().iter().any(|c| c == "T-G4"));
        assert!(!c.players[0].hand.iter().any(|x| x == "T-DNA"));
    }
}
