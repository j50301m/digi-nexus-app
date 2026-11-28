//! BT9-056 Dinotigermon（ディノタイガモン） — Green Digimon, Lv.6, DP 12000, play cost 12, Mega,
//! [Ancient Animal]/[X Antibody], Data.
//! Digivolve: Green/Blue Lv.5: Cost 4.
//! Effect: [Special Digivolution Condition] [Digivolve] 1 from [SaberLeomon]
//!         [When Attacking] If a card with [Leomon] in its name or [X Antibody] is in this Digimon's
//!         digivolution cards, suspend 1 of your opponent's Digimon or Tamers.
//!         [Your Turn][Once Per Turn] When an opponent's Digimon or Tamer becomes suspended,
//!         unsuspend this Digimon.
//! Inherited: (none)
//! Security: (none)
//!
//! References: Q1852, §8-1-2-1.

use crate::card_query::catalog::bt9_056 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt9_056::SUSPEND_PROMPT;
use crate::decision::prompt::catalog::bt9_056::UNSUSPEND_SELF;

/// "[Leomon] in its name OR [X Antibody] in this Digimon's digivolution cards" — name checks over
/// the under-cards (Q1852: [X Antibody] is a NAME reference, not a trait).
fn has_qualifying_under_card(ctx: &Ctx, me: Iid) -> bool {
    ctx.game.instance(&me).is_some_and(|inst| {
        inst.under_cards(ctx.registry).any(|(_, d)| {
            query::NAME_CONTAINS_LEOMON.matches(&d) || query::NAME_EXACT_X_ANTIBODY.matches(&d)
        })
    })
}

fn when_attacking(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !has_qualifying_under_card(ctx, me) {
        return Ok(Outcome::Nothing); // condition unmet
    }
    let cands = opponent_digimon_or_tamer(ctx);
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    match ctx
        .pick_from_iids_prompt(cands, 1, 1, &SUSPEND_PROMPT)?
        .first()
    {
        Some(target) => Ok(Outcome::Sequence(vec![Op::Suspend {
            iid: target.clone(),
        }])),
        None => Ok(Outcome::Nothing),
    }
}

