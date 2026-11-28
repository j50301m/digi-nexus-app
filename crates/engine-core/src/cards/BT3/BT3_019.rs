//! BT3-019 RagnaLoardmon（ラグナロードモン） — Red Digimon, Lv.7, DP 14000, play cost 14, [Unique]/[Legend-Arms], Virus.
//! Digivolve: Red Lv.6: Cost 3 / Black Lv.6: Cost 3 (a two-colour source line → two alternatives).
//! Effect: ＜Security Attack +1＞ (This Digimon checks 1 additional security card.)
//!         ＜Reboot＞ (Unsuspend this Digimon during your opponent's unsuspend phase.)
//!         [When Digivolving] You may place 1 [Durandamon] or [BryweLudramon] from your hand on top
//!         of this card's digivolution cards to gain 3 memory.
//! Inherited: (none)
//! Security: (none)
//!
//! - printed icons ＜Security Attack +1＞ + ＜Reboot＞ (`properties`).
//!
//! References: §4-4-2, §8-1-2-7.

use crate::card_query::catalog::bt3_019 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt3_019::PLACE_GATE;
use crate::decision::prompt::catalog::bt3_019::PLACE_PICK;

static WHEN_DIGIVOLVING_PLACE_UNDER_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(_host) = ctx.self_iid.clone() else {
            return false;
        };

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PLACE_GATE),
        payment: CostPlan::One(CostPart::PlaceOwnHandUnderSelf {
            accept: |d| {
                d.printed_card_type() == CardType::Digimon
                    && (query::NAME_EXACT_1.matches(&d) || query::NAME_EXACT_2.matches(&d))
            },
            bottom: false,
            prompt: &PLACE_PICK,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            Ok(Outcome::Sequence(vec![Op::GainMemory {
                player: ctx.controller,
                delta: 3,
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT3-019",
    name: "ラグナロードモン",
    card_type: CardType::Digimon,
    form: Form::Mega,
    colors: &[Color::Red],
    attribute: Attribute::Virus,
    level: CardNumber::new(7),
    dp: CardNumber::new(14000),
    play_cost: CardNumber::new(14),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(6),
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
            colors: &[Color::Black],
            level: Some(6),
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
    traits: &[crate::TypeTrait::UNIQUE, crate::TypeTrait::LEGEND_ARMS],
    properties: &[Property::SecurityAttack(1), Property::Reboot],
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
            "[When Digivolving] You may place 1 [Durandamon] or [BryweLudramon] from your hand on top of this card's digivolution cards to gain 3 memory.",
            "【進化時】自分の手札から、「デュランダモン」か「ブリウエルドラモン」1枚をこのデジモンの進化元の1番上に置くことで、メモリーを+3する。",
            "【進化時】從我方手牌中，將1張「杜蘭達獸」或「布利維路德獸」放在此數碼寶貝進化元的最上面，記憶體+3。",
            "【进化时】可从我方的手牌中将1张“杜兰达兽”或“布利维路德龙兽”置于此数码宝贝的进化源最上方，并使内存值+3。",
        ),
    }],
    effects: &[Effect::staged(
        When::WhenDigivolving,
        StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            stages: &WHEN_DIGIVOLVING_PLACE_UNDER_STAGES,
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BASE: CardDef = CardDef {
        number: "T-BASE",
        name: "Basemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static DURANDAMON: CardDef = CardDef {
        number: "T-DURAND",
        name: "デュランダモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving]: a [Durandamon] in hand is placed ON TOP of the digivolution cards (directly
    // BELOW the active RagnaLoardmon top), not at the bottom; +3 memory. Revert NEW-3 op / the insert
    // index and the placement position / memory gain breaks.
    #[test]
    fn when_digivolving_places_named_hand_card_under_top_for_3_memory() {
        let reg = Registry::new(vec![&CARD, &BASE, &DURANDAMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 6; // enough to digivolve (cost 3)
        g.next_iid = 20;
        // A red Lv.6 base on the field, ready to digivolve into RagnaLoardmon (cost 3 red line).
        g.players[0].battle.push(inst(1, &["T-EGG", "T-BASE"]));
        g.players[0].hand = vec!["BT3-019".into(), "T-DURAND".into()];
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
                other => panic!("unexpected {other:?}"),
            };
        }
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        // Stack: [..., T-BASE (digivolution), T-DURAND (placed under top), BT3-019 (active top)].
        assert_eq!(host.stack_top().map(|s| s.as_str()), Some("BT3-019"));
        let n = host.stack().len();
        assert_eq!(
            host.stack().get(n - 2).map(|s| s.as_str()),
            Some("T-DURAND"),
            "the placed card sits directly below the active top"
        );
        // +3 memory (was 6 then −3 to digivolve = 3, then +3 = 6).
        assert_eq!(crate::memory_from(c, 0), 6);
        // The Durandamon left the hand.
        assert!(!c.players[0].hand.iter().any(|x| x == "T-DURAND"));
    }

    // No [Durandamon]/[BryweLudramon] in hand ⇒ the optional step is skipped (no prompt, no memory).
    #[test]
    fn no_named_card_skips_the_optional_step() {
        let reg = Registry::new(vec![&CARD, &BASE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 6;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-EGG", "T-BASE"]));
        g.players[0].hand = vec!["BT3-019".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        // memory: 6 − 3 (digivolve) = 3, no +3 step.
        assert_eq!(crate::memory_from(c, 0), 3);
    }

    // Printed ＜Security Attack +1＞ + ＜Reboot＞ icons.
    #[test]
    fn has_printed_keywords() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["BT3-019"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::SecurityAttack(1)));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Reboot));
    }
}
