//! EX7-073 BeelStarmon (X Antibody)（ベルスターモンX抗体） — Digimon / Purple / Lv.6 / DP 12000 / play 12 / Mega / Virus /
//!   [Wizard]/[X Antibody]/[Three Musketeers].
//! Digivolve (standard): Purple Lv.5: Cost 4.
//!   PLUS [Special Digivolution Condition] [Digivolve] Lv.6 w/[Three Musketeers] trait w/o [X Antibody]
//!     trait: Cost 1.
//! [Effect]
//!   [When Digivolving] You may use 1 Option card with [Three Musketeers] in its text from your hand
//!     without paying the cost.
//!   [When Digivolving] [When Attacking] By trashing 2 cards with the [Three Musketeers] trait from
//!     this Digimon's digivolution cards, delete 1 of your opponent's Digimon with the highest level,
//!     and trash their top security card.
//! [Inherited] (none — a Lv.6 Mega prints no inherited box)
//! [Security] (none)
//!
//! - This card carries the [Three Musketeers] trait (so its OWN box's option-use predicate, which
//!   keys on TEXT, still reads it as a [3M]-in-text card via the trait branch).
//!
//! References: §15-7.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex7_073::HIGHEST_LEVEL_PICK;
use crate::decision::prompt::catalog::ex7_073::TRASH_COST_PICK;
use crate::decision::prompt::catalog::ex7_073::TRASH_TWO_GATE;
use crate::decision::prompt::catalog::ex7_073::USE_OPT_GATE;
use crate::decision::prompt::catalog::ex7_073::USE_OPT_PICK;

/// An Option card with [Three Musketeers] in its TEXT (trait-carriers ride the text predicate too).
fn musketeer_text_option(d: LiveCard<'_>) -> bool {
    d.is_option_card() && crate::card_query::catalog::ex7_073::TEXT_THREEMUSKETEERS.matches(&d)
}

/// `[When Digivolving]`: may use 1 Option with [3M] in its text from hand for free.
fn when_digivolving_use_option(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry.get(c).is_some_and(musketeer_text_option) && ctx.option_usable_free(p, c)
        })
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&USE_OPT_GATE, |ctx| {
        let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
        let Some(&pos) = ctx
            .pick_from_cards_prompt(opts, 1, 1, &USE_OPT_PICK)?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some((hand_index, _)) = cands.get(pos) else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::UseOptionFree {
            player: p,
            source: OptionUseSource::Hand(*hand_index),
            payment: Payment::WithoutPaying,
            used_to_security: false,
            waive_color: false, // §4-22 colour still binds (only the cost is waived)
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// `[When Digivolving]`/`[When Attacking]`: by trashing 2 [3M]-trait cards from THIS Digimon's dv
/// cards, delete 1 opponent Digimon with the highest level and trash their top security card.
static TRASH_TWO_DELETE_AND_TRASH_SEC_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&TRASH_TWO_GATE),
    payment: CostPlan::One(CostPart::TrashMatchingDigivolution {
        hosts: |ctx| ctx.self_iid.clone().into_iter().collect(),
        accept: Some(|d| crate::card_query::catalog::ex7_073::TRAIT_EXACT_1.matches(&d)),
        count: CostCardCount::Exact(2),
        prompt: &TRASH_COST_PICK,
        auto_all: true,
    }),
    benefit: &EffectStage::Process(|ctx, _input| {
        let mut ops: Vec<Op> = Vec::new();
        // "delete 1 of your opponent's Digimon with the highest level" (tie → labeled pick).
        match delete_one_highest_opponent(
            ctx,
            // Ruling 57 invariant A (§2-9-2 / Q2807 / Q3796): a LEVEL-LESS Digimon has no level, so
            // it neither sets nor ties the level extreme — not level 0, not an `i32::MAX` sentinel.
            |ctx, i| ctx.level(&i),
            &HIGHEST_LEVEL_PICK,
        )? {
            Outcome::Sequence(delete_ops) => ops.extend(delete_ops),
            Outcome::Prevent(_)
            | Outcome::Nothing
            | Outcome::ThenSequence { .. }
            | Outcome::PaidSequence(_) => {}
        }
        // "and trash their top security card." (mandatory — no "may").
        ops.push(Op::TrashSecurityTop {
            player: 1 - ctx.controller,
            n: 1,
        });
        Ok(ops_or_nothing(ops))
    }),
});

