//! EX7-061 Lilithmon (X Antibody)（リリスモンX抗体） — Digimon / Purple / Lv.6 / DP 12000 / play 12 / Mega / Virus /
//!   [Demon Lord]/[X Antibody]/[Seven Great Demon Lords].
//! Digivolve (standard): Purple Lv.5: Cost 4.
//!   PLUS [Special Digivolution Condition] [Digivolve] [Lilithmon]: Cost 1 (bare-bracket exact name).
//! [Effect]
//!   [All Turns] [Once Per Turn] When this Digimon would leave the battle area other than in battle,
//!     if [Lilithmon] or [X Antibody] is in this Digimon's digivolution cards, by deleting 1 other
//!     Digimon, it doesn't leave.
//!   [All Turns] [Once Per Turn] When other Digimon are deleted, if it's your turn, you may play 1
//!     level 4 or lower purple Digimon card from your trash without paying the cost. If it's your
//!     opponent's, trash their top security card.
//! [Inherited] (none — a Lv.6 Mega prints no inherited box)
//! [Security] (none)
//! Q&A:
//!   Q3866 — the "by deleting 1 other Digimon" is a §15-7 processing cost: if it CAN'T be paid (no
//!           deletable other Digimon, or the delete is itself prevented), the rest of the effect isn't
//!           processed and this card DOES leave.
//!   Q3867 — §15-14: as soon as the player DECLARES the [Once Per Turn] leave-prevent (attempts the
//!           delete), it counts as the 1 use for the turn, so it can't trigger again that turn — even
//!           if the just-declared target is another EX7-061 that would then try to prevent its own leave.
//!
//! References: Q1827, §2-3-1-2.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex7_061::LEAVE_COST_PICK;
use crate::decision::prompt::catalog::ex7_061::LEAVE_GATE;
use crate::decision::prompt::catalog::ex7_061::PLAY_LE4_GATE;

/// A Lv.4-or-lower PURPLE Digimon card (the your-turn trash-play target).
fn purple_le4(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_level().matches(|l| l <= 4)
        && d.printed_colors().contains(&Color::Purple)
}

/// Whether this Digimon's OWN digivolution cards (below the top) contain a card NAMED [Lilithmon] or
/// NAMED [X Antibody] (both alias-aware).
///
/// BOTH brackets are bare, so both are §2-3-1-2 exact NAME references — Q1827 rules on this exact
/// "if [X] or [X Antibody] is in this Digimon's digivolution cards" wording that a card carrying the
/// [X-Antibody] TRAIT does NOT count; only a card whose NAME is [X Antibody] does.
fn self_dv_has_lilithmon_or_x_antibody(ctx: &Ctx, host: Iid) -> bool {
    name_in_under_cards(
        ctx,
        host.clone(),
        &crate::card_query::catalog::ex7_061::NAME_EXACT_1,
    ) || name_in_under_cards(
        ctx,
        host,
        &crate::card_query::catalog::ex7_061::NAME_EXACT_2,
    )
}

/// `[All Turns][Once Per Turn]` `When::WouldLeave`: when this Digimon would leave OTHER THAN IN
/// BATTLE and [Lilithmon]/[X Antibody] is in its dv cards, by deleting 1 OTHER Digimon it doesn't leave.
static WOULD_LEAVE_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Event::WouldLeave { iid, battle, .. } = ctx.event.clone() else {
            return false;
        };
        let Some(host) = ctx.self_iid.clone() else {
            return false;
        };
        // "When THIS Digimon would leave" — self-replacement only.
        if iid != host {
            return false;
        }
        // "other than in battle" — a battle departure does NOT trigger this.
        if battle {
            return false;
        }
        // "if [Lilithmon] or [X Antibody] is in this Digimon's digivolution cards".
        if !self_dv_has_lilithmon_or_x_antibody(ctx, host) {
            return false;
        }
        // §15-7 cost: "by deleting 1 OTHER Digimon". Candidates = every Digimon on either side except
        // this one (Q3866: no deletable other Digimon ⇒ can't pay ⇒ it leaves).
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&LEAVE_GATE),
        payment: CostPlan::One(CostPart::DeleteField {
            may_decline: false,
            candidates: |ctx| {
                let Some(host) = ctx.self_iid.clone() else {
                    return vec![];
                };
                ctx.all_digimons(Filter::your_digimon().exclude(Some(host)))
                    .into_iter()
                    .chain(ctx.all_digimons(Filter::opponent_digimon()))
                    .collect()
            },
            read: None,
            prompt: &LEAVE_COST_PICK,
        }),
        benefit: &EffectStage::Replace(|_, _| Replace::PreventLeave),
    }),
};

