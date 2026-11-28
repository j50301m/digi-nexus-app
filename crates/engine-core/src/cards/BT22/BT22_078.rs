//! BT22-078 Boltmon（ボルトモン） — Digimon / Purple·Red / Lv.6 / DP 12000 / play 12 / Mega / Data / [Cyborg][CS].
//! Digivolve: Purple/Red Lv.5: Cost 4 (the two single-colour OR lines, §4-24).
//! [Effect]
//!   [Special Digivolution Condition] [Digivolve] Lv.5 w/[Flame]/[CS] trait: Cost 3
//!   ＜Rush＞
//!   [Your Turn] This Digimon gains all [Main] effects of its digivolution cards with the [Flame]
//!     trait.
//!   [When Attacking] [Once Per Turn] Delete 1 of your opponent's Digimon with the lowest level.
//! [Inherited] (none)
//! [Security] (none)
//! (no official Q&A)
//!
//! - digivolve: printed Purple/Red Lv.5 (cost 4, OR lines) + the special "Lv.5 w/[Flame]/[CS]" — the
//!   "[Flame]/[CS]" is [Flame] OR [CS] (a trait OR), which a single `DigivolveReq.traits` (ANDed) can't
//!   express → TWO separate cost-3 trait lines (Lv.5 [Flame] / Lv.5 [CS]).
//!
//! - effect[0] `[When Attacking][Once Per Turn]`: delete 1 opponent Digimon with the LOWEST level (a
//!   single lowest auto-takes; a level tie is a labeled pick — the BT20-079 idiom).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt22_078::DELETE_LOWEST_LEVEL;

