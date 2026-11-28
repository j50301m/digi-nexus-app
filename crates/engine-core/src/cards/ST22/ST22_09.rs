//! ST22-09 High-Speed Plug-In H（高速プラグインH） (高速プラグインH) — Blue Option, play cost 3, [Plug-In].
//! Effect: While you have a Tamer, you can ignore this card's color requirements.
//!         [Security] Until your turn ends, 1 of your opponent's Digimon or Tamers can't
//!         suspend. Then, add this card to the hand.
//!         [Main] You may link this card to 1 of your Digimon without paying the cost. Then,
//!         1 of your opponent's Digimon or Tamers can't suspend until their turn ends.
//!         [Link DP] +2000 DP
//!         [Link Condition] ＜Link＞ Lv. 3 or higher: Cost 2 (Plug this card from the hand or
//!         battle area sideways into the specified Digimon in the battle area.)
//!         [Link Effect] ＜Jamming＞ (This Digimon can't be deleted in battles against
//!         Security Digimon.)
//! Inherited: (none)
//! ja: 自分のテイマーがいる間、このカードは色条件を無視できる。【セキュリティ】自分のターン終了
//!     まで、相手のデジモン/テイマー1体はレストできない。その後、このカードを手札に加える。
//!     【メイン】このカードを自分のデジモン1体にコストを支払わずにリンクできる。その後、相手の
//!     ターン終了まで、相手のデジモン/テイマー1体はレストできない。[リンク中効果]≪ジャミング≫

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st22_09::MAIN_RESTRICT_PROMPT;
use crate::decision::prompt::catalog::st22_09::SEC_RESTRICT_PROMPT;

/// The opponent's battle-area "Digimon or Tamer" instances (field Digimon incl. egg §4-3-1,
/// or a Tamer) — the OR target set the AND-only `Filter` can't express (ST17-08 idiom).
fn opponent_digimon_or_tamer(ctx: &Ctx) -> Vec<Iid> {
    let opp = 1 - ctx.controller;
    ctx.game
        .battle(opp)
        .filter(|i| {
            top_card_def(ctx.game, ctx.registry, i.iid())
                .is_some_and(|d| d.is_digimon() || d.is_tamer())
        })
        .map(|i| i.iid())
        .collect()
}

/// `[Main]`: gated free self-link, then 1 opponent Digimon/Tamer can't suspend until their
/// turn ends.
fn main_link_then_restrict(ctx: &ActivationCtx) -> RunResult {
    if let Some(target) = main_gated_self_link(ctx, "ST22-09")? {
        return Ok(Outcome::then_sequence(
            vec![Op::LinkThisCard { target }],
            |ctx, _| restrict_after_link(ctx),
        ));
    }
    restrict_after_link(ctx)
}

