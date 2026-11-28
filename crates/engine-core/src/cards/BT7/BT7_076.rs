//! BT7-076 Orochimon（オロチモン） — Purple Digimon, Lv.5, DP 8000, play cost 8, Ultimate, [Dark Dragon], Virus.
//! Digivolve: Purple Lv.4: Cost 3.
//! Effect: When you trash this card in your hand using one of your effects, ＜Draw 1＞. (Draw 1 card
//!         from your deck.)
//! Inherited: [When Attacking][Once Per Turn] You may trash 1 card in your hand to gain 1 memory.
//! Security: (none)
//!
//! - effect[0] (A1 self-in-hand, BT6-078 idiom): a SELF reactor on `When::HandTrashedByEffect` with
//!   `ActiveAt::Hand` — when one of the controller's effects trashes THIS card from the hand, ＜Draw
//!   1＞ (unconditional, no gate). The just-trashed copy doesn't need to be re-found; the draw is the
//!   whole effect (`Op::Draw`).
//! - effect[1] inherited `[When Attacking][Once Per Turn]` (`ActiveAt::Inherited`): a you-may "trash 1
//!   card in your hand" cost → gain 1 memory. A labeled yes/no gate (only when the hand has a card to
//!   pay with), then the player picks WHICH hand card to trash, then `Op::GainMemory`. `[Once Per
//!   Turn]` via `once_per_turn: true`.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt7_076::TRASH_GATE;
use crate::decision::prompt::catalog::bt7_076::TRASH_PICK;

/// A1: when one of the controller's effects trashes THIS card from the hand, ＜Draw 1＞.
fn self_trashed_draw_one(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

/// Inherited `[When Attacking][Once Per Turn]`: trash 1 hand card → gain 1 memory.
const WHEN_ATTACKING_TRASH_FOR_MEMORY_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.game.own_hand().is_empty() {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&TRASH_GATE),
        payment: CostPlan::One(CostPart::TrashHand {
            accept: |_, _| true,
            count: CostCardCount::Exact(1),
            auto_single: false,
            prompt: &TRASH_PICK,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            let p = ctx.controller;

            Ok(Outcome::Sequence(vec![Op::GainMemory {
                player: p,
                delta: 1,
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT7-076",
    name: "オロチモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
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
    traits: &[crate::TypeTrait::DARK_DRAGON],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking][Once Per Turn]",
                "【アタック時】［ターンに1回］",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking][Once Per Turn] You may trash 1 card in your hand to gain 1 memory.",
                "【アタック時】［ターンに1回］自分の手札を1枚破棄することで、メモリーを+1する。",
                "【攻擊時】［每回合1次］廢除我方手牌1張，記憶體+1。",
                "【攻击时】[每回合1次]可丢弃我方的1张手牌，并使内存值+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-r0",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "When you trash this card in your hand using one of your effects, ＜Draw 1＞. (Draw 1 card from your deck.)",
                "自分の効果でこのカードが手札から破棄されたとき、≪1ドロー≫（自分のデッキからカードを1枚引く）。",
                "因我方的效果而使這張卡片從手牌中被廢除時，《1抽》（從我方的卡組中抽取1張卡片）。",
                "当此卡牌因我方的效果从手牌中被丢弃时，《抽1张卡》（从我方的卡组上方抽取1张卡牌）。",
            ),
        },
    ],
    effects: &[
        Effect::hand(
            HandTiming::TrashedByEffect,
            EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| self_trashed_draw_one(ctx),
            },
        ),
        Effect::staged(
            When::WhenAttacking,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                stages: &WHEN_ATTACKING_TRASH_FOR_MEMORY_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Main] Digimon whose effect trashes hand card index 0 — drives the A1 reactor.
    static TRASHER: CardDef = CardDef {
        number: "T-TRSH",
        name: "Trashmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::TrashFromHand {
                            player: ctx.controller,
                            indices: vec![0],
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // A carrier that has Orochimon as a digivolution card (so the inherited box is live).
    static CARRIER: CardDef = CardDef {
        number: "T-CARR",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn main_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 3;
        g.next_iid = 50;
        g
    }

    // A1: a friendly effect trashes Orochimon from hand → ＜Draw 1＞ (the deck top enters the hand).
    #[test]
    fn self_trash_draws_one() {
        let reg = Registry::new(vec![&CARD, &TRASHER, &FILLER]);
        let mut g = main_game();
        g.players[0].battle.push(on_field(1, &["T-TRSH"]));
        g.players[0].hand = vec!["BT7-076".into()];
        g.players[0].deck = vec!["T-FILL".into()]; // the card ＜Draw 1＞ will take
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"BT7-076".to_string()),
            "Orochimon was trashed"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-FILL".to_string()),
            "drew the deck top"
        );
        assert!(c.players[0].deck.is_empty(), "deck drawn down");
    }

    // Inherited [When Attacking]: trash 1 hand card → gain 1 memory. Drive via a real attack on the
    // player, with Orochimon as a digivolution card under the attacker.
    #[test]
    fn inherited_when_attacking_trashes_for_memory() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &FILLER]);
        let mut g = main_game();
        g.players[0]
            .battle
            .push(on_field(1, &["BT7-076", "T-CARR"])); // attacker; Orochimon inherited
        g.players[0].hand = vec!["T-FILL".into()]; // a card to pay the cost
        g.players[1].security = vec!["T-FILL".into()]; // a security card so the attack resolves
        let mem_before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut answered_gate = false;
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            if crate::card_test_choices::has_offered_selection(&e) && (!answered_gate) {
                answered_gate = true;
            }
            r = match kind {
                DecisionKind::YesNo if !answered_gate => {
                    answered_gate = true;
                    e.answer_choice(Answer::Bool(true)) // pay the trash cost
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-FILL".to_string()),
            "hand card trashed as the cost"
        );
        assert_eq!(
            crate::memory_from(c, 0),
            mem_before + 1,
            "gained 1 memory from the inherited effect"
        );
    }
}
