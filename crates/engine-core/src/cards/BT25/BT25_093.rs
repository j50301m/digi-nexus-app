//! BT25-093 Ignition Flare（イグニッションフレア） — Option / Red / use cost 5 / [TS] / link card.
//! [Effect]
//!   ＜Use Req. ([TS] Trait)＞ (Specified cards let you ignore color requirements.)
//!   [Security] Activate this card's [Main] effects.
//!   [Main] Delete all of your opponent's Digimon with the lowest DP. If this effect didn't
//!     delete, trash 1 of your opponent's Option cards in the battle area. Then, you may link
//!     this card to 1 of your Digimon on the field without paying the cost.
//! [Link DP] DP+2000
//! [Link Condition] ＜Link＞ [TS] trait: Cost 3 (Plug this card from the hand or battle area
//!   sideways into the specified Digimon in the battle area.)
//! [Link Effect] [When Attacking] [Once Per Turn] Delete 1 of your opponent's Digimon with as
//!   much DP as this Digimon or less.
//! ja: ≪使用条件《特徴「TS」》≫（指定のカードで色条件を無視できる）【セキュリティ】このカードの
//!   【メイン】効果を発揮する。【メイン】最もDPの低い相手のデジモン全てを消滅させる。この効果で
//!   消滅しなかったなら、バトルエリアの相手のオプションカード1枚を破棄する。その後、このカードを
//!   エリアの自分のデジモン1体にコストを支払わずリンクできる。[リンクDP] DP+2000 [リンク条件]
//!   〈リンク〉特徴「TS」:コスト3 [リンク中効果]【アタック時】[ターン1回]このデジモンのDP以下の
//!   相手のデジモン1体を消滅させる。
//! Q&A: Q6436, Q6437, Q6438, Q6439, Q6440, Q6441, Q6443, Q6442.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt25_093::FALLBACK_PICK;
use crate::decision::prompt::catalog::bt25_093::LINK_ATTACK_PICK;
use crate::decision::prompt::catalog::bt25_093::LINK_TARGET;

fn use_requirement(card: &FieldCard<'_>) -> bool {
    crate::card_query::catalog::bt25_093::TRAIT_EXACT_1.matches(card)
}

/// The fallback pool (Q6436): opponent BATTLE instances whose face-up top is an Option card —
/// exactly the "placed in the battle area" family.
fn opponent_battle_options(ctx: &Ctx) -> Vec<Iid> {
    let opp = 1 - ctx.controller;
    ctx.game
        .battle(opp)
        .filter(|i| ctx.game.is_battle_option(ctx.registry, &i.iid()))
        .map(|i| i.iid())
        .collect()
}

/// The fallback clause: mandatory pick of 1 opponent battle-area Option → trash it.
/// No candidate → empty (the clause fizzles).
fn fallback_trash_ops(ctx: &Ctx) -> Result<Vec<Op>, NeedDecision> {
    let cands = opponent_battle_options(ctx);
    let mut ops = Vec::new();
    if let Some(iid) = ctx
        .pick_from_iids_prompt(cands, 1, 1, &FALLBACK_PICK)?
        .first()
        .cloned()
    {
        ops.push(Op::TrashOptionInBattle { iid });
    }
    Ok(ops)
}

fn fallback_then_link(ctx: &Ctx) -> RunResult {
    let ops = fallback_trash_ops(ctx)?;
    if ops.is_empty() {
        Ok(ops_or_nothing(self_link_ops(ctx)?))
    } else {
        Ok(Outcome::then_sequence(ops, |ctx, _| {
            Ok(ops_or_nothing(self_link_ops(ctx)?))
        }))
    }
}

fn main_delete_lowest(ctx: &Ctx) -> RunResult {
    let pool = ctx.all_digimons(Filter::opponent_digimon());
    let min = CardNumber::lowest(pool.iter().map(|i| ctx.dp(i)));
    if !min.exists() {
        return fallback_then_link(ctx);
    }
    let deletes = Simultaneous::Delete {
        targets: pool
            .into_iter()
            .filter(|i| ctx.game.dp(ctx.registry, i) == min)
            .collect(),
    }
    .into_ops();
    Ok(Outcome::then_sequence(deletes, |ctx, applied| {
        // Q6438: only actual deletions suppress the fallback.
        if applied.deleted_count() == 0 {
            fallback_then_link(ctx)
        } else {
            Ok(ops_or_nothing(self_link_ops(ctx)?))
        }
    }))
}

