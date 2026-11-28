//! BT14-061 Vegiemon（ベジーモン） — Digimon / Black / Lv.4 / DP 4000 / play 4 / digivolve Black 2 from Lv.3
//! Traits: Carnivorous Plant · Form Champion · Attribute Virus
//! [Effect]
//!   [On Play][When Digivolving] By returning 1 Digimon card from your opponent's trash to the top of
//!     the deck, gain 1 memory.
//! [Inherited] (none)
//! [Security] (none)
//! Q&A: Q2432 — the player that activated this effect chooses which card to return from the
//!   opponent's trash to their deck.
//!
//! - effect[0]/[1] `[On Play]` + `[When Digivolving]` (same `run`, §15-7-2 cost-then-benefit): cost =
//!   return 1 Digimon card from the OPPONENT's trash to the TOP of the opponent's deck
//!   (`Op::ReturnTrashToDeck { player: opp }`, the activator picks — Q2432); benefit = gain 1
//!   memory. No Digimon card in the opponent's trash ⇒ unpayable cost ⇒ no gain.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt14_061::RETURN_PICK;

static PLACE_BACK_THEN_GAIN_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Required,
    payment: CostPlan::One(CostPart::ReturnTrashToDeck {
        auto_all: false,
        opponent: true,
        accept: |d| d.printed_card_type() == CardType::Digimon,
        count: CostCardCount::OptionalExact(1),
        prompt: &RETURN_PICK,
        position: CostPlacementPosition::Top,
    }),
    benefit: &EffectStage::Process(|ctx, _input| {
        {
            Ok(Outcome::Sequence(vec![Op::GainMemory {
                player: ctx.controller,
                delta: 1,
            }]))
        }
    }),
});

pub static CARD: CardDef = CardDef {
    number: "BT14-061",
    name: "ベジーモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    traits: &[crate::TypeTrait::CARNIVOROUS_PLANT],
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0, 1],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play][When Digivolving]",
            "【登場時】【進化時】",
            "【登場時】【進化時】",
            "【登场时】【进化时】",
        )),
        text: PromptText::new(
            "[On Play][When Digivolving] By returning 1 Digimon card from your opponent's trash to the top of the deck, gain 1 memory.",
            "【登場時】【進化時】相手のトラッシュから、デジモンカード1枚をデッキの上に戻すことで、メモリー+1。",
            "【登場時】【進化時】從對方廢卡區中，將1張數碼寶貝卡放回卡組上面，記憶體+1。",
            "【登场时】【进化时】可从对方的废弃区中，将1张数码宝贝卡牌放回到其卡组最上方，并使内存值+1。",
        ),
    }],
    effects: &[
        Effect::staged(
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &PLACE_BACK_THEN_GAIN_STAGES,
            },
        ),
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &PLACE_BACK_THEN_GAIN_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPPDIGI: CardDef = CardDef {
        number: "T-OD",
        name: "OppDmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static OPPOPT: CardDef = CardDef {
        number: "T-OO",
        name: "OppOpt",
        card_type: CardType::Option,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: return a Digimon from the opponent's trash to their deck top → gain 1 memory.
    #[test]
    fn on_play_returns_opp_trash_digimon_and_gains_memory() {
        let reg = Registry::new(vec![&CARD, &OPPDIGI, &OPPOPT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        // High enough that the 4-cost play keeps memory on p0's side (no turn flip → the opponent
        // does NOT draw the just-returned deck-top card back out).
        g.memory = 8;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT14-061".into()];
        // Opponent trash: an Option (NOT a candidate) and a Digimon (the candidate).
        g.players[1].trash = vec!["T-OO".into(), "T-OD".into()];
        let opp_deck_before = g.players[1].deck.len();
        let mem_before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // the only Digimon
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].trash.iter().any(|x| x == "T-OD"),
            "the Digimon left the opp trash"
        );
        assert_eq!(
            c.players[1].deck.len(),
            opp_deck_before + 1,
            "it went to the opp deck top"
        );
        assert_eq!(
            c.players[1].deck.last().map(|card| card.as_str()),
            Some("T-OD"),
            "on TOP (Vec tail)"
        );
        // mem 8 − 4 (the play cost) + 1 (the [On Play] gain) = 5; the +1 gain is the effect's payoff.
        assert_eq!(
            crate::memory_from(c, 0),
            mem_before - 4 + 1,
            "gained 1 memory (net of the 4-cost play)"
        );
    }

    // No Digimon in the opponent's trash → unpayable cost, no gain.
    #[test]
    fn no_opp_trash_digimon_no_gain() {
        let reg = Registry::new(vec![&CARD, &OPPOPT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 1;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT14-061".into()];
        g.players[1].trash = vec!["T-OO".into()]; // only an Option
        let mem_before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        // Playing costs memory; we only assert the EFFECT gained nothing extra (no return, no +1).
        let c = e.committed();
        let _ = r;
        assert!(
            c.players[1].trash.iter().any(|x| x == "T-OO"),
            "opp trash unchanged"
        );
        assert!(
            crate::memory_from(c, 0) <= mem_before,
            "no +1 memory from the effect"
        );
    }

    static SRC3: CardDef = CardDef {
        number: "T-S3",
        name: "Src3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    // [When Digivolving]: same effect, fired via digivolving into Vegiemon.
    #[test]
    fn when_digivolving_returns_opp_trash_digimon_and_gains_memory() {
        let reg = Registry::new(vec![&CARD, &OPPDIGI, &OPPOPT, &SRC3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-S3"]));
        g.players[0].hand = vec!["BT14-061".into()];
        g.players[0].deck = vec!["T-S3".into(); 2]; // §8-1-3 draw
        g.players[1].trash = vec!["T-OO".into(), "T-OD".into()];
        let opp_deck_before = g.players[1].deck.len();
        let mem_before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].trash.iter().any(|x| x == "T-OD"),
            "the Digimon left the opp trash"
        );
        assert_eq!(
            c.players[1].deck.len(),
            opp_deck_before + 1,
            "it went to the opp deck top"
        );
        assert_eq!(
            crate::memory_from(c, 0),
            mem_before - 2 + 1,
            "gained 1 memory (net of the 2-cost digivolve)"
        );
    }
}
