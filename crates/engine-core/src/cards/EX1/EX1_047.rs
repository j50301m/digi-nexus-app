//! EX1-047 Guardromon（ガードロモン） — Digimon / Black / Lv.4 / DP 6000 / play 5 / Champion / Virus / [Machine].
//! Digivolve: Black Lv.3: Cost 2.
//! [Effect] ＜Blocker＞ (When an opponent's Digimon attacks, you may suspend this Digimon to force the
//!   opponent to attack it instead.)
//!   [Your Turn] This Digimon can't attack.
//! [Inherited] [When Attacking] You may trash 1 Digimon card with [Machine] or [Cyborg] in its traits
//!   in your hand to ＜Draw 2＞. (Draw 2 cards from your deck.)
//! [Security] (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex1_047::TRASH_GATE;
use crate::decision::prompt::catalog::ex1_047::TRASH_PICK;

/// A Digimon card with [Machine] OR [Cyborg] in its traits (the trash-cost candidate).
fn machine_or_cyborg_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (crate::card_query::catalog::ex1_047::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::ex1_047::TRAIT_EXACT_2.matches(&d))
}

/// Inherited `[When Attacking]`: optional §15-7 "trash 1 [Machine]/[Cyborg] Digimon in hand → ＜Draw 2＞".
const WHEN_ATTACKING_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&TRASH_GATE),
    payment: CostPlan::One(CostPart::TrashHand {
        accept: |_, d| machine_or_cyborg_digimon(d),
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
    number: "EX1-047",
    name: "ガードロモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::MACHINE],
    properties: &[Property::Blocker],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[When Attacking]",
            "【アタック時】",
            "【攻擊時】",
            "【攻击时】",
        )),
        text: PromptText::new(
            "[When Attacking] You may trash 1 Digimon card with [Machine] or [Cyborg] in its traits in your hand to ＜Draw 2＞. (Draw 2 cards from your deck.)",
            "【アタック時】自分の手札から、特徴に「マシーン型」か「サイボーグ型」を持つデジモンカード1枚を破棄することで、≪2ドロー≫（自分のデッキからカードを2枚引く）。",
            "【攻擊時】從我方手牌中，廢除1張擁有「機械型」或「生化型」特徴的數碼寶貝卡，《2抽》（從我方的卡組中抽取2張卡片）。",
            "【攻击时】可从我方的手牌中丢弃1张拥有“机械型”或“改造型”特征的数码宝贝，并《抽2张卡》（从我方的卡组上方抽取2张卡牌）。",
        ),
    }],
    effects: &[Effect::staged(
        When::WhenAttacking,
        StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 0,
            condition: None,
            stages: &WHEN_ATTACKING_STAGES,
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Restrict(Restriction::Attack)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static MACHINE_DGM: CardDef = CardDef {
        number: "T-MCH",
        name: "マッハモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::MACHINE],
        ..CardDef::EMPTY
    };
    // A Lv.3 Black source the inherited box rides under when it attacks.
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // ＜Blocker＞ is present on the printed top.
    #[test]
    fn prints_blocker() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["EX1-047"]));
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::Blocker,
            true,
        );
        assert!(crate::has_keyword(&g, &reg, 1, Property::Blocker));
    }

    // [Your Turn] can't attack: on the controller's turn Guardromon carries a Restrict(Attack), so
    // `legal_actions` never offers it as an attacker.
    #[test]
    fn cannot_attack_on_your_turn() {
        let reg = Registry::new(vec![&CARD, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 3;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["EX1-047"]));
        g.players[1].battle.push(inst(10, &["T-FILL"]));
        let acts = crate::legal_actions(&g, &reg).expect("board query settles");
        assert!(
            !acts
                .iter()
                .any(|a| matches!(a, Action::Attack { attacker: 1, .. })),
            "Guardromon can't attack on your turn"
        );
    }

    // Inherited [When Attacking]: the HOST (with Guardromon buried) attacks → trash the [Machine]
    // hand card → draw 2.
    #[test]
    fn inherited_when_attacking_trashes_and_draws() {
        let reg = Registry::new(vec![&CARD, &MACHINE_DGM, &HOST, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 3;
        g.next_iid = 50;
        // Guardromon (Lv.4) evolved from HOST → HOST is the buried digivolution card carrying the
        // inherited box; make the active top HOST-like by stacking [Guardromon-under, top]. To ride
        // the INHERITED box we need EX1-047 UNDER the attacking top.
        g.players[0].battle.push(inst(1, &["EX1-047", "T-MCH"])); // Machmon top (a [Machine] attacker)
        g.players[0].hand = vec!["T-MCH".into(), "T-FILL".into()];
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into(), "T-FILL".into()];
        g.players[1].battle.push(inst(10, &["T-FILL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-MCH"),
            "the [Machine] hand card was trashed"
        );
        assert!(
            c.players[0].hand.iter().filter(|x| *x == "T-FILL").count() >= 2,
            "drew 2 (1 kept + 2 drawn from a 3-card deck)"
        );
    }
    #[test]
    fn persistent_prevents_an_attack_action() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.players[0]
            .battle
            .push(Instance::new(1, vec![CARD.number.into()]));
        crate::persistent_test_support::assert_attack_allowed(&g, &reg, 1, false);
    }
}