fn on_opponent_suspended(ctx: &ActivationCtx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Event::Suspended { members } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if !members
        .iter()
        .any(|m| m.owner != ctx.controller && (m.facts.is_digimon || m.facts.is_tamer))
    {
        return Ok(Outcome::Nothing);
    }
    if !ctx.activation_gate(&UNSUSPEND_SELF)? {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: me }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT9-056",
    name: "ディノタイガモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] 1 from [SaberLeomon].
        DigivolveReq {
            cost: 1,
            name_exact: Some("サーベルレオモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::ANCIENT_ANIMAL,
        crate::TypeTrait::X_ANTIBODY,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] If a card with [Leomon] in its name or [X Antibody] is in this Digimon’s digivolution cards, suspend 1 of your opponent’s Digimon or Tamers.",
                "【アタック時】このデジモンの進化元に、名称に「レオモン」を含むカードか「X抗体」があるとき、相手のデジモンかテイマー1体をレストさせる。",
                "【攻擊時】此數碼寶貝的進化元中，有名稱包含「獅子獸」的卡片或「X抗體」時，使對方1隻數碼寶貝或馴獸師休息。",
                "【攻击时】当此数码宝贝的进化源中存在名称中包含“狮子兽”的卡牌或“X抗体”时，将对方的1只数码宝贝或1张驯兽师转换为休息状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn][Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn][Once Per Turn] When an opponent’s Digimon or Tamer becomes suspended, unsuspend this Digimon.",
                "【自分のターン】[ターンに1回]相手のデジモンかテイマーがレストしたとき、このデジモンをアクティブにできる。",
                "【我方回合】［每回合1次］對方的數碼寶貝或馴獸師休息時，此數碼寶貝可置為活動狀態。",
                "【我方的回合】[每回合1次]当对方的数码宝贝或驯兽师转换为休息状态时，可以将此数码宝贝转换为活跃状态。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_attacking(ctx),
            },
        ),
        Effect::new(
            When::WhenSuspended,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_opponent_suspended(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resting_target_public_attack_does_not_retrigger_unsuspension() {
        use crate::card_deadline_test_support as witness;
        let registry = Registry::new(crate::cards::all_cards());
        for owner in [0, 1] {
            let mut game = witness::mixed_suspension_game(owner);
            game.players[owner].battle = vec![witness::instance(1, &["EX1-027", "BT9-056"])];
            let mut engine = Engine::new(game, &registry);
            let step = witness::act(
                &mut engine,
                &registry,
                Action::Attack {
                    attacker: 1,
                    target: AttackTargetData::Player,
                },
            );
            assert_eq!(
                witness::default_pending_order(&mut engine, &registry, step),
                StepResult::AwaitDecision
            );
            witness::assert_iid_pick(&engine, SUSPEND_PROMPT.text(), &[10, 11]);
            assert_eq!(
                witness::answer(&mut engine, &registry, Answer::Iids(vec![10])),
                StepResult::Idle
            );
            assert!(
                engine.committed().players[owner]
                    .battle
                    .iter()
                    .any(|i| i.iid == 1 && i.suspended)
            );
            assert!(
                engine.committed().players[1 - owner]
                    .battle
                    .iter()
                    .any(|i| i.iid == 11 && !i.suspended)
            );
            assert_eq!(engine.committed().players[1 - owner].security.len(), 3);
            assert!(!engine.events().iter().any(|event| matches!(event, ClientEvent::SuspendChanged { card, suspended: false } if card.iid == Some(1))));
        }
    }
    use crate::decision::prompt::catalog::bt9_056::UNSUSPEND_SELF;

    static SABER: CardDef = CardDef {
        number: "T-SABER",
        name: "サーベルレオモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        traits: &[crate::TypeTrait::ANCIENT_ANIMAL],
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-TAM",
        name: "Tamermon",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [When Attacking]: with a [SaberLeomon] ([Leomon] in name) digivolution card, attacking suspends
    // 1 opponent Tamer (Op::Suspend works on Tamers), then the [When Suspended] reactor unsuspends
    // Dinotigermon — so after the attack it ends unsuspended.
    #[test]
    fn when_attacking_suspends_opp_and_self_reacts() {
        let reg = Registry::new(vec![&CARD, &SABER, &FOE, &TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 20;
        // Dinotigermon over [SaberLeomon] (Leomon in name), unsuspended (can attack the player).
        g.players[0]
            .battle
            .push(inst(1, &["T-SABER", "BT9-056"], false));
        g.players[0].deck = vec!["T-FOE".into(); 3];
        // Opponent: a Tamer to suspend + security so the player-attack resolves.
        g.players[1].battle.push(inst(10, &["T-TAM"], false));
        g.players[1].security = vec![];
        g.players[1].deck = vec!["T-FOE".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .is_some_and(|i| i.suspended),
            "the opponent's Tamer was suspended by [When Attacking]"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| !i.suspended),
            "Dinotigermon unsuspended itself via the [When Suspended] reactor"
        );
    }

    // No qualifying under-card → [When Attacking] does nothing (no suspend).
    #[test]
    fn no_suspend_without_qualifying_under_card() {
        let reg = Registry::new(vec![&CARD, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 20;
        // Dinotigermon over a non-[Leomon]/non-[X Antibody] under-card (T-FOE).
        g.players[0]
            .battle
            .push(inst(1, &["T-FOE", "BT9-056"], false));
        g.players[0].deck = vec!["T-FOE".into(); 3];
        g.players[1].battle.push(inst(10, &["T-FOE"], false));
        g.players[1].security = vec![];
        g.players[1].deck = vec!["T-FOE".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .is_some_and(|i| !i.suspended),
            "no qualifying under-card → no suspend"
        );
    }

    #[test]
    fn native_optional_unsuspend_can_be_declined() {
        let registry = crate::card_registry();
        for player in 0..2 {
            let opponent = 1 - player;
            let mut game = Game::new();
            game.turn = player;
            game.phase = Phase::Main;
            game.turn_count = 3;
            game.memory = if player == 0 { 10 } else { -10 };
            game.next_iid = 100;
            for seat in 0..2 {
                game.players[seat].deck = vec!["ST1-03".into(); 12];
                game.players[seat].security = vec!["ST1-03".into(); 2];
            }
            game.players[player]
                .battle
                .push(Instance::new(1, vec!["BT1-043".into(), "BT9-056".into()]));
            game.players[opponent]
                .battle
                .push(Instance::new(10, vec!["ST1-12".into()]));

            let mut engine = Engine::new(game, &registry);
            let initial = engine.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            });
            assert_eq!(
                crate::cards::common::choice_obligation_until(
                    &mut engine,
                    initial,
                    SUSPEND_PROMPT.text(),
                ),
                StepResult::AwaitDecision
            );
            let suspended = engine.answer_choice(Answer::Iids(vec![10]));
            assert_eq!(
                crate::cards::common::choice_obligation_until(
                    &mut engine,
                    suspended,
                    UNSUSPEND_SELF.text(),
                ),
                StepResult::AwaitDecision
            );
            assert_eq!(
                engine.decision().map(|decision| decision.prompt.intent),
                Some(crate::PickIntent::MayActivate)
            );
            let saved = serde_json::to_string(&engine.snapshot()).expect("serialize pause");
            let mut restored = Engine::restore(
                serde_json::from_str(&saved).expect("restore pause"),
                &registry,
            );
            assert_eq!(engine.answer_choice(Answer::Bool(false)), StepResult::Idle);
            assert_eq!(
                restored.answer_choice(Answer::Bool(false)),
                StepResult::Idle
            );
            for result in [&engine, &restored] {
                assert!(
                    result.committed().players[player]
                        .battle
                        .iter()
                        .find(|instance| instance.iid == 1)
                        .is_some_and(|instance| instance.suspended)
                );
                assert!(
                    result.committed().players[opponent]
                        .battle
                        .iter()
                        .find(|instance| instance.iid == 10)
                        .is_some_and(|instance| instance.suspended)
                );
            }
        }
    }
}
