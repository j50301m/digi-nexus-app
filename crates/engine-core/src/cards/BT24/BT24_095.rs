//! BT24-095 Sonic Shot（ソニックショット） — Option / Green / play cost 3 / [TS] / link card.
//! [Effect]
//!   While you have a [TS] trait Digimon or Tamer on the field, you can ignore this card's color
//!     requirements.
//!   [Security] Activate this card's [Main] effects.
//!   [Main] Suspend 1 of your opponent's Digimon or Tamers. It can't unsuspend in their next
//!     unsuspend phase. Then, you may link this card to 1 of your Digimon on the field without
//!     paying the cost.
//! [Link DP] DP+2000
//! [Link Condition] ＜Link＞ [TS] trait: Cost 3 (Plug this card from the hand or battle area
//!   sideways into the specified Digimon in the battle area.)
//! [Link Effect] [When Attacking] [Once Per Turn] Return 1 of your opponent's suspended Digimon
//!   to the hand.
//! [Inherited] (none)
//! ja: エリアに特徴に「TS」を持つ自分のデジモン/テイマーがいる間、このカードは色条件を無視できる。
//!     【セキュリティ】このカードの【メイン】効果を発揮する。【メイン】相手のデジモン/テイマー1体を
//!     レストさせる。次の相手のアクティブフェイズでは、そのデジモン/テイマーはアクティブにならない。
//!     その後、このカードをエリアの自分のデジモン1体にコストを支払わずにリンクできる。
//!     [リンクDP] DP+2000 [リンク条件]〈リンク〉特徴「TS」:コスト3
//!     [リンク中効果]【アタック時】[ターンに1回]レスト状態の相手のデジモン1体を手札に戻す。
//!
//! Q&A (Q5697–Q5701): identical rulings to BT24-091 (Q5682–Q5686 twin).
//! Q&A: Q5697, Q5701, Q5682, Q5686, Q5698, Q5699, Q5700.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt24_095::LINK_ATTACK_PICK;
use crate::decision::prompt::catalog::bt24_095::LINK_TARGET;
use crate::decision::prompt::catalog::bt24_095::SUSPEND_PICK;

fn use_requirement(card: &FieldCard<'_>) -> bool {
    crate::card_query::catalog::bt24_095::TRAIT_EXACT_1.matches(card)
}

/// The field includes breeding; free linking still requires the printed condition.
fn self_link_candidates(ctx: &Ctx) -> Vec<Iid> {
    let card_id: CardId = CARD.number.to_string();
    ctx.game
        .battle(ctx.controller)
        .chain(ctx.game.breeding(ctx.controller))
        .map(|i| i.iid())
        .filter(|iid| ctx.link_condition_ok(&card_id, ctx.controller, iid))
        .collect()
}

fn self_link(ctx: &Ctx) -> RunResult {
    let cands = self_link_candidates(ctx);
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(target) = ctx
        .pick_from_iids_prompt(cands, 0, 1, &LINK_TARGET)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::LinkThisCard { target }]))
}

/// The FIRST clause, shared by `[Main]` and `[Security]`: suspend 1 opponent Digimon/Tamer + lock
/// its next unsuspend.
fn suspend_clause(ctx: &Ctx) -> Result<Vec<Op>, NeedDecision> {
    let mut ops = Vec::new();
    // The unsuspend restriction also applies to a target that is already suspended.
    let cands = ctx
        .game
        .battle(1 - ctx.controller)
        .filter(|i| {
            top_card_def(ctx.game, ctx.registry, i.iid())
                .is_some_and(|d| d.is_digimon() || d.is_tamer())
        })
        .map(|i| i.iid())
        .collect();
    if let Some(t) = ctx
        .pick_from_iids_prompt(cands, 1, 1, &SUSPEND_PICK)?
        .first()
        .cloned()
    {
        ops.push(Op::Suspend { iid: t.clone() });
        // "It can't unsuspend in their next unsuspend phase." — the one-shot marker (works on a
        // Tamer too; the buff rides the battle instance and the unsuspend loop consumes it).
        ops.push(Op::SkipNextUnsuspend { iid: t });
    }
    Ok(ops)
}

fn main_hand(ctx: &Ctx) -> RunResult {
    let ops = suspend_clause(ctx)?;
    if ops.is_empty() {
        self_link(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, |ctx, _| self_link(ctx)))
    }
}

/// `[Link Effect] [When Attacking] [OPT]`: on the HOST, return 1 opponent SUSPENDED Digimon.
fn link_attack_return(ctx: &Ctx) -> RunResult {
    if let Some(t) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().suspended(true),
        false,
        &LINK_ATTACK_PICK,
    )? {
        return Ok(Outcome::Sequence(vec![Op::ReturnToHand { iid: t }]));
    }
    Ok(Outcome::Nothing)
}

