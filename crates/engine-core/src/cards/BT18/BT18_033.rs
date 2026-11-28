//! BT18-033 Patamon（パタモン） — Digimon / Yellow / Lv.3 / DP 2000 / play 3 / digivolve Yellow 0 from Lv.2 /
//!   Rookie / Data / [Mammal].
//! [Effect] [Hand] [Main] If your breeding area is empty, by returning 1 Digimon card with the [Three
//!   Great Angels] trait from your trash to the bottom of the deck, play this Digimon card into the
//!   breeding area without paying the cost.
//! [Inherited] (none)
//! [Security] (none)
//! Q&A: Q2955 — the `[Hand]` icon lets the effect activate during the MAIN phase when this card is
//!   revealed from the hand and the effect processed (if the breeding area is empty).
//!
//! - effect[0] `[Hand][Main]` (`Action::ActivateHandMain`, BT17-026 idiom): §15-8-4 condition gates the
//!   action — breeding area empty AND ≥1 [Three Great Angels]-trait Digimon card in the controller's
//!   trash. On activation: §15-7 cost = return that trash card to the bottom of the deck
//!   (`Op::ReturnTrashToDeck { bottom: true }`), then play THIS card (the activating hand card) into
//!   the breeding area for free (`Op::PlayHandCardToBreeding`, which does NOT trigger `[On Play]`, Q6005).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt18_033::COST_PICK;
use crate::decision::prompt::catalog::bt18_033::HAND_MAIN_GATE;

/// "a Digimon card with the [Three Great Angels] trait" (read on a trash card def).
fn three_great_angels_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && crate::card_query::catalog::bt18_033::TRAIT_EXACT_1.matches(&d)
}

/// The controller's trash indices holding a [Three Great Angels]-trait Digimon card.
fn cost_candidates(ctx: &Ctx) -> Vec<usize> {
    ctx.game
        .trash(ctx.controller)
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(three_great_angels_digimon))
        .map(|(i, _)| i)
        .collect()
}

/// §15-8-4 gate: breeding empty AND a payable [Three Great Angels] Digimon in trash.
fn can_activate(ctx: &Ctx) -> bool {
    ctx.game.breeding(ctx.controller).next().is_none() && !cost_candidates(ctx).is_empty()
}

