//! BT15-007 Biyomon（ピヨモン） — Digimon / Red / Lv.3 / DP 1000 / play 3 / digivolve Red 0 from Lv.2 /
//!   Rookie / Vaccine / [Bird].
//! Effect: [Start of Your Main Phase] By trashing 1 Digimon card with [Avian], [Bird], [Beast],
//!   [Animal] or [Sovereign], other than [Sea Animal], in one of its traits in your hand, reveal the
//!   top 4 cards of your deck. Add 1 red card among them to the hand. Return the rest to the bottom of
//!   the deck.
//! Inherited: [Your Turn][Once Per Turn] When a card is removed from your opponent's security stack,
//!   gain 1 memory.
//! Security: (none)
//!
//! - the trait filter is BT15-001 Yokomon's 「特徴に「鳥」/「獣」を含む」 read, restricted to Digimon
//!   cards.
//!
//! References: §15-7.

use crate::card_query::catalog::bt15_007 as query;
use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt15_007::GROUP_RED_CARD;

use crate::decision::prompt::catalog::bt15_007::ADD_RED_PICK;
use crate::decision::prompt::catalog::bt15_007::TRASH_GATE;
use crate::decision::prompt::catalog::bt15_007::TRASH_PICK;

/// 「特徴に「鳥」/「獣」を含む」デジモンカード — Q3377: 「鳥」 covers 鳥型/ヒナ鳥型/巨鳥型/鳥竜型…,
/// 「獣」 covers 獣型/獣人型/海獣型/聖獣型/四聖獣…
fn qualifies(d: &impl CardTraits) -> bool {
    d.is_digimon_card()
        && (d.matches_trait(&query::TRAIT_CONTAINS_AVIAN_BIRD)
            || d.matches_trait(&query::TRAIT_CONTAINS_BEAST_ANIMAL_SOVEREIGN))
}

const START_OF_MAIN_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&TRASH_GATE),
    payment: CostPlan::One(CostPart::TrashHand {
        accept: |_, d| qualifies(&d),
        count: CostCardCount::Exact(1),
        auto_single: false,
        prompt: &TRASH_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        let p = ctx.controller;

        // §15-7-2: reveal the top 4 and add 1 RED card only once the cost was actually paid.
        Ok(Outcome::reveal(
            p,
            4,
            RevealRemainder::DeckBottom,
            move |ctx, batch| {
                let reveal = ctx.revealed(&batch);
                let red_offsets: Vec<DeckOffset> =
                    revealed_offsets_where(&reveal, |d| d.has_color(Color::Red));
                let to_hand_offsets = if red_offsets.is_empty() {
                    Vec::new()
                } else {
                    ctx.pick_grouped_from_revealed_prompt(
                        &reveal,
                        vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_RED_CARD.clone()),
                            eligible: red_offsets,
                            min: 1,
                            max: 1,
                        }],
                        &ADD_RED_PICK,
                    )?
                };
                Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                    batch,
                    routes: vec![RevealRoute::Hand(to_hand_offsets)],
                    rest: RevealRemainder::DeckBottom,
                }]))
            },
        ))
    }),
});

