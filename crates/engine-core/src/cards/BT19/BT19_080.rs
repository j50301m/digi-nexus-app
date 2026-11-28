//! BT19-080 Takato Matsuki（松田啓人） — Tamer / Red / play cost 4.
//! [Effect]
//!   [Start of Your Turn] If you have 2 or less memory, set it to 3.
//!   [Your Turn] When any of your Digimon digivolve into a Digimon with [Growlmon] or [Gallantmon] in
//!     its name, by suspending this Tamer, that Digimon gains ＜Raid＞ for the turn. Then, that Digimon
//!     attacks a player.
//! [Inherited] (none)
//! [Security] [Security] Play this card without paying the cost.
//! Q&A: Q3141 — once a Digimon is given ＜Raid＞ by this effect, it MUST attack if possible (you can't
//!   choose not to attack).
//!
//! - effect[2] `[Security]`: play this Tamer for free.
//!
//! References: §15-7, §16-23.

use crate::card_query::catalog::bt19_080 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt19_080::SUSPEND_GATE;

/// "[Growlmon] or [Gallantmon] in its name" — the digivolve target predicate (alias-aware).
fn growlmon_or_gallantmon(d: &impl CardFacts) -> bool {
    d.matches_name(&query::NAME_CONTAINS_GROWLMON)
        || d.matches_name(&query::NAME_CONTAINS_GALLANTMON)
}

fn start_of_turn(ctx: &Ctx) -> RunResult {
    if ctx.memory_for(ctx.controller) > 2 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::SetMemory {
        player: ctx.controller,
        value: 3,
    }]))
}

