//! BT9-107 Metal Impulse（メタルインパルス） — Purple/Black Option, play cost 6.
//! Effect: [Main] Trash up to 3 cards in your hand. For each card trashed by this effect,
//!         ＜De-Digivolve 1＞ 1 of your opponent's Digimon. (Trash 1 card from the top of one of your
//!         opponent's Digimon. If it has no digivolution cards, or becomes a level 3 Digimon, you
//!         can't trash any more cards.) Then, delete 1 of your opponent's level 4 or lower Digimon.
//! Inherited: (none)
//! Security: [Security] Activate this card's [Main] effect.
//!
//! Whole-card ownership. Boxes:
//! - effect[0] `[Main]` (`ActiveAt::Hand`):
//!   1. "Trash UP TO 3 cards in your hand" — a mass "up to N" pick (LABEL only, no gate); the
//!      excluded BT9-107 itself is already out of hand (§9-1-4 removed on use). `Op::TrashFromHand`.
//!   2. "For each card trashed, ＜De-Digivolve 1＞ 1 of your opponent's Digimon" — Q1915: the
//!      ＜De-Digivolve＞ applies to ONE chosen opponent Digimon (not one per card). Q1916: with N
//!      cards trashed it activates N times on that SAME Digimon — modelled as N looped
//!      `Op::DeDigivolve { max: 1 }` on the chosen iid (each trims the top one step, stopping at
//!      Lv.3 / when no digivolution cards remain, exactly §16-12). A single labeled pick of the
//!      target; skipped when nothing was trashed or there's no opponent Digimon.
//!   3. "Then, delete 1 of your opponent's level 4 or lower Digimon" — a single labeled pick over
//!      `Filter::opponent_digimon().max_level(4)` → `Op::Delete`, read on the board step 2 left
//!      (`Outcome::then_sequence`), so a Digimon this effect just de-digivolved into Lv.≤4 is a legal target
//!      (§15-1-2 / §15-8-3-7). Q1915: this MAY target a Digimon OTHER than the ＜De-Digivolve＞
//!      target.
//! - effect[1] `[Security]` "Activate this card's [Main] effect": the SAME body runs.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt9_107::DEDIGI_PICK;
use crate::decision::prompt::catalog::bt9_107::DELETE_PICK;
use crate::decision::prompt::catalog::bt9_107::TRASH_PICK;

/// Shared [Main]/[Security] body.
fn metal_impulse(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    // 1. "Trash up to 3 cards in your hand" — a mass "up to N" pick (label only, no gate).
    let hand_idxs =
        ctx.pick_zone_cards_prompt(p, CardZone::Hand, CardFilter::any(), 0, 3, &TRASH_PICK)?;
    if hand_idxs.is_empty() {
        return delete_le_lv4(ctx);
    }
    Ok(Outcome::then_sequence(
        vec![Op::TrashFromHand {
            player: p,
            indices: hand_idxs,
        }],
        |ctx, applied| {
            // 2. "For each card trashed, ＜De-Digivolve 1＞ 1 of your opponent's Digimon" (Q1915:
            //    ONE target; Q1916: N times on that same Digimon) — N is the number the trash
            //    really removed, read off its report; the target is chosen on the post-trash board.
            let n = applied.count(0);
            if n == 0 {
                return delete_le_lv4(ctx);
            }
            // Mandatory target (auto-no-op if the opponent has no Digimon).
            let Some(target) =
                ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEDIGI_PICK)?
            else {
                return delete_le_lv4(ctx);
            };
            let peels = vec![
                Op::DeDigivolve {
                    iid: target,
                    max: 1,
                };
                n
            ];
            // 3. The "Then" runs on the board steps 1-2 really left behind.
            Ok(Outcome::then_sequence(peels, |ctx, _applied| {
                delete_le_lv4(ctx)
            }))
        },
    ))
}

