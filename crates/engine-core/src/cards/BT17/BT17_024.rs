//! BT17-024 Seasarmon（シーサモン） — Digimon / Blue / Lv.4 / DP 5000 / play cost 6 / Champion / Vaccine /
//!   [Holy Beast].
//! Digivolve: Blue Lv.3: Cost 2.
//! Effect: [On Play] [When Digivolving] By placing 1 level 3 blue Digimon card from your hand as this
//!           Digimon's bottom digivolution card, 1 of your Digimon gains ＜Jamming＞ for the turn.
//! Inherited: ＜Jamming＞ (This Digimon can't be deleted in battles against Security Digimon.)
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt17_024::COST_GATE;

use crate::decision::prompt::catalog::bt17_024::JAMMING_PICK;
use crate::decision::prompt::catalog::bt17_024::PLACE_PICK;

fn blue_lv3_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_level().equal_to(3)
        && d.printed_colors().contains(&Color::Blue)
}

static ON_PLAY_OR_DIGIVOLVING_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(_me) = ctx.self_iid.clone() else {
            return false;
        };
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&COST_GATE),
        payment: CostPlan::One(CostPart::PlaceOwnHandUnderSelf {
            accept: blue_lv3_digimon,
            bottom: true,
            prompt: &PLACE_PICK,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            let mut ops: Vec<Op> = Vec::new();
            // "1 of your Digimon gains ＜Jamming＞" — the player chooses which (incl. self). Seasarmon itself
            // is always a candidate (a field Digimon), so this list is never empty here.
            let targets = ctx.all_digimons(Filter::your_digimon());
            if let Some(grantee) = ctx
                .pick_from_iids_prompt(targets, 1, 1, &JAMMING_PICK)?
                .first()
                .cloned()
            {
                ops.push(Op::GrantKeyword {
                    targets: vec![grantee],
                    keyword: Kw::Jamming,
                    duration: Duration::ThisTurn,
                });
            }
            Ok(ops_or_nothing(ops))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT17-024",
    name: "シーサモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(6),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::HOLY_BEAST],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0, 1],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play] [When Digivolving]",
            "【登場時】【進化時】",
            "【登場時】【進化時】",
            "【登场时】【进化时】",
        )),
        text: PromptText::new(
            "[On Play] [When Digivolving] By placing 1 level 3 blue Digimon card from your hand as this Digimon's bottom digivolution card, 1 of your Digimon gains ＜Jamming＞ for the turn.",
            "【登場時】【進化時】自分の手札から、青のLv.3のデジモンカード1枚をこのデジモンの進化元の下に置くことで、ターン終了まで、自分のデジモン1体は≪ジャミング≫を得る。",
            "【登場時】【進化時】從我方手牌中，將1張藍色Lv.3的數碼寶貝卡放置在此數碼寶貝的進化元下面，在回合結束前，我方1隻數碼寶貝獲得《干擾》。",
            "【登场时】【进化时】可从我方的手牌中，将1张Lv.3的蓝色数码宝贝卡牌置于此数码宝贝的进化源最下方，直到回合结束为止，我方的1只数码宝贝获得《干扰》效果。",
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
                stages: &ON_PLAY_OR_DIGIVOLVING_STAGES,
            },
        ),
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_PLAY_OR_DIGIVOLVING_STAGES,
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Jamming)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BLUE3: CardDef = CardDef {
        number: "T-B3",
        name: "Blue3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static SRC3: CardDef = CardDef {
        number: "T-S3",
        name: "Src3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving]: place a blue Lv.3 from hand under Seasarmon → grant a friendly ＜Jamming＞.
    #[test]
    fn digivolving_places_and_grants_jamming() {
        let reg = Registry::new(vec![&CARD, &BLUE3, &SRC3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-S3"])); // a blue Lv.3 source → becomes Seasarmon
        g.players[0].hand = vec!["BT17-024".into(), "T-B3".into()];
        g.players[0].deck = vec!["T-B3".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            crate::has_keyword(c, &reg, 1, Property::Jamming),
            "Seasarmon gained ＜Jamming＞"
        );
        let s = c.players[0].battle.iter().find(|i| i.iid == 1).unwrap();
        assert_eq!(
            s.stack_bottom().map(String::as_str),
            Some("T-B3"),
            "blue Lv.3 placed at bottom"
        );
    }

    // box0 [On Play] (same body as box1 [When Digivolving], but via a normal hand play): place a
    // blue Lv.3 from hand under Seasarmon → grant a friendly ＜Jamming＞.
    #[test]
    fn on_play_places_and_grants_jamming() {
        let reg = Registry::new(vec![&CARD, &BLUE3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT17-024".into(), "T-B3".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[
                Answer::Indices(vec![0]), // accept the By placement cost
                Answer::Indices(vec![0]), // the blue Lv.3 hand card to place
                Answer::Iids(vec![30]),   // grant ＜Jamming＞ to Seasarmon itself (freshly played)
            ],
        );
        let c = e.committed();
        let s = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("BT17-024"))
            .expect("Seasarmon on field");
        assert!(
            crate::has_keyword(c, &reg, s.iid, Property::Jamming),
            "Seasarmon gained ＜Jamming＞"
        );
        assert_eq!(
            s.stack_bottom().map(String::as_str),
            Some("T-B3"),
            "blue Lv.3 placed at bottom"
        );
    }

    // Inherited ＜Jamming＞: the buried Seasarmon grants the carrier ＜Jamming＞.
    #[test]
    fn inherited_jamming_grant() {
        static CARRIER: CardDef = CardDef {
            number: "T-CAR",
            name: "Carriermon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(5),
            dp: CardNumber::new(7000),
            play_cost: CardNumber::new(7),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &CARRIER]);
        let mut g = Game::new();
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT17-024", "T-CAR"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Jamming),
            "inherited ＜Jamming＞"
        );
    }

    #[test]
    fn inherited_keyword_changes_engine_outcome() {
        crate::persistent_test_support::assert_inherited_keyword(&CARD, Property::Jamming);
    }
}
