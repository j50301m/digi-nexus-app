//! BT7-046 Beetlemon（ブリッツモン） — Green Digimon, Lv.4, DP 5000, play cost 6, Hybrid, [Hybrid]/[Cyborg],
//! Variable.
//! Digivolve: Green Lv.3: Cost 2.
//! Effect: You may digivolve this card from your hand onto one of your green Tamers as if the Tamer
//!         is a level 3 green Digimon.
//!         [When Digivolving] Reveal the top 5 cards of your deck. Add 1 card with [Hybrid] in its
//!         traits and 1 [J.P. Shibayama] among them to your hand. Place the remaining cards at the
//!         bottom of your deck in any order.
//! Inherited: (none)
//! Security: (none)
//!
//! References: Q1573, Q1575, Q1579, Q4645, §8-1-3.

use crate::card_query::catalog::bt7_046 as query;
use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt7_046::GROUP_HYBRID_TRAIT;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt7_046::GROUP_JP_SHIBAYAMA;

use crate::decision::prompt::catalog::bt7_046::REVEAL_PROMPT;

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        5,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            let eligible_where = |pred: &dyn Fn(&RevealedCard) -> bool| -> Vec<DeckOffset> {
                revealed_offsets_where(&reveal, pred)
            };
            let groups = vec![
                RevealGroup {
                    label: GroupLabel::Text(GROUP_HYBRID_TRAIT.clone()),
                    eligible: eligible_where(&|d| {
                        crate::card_query::catalog::bt7_046::TRAIT_EXACT_1.matches(&d)
                    }),
                    min: 1,
                    max: 1,
                },
                RevealGroup {
                    label: GroupLabel::Text(GROUP_JP_SHIBAYAMA.clone()),
                    eligible: eligible_where(&|d| d.matches_name(&query::NAME_EXACT_J_P_SHIBAYAMA)),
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
    number: "BT7-046",
    name: "ブリッツモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    // The engine's `Attribute` enum has no `Variable` (Frontier Hybrid attribute) → `Unknown`,
    // like every other spirit (BT4-011/013, BT7-011).
    form: Form::Hybrid,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(6),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(3),
        cost: 2,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    // A Frontier ＜Hybrid＞ Digimon carries the [Hybrid] type AS A TRAIT (「特徴に『ハイブリッド体』」)
    // in addition to `Form::Hybrid` — so "[Hybrid] in its traits" reads the trait string here.
    traits: &[crate::TypeTrait::CYBORG],
    attribute: Attribute::Variable,
    digivolve_onto_tamer: &[SpiritEvolution {
        method: TamerEvolutionMethod::TreatAsDigimon { level: 3 },
        color: Some(Color::Green),

        cost: SpiritCost::PrintedLine,
        names: &[],

        ..SpiritEvolution::EMPTY
    }],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Digivolving]",
            "【進化時】",
            "【進化時】",
            "【进化时】",
        )),
        text: PromptText::new(
            "[When Digivolving] Reveal the top 5 cards of your deck. Add 1 card with [Hybrid] in its traits and 1 [J.P. Shibayama] among them to your hand. Place the remaining cards at the bottom of your deck in any order.",
            "【進化時】自分のデッキの上から5枚オープンする。その中から、特徴に「ハイブリッド体」を持つカードと「柴山純平」1枚ずつを手札に加える。残ったカードは好きな順番でデッキの下に戻す。",
            "【進化時】從我方卡組最上面翻開5張卡片。將其中擁有「混合體」特徵的卡片和「柴山純平」各1張加入手牌。其餘卡片依任意順序放回卡組下面。",
            "【进化时】翻开我方卡组最上方的5张卡牌。将其中1张拥有“混合体”特征的卡牌和1张“柴山纯平”加入手牌。剩余的卡牌可自选顺序放回到卡组最下方。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_digivolving(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::Reader;

    static GREEN_TAMER: CardDef = CardDef {
        number: "T-GTMR",
        name: "Greentamer",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static BLUE_TAMER: CardDef = CardDef {
        number: "T-BTMR",
        name: "Bluetamer",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // Another Frontier Hybrid card (the [Hybrid]-trait reveal candidate).
    static HYBRID_CARD: CardDef = CardDef {
        number: "T-HYB",
        name: "Otherspirit",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        form: Form::Hybrid,
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::CYBORG],
        ..CardDef::EMPTY
    };
    static JP: CardDef = CardDef {
        number: "T-JP",
        name: "柴山純平",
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
        form: Form::Rookie,
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // M1: spirit-evolve onto a green Tamer for the PRINTED Lv.3 cost (2), then [When Digivolving]
    // adds 1 [Hybrid]-trait card AND 1 [J.P. Shibayama].
    #[test]
    fn spirit_evolves_for_printed_cost_and_adds_both() {
        let reg = Registry::new(vec![&CARD, &GREEN_TAMER, &HYBRID_CARD, &JP, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-GTMR"])); // a green Tamer to evolve onto
        g.players[0].hand = vec!["BT7-046".into()];
        // §8-1-3 draw (FILLER) then top 5: HYBRID, JP, FILLER, FILLER, FILLER. Deck top = Vec tail.
        g.players[0].deck = vec![
            "T-FILL".into(),
            "T-FILL".into(),
            "T-FILL".into(),
            "T-JP".into(),
            "T-HYB".into(),
            "T-FILL".into(), // drawn first by §8-1-3
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                // Grouped add: HYBRID at offset 0, JP at offset 1 (post-draw the reveal sees them).
                DecisionKind::ChooseGrouped { .. } => e.answer_choice(Answer::Indices(vec![0, 1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let stacked = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("stack");
        assert_eq!(
            stacked.stack_top().map(String::as_str),
            Some("BT7-046"),
            "spirit-evolved onto the Tamer"
        );
        assert_eq!(
            crate::memory_from(c, 0),
            5 - 2,
            "paid the printed Lv.3 cost (2)"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-HYB"),
            "added the [Hybrid]-trait card"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-JP"),
            "added [J.P. Shibayama]"
        );
    }

    // A green Hybrid can't Spirit-Evolve onto a BLUE Tamer.
    #[test]
    fn cannot_spirit_evolve_onto_blue_tamer() {
        let reg = Registry::new(vec![&CARD, &BLUE_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0].battle.push(inst(1, &["T-BTMR"]));
        g.players[0].hand = vec!["BT7-046".into()];
        let reader = Reader::new(&g, &reg);
        assert!(
            !reader.can_digivolve(0, 0, 1),
            "a green Hybrid can't Spirit-Evolve onto a BLUE Tamer"
        );
    }

    // Q1579: only one group present (just a [Hybrid]-trait card) → still add that one.
    #[test]
    fn adds_only_hybrid_when_no_jp_revealed() {
        let reg = Registry::new(vec![&CARD, &GREEN_TAMER, &HYBRID_CARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-GTMR"]));
        g.players[0].hand = vec!["BT7-046".into()];
        // §8-1-3 draw + top5 = HYBRID, FILLER×4 (no JP).
        g.players[0].deck = vec![
            "T-FILL".into(),
            "T-FILL".into(),
            "T-FILL".into(),
            "T-FILL".into(),
            "T-HYB".into(),
            "T-FILL".into(),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseGrouped { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-HYB"),
            "the [Hybrid]-trait card was added"
        );
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-JP"),
            "no JP to add"
        );
    }
}