/// "Then, delete 1 of your opponent's level 4 or lower Digimon" (Q1915: may differ from the
/// ＜De-Digivolve＞ target) — mandatory if a Lv.≤4 target exists. The level is read after the
/// ＜De-Digivolve 1＞s, so a Digimon they just peeled into range is a candidate (§15-8-3-7, §16-12).
fn delete_le_lv4(ctx: &Ctx) -> RunResult {
    let Some(iid) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon().max_level(4), false, &DELETE_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Delete { iid }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT9-107",
    name: "メタルインパルス",
    card_type: CardType::Option,
    colors: &[Color::Purple, Color::Black],
    play_cost: CardNumber::new(6),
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
                "[Security] Activate this card's [Main] effect.",
                "【セキュリティ】このカードの【メイン】効果を発揮する。",
                "【安全區】發揮此張卡片的【主要】效果。",
                "【安防】发动此卡牌的【主要】效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] Trash up to 3 cards in your hand. For each card trashed by this effect, ＜De-Digivolve 1＞ 1 of your opponent's Digimon. (Trash 1 card from the top of one of your opponent's Digimon. If it has no digivolution cards, or becomes a level 3 Digimon, you can't trash any more cards.) Then, delete 1 of your opponent’s level 4 or lower Digimon.",
                "【メイン】自分の手札を3枚まで破棄する。相手のデジモン1体をこの効果で破棄したカード1枚ごとに≪退化1≫（相手のデジモンに重ねられたカードを、上から1枚破棄する。進化元がなくなるか、Lv.3のデジモンになったらそれ以上破棄できない）。その後、Lv.4以下の相手のデジモン1体を消滅させる。",
                "【主要】廢除我方至多3張手牌。每有1張因此效果而廢除的卡片，將對方1隻數碼寶貝《退化1》（從最上面開始廢除1張對方疊在數碼寶貝上的卡片。若進化元消失，或成為Lv.3的數碼寶貝就無法再廢除）。之後，消滅對方1隻Lv.4以下的數碼寶貝。",
                "【主要】丢弃我方的最多3张手牌。通过此效果被丢弃的卡牌每有1张，将对方的1只数码宝贝《退化1》（丢弃重叠在对方数码宝贝最上方的1张卡牌。若已无任何进化源，或数码宝贝达到Lv.3则不再丢弃）。此后，消灭对方1只等级不高于Lv.4的数码宝贝。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| metal_impulse(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| metal_impulse(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A purple source on the field satisfies the §4-22 colour requirement (a 2-colour Option needs
    // both colours matched; we give the controller a purple+black Digimon).
    static SRC: CardDef = CardDef {
        number: "T-SRC",
        name: "Srcmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple, Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static EGG: CardDef = CardDef {
        number: "T-EGG",
        name: "Eggmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static LV4: CardDef = CardDef {
        number: "T-LV4",
        name: "Lv4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static LV5: CardDef = CardDef {
        number: "T-LV5",
        name: "Lv5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // A junk hand card (to trash).
    static JUNK: CardDef = CardDef {
        number: "T-JUNK",
        name: "ジャンクモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // The "Then" deletes on the board the ＜De-Digivolve＞s left: the opponent's ONLY Digimon is a
    // Lv.5 that this effect's own peel brings to Lv.4. Reverting the two-step split leaves the delete
    // pick reading the pre-peel level, so nothing is offered and it survives.
    #[test]
    fn the_delete_sees_the_level_its_own_peel_left() {
        let reg = Registry::new(vec![&CARD, &SRC, &LV4, &LV5, &JUNK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 8;
        g.players[0].battle.push(inst(1, &["T-SRC"]));
        g.players[0].hand = vec!["BT9-107".into(), "T-JUNK".into()];
        // The opponent's only Digimon: LV4 under LV5 → one peel makes it Lv.4.
        g.players[1].battle.push(inst(10, &["T-LV4", "T-LV5"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut digimon_picks = 0;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseCards { options, .. }
                    if options.iter().all(|o| o == "T-JUNK") =>
                {
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChooseDigimon { options, .. } => {
                    digimon_picks += 1;
                    assert_eq!(options, vec![10]);
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(
            digimon_picks, 2,
            "the ＜De-Digivolve＞ pick, then the delete pick"
        );
        assert!(
            !e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "the peel made it Lv.4, so the Then deleted it"
        );
    }

    // [Main]: trash 2 hand cards → ＜De-Digivolve＞ the chosen opponent Digimon twice (LV5 over LV4
    // over EGG → trims 2 forms back to EGG), then delete 1 opponent level-4-or-lower Digimon.
    #[test]
    fn main_dedigivolves_n_then_deletes_low_level() {
        let reg = Registry::new(vec![&CARD, &SRC, &EGG, &LV4, &LV5, &JUNK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 8;
        g.players[0].battle.push(inst(1, &["T-SRC"])); // purple+black source
        g.players[0].hand = vec!["BT9-107".into(), "T-JUNK".into(), "T-JUNK".into()];
        // iid 10: a 3-high stack (EGG / LV4 / LV5) — ＜De-Digivolve 1＞ ×2 trims LV5 then LV4 → EGG.
        g.players[1]
            .battle
            .push(inst(10, &["T-EGG", "T-LV4", "T-LV5"]));
        // iid 11: a separate level-4 Digimon — the "then delete" target.
        g.players[1].battle.push(inst(11, &["T-LV4"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut peeled = false;
        while r == StepResult::AwaitDecision {
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                // 1. trash both junk cards (the BT9-107 is already out of hand).
                DecisionKind::ChooseCards { options, .. }
                    if options.iter().all(|o| o == "T-JUNK") =>
                {
                    e.answer_choice(Answer::Indices(vec![0, 1]))
                }
                // 2. ＜De-Digivolve＞ target = iid 10. iid 11 is offered too
                // (it has no digivolution cards, so naming it wastes the effect — the engine
                // marks that rather than hiding it), so this window is identified by ORDER.
                DecisionKind::ChooseDigimon { options, .. } if !peeled && options.contains(&10) => {
                    peeled = true;
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                // 3. delete target = iid 11 (a level-4 Digimon).
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&11) => {
                    e.answer_choice(Answer::Iids(vec![11]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        // iid 10 trimmed twice → top is EGG.
        let d10 = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("iid 10 on field");
        assert_eq!(
            d10.stack_top().map(String::as_str),
            Some("T-EGG"),
            "＜De-Digivolve＞ ×2 → EGG"
        );
        // iid 11 deleted.
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "the level-4 Digimon was deleted"
        );
    }

    // [Main]: trashing nothing skips the ＜De-Digivolve＞ but still allows the "then delete".
    #[test]
    fn main_no_trash_still_deletes() {
        let reg = Registry::new(vec![&CARD, &SRC, &EGG, &LV4, &LV5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 8;
        g.players[0].battle.push(inst(1, &["T-SRC"]));
        g.players[0].hand = vec!["BT9-107".into()]; // nothing else to trash
        g.players[1]
            .battle
            .push(inst(10, &["T-EGG", "T-LV4", "T-LV5"]));
        g.players[1].battle.push(inst(11, &["T-LV4"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![])), // trash nothing
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&11) => {
                    e.answer_choice(Answer::Iids(vec![11]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        // No ＜De-Digivolve＞ happened (iid 10 stack unchanged).
        let d10 = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("iid 10 on field");
        assert_eq!(
            d10.stack_top().map(String::as_str),
            Some("T-LV5"),
            "no trash ⇒ no ＜De-Digivolve＞"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "the level-4 Digimon still deleted"
        );
    }

    // [Security] activates the [Main] effect.
    #[test]
    fn security_activates_main() {
        let reg = Registry::new(vec![&CARD, &SRC, &EGG, &LV4, &LV5]);
        let mut g = Game::new();
        g.turn = 1; // p1 attacks p0's security
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.players[1].battle.push(inst(1, &["T-SRC"])); // p1 attacker
        g.players[0].security = vec!["BT9-107".into()];
        g.players[1].battle.push(inst(11, &["T-LV4"])); // p0 can delete it via [Security]
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![])),
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&11) => {
                    e.answer_choice(Answer::Iids(vec![11]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "[Security] deleted the level-4 Digimon"
        );
    }

    // "For each card trashed by this effect" — the number of ＜De-Digivolve 1＞ rounds follows the
    // number the trash reported, not the number picked.
    #[test]
    fn the_peels_follow_the_cards_that_were_really_trashed() {
        let reg = Registry::new(vec![&CARD, &SRC, &LV4, &LV5, &JUNK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.players[0].hand = vec!["T-JUNK".into(), "T-JUNK".into()];
        g.players[1].battle.push(inst(10, &["T-LV4", "T-LV5"]));
        let answers = [Answer::Indices(vec![0, 1]), Answer::Iids(vec![10])];
        let ctx = Ctx::test_new(
            &g,
            &reg,
            None,
            Some("BT9-107".into()),
            0,
            crate::LiveEvent::TurnEnded,
            When::Main,
            None,
            None,
            None,
            &answers,
            0,
        );
        let crate::OutcomeData::ThenSequence { ops, then } = metal_impulse(&ctx).expect("no pause")
        else {
            panic!("expected the two-step trash-then-peel shape");
        };
        assert!(
            matches!(ops.as_slice(), [crate::OpData::TrashFromHand { indices, .. }] if indices.len() == 2)
        );
        let outcome = then(
            &ctx,
            &crate::AppliedData::test_from_reports(vec![crate::OpReportData::counted(
                CountSubject::Cards,
                1,
                false,
            )]),
        )
        .expect("no pause");
        let crate::OutcomeData::ThenSequence { ops, .. } = outcome else {
            panic!("expected the peels as the next step, got {outcome:?}");
        };
        assert!(
            matches!(&(ops.as_slice()), [crate::OpData::DeDigivolve {
                    iid: expected_instance_0,
                    max: 1
                }] if expected_instance_0.eq(&ctx.game.test_reference(10))),
            "two picked, one trashed ⇒ one ＜De-Digivolve 1＞, got {ops:?}"
        );
    }
}