/// N10 pred: the whole special line — "Lv.6 w/[Three Musketeers] trait w/o [X Antibody] trait".
/// Canonical trait spelling is HYPHENATED "X-Antibody" (the card NAME has a space).
fn lv6_three_musketeers_without_x_antibody(d: &LiveCard<'_>) -> bool {
    d.is_level(6)
        && crate::card_query::catalog::ex7_073::TRAIT_EXACT_1.matches(&d)
        && !crate::card_query::catalog::ex7_073::TRAIT_EXACT_2.matches(&d)
}

pub static CARD: CardDef = CardDef {
    number: "EX7-073",
    name: "ベルスターモンX抗体",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(5),
        cost: 4,
        ..DigivolveReq::EMPTY
    }],
    conditional_digivolve_from: &[ConditionalDigivolveFrom {
        kind: DigivolveLineKind::Condition,
        // The inclusion half is a TRAIT, not a name, so the WHOLE line rides `from_pred`
        // (a pred-only conditional line matches on the predicate alone).
        from_name: None,
        from_name_contains: None,
        from_pred: Some(lv6_three_musketeers_without_x_antibody),
        cost: 1,
        condition: |_| true,
    }],
    traits: &[
        crate::TypeTrait::WIZARD,
        crate::TypeTrait::X_ANTIBODY,
        crate::TypeTrait::THREE_MUSKETEERS,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving] [When Attacking]",
                "【進化時】【アタック時】",
                "【進化時】【攻擊時】",
                "【进化时】【攻击时】",
            )),
            text: PromptText::new(
                "[When Digivolving] [When Attacking] By trashing 2 cards with the [Three Musketeers] trait from this Digimon's digivolution cards, delete 1 of your opponent's Digimon with the highest level, and trash their top security card.",
                "【進化時】【アタック時】このデジモンの進化元から、特徴に「三銃士」を持つカード2枚を破棄することで、最もLv.の高い相手のデジモン1体を消滅させ、相手のセキュリティを上から1枚破棄する。",
                "【進化時】【攻擊時】從此數碼寶貝的進化元中，廢除2張擁有「三槍手」特徵的卡片，並消滅對方1隻Lv.最高的數碼寶貝、從對方安全區最上面廢除1張卡片。",
                "【进化时】【攻击时】可丢弃此数码宝贝进化源中2张拥有“三枪手”特征的卡牌，并消灭对方1只Lv.数值最高的数码宝贝，且丢弃对方安防区最上方的1张卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] You may use 1 Option card with [Three Musketeers] in its text from your hand without paying the cost.",
                "【進化時】自分の手札から、「三銃士」の記述があるオプションカード1枚をコストを支払わずに使用できる。",
                "【進化時】從我方手牌中，1張有記載「三槍手」的行動卡不需耗費消耗值即可使用。",
                "【进化时】可以从我方的手牌中，不支付费用使用1张记述有“三枪手”的选项卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving_use_option(ctx),
            },
        ),
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &TRASH_TWO_DELETE_AND_TRASH_SEC_STAGES,
            },
        ),
        Effect::staged(
            When::WhenAttacking,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &TRASH_TWO_DELETE_AND_TRASH_SEC_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static M_OPT: CardDef = CardDef {
        number: "T-MOPT",
        name: "Musketeer Option",
        card_type: CardType::Option,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::THREE_MUSKETEERS],
        ..CardDef::EMPTY
    };
    // A [3M]-trait card that sits under this Digimon (the trash cost).
    static M_DIGI: CardDef = CardDef {
        number: "T-MDIGI",
        name: "Musketeer Digimon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::THREE_MUSKETEERS],
        ..CardDef::EMPTY
    };
    static OPP4: CardDef = CardDef {
        number: "T-OPP4",
        name: "Oppfour",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP6: CardDef = CardDef {
        number: "T-OPP6",
        name: "Oppsix",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // An inert security card: a Tamer is trashed on a check (§13-1-8-2) — no security battle.
    static SEC_TAMER: CardDef = CardDef {
        number: "T-STM",
        name: "Sectamer",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn reg() -> Registry {
        Registry::new(vec![&CARD, &M_OPT, &M_DIGI, &OPP4, &OPP6, &SEC_TAMER])
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 60;
        g.players[0].deck = vec!["T-MDIGI".into(); 4]; // §8-1-3 digivolve draw
        g
    }

    // Both [When Digivolving] boxes in one digivolution: the free [3M]-in-text Option use, and the
    // trash-2 cost that deletes the highest-level opponent and trashes their top security card.
    #[test]
    fn when_digivolving_uses_option_then_trashes_two_deletes_highest_and_security() {
        let reg = reg();
        let mut g = base_game();
        g.memory = 9; // the purple Lv.5 line costs 4
        // Top is a purple Lv.5 [3M]; after the digivolution there are exactly 2 [3M] digivolution
        // cards, so the §15-7 cost auto-resolves and the script stays about the optional half.
        g.players[0].battle.push(inst(1, &["T-MDIGI", "T-MDIGI"]));
        g.players[0].hand = vec!["EX7-073".into(), "T-MOPT".into()];
        g.players[1].battle.push(inst(20, &["T-OPP6"])); // Lv.6 — the highest
        g.players[1].battle.push(inst(21, &["T-OPP4"])); // Lv.4
        g.players[1].security = vec![SecCard::down("T-STM".into()); 2];
        let mut e = Engine::new(g, &reg);
        // Two [When Digivolving] boxes fire together, so answer reactively: accept every gate and
        // take the single Option candidate.
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { min, .. } => {
                    e.answer_choice(Answer::Indices((0..usize::from(min.max(1))).collect()))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("still on the field");
        assert_eq!(
            me.stack(),
            ["EX7-073".to_string()],
            "both [3M] digivolution cards paid the cost"
        );
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-MOPT".to_string()),
            "the [3M]-in-text Option was used for free"
        );
        assert!(
            c.players[1].battle.iter().all(|i| i.iid != 20),
            "the highest-level opponent was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 21),
            "the Lv.4 was not the highest"
        );
        assert_eq!(
            c.players[1].security.len(),
            1,
            "their top security card was trashed"
        );
        assert_eq!(
            c.memory,
            9 - 4,
            "only the digivolve cost — the Option was free"
        );
    }

    // [When Attacking]: the same trash-2 body, driven by a real attack (so the security stack loses
    // one card to the effect AND one to the attack's own check).
    #[test]
    fn attacking_trashes_two_deletes_highest_and_security() {
        let reg = reg();
        let mut g = base_game();
        g.players[0]
            .battle
            .push(inst(1, &["T-MDIGI", "T-MDIGI", "EX7-073"]));
        g.players[1].battle.push(inst(20, &["T-OPP6"]));
        g.players[1].security = vec![SecCard::down("T-STM".into()); 3];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[Answer::Indices(vec![0, 1])], // §15-7-4: accept the trash-2 cost
        );
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .map(|i| i.stack()),
            Some(vec!["EX7-073".to_string()]),
        );
        assert!(
            c.players[1].battle.is_empty(),
            "the Lv.6 opponent was deleted"
        );
        assert_eq!(
            c.players[1].security.len(),
            1,
            "one card to the effect, one to the attack's security check"
        );
    }

    // §15-7-4: trashing 2 digivolution cards is the player's choice — declining the labeled gate
    // keeps them buried and deletes nothing.
    #[test]
    fn declining_the_trash_two_gate_keeps_the_dv_cards() {
        let reg = reg();
        let mut g = base_game();
        g.players[0]
            .battle
            .push(inst(1, &["T-MDIGI", "T-MDIGI", "EX7-073"]));
        g.players[1].battle.push(inst(20, &["T-OPP6"]));
        g.players[1].security = vec![SecCard::down("T-STM".into()); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if matches!(d.kind, DecisionKind::Optional { .. })
                && d.prompt.processing_label.as_ref() == Some(TRASH_TWO_GATE.text())
            {
                saw_gate = true;
                r = e.answer_choice(Answer::Bool(false));
                continue;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&TRASH_TWO_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(false))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(saw_gate, "the trash-2 cost was offered as a gate");
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .map(|i| i.stack().len()),
            Some(3),
            "declined → both digivolution cards stay"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 20),
            "declined → nothing was deleted"
        );
    }

    // Fewer than 2 [3M] digivolution cards → the §15-7 cost is unpayable and the whole clause is
    // skipped: nothing is deleted, no security is trashed, and nothing is asked.
    //
    // The stack is deliberately TWO digivolution cards of which exactly ONE is [3M]. That is what
    // makes this test load-bearing on the [Three Musketeers] filter: drop the trait clause and the
    // pool becomes 2, the clause fires, and this test reddens. (the rewrite left a board
    // with ZERO [3M] cards under the top, so nothing distinguished "not a [3M] card" from "not
    // enough of them".)
    //
    // Measured, so no one re-derives it: loosening `pool.len() < 2` alone is NOT observable — the
    // downstream `picks.len() < 2` guard absorbs a pool of 1 and still returns `Nothing`. The "2"
    // is pinned from ABOVE instead, by the two positive tests (tightening it to 3 reddens both).
    #[test]
    fn attacking_skips_without_two_musketeer_dv_cards() {
        let reg = reg();
        let mut g = base_game();
        g.players[0]
            .battle
            .push(inst(1, &["T-MDIGI", "T-OPP4", "EX7-073"]));
        g.players[1].battle.push(inst(20, &["T-OPP6"]));
        g.players[1].security = vec![SecCard::down("T-STM".into()); 3];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[],
        );
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 20),
            "no cost, no delete"
        );
        assert_eq!(
            c.players[1].security.len(),
            2,
            "only the attack's own security check happened"
        );
    }
    /// The special line prints "w/o [X Antibody] trait", and the FIRST card that clause
    /// excludes is this one — same level, the [Three Musketeers] trait, and it carries [X-Antibody] itself. It had been
    /// written as `DigivolveReq { name, level }` on the claim that no printed source would ever
    /// fall in the gap; a second copy of this very card always did.
    ///
    /// Both fixtures are off-colour/off-level for the printed line, so only the special line can
    /// accept them.
    #[test]
    fn its_own_x_antibody_form_cannot_use_the_no_x_antibody_line() {
        static PLAIN: CardDef = CardDef {
            number: "T-P394",
            name: "Beelstarmon Alt",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(6),
            dp: CardNumber::new(6000),
            play_cost: CardNumber::new(6),
            traits: &[crate::TypeTrait::WIZARD, crate::TypeTrait::THREE_MUSKETEERS],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 9;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["EX7-073"])); // a second copy of THIS card
        g.players[0].battle.push(inst(2, &["T-P394"])); // the same shape without [X-Antibody]
        g.players[0].hand = vec!["EX7-073".into()];
        g.players[0].deck = vec!["T-P394".into(), "T-P394".into()];
        let legal = legal_actions(&g, &reg).expect("board query settles");
        assert!(
            legal.contains(&Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 2,
            }),
            "the source WITHOUT the [X-Antibody] trait satisfies the special line"
        );
        assert!(
            !legal.contains(&Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            "this card's own [X Antibody] form is exactly what \"w/o [X Antibody] trait\" excludes"
        );
        // Drive it: the special line is not just legal, it RESOLVES — the digivolution completes at
        // the printed cost with the non-[X Antibody] source.
        let before = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 2,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone()
            {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options.into_iter().take(1).collect()))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("EX7-073"),
            "the special line completed the digivolution"
        );
        assert_eq!(before - c.memory, 1, "at the special line's printed cost");
    }
}