static HAND_MAIN_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        ctx.game.breeding(ctx.controller).next().is_none() && ctx.activating_hand_idx().is_some()
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&HAND_MAIN_GATE),
        payment: CostPlan::One(CostPart::ReturnTrashToDeck {
            auto_all: false,
            opponent: false,
            accept: three_great_angels_digimon,
            count: CostCardCount::Exact(1),
            prompt: &COST_PICK,
            position: CostPlacementPosition::Bottom,
        }),
        benefit: &EffectStage::Process(|ctx, _input| {
            let p = ctx.controller;
            let Some(hand_index) = ctx.activating_hand_idx() else {
                return Ok(Outcome::Nothing);
            };
            {
                Ok(Outcome::Sequence(vec![Op::PlayHandCardToBreeding {
                    player: p,
                    hand_index,
                    payment: Payment::WithoutPaying,
                }]))
            }
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT18-033",
    name: "パタモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::MAMMAL],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[Hand] [Main]",
            "[手札]【メイン】",
            "［手牌］【主要】",
            "[手牌]【主要】",
        )),
        text: PromptText::new(
            "[Hand] [Main] If your breeding area is empty, by returning 1 Digimon card with the [Three Great Angels] trait from your trash to the bottom of the deck, play this Digimon card into the breeding area without paying the cost.",
            "[手札]【メイン】自分の育成エリアが空いているなら、自分のトラッシュから、特徴に「三大天使」を持つデジモンカード1枚をデッキの下に戻すことで、このデジモンカードを育成エリアにコストを支払わずに登場させる。",
            "［手牌］【主要】若我方育成區有空位，從我方廢卡區中，將1張擁有「三大天使」特徵的數碼寶貝卡放回卡組下面，這張數碼寶貝卡不需耗費消耗值即可在育成區登場。",
            "[手牌]【主要】若我方的养成区在空闲中，则可从我方的废弃区中，将1张拥有“三大天使”特征的数码宝贝卡牌放回到卡组最下方，并不支付费用将此数码宝贝卡牌登场到养成区中。",
        ),
    }],
    effects: &[Effect::staged_option_use(StagedProgram {
        turn: TurnScope::Unmarked,
        uses_per_turn: 0,
        condition: Some(EffectCondition::AtActivation(can_activate)),
        stages: &HAND_MAIN_STAGES,
    })],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static TGA: CardDef = CardDef {
        number: "T-TGA",
        name: "セラフィモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(6),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(13),
        traits: &[crate::TypeTrait::THREE_GREAT_ANGELS],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static OCCUPANT: CardDef = CardDef {
        number: "T-OCC",
        name: "Eggmon",
        card_type: CardType::DigiEgg,
        colors: &[Color::Yellow],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Hand][Main]: breeding empty + a [Three Great Angels] Digimon in trash → return it to the deck
    // bottom and play Patamon into breeding for free.
    #[test]
    fn hand_main_plays_self_to_breeding() {
        let reg = Registry::new(vec![&CARD, &TGA, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT18-033".into()];
        g.players[0].trash = vec!["T-TGA".into()]; // the [Three Great Angels] cost card
        let before_mem = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateHandMain {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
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
                .breeding
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT18-033")),
            "Patamon was played into the breeding area"
        );
        // The cost card left the trash and went to the deck bottom (deck index 0).
        assert!(
            !c.players[0].trash.iter().any(|x| x == "T-TGA"),
            "the cost card left the trash"
        );
        assert_eq!(
            c.players[0].deck.first().map(|x| x.as_str()),
            Some("T-TGA"),
            "cost card to deck bottom"
        );
        assert_eq!(c.memory, before_mem, "the play into breeding is free");
    }

    // [Hand][Main] not legal when the breeding area is occupied.
    #[test]
    fn not_legal_with_occupied_breeding() {
        let reg = Registry::new(vec![&CARD, &TGA, &OCCUPANT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT18-033".into()];
        g.players[0].trash = vec!["T-TGA".into()];
        g.players[0].breeding.push(inst(9, &["T-OCC"])); // breeding occupied
        let legal = engine_core_legal_has_hand_main(&g, &reg);
        assert!(!legal, "no [Hand][Main] offer when breeding is occupied");
    }

    // [Hand][Main] not legal without a [Three Great Angels] Digimon in trash.
    #[test]
    fn not_legal_without_cost_card() {
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT18-033".into()];
        g.players[0].trash = vec!["T-PLN".into()]; // not [Three Great Angels]
        let legal = engine_core_legal_has_hand_main(&g, &reg);
        assert!(!legal, "no [Hand][Main] offer without a payable cost card");
    }

    /// Helper: is there a legal `ActivateHandMain` for Patamon (hand idx 0)?
    fn engine_core_legal_has_hand_main(g: &Game, reg: &Registry) -> bool {
        crate::legal_actions(g, reg)
            .expect("board query settles")
            .iter()
            .any(|a| {
                matches!(
                    a,
                    Action::ActivateHandMain {
                        player: 0,
                        hand_idx: 0
                    }
                )
            })
    }

    // §15-7-4: declining the gate returns nothing and plays nothing into the breeding area.
    #[test]
    fn declining_the_hand_main_gate_pays_nothing() {
        let reg = Registry::new(vec![&CARD, &TGA, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT18-033".into()];
        g.players[0].trash = vec!["T-TGA".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateHandMain {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-TGA"),
            "the cost card stayed in the trash"
        );
        assert!(
            c.players[0].breeding.is_empty(),
            "nothing was played into the breeding area"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "BT18-033"),
            "the card stayed in hand"
        );
    }
}