fn ops_or_nothing(ops: Vec<Op>) -> Outcome {
    if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    }
}

/// The controller's field Digimon — battle ∪ breeding (Q6441) — whose CURRENT top satisfies
/// THIS card's `[Link Condition]`.
fn self_link_candidates(ctx: &Ctx) -> Vec<Iid> {
    let card_id: CardId = CARD.number.to_string();
    ctx.game
        .battle(ctx.controller)
        .chain(ctx.game.breeding(ctx.controller))
        .map(|i| i.iid())
        .filter(|iid| ctx.link_condition_ok(&card_id, ctx.controller, iid))
        .collect()
}

/// The independent link choice follows the preceding operations.
fn self_link_ops(ctx: &Ctx) -> Result<Vec<Op>, NeedDecision> {
    let cands = self_link_candidates(ctx);
    let mut ops = Vec::new();
    if !cands.is_empty()
        && let Some(target) = ctx
            .pick_from_iids_prompt(cands, 0, 1, &LINK_TARGET)?
            .first()
            .cloned()
    {
        ops.push(Op::LinkThisCard { target });
    }
    Ok(ops)
}

/// `[Link Effect] [When Attacking] [OPT]`: delete 1 opponent Digimon with effective DP ≤ the
/// HOST's effective DP (link DP included).
fn link_attack_delete(ctx: &Ctx) -> RunResult {
    let Some(host) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let host_dp = ctx.game.dp(ctx.registry, &host);
    match ctx.pick_digimon_prompt(
        Filter::opponent_digimon().max_dp(host_dp),
        false,
        &LINK_ATTACK_PICK,
    )? {
        Some(iid) => Ok(Outcome::Sequence(vec![Op::Delete { iid }])),
        None => Ok(Outcome::Nothing),
    }
}