/// `[When Attacking][Once Per Turn]`: delete 1 opponent Digimon with the lowest level (ties = labeled
/// pick; a single lowest auto-takes).
fn delete_lowest_level(ctx: &Ctx) -> RunResult {
    let opps = ctx.all_digimons(Filter::opponent_digimon());
    let min_lv = CardNumber::lowest(opps.iter().map(|iid| {
        top_card_def(ctx.game, ctx.registry, iid)
            .map_or(CardNumber::ABSENT, |d| d.effective_level())
    }));
    if !min_lv.exists() {
        return Ok(Outcome::Nothing); // no opponent Digimon
    }
    let ties: Vec<Iid> = opps
        .into_iter()
        .filter(|iid| {
            top_card_def(ctx.game, ctx.registry, iid)
                .map_or(CardNumber::ABSENT, |d| d.effective_level())
                == min_lv
        })
        .collect();
    if ties.len() == 1 {
        return Ok(match ties.first() {
            Some(only) => Outcome::Sequence(vec![Op::Delete { iid: only.clone() }]),
            None => Outcome::Nothing,
        });
    }
    let Some(target) = ctx
        .pick_from_iids_prompt(ties, 1, 1, &DELETE_LOWEST_LEVEL)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Delete { iid: target }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT22-078",
    name: "ボルトモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Red],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.5 w/[Flame] trait: Cost 3.
        DigivolveReq {
            level: Some(5),
            traits: &["火炎型"],
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.5 w/[CS] trait: Cost 3.
        DigivolveReq {
            level: Some(5),
            traits: &["CS"],
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::CYBORG, crate::TypeTrait::CS],
    // N5: "[Your Turn] gains all [Main] effects of its [Flame]-trait digivolution cards".
    effect_acquisitions: &[EffectAcquisition {
        active_at: ActiveAt::Top,
        turn: TurnScope::YourTurn,
        donors: EffectDonors::Traits {
            traits: &["火炎型"],
            level: None,
        },
        subset: EffectSubset::Main,
    }],
    properties: &[Property::Rush],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] Delete 1 of your opponent's Digimon with the lowest level.",
                "【アタック時】[ターンに1回]最もLv.の低い相手のデジモン1体を消滅させる。",
                "【攻擊時】［每回合1次］消滅對方1隻Lv.最低的數碼寶貝。",
                "【攻击时】[每回合1次]消灭对方1只Lv.数值最低的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[PassiveEffectRef::Acquisition(0)],
            id: "upper-review",
            registrations: &[],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] This Digimon gains all [Main] effects of its digivolution cards with the [Flame] trait.",
                "【自分のターン】このデジモンは、このデジモンの進化元にある特徴に「火炎型」を持つカードの【メイン】効果全てを得る。",
                "【我方回合】此數碼寶貝獲得此數碼寶貝的進化元中擁有「火焰型」特徵的卡片的全部【主要】效果。",
                "【我方的回合】此数码宝贝获得此数码宝贝进化源中拥有“火炎型”特征的卡牌的所有【主要】效果。",
            ),
        },
        EffectText {
            passive: &[PassiveEffectRef::Property(0)],
            id: "upper-review2",
            registrations: &[],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new("＜Rush＞", "≪速攻≫", "《速攻》", "《速攻》"),
        },
    ],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| delete_lowest_level(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP_L3: CardDef = CardDef {
        number: "T-L3",
        name: "OppL3",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP_L6: CardDef = CardDef {
        number: "T-L6",
        name: "OppL6",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    // A [Flame] Lv.5 with a `[Main]` (draw 1) that Boltmon absorbs.
    static FLAME_MAIN: CardDef = CardDef {
        number: "T-FLM",
        name: "フレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::FLAME],
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                        player: ctx.controller,
                        n: 1,
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    #[test]
    fn data_lines() {
        assert!(CARD.properties.contains(&Property::Rush));
        assert_eq!(
            CARD.effect_acquisitions[0].donors,
            EffectDonors::Traits {
                traits: &["火炎型"],
                level: None
            }
        );
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "dual-colour = OR lines"
        );
        assert_eq!(
            CARD.digivolve.iter().filter(|r| r.cost == 3).count(),
            2,
            "[Flame] OR [CS] = two cost-3 trait lines"
        );
    }

    // [When Attacking]: delete the opponent's LOWEST-level Digimon (the Lv.3, not the Lv.6).
    #[test]
    fn when_attacking_deletes_lowest_level() {
        let reg = Registry::new(vec![&CARD, &OPP_L3, &OPP_L6]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.next_iid = 30;
        // Boltmon on the field (able to attack); two opponent Digimon (Lv.3 + Lv.6).
        g.players[0].battle.push(inst(1, &["BT22-078"], false));
        g.players[1].battle.push(inst(10, &["T-L3"], true)); // suspended → a legal attack target
        g.players[1].battle.push(inst(11, &["T-L6"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![])); // single lowest-level auto-takes
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the Lv.3 (lowest) was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the Lv.6 survives"
        );
    }

    // N5: Boltmon (no printed [Main]) over a [Flame] [Main] under-card can activate the absorbed draw.
    #[test]
    fn absorbs_flame_main_effect() {
        let reg = Registry::new(vec![&CARD, &FLAME_MAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0]
            .battle
            .push(inst(1, &["T-FLM", "BT22-078"], false)); // [Flame] under Boltmon
        g.players[0].deck = vec!["T-FLM".into(); 3];
        let hand_before = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::ActivateMain { iid: 1 }), StepResult::Idle);
        assert_eq!(
            e.committed().players[0].hand.len(),
            hand_before + 1,
            "Boltmon activated the absorbed [Flame] [Main] (draw 1)"
        );
    }

    #[test]
    fn absorbed_main_is_rechecked_after_the_previous_main_attack() {
        let reg = Registry::new(vec![
            &CARD,
            &crate::cards::card_bt22_010::CARD,
            &crate::cards::card_bt22_074::CARD,
            &crate::cards::card_bt5_105::CARD,
        ]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0]
            .battle
            .push(inst(1, &["BT22-010", "BT22-074", "BT22-078"], false));
        g.players[1].security = vec!["BT5-105".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        let mut result = e.answer_choice(Answer::Number(0));
        for _ in 0..30 {
            if result != StepResult::AwaitDecision {
                break;
            }
            let answer = match e.decision().expect("decision").kind.selection_kind() {
                DecisionKind::YesNo | DecisionKind::Confirm => Answer::Bool(true),
                DecisionKind::ChooseMode { .. } => Answer::Number(1),
                DecisionKind::ChooseDigimon { .. } => Answer::Iids(vec![1]),
                DecisionKind::ChooseNumber { max, .. } => Answer::Number(*max),
                DecisionKind::ChoosePendingEffect { options } => {
                    Answer::Number(options.len() as i32)
                }
                other => panic!("unexpected decision: {other:?}"),
            };
            result = e.answer_choice(answer);
        }
        assert_eq!(result, StepResult::Idle);
        let g = e.committed();
        assert_eq!(g.players[0].battle[0].stack(), vec!["BT22-010".to_string()]);
        assert_eq!(g.players[0].trash.len(), 2);
        assert_eq!(g.memory, 6, "the removed SkullMeramon Main must not pay 3");
    }
}
