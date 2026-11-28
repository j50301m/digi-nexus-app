//! EX4-052 Fake Agumon Expert（ニセアグモン博士） — Purple Digimon, Lv.3, DP 2000, play cost 3, Rookie, [Dinosaur], Virus.
//! Digivolve: Purple Lv.2: Cost 0.
//! Effect: [Your Turn][Once Per Turn] When an opponent's Digimon is deleted, by trashing 1 card of
//!         the same level in your hand, ＜Draw 2＞. (Draw 2 cards from your deck.)
//! Inherited: (none)
//! Security: (none)
//! Q&A: Q3494 — "the same level" matches by level EXACTLY, INCLUDING Lv.- (a level-less card is
//!      "the same level" as a deleted level-less Digimon, e.g. trashing a Lv.- Calumon when a Lv.-
//!      Calumon is deleted). So the hand candidate's level (Option<u8>) must equal the deleted
//!      Digimon's level (None == None counts).
//!
//! - effect[0] `[Your Turn][OPT]` (`When::OnAnyDeletion`, `common::opponent_digimon_deleted_on_your_turn`
//!   scope): read the deleted Digimon's level, then the optional "by trashing 1 same-level hand card,
//!   draw 2" (labeled yes/no gate → pick → `Op::TrashFromHand` + `Op::Draw { 2 }`). Skipped if no
//!   same-level hand card. `[Once Per Turn]`.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex4_052::TRASH_GATE;
use crate::decision::prompt::catalog::ex4_052::TRASH_PICK;

static ON_OPPONENT_DELETED_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| opponent_digimon_deleted_on_your_turn(ctx),
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&TRASH_GATE),
        payment: CostPlan::One(CostPart::TrashHand {
            accept: |ctx, d| {
                ctx.event
                    .deletions()
                    .iter()
                    .filter(|m| m.owner != ctx.controller)
                    .filter_map(|m| m.facts.as_ref().filter(|f| f.is_digimon))
                    .any(|f| f.level() == d.printed_level())
            },
            count: CostCardCount::Exact(1),
            auto_single: false,
            prompt: &TRASH_PICK,
        }),
        benefit: &EffectStage::Process(|ctx, _input| {
            let p = ctx.controller;
            Ok(Outcome::Sequence(vec![Op::Draw { player: p, n: 2 }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "EX4-052",
    name: "ニセアグモン博士",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::DINOSAUR],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[Your Turn][Once Per Turn]",
            "【自分のターン】[ターンに1回]",
            "【我方回合】［每回合1次］",
            "【我方的回合】[每回合1次]",
        )),
        text: PromptText::new(
            "[Your Turn][Once Per Turn] When an opponent's Digimon is deleted, by trashing 1 card of the same level in your hand, ＜Draw 2＞. (Draw 2 cards from your deck.)",
            "【自分のターン】[ターンに1回]相手のデジモンが消滅したとき、自分の手札から、消滅したデジモンと同じLv.のカード1枚を破棄することで、≪2ドロー≫（自分のデッキからカードを2枚引く）。",
            "【我方回合】［每回合1次］對方的數碼寶貝消滅時，從我方手牌中，廢除1張與已消滅數碼寶貝相同Lv.的卡片，《2抽》（從我方的卡組中抽取2張卡片）。",
            "【我方的回合】[每回合1次]当对方的数码宝贝被消灭时，可从我方的手牌中，丢弃1张与被消灭的数码宝贝Lv.相同的卡牌，并《抽2张卡》（从我方的卡组上方抽取2张卡牌）。",
        ),
    }],
    effects: &[Effect::staged(
        When::OnAnyDeletion,
        StagedEffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            stages: &ON_OPPONENT_DELETED_STAGES,
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.4 opponent Digimon to delete.
    static OPP4: CardDef = CardDef {
        number: "T-OPP4",
        name: "Opp4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A Lv.4 hand card (same level as the deleted OPP4).
    static HAND4: CardDef = CardDef {
        number: "T-HAND4",
        name: "Hand4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A p0 [Main] option that deletes the opponent's iid 10.
    fn del_opp(ctx: &Ctx) -> RunResult {
        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
            iid: ctx.game.test_reference(10),
        }]))
    }
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Deleter",
        card_type: CardType::Option,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| del_opp(ctx),
        })],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Your Turn]: deleting an opponent's Lv.4 → trash a Lv.4 hand card and draw 2.
    #[test]
    fn opp_deletion_trashes_same_level_and_draws_two() {
        let reg = Registry::new(vec![&CARD, &OPP4, &HAND4, &FILL, &DELETER]);
        let mut g = Game::new();
        g.turn = 0; // your turn
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX4-052"]));
        g.players[0].hand = vec!["T-DEL".into(), "T-HAND4".into()];
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into(), "T-FILL".into()];
        g.players[1].battle.push(inst(10, &["T-OPP4"]));
        let mut e = Engine::new(g, &reg);
        // Use the deleter option to delete the opponent's Lv.4 Digimon.
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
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
            c.players[0].trash.iter().any(|x| x == "T-HAND4"),
            "the same-level hand card was trashed"
        );
        // Hand: started DEL + HAND4, used DEL, trashed HAND4, drew 2 → 2 cards.
        assert_eq!(c.players[0].hand.len(), 2);
    }
}
