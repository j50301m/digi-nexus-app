//! ST22-08 Offensive Plug-In V（攻撃プラグインV） (攻撃プラグインV) — Red Option, play cost 4, [Plug-In].
//! Effect: While you have a Tamer, you can ignore this card's color requirements.
//!         [Security] Delete 1 of your opponent's Digimon with the lowest DP. Then, add this
//!         card to the hand.
//!         [Main] You may link this card to 1 of your Digimon without paying the cost. Then,
//!         delete 1 of your opponent's Digimon with as much or less DP as 1 of your Digimon.
//!         [Link DP] +2000 DP
//!         [Link Condition] ＜Link＞ Lv. 3 or higher: Cost 2 (Plug this card from the hand or
//!         battle area sideways into the specified Digimon in the battle area.)
//!         [Link Effect] [End of Your Turn] [Once Per Turn] This Digimon may attack.
//! Inherited: (none)
//! ja: 自分のテイマーがいる間、このカードは色条件を無視できる。【セキュリティ】最もDPの低い相手の
//!     デジモン1体を消滅させる。その後、このカードを手札に加える。【メイン】このカードを自分の
//!     デジモン1体にコストを支払わずにリンクできる。その後、自分のデジモン1体のDP以下の相手の
//!     デジモン1体を消滅させる。[リンク中効果]【自分のターン終了時】[ターンに1回]このデジモンで
//!     アタックできる。
//!
//! References: §15-8-3-7, §16-16, §7-1-2-1.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st22_08::DELETE_PROMPT;
use crate::decision::prompt::catalog::st22_08::EOT_ATTACK_GATE;
use crate::decision::prompt::catalog::st22_08::REF_PROMPT;
use crate::decision::prompt::catalog::st22_08::SEC_DELETE_PROMPT;

/// `[Main]`: gated free self-link, then delete 1 opponent Digimon with DP ≤ 1 of yours.
fn main_link_then_delete(ctx: &ActivationCtx) -> RunResult {
    let Some(target) = main_gated_self_link(ctx, "ST22-08")? else {
        // Nothing linked: the delete is judged on the board as it stands.
        return then_delete_within_own_dp(ctx);
    };
    Ok(Outcome::then_sequence(
        vec![Op::LinkThisCard { target }],
        |ctx, _applied| then_delete_within_own_dp(ctx),
    ))
}

/// "Then, delete 1 of your opponent's Digimon with DP less than or equal to 1 of your Digimon." —
/// ja 「その後」: it runs whether or not the link happened, and the reference's DP is read on the
/// board AFTER the link (§15-8-3-7), so a Digimon this card just linked to carries its [Link DP]
/// and a link that did not happen adds nothing. The reference pick is mandatory ("1 of your
/// Digimon"); no own Digimon ⇒ the clause fizzles.
fn then_delete_within_own_dp(ctx: &Ctx) -> RunResult {
    let Some(reference) = ctx.pick_digimon_prompt(Filter::your_digimon(), false, &REF_PROMPT)?
    else {
        return Ok(Outcome::Nothing);
    };
    let threshold = ctx.dp(&reference);
    Ok(
        match ctx.pick_digimon_prompt(
            Filter::opponent_digimon().max_dp(threshold),
            false,
            &DELETE_PROMPT,
        )? {
            Some(victim) => Outcome::Sequence(vec![Op::Delete { iid: victim }]),
            None => Outcome::Nothing,
        },
    )
}

/// `[Security]`: delete 1 opponent Digimon with the lowest (effective) DP, then add this
/// card to the hand.
fn security_delete_lowest(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    // "the lowest DP": dynamic min over effective DP (§2-5) at processing time; ties are a
    // player pick among the minimum-DP Digimon (the ST16-12 lowest-level idiom, on DP).
    let opps = ctx.all_digimons(Filter::opponent_digimon());
    let min = CardNumber::lowest(opps.iter().map(|iid| ctx.dp(iid)));
    if min.exists() {
        let lowest: Vec<Iid> = opps.into_iter().filter(|iid| ctx.dp(iid) == min).collect();
        if let Some(victim) = ctx
            .pick_from_iids_prompt(lowest, 1, 1, &SEC_DELETE_PROMPT)?
            .first()
            .cloned()
        {
            ops.push(Op::Delete { iid: victim });
        }
    }
    // "Then, add this card to the hand." — unconditional (even with nothing to delete).
    ops.push(Op::ReturnThisSecurityCard);
    Ok(Outcome::Sequence(ops))
}

