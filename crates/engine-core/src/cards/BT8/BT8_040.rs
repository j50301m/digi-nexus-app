//! BT8-040 Betsumon（ベツモン） — Yellow Digimon, Lv.5, DP 7000, play cost 6, Ultimate, [Puppet], Data.
//! Digivolve: Lv.4: Cost 3.
//! Effect: [When Digivolving] You may trash 1 card in your hand to treat this Digimon as also having
//!         the colors of the trashed card for the turn. Then, if this Digimon has 2 or more colors,
//!         ＜Draw 2＞. (Draw 2 cards from your deck.)
//! Inherited: (none)
//! Security: (none)
//!
//! References: Q1728, Q1729, §15-8-3-7, §2-2.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt8_040::TRASH_GATE;
use crate::decision::prompt::catalog::bt8_040::TRASH_PICK;

const WHEN_DIGIVOLVING_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| ctx.self_iid.clone().is_some(),
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&TRASH_GATE),
        payment: CostPlan::One(CostPart::TrashHand {
            accept: |_, _| true,
            count: CostCardCount::Exact(1),
            auto_single: false,
            prompt: &TRASH_PICK,
        }),
        benefit: &EffectStage::Process(|ctx, input| {
            let Some(me) = ctx.self_iid.clone() else {
                return Ok(Outcome::Nothing);
            };
            let trashed_colors: Vec<Color> = input
                .paid()
                .into_iter()
                .flat_map(|paid| paid.trashed_hand_cards(ctx.registry))
                .flat_map(|card| card.printed_colors().iter().copied())
                .collect();
            // Q1729: a multicolour trashed card adds ALL of its colours.
            if trashed_colors.is_empty() {
                return Ok(Outcome::Nothing);
            }
            Ok(Outcome::then_sequence(
                vec![Op::AddColor {
                    targets: vec![me.clone()],
                    colors: trashed_colors,
                    duration: Duration::ThisTurn,
                }],
                move |ctx, _applied| {
                    // "Then, if this Digimon has 2 or more colors, ＜Draw 2＞" — read after the
                    // colours landed.
                    if ctx.game.effective_colors(ctx.registry, &me).len() < 2 {
                        return Ok(Outcome::Nothing);
                    }
                    Ok(Outcome::Sequence(vec![Op::Draw {
                        player: ctx.controller,
                        n: 2,
                    }]))
                },
            ))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT8-040",
    name: "ベツモン",
    card_type: CardType::Digimon,
    form: Form::Ultimate,
    colors: &[Color::Yellow],
    attribute: Attribute::Data,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(6),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow], // oracle: "Yellow 3 from Lv.4"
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
    traits: &[crate::TypeTrait::PUPPET],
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
            "[When Digivolving] You may trash 1 card in your hand to treat this Digimon as also having the colors of the trashed card for the turn. Then, if this Digimon has 2 or more colors, ＜Draw 2＞. (Draw 2 cards from your deck.)",
            "【進化時】自分の手札を1枚破棄することで、このターンの間、このデジモンの色は破棄したカードの色としても扱う。その後、このデジモンが2色以上なら≪2ドロー≫（自分のデッキからカードを2枚引く）。",
            "【進化時】廢除我方手牌1張，在這個回合，此數碼寶貝的顏色也可視為廢除卡片的顏色。之後，若此數碼寶貝2色以上《2抽》（從我方的卡組中抽取2張卡片）。",
            "【进化时】可丢弃我方的1张手牌，本回合中，此数码宝贝的颜色也视为被丢弃的卡牌颜色。此后，若此数码宝贝的颜色为2种或更多，《抽2张卡》（从我方的卡组上方抽取2张卡牌）。",
        ),
    }],
    effects: &[Effect::staged(
        When::WhenDigivolving,
        StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            stages: &WHEN_DIGIVOLVING_STAGES,
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.4 yellow base to digivolve Betsumon from.
    static BASE: CardDef = CardDef {
        number: "T-BASE",
        name: "Basemon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A BLUE/GREEN 2-colour hand card — trashing it adds BOTH colours (Q1729).
    static BLUE_GREEN: CardDef = CardDef {
        number: "T-BG",
        name: "BlueGreenmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue, Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A YELLOW-only hand card — trashing it keeps Betsumon at 1 colour (no ＜Draw 2＞).
    static YELLOW_CARD: CardDef = CardDef {
        number: "T-Y",
        name: "Yellowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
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

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 50;
        g
    }

    // Trashing a blue/green card makes Betsumon yellow+blue+green (≥2 colours) → ＜Draw 2＞.
    #[test]
    fn trash_multicolor_adds_both_colors_and_draws_two() {
        let reg = Registry::new(vec![&CARD, &BASE, &BLUE_GREEN, &FILLER]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-BASE"])); // digivolve source
        g.players[0].hand = vec!["BT8-040".into(), "T-BG".into()];
        // Deck: §8-1-3 digivolve draw (1) + the ＜Draw 2＞ (2) = 3 cards needed.
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into(), "T-FILL".into()];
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
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // yes, trash
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // trash T-BG
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // Betsumon is now treated as yellow + blue + green for the turn.
        let colors = crate::effective_colors(c, &reg, 1);
        assert!(colors.contains(&Color::Yellow));
        assert!(
            colors.contains(&Color::Blue),
            "added blue from the trashed card"
        );
        assert!(
            colors.contains(&Color::Green),
            "added green from the trashed card (Q1729)"
        );
        // ＜Draw 2＞ fired: T-BG was trashed; §8-1-3 drew 1 then ＜Draw 2＞ drew 2 = 3 cards,
        // hand holds the 3 drawn fillers (Betsumon left the hand to the stack).
        assert_eq!(
            c.players[0].hand.len(),
            3,
            "§8-1-3 draw (1) + ＜Draw 2＞ (2)"
        );
        assert!(c.players[0].deck.is_empty(), "all 3 deck cards drawn");
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-BG"),
            "the multicolor card was trashed"
        );
    }

    // Trashing a YELLOW card keeps Betsumon mono-yellow → the ＜Draw 2＞ does NOT fire.
    #[test]
    fn trash_same_color_card_does_not_draw() {
        let reg = Registry::new(vec![&CARD, &BASE, &YELLOW_CARD, &FILLER]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-BASE"]));
        g.players[0].hand = vec!["BT8-040".into(), "T-Y".into()];
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into(), "T-FILL".into()];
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
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            crate::effective_colors(c, &reg, 1),
            vec![Color::Yellow],
            "still mono-yellow"
        );
        // Only the §8-1-3 digivolve draw (1) happened — no ＜Draw 2＞.
        assert_eq!(
            c.players[0].hand.len(),
            1,
            "only the §8-1-3 draw; no ＜Draw 2＞"
        );
        assert_eq!(c.players[0].deck.len(), 2);
    }

    // Declining the gate trashes nothing, adds no colour, and never draws.
    #[test]
    fn decline_gate_does_nothing() {
        let reg = Registry::new(vec![&CARD, &BASE, &BLUE_GREEN, &FILLER]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-BASE"]));
        g.players[0].hand = vec!["BT8-040".into(), "T-BG".into()];
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into(), "T-FILL".into()];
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
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)), // decline
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            crate::effective_colors(c, &reg, 1),
            vec![Color::Yellow],
            "no colour added"
        );
        // Only the §8-1-3 draw; T-BG stays in hand.
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-BG"),
            "card not trashed"
        );
        assert_eq!(
            c.players[0].hand.len(),
            2,
            "only §8-1-3 draw added (Betsumon left, filler drawn)"
        );
    }
}
