//! EX2-055 Reaper（リーパー） — Digimon / White / Level none / DP 15000 / play 20.
//! Traits: [D-Reaper] / [Ability Synthesis Agent].
//! [Effect]
//!   When you would play this Digimon, you may trash 7 or more digivolution cards from the bottom of
//!     1 of your [Mother D-Reaper]s to set this Digimon's play cost to 0.
//!   ＜Rush＞
//!   [When Attacking] You may place 2 [ADR-02 Searcher]s from your trash under this Digimon in any
//!     order as its bottom digivolution cards to unsuspend this Digimon.
//! [Inherited] (none) · [Security] (none)
//! Q&A:
//!   Q3347 — the alt-cost activates even when [BT9-109 X Antibody] is among the bottom cards:
//!           "as long as you can trash 7 or more … other than cards that can't be trashed, the
//!           play cost will be 0" (Q1920: a trash by this effect IS a trash by an effect, so the
//!           guarded card stays; Q1922: only the cards around it go).
//!   Q1923 (BT9-109) — 8 digivolution cards with the X Antibody at the bottom: "declare to trash
//!           8 cards and then trash 7 cards except for [BT9-109 X Antibody]" — the declared number
//!           counts the card that cannot go, and the threshold is measured on what really went.
//!
//! - printed ＜Rush＞.
//!
//! References: §1-3-9, §15-7-2, §15-7-4.

use crate::card_query::catalog::ex2_055 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex2_055::ALT_COST_DECLARE;
use crate::decision::prompt::catalog::ex2_055::ALT_COST_GATE;
use crate::decision::prompt::catalog::ex2_055::ALT_COST_HOST;
use crate::decision::prompt::catalog::ex2_055::ATTACK_GATE;

static WOULD_PLAY_ALT_COST_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some((player, card)) = ctx.event.single_play() else {
            return false;
        };
        if *player != ctx.controller || card.as_str() != "EX2-055" {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&ALT_COST_GATE),
        payment: CostPlan::One(CostPart::TrashBottomDigivolution {
            host: CostPlacementHost::Field {
                candidates: |ctx| {
                    ctx.all_digimons(Filter::your_digimon().matches_name(&query::NAME_EXACT_1))
                },
                prompt: &ALT_COST_HOST,
                auto_single: true,
            },
            minimum: 7,
            prompt: &ALT_COST_DECLARE,
        }),
        benefit: &EffectStage::Replace(|_, _| Replace::ReducePlayCost(20)),
    }),
};

use crate::decision::prompt::catalog::ex2_055::PLACE_PICK;

