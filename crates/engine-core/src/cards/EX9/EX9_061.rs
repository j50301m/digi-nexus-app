//! EX9-061 Devimon（デビモン） — Purple Digimon, Lv.4, DP 5000, play cost 5, Champion, Fallen Angel/DM/Ver.1,
//! Virus.
//! Digivolve: Purple cost 2 from Lv.3.
//! [Special Digivolution Condition] [Digivolve] Lv.3 w/[DM] trait: Cost 2.
//! Effect: ＜Training＞ (In the main phase, by suspending this Digimon, place your deck's top card
//!         face down as this Digimon's bottom digivolution card. This effect can also activate in the
//!         breeding area.)
//!         [When Attacking] [Once Per Turn] By placing your deck's top card face down as this
//!         Digimon's bottom digivolution card, delete 1 of your opponent's level 3 or lower Digimon.
//!         For every 2 of this Digimon's face-down digivolution cards, add 1 to this effect's level
//!         maximum.
//! Inherited: ＜Retaliation＞ (When only this Digimon is deleted in battle, delete the Digimon it
//!            battled.)
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex9_061::PLACE_DELETE_GATE;

use crate::decision::prompt::catalog::ex9_061::DELETE_PICK;

/// `[When Attacking][OPT]`: place the deck top face down (cost), then delete 1 opponent Digimon with
/// level ≤ 3 + (face-down count / 2).
static WHEN_ATTACKING_DELETE_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&PLACE_DELETE_GATE),
    payment: CostPlan::One(CostPart::PlaceOwnDeckTopFacedownUnderSelf),
    benefit: &EffectStage::Process(|ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return Ok(Outcome::Nothing);
        };

        // The count is read AFTER the cost, so the just-placed card is already in it.
        // "For EVERY 2 of this Digimon's face-down digivolution cards, add 1 to the level
        // maximum" → level cap = 3 + N/2.
        let n = facedown_digivolution_count(ctx.game, me);
        let level_cap = 3 + (n / 2) as u8;
        // Mandatory delete pick within the level cap; no target ⇒ skip.
        let Some(iid) = ctx.pick_digimon_prompt(
            Filter::opponent_digimon().max_level(level_cap),
            false,
            &DELETE_PICK,
        )?
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::Delete { iid }]))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "EX9-061",
    name: "デビモン",
    card_type: CardType::Digimon,
    form: Form::Champion,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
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
        crate::TypeTrait::FALLEN_ANGEL,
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
                "[When Attacking] [Once Per Turn] By placing your deck's top card face down as this Digimon's bottom digivolution card, delete 1 of your opponent's level 3 or lower Digimon. For every 2 of this Digimon's face-down digivolution cards, add 1 to this effect's level maximum.",
                "【アタック時】[ターンに1回]自分のデッキの上から1枚をこのデジモンの進化元の下に裏向きで置くことで、Lv.3以下の相手のデジモン1体を消滅させる。このデジモンの裏向きの進化元2枚ごとに、この効果のLv.上限+1。",
                "【攻擊時】［每回合1次］從我方卡組上面將1張卡片背面朝上放置在此數碼寶貝的進化元下面，並消滅對方1隻Lv.3以下的數碼寶貝。此數碼寶貝每有2張背面朝上的進化元卡，此效果的Lv.上限+1。",
                "【攻击时】[每回合1次]可将我方卡组最上方的1张卡牌正面朝下置于此数码宝贝的进化源最下方，并消灭对方1只等级不高于Lv.3的数码宝贝。此数码宝贝每持有2张正面朝下的进化源，此效果的Lv.数值上限+1。",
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
                stages: &WHEN_ATTACKING_DELETE_STAGES,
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
            grants: &[Modifier::Keyword(Property::Retaliation)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP_L3: CardDef = CardDef {
        number: "T-L3",
        name: "OppL3",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP_L4: CardDef = CardDef {
        number: "T-L4",
        name: "OppL4",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    /// A non-Digimon security card, so the check raises no §13-1-8-3 security battle.
    static SEC: CardDef = CardDef {
        number: "T-SEC",
        name: "Secmon",
        card_type: CardType::Option,
        colors: &[Color::Purple],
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

    /// Attack the player with Devimon (iid 1) carrying `pre` face-down digivolution cards;
    /// `script` answers the `[When Attacking]` delete.
    fn attack_with_facedown(pre: usize, script: &[Answer]) -> Game {
        let reg = Registry::new(vec![&CARD, &OPP_L3, &OPP_L4, &SEC]);
        let mut g = base_game();
        let mut me = inst(1, &["EX9-061"]);
        me.set_facedown_digivolution((0..pre).map(|_| "T-SEC".to_string()).collect());
        g.players[0].battle.push(me);
        g.players[0].deck = vec!["T-SEC".into()]; // the deck top pays the cost
        g.players[1].battle.push(inst(10, &["T-L3"]));
        g.players[1].battle.push(inst(11, &["T-L4"]));
        g.players[1].security = vec!["T-SEC".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            script,
        );
        e.committed().clone()
    }

    // ＜Training＞ (`[Main]`): suspends itself and places the deck's top card face down.
    #[test]
    fn training_suspends_and_places_the_deck_top_facedown() {
        let reg = Registry::new(vec![&CARD, &SEC]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX9-061"]));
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
    }

    // No pre-existing face-down: after placing the deck top, N = 1 → cap = 3 + 1/2 = 3. A level-3
    // opponent is deletable; the level-4 one is out of the pool.
    #[test]
    fn base_cap_deletes_level3_not_level4() {
        let c = attack_with_facedown(0, &[Answer::Bool(true), Answer::Iids(vec![10])]);
        assert!(!c.players[1].battle.iter().any(|i| i.iid == 10));
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the level-4 opponent is above the cap"
        );
    }

    // 3 pre-existing face-down: after placing, N = 4 → cap = 3 + 4/2 = 5, so the level-4 opponent
    // is now a legal target.
    #[test]
    fn three_facedown_raises_cap_to_five() {
        let c = attack_with_facedown(3, &[Answer::Bool(true), Answer::Iids(vec![11])]);
        assert!(!c.players[1].battle.iter().any(|i| i.iid == 11));
    }

    // §15-7-4: placing the deck top is the player's choice — declining keeps it and deletes nobody.
    #[test]
    fn declining_the_gate_pays_nothing() {
        let reg = Registry::new(vec![&CARD, &OPP_L3, &OPP_L4, &SEC]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX9-061"]));
        g.players[0].deck = vec!["T-SEC".into()];
        g.players[1].battle.push(inst(10, &["T-L3"]));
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
            if d.prompt.label.as_ref() == Some(&PLACE_DELETE_GATE)
                && d.prompt.intent == PickIntent::MayActivate
            {
                saw_gate = true;
            }
            r = e.answer_choice(Answer::Bool(false));
        }
        assert!(saw_gate, "the deck-top placement was offered as a gate");
        let c = e.committed();
        assert_eq!(c.players[0].deck.len(), 1, "declined → the deck is intact");
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "declined → nothing was deleted"
        );
    }
    // An empty deck makes the §15-7-2 cost unpayable, so the delete never happens.
    #[test]
    fn empty_deck_skips_the_effect() {
        let reg = Registry::new(vec![&CARD, &OPP_L3, &OPP_L4, &SEC]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX9-061"]));
        g.players[1].battle.push(inst(10, &["T-L3"]));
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
        assert!(e.committed().players[1].battle.iter().any(|i| i.iid == 10));
    }

    #[test]
    fn inherited_grants_retaliation() {
        let reg = Registry::new(vec![&CARD, &OPP_L3]);
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, &["EX9-061", "T-L3"]));
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::Retaliation,
            true,
        );
        assert!(crate::has_keyword(&g, &reg, 1, Property::Retaliation));
    }
}
