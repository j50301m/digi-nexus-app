//! AD1-018 LordKnightmon（ロードナイトモン） — Digimon / Purple·Black / Lv.6 / DP 11000 / play 11 / Mega / Virus /
//!   [Holy Warrior]/[Royal Knight].
//! Digivolve: Purple/Black Lv.5: Cost 3 (§4-24 dual-colour = two single-colour OR lines).
//! [Effect]
//!   When this card would be played, if you have a Digimon with [Knightmon] or [Lucemon] in its
//!     name, reduce the play cost by 5.
//!   [On Play] [When Digivolving] Until your opponent's turn ends, their Digimon's effects don't
//!     affect 1 of your Digimon.
//!   [All Turns] [Once Per Turn] When any of your Digimon with [Knightmon] or [Lucemon] in their
//!     texts are played, ＜De-Digivolve 2＞ 1 of your opponent's Digimon.
//! [Inherited] (none)
//! [Security] ＜De-Digivolve 1＞ 1 of your opponent's Digimon. Then, delete 1 of your opponent's
//!   Digimon with a play cost of 3 or less.
//! Q&A: Q6088-Q6093 — targets remain choosable when an effect cannot affect them.
//! Q6094: this card's own play can trigger its All Turns effect.
//! Q6095: Security effects activate before the battle.
//! Q6096: text references include names, traits and effects.
//! Q6915: this card's play raises both effects simultaneously; the player chooses their activation order.

use crate::card_query::catalog::ad1_018 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ad1_018::DEDIG2_PICK;
use crate::decision::prompt::catalog::ad1_018::PROTECT_PICK;
use crate::decision::prompt::catalog::ad1_018::SEC_DEDIG_PICK;
use crate::decision::prompt::catalog::ad1_018::SEC_DELETE_PICK;

/// "would be played" §7-1-3: -5 while the controller has a battle-area Digimon whose EFFECTIVE
/// name contains "Knightmon" or "Lucemon" (the instance-aware name read — a card-info override
/// counts, the printed name alone does not decide).
fn named_ally_play_discount(ctx: &PersistentCtx) -> i32 {
    let has = !ctx
        .matching(InstanceFilter::your_digimon().matches_name(&query::NAME_CONTAINS_KNIGHTMON))
        .is_empty()
        || !ctx
            .matching(InstanceFilter::your_digimon().matches_name(&query::NAME_CONTAINS_LUCEMON))
            .is_empty();
    if has { 5 } else { 0 }
}

/// `[On Play]/[When Digivolving]`: until the opponent's turn ends, their Digimon's effects don't
/// affect 1 of your Digimon (mandatory pick; Q6088-Q6093 = the engine `Immunity` semantics).
fn on_play_or_digivolving(ctx: &Ctx) -> RunResult {
    let Some(t) = ctx.pick_digimon_prompt(Filter::your_digimon(), false, &PROTECT_PICK)? else {
        return Ok(Outcome::Nothing);
    };
    // "until your opponent's turn ends": on your own turn that is the NEXT turn's end; if the
    // box fired on the opponent's turn (an effect-driven play/digivolve), their CURRENT turn end.
    let dur = if ctx.game.turn() == ctx.controller {
        Duration::UntilNextTurn
    } else {
        Duration::ThisTurn
    };
    Ok(Outcome::Sequence(vec![Op::GrantImmunity {
        targets: vec![t],
        immunity: Immunity::OpponentDigimonEffects,
        duration: dur,
    }]))
}

/// `[All Turns][OPT]`: when any of YOUR Digimon with [Knightmon]/[Lucemon] in their texts are
/// played — INCLUDING this card's own play (Q6094: it is on the field when the broadcast sweeps,
/// and its own name contains [Knightmon]) — ＜De-Digivolve 2＞ 1 opponent Digimon (mandatory).
fn when_knightmon_lucemon_text_played_trigger(ctx: &Ctx) -> bool {
    ctx.event.digimon_plays().any(|play| {
        let &CardPlayFacts {
            iid: ref subject,
            player,
            ..
        } = play.receipt();
        if player != ctx.controller {
            return false; // "your Digimon"
        }
        // Q6094: deliberately NO `subject != self` exclusion — the own play qualifies.
        let qualifies = top_card_def(ctx.game, ctx.registry, subject).is_some_and(|d| {
            crate::card_query::catalog::ad1_018::TEXT_KNIGHTMON.matches(&d)
                || crate::card_query::catalog::ad1_018::TEXT_LUCEMON.matches(&d)
        });
        if !qualifies {
            return false;
        }
        true
    })
}

fn when_knightmon_lucemon_text_played(ctx: &Ctx) -> RunResult {
    let Some(t) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEDIG2_PICK)? else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::DeDigivolve { iid: t, max: 2 }]))
}