/// inherited `[Your Turn][Once Per Turn]`: a card left the OPPONENT's security stack on your turn →
/// gain 1 memory.
fn inherited_opp_security_removed(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Event::SecurityRemoved { ref players, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !players.contains(&(1 - ctx.controller)) {
        return Ok(Outcome::Nothing); // "your OPPONENT's security stack"
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT15-007",
    name: "ピヨモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::BIRD],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Your Turn] [Once Per Turn]",
                "【自分のターン】［ターンに1回］",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn] [Once Per Turn] When a card is removed from your opponent's security stack, gain 1 memory.",
                "【自分のターン】［ターンに1回］相手のセキュリティが減ったとき、メモリー+1。",
                "【我方回合】［每回合1次］對方安全區卡片減少時，記憶體+1。",
                "【我方的回合】[每回合1次]当对方的安防卡牌减少时，内存值+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Main Phase]",
                "【自分のメインフェイズ開始時】",
                "【我方主要階段開始時】",
                "【我方的主要阶段开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] By trashing 1 Digimon card with [Avian], [Bird], [Beast], [Animal] or [Sovereign], other than [Sea Animal], in one of its traits in your hand, reveal the top 4 cards of your deck. Add 1 red card among them to the hand. Return the rest to the bottom of the deck.",
                "【自分のメインフェイズ開始時】自分の手札から、特徴に「鳥」/「獣」を含むデジモンカード1枚を破棄することで、自分のデッキの上から4枚オープンする。その中の赤のカード1枚を手札に加える。残りはデッキの下に戻す。",
                "【我方主要階段開始時】從我方手牌中，廢除1張含有「鳥」/「獸」特徵的數碼寶貝卡，並從我方卡組最上面翻開4張卡片。將其中1張紅色卡片加入手牌。其餘卡片放回卡組下面。",
                "【我方的主要阶段开始时】可从我方的手牌中，丢弃1张特征中包含“鸟”/“兽”的数码宝贝卡牌，并翻开我方卡组最上方的4张卡牌。将其中的1张红色卡牌加入手牌。剩余的卡牌放回到卡组最下方。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::StartOf(Phase::Main),
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &START_OF_MAIN_STAGES,
            },
        ),
        Effect::new(
            When::WhenSecurityRemoved,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_opp_security_removed(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static AVIAN_HAND: CardDef = CardDef {
        number: "T-AVI",
        name: "Avianmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::AVIAN],
        ..CardDef::EMPTY
    };
    static SEA: CardDef = CardDef {
        number: "T-SEA",
        name: "Seamon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::AQUATIC], // no trait contains 「鳥」 or 「獣」
        ..CardDef::EMPTY
    };
    static RED_CARD: CardDef = CardDef {
        number: "T-RED",
        name: "Redmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static BLUE_CARD: CardDef = CardDef {
        number: "T-BLUE",
        name: "Bluemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Start of Your Main Phase]: trash an [Avian] hand card → reveal 4, add the red card, rest to
    // the deck bottom.
    #[test]
    fn start_main_trashes_and_adds_red() {
        let reg = Registry::new(vec![&CARD, &AVIAN_HAND, &RED_CARD, &BLUE_CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding; // one AdvancePhase → Main (skip Draw so it can't eat the deck top)
        g.turn_count = 3;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT15-007"]));
        g.players[0].hand = vec!["T-AVI".into()];
        // deck top 4 (tail = top): RED(o0), BLUE(o1), BLUE(o2), BLUE(o3).
        g.players[0].deck = vec![
            "T-BLUE".into(),
            "T-BLUE".into(),
            "T-BLUE".into(),
            "T-RED".into(),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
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
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } | DecisionKind::ChooseGrouped { .. } => {
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-RED"),
            "red card added"
        );
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-AVI"),
            "trash-cost card left the hand"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-AVI"),
            "cost card trashed"
        );
        assert!(
            c.players[0].deck.iter().any(|x| x == "T-BLUE"),
            "non-red revealed cards to deck bottom"
        );
    }

    // Can't pay (the only hand card has no 「鳥」/「獣」 trait) → the box does nothing.
    #[test]
    fn cannot_pay_skips() {
        let reg = Registry::new(vec![&CARD, &SEA, &RED_CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Unsuspend;
        g.turn_count = 3;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT15-007"]));
        g.players[0].hand = vec!["T-SEA".into()];
        g.players[0].deck = vec!["T-RED".into(); 4];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| &d.kind)
            {
                let order = constraints
                    .complete_order(selected, selected)
                    .expect("valid default order");
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }

            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-SEA"),
            "no 「鳥」/「獣」 in its traits ⇒ not trashable"
        );
    }

    // Inherited [Your Turn][OPT]: a card removed from the OPPONENT's security stack on your turn →
    // gain 1 memory. Drive it via your own attack consuming opponent security.
    #[test]
    fn inherited_gains_memory_on_opp_security_removed() {
        let reg = Registry::new(vec![&CARD, &HOST, &BLUE_CARD]);
        let mut g = Game::new();
        g.turn = 0; // your turn
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 30;
        // Biyomon buried under a HOST top — the inherited box is live; the HOST attacks the player,
        // checking (removing) an opponent security card.
        g.players[0].battle.push(inst(1, &["BT15-007", "T-HOST"]));
        g.players[1].security = vec!["T-BLUE".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| &d.kind)
            {
                let order = constraints
                    .complete_order(selected, selected)
                    .expect("valid default order");
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }

            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert!(
            crate::memory_from(e.committed(), 0) >= 1,
            "gained 1 memory on opp security removal"
        );
    }
}