pub static CARD: CardDef = CardDef {
    number: "BT25-093",
    name: "イグニッションフレア",
    card_type: CardType::Option,
    colors: &[Color::Red],
    play_cost: CardNumber::new(5),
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
                "[Main] Delete all of your opponent's Digimon with the lowest DP. If this effect didn't delete, trash 1 of your opponent's Option cards in the battle area. Then, you may link this card to 1 of your Digimon on the field without paying the cost.",
                "【メイン】最もDPの低い相手のデジモン全てを消滅させる。この効果で消滅しなかったなら、バトルエリアの相手のオプションカード1枚を破棄する。その後、このカードをエリアの自分のデジモン1体にコストを支払わずリンクできる。",
                "【主要】消滅對方全數DP值最低的數碼寶貝。若以此效果沒有消滅，廢除對方1張戰鬥區的行動卡。之後，這張卡片不需耗費消耗值即可與我方1隻區域的數碼寶貝連線。",
                "【主要】消灭对方所有DP最低的数码宝贝。若通过此效果没有消灭，则丢弃对方战斗区中的1张选项卡牌。此后，可以不支付费用将此卡牌与我方区域中的1只数码宝贝链接。",
            ),
        },
        EffectText {
            passive: &[],
            id: "link-1",
            registrations: &[2],
            section: EffectSection::Link,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターン1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] Delete 1 of your opponent's Digimon with as much DP as this Digimon or less.",
                "【アタック時】[ターン1回]このデジモンのDP以下の相手のデジモン1体を消滅させる。",
                "【攻擊時】［每回合1次］消滅對方1隻DP值低於等於此數碼寶貝的數碼寶貝。",
                "【攻击时】[每回合1次]消灭对方1只DP不高于此数码宝贝DP的数码宝贝。",
            ),
        },
    ],
    effects: &[
        // [Main] (hand use): the mass lowest-DP delete, the "didn't delete" fallback, the link.
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_delete_lowest(ctx),
        }),
        // [Security] activates the complete Main effect.
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| main_delete_lowest(ctx),
            },
        ),
        // [Link Effect] [When Attacking] [OPT] on the host.
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Link,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| link_attack_delete(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // Red [TS] host — satisfies both the §4-22 red requirement and the [Link Condition].
    static TS3: CardDef = CardDef {
        number: "T-TS3",
        name: "Tsmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::TS],
        ..CardDef::EMPTY
    };
    static OPP_LOW: CardDef = CardDef {
        number: "T-OLOW",
        name: "Opplowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP_HIGH: CardDef = CardDef {
        number: "T-OHIGH",
        name: "Opphighmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static OPP_MID: CardDef = CardDef {
        number: "T-OMID",
        name: "Oppmidmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    // An Option sitting in the opponent's battle area (the placed-in-battle family).
    static OPP_OPTION: CardDef = CardDef {
        number: "T-OOPT",
        name: "Oppoption",
        card_type: CardType::Option,
        colors: &[Color::Black],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn reg() -> Registry {
        Registry::new(vec![
            &CARD,
            &TS3,
            &OPP_LOW,
            &OPP_HIGH,
            &OPP_MID,
            &OPP_OPTION,
            &FILLER,
        ])
    }

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 6;
        g.next_iid = 60;
        g
    }

    // [Main]: ALL tied-lowest opponent Digimon die (both 3000s; the 7000 survives — Q6437, no
    // pick), the delete resolved so no fallback, then the gated free self-link.
    #[test]
    fn main_deletes_all_tied_lowest_then_links() {
        let reg = reg();
        let mut g = game();
        g.players[0].hand = vec!["BT25-093".into()];
        g.players[0].battle.push(inst(1, &["T-TS3"]));
        g.players[1].battle.push(inst(10, &["T-OLOW"]));
        g.players[1].battle.push(inst(11, &["T-OLOW"]));
        g.players[1].battle.push(inst(12, &["T-OHIGH"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        // Box 1 has no decision (mass delete). The first pause is the link gate.
        assert!(matches!(
            e.decision().expect("gate").kind,
            DecisionKind::ChooseDigimon { min: 0, .. }
        ));

        assert_eq!(e.answer_choice(Answer::Iids(vec![1])), StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "tied lowest #1 deleted"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "tied lowest #2 deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 12),
            "the higher-DP one survives"
        );
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(
            host.links(),
            vec!["BT25-093".to_string()],
            "self-linked for free"
        );
        assert!(
            !c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"BT25-093".to_string()),
            "linked → not trashed"
        );
        assert_eq!(c.memory, 1, "use cost 5 paid; the link was free");
    }

    // No opponent Digimon at all: "didn't delete" — the fallback trashes 1 opponent battle-area
    // Option; the link is then declined so the used card falls to the trash.
    #[test]
    fn empty_pool_fallback_trashes_battle_option() {
        let reg = reg();
        let mut g = game();
        g.players[0].hand = vec!["BT25-093".into()];
        g.players[0].battle.push(inst(1, &["T-TS3"]));
        g.players[1]
            .battle
            .push(inst(20, &["T-OOPT"]).with_effect_placement()); // a placed battle-area Option
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![20])),
            StepResult::AwaitDecision
        );
        assert!(!e.game().players[1].battle.iter().any(|i| i.iid == 20));
        assert!(e.game().players[1].trash.iter().any(|c| c == "T-OOPT"));
        e = Engine::restore(e.snapshot(), &reg);
        assert!(matches!(
            e.decision().expect("gate").kind,
            DecisionKind::ChooseDigimon { min: 0, .. }
        ));
        assert_eq!(e.answer_choice(Answer::Iids(vec![])), StepResult::Idle); // decline the link
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 20),
            "the opponent's battle-area Option left the field"
        );
        assert!(
            c.players[1].trash.iter().any(|x| x == "T-OOPT"),
            "…into its owner's trash"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "BT25-093"),
            "the link was declined → the used Option was trashed (§9-1-5)"
        );
    }

    // [Link Effect] [When Attacking] [OPT]: only opponents with DP ≤ the host's (4000 + 2000
    // link DP = 6000) are candidates; the picked one is deleted.
    #[test]
    fn link_attack_deletes_dp_at_most_host() {
        let reg = reg();
        let mut g = game();
        let mut host = inst(1, &["T-TS3"]);
        host.links_mut().push("BT25-093".into());
        g.players[0].battle.push(host);
        g.players[1].battle.push(inst(10, &["T-OMID"])); // 6000 ≤ 6000 — a candidate
        g.players[1].battle.push(inst(11, &["T-OHIGH"])); // 7000 > 6000 — excluded
        g.players[1].security = vec![SecCard::down("T-FILL".into())];
        g.players[1].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player
            }),
            StepResult::AwaitDecision
        );
        match e.decision().expect("link pick").kind.selection_kind() {
            DecisionKind::ChooseDigimon { options, .. } => {
                assert_eq!(options, &vec![10], "only the ≤6000 opponent qualifies");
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
            "the ≤DP Digimon was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the higher-DP one stayed"
        );
    }

    // A test-only self-replacement: this Digimon never leaves. It makes Q6438's "the deletion
    // did not resolve" reachable THROUGH the Engine.
    static UNKILLABLE: CardDef = CardDef {
        number: "T-UNKILL",
        name: "Unkillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        effects: &[Effect::new(
            When::WouldLeave,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    let crate::LiveEvent::WouldLeave { iid, .. } = ctx.event.clone() else {
                        return Ok(crate::OutcomeData::Nothing);
                    };
                    if ctx.self_iid.clone() != Some(iid) {
                        return Ok(crate::OutcomeData::Nothing); // self-replacement only
                    }
                    Ok(crate::OutcomeData::Prevent(crate::PendingReplacementData {
                        cost_sequence: Vec::new(),
                        replace: crate::ReplaceData::PreventLeave,
                    }))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    // [Security] (effect index 1): the check activates the [Main] effect. The mandatory
    // lowest-DP delete is PREVENTED, so the continuation reads `deleted_count() == 0` on the
    // post-op board and runs the fallback; this fixture has no legal own link host.
    #[test]
    fn security_activates_main_and_fallback_when_prevented() {
        let reg = Registry::new(vec![
            &CARD,
            &TS3,
            &OPP_LOW,
            &OPP_HIGH,
            &OPP_MID,
            &OPP_OPTION,
            &FILLER,
            &UNKILLABLE,
        ]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = -5; // P0-VIEW axis: player 1 acts → negative
        g.next_iid = 60;
        g.players[1].battle.push(inst(9, &["T-OHIGH"])); // the attacker, 7000
        g.players[1].battle.push(inst(10, &["T-UNKILL"])); // 3000 — lowest, and it never leaves
        g.players[1]
            .battle
            .push(inst(20, &["T-OOPT"]).with_effect_placement()); // a placed battle-area Option
        g.players[0].security = vec![SecCard::down("BT25-093".into())];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 9,
                target: crate::AttackTargetData::Player,
            },
            &[Answer::Iids(vec![20])], // box 2's mandatory fallback pick
        );
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "the prevented target stayed on the board"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 20),
            "the \"didn't delete\" fallback trashed the opponent's battle-area Option"
        );
        assert!(
            c.players[1].trash.iter().any(|x| x == "T-OOPT"),
            "…into its owner's trash"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 9),
            "the 7000 attacker was never a lowest-DP target"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "BT25-093"),
            "§13-1-8-4: the checked Option went to the trash"
        );
    }

    #[test]
    fn fallback_fires_only_when_nothing_was_deleted() {
        let reg = Registry::new(vec![&CARD, &TS3, &OPP_LOW, &OPP_OPTION, &UNKILLABLE]);
        for protected_count in 0..=2 {
            let mut g = game();
            g.players[0].hand = vec!["BT25-093".into()];
            g.players[0].battle.push(inst(1, &["T-TS3"]));
            for i in 0..2 {
                let card = if i < protected_count {
                    "T-UNKILL"
                } else {
                    "T-OLOW"
                };
                g.players[1].battle.push(inst(10 + i, &[card]));
            }
            g.players[1]
                .battle
                .push(inst(20, &["T-OOPT"]).with_effect_placement());
            let mut e = Engine::new(g, &reg);
            assert_eq!(
                e.act(Action::UseOption {
                    player: 0,
                    hand_idx: 0
                }),
                StepResult::AwaitDecision
            );
            if matches!(
                e.decision().unwrap().kind,
                DecisionKind::ChooseReaction { .. }
            ) {
                assert_eq!(
                    e.answer_choice(Answer::Number(0)),
                    StepResult::AwaitDecision
                );
            }
            if protected_count == 2 {
                assert!(matches!(
                    e.decision().unwrap().kind,
                    DecisionKind::ChooseDigimon { .. }
                ));
                assert_eq!(
                    e.answer_choice(Answer::Iids(vec![20])),
                    StepResult::AwaitDecision
                );
            }
            assert!(matches!(
                e.decision().unwrap().kind,
                DecisionKind::ChooseDigimon { min: 0, .. }
            ));
            assert_eq!(
                e.game().players[1].battle.iter().any(|i| i.iid == 20),
                protected_count != 2
            );
            assert_eq!(
                e.game().players[1]
                    .battle
                    .iter()
                    .filter(|i| i.iid != 20)
                    .count(),
                protected_count as usize
            );
            assert_eq!(e.answer_choice(Answer::Iids(vec![])), StepResult::Idle);
        }
    }
}