/// `[Security]`: ＜De-Digivolve 1＞ 1 opponent Digimon (step 1); then delete 1 opponent Digimon
/// whose play cost — read on the board after the de-digivolve applied — is 3 or less.
fn security_effect(ctx: &Ctx) -> RunResult {
    let Some(t) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &SEC_DEDIG_PICK)?
    else {
        // No opponent Digimon to de-digivolve ⇒ the delete clause reads the board as it is.
        return delete_one_cheap(ctx);
    };
    Ok(Outcome::then_sequence(
        vec![Op::DeDigivolve { iid: t, max: 1 }],
        |ctx, _applied| delete_one_cheap(ctx),
    ))
}

/// "Then, delete 1 of your opponent's Digimon with a play cost of 3 or less" — the effective
/// field play cost (`Filter::max_play_cost`) of the top each Digimon has when this step resolves.
fn delete_one_cheap(ctx: &Ctx) -> RunResult {
    let cands = ctx.all_digimons(Filter::opponent_digimon().max_play_cost(3));
    Ok(
        match ctx
            .pick_from_iids_prompt(cands, 1, 1, &SEC_DELETE_PICK)?
            .first()
        {
            Some(t) => Outcome::Sequence(vec![Op::Delete { iid: t.clone() }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "AD1-018",
    name: "ロードナイトモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Black],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::HOLY_WARRIOR,
        crate::TypeTrait::ROYAL_KNIGHT,
    ],
    play_cost_mods: &[PlayCostMod {
        reduction: named_ally_play_discount,
    }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-1",
            registrations: &[3],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] ＜De-Digivolve 1＞ 1 of your opponent's Digimon. Then, delete 1 of your opponent's Digimon with a play cost of 3 or less.",
                "【セキュリティ】相手のデジモン1体を≪退化1≫。その後、登場コスト3以下の相手のデジモン1体を消滅させる。",
                "【安全區】將對方1隻數碼寶貝《退化1》。之後，消滅對方1隻登場消耗值3以下的數碼寶貝。",
                "【安防】将对方的1只数码宝贝《退化1》。此后，消灭对方1只登场费用不高于3的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] Until your opponent's turn ends, their Digimon's effects don't affect 1 of your Digimon.",
                "【登場時】【進化時】相手のターン終了まで、自分のデジモン1体は相手のデジモンの効果を受けない。",
                "【登場時】【進化時】在對方回合結束前，我方1隻數碼寶貝不受對方數碼寶貝的效果影響。",
                "【登场时】【进化时】直到对方的回合结束为止，我方1只数码宝贝不受到对方数码宝贝的效果影响。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When any of your Digimon with [Knightmon] or [Lucemon] in their texts are played, ＜De-Digivolve 2＞ 1 of your opponent's Digimon.",
                "【お互いのターン】[ターンに1回]「ナイトモン」/「ルーチェモン」の記述がある自分のデジモンが登場したとき、相手のデジモン1体を≪退化2≫。",
                "【雙方回合】［每回合1次］我方有記載「騎士獸」/「光明獸」的數碼寶貝登場時，將對方1隻數碼寶貝《退化2》。",
                "【双方的回合】[每回合1次]当我方记述有“骑士兽”/“光明兽”的数码宝贝登场时，将对方的1只数码宝贝《退化2》。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenPlayed,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: Some(EffectCondition::AtTrigger(
                    when_knightmon_lucemon_text_played_trigger,
                )),
                run: |ctx| when_knightmon_lucemon_text_played(ctx),
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_effect(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Knightmon]-NAMED ally — the play-cost condition reads names, not texts.
    static KNIGHT: CardDef = CardDef {
        number: "T-KNIGHT",
        name: "ナイトモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // An opponent stack for the de-digivolve boxes: Lv.3 cost-3 bottom, Lv.4, Lv.5 top.
    static BASE3: CardDef = CardDef {
        number: "T-BASE3",
        name: "Basemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static MID4: CardDef = CardDef {
        number: "T-MID4",
        name: "Midmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static TOP5: CardDef = CardDef {
        number: "T-TOP5",
        name: "Topmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static VICTIM: CardDef = CardDef {
        number: "T-VICT",
        name: "Victmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // An opponent Digimon whose effect debuffs ALL of ITS opponent's Digimon when any card is
    // played — the "opponent Digimon effect" the box-1 immunity must block.
    fn debuf_all(ctx: &Ctx) -> RunResult {
        let ops: Vec<Op> = ctx
            .all_digimons(crate::FilterData::opponent_digimon())
            .into_iter()
            .map(|i| crate::OpData::ModifyDp {
                iid: i,
                delta: -1000,
                duration: crate::DurationData::ThisTurn,
            })
            .collect();
        Ok(if ops.is_empty() {
            crate::OutcomeData::Nothing
        } else {
            crate::OutcomeData::Sequence(ops)
        })
    }
    static DEBUF: CardDef = CardDef {
        number: "T-DEBUF",
        name: "Debufmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        effects: &[Effect::new(
            When::WhenPlayed,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| debuf_all(ctx),
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn drive(e: &mut Engine, mut r: StepResult) -> StepResult {
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 12 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options.first().copied().into_iter().collect()))
                }
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                // §16-12: declare the full peel (what the engine used to do on its own).
                DecisionKind::ChooseNumber { max, .. } => e.answer_choice(Answer::Number(max)),
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        r
    }

    #[test]
    fn data_lines() {
        assert_eq!(CARD.digivolve.len(), 2, "dual-colour = two OR lines");
        assert!(
            CARD.digivolve
                .iter()
                .all(|r| r.level == Some(5) && r.cost == 3 && r.colors.len() == 1)
        );
        assert_eq!(CARD.play_cost, 11);
        assert!(
            crate::TextRef::test_family(crate::TextFamily::Knightmon).matches(&CARD),
            "the own name [LordKnightmon] contains [Knightmon] (Q6094)"
        );
    }

    // "would be played": a [Knightmon]-NAMED Digimon on the field → cost 11-5=6.
    #[test]
    fn play_cost_discount_with_knightmon_named_digimon() {
        let reg = Registry::new(vec![&CARD, &KNIGHT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 11;
        g.next_iid = 40;
        g.players[0].hand = vec!["AD1-018".into()];
        g.players[0].battle.push(inst(1, &["T-KNIGHT"]));
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let r = drive(&mut e, r);
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(crate::memory_from(c, 0), 5, "paid 11-5=6 from 11");
    }

    // Q6094: playing AD1-018 ITSELF (no other qualifying ally, full cost) fires its own
    // [All Turns] box — ＜De-Digivolve 2＞ trashes the opponent's Lv.5+Lv.4 tops. Revert-sensitive
    // against any future `subject != self` exclusion in the box.
    #[test]
    fn q6094_own_play_triggers_de_digivolve_2() {
        let reg = Registry::new(vec![&CARD, &BASE3, &MID4, &TOP5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 11;
        g.next_iid = 40;
        g.players[0].hand = vec!["AD1-018".into()];
        g.players[1]
            .battle
            .push(inst(20, &["T-BASE3", "T-MID4", "T-TOP5"]));
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let r = drive(&mut e, r);
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            crate::memory_from(c, 0),
            0,
            "no name-discount pre-play: full 11"
        );
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 20)
            .expect("opp");
        assert_eq!(
            opp.stack(),
            vec!["T-BASE3".to_string()],
            "Q6094: the own play fired the box — ＜De-Digivolve 2＞ trashed 2 tops"
        );
        assert!(c.players[1].trash.iter().any(|t| t == "T-TOP5"));
        assert!(c.players[1].trash.iter().any(|t| t == "T-MID4"));
    }

    // Box 1: the protected Digimon ignores an opponent DIGIMON's effect; the unprotected one
    // (AD1-018 itself here) still takes it.
    #[test]
    fn box1_immunity_blocks_opponent_digimon_effect() {
        let reg = Registry::new(vec![&CARD, &VICTIM, &DEBUF]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 11;
        g.next_iid = 40;
        g.players[0].hand = vec!["AD1-018".into()];
        g.players[0].battle.push(inst(1, &["T-VICT"]));
        g.players[1].battle.push(inst(20, &["T-DEBUF"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        // Box 1 protect pick: choose the VICTIM (iid 1) explicitly; every other decision takes
        // the first/positive option.
        let mut guard = 0;
        let mut protected = false;
        while r == StepResult::AwaitDecision && guard < 12 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    let pick = if !protected && options.contains(&1) {
                        protected = true;
                        1
                    } else {
                        options.first().copied().unwrap_or(1)
                    };
                    e.answer_choice(Answer::Iids(vec![pick]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                // §16-12: declare the full peel (what the engine used to do on its own).
                DecisionKind::ChooseNumber { max, .. } => e.answer_choice(Answer::Number(max)),
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // Q6085: the turn player's pendings (both own boxes) resolved first, so the immunity was
        // live when the opponent's play-reactor applied its -1000.
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            5000,
            "the protected Digimon ignored the opponent Digimon's -1000"
        );
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().is_some_and(|t| t == "AD1-018"))
            .expect("LordKnightmon on field");
        assert_eq!(
            crate::effective_dp(c, &reg, me.iid),
            10000,
            "the unprotected Digimon took the -1000"
        );
        let victim = c.players[0].battle.iter().find(|i| i.iid == 1).expect("v");
        assert!(
            victim.buffs().iter().any(|b| matches!(
                (&b.kind, &b.duration),
                (
                    BuffKind::Immune(Immunity::OpponentDigimonEffects),
                    crate::DurationData::UntilNextTurn
                )
            )),
            "granted on the own turn → lasts until the opponent's turn ends"
        );
    }

    // [When Digivolving]: digivolving via the base Purple line also fires the shared handler
    // (box #1, not [On Play]'s #0).
    #[test]
    fn when_digivolving_grants_immunity() {
        static SRC5: CardDef = CardDef {
            number: "T-SRC5AD18",
            name: "T-SRC5AD18",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(5),
            dp: CardNumber::new(9000),
            play_cost: CardNumber::new(9),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SRC5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 3;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-SRC5AD18"]));
        g.players[0].hand = vec!["AD1-018".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let r = drive(&mut e, r);
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(host.stack_top().map(String::as_str), Some("AD1-018"));
        assert!(
            host.buffs()
                .iter()
                .any(|b| matches!(b.kind, BuffKind::Immune(Immunity::OpponentDigimonEffects))),
            "the immunity landed on the (sole) target"
        );
    }

    // The ＜De-Digivolve 1＞ is BLOCKED (the attacker "isn't affected by ＜De-Digivolve＞
    // effects" — BT11-069 `Immunity::DeDigivolve`), so its cost-4 top stays. The continuation
    // reads the real board: cost 4 > 3 ⇒ NOT a delete candidate ⇒ it survives with both cards.
    // (A post-de-digivolve guess would have "seen" the cost-3 under-card and deleted it.)
    #[test]
    fn security_blocked_de_digivolve_leaves_the_target_out_of_the_delete_pool() {
        let reg = Registry::new(vec![&CARD, &BASE3, &TOP5]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = -3;
        g.next_iid = 40;
        g.players[0].security = vec!["AD1-018".into()];
        let mut shielded = inst(20, &["T-BASE3", "T-TOP5"]); // top cost 4, under cost 3
        shielded.buffs_mut().push(Buff::rule(
            BuffKind::Immune(Immunity::DeDigivolve),
            crate::DurationData::ThisTurn,
        ));
        g.players[1].battle.push(shielded);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 20,
            target: crate::AttackTargetData::Player,
        });
        let mut delete_pick_seen = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 12 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    if d.prompt.label == Some(SEC_DELETE_PICK.text().clone()) {
                        delete_pick_seen = true;
                    }
                    e.answer_choice(Answer::Iids(options.first().copied().into_iter().collect()))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                // §16-12: declare the full peel (what the engine used to do on its own).
                DecisionKind::ChooseNumber { max, .. } => e.answer_choice(Answer::Number(max)),
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            !delete_pick_seen,
            "no delete candidate: the shielded target still costs 4"
        );
        let c = e.committed();
        let t = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 20)
            .expect("the shielded attacker survives");
        assert_eq!(
            t.stack().len(),
            2,
            "the ＜De-Digivolve 1＞ was blocked — both cards remain"
        );
        assert!(
            !c.players[1].trash.iter().any(|t| t == "T-TOP5"),
            "nothing was de-digivolved"
        );
        assert!(
            !c.players[1].trash.iter().any(|t| t == "T-BASE3"),
            "nothing was deleted"
        );
    }

    // [Security] from a real attack: ＜De-Digivolve 1＞ strips the cost-4 top, THEN the delete
    // clause reads the post-de-digivolve cost-3 top → the attacker is deleted before the battle.
    // Revert-sensitive: the continuation must read the post-de-digivolve top (pre-op the cost is
    // 4 > 3).
    #[test]
    fn security_de_digivolve_then_delete_low_cost() {
        let reg = Registry::new(vec![&CARD, &BASE3, &TOP5]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn — the normal [Security] timing
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = -3; // p1 holds the memory
        g.next_iid = 40;
        g.players[0].security = vec!["AD1-018".into()];
        g.players[1].battle.push(inst(20, &["T-BASE3", "T-TOP5"])); // top cost 4, under cost 3
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Attack {
            attacker: 20,
            target: crate::AttackTargetData::Player,
        });
        let r = drive(&mut e, r);
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1].battle.is_empty(),
            "de-digivolved to the cost-3 top, then deleted (post-de-digivolve read)"
        );
        assert!(
            c.players[1].trash.iter().any(|t| t == "T-TOP5"),
            "de-dig trash"
        );
        assert!(
            c.players[1].trash.iter().any(|t| t == "T-BASE3"),
            "delete trash"
        );
        assert!(
            c.players[0].security.is_empty(),
            "the check consumed AD1-018"
        );
        assert!(
            c.players[0].trash.iter().any(|t| t == "AD1-018"),
            "no battle happened (the attacker left) — the security card was trashed"
        );
    }
}