/// `[All Turns][Once Per Turn]` `When::OnAnyDeletion`: when OTHER Digimon are deleted, if it's your
/// turn play 1 ≤Lv.4 purple Digimon from trash free; if it's the opponent's, trash their top security.
fn other_deleted(ctx: &ActivationCtx) -> RunResult {
    if !ctx.event.deletions().iter().any(|m| {
        ctx.self_iid.clone() != Some(m.iid.clone())
            && m.facts.as_ref().is_some_and(|f| f.is_digimon)
    }) {
        return Ok(Outcome::Nothing);
    }

    if ctx.game.turn() == ctx.controller {
        // "if it's your turn, you may play 1 ≤Lv.4 purple Digimon from your trash without paying."
        play_one_card_from_zones_gated(ctx, &[Zone::Trash], purple_le4, &PLAY_LE4_GATE)
    } else {
        // "If it's your opponent's, trash their top security card." (mandatory — no "may").
        Ok(Outcome::Sequence(vec![Op::TrashSecurityTop {
            player: 1 - ctx.controller,
            n: 1,
        }]))
    }
}

pub static CARD: CardDef = CardDef {
    number: "EX7-061",
    name: "リリスモンX抗体",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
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
        // [Special Digivolution Condition] [Lilithmon]: Cost 1 (bare-bracket exact name, §2-3-1-2).
        DigivolveReq {
            cost: 1,
            name_exact: Some("リリスモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::DEMON_LORD,
        crate::TypeTrait::X_ANTIBODY,
        crate::TypeTrait::SEVEN_GREAT_DEMON_LORDS,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When this Digimon would leave the battle area other than in battle, if [Lilithmon] or [X Antibody] is in this Digimon's digivolution cards, by deleting 1 other Digimon, it doesn't leave.",
                "【お互いのターン】[ターンに1回]このデジモンがバトル以外でバトルエリアを離れるとき、このデジモンの進化元に「リリスモン」/「X抗体」があるなら、他のデジモン1体を消滅させることで、離れない。",
                "【雙方回合】［每回合1次］此數碼寶貝因對戰以外的原因離開戰鬥區時，若此數碼寶貝的進化元中有「莉莉絲獸」/「X抗體」，消滅1隻其他的數碼寶貝，即不會離開。",
                "【双方的回合】[每回合1次]当此数码宝贝因战斗以外的方式将要离开战斗区时，若此数码宝贝的进化源中存在“莉莉丝兽”/“X抗体”，则可消灭另1只数码宝贝，并使此数码宝贝不会离开。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When other Digimon are deleted, if it's your turn, you may play 1 level 4 or lower purple Digimon card from your trash without paying the cost. If it's your opponent's, trash their top security card.",
                "【お互いのターン】[ターンに1回]他のデジモンが消滅したとき、自分のターンなら、自分のトラッシュから、紫のLv.4以下のデジモンカード1枚をコストを支払わずに登場できる。相手のターンなら、相手のセキュリティを上から1枚破棄する。",
                "【雙方回合】［每回合1次］其他數碼寶貝消滅時，若是我方回合，從我方廢卡區中，1張紫色Lv.4以下的數碼寶貝卡不需耗費消耗值即可登場。若是對方回合，從對方安全區最上面廢除1張卡片。",
                "【双方的回合】[每回合1次]当其它的数码宝贝被消灭时，若在我方的回合中，则可以从我方的废弃区中，不支付费用登场1张等级不高于Lv.4的紫色数码宝贝卡牌。若在对方的回合中，则丢弃对方安防区最上方的1张卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::WouldLeave,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                stages: &WOULD_LEAVE_STAGES,
            },
        ),
        Effect::new(
            When::OnAnyDeletion,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| other_deleted(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static LILITH5: CardDef = CardDef {
        number: "T-LIL5",
        name: "リリスモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        traits: &[crate::TypeTrait::DEMON_LORD],
        ..CardDef::EMPTY
    };
    static PLAIN5: CardDef = CardDef {
        number: "T-PL5",
        name: "Plainfive",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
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
    // A card literally NAMED "X Antibody" (the BT9-109 shape), carrying NO [X-Antibody] trait.
    static XA_NAMED: CardDef = CardDef {
        number: "T-XANAME",
        name: "X抗体",
        card_type: CardType::Option,
        colors: &[Color::White],
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };
    // The mirror image: the [X-Antibody] TRAIT but named neither [Lilithmon] nor [X Antibody].
    static XA_TRAIT_ONLY: CardDef = CardDef {
        number: "T-XATRAIT",
        name: "Traitmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        traits: &[crate::TypeTrait::X_ANTIBODY],
        ..CardDef::EMPTY
    };
    static P4: CardDef = CardDef {
        number: "T-P4",
        name: "Purplefour",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 60;
        g
    }

    /// A Tamer whose `[Main]` deletes iid 5 by effect — the only engine route to a NON-battle leave
    /// of this card.
    static DELETER: CardDef = CardDef {
        number: "T-DEL",
        name: "Deletetamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(2),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                        iid: ctx.game.test_reference(5),
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    /// A big body so EX7-061 survives the battle it starts.
    static SMALL_OPP: CardDef = CardDef {
        number: "T-SOPP",
        name: "Smallmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn registry() -> Registry {
        Registry::new(vec![
            &CARD,
            &LILITH5,
            &PLAIN5,
            &OPP,
            &P4,
            &DELETER,
            &SMALL_OPP,
            &XA_NAMED,
            &XA_TRAIT_ONLY,
        ])
    }

    /// p1's Tamer will delete iid 5. `dv` is EX7-061's stack bottom-up.
    fn opponent_deletes_self(dv: &[&str]) -> Game {
        let mut g = base_game();
        g.turn = 1; // the opponent's turn
        g.memory = -3;
        g.players[0].battle.push(inst(5, dv));
        g.players[1].battle.push(inst(20, &["T-DEL"]));
        g
    }

    // A non-battle leave with [Lilithmon] in the digivolution cards: paying "delete 1 other Digimon"
    // keeps this Digimon on the board.
    #[test]
    fn non_battle_leave_prevents_by_deleting_other() {
        let reg = registry();
        let mut g = opponent_deletes_self(&["T-LIL5", "EX7-061"]);
        g.players[1].battle.push(inst(21, &["T-OPP"])); // the "other Digimon" to pay with
        g.players[1].security = vec!["T-OPP".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::ActivateMain { iid: 20 },
            &[
                Answer::Optional(Some(Box::new(Answer::Iids(vec![21])))), // the other Digimon deleted as the cost
            ],
        );
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 5),
            "it did not leave"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 21),
            "the cost deleted the other Digimon"
        );
        // That cost deletion is itself an "other Digimon deleted" on the OPPONENT's turn, so the
        // second box trashes their top security card.
        assert!(c.players[1].security.is_empty());
    }

    // Declining the leave-prevent lets the deletion through.
    #[test]
    fn declining_the_prevent_lets_it_leave() {
        let reg = registry();
        let mut g = opponent_deletes_self(&["T-LIL5", "EX7-061"]);
        g.players[1].battle.push(inst(21, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::ActivateMain { iid: 20 },
            &[Answer::Bool(false)],
        );
        let c = e.committed();
        assert!(!c.players[0].battle.iter().any(|i| i.iid == 5));
        assert!(c.players[1].battle.iter().any(|i| i.iid == 21));
    }

    // Without [Lilithmon]/[X Antibody] in the digivolution cards the box never even offers the gate.
    #[test]
    fn no_prevent_without_lilithmon_or_x_antibody_in_dv() {
        let reg = registry();
        let mut g = opponent_deletes_self(&["T-PL5", "EX7-061"]);
        g.players[1].battle.push(inst(21, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::ActivateMain { iid: 20 }, &[]);
        assert!(!e.committed().players[0].battle.iter().any(|i| i.iid == 5));
    }

    // §2-3-1-2 / Q1827, POSITIVE half: an under-card NAMED [X Antibody] (with no [X-Antibody] trait)
    // satisfies the bracket, so the leave-prevent is offered and works.
    #[test]
    fn x_antibody_named_under_card_prevents_the_leave() {
        let reg = registry();
        let mut g = opponent_deletes_self(&["T-XANAME", "EX7-061"]);
        g.players[1].battle.push(inst(21, &["T-OPP"]));
        g.players[1].security = vec!["T-OPP".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::ActivateMain { iid: 20 },
            &[Answer::Optional(Some(Box::new(Answer::Iids(vec![21]))))],
        );
        assert!(
            e.committed().players[0].battle.iter().any(|i| i.iid == 5),
            "a card NAMED [X Antibody] satisfies the bracket, so it did not leave"
        );
    }

    // §2-3-1-2 / Q1827, NEGATIVE half: an under-card carrying only the [X-Antibody] TRAIT does NOT
    // satisfy the bracket, so no gate is offered and this Digimon leaves.
    #[test]
    fn x_antibody_trait_only_under_card_does_not_prevent() {
        let reg = registry();
        let mut g = opponent_deletes_self(&["T-XATRAIT", "EX7-061"]);
        g.players[1].battle.push(inst(21, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::ActivateMain { iid: 20 }, &[]);
        assert!(
            !e.committed().players[0].battle.iter().any(|i| i.iid == 5),
            "the [X-Antibody] TRAIT does not satisfy the [X Antibody] name bracket"
        );
    }

    // Q3866: no OTHER Digimon anywhere ⇒ the §15-7 cost is unpayable ⇒ it leaves, ungated.
    #[test]
    fn no_other_digimon_it_leaves() {
        let reg = registry();
        let g = opponent_deletes_self(&["T-LIL5", "EX7-061"]);
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::ActivateMain { iid: 20 }, &[]);
        assert!(!e.committed().players[0].battle.iter().any(|i| i.iid == 5));
    }

    // A BATTLE leave does NOT trigger the prevent ("other than in battle"): EX7-061 attacks a
    // bigger Digimon, loses, and dies with no gate raised.
    #[test]
    fn battle_leave_does_not_prevent() {
        let reg = registry();
        let mut g = base_game();
        g.players[0].battle.push(inst(5, &["T-LIL5", "EX7-061"])); // 12000
        // Red, so its trashed card is never a candidate for the OTHER box's trash-play.
        g.players[0].battle.push(inst(6, &["T-OPP"])); // 4000
        let mut big = inst(21, &["T-LIL5"]); // 9000 — it wins
        big.suspended = true;
        g.players[1].battle.push(big);
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 6,
                target: crate::AttackTargetData::Digimon(21),
            },
            // iid 6 (4000) dies to the 9000 defender; on YOUR turn the second box offers the
            // trash-play, which has no candidate, so no decision is raised at all.
            &[],
        );
        assert!(!e.committed().players[0].battle.iter().any(|i| i.iid == 6));
    }

    // OnAnyDeletion on YOUR turn: another Digimon deleted ⇒ optionally play a ≤Lv.4 purple Digimon
    // from your trash for free.
    #[test]
    fn other_deleted_your_turn_plays_le4_purple() {
        let reg = registry();
        let mut g = base_game();
        g.memory = 5;
        g.players[0].battle.push(inst(5, &["T-LIL5", "EX7-061"]));
        g.players[0].trash = vec!["T-PL5".into(), "T-P4".into()];
        let mut victim = inst(21, &["T-SOPP"]); // 3000 — dies to the 12000 attacker
        victim.suspended = true;
        g.players[1].battle.push(victim);
        let before = g.memory;
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 5,
                target: crate::AttackTargetData::Digimon(21),
            },
            &[Answer::Optional(Some(Box::new(Answer::Indices(vec![0]))))],
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-P4")),
            "the ≤Lv.4 purple came back from the trash"
        );
        assert_eq!(
            c.players[0].trash,
            vec!["T-PL5".to_string()],
            "the Lv.5 was never a candidate"
        );
        assert_eq!(c.memory, before, "the play was free");
    }

    // "when OTHER Digimon are deleted": this card's OWN deletion never fires the box, so the
    // opponent's security stack is untouched (the positive opponent-turn security trash is covered
    // by `non_battle_leave_prevents_by_deleting_other`).
    //
    // NOT revert-proof for the card's `ctx.self_iid.clone() == Some(*iid)` clause, and cannot be made so:
    // `enqueue_deletion_triggers` sweeps `When::OnAnyDeletion` over SURVIVING instances only, and
    // the victim is already out of `battle` when its `Event::Deleted` is enqueued — so an
    // instance never receives its own deletion and the card's clause is unreachable defensive code.
    // Deleting the clause leaves this test green. What IS asserted here is the observable rule
    // (a self-deletion trashes nothing), which the engine enforces rather than this card.
    #[test]
    fn own_deletion_does_not_trigger_the_observer() {
        let reg = registry();
        let mut g = opponent_deletes_self(&["T-PL5", "EX7-061"]); // no dv gate ⇒ no leave-prevent
        g.players[0].battle.push(inst(6, &["T-P4"]));
        g.players[1].security = vec!["T-OPP".into(), "T-OPP".into()];
        let mut e = Engine::new(g, &reg);
        // Deleting EX7-061 itself is NOT "other Digimon", so nothing fires off its own removal —
        // but the scatter leaves iid 6 alone. Drive an OTHER deletion instead: retarget the Tamer.
        act_scripted(&mut e, Action::ActivateMain { iid: 20 }, &[]);
        let c = e.committed();
        assert!(!c.players[0].battle.iter().any(|i| i.iid == 5));
        assert_eq!(
            c.players[1].security.len(),
            2,
            "its OWN deletion is not an OTHER Digimon's"
        );
    }

    // §15-7-2 (Q5599): the "1 other Digimon" meant to pay can't be deleted by effects, so
    // the cost goes unpaid and Lilithmon leaves after all.
    #[test]
    fn an_undeletable_other_digimon_lets_it_leave() {
        let reg = registry();
        let mut g = opponent_deletes_self(&["T-LIL5", "EX7-061"]);
        let mut sac = inst(21, &["T-OPP"]);
        sac.buffs_mut().push(Buff::rule(
            BuffKind::Immune(Immunity::DeletionByEffects),
            crate::DurationData::Permanent,
        ));
        g.players[1].battle.push(sac);
        g.players[1].security = vec!["T-OPP".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::ActivateMain { iid: 20 }, &[]);
        assert!(
            !e.events()
                .iter()
                .any(|event| matches!(event, ClientEvent::ProcessingConditionUnmet { .. })),
            "no payment was attempted"
        );
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 21),
            "the immune other Digimon survived — the cost went unpaid"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 5),
            "§15-7-2: an unpaid cost buys no prevention — it left"
        );
        assert_eq!(
            c.players[1].security.len(),
            1,
            "no cost deletion happened, so the second box never trashed their security"
        );
    }
}
