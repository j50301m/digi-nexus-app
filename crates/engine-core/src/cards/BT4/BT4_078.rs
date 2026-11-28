//! BT4-078 Soundbirdmon（サウンドバードモン） — Purple Digimon, Lv.3, DP 1000, play cost 3, Rookie, [Avian], Virus.
//! Digivolve: cost 0 from a Lv.2 Purple.
//! Effect: [When Attacking] You may trash 1 Option card in your hand to gain 1 memory.
//! Inherited: (none)
//! Security: (none)
//!
//! `[When Attacking]` optional §15-7 cost: by trashing 1 Option card in hand, gain 1 memory. The
//! "you may" is a labeled yes/no gate, then the player picks WHICH Option in hand to trash
//! (mandatory once opted in) → `Op::TrashFromHand` + `Op::GainMemory { delta: 1 }`. Q1229: only 1
//! Option may be trashed per attack, so this gains at most 1 memory (a single trash + single gain,
//! no loop). No Option in hand ⇒ no offer.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt4_078::TRASH_GATE;
use crate::decision::prompt::catalog::bt4_078::TRASH_PICK;

const WHEN_ATTACKING_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&TRASH_GATE),
    payment: CostPlan::One(CostPart::TrashHand {
        accept: |_, d| d.is_option_card(),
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
});

pub static CARD: CardDef = CardDef {
    number: "BT4-078",
    name: "サウンドバードモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    form: Form::Rookie,
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(2),
        cost: 0,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::AVIAN],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Attacking]",
            "【アタック時】",
            "【攻擊時】",
            "【攻击时】",
        )),
        text: PromptText::new(
            "[When Attacking] You may trash 1 Option card in your hand to gain 1 memory.",
            "【アタック時】自分の手札から、オプションカード1枚を破棄することで、メモリーを+1する。",
            "【攻擊時】從我方手牌中，廢除1張行動卡，記憶體+1。",
            "【攻击时】可丢弃我方手牌中的1张选项卡牌，并使内存值+1。",
        ),
    }],
    effects: &[Effect::staged(
        When::WhenAttacking,
        StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            stages: &WHEN_ATTACKING_STAGES,
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPT: CardDef = CardDef {
        number: "T-OPT",
        name: "Optmon",
        card_type: CardType::Option,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn trash_option_gains_one_memory() {
        let reg = Registry::new(vec![&CARD, &OPT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 0;
        g.players[0].battle.push(inst(1, &["BT4-078"]));
        g.players[0].hand = vec!["T-OPT".into()];
        g.players[1].security = vec!["x".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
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
            c.players[0].trash.iter().any(|x| x == "T-OPT"),
            "the Option was trashed"
        );
        assert_eq!(c.memory, 1, "gained 1 memory");
    }

    #[test]
    fn no_option_in_hand_no_offer() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 0;
        g.players[0].battle.push(inst(1, &["BT4-078"]));
        g.players[1].security = vec!["x".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::Idle,
            "no Option in hand ⇒ no decision raised"
        );
    }
}
