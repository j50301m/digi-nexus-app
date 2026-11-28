//! BT18-058 Kotemon（コテモン） — Digimon / Black / Lv.3 / DP 1000 / play cost 3 / Rookie / Data / [Reptile].
//! Digivolve: Black Lv.2: Cost 0.
//! [Effect] [On Play] By trashing 1 card with [Knightmon] in its text in your hand, ＜Draw 2＞.
//! [Inherited] [All Turns] This Digimon gets +1000 DP.
//! [Security] (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt18_058::TRASH_GATE;
use crate::decision::prompt::catalog::bt18_058::TRASH_PICK;

const ON_PLAY_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&TRASH_GATE),
    payment: CostPlan::One(CostPart::TrashHand {
        accept: |_, d| crate::card_query::catalog::bt18_058::TEXT_KNIGHTMON.matches(&d),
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
    number: "BT18-058",
    name: "コテモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::REPTILE],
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
            "[On Play] By trashing 1 card with [Knightmon] in its text in your hand, ＜Draw 2＞.",
            "【登場時】自分の手札から、「ナイトモン」の記述があるカード1枚を破棄することで、≪2ドロー≫。",
            "【登場時】從我方手牌中，廢除1張有記載「騎士獸」的卡片，《2抽》。",
            "【登场时】可从我方的手牌中，丢弃1张记述有“骑士兽”的卡牌，并《抽2张卡》。",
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
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Dp(1000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A card whose NAME contains [Knightmon] (a valid cost card).
    static KNIGHTMON: CardDef = CardDef {
        number: "T-KNT",
        name: "ナイトモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: trash a [Knightmon]-name card → draw 2.
    #[test]
    fn on_play_trashes_knightmon_text_draws_two() {
        let reg = Registry::new(vec![&CARD, &KNIGHTMON, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT18-058".into(), "T-KNT".into()];
        g.players[0].deck = vec!["T-PLN".into(), "T-PLN".into(), "T-PLN".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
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
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-KNT"),
            "the [Knightmon] cost card was trashed"
        );
        // Kotemon left the hand (played) + Knightmon trashed; the draw 2 replaced them.
        assert!(
            c.players[0].hand.iter().filter(|x| *x == "T-PLN").count() == 2,
            "drew 2 cards"
        );
    }

    // [On Play]: no [Knightmon]-text card in hand → the cost is unpayable → no draw.
    #[test]
    fn on_play_no_cost_card_no_draw() {
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT18-058".into(), "T-PLN".into()];
        g.players[0].deck = vec!["T-PLN".into(); 4];
        let deck_before = g.players[0].deck.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert_eq!(
            c.players[0].deck.len(),
            deck_before,
            "no draw (cost unpayable — no [Knightmon]-text card)"
        );
    }

    // Inherited [All Turns] +1000 DP.
    #[test]
    fn inherited_grants_plus_1000() {
        let reg = Registry::new(vec![&CARD, &KNIGHTMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.next_iid = 30;
        // Knightmon (7000) with Kotemon under it → +1000 → 8000.
        g.players[0].battle.push(inst(1, &["BT18-058", "T-KNT"]));
        assert_eq!(crate::effective_dp(&g, &reg, 1), 8000, "inherited +1000 DP");
    }
}
