//! EX9-025 Airdramon（エアドラモン） — Yellow Digimon, Lv.4, DP 5000, play cost 5, Champion, Mythical Beast/DM/Ver.1,
//! Vaccine.
//! Digivolve: Yellow cost 2 from Lv.3.
//! [Special Digivolution Condition] [Digivolve] Lv.3 w/[DM] trait: Cost 2.
//! Effect: ＜Training＞ (In the main phase, by suspending this Digimon, place your deck's top card
//!         face down as this Digimon's bottom digivolution card. This effect can also activate in the
//!         breeding area.)
//!         [When Attacking] [Once Per Turn] By placing your deck's top card face down as this
//!         Digimon's bottom digivolution card, to 1 of your opponent's Digimon, give -2000 DP for the
//!         turn for each of this Digimon's face-down digivolution cards.
//! Inherited: ＜Barrier＞ (When this Digimon would be deleted in battle, by trashing your top security
//!            card, it isn't deleted.)
//! Security: (none)
//!
//! Q&A references: Q4778.

use crate::cards::prelude::*;
use crate::decision::prompt::catalog::ex9_025::PLACE_DEBUFF_GATE;

use crate::decision::prompt::catalog::ex9_025::DEBUFF_PICK;

static WHEN_ATTACKING_DEBUFF_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&PLACE_DEBUFF_GATE),
    payment: CostPlan::One(CostPart::PlaceOwnDeckTopFacedownUnderSelf),
    benefit: &EffectStage::Process(|ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return Ok(Outcome::Nothing);
        };

        // "for each of this Digimon's face-down digivolution cards" is read AFTER the cost,
        // so the just-placed card is already in the count.
        let n = facedown_digivolution_count(ctx.game, me) as i32;
        // Q4778: exactly ONE opponent Digimon receives the reduction.
        let Some(iid) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_PICK)?
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::ModifyDp {
            iid,
            delta: -2000 * n,
            duration: Duration::ThisTurn,
        }]))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "EX9-025",
    name: "エアドラモン",
    card_type: CardType::Digimon,
    form: Form::Champion,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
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
        crate::TypeTrait::MYTHICAL_BEAST,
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
                "[When Attacking] [Once Per Turn] By placing your deck's top card face down as this Digimon's bottom digivolution card, to 1 of your opponent's Digimon, give -2000 DP for the turn for each of this Digimon's face-down digivolution cards.",
                "【アタック時】[ターンに1回]自分のデッキの上から1枚をこのデジモンの進化元の下に裏向きで置くことで、ターン終了まで、相手のデジモン1体をこのデジモンの裏向きの進化元1枚ごとに、DP-2000。",
                "【攻擊時】［每回合1次］從我方卡組上面將1張卡片背面朝上放置在此數碼寶貝的進化元下面，在回合結束前，此數碼寶貝每有1張背面朝上的進化元卡，對方1隻數碼寶貝的DP值-2000。",
                "【攻击时】[每回合1次]可将我方卡组最上方的1张卡牌正面朝下置于此数码宝贝的进化源最下方，直到回合结束为止，此数码宝贝每持有1张正面朝下的进化源，对方1只数码宝贝的DP-2000。",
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
                stages: &WHEN_ATTACKING_DEBUFF_STAGES,
            },
        ),
    ],
    // ＜Training＞ can also activate in the breeding area (§3-4-7 opt-in).
    main_in_breeding: true,
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Barrier)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Attacking]: with 1 pre-existing face-down card, placing 1 more (the deck-top cost) makes
    // the count 2, so 1 chosen opponent Digimon gets -4000 DP for the turn (Q4778: a single target).
    /// A non-Digimon security card, so the check raises no §13-1-8-3 security battle.
    static SEC: CardDef = CardDef {
        number: "T-SEC",
        name: "Secmon",
        card_type: CardType::Option,
        colors: &[Color::Yellow],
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

    // ＜Training＞ (`[Main]`): suspends itself and places the deck's top card face down.
    #[test]
    fn training_suspends_and_places_the_deck_top_facedown() {
        let reg = Registry::new(vec![&CARD, &OPP, &SEC]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX9-025"]));
        g.players[0].deck = vec!["T-SEC".into(), "T-SEC".into()];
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
        assert!(me.suspended);
        assert_eq!(me.facedown_digivolution().len(), 1);
        assert_eq!(c.players[0].deck.len(), 1);
    }

    // [When Attacking]: after paying the deck-top cost the face-down count is 2, so the chosen
    // opponent Digimon takes -4000 DP for the turn.
    #[test]
    fn place_deck_top_then_debuff_one_target() {
        let reg = Registry::new(vec![&CARD, &OPP, &SEC]);
        let mut g = base_game();
        let mut me = inst(1, &["EX9-025"]);
        me.set_facedown_digivolution(vec!["EX9-025".into()]); // 1 pre-existing
        g.players[0].battle.push(me);
        g.players[0].deck = vec!["T-SEC".into()]; // deck top pays the cost
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        g.players[1].security = vec!["T-SEC".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[Answer::Bool(true), Answer::Iids(vec![10])],
        );
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .expect("still there")
                .facedown_digivolution()
                .len(),
            2,
            "the cost was paid"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 10),
            7000 - 4000,
            "-2000 per face-down digivolution card, the new one included"
        );
    }

    // §15-7-4: placing the deck top is the player's choice — declining keeps it and debuffs nobody.
    #[test]
    fn declining_the_gate_pays_nothing() {
        let reg = Registry::new(vec![&CARD, &OPP, &SEC]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX9-025"]));
        g.players[0].deck = vec!["T-SEC".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"]));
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
            if d.prompt.label.as_ref() == Some(&PLACE_DEBUFF_GATE)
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
            crate::effective_dp(c, &reg, 10),
            7000,
            "declined → no DP reduction"
        );
    }
    // An empty deck makes the §15-7-2 cost unpayable, so nothing happens.
    #[test]
    fn empty_deck_skips_effect() {
        let reg = Registry::new(vec![&CARD, &OPP, &SEC]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX9-025"]));
        g.players[1].battle.push(inst(10, &["T-OPP"]));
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
        assert_eq!(crate::effective_dp(e.committed(), &reg, 10), 7000);
    }

    // Inherited ＜Barrier＞ is granted to the carrier below the top.
    #[test]
    fn inherited_grants_barrier() {
        static HOST: CardDef = CardDef {
            number: "T-HOST",
            name: "Hostmon",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            level: CardNumber::new(5),
            dp: CardNumber::new(6000),
            play_cost: CardNumber::new(6),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &HOST]);
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, &["EX9-025", "T-HOST"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Barrier));
    }
    #[test]
    fn inherited_keyword_changes_engine_outcome() {
        crate::persistent_test_support::assert_inherited_keyword(&CARD, Property::Barrier);
    }
}
