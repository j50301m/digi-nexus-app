//! BT22-045 WezenGammamon（ウェズンガンマモン） — Digimon / Green / Lv.4 / DP 5000 / play 4 / Champion / Data /
//!   [Ceratopsian].
//! Digivolve: Green Lv.3: Cost 2. [Special Digivolution Condition] [Digivolve] [Gammamon]: Cost 2.
//! [Effect]
//!   [On Play] [When Digivolving] By placing 1 Digimon card with [Gammamon] in its name from your
//!     hand as this Digimon's bottom digivolution card, it gains ＜Blocker＞ and +3000 DP until your
//!     opponent's turn ends.
//! [Inherited] ＜Piercing＞ (When this Digimon attacks and deletes your opponent's Digimon in battle,
//!   it checks security before the attack ends.)
//! [Security] (none)
//! Q&A: Q4897 — a placed card's own [When Digivolving] does NOT re-fire (a §8-1-2-7 PLACEMENT is not
//!   a digivolution), so this box only places + grants; no chained trigger.

use crate::card_query::catalog::bt22_045 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt22_045::PLACE_GATE;
use crate::decision::prompt::catalog::bt22_045::PLACE_PICK;

/// "a Digimon card with [Gammamon] in its name" (§2-3-1-3 contains, alias-aware).
fn gammamon_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon && query::NAME_CONTAINS_GAMMAMON.matches(&d)
}

/// `[On Play]/[When Digivolving]`: by placing a [Gammamon]-name Digimon from hand as the bottom
/// digivolution card, grant ＜Blocker＞ + +3000 DP until the opponent's turn ends.
static ON_PLAY_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(_me) = ctx.self_iid.clone() else {
            return false;
        };
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PLACE_GATE),
        payment: CostPlan::One(CostPart::PlaceOwnHandUnderSelf {
            accept: gammamon_digimon,
            bottom: true,
            prompt: &PLACE_PICK,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            let Some(me) = ctx.self_iid.clone() else {
                return Ok(Outcome::Nothing);
            };
            let dur = until_their_turn_end(ctx);

            Ok(Outcome::Sequence(vec![
                Op::GrantKeyword {
                    targets: vec![me.clone()],
                    keyword: Kw::Blocker,
                    duration: dur.clone(),
                },
                Op::ModifyDp {
                    iid: me,
                    delta: 3000,
                    duration: dur,
                },
            ]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT22-045",
    name: "ウェズンガンマモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Data,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(4),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            cost: 2,
            name_exact: Some("ガンマモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::CERATOPSIAN],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0, 1],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play] [When Digivolving]",
            "【登場時】【進化時】",
            "【登場時】【進化時】",
            "【登场时】【进化时】",
        )),
        text: PromptText::new(
            "[On Play] [When Digivolving] By placing 1 Digimon card with [Gammamon] in its name from your hand as this Digimon's bottom digivolution card, it gains ＜Blocker＞ and +3000 DP until your opponent's turn ends.",
            "【登場時】【進化時】自分の手札から、名称に「ガンマモン」を含むデジモンカード1枚をこのデジモンの進化元の下に置くことで、相手のターン終了まで、このデジモンは≪ブロッカー≫を得て、DP+3000。",
            "【登場時】【進化時】從我方手牌中，將1張名稱包含「伽馬獸」的數碼寶貝卡放置在此數碼寶貝的進化元下面，在對方回合結束前，此數碼寶貝獲得《格擋》、DP值+3000。",
            "【登场时】【进化时】可从我方的手牌中，将1张名称中包含“伽马兽”的数码宝贝卡牌置于此数码宝贝的进化源最下方，直到对方的回合结束为止，此数码宝贝获得《阻挡者》效果，且DP+3000。",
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
                stages: &ON_PLAY_STAGES,
            },
        ),
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_PLAY_STAGES,
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Piercing)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static GAMMAMON: CardDef = CardDef {
        number: "T-GAMMA",
        name: "ガンマモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn data_lines() {
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Green] && r.level == Some(3) && r.cost == 2)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("ガンマモン") && r.cost == 2)
        );
    }

    // [On Play]: play WezenGammamon from hand → place a Gammamon from hand as bottom dvc → it gains
    // ＜Blocker＞ + +3000 DP.
    #[test]
    fn on_play_places_gammamon_and_grants() {
        let reg = Registry::new(vec![&CARD, &GAMMAMON, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].hand = vec!["BT22-045".into(), "T-GAMMA".into(), "T-PLAIN".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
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
        let c = e.committed();
        let wg = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("BT22-045"))
            .expect("WezenGammamon on field");
        assert!(
            wg.stack().iter().any(|x| x == "T-GAMMA"),
            "Gammamon placed as digivolution card"
        );
        assert!(
            crate::has_keyword(c, &reg, wg.iid, Property::Blocker),
            "gained ＜Blocker＞"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, wg.iid),
            5000 + 3000,
            "+3000 DP"
        );
    }

    static SRC3: CardDef = CardDef {
        number: "T-SRC3",
        name: "Src3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    // [When Digivolving] (effect index 1): same body, driven via a digivolve.
    #[test]
    fn when_digivolving_places_gammamon_and_grants() {
        let reg = Registry::new(vec![&CARD, &SRC3, &GAMMAMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-SRC3"])); // green Lv.3 source
        g.players[0].hand = vec!["BT22-045".into(), "T-GAMMA".into()];
        g.players[0].deck = vec!["T-GAMMA".into()]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Optional(Some(Box::new(Answer::Indices(vec![0]))))],
        );
        let c = e.committed();
        let wg = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("ウェズンガンマモン");
        assert!(wg.stack().iter().any(|x| x == "T-GAMMA"));
        assert!(crate::has_keyword(c, &reg, 1, Property::Blocker));
    }

    // Inherited ＜Piercing＞ is live for a Digimon carrying WezenGammamon as a digivolution card.
    #[test]
    fn inherited_grants_piercing() {
        let reg = Registry::new(vec![&CARD, &GAMMAMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT22-045", "T-GAMMA"])); // WezenGammamon buried
        assert!(crate::has_keyword(&g, &reg, 1, Property::Piercing));
    }

    #[test]
    fn inherited_keyword_changes_engine_outcome() {
        crate::persistent_test_support::assert_inherited_keyword(&CARD, Property::Piercing);
    }
}