const WHEN_YOU_DIGIVOLVE_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.game.turn() != ctx.controller {
            return false; // [Your Turn]
        }
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // The digivolved instance's new top must be named [Growlmon] or [Gallantmon].
        let Event::Digivolved { iid: dv, .. } = ctx.event.clone() else {
            return false;
        };
        if !top_card_def(ctx.game, ctx.registry, dv).is_some_and(|d| growlmon_or_gallantmon(&d)) {
            return false;
        }
        // §15-7 cost = suspend THIS Tamer (optional; fail-closed when already suspended / restricted).
        if is_suspended(ctx.game, &me) || ctx.restricted(&me, Restriction::Suspend) || false {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&SUSPEND_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            let Event::Digivolved { iid: dv, .. } = ctx.event.clone() else {
                return Ok(Outcome::Nothing);
            };

            Ok(Outcome::Sequence(vec![
                Op::GrantKeyword {
                    targets: vec![dv.clone()],
                    keyword: Kw::Raid,
                    duration: Duration::ThisTurn,
                },
                // Q3141: the follow-up player attack is mandatory.
                Op::OptionalDigimonAttack {
                    attacker: dv,
                    scope: OptionalAttackScope::Player,
                    end_of_turn: false,
                },
            ]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT19-080",
    name: "松田啓人",
    card_type: CardType::Tamer,
    colors: &[Color::Red],
    play_cost: CardNumber::new(4),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-play",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Play this card without paying the cost.",
                "【セキュリティ】このカードをコストを支払わずに登場させる。",
                "【安全區】不需耗費消耗值即可登場。",
                "【安防】不支付费用登场此卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Turn]",
                "【自分のターン開始時】",
                "【我方回合開始時】",
                "【我方的回合开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Turn] If you have 2 or less memory, set it to 3.",
                "【自分のターン開始時】メモリーが2以下なら、3にする。",
                "【我方回合開始時】記憶體在2以下時，會變成3。",
                "【我方的回合开始时】若内存值不多于2，则将内存值变为3。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When any of your Digimon digivolve into a Digimon with [Growlmon] or [Gallantmon] in its name, by suspending this Tamer, that Digimon gains ＜Raid＞ for the turn. Then, that Digimon attacks a player.",
                "【自分のターン】自分のデジモンが名称に「グラウモン」/「デュークモン」を含むデジモンに進化したとき、このテイマーをレストさせることで、ターン終了まで、そのデジモンは≪突進≫を得る。その後、そのデジモンでプレイヤーにアタックする。",
                "【我方回合】我方數碼寶貝進化成名稱包含「古拉獸」/「紅蓮騎士獸」的數碼寶貝時，使此馴獸師休息，在回合結束前，該數碼寶貝獲得《突進》。之後，使用該數碼寶貝攻擊玩家。",
                "【我方的回合】当我方数码宝贝进化成名称中包含“古拉兽”/“公爵兽”的数码宝贝时，可将此驯兽师转换为休息状态，直到回合结束为止，该数码宝贝获得《突进》效果。此后，用该数码宝贝攻击玩家。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::StartOf(Phase::Unsuspend),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| start_of_turn(ctx),
            },
        ),
        Effect::staged(
            When::WhenYouDigivolve,
            StagedEffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &WHEN_YOU_DIGIVOLVE_STAGES,
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::PlayThisSecurityCard])),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Growlmon]-name Champion with a red Lv.3 digivolve line (so the digivolve succeeds).
    static GROWLMON: CardDef = CardDef {
        number: "T-GROW",
        name: "グラウモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static RED3: CardDef = CardDef {
        number: "T-R3",
        name: "ギルモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 100;
        g
    }

    #[test]
    fn start_of_turn_sets_memory_to_3() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = game();
        g.phase = Phase::Unsuspend;
        g.memory = 0;
        g.players[0].battle.push(on_field(1, "BT19-080"));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(e.committed().memory, 3, "memory set to 3");
    }

    // [Your Turn]: digivolving a Lv.3 INTO [Growlmon] suspends the Tamer, grants ＜Raid＞, and forces a
    // player attack (the opponent's security shrinks on the check).
    #[test]
    fn digivolve_into_growlmon_grants_raid_and_attacks_player() {
        let reg = Registry::new(vec![&CARD, &GROWLMON, &RED3, &FILLER]);
        let mut g = game();
        g.players[0].battle.push(on_field(1, "BT19-080")); // Tamer
        let mut base = on_field(2, "T-R3"); // red Lv.3 base (not summoning-sick → can attack)
        base.entered_turn = 0;
        g.players[0].battle.push(base);
        g.players[0].hand = vec!["T-GROW".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3]; // §8-1-3 draw
        g.players[1].security = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 2,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true)); // suspend gate yes
        }
        let c = e.committed();
        let mon = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("digivolved Digimon");
        assert_eq!(
            mon.stack_top().map(String::as_str),
            Some("T-GROW"),
            "digivolved into Growlmon"
        );
        // The ＜Raid＞ grant is `Duration::ThisTurn`, so it persists on the committed board after the
        // forced attack resolves (until end of turn).
        assert!(
            crate::has_keyword(c, &reg, 2, Property::Raid),
            "＜Raid＞ granted to the digivolved Digimon"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "the Tamer suspended as the cost"
        );
        assert!(
            c.players[1].security.is_empty(),
            "the forced player attack checked away the security"
        );
    }

    // Declining the suspend gate → no grant, no attack, Tamer stays unsuspended.
    #[test]
    fn decline_does_nothing() {
        let reg = Registry::new(vec![&CARD, &GROWLMON, &RED3, &FILLER]);
        let mut g = game();
        g.players[0].battle.push(on_field(1, "BT19-080"));
        let mut base = on_field(2, "T-R3");
        base.entered_turn = 0;
        g.players[0].battle.push(base);
        g.players[0].hand = vec!["T-GROW".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].security = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 2,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false)); // decline
        }
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "Tamer not suspended on decline"
        );
        assert_eq!(
            c.players[1].security.len(),
            1,
            "no forced attack on decline"
        );
    }

    #[test]
    fn security_plays_takato_free() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = game();
        g.turn = 1;
        g.memory = 0;
        g.players[1].battle.push(on_field(1, "T-FILL"));
        g.players[0].security = vec!["BT19-080".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT19-080")),
            "Takato played from security for free"
        );
    }
    #[test]
    fn paid_raid_declares_player_across_zero_before_optional_raid_retarget() {
        let reg = Registry::new(vec![&CARD, &GROWLMON, &RED3, &FILLER]);
        let mut g = game();
        g.memory = 1;
        g.players[0].battle = vec![on_field(1, "BT19-080"), on_field(2, "T-R3")];
        g.players[0].hand = vec!["T-GROW".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].battle = vec![
            on_field(10, "T-R3"),
            on_field(11, "T-FILL").with_suspended(true),
        ];
        g.players[1].security = vec!["T-FILL".into()];
        g.players[1].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut result = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 2,
        });
        let mut saw_raid = false;
        for _ in 0..30 {
            if result != StepResult::AwaitDecision {
                break;
            }
            let d = e.decision().expect("decision").clone();
            result = match d.kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::YesNo | DecisionKind::Confirm
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&SUSPEND_GATE) =>
                {
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseDigimon { options, min, .. } => {
                    saw_raid = true;
                    assert_eq!(options, vec![10]);
                    assert_eq!(min, 0, "Raid retarget is optional");
                    assert_eq!(e.game().memory, -1);
                    assert_eq!(e.game().turn, 0);
                    assert!(e.game().players[0].battle[0].suspended);
                    assert!(crate::has_keyword(e.game(), &reg, 2, Property::Raid));
                    assert_eq!(
                        d.prompt.attack.as_ref().map(|a| a.target),
                        Some(crate::AttackTargetData::Player)
                    );
                    assert!(e.events().iter().any(|ev| matches!(
                        ev,
                        ClientEvent::AttackDeclared {
                            target: None,
                            switched: false,
                            ..
                        }
                    )));
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                other => panic!("Q3141 allows no second attack refusal: {other:?}"),
            };
        }
        assert_eq!(result, StepResult::Idle);
        assert!(saw_raid);
        assert!(!e.committed().players[1].battle.iter().any(|i| i.iid == 10));
        assert_eq!(
            e.committed().players[1].security.len(),
            1,
            "Raid changed the player attack to battle"
        );
    }
}
