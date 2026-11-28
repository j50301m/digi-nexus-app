//! BT6-077 Rebellimon（リベリモン） — Purple Digimon, Lv.5, DP 7000, play cost 7, Ultimate, [Cyborg], Virus.
//! Digivolve: Purple/Black Lv.4: Cost 3.
//! Effect: [When Digivolving] You may trash 1 card in your hand to have this Digimon gain
//!         ＜Blocker＞ (When an opponent's Digimon attacks, you may suspend this Digimon to force
//!         the opponent to attack it instead) and ＜Retaliation＞ (When this Digimon is deleted
//!         after losing a battle, delete the Digimon it was battling) until the end of your
//!         opponent's next turn.
//!         [All Turns] This Digimon is also treated as black.
//! Inherited: (none)
//! Security: (none)
//!
//! Q&A references: Q1467, Q1466.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt6_077::GRANT_GATE;
use crate::decision::prompt::catalog::bt6_077::TRASH_PICK;

const WHEN_DIGIVOLVING_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(_self_iid) = ctx.self_iid.clone() else {
            return false;
        };

        if ctx.game.own_hand().is_empty() {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&GRANT_GATE),
        payment: CostPlan::One(CostPart::TrashHand {
            accept: |_, _| true,
            count: CostCardCount::Exact(1),
            auto_single: false,
            prompt: &TRASH_PICK,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            let Some(self_iid) = ctx.self_iid.clone() else {
                return Ok(Outcome::Nothing);
            };
            let dur = until_their_turn_end(ctx);

            Ok(Outcome::Sequence(vec![
                Op::GrantKeyword {
                    targets: vec![self_iid.clone()],
                    keyword: Kw::Blocker,
                    duration: dur.clone(),
                },
                Op::GrantKeyword {
                    targets: vec![self_iid],
                    keyword: Kw::Retaliation,
                    duration: dur,
                },
            ]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT6-077",
    name: "リベリモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(4),
            cost: 3,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
            cost: 3,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
    ],
    traits: &[crate::TypeTrait::CYBORG],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Digivolving]",
            "【進化時】",
            "【進化時】",
            "【进化时】",
        )),
        text: PromptText::new(
            "[When Digivolving] You may trash 1 card in your hand to have this Digimon gain ＜Blocker＞ (When an opponent's Digimon attacks, you may suspend this Digimon to force the opponent to attack it instead) and ＜Retaliation＞ (When this Digimon is deleted after losing a battle, delete the Digimon it was battling) until the end of your opponent's next turn.",
            "【進化時】自分の手札を1枚破棄することで、次の相手のターン終了時まで、このデジモンは≪ブロッカー≫（相手のデジモンがアタックしたとき、このデジモンがアクティブ状態ならレストさせることでアタックの対象をこのデジモンにする）と≪道連れ≫（バトルでこのデジモンだけが消滅したとき、バトルした相手のデジモンを消滅させる）を得る。",
            "【進化時】廢除我方手牌1張，並在下一個對方回合結束前，此數碼寶貝獲得《格擋》（對方的數碼寶貝攻擊時，此數碼寶貝若處於活動狀態可使其休息，將攻擊對象變為此數碼寶貝）和《同行》（在戰鬥中只有此數碼寶貝消滅時，也消滅對方與其戰鬥的數碼寶貝）。",
            "【进化时】可丢弃我方的1张手牌，直到下个对方的回合结束时为止，此数码宝贝获得《阻挡者》（当对方的数码宝贝进行攻击时，可将处于活跃状态的此数码宝贝转换为休息状态，并将对方的攻击目标转换为此数码宝贝）和《同归于尽》（当在战斗中仅有此数码宝贝被消灭时，同时消灭参与战斗的对方数码宝贝）效果。",
        ),
    }],
    effects: &[Effect::staged(
        When::WhenDigivolving,
        StagedEffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            stages: &WHEN_DIGIVOLVING_STAGES,
        },
    )],
    persistent: &[Persistent {
        // [All Turns] This Digimon is also treated as black.
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::AddColor(Color::Black)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // BT6-077's printed digivolution line is purple OR black Lv.4 (Q2965, — a colour list
    // in one requirement slot is an OR); a purple+black Lv.4 base trivially satisfies either branch.
    static BASE4: CardDef = CardDef {
        number: "T-BASE4",
        name: "Base4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple, Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-F",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [All Turns]: Rebellimon's effective colours include Black (it is also purple).
    #[test]
    fn treated_as_black() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.players[0].battle.push(stack_of(1, &["BT6-077"]));
        let colors = crate::effective_colors(&g, &reg, 1);
        assert!(colors.contains(&Color::Black));
        assert!(colors.contains(&Color::Purple));
    }

    // [When Digivolving]: opt in, trash 1 hand card → gain ＜Blocker＞ + ＜Retaliation＞.
    #[test]
    fn when_digivolving_grants_blocker_and_retaliation() {
        let reg = Registry::new(vec![&CARD, &BASE4, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0].battle.push(stack_of(1, &["T-BASE4"]));
        g.players[0].hand = vec!["BT6-077".into(), "T-F".into()];
        g.players[0].deck = vec!["T-F".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        // Digivolve may ask to pick a line (single line → auto), then the gate yes/no, then trash.
        let mut r = r;
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Number(0)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            crate::has_keyword(c, &reg, 1, Property::Blocker),
            "gained ＜Blocker＞"
        );
        assert!(
            crate::has_keyword(c, &reg, 1, Property::Retaliation),
            "gained ＜Retaliation＞"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-F"),
            "the hand card was trashed"
        );
    }

    // Nothing on a board can bar a player trashing their OWN hand card, so the §15-7-2 split is
    // asserted on the shape: the trash is the whole cost, the grants live only in the benefit.
    #[test]
    fn the_hand_trash_is_the_cost_and_the_grants_are_the_benefit() {
        let reg = Registry::new(vec![&CARD, &BASE4, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.players[0]
            .battle
            .push(stack_of(1, &["T-BASE4", "BT6-077"]));
        g.players[0].hand = vec!["T-F".into()];
        let answers = [Answer::Optional(Some(Box::new(Answer::Indices(vec![0]))))];
        let ctx = (Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("BT6-077".into()),
            0,
            crate::LiveEvent::InvokedOnPlay { iid: 1 },
            When::WhenDigivolving,
            None,
            None,
            None,
            &answers,
            0,
        ))
        .test_activation();
        let crate::OutcomeData::PaidSequence(crate::PaidContinuationData { cost, then, .. }) =
            CARD.effects[0].test_run(&ctx).expect("no pause")
        else {
            panic!("expected a cost/benefit split");
        };
        assert!(
            matches!(
                cost.as_slice(),
                [crate::OpData::TrashFromHand {
                    player: 0,
                    indices
                }] if indices == &[0]
            ),
            "the hand trash is the whole cost: {cost:?}"
        );
        let Ok(crate::OutcomeData::Sequence(benefit)) = then(
            &ctx,
            &crate::AppliedData::test_from_reports(vec![crate::OpReportData::Took]),
        ) else {
            panic!("the paid benefit");
        };
        assert_eq!(benefit.len(), 2);
        assert!(
            benefit
                .iter()
                .all(|o| matches!(o, crate::OpData::GrantKeyword { .. })),
            "only the grants are bought"
        );
    }
}