/// `[Link Effect] [End of Your Turn] [Once Per Turn] This Digimon may attack.` — runs on the
/// HOST (`self_iid` = the linked Digimon; `When::EndOfTurn` is dispatched to the turn player
/// only, so no extra `[End of Your Turn]` gate is needed).
fn link_end_of_turn_attack(ctx: &ActivationCtx) -> RunResult {
    let Some(host) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // Pre-filter a host that can't possibly attack, so the gate is never a dead question:
    // suspended / summoning-sick (§7-1-2-1, not waived by N11b — ＜Rush＞ would waive it) /
    // attack- or suspend-restricted. The op executor re-validates full legality either way.
    let Some(inst) = ctx.game.instance(&host) else {
        return Ok(Outcome::Nothing);
    };
    if inst.suspended()
        || (inst.played_this_turn() && !ctx.has_keyword(&host, Property::Rush))
        || ctx.restricted(&host, Restriction::Attack)
        || ctx.restricted(&host, Restriction::Suspend)
    {
        return Ok(Outcome::Nothing);
    }
    if !ctx.activation_gate(&EOT_ATTACK_GATE)? {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::EndOfTurnAttack {
        attacker: host,
        suspend: true, // ST22-08 attacks normally (suspends on declare)
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "ST22-08",
    name: "攻撃プラグインV",
    card_type: CardType::Option,
    colors: &[Color::Red],
    play_cost: CardNumber::new(4),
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
                "[Main] You may link this card to 1 of your Digimon without paying the cost. Then, delete 1 of your opponent's Digimon with as much or less DP as 1 of your Digimon.",
                "【メイン】このカードを自分のデジモン1体にコストを支払わずにリンクできる。その後、自分のデジモン1体のDP以下の相手のデジモン1体を消滅させる。",
                "【主要】這張卡片不需耗費消耗值即可與我方1隻數碼寶貝連線。之後，消滅對方1隻DP值低於等於我方1隻數碼寶貝的數碼寶貝。",
                "【主要】可以不支付费用将此卡牌与我方的1只数码宝贝链接。此后，消灭对方1只DP不高于我方1只数码宝贝DP的数码宝贝。",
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
                "[Security] Delete 1 of your opponent's Digimon with the lowest DP. Then, add this card to the hand.",
                "【セキュリティ】最もDPの低い相手のデジモン1体を消滅させる。その後、このカードを手札に加える。",
                "【安全區】消滅對方1隻DP值最低的數碼寶貝。之後，將這張卡片加入手牌。",
                "【安防】消灭对方1只DP最低的数码宝贝。此后，此卡牌加入手牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "link-1",
            registrations: &[2],
            section: EffectSection::Link,
            heading: Some(PromptText::new(
                "[End of Your Turn] [Once Per Turn]",
                "【自分のターン終了時】[ターンに1回]",
                "【我方回合結束時】［每回合1次］",
                "【我方的回合结束时】[每回合1次]",
            )),
            text: PromptText::new(
                "[End of Your Turn] [Once Per Turn] This Digimon may attack.",
                "【自分のターン終了時】[ターンに1回]このデジモンでアタックできる。",
                "【我方回合結束時】［每回合1次］可以使用此數碼寶貝進行攻擊。",
                "【我方的回合结束时】[每回合1次]可以用此数码宝贝进行攻击。",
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
                run: |ctx| security_delete_lowest(ctx),
            },
        ),
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_link_then_delete(ctx),
        }),
        Effect::new(
            When::EndOfTurn,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Link,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| link_end_of_turn_attack(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static RED4: CardDef = CardDef {
        number: "T-RED4",
        name: "Redmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP2000: CardDef = CardDef {
        number: "T-OPP2",
        name: "Smallmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        ..CardDef::EMPTY
    };
    static OPP4000: CardDef = CardDef {
        number: "T-OPP4",
        name: "Midmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        ..CardDef::EMPTY
    };
    static OPP6000: CardDef = CardDef {
        number: "T-OPP6",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-TAMER",
        name: "Tamerperson",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static GREEN4: CardDef = CardDef {
        number: "T-GRN4",
        name: "Greenmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(3000),
        ..CardDef::EMPTY
    };

    fn reg() -> Registry {
        Registry::new(vec![
            &CARD, &RED4, &OPP2000, &OPP4000, &OPP6000, &TAMER, &GREEN4,
        ])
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

    // Linking to the reference Digimon makes the comparison read its
    // POST-link DP (3000 + 2000 = 5000), so a 4000-DP opponent is deletable. Revert the
    // post-link DP; without it the delete pick offers nothing → this fails.
    #[test]
    fn main_link_then_delete_reads_the_post_link_dp() {
        let reg = reg();
        let mut g = game();
        g.players[0].hand = vec!["ST22-08".into()];
        g.players[0].battle.push(inst(1, &["T-RED4"]));
        g.players[1].battle.push(inst(10, &["T-OPP4"])); // 4000 — only deletable WITH the +2000
        g.players[1].battle.push(inst(11, &["T-OPP6"])); // 6000 — never deletable
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0,
            }),
            StepResult::AwaitDecision
        );
        // link gate
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![1])),
            StepResult::AwaitDecision
        ); // link target
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![1])),
            StepResult::AwaitDecision
        ); // DP reference

        // Delete pick: only the 4000 qualifies under the post-link 5000 threshold.
        match e.decision().expect("delete pick").kind.selection_kind() {
            DecisionKind::ChooseDigimon { options, .. } => {
                assert_eq!(options, &vec![10], "4000 ≤ 5000 (post-link), 6000 excluded");
            }
            other => panic!("expected ChooseDigimon, got {other:?}"),
        }
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.players[0].battle[0].links(), vec!["ST22-08".to_string()]);
        assert!(
            !c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"ST22-08".to_string()),
            "the linked card suppresses the §9-1-5 trash"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the 4000-DP Digimon was deleted via the post-link [Link DP]"
        );
        assert!(c.players[1].battle.iter().any(|i| i.iid == 11));
    }

    // ja 「その後」 ruling: declining the link still runs the Then-clause (the delete uses
    // the UN-boosted reference DP), and the unlinked card takes the §9-1-5 trash.
    #[test]
    fn declined_link_still_runs_then_clause() {
        let reg = reg();
        let mut g = game();
        g.players[0].hand = vec!["ST22-08".into()];
        g.players[0].battle.push(inst(1, &["T-RED4"])); // 3000 reference
        g.players[1].battle.push(inst(10, &["T-OPP2"])); // 2000 ≤ 3000
        g.players[1].battle.push(inst(11, &["T-OPP6"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0,
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Bool(false)),
            StepResult::AwaitDecision
        ); // decline the link
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![1])),
            StepResult::AwaitDecision
        ); // DP reference
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle); // delete the 2000
        let c = e.committed();
        assert!(
            c.players[0].battle[0].links().is_empty(),
            "no link happened"
        );
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"ST22-08".to_string()),
            "the declined card takes the normal used-Option trash"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the Then-clause delete ran despite the declined link"
        );
    }

    // [Security]: the lowest-DP pick is a dynamic min with a tie pick, and the card then
    // returns to its owner's hand (not the trash).
    #[test]
    fn security_deletes_lowest_dp_with_tie_pick_then_returns_to_hand() {
        let reg = reg();
        let mut g = game();
        g.players[0].battle.push(inst(1, &["T-OPP6"])); // attacker, 6000
        g.players[0].battle.push(inst(2, &["T-RED4"])); // 3000 — tied lowest
        g.players[0].battle.push(inst(3, &["T-GRN4"])); // 3000 — tied lowest
        g.players[1].security = vec!["ST22-08".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::AwaitDecision
        );
        // The tie pick offers BOTH 3000-DP Digimon (never the 6000 attacker).
        match e.decision().expect("lowest pick").kind.selection_kind() {
            DecisionKind::ChooseDigimon { options, .. } => {
                let mut opts = options.clone();
                opts.sort_unstable();
                assert_eq!(opts, vec![2, 3], "dynamic min with a tie pick");
            }
            other => panic!("expected ChooseDigimon, got {other:?}"),
        }
        assert_eq!(e.answer_choice(Answer::Iids(vec![3])), StepResult::Idle);
        let c = e.committed();
        assert!(!c.players[0].battle.iter().any(|i| i.iid == 3));
        assert!(c.players[0].battle.iter().any(|i| i.iid == 2));
        assert!(
            c.players[1]
                .hand
                .iter()
                .any(|card| card.number() == &"ST22-08".to_string())
        );
        assert!(
            !c.players[1]
                .trash
                .iter()
                .any(|card| card.number() == &"ST22-08".to_string())
        );
    }

    // [Link Effect]: at the end of your turn the linked host may attack PAST the §16-16
    // turn-end gate, and the host's +2000 [Link DP] is live in that battle
    // (3000 + 2000 = 5000 beats 4000).
    #[test]
    fn linked_end_of_turn_attack_uses_link_dp() {
        let reg = reg();
        let mut g = game();
        let mut host = inst(1, &["T-RED4"]);
        host.links_mut().push("ST22-08".into());
        g.players[0].battle.push(host);
        let mut def = inst(10, &["T-OPP4"]); // 4000 — only loses to the linked 5000
        def.suspended = true; // a legal §11-2-7-1 Digimon target
        g.players[1].battle.push(def);
        g.players[1].security = vec!["T-OPP2".into()];
        g.players[1].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::Pass), StepResult::AwaitDecision);
        // Part B: the [Link Effect] gate names the LINK card (ST22-08) as its prompt
        // source, not the host's top — so the player can read where the end-of-turn attack came
        // from. Reverting the `ActiveAt::Link` branch in `run_one_inner` leaves it `None` → fails.
        assert_eq!(
            e.decision()
                .expect("link gate")
                .prompt
                .inherited_from
                .as_deref(),
            Some("ST22-08"),
            "the link end-of-turn-attack gate shows the linked card as its source"
        );
        assert_eq!(
            e.answer_choice(Answer::Bool(true)),
            StepResult::AwaitDecision
        ); // the labeled gate

        // The op's target pick: 0 = decline, then "player", then the suspended Digimon.
        let pick = e.decision().expect("target pick");
        // Part A: the target pick carries a descriptive prompt (was a bare `decline /
        // player / 10`). Reverting `ask_mode_labeled` → `ask_mode` drops the label → fails.
        assert!(
            pick.prompt.label.is_some(),
            "the end-of-turn attack target pick carries a descriptive PromptText"
        );
        match pick.kind.selection_kind() {
            DecisionKind::ChooseMode { labels, .. } => {
                let slugs: Vec<&str> = labels.iter().map(|l| l.en.as_ref()).collect();
                assert_eq!(slugs, vec!["decline", "player", "10"]);
            }
            other => panic!("expected ChooseMode, got {other:?}"),
        }
        assert_eq!(e.answer_choice(Answer::Number(2)), StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "5000 (3000 + 2000 link DP) beat 4000 in the end-of-turn battle"
        );
        assert_eq!(c.players[0].battle.len(), 1, "the linked attacker survived");
        assert_eq!(c.turn, 1, "the turn then handed over");
    }

    // N11b: summoning sickness is NOT waived — a host played this turn offers nothing
    // (no gate, no attack). Also pins the run's own sickness pre-filter.
    #[test]
    fn end_of_turn_attack_respects_summoning_sickness() {
        let reg = reg();
        let mut g = game();
        let mut host = inst(1, &["T-RED4"]);
        host.links_mut().push("ST22-08".into());
        host.played_this_turn = true; // §7-1-2-1
        g.players[0].battle.push(host);
        let mut def = inst(10, &["T-OPP4"]);
        def.suspended = true;
        g.players[1].battle.push(def);
        g.players[1].security = vec!["T-OPP2".into()];
        g.players[1].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::Pass), StepResult::Idle, "no question at all");
        let c = e.committed();
        assert!(c.players[1].battle.iter().any(|i| i.iid == 10));
        assert_eq!(c.turn, 1);
    }

    // Colour waiver: with NO red card on the field, the Option is usable iff a Tamer is in
    // play ("While you have a Tamer, you can ignore this card's color requirements").
    #[test]
    fn colour_waived_only_while_a_tamer_is_in_play() {
        let reg = reg();
        let mut g = game();
        g.players[0].hand = vec!["ST22-08".into()];
        g.players[0].battle.push(inst(1, &["T-GRN4"])); // green only — no red source
        let use_action = Action::UseOption {
            player: 0,
            hand_idx: 0,
        };
        assert!(
            !crate::legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&use_action),
            "no red card and no Tamer → §4-22 colour requirement fails"
        );
        g.players[0].battle.push(inst(2, &["T-TAMER"]));
        assert!(
            crate::legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&use_action),
            "a Tamer in play waives the colour requirement"
        );
    }
}
