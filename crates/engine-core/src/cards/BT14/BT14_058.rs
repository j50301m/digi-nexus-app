//! BT14-058 Numemon（ヌメモン） — Digimon / Black / Lv.4 / DP 2000 / play 3 / digivolve Black 2 from Lv.3
//! Traits: Mollusk / DigiPolice · Form Champion · Attribute Virus
//! [Effect]
//!   [On Play][When Digivolving] By placing 1 [Satsuki Tamahime] from your hand as this Digimon's
//!     bottom digivolution card, 1 of your Digimon gains ＜Rush＞ for the turn.
//! [Inherited] ＜Blocker＞ (At blocker timing, by suspending this Digimon, it becomes the attack target.)
//! [Security] (none)
//! Q&A: (none) — feeds ＜Mind Link＞ (it tucks a [Satsuki Tamahime] under a Digimon as a dv-card).

use crate::card_query::catalog::bt14_058 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt14_058::COST_PICK;

use crate::decision::prompt::catalog::bt14_058::RUSH_PICK;

/// `[On Play]`/`[When Digivolving]`: by placing 1 [Satsuki Tamahime] from hand under THIS Digimon
/// as the bottom dv-card, 1 of your Digimon gains ＜Rush＞ for the turn.
static PLACE_THEN_RUSH_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Required,
    payment: CostPlan::One(CostPart::PlaceOwnCardsUnder {
        distinct_numbers: false,
        sources: CostPlacementSources::Zones(CostCardSources::Hand),
        accept: |d| query::NAME_EXACT_1.matches(&d),
        count: CostCardCount::UpTo(1),
        pick: CostMixedCardPick::Together(&COST_PICK),
        host: CostPlacementHost::This,
        position: CostPlacementPosition::Bottom,
    }),
    benefit: &EffectStage::Process(|ctx, _input| {
        let Some(target) = ctx.pick_digimon_prompt(Filter::your_digimon(), false, &RUSH_PICK)?
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::GrantKeyword {
            targets: vec![target],
            keyword: Kw::Rush,
            duration: Duration::ThisTurn,
        }]))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "BT14-058",
    name: "ヌメモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    traits: &[crate::TypeTrait::MOLLUSK, crate::TypeTrait::DIGIPOLICE],
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0, 1],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play][When Digivolving]",
            "【登場時】【進化時】",
            "【登場時】【進化時】",
            "【登场时】【进化时】",
        )),
        text: PromptText::new(
            "[On Play][When Digivolving] By placing 1 [Satsuki Tamahime] from your hand as this Digimon's bottom digivolution card, 1 of your Digimon gains ＜Rush＞ for the turn.",
            "【登場時】【進化時】自分の手札から、「玉姫紗月」1枚をこのデジモンの進化元の下に置くことで、ターン終了まで、自分のデジモン1体は≪速攻≫を得る。",
            "【登場時】【進化時】從我方手牌中，將1張「玉姬紗月」放置在此數碼寶貝的進化元最下面，在回合結束前，我方1隻的數碼寶貝獲得《速攻》。",
            "【登场时】【进化时】可从我方的手牌中，将1张“玉姬纱月”置于此数码宝贝的进化源最下方，直到回合结束为止，我方的1只数码宝贝获得《速攻》效果。",
        ),
    }],
    effects: &[
        Effect::staged(
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &PLACE_THEN_RUSH_STAGES,
            },
        ),
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &PLACE_THEN_RUSH_STAGES,
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Blocker)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SATSUKI: CardDef = CardDef {
        number: "BT14-086",
        name: "玉姫紗月",
        card_type: CardType::Tamer,
        colors: &[Color::Black],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static SRC3: CardDef = CardDef {
        number: "T-S3",
        name: "Src3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: place a hand [Satsuki Tamahime] under Numemon as the bottom dv-card → 1 Digimon ＜Rush＞.
    #[test]
    fn on_play_places_satsuki_and_grants_rush() {
        let reg = Registry::new(vec![&CARD, &SATSUKI]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        // Numemon must already exist on the field with a known iid so its [On Play] resolves on it.
        // Drive via a real play: put Numemon in hand, pre-seat is not needed — engine assigns iid.
        g.players[0].hand = vec!["BT14-058".into(), "BT14-086".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseMaterials {
                    constraints, min, ..
                } => {
                    let answer = Answer::Indices(
                        constraints
                            .complete_selection(&[0], min.max(1))
                            .expect("pay with the first available material"),
                    );
                    e.answer_choice(answer)
                }
                kind @ DecisionKind::ChooseGrouped { .. } => {
                    let answer = crate::card_test_choices::first_complete_selection(&kind);
                    e.answer_choice(answer)
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                // the ＜Rush＞ target pick → the only Digimon (Numemon itself).
                DecisionKind::ChooseDigimon { options, .. } => {
                    let pick = options.first().copied().unwrap_or(0);
                    e.answer_choice(Answer::Iids(vec![pick]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // [Satsuki Tamahime] left the hand and is now the bottom under-card of the Numemon instance.
        assert!(
            !c.players[0].hand.iter().any(|x| x == "BT14-086"),
            "Satsuki left the hand"
        );
        let nume = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("BT14-058"))
            .expect("ヌメモン");
        assert_eq!(
            nume.stack_bottom().map(String::as_str),
            Some("BT14-086"),
            "Satsuki is the bottom dv-card"
        );
        // The chosen Digimon (Numemon) has ＜Rush＞ for the turn.
        assert!(
            crate::has_keyword(c, &reg, nume.iid, Property::Rush),
            "Numemon gained ＜Rush＞"
        );
    }

    // Inherited ＜Blocker＞ on the carrier.
    #[test]
    fn inherited_blocker_granted_to_carrier() {
        let reg = Registry::new(vec![&CARD, &TOP]);
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, &["BT14-058", "T-TOP"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Blocker));
    }

    // No [Satsuki Tamahime] in hand → the cost is unpayable, nothing happens (no ＜Rush＞).
    #[test]
    fn no_satsuki_no_effect() {
        let reg = Registry::new(vec![&CARD, &SRC3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT14-058".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        assert_eq!(r, StepResult::Idle, "no decision — the cost can't be paid");
        let c = e.committed();
        let nume = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("BT14-058"))
            .expect("ヌメモン");
        assert!(
            !crate::has_keyword(c, &reg, nume.iid, Property::Rush),
            "no ＜Rush＞ granted"
        );
    }

    static SRC4: CardDef = CardDef {
        number: "T-S4",
        name: "Src4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    // [When Digivolving]: same place-then-rush effect, fired via digivolving into Numemon.
    #[test]
    fn when_digivolving_places_satsuki_and_grants_rush() {
        let reg = Registry::new(vec![&CARD, &SATSUKI, &SRC4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-S4"]));
        g.players[0].hand = vec!["BT14-058".into(), "BT14-086".into()];
        g.players[0].deck = vec!["T-S4".into(); 2]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseMaterials {
                    constraints, min, ..
                } => {
                    let answer = Answer::Indices(
                        constraints
                            .complete_selection(&[0], min.max(1))
                            .expect("pay with the first available material"),
                    );
                    e.answer_choice(answer)
                }
                kind @ DecisionKind::ChooseGrouped { .. } => {
                    let answer = crate::card_test_choices::first_complete_selection(&kind);
                    e.answer_choice(answer)
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { options, .. } => {
                    let pick = options.first().copied().unwrap_or(0);
                    e.answer_choice(Answer::Iids(vec![pick]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0].hand.iter().any(|x| x == "BT14-086"),
            "Satsuki left the hand"
        );
        let nume = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("BT14-058"))
            .expect("ヌメモン");
        assert_eq!(
            nume.stack_bottom().map(String::as_str),
            Some("BT14-086"),
            "Satsuki is the bottom dv-card"
        );
        assert!(
            crate::has_keyword(c, &reg, nume.iid, Property::Rush),
            "gained ＜Rush＞"
        );
    }

    #[test]
    fn cost_can_be_declined_or_choose_the_second_satsuki_copy() {
        for pay in [false, true] {
            let reg = Registry::new(vec![&CARD, &SATSUKI, &SRC3]);
            let mut g = Game::new();
            g.phase = Phase::Main;
            g.turn_count = 4;
            g.memory = 5;
            g.next_iid = 50;
            g.players[0].hand = vec![
                CARD.number.into(),
                SATSUKI.number.into(),
                SRC3.number.into(),
                SATSUKI.number.into(),
            ];
            let mut e = Engine::new(g, &reg);
            assert_eq!(
                e.act(Action::PlayFromHand { player: 0, idx: 0 }),
                StepResult::AwaitDecision
            );
            assert!(
                matches!(e.decision().unwrap().kind.selection_kind(), DecisionKind::ChooseMaterials { options, min: 1, optional: true, .. } if options.len() == 2)
            );
            let mut result = e.answer_choice(Answer::Indices(if pay { vec![1] } else { vec![] }));
            if pay {
                assert_eq!(result, StepResult::AwaitDecision);
                assert_eq!(
                    e.game().players[0].hand,
                    vec![SATSUKI.number.to_string(), SRC3.number.to_string()]
                );
                assert_eq!(
                    e.game().players[0].battle[0].stack_bottom().unwrap(),
                    SATSUKI.number
                );
                let iid = e.game().players[0].battle[0].iid;
                result = e.answer_choice(Answer::Iids(vec![iid]));
            }
            assert_eq!(result, StepResult::Idle);
            let host = &e.game().players[0].battle[0];
            assert_eq!(
                crate::has_keyword(e.game(), &reg, host.iid, Property::Rush),
                pay
            );
            assert_eq!(host.stack().len(), if pay { 2 } else { 1 });
            assert_eq!(e.game().players[0].hand.len(), if pay { 2 } else { 3 });
            assert_eq!(e.game().memory, 2);
        }
    }

    #[test]
    fn inherited_keyword_changes_engine_outcome() {
        crate::persistent_test_support::assert_inherited_keyword(&CARD, Property::Blocker);
    }
}
