//! EX9-009 Greymon（グレイモン） — Red Digimon, Lv.4, DP 5000, play cost 5, Champion, Dinosaur/DM/Ver.1, Vaccine.
//! Digivolve: Red cost 2 from Lv.3.
//! [Special Digivolution Condition] [Digivolve] Lv.3 w/[DM] trait: Cost 2.
//! Effect: ＜Training＞ (In the main phase, by suspending this Digimon, place your deck's top card
//!         face down as this Digimon's bottom digivolution card. This effect can also activate in the
//!         breeding area.)
//!         [When Attacking] [Once Per Turn] By placing your deck's top card face down as this
//!         Digimon's bottom digivolution card, this Digimon gets +1000 DP for each of its face-down
//!         digivolution cards until your opponent's turn ends.
//! Inherited: [Your Turn] This Digimon gets +2000 DP.
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex9_009::PLACE_BOOST_GATE;

static WHEN_ATTACKING_BOOST_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&PLACE_BOOST_GATE),
    payment: CostPlan::One(CostPart::PlaceOwnDeckTopFacedownUnderSelf),
    benefit: &EffectStage::Process(|ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return Ok(Outcome::Nothing);
        };

        // "for each of its face-down digivolution cards" is read AFTER the cost, so the
        // just-placed card is already in the count.
        let n = facedown_digivolution_count(ctx.game, &me) as i32;
        Ok(Outcome::Sequence(vec![Op::ModifyDp {
            iid: me,
            delta: 1000 * n,
            duration: Duration::UntilNextTurn,
        }]))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "EX9-009",
    name: "グレイモン",
    card_type: CardType::Digimon,
    form: Form::Champion,
    colors: &[Color::Red],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] Lv.3 w/[DM] trait: Cost 2.
        DigivolveReq {
            level: Some(3),
            cost: 2,
            traits: &["DM"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::DINOSAUR,
        crate::TypeTrait::DM,
        crate::TypeTrait::VER_1,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] By placing your deck's top card face down as this Digimon's bottom digivolution card, this Digimon gets +1000 DP for each of its face-down digivolution cards until your opponent's turn ends.",
                "【アタック時】[ターンに1回]自分のデッキの上から1枚をこのデジモンの進化元の下に裏向きで置くことで、相手のターン終了まで、このデジモンの裏向きの進化元1枚ごとに、このデジモンをDP+1000。",
                "【攻擊時】［每回合1次］從我方卡組上面將1張卡片背面朝上放置在此數碼寶貝的進化元下面，在對方回合結束前，此數碼寶貝每有1張背面朝上的進化元卡，此數碼寶貝的DP值+1000。",
                "【攻击时】[每回合1次]可将我方卡组最上方的1张卡牌正面朝下置于此数码宝贝的进化源最下方，直到对方的回合结束为止，此数码宝贝每持有1张正面朝下的进化源，此数码宝贝的DP+1000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "＜Training＞ (In the main phase, by suspending this Digimon, place your deck's top card face down as this Digimon's bottom digivolution card. This effect can also activate in the breeding area.)",
                "≪トレーニング≫（メイン中、このデジモンをレストさせることで、自分のデッキの上から1枚をこのデジモンの進化元の下に裏向きで置く。この効果は育成エリアでも発揮できる）",
                "《鍛鍊》（在主要階段中，使此數碼寶貝休息，即可從我方卡組上面將1張卡片背面朝上放置在此數碼寶貝的進化元下面。此效果在育成區也可以發揮）",
                "《训练》（主要阶段中，可将此数码宝贝转换为休息状态，并将我方卡组最上方的1张卡牌正面朝下置于此数码宝贝的进化源最下方。此效果在养成区中也可以发动）",
            ),
        },
    ],
    effects: &[
        Effect::staged(When::Main, TRAINING_BOX),
        Effect::staged(
            When::WhenAttacking,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                stages: &WHEN_ATTACKING_BOOST_STAGES,
            },
        ),
    ],
    // ＜Training＞ can also activate in the breeding area (§3-4-7 opt-in).
    main_in_breeding: true,
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Dp(2000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    /// A non-Digimon security card, so the check triggers no §13-1-8-3 security battle that
    /// could delete the attacker and hide the DP we are measuring.
    static SEC: CardDef = CardDef {
        number: "T-SEC",
        name: "Secmon",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 3;
        g.next_iid = 40;
        g
    }

    // ＜Training＞ (`[Main]`): by suspending itself, the deck's top card goes face down as its
    // bottom digivolution card.
    #[test]
    fn training_suspends_and_places_the_deck_top_facedown() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX9-009"]));
        g.players[0].deck = vec!["EX9-009".into(), "EX9-009".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::ActivateMain { iid: 1 },
            &[Answer::Bool(true)], // accept the ＜Training＞ gate
        );
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("still on the board");
        assert!(me.suspended, "the ＜Training＞ cost suspended it");
        assert_eq!(me.facedown_digivolution().len(), 1);
        assert_eq!(c.players[0].deck.len(), 1, "the deck top paid the cost");
    }

    // [When Attacking]: with 2 pre-existing face-down cards, placing 1 more (the deck-top cost)
    // makes the count 3, so the boost is +3000 DP (the just-placed card counts).
    #[test]
    fn place_deck_top_then_boost_per_facedown() {
        let reg = Registry::new(vec![&CARD, &SEC]);
        let mut g = base_game();
        let mut me = inst(1, &["EX9-009"]);
        me.set_facedown_digivolution(vec!["EX9-009".into(), "EX9-009".into()]); // 2 pre-existing
        g.players[0].battle.push(me);
        g.players[0].deck = vec!["EX9-009".into()]; // deck top available to pay the cost
        g.players[1].security = vec!["T-SEC".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[Answer::Bool(true)], // §15-7-4: accept the deck-top placement cost
        );
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("still on the board");
        assert_eq!(me.facedown_digivolution().len(), 3, "the cost was paid");
        assert!(c.players[0].deck.is_empty());
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            5000 + 3000,
            "+1000 per face-down digivolution card, the new one included"
        );
    }

    // §15-7-4: placing the deck top is the player's choice — declining keeps the card on the deck
    // and grants no DP.
    #[test]
    fn declining_the_gate_pays_nothing() {
        let reg = Registry::new(vec![&CARD, &SEC]);
        let mut g = base_game();
        let mut me = inst(1, &["EX9-009"]);
        me.set_facedown_digivolution(vec!["EX9-009".into(), "EX9-009".into()]);
        g.players[0].battle.push(me);
        g.players[0].deck = vec!["EX9-009".into()];
        g.players[1].security = vec!["T-SEC".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("a readable decision").clone();
            if d.prompt.label.as_ref() == Some(&PLACE_BOOST_GATE)
                && d.prompt.intent == PickIntent::MayActivate
            {
                saw_gate = true;
            }
            r = e.answer_choice(Answer::Bool(false));
        }
        assert!(saw_gate, "the deck-top placement was offered as a gate");
        let c = e.committed();
        assert_eq!(c.players[0].deck.len(), 1, "declined → the deck is intact");
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            5000,
            "declined → no DP boost"
        );
    }
    // An empty deck makes the §15-7-2 cost unpayable, so the whole effect is skipped.
    #[test]
    fn empty_deck_skips_effect() {
        let reg = Registry::new(vec![&CARD, &SEC]);
        let mut g = base_game();
        let mut me = inst(1, &["EX9-009"]);
        me.set_facedown_digivolution(vec!["EX9-009".into()]);
        g.players[0].battle.push(me);
        g.players[1].security = vec!["T-SEC".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[],
        );
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            5000,
            "no cost paid ⇒ no boost"
        );
    }

    // Inherited [Your Turn] +2000 DP applies only on the carrier's controller's turn.
    #[test]
    fn inherited_your_turn_dp_2000() {
        static HOST: CardDef = CardDef {
            number: "T-HOST",
            name: "Hostmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(5),
            dp: CardNumber::new(6000),
            play_cost: CardNumber::new(6),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &HOST]);
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, &["EX9-009", "T-HOST"]));
        g.turn = 0;
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 6000 + 2000);
        assert_eq!(crate::effective_dp(&g, &reg, 1), 6000 + 2000);
        g.turn = 1;
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 6000);
        assert_eq!(crate::effective_dp(&g, &reg, 1), 6000);
    }
}