fn restrict_after_link(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    // "Then, …" — ja 「その後」: runs whether or not the link happened. Mandatory pick;
    // empty board ⇒ the clause fizzles.
    let cands = opponent_digimon_or_tamer(ctx);
    if let Some(iid) = ctx
        .pick_from_iids_prompt(cands, 1, 1, &MAIN_RESTRICT_PROMPT)?
        .first()
        .cloned()
    {
        ops.push(Op::Restrict {
            iid,
            restriction: Restriction::Suspend,
            duration: until_their_turn_end(ctx),
        });
    }
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

/// `[Security]`: 1 opponent Digimon/Tamer can't suspend until your turn ends, then add this
/// card to the hand.
fn security_restrict(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    let cands = opponent_digimon_or_tamer(ctx);
    if let Some(iid) = ctx
        .pick_from_iids_prompt(cands, 1, 1, &SEC_RESTRICT_PROMPT)?
        .first()
        .cloned()
    {
        ops.push(Op::Restrict {
            iid,
            restriction: Restriction::Suspend,
            // "Until your turn ends": resolved against the effect controller (the defender,
            // mid-opponent-turn) → the end of the defender's NEXT turn.
            duration: Duration::UntilEndOfYourNextTurn,
        });
    }
    // "Then, add this card to the hand." — unconditional.
    ops.push(Op::ReturnThisSecurityCard);
    Ok(Outcome::Sequence(ops))
}

pub static CARD: CardDef = CardDef {
    number: "ST22-09",
    name: "高速プラグインH",
    card_type: CardType::Option,
    colors: &[Color::Blue],
    play_cost: CardNumber::new(3),
    traits: &[crate::TypeTrait::PLUG_IN],
    link: Some(LinkReq {
        min_level: Some(3),
        traits: &[],
        name: None,
        cost: 2,
        name_exact: None,
        in_text: None,
    }),
    link_dp: 2000,
    color_waiver: Some(tamer_color_waiver),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] You may link this card to 1 of your Digimon without paying the cost. Then, 1 of your opponent's Digimon or Tamers can't suspend until their turn ends.",
                "【メイン】このカードを自分のデジモン1体にコストを支払わずにリンクできる。その後、相手のターン終了まで、相手のデジモン/テイマー1体はレストできない。",
                "【主要】這張卡片不需耗費消耗值即可與我方1隻數碼寶貝連線。之後，在對方回合結束前，對方1隻數碼寶貝/馴獸師無法休息。",
                "【主要】可以不支付费用将此卡牌与我方的1只数码宝贝链接。此后，直到对方的回合结束为止，对方的1只数码宝贝/驯兽师无法转换为休息状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-box",
            registrations: &[0],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Until your turn ends, 1 of your opponent's Digimon or Tamers can't suspend. Then, add this card to the hand.",
                "【セキュリティ】自分のターン終了まで、相手のデジモン/テイマー1体はレストできない。その後、このカードを手札に加える。",
                "【安全區】在我方回合結束前，對方1隻數碼寶貝/馴獸師無法休息。之後，將這張卡片加入手牌。",
                "【安防】直到我方的回合结束为止，对方的1只数码宝贝/驯兽师无法转换为休息状态。此后，此卡牌加入手牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_restrict(ctx),
            },
        ),
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_link_then_restrict(ctx),
        }),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Link,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Jamming)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BLUE4: CardDef = CardDef {
        number: "T-BLU4",
        name: "Bluemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(3000),
        ..CardDef::EMPTY
    };
    static OPPATK: CardDef = CardDef {
        number: "T-OATK",
        name: "Oppattackmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(3000),
        ..CardDef::EMPTY
    };
    static OPPTAMER: CardDef = CardDef {
        number: "T-OTAM",
        name: "Opptamer",
        card_type: CardType::Tamer,
        colors: &[Color::Black],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn reg() -> Registry {
        Registry::new(vec![&CARD, &BLUE4, &OPPATK, &OPPTAMER])
    }

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.next_iid = 50;
        g
    }

    // [Main]: the link attaches, the OR-list pick offers Digimon AND Tamers, and the
    // restricted Digimon can't DECLARE an attack on its own (next) turn — the N8 §11-2-5
    // end-to-end check (an unrestricted sibling still can, proving attacks are otherwise
    // legal at that point).
    #[test]
    fn main_link_then_restrict_blocks_attack_declaration() {
        let reg = reg();
        let mut g = game();
        g.players[0].hand = vec!["ST22-09".into()];
        g.players[0].battle.push(inst(1, &["T-BLU4"]));
        g.players[0].security = vec!["T-BLU4".into()];
        g.players[1].battle.push(inst(10, &["T-OATK"])); // the restrict target
        g.players[1].battle.push(inst(11, &["T-OTAM"])); // a Tamer — must be offered too
        g.players[1].battle.push(inst(12, &["T-OATK"])); // unrestricted control
        g.players[1].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0,
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(crate::card_test_choices::first_complete_selection(
                &e.decision().unwrap().kind
            )),
            StepResult::AwaitDecision
        ); // link gate
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![1])),
            StepResult::AwaitDecision
        ); // link target
        assert_eq!(
            e.game().players[0].battle[0].links(),
            vec!["ST22-09".to_string()]
        );

        // The restrict pick is the Digimon ∪ Tamer OR-list.
        match e.decision().expect("restrict pick").kind.selection_kind() {
            DecisionKind::ChooseDigimon { options, .. } => {
                let mut opts = options.clone();
                opts.sort_unstable();
                assert_eq!(opts, vec![10, 11, 12], "Digimon AND Tamers are offered");
            }
            other => panic!("expected ChooseDigimon, got {other:?}"),
        }
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
        assert_eq!(
            e.committed().players[0].battle[0].links(),
            vec!["ST22-09".to_string()]
        );
        // Hand the turn over: on the opponent's turn the restricted Digimon can't declare
        // (§11-2-5 — declaring suspends), while the unrestricted one still can.
        assert_eq!(e.act(Action::Pass), StepResult::Idle);
        let after = e.committed();
        assert_eq!(after.turn, 1);
        let legal = crate::legal_actions(after, &reg).expect("board query settles");
        assert!(
            legal
                .iter()
                .any(|a| matches!(a, Action::Attack { attacker: 12, .. })),
            "the unrestricted Digimon can attack (attacks are legal at this point)"
        );
        assert!(
            !legal
                .iter()
                .any(|a| matches!(a, Action::Attack { attacker: 10, .. })),
            "the can't-suspend Digimon can't declare an attack"
        );
    }

    // [Security]: the restrict lands with the "until your turn ends" duration (resolved on
    // the opponent's turn → the defender's next turn-end) and the card returns to hand.
    #[test]
    fn security_restricts_until_your_turn_ends_and_returns_to_hand() {
        let reg = reg();
        let mut g = game();
        g.players[0].battle.push(inst(1, &["T-OATK"])); // attacker
        g.players[0].battle.push(inst(2, &["T-OTAM"])); // p0 Tamer — also a legal target
        g.players[1].security = vec!["ST22-09".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::AwaitDecision
        );
        match e.decision().expect("restrict pick").kind.selection_kind() {
            DecisionKind::ChooseDigimon { options, .. } => {
                let mut opts = options.clone();
                opts.sort_unstable();
                assert_eq!(opts, vec![1, 2], "the attacker AND the Tamer are offered");
            }
            other => panic!("expected ChooseDigimon, got {other:?}"),
        }
        assert_eq!(e.answer_choice(Answer::Iids(vec![1])), StepResult::Idle);
        let c = e.committed();
        let buffs = &c.players[0].battle[0].buffs();
        assert!(
            buffs.iter().any(|b| {
                b.kind == BuffKind::Restrict(Restriction::Suspend)
                    // "until your turn ends", fired on the OPPONENT's turn (turn_count 1)
                    // → resolved to the defender's next turn-end (turn_count 2).
                    && b.duration == crate::DurationData::UntilEndOfTurnCount(2)
            }),
            "the Suspend restriction landed with the [Security] duration"
        );
        assert!(
            c.players[1]
                .hand
                .iter()
                .any(|card| card.number() == &"ST22-09".to_string())
        );
        assert!(
            !c.players[1]
                .trash
                .iter()
                .any(|card| card.number() == &"ST22-09".to_string())
        );
    }

    // [Link Effect] ＜Jamming＞ is live ONLY while this card sits in a Digimon's links.
    #[test]
    fn jamming_live_only_while_linked() {
        let reg = reg();
        let mut g = game();
        let mut host = inst(1, &["T-BLU4"]);
        host.links_mut().push("ST22-09".into());
        g.players[0].battle.push(host);
        assert!(crate::has_keyword(&g, &reg, 1, Property::Jamming));
        g.players[0].battle[0].links_mut().clear();
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::Jamming),
            "no link card → no ＜Jamming＞"
        );
    }
}
