//! BT15-006 DemiMeramon（プチメラモン） — Digimon (Digi-Egg) / Purple / Lv.2 / In-Training / [Flame].
//! Effect: (none)
//! Inherited: [On Deletion] By trashing 1 level 5 or higher Digimon card in your hand, ＜Draw 2＞.
//! Security: (none)
//!
//! - Inherited `[On Deletion]` (`ActiveAt::Inherited`, BT13-006 hand-trash-cost idiom): fires when
//!   the Digimon this card sits UNDER is deleted; deleted as a battle-area TOP it does NOT fire.
//! - §15-7 optional cost = trash 1 LEVEL 5+ DIGIMON card in your hand. The cost is RESTRICTED, so the
//!   candidate set is the controller's hand cards that are `CardType::Digimon` with printed level ≥ 5:
//!     1. unpayable (no such card) → not offered (the box does nothing);
//!     2. labeled yes/no gate (may decline — paying is optional);
//!     3. labeled pick over the filtered candidates, trash it (`Op::TrashFromHand`), then ＜Draw 2＞
//!        (`Op::Draw { n: 2 }`, the §15-7-2 benefit).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt15_006::COST_GATE;
use crate::decision::prompt::catalog::bt15_006::COST_PICK;

/// "a level 5 or higher Digimon card".
fn level5_plus_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon && d.printed_level().matches(|l| l >= 5)
}

static INHERITED_ON_DELETION_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&COST_GATE),
    payment: CostPlan::One(CostPart::TrashHand {
        accept: |_, d| level5_plus_digimon(d),
        count: CostCardCount::Exact(1),
        auto_single: false,
        prompt: &COST_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        let p = ctx.controller;
        Ok(Outcome::Sequence(vec![Op::Draw { player: p, n: 2 }]))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "BT15-006",
    name: "プチメラモン",
    card_type: CardType::DigiEgg,
    colors: &[Color::Purple],
    form: Form::InTraining,
    level: CardNumber::new(2),
    traits: &[crate::TypeTrait::FLAME],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[On Deletion]",
            "【消滅時】",
            "【消滅時】",
            "【消灭时】",
        )),
        text: PromptText::new(
            "[On Deletion] By trashing 1 level 5 or higher Digimon card in your hand, ＜Draw 2＞.",
            "【消滅時】自分の手札からLv.5以上のデジモンカード1枚を破棄することで、≪2ドロー≫。",
            "【消滅時】從我方手牌中廢除1張Lv.5以上的數碼寶貝卡，《2抽》。",
            "【消灭时】可从我方的手牌中，丢弃1张Lv.5或更高等级的数码宝贝卡牌，并《抽2张卡》。",
        ),
    }],
    effects: &[Effect::staged(
        When::OnDeletion,
        StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: None,
            stages: &INHERITED_ON_DELETION_STAGES,
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Atkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A level-5 Digimon card → a valid cost candidate.
    static LV5: CardDef = CardDef {
        number: "T-LV5",
        name: "Lv5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // A level-4 Digimon → below the threshold, never a candidate.
    static LV4: CardDef = CardDef {
        number: "T-LV4",
        name: "Lv4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A level-6 OPTION card → right level but not a "Digimon card".
    static OPT6: CardDef = CardDef {
        number: "T-OPT6",
        name: "Opt6",
        card_type: CardType::Option,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &HOST, &ATTACKER, &LV5, &LV4, &OPT6])
    }

    /// p1's 5000 attacker deletes p0's host carrying DemiMeramon as a digivolution card.
    fn deletion_game(hand: &[&str]) -> Game {
        let mut g = Game::new();
        g.turn = 1; // p1's turn — p1 attacks
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 10;
        g.players[0]
            .battle
            .push(stack_of(1, &["BT15-006", "T-HOST"], true));
        g.players[0].hand = hand.iter().map(|c| c.to_string()).map(Into::into).collect();
        g.players[0].deck = vec!["T-HOST".into(), "T-HOST".into()]; // 2 cards to draw
        g.players[1].battle.push(stack_of(2, &["T-ATK"], false));
        g
    }

    #[test]
    fn deletion_trashes_lv5_and_draws_two() {
        // Hand: a Lv.5 Digimon (valid cost), a Lv.4 Digimon and a Lv.6 Option (both invalid).
        let reg = registry();
        let g = deletion_game(&["T-LV4", "T-LV5", "T-OPT6"]);
        let before_hand = 3usize;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Digimon(1),
        });
        // The same offer contains both the action and its concrete cost selection.
        assert_eq!(r, StepResult::AwaitDecision);
        assert_eq!(
            e.decision().and_then(|d| d
                .prompt
                .processing_label
                .as_ref()
                .or(d.prompt.label.as_ref())
                .cloned()),
            Some(COST_GATE.text().clone())
        );
        assert_eq!(
            e.decision().and_then(|d| d.prompt.label.clone()),
            Some(COST_PICK.text().clone())
        );
        // Only the Lv.5 is offered (single candidate).
        r = e.answer_choice(Answer::Indices(vec![0]));
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "host deleted"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-LV5"),
            "Lv.5 was trashed as the cost"
        );
        // Drew 2: started with 3 hand, trashed 1 (→2), drew 2 (→4).
        assert_eq!(
            c.players[0].hand.len(),
            before_hand - 1 + 2,
            "trashed 1, drew 2"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-LV4"),
            "Lv.4 stayed in hand"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-OPT6"),
            "Lv.6 Option stayed in hand"
        );
    }

    #[test]
    fn no_lv5_candidate_asks_nothing() {
        // Hand has only sub-threshold / non-Digimon cards → cost unpayable → no gate, no draw.
        let reg = registry();
        let g = deletion_game(&["T-LV4", "T-OPT6"]);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 2,
                target: crate::AttackTargetData::Digimon(1),
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "host deleted"
        );
        assert_eq!(
            c.players[0].hand.len(),
            2,
            "hand untouched (no payable cost)"
        );
    }

    #[test]
    fn may_decline_the_cost() {
        let reg = registry();
        let g = deletion_game(&["T-LV5"]);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 2,
                target: crate::AttackTargetData::Digimon(1),
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle); // decline the gate
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-LV5"),
            "Lv.5 stayed (declined)"
        );
        assert_eq!(c.players[0].hand.len(), 1, "no draw — cost not paid");
    }

    #[test]
    fn does_not_fire_when_deleted_as_the_top_card() {
        // `ActiveAt::Inherited`: DemiMeramon deleted as a battle-area TOP does NOT fire the box.
        let reg = registry();
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 10;
        g.players[0].battle.push(stack_of(1, &["BT15-006"], true)); // the egg IS the top
        g.players[0].hand = vec!["T-LV5".into()];
        g.players[0].deck = vec!["T-HOST".into(), "T-HOST".into()];
        g.players[1].battle.push(stack_of(2, &["T-ATK"], false));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 2,
                target: crate::AttackTargetData::Digimon(1),
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the egg-top was deleted"
        );
        assert_eq!(c.players[0].hand.len(), 1, "no draw — inherited-only box");
    }
}
