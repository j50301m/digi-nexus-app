//! EX9-015 Gizamon（ギザモン） — Blue Digimon, Lv.3, DP 1000, play cost 3, Rookie, Sea Animal/DM/Ver.5, Virus.
//! Digivolve: Blue cost 0 from Lv.2.
//! [Special Digivolution Condition] [Digivolve] Lv.2 w/[DM] trait: Cost 0.
//! Effect: ＜Training＞ (In the main phase, by suspending this Digimon, place your deck's top card
//!         face down as this Digimon's bottom digivolution card. This effect can also activate in the
//!         breeding area.)
//! Inherited: [When Attacking] [Once Per Turn] Trash the bottom digivolution card of 1 of your
//!            opponent's Digimon.
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex9_015::TRASH_BOTTOM_PICK;

/// Inherited `[When Attacking][OPT]`: trash the bottom digivolution card of 1 opponent Digimon.
/// Any of the opponent's Digimon may be chosen, one without digivolution cards included (Q2007); the trash then simply does nothing.
fn inherited_trash_bottom(ctx: &Ctx) -> RunResult {
    // §4-3-1: "1 of your opponent's Digimon" — a Tamer with cards under it is not a candidate.
    let candidates: Vec<Iid> = ctx
        .all_digimons(Filter::opponent_digimon())
        .into_iter()
        .collect();
    if candidates.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let picked = ctx.pick_from_iids_prompt(candidates, 1, 1, &TRASH_BOTTOM_PICK)?;
    let Some(iid) = picked.first().cloned() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::TrashBottomDigivolution {
        iid,
        count: Declared::Fixed(1),
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX9-015",
    name: "ギザモン",
    card_type: CardType::Digimon,
    form: Form::Rookie,
    colors: &[Color::Blue],
    attribute: Attribute::Virus,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] Lv.2 w/[DM] trait: Cost 0.
        DigivolveReq {
            level: Some(2),
            cost: 0,
            traits: &["DM"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::SEA_ANIMAL,
        crate::TypeTrait::DM,
        crate::TypeTrait::VER_5,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] Trash the bottom digivolution card of 1 of your opponent's Digimon.",
                "【アタック時】[ターンに1回]相手のデジモン1体の進化元を下から1枚破棄する。",
                "【攻擊時】［每回合1次］從最下面廢除對方1隻數碼寶貝的進化元卡1張。",
                "【攻击时】[每回合1次]丢弃对方1只数码宝贝最下方的1张进化源。",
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
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_trash_bottom(ctx),
            },
        ),
    ],
    // ＜Training＞ can also activate in the breeding area (§3-4-7 opt-in).
    main_in_breeding: true,
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static UNDER: CardDef = CardDef {
        number: "T-UNDER",
        name: "Undermon",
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

    // ＜Training＞ in the battle area: ActivateMain suspends self + places the deck top face down.
    #[test]
    fn training_suspends_and_places_deck_top() {
        let reg = Registry::new(vec![&CARD, &OPP, &UNDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(inst(1, &["EX9-015"]));
        g.players[0].deck = vec!["EX9-015".into(), "EX9-015".into()];
        assert!(
            legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::ActivateMain { iid: 1 })
        );
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle); // accept the ＜Training＞ gate
        let c = e.committed();
        assert!(c.players[0].battle[0].suspended);
        assert_eq!(c.players[0].battle[0].facedown_digivolution().len(), 1);
    }

    // Inherited [When Attacking]: pick the opponent's Digimon that HAS a digivolution card and trash
    // its bottom one; a bare-stacked opponent Digimon is not an eligible target.
    #[test]
    fn inherited_trashes_bottom_dv_of_opp() {
        let reg = Registry::new(vec![&CARD, &OPP, &UNDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        // Opp 10 has a digivolution card (UNDER at bottom, OPP top); opp 11 is bare (no dv card).
        g.players[1].battle.push(inst(10, &["T-UNDER", "T-OPP"]));
        g.players[1].battle.push(inst(11, &["T-OPP"]));
        let answers = [Answer::Iids(vec![10])];
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX9-015".into()),
            0,
            crate::LiveEvent::Attacking {
                iid: 1,
                target: crate::AttackTargetData::Player,

                facts: None,
            },
            When::WhenAttacking,
            None,
            None,
            None,
            &answers,
            0,
        );
        match inherited_trash_bottom(&ctx).expect("no pause") {
            crate::OutcomeData::Sequence(ops) => assert!(
                ops.iter()
                    .any(|o| matches!(&(o), crate::OpData::TrashBottomDigivolution {
                        iid: expected_instance_0,
                        count: Declared::Fixed(1),
                        ..
                    } if expected_instance_0.eq(&ctx.game.test_reference(10)))),
                "trashes opp 10's bottom digivolution card"
            ),
            other => panic!("expected ops, got {other:?}"),
        }
    }

    // A body big enough to survive its own attack, so the trashed stack is readable afterwards.
    static BIG: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };

    // effect[1] inherited `[When Attacking][OPT]`, end-to-end: declaring an attack with the carrier
    // trashes the chosen opponent Digimon's bottom digivolution card — a DIFFERENT Digimon from the
    // one being attacked, so the battle cannot be what removed the card.
    #[test]
    fn inherited_trashes_bottom_dv_end_to_end() {
        let reg = Registry::new(vec![&CARD, &OPP, &UNDER, &BIG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 3;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX9-015", "T-BIG"])); // Gizamon buried ⇒ inherited box
        let mut prey = inst(10, &["T-OPP"]); // bare ⇒ not a candidate; just the attack target
        prey.suspended = true;
        g.players[1].battle.push(prey);
        g.players[1].battle.push(inst(11, &["T-UNDER", "T-OPP"])); // the sole eligible candidate
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(10),
            },
            &[Answer::Iids(vec![11])],
        );
        let c = e.committed();
        let target = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 11)
            .expect("the untouched bystander");
        assert_eq!(
            target.stack(),
            vec!["T-OPP".to_string()],
            "its bottom digivolution card was trashed"
        );
        assert!(
            c.players[1].trash.iter().any(|x| x == "T-UNDER"),
            "…into its owner's trash"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the attacked Digimon lost the battle"
        );
    }

    // No opponent Digimon has a digivolution card ⇒ the inherited effect does nothing (no prompt).
    #[test]
    fn inherited_offers_a_bare_opponent_digimon() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("EX9-015".into()),
            0,
            crate::LiveEvent::Attacking {
                iid: 1,
                target: crate::AttackTargetData::Player,

                facts: None,
            },
            When::WhenAttacking,
            None,
            None,
            None,
            &[],
            0,
        );
        assert!(
            inherited_trash_bottom(&ctx).is_err(),
            "the bare Digimon is offered as the target (Q2007); the pick pauses"
        );
    }
}
