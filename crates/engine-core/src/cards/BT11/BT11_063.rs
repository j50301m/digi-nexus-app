//! BT11-063 Geremon（ゲレモン） — Black Digimon, Lv.4, DP 2000, play cost 3, Champion, [Mollusk], Virus.
//! Digivolve: Black Lv.3: Cost 2.
//! (Rule) Name: also treated as [Numemon].
//! Effect: [On Play] By trashing 1 card with [Numemon], [Sukamon], [Nanimon], or [Etemon] in its name
//!           in your hand, ＜Draw 2＞. (Draw 2 cards from your deck.)
//! Inherited: (none)
//! Security: (none)
//!
//! - `also_named` (§A7): the (Rule) name-alias — always also [Numemon] (Q2097), so a card looking for
//!   "[Numemon] in its name" matches Geremon.
//! - effect[0] `[On Play]`: the §15-7 cost is "by trashing 1 [Numemon]/[Sukamon]/[Nanimon]/[Etemon]-name
//!   card in your hand" (name-CONTAINS, alias-aware — Q2097 confirms "in its name" matching, NOT exact).
//!   Optional By condition: after accepting, pick exactly 1 matching hand card → actual trash → ＜Draw 2＞. If no matching
//!   card is in hand the cost is unpayable (§15-7-2) → the whole effect does nothing (no draw). The
//!   trashed card is itself a candidate of the gated set (it leaves the hand as the cost). NOTE Geremon
//!   itself is on the field (just played), NOT in hand, so it can't pay for itself.

use crate::card_query::catalog::bt11_063 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt11_063::TRASH_GATE;

use crate::decision::prompt::catalog::bt11_063::TRASH_PICK;

/// "[Numemon], [Sukamon], [Nanimon], or [Etemon] in its name" (name-CONTAINS, alias-aware).
fn cost_card(d: LiveCard<'_>) -> bool {
    query::NAME_CONTAINS_NUMEMON.matches(&d)
        || query::NAME_CONTAINS_SUKAMON.matches(&d)
        || query::NAME_CONTAINS_NANIMON.matches(&d)
        || query::NAME_CONTAINS_ETEMON.matches(&d)
}

const ON_PLAY_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&TRASH_GATE),
    payment: CostPlan::One(CostPart::TrashHand {
        accept: |_, d| cost_card(d),
        count: CostCardCount::Exact(1),
        auto_single: false,
        prompt: &TRASH_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        let p = ctx.controller;
        Ok(Outcome::Sequence(vec![Op::Draw { player: p, n: 2 }]))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "BT11-063",
    name: "ゲレモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    also_named: &["ヌメモン"],
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::MOLLUSK],
    effect_texts: &[EffectText {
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
            "[On Play] By trashing 1 card with [Numemon], [Sukamon], [Nanimon], or [Etemon] in its name in your hand, ＜Draw 2＞. (Draw 2 cards from your deck.)",
            "【登場時】自分の手札から、名称に「ヌメモン」か「スカモン」か「ナニモン」か「エテモン」を含むカード1枚を破棄することで、≪2ドロー≫（自分のデッキからカードを2枚引く）。",
            "【登場時】從我方手牌中，廢除1張名稱包含「鼻涕獸」或「大便獸」或「亞伯獸」或「悟空獸」的卡片，《2抽》（從我方的卡組中抽取2張卡片）。",
            "【登场时】可从我方的手牌中，丢弃1张名称中包含“鼻涕兽”或“大便兽”或“什么兽”或“猿猴兽”的卡牌，并《抽2张卡》（从我方的卡组上方抽取2张卡牌）。",
        ),
    }],
    effects: &[Effect::staged(
        When::OnPlay,
        StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            stages: &ON_PLAY_STAGES,
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static NUME: CardDef = CardDef {
        number: "T-NUME",
        name: "ヌメモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static ETE: CardDef = CardDef {
        number: "T-ETE",
        name: "エテモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static OTHER: CardDef = CardDef {
        number: "T-OTH",
        name: "Othermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn rule_alias_numemon() {
        assert!(test_name_is(&CARD, "ヌメモン"), "(Rule) also [Numemon]");
        assert!(test_name_contains(&CARD, "ヌメモン"));
    }

    // [On Play]: a [Numemon]/[Etemon] in hand → trash one, draw 2.
    #[test]
    fn on_play_trash_one_named_draws_two() {
        let reg = Registry::new(vec![&CARD, &NUME, &ETE, &OTHER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 20;
        // Geremon played onto the field (iid auto). Hand has one Etemon (cost) + an unrelated card.
        g.players[0].battle.push(inst(1, &["BT11-063"]));
        g.players[0].hand = vec!["T-ETE".into(), "T-OTH".into()];
        // Deck top = tail (`Op::Draw` pops the tail). Put the two Numemon on top so ＜Draw 2＞ draws them.
        g.players[0].deck = vec!["T-OTH".into(), "T-NUME".into(), "T-NUME".into()];
        // Drive the [On Play] directly (simulate enter) via a fresh play action would be heavier; use
        // a digivolve-free Activate is not possible for [On Play]. Instead drive the run via Engine by
        // re-entering: emulate by playing a copy from hand.
        g.players[0].hand.insert(0, "BT11-063".into());
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                // Pick the Etemon (the only [Etemon]-name candidate) to trash.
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
            c.players[0].trash.iter().any(|x| x == "T-ETE"),
            "Etemon trashed as the cost"
        );
        // Drew 2: hand had T-OTH (1 left after playing Geremon) + 2 drawn = 3, minus none trashed from it.
        assert!(
            c.players[0].hand.iter().filter(|x| *x == "T-NUME").count() == 2,
            "drew 2 Numemon"
        );
    }

    // [On Play]: no matching hand card → cost unpayable → no draw.
    #[test]
    fn on_play_no_named_card_no_draw() {
        let reg = Registry::new(vec![&CARD, &OTHER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].hand = vec!["BT11-063".into(), "T-OTH".into()];
        g.players[0].deck = vec!["T-OTH".into(), "T-OTH".into(), "T-OTH".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        assert_eq!(r, StepResult::Idle, "no named card → no pick, no draw");
        let c = e.committed();
        // Only the §-no draw: hand started 2, played Geremon (−1) → 1 left, no draw.
        assert_eq!(c.players[0].hand.len(), 1, "no draw happened");
    }

    #[test]
    fn declining_named_trash_keeps_hand_and_deck() {
        let reg = Registry::new(vec![&CARD, &ETE, &OTHER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.players[0].hand = vec!["BT11-063".into(), "T-ETE".into()];
        g.players[0].deck = vec!["T-OTH".into(); 3];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert!(matches!(
            e.decision().unwrap().kind,
            DecisionKind::Optional { .. }
        ));
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle);
        assert_eq!(e.committed().players[0].hand, vec!["T-ETE"]);
        assert_eq!(e.committed().players[0].deck.len(), 3);
        assert!(e.committed().players[0].trash.is_empty());
        assert_eq!(e.committed().memory, 2);
    }
}
