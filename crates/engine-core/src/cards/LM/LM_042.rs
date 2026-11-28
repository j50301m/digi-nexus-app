//! LM-042 Rasielmon（ラジエルモン） — Digimon / green/yellow / Lv.6 / DP 12000 / play 12.
//! Mega / Vaccine / Throne.
//! Digivolve: green/yellow Lv.5: cost 4.
//! Effect: [Special Digivolution Condition] [Digivolve] Lv.5 w/[Angel]/[Archangel] trait: Cost 3
//! ＜Security A. +1＞[On Play] [When Digivolving] Suspend 1 of your opponent's Digimon or Tamers. Then, until their turn ends, 1 of their Digimon or Tamers can't activate [When Digivolving] effects or unsuspend.[On Deletion] Place this card as the bottom security card.(Rule) Trait: Has [Three Great Angels].
//! Inherited: none
//! Security: none
//! Rules: §15-6, §15-8-3-7, §15-9, §15-10; source: https://digimoncard.com/rule/?card_no=LM-042

//! Official Q&A: Q5746, Q5747, Q5748, Q5749, Q5750.

use crate::cards::prelude::*;
use crate::decision::prompt::catalog::lm_042::*;
fn opponents(ctx: &Ctx) -> Vec<Iid> {
    ctx.game
        .battle(1 - ctx.controller)
        .filter(|i| {
            ctx.game
                .live_top(ctx.registry, &i.iid())
                .is_some_and(|d| d.is_digimon() || d.is_tamer())
        })
        .map(|i| i.iid())
        .collect()
}
fn suspend(ctx: &Ctx) -> RunResult {
    if let Some(iid) = ctx
        .pick_from_iids_prompt(opponents(ctx), 1, 1, &SUSPEND_PICK)?
        .first()
        .cloned()
    {
        Ok(Outcome::then_sequence(
            vec![Op::Suspend { iid }],
            |ctx, _| restrict(ctx),
        ))
    } else {
        restrict(ctx)
    }
}
fn restrict(ctx: &Ctx) -> RunResult {
    let Some(iid) = ctx
        .pick_from_iids_prompt(opponents(ctx), 1, 1, &RESTRICT_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    let duration = until_their_turn_end(ctx);
    Ok(Outcome::Sequence(vec![
        Op::Restrict {
            iid: iid.clone(),
            restriction: Restriction::WhenDigivolvingEffects,
            duration: duration.clone(),
        },
        Op::Restrict {
            iid,
            restriction: Restriction::Unsuspend,
            duration,
        },
    ]))
}
fn on_deletion(ctx: &Ctx) -> RunResult {
    Ok(match ctx.source_trash_index() {
        Some(index) => Outcome::Sequence(vec![Op::ToSecurityFromTrash {
            player: ctx.controller,
            index,
            top: false,
            face_up: false,
        }]),
        None => Outcome::Nothing,
    })
}

pub static CARD: CardDef = CardDef {
    number: "LM-042",
    name: "ラジエルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green, Color::Yellow],
    form: Form::Mega,
    attribute: Attribute::Vaccine,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    traits: &[crate::TypeTrait::THRONE],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(5),
            traits: &["天使型"],
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(5),
            traits: &["大天使型"],
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    properties: &[Property::SecurityAttack(1)],
    rule_traits: &["三大天使"],
    effects: &[
        Effect::new(
            When::OnPlayOrDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| suspend(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion(ctx),
            },
        ),
    ],
    effect_texts: &[
        EffectText {
            passive: &[PassiveEffectRef::Property(0)],
            id: "main-1",
            registrations: &[],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "＜Security A. +1＞",
                "≪Sアタック+1≫",
                "《S攻擊+1》",
                "《安防攻击+1》",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] Suspend 1 of your opponent's Digimon or Tamers. Then, until their turn ends, 1 of their Digimon or Tamers can't activate [When Digivolving] effects or unsuspend.",
                "【登場時】【進化時】相手のデジモン/テイマー1体をレストさせる。その後、相手のターン終了まで、相手のデジモン/テイマー1体の【進化時】効果は発揮せず、アクティブにならない。",
                "【登場時】【進化時】使對方1隻數碼寶貝/馴獸師休息。之後，在對方回合結束前，對方1隻數碼寶貝/馴獸師不會發揮【進化時】效果、無法為活動狀態。",
                "【登场时】【进化时】将对方的1只数码宝贝/驯兽师转换为休息状态。此后，直到对方的回合结束为止，对方的1只数码宝贝/驯兽师不发动【进化时】效果，且无法转换为活跃状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] Place this card as the bottom security card.",
                "【消滅時】このカードをセキュリティの下に置く。",
                "【消滅時】將這張卡片放置在安全區下面。",
                "【消灭时】将此卡牌置于安防区的最下方。",
            ),
        },
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Filler",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static BASE: CardDef = CardDef {
        number: "T-BASE",
        name: "Base",
        card_type: CardType::Digimon,
        colors: &[
            Color::Red,
            Color::Blue,
            Color::Yellow,
            Color::Green,
            Color::Black,
            Color::Purple,
        ],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static LOW: CardDef = CardDef {
        number: "T-LOW",
        name: "Low target",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static HIGH: CardDef = CardDef {
        number: "T-HIGH",
        name: "High target",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(14000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-TAMER",
        name: "Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow, Color::Black],
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    fn instance(iid: crate::Iid, stack: &[&str]) -> Instance {
        Instance::new(iid, stack.iter().map(|c| c.to_string()).collect())
    }
    fn game() -> Game {
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.memory = 10;
        g.turn_count = 3;
        g.players[0].deck = vec!["T-FILL".into(); 12];
        g.players[1].deck = vec!["T-FILL".into(); 12];
        g.players[0].security = vec!["T-FILL".into(); 3];
        g.players[1].security = vec!["T-FILL".into(); 6];
        g.ensure_next_iid(100);
        g
    }
    fn registry(extra: Vec<&'static CardDef>) -> Registry {
        let mut cards = vec![&CARD, &FILL, &BASE, &LOW, &HIGH, &TAMER];
        cards.extend(extra);
        Registry::new(cards)
    }
    fn digivolve() -> Action {
        Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        }
    }
    fn attack() -> Action {
        Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        }
    }
    fn scripted(e: &mut Engine, action: Action, answers: &[Answer]) {
        assert!(
            crate::legal_actions(e.committed(), e.registry())
                .unwrap()
                .contains(&action)
        );
        let mut step = e.act(action);
        let mut cursor = 0;
        for _ in 0..40 {
            if step != StepResult::AwaitDecision {
                break;
            }
            let answer = match e.decision().unwrap().kind.selection_kind() {
                DecisionKind::ChoosePendingEffect { options } => {
                    Answer::Number(options.len() as i32)
                }
                DecisionKind::OrderCards { selected, .. } => Answer::Indices(selected.clone()),
                _ => {
                    let value = answers
                        .get(cursor)
                        .unwrap_or_else(|| panic!("unexpected decision {:?}", e.decision()))
                        .clone();
                    cursor += 1;
                    value
                }
            };
            let saved = serde_json::to_vec(&e.snapshot()).unwrap();
            *e = Engine::restore(serde_json::from_slice(&saved).unwrap(), e.registry());
            step = e.answer_choice(answer);
        }
        assert_eq!(step, StepResult::Idle);
        assert_eq!(cursor, answers.len());
    }

    static REMOVE: CardDef = CardDef {
        number: "T-REMOVE",
        name: "Delete own",
        card_type: CardType::Option,
        colors: &[Color::Green],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let iid = ctx
                    .all_digimons(Filter::your_digimon())
                    .first()
                    .cloned()
                    .unwrap();
                Ok(Outcome::Sequence(vec![Op::Delete { iid }]))
            },
        })],
        ..CardDef::EMPTY
    };
    #[test]
    fn suspension_and_restrictions_may_target_different_digimon_or_tamers() {
        let reg = registry(vec![]);
        let mut g = game();
        g.players[0].battle.push(instance(1, &["T-BASE"]));
        g.players[0].hand = vec!["LM-042".into()];
        g.players[1].battle = vec![instance(20, &["T-HIGH"]), instance(21, &["T-TAMER"])];
        let mut e = Engine::new(g, &reg);
        scripted(
            &mut e,
            digivolve(),
            &[Answer::Iids(vec![20]), Answer::Iids(vec![21])],
        );
        assert!(e.committed().players[1].battle[0].suspended);
        assert!(!e.committed().players[1].battle[1].suspended);
        assert!(crate::restriction_active(
            e.committed(),
            &reg,
            21,
            Restriction::Unsuspend
        ));
        assert!(crate::restriction_active(
            e.committed(),
            &reg,
            21,
            Restriction::WhenDigivolvingEffects
        ));
        assert!(!crate::restriction_active(
            e.committed(),
            &reg,
            20,
            Restriction::Unsuspend
        ));
    }
    #[test]
    fn deletion_places_original_copy_face_down_on_bottom_security() {
        let reg = registry(vec![&REMOVE]);
        let mut g = game();
        g.players[0].battle.push(instance(1, &["T-FILL", "LM-042"]));
        g.players[0].trash.push("LM-042".into());
        g.players[0].hand = vec!["T-REMOVE".into()];
        let mut e = Engine::new(g, &reg);
        let before = serde_json::to_value(e.committed()).unwrap();
        let source_cid = before["players"][0]["battle"][0]["stack"][1]["card"]["identity"]["cid"]
            .as_u64()
            .unwrap();
        let old_trash_copy = before["players"][0]["trash"][0].clone();
        let old_trash_cid = old_trash_copy["identity"]["cid"].as_u64().unwrap();
        assert_ne!(source_cid, 0);
        assert_ne!(old_trash_cid, 0);
        assert_ne!(source_cid, old_trash_cid);
        scripted(
            &mut e,
            Action::UseOption {
                player: 0,
                hand_idx: 0,
            },
            &[],
        );
        assert!(e.committed().players[0].battle.is_empty());
        assert_eq!(e.committed().players[0].security.len(), 4);
        assert_eq!(
            e.committed().players[0].security[0].card.number().as_str(),
            "LM-042"
        );
        assert!(!e.committed().players[0].security[0].faceup);
        let after = serde_json::to_value(e.committed()).unwrap();
        assert_eq!(
            after["players"][0]["security"][0]["card"]["identity"]["cid"].as_u64(),
            Some(source_cid),
            "the deleted physical copy enters security"
        );
        assert_eq!(
            after["players"][0]["trash"][0], old_trash_copy,
            "the old same-number copy stays unchanged in its original trash slot"
        );
        assert_eq!(
            &after["players"][0]["security"].as_array().unwrap()[1..],
            before["players"][0]["security"].as_array().unwrap(),
            "the prior security cards keep their identities and order above the new bottom"
        );
        assert_eq!(
            e.committed().players[0]
                .trash
                .iter()
                .filter(|c| *c == "LM-042")
                .count(),
            1
        );
    }
    #[test]
    fn printed_security_attack_checks_two_cards() {
        let reg = registry(vec![]);
        let mut g = game();
        g.players[0].battle.push(instance(1, &["LM-042"]));
        let mut e = Engine::new(g, &reg);
        scripted(&mut e, attack(), &[]);
        assert_eq!(e.committed().players[1].security.len(), 4);
    }

    static DS_BASE: CardDef = CardDef {
        number: "T-DSBASE",
        name: "DS base",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        traits: &[crate::TypeTrait::DS],
        ..CardDef::EMPTY
    };
    #[test]
    fn suppression_blocks_digivolving_without_spending_the_attack_turn_limit() {
        let reg = registry(vec![&DS_BASE, &crate::cards::card_lm_041::CARD]);
        let mut g = game();
        g.players[0].battle.push(instance(1, &["T-BASE"]));
        g.players[0].hand = vec!["LM-042".into()];
        g.players[1].battle = vec![instance(20, &["T-DSBASE"]), instance(21, &["T-HIGH"])];
        g.players[1].hand = vec!["LM-041".into()];
        let mut e = Engine::new(g, &reg);
        scripted(
            &mut e,
            digivolve(),
            &[Answer::Iids(vec![21]), Answer::Iids(vec![20])],
        );
        scripted(&mut e, Action::Pass, &[]);
        assert_eq!(e.committed().turn, 1);
        scripted(
            &mut e,
            Action::Digivolve {
                player: 1,
                hand_idx: 0,
                target: 20,
            },
            &[Answer::Number(0)],
        );
        assert_eq!(e.committed().players[0].security.len(), 3);
        assert_eq!(e.committed().memory, 0);
        scripted(
            &mut e,
            Action::Attack {
                attacker: 20,
                target: crate::AttackTargetData::Player,
            },
            &[Answer::Iids(vec![1])],
        );
        assert!(crate::restriction_active(
            e.committed(),
            &reg,
            1,
            Restriction::Suspend
        ));
        assert_eq!(e.committed().players[0].security.len(), 2);
        scripted(&mut e, Action::Pass, &[]);
        assert!(!crate::restriction_active(
            e.committed(),
            &reg,
            20,
            Restriction::WhenDigivolvingEffects
        ));
    }

    static ANGEL: CardDef = CardDef {
        number: "T-ANGEL",
        name: "Angel source",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        traits: &[crate::TypeTrait::ANGEL],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        ..CardDef::EMPTY
    };
    static ARCHANGEL: CardDef = CardDef {
        number: "T-ARCHANGEL",
        name: "Archangel source",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        traits: &[crate::TypeTrait::ARCHANGEL],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        ..CardDef::EMPTY
    };
    #[test]
    fn angel_or_archangel_special_line_digivolves_for_three() {
        for base in ["T-ANGEL", "T-ARCHANGEL"] {
            let reg = registry(vec![&ANGEL, &ARCHANGEL]);
            let mut g = game();
            g.players[0].battle.push(instance(1, &[base]));
            g.players[0].hand = vec!["LM-042".into()];
            let mut e = Engine::new(g, &reg);
            scripted(&mut e, digivolve(), &[]);
            assert_eq!(e.committed().memory, 7);
            assert_eq!(
                e.committed().players[0].battle[0]
                    .stack_top()
                    .map(String::as_str),
                Some("LM-042")
            );
        }
    }
}