static WHEN_ATTACKING_PLACE_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&ATTACK_GATE),
    payment: CostPlan::One(CostPart::PlaceOwnTrashUnder {
        host: CostPlacementHost::This,
        accept: |d| query::NAME_EXACT_2.matches(&d),
        count: CostCardCount::Exact(2),
        auto_all: true,
        prompt: &PLACE_PICK,
        below_top: false,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: me }]))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "EX2-055",
    name: "リーパー",
    card_type: CardType::Digimon,
    form: Form::DReaper,
    colors: &[Color::White],
    level: CardNumber::ABSENT,
    dp: CardNumber::new(15000),
    play_cost: CardNumber::new(20),
    traits: &[crate::TypeTrait::ABILITY_SYNTHESIS_AGENT],
    properties: &[Property::Rush],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] You may place 2 [ADR-02 Searcher]s from your trash under this Digimon in any order as its bottom digivolution cards to unsuspend this Digimon.",
                "【アタック時】自分のトラッシュから「ADR-02=サーチャー」2枚をこのデジモンの進化元の下に好きな順番で置くことで、このデジモンをアクティブにする。",
                "【攻擊時】從我方廢卡區中將2張「ADR-02=搜索者」依任意順序放置在此數碼寶貝的進化元下面，並將此數碼寶貝置為活動狀態。",
                "【攻击时】可从我方的废弃区中，将2张“ADR-02=搜索者”自选顺序置于此数码宝贝进化源最下方，并将此数码宝贝转换为活跃状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "When you would play this Digimon, you may trash 7 or more digivolution cards from the bottom of 1 of your [Mother D-Reaper]s to set this Digimon's play cost to 0.",
                "このデジモンが登場するとき、自分の「マザー デ・リーパー」1体の進化元を下から7枚以上破棄することで、支払う登場コストを0にする。",
                "此數碼寶貝登場時，從下面廢除我方1隻「母型數碼死神」的進化元7張以上，耗費登場消耗值即可為0。",
                "当此数码宝贝将要登场时，可丢弃我方1只“母型数码死神”进化源下方的7张或更多卡牌，并使需支付的登场费用变为0。",
            ),
        },
    ],
    effects: &[
        Effect::staged_hand(
            HandTiming::WouldBePlayed,
            StagedProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                stages: &WOULD_PLAY_ALT_COST_STAGES,
            },
        ),
        Effect::staged(
            When::WhenAttacking,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &WHEN_ATTACKING_PLACE_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static MOTHER: CardDef = CardDef {
        number: "EX2-007",
        name: "マザー デ・リーパー",
        card_type: CardType::DigiEgg,
        colors: &[Color::White],
        dp: CardNumber::new(15000),
        traits: &[],
        form: Form::DReaper,
        ..CardDef::EMPTY
    };
    static SEARCHER: CardDef = CardDef {
        number: "ADR-02=サーチャー",
        name: "ADR-02=サーチャー",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        traits: &[],
        form: Form::DReaper,
        ..CardDef::EMPTY
    };
    static U: CardDef = CardDef {
        number: "U",
        name: "Undermon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        dp: CardNumber::new(1000),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Alt-cost: with a Mother holding ≥7 under-cards, playing Reaper sets its cost to 0 by trashing 7.
    #[test]
    fn alt_cost_sets_play_cost_to_zero() {
        let reg = Registry::new(vec![&CARD, &MOTHER, &U]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 2; // far too little for a 20-cost play unless reduced
        g.next_iid = 40;
        // Mother with 8 under-cards (top + 8 = stack len 9).
        g.players[0].battle.push(inst(
            1,
            &["U", "U", "U", "U", "U", "U", "U", "U", "EX2-007"],
        ));
        g.players[0].hand = vec!["EX2-055".into()];
        let before_trash = g.players[0].trash.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseCards { .. } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices(vec![0, 1]),
                    )
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, min, .. } => e.answer_choice(Answer::Iids(
                    options.into_iter().take(usize::from(min)).collect(),
                )),
                kind @ (DecisionKind::ChooseGrouped { .. }
                | DecisionKind::ChooseMaterials { .. }) => {
                    e.answer_choice(crate::card_test_choices::first_complete_selection(&kind))
                }
                // Declare exactly 7 of the 8 — the old fixed payment.
                DecisionKind::ChooseNumber { .. } => e.answer_choice(Answer::Number(7)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("EX2-055")),
            "Reaper played (cost set to 0)"
        );
        assert_eq!(
            c.players[0].trash.len(),
            before_trash + 7,
            "7 bottom digivolution cards trashed"
        );
        assert_eq!(crate::memory_from(c, 0), 2, "no memory paid (cost 0)");
    }

    /// Drive a play to `Idle`, declaring `declare` bottom cards when asked.
    fn play_reaper(reg: &Registry, g: Game, declare: i32) -> (Vec<DecisionKind>, Engine<'_>) {
        let mut e = Engine::new(g, reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut asked = Vec::new();
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            asked.push(kind.clone());
            r = match kind {
                DecisionKind::ChooseCards { .. } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices(vec![0, 1]),
                    )
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseGrouped { .. } => {
                    e.answer_choice(Answer::Indices((0..declare as usize).collect()))
                }
                DecisionKind::ChooseNumber { .. } => e.answer_choice(Answer::Number(declare)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        (asked, e)
    }

    // Q1923: 8 digivolution cards with [BT9-109 X Antibody] at the bottom — declare 8, the guarded
    // card stays, 7 really go, the threshold is met and the play costs 0. The card that stayed is
    // named (§15-15-5).
    #[test]
    fn declaring_eight_over_a_guarded_bottom_card_lands_seven_and_zeroes_the_cost() {
        let reg = Registry::new(vec![&CARD, &MOTHER, &U, &crate::cards::card_bt9_109::CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 2;
        g.next_iid = 40;
        g.players[0].battle.push(inst(
            1,
            &["BT9-109", "U", "U", "U", "U", "U", "U", "U", "EX2-007"],
        ));
        g.players[0].hand = vec!["EX2-055".into()];
        let (asked, e) = play_reaper(&reg, g, 8);
        assert!(
            !asked
                .iter()
                .any(|k| matches!(k, DecisionKind::ChooseNumber { .. })),
            "only eight reaches seven payable cards, so the count is forced: {asked:?}"
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("EX2-055")),
            "Reaper played"
        );
        assert_eq!(
            crate::memory_from(c, 0),
            2,
            "cost set to 0 — 7 or more really went"
        );
        let mother = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("mother");
        assert_eq!(
            mother.stack(),
            &["BT9-109".to_string(), "EX2-007".to_string()],
            "the guarded card stayed at the bottom, the 7 above it went"
        );
        assert!(
            e.events().iter().any(|ev| matches!(ev,
                ClientEvent::EffectUnaffected { card, .. } if card.card.as_deref() == Some("BT9-109"))),
            "the card the guard kept is named: {:?}",
            e.events()
        );
    }

    // Six payable cards cannot satisfy an at-least-seven cost.
    #[test]
    fn six_of_seven_trashable_is_short_and_buys_no_reduction() {
        let reg = Registry::new(vec![&CARD, &MOTHER, &U, &crate::cards::card_bt9_109::CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10; // Enough to pay the full 20 even when the reduction cost fails.
        g.next_iid = 40;
        g.players[0].battle.push(inst(
            1,
            &["BT9-109", "U", "U", "U", "U", "U", "U", "EX2-007"],
        ));
        g.players[0].hand = vec!["EX2-055".into()];
        let (asked, e) = play_reaper(&reg, g, 7);
        assert!(
            !asked
                .iter()
                .any(|k| matches!(k, DecisionKind::ChooseNumber { .. })),
            "a pile of exactly 7 leaves nothing to declare: {asked:?}"
        );
        let c = e.committed();
        // The failed alternate cost buys no reduction: 10 − 20 = −10.
        assert_eq!(
            crate::memory_from(c, 0),
            -10,
            "the full play cost was paid — the alt-cost bought nothing"
        );
        let mother = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("mother");
        assert_eq!(
            mother.stack(),
            &["BT9-109", "U", "U", "U", "U", "U", "U", "EX2-007"],
            "an unpayable alternate cost is not attempted"
        );
        assert!(!e.events().iter().any(|ev| matches!(ev,
            ClientEvent::ProcessingConditionUnmet { source, owner: 0 }
                if source.card.as_deref() == Some("EX2-055")
        )));
    }

    // [When Attacking]: place 2 [ADR-02 Searcher] from trash under Reaper to unsuspend it.
    #[test]
    fn when_attacking_places_two_and_unsuspends() {
        let reg = Registry::new(vec![&CARD, &SEARCHER, &U]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX2-055"]));
        g.players[0].trash = vec![
            "ADR-02=サーチャー".into(),
            "U".into(),
            "ADR-02=サーチャー".into(),
        ];
        g.players[1].battle.push(inst(10, &["U"])); // a target so the attack proceeds
        g.players[1].battle[0].suspended = true;
        let mut e = Engine::new(g, &reg);
        let mut r = crate::cards::common::act_with_placement_order(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(10),
            },
        );
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseCards { .. } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices(vec![0, 1]),
                    )
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(true))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Number(options.len() as i32),
                    )
                }
                _ => crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(false)),
            };
        }
        let c = e.committed();
        if let Some(reaper) = c.players[0].battle.iter().find(|i| i.iid == 1) {
            assert!(
                reaper
                    .stack()
                    .iter()
                    .filter(|x| *x == "ADR-02=サーチャー")
                    .count()
                    == 2,
                "2 searchers placed under Reaper"
            );
            assert!(!reaper.suspended, "Reaper unsuspended");
        }
    }
}