pub static CARD: CardDef = CardDef {
    number: "BT24-095",
    name: "ソニックショット",
    card_type: CardType::Option,
    colors: &[Color::Green],
    play_cost: CardNumber::new(3),
    traits: &[crate::TypeTrait::TS],
    link: Some(LinkReq {
        min_level: None,
        traits: &["TS"],
        name: None,
        cost: 3,
        name_exact: None,
        in_text: None,
    }),
    link_dp: 2000,
    use_requirement: Some(use_requirement),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-main",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Activate this card's [Main] effects.",
                "【セキュリティ】このカードの【メイン】効果を発揮する。",
                "【安全區】發揮這張卡片的【主要】效果。",
                "【安防】发动此卡牌的【主要】效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] Suspend 1 of your opponent's Digimon or Tamers. It can't unsuspend in their next unsuspend phase. Then, you may link this card to 1 of your Digimon on the field without paying the cost.",
                "【メイン】相手のデジモン/テイマー1体をレストさせる。次の相手のアクティブフェイズでは、そのデジモン/テイマーはアクティブにならない。その後、このカードをエリアの自分のデジモン1体にコストを支払わずにリンクできる。",
                "【主要】使對方1隻數碼寶貝/馴獸師休息。在下一個對方活動階段，該數碼寶貝/馴獸師無法為活動狀態。之後，這張卡片不需耗費消耗值即可與我方區域1隻數碼寶貝連線。",
                "【主要】将对方的1只数码宝贝/驯兽师转换为休息状态。在下个对方的激活阶段中，该数码宝贝/驯兽师无法转换为活跃状态。此后，可以不支付费用将此卡牌与我方区域中的1只数码宝贝链接。",
            ),
        },
        EffectText {
            passive: &[],
            id: "link-1",
            registrations: &[2],
            section: EffectSection::Link,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] Return 1 of your opponent's suspended Digimon to the hand.",
                "【アタック時】[ターンに1回]レスト状態の相手のデジモン1体を手札に戻す。",
                "【攻擊時】［每回合1次］將對方1隻休息狀態的數碼寶貝放回手牌。",
                "【攻击时】[每回合1次]将对方1只休息状态的数码宝贝放回到其手牌中。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_hand(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| main_hand(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Link,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| link_attack_return(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static TS3: CardDef = CardDef {
        number: "T-TS3",
        name: "Tsmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::TS],
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        ..CardDef::EMPTY
    };
    static OTAMER: CardDef = CardDef {
        number: "T-OTAM",
        name: "Opptamer",
        card_type: CardType::Tamer,
        colors: &[Color::Black],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Attackmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn reg() -> Registry {
        Registry::new(vec![&CARD, &TS3, &OPP, &OTAMER])
    }

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 60;
        g
    }

    // [Main]: suspend an opponent TAMER (the "or Tamers" half), mark it skip-next-unsuspend, then
    // self-link to a battle [TS] host.
    #[test]
    fn main_suspends_tamer_marks_skip_and_links() {
        let reg = reg();
        let mut g = game();
        g.players[0].hand = vec!["BT24-095".into()];
        g.players[0].battle.push(inst(1, &["T-TS3"])); // green [TS] host (§4-22 source)
        g.players[1].battle.push(inst(10, &["T-OTAM"])); // opponent Tamer
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![10])),
            StepResult::AwaitDecision
        ); // suspend pick
        assert!(
            e.game().players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .unwrap()
                .suspended
        );
        assert_eq!(
            e.answer_choice(Answer::Bool(true)),
            StepResult::AwaitDecision
        ); // link gate
        assert_eq!(e.answer_choice(Answer::Iids(vec![1])), StepResult::Idle); // link target
        let c = e.committed();
        let tamer = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("tamer");
        assert!(tamer.suspended, "the opponent Tamer was suspended");
        assert!(
            tamer
                .buffs()
                .iter()
                .any(|b| matches!(b.kind, BuffKind::SkipUnsuspend)),
            "the skip-next-unsuspend marker rides the Tamer"
        );
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(host.links(), vec!["BT24-095".to_string()], "self-linked");
        assert!(
            !c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"BT24-095".to_string()),
            "linked → not trashed"
        );
    }

    #[test]
    fn already_suspended_tamer_still_gets_the_unsuspend_restriction() {
        let reg = reg();
        let mut g = game();
        g.players[0].hand = vec!["BT24-095".into()];
        g.players[0].battle.push(inst(1, &["T-TS3"]));
        let mut tamer = inst(10, &["T-OTAM"]);
        tamer.suspended = true;
        g.players[1].battle.push(tamer);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        match e.decision().unwrap().kind.selection_kind() {
            DecisionKind::ChooseDigimon { options, .. } => assert_eq!(options, &[10]),
            other => panic!("expected the already suspended target, got {other:?}"),
        }
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![10])),
            StepResult::AwaitDecision
        );
        assert!(
            e.game().players[1].battle[0]
                .buffs()
                .iter()
                .any(|b| matches!(b.kind, BuffKind::SkipUnsuspend))
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![])), StepResult::Idle);
        assert!(e.committed().players[1].battle[0].suspended);
        assert!(
            e.committed().players[0]
                .trash
                .iter()
                .any(|c| c == "BT24-095")
        );
        assert!(e.committed().players[0].battle[0].links().is_empty());
    }

    // M16 (Q5700): with the sole [TS] host in BREEDING, the suspend lands on the opponent, then
    // the link-target pick offers ONLY the breeding host. Reverting the candidate scan to
    // battle-only leaves no candidate → no link.
    #[test]
    fn self_link_targets_breeding_host() {
        let reg = reg();
        let mut g = game();
        g.players[0].hand = vec!["BT24-095".into()];
        g.players[0].breeding.push(inst(3, &["T-TS3"])); // sole [TS] host, in breeding
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        assert!(
            crate::legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::UseOption {
                    player: 0,
                    hand_idx: 0
                }),
            "a breeding [TS] Digimon waives the green colour requirement (Q5697)"
        );
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![10])),
            StepResult::AwaitDecision
        ); // suspend pick
        assert!(matches!(
            e.decision().expect("gate").kind,
            DecisionKind::ChooseDigimon { min: 0, .. }
        ));
        match e.decision().expect("link target").kind.selection_kind() {
            DecisionKind::ChooseDigimon { options, .. } => {
                assert_eq!(
                    options,
                    &vec![3],
                    "only the breeding [TS] host qualifies (Q5700)"
                );
            }
            other => panic!("expected ChooseDigimon, got {other:?}"),
        }
        assert_eq!(e.answer_choice(Answer::Iids(vec![3])), StepResult::Idle);
        let c = e.committed();
        let breeder = c.players[0]
            .breeding
            .iter()
            .find(|i| i.iid == 3)
            .expect("breeding host");
        assert_eq!(
            breeder.links(),
            vec!["BT24-095".to_string()],
            "the Option linked onto the BREEDING-area Digimon (Q5700)"
        );
    }

    // [Link Effect] [When Attacking]: the linked host, on attack, returns 1 opponent SUSPENDED
    // Digimon (an unsuspended one is NOT a candidate).
    #[test]
    fn link_attack_returns_suspended_only() {
        let reg = reg();
        let mut g = game();
        let mut host = inst(1, &["T-TS3"]);
        host.links_mut().push("BT24-095".into());
        g.players[0].battle.push(host);
        let mut susp = inst(10, &["T-OPP"]);
        susp.suspended = true; // the only valid return target
        g.players[1].battle.push(susp);
        g.players[1].battle.push(inst(11, &["T-OPP"])); // unsuspended — excluded
        g.players[1].security = vec![SecCard::down("T-OPP".into())];
        g.players[1].deck = vec!["T-OPP".into(); 3];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player
            }),
            StepResult::AwaitDecision
        );
        match e
            .decision()
            .expect("link return pick")
            .kind
            .selection_kind()
        {
            DecisionKind::ChooseDigimon { options, .. } => {
                assert_eq!(
                    options,
                    &vec![10],
                    "only the suspended opponent Digimon is returnable"
                );
            }
            other => panic!("expected ChooseDigimon, got {other:?}"),
        }
        let mut r = e.answer_choice(Answer::Iids(vec![10]));
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the suspended Digimon returned"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the unsuspended one stayed"
        );
    }

    // No eligible own host: the security effect suspends without linking.
    #[test]
    fn security_body_only_suspends() {
        let reg = Registry::new(vec![&CARD, &OTAMER, &ATTACKER]);
        let mut g = game();
        g.turn = 1;
        g.memory = -3;
        g.players[1].battle.push(inst(1, &["T-ATK"]));
        g.players[1].battle.push(inst(10, &["T-OTAM"]));
        g.players[0].security = vec!["BT24-095".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let tamer = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("tamer");
        assert!(tamer.suspended, "the opponent Tamer was suspended");
        assert!(
            !c.players[0].battle.iter().any(|i| !i.links().is_empty()),
            "no self-link without an eligible own host"
        );
    }
}
