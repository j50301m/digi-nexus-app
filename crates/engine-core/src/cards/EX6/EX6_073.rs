//! EX6-073 Ogudomon（オグドモン） — Digimon / Purple / Lv.7 / DP 16000 / play 16 / Mega / Virus / [Avatar].
//! Digivolve: Purple Lv.6: Cost 7. PLUS [Special Digivolution Condition] [Digivolve] Lv.5 or higher
//!   w/[Seven Great Demon Lords] trait: Cost 6.
//! [Effect]
//!   [When Digivolving] [When Attacking] You may place up to 7 [Seven Great Demon Lords] trait cards
//!     with different names from your trash as this Digimon's bottom digivolution cards. If 4 or more
//!     were placed, delete 1 of your opponent's Digimon or Tamers.
//!   [When Attacking] By returning 7 [Seven Great Demon Lords] trait cards with different names from this
//!     Digimon's digivolution cards to the bottom of the deck, delete 7 of your opponent's Digimon or
//!     Tamers. Then, trash the top 7 cards of their security stack. For each card this effect deleted,
//!     reduce the number of security cards trashed by 1.
//! [Inherited] (none)
//! [Security] (none)
//! Q&A: Q3823 — [Beelzemon] and [Beelzemon (X Antibody)] ARE "cards with different names". Q3824 —
//!   [Beelzemon] and [Beelzemon ACE] are the SAME name (ACE is not part of the name). Q3825 — the "if 4
//!   or more were placed" condition is met only when 4+ are placed FOR A SINGLE ACTIVATION (two separate
//!   activations placing 2 each do NOT combine). Q3826 — the box-2 "return 7" cost is ALL-OR-NOTHING
//!   (you can't return just 1). Q3827 — if a would-be-deleted Digimon/Tamer is PREVENTED from deletion,
//!   the "then" security-trash count stays 7 for that target (the reduction uses the count this effect
//!   ACTUALLY deleted). Q6040 — if Ogudomon is removed from the battle area during the deletion of the
//!   1st target, you STILL resolve the part after "then".

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex6_073::DELETE_PICK_4PLUS;
use crate::decision::prompt::catalog::ex6_073::DELETE_PICK_SEVEN;
use crate::decision::prompt::catalog::ex6_073::PLACE_PICK;
use crate::decision::prompt::catalog::ex6_073::RETURN_GATE;

/// The [Seven Great Demon Lords] trait predicate.
fn is_sgdl(d: LiveCard<'_>) -> bool {
    crate::card_query::catalog::ex6_073::TRAIT_EXACT_1.matches(&d)
}

/// §2-3-1-4 (Q3824): an ACE copy dedups against its base name; an X-Antibody in the name IS part
/// of it (Q3823 — distinct). The key is the whole name IDENTITY, so a collision name does not
/// merge its two families either.
fn base_name(d: LiveCard<'_>) -> crate::NameIdentity<'static> {
    d.name_identity()
}

/// ONE representative trash index per DISTINCT [SGDL] base name (in trash order) — the "up to 7 with
/// different names" candidate set (picking any subset yields all-different-names).
fn distinct_sgdl_trash_reps(ctx: &Ctx) -> Vec<usize> {
    let mut reps: Vec<usize> = Vec::new();
    let mut seen: Vec<crate::NameIdentity<'static>> = Vec::new();
    {
        for (i, c) in ctx.game.trash(ctx.controller).iter().enumerate() {
            let Some(d) = ctx.registry.get(c) else {
                continue;
            };
            if !is_sgdl(d) {
                continue;
            }
            let bn = base_name(d);
            if !seen.contains(&bn) {
                seen.push(bn);
                reps.push(i);
            }
        }
    }
    reps
}

/// The opponent's battle-area "Digimon or Tamer" instances (field Digimon incl. §4-3-1 egg, or a
/// Tamer) — the targeting set the AND-only `Filter` can't express (the ST17-08 idiom).
fn opponent_digimon_or_tamer(ctx: &Ctx) -> Vec<Iid> {
    let opp = 1 - ctx.controller;
    {
        ctx.game
            .battle(opp)
            .filter(|i| {
                top_card_def(ctx.game, ctx.registry, i.iid())
                    .is_some_and(|d| d.is_digimon() || d.is_tamer())
            })
            .map(|i| i.iid())
            .collect()
    }
}

/// `[When Digivolving][When Attacking]`: place up to 7 distinct-named [SGDL] from trash under self; if
/// 4+ actually placed, delete 1 opponent Digimon/Tamer.
fn place_up_to_seven(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let reps = distinct_sgdl_trash_reps(ctx);
    if reps.is_empty() {
        return Ok(Outcome::Nothing);
    }
    // "you may place UP TO 7 … different names" — a LABEL-only mass pick (0..=min(7, reps)); the "you
    // may" is the 0-minimum (an empty pick = decline).
    let max = reps.len().min(7) as u8;
    let opts: Vec<CardId> = reps
        .iter()
        .filter_map(|&i| ctx.game.trash(ctx.controller).get(i).cloned())
        .collect();
    let picks =
        ctx.for_ordered_placement(ctx.pick_from_cards_prompt(opts, 0, max, &PLACE_PICK), &[])?;
    let indices: Vec<usize> = picks.iter().filter_map(|&j| reps.get(j).copied()).collect();
    if indices.is_empty() {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::then_sequence(
        vec![Op::PlaceTrashCardsUnder {
            order: PlacementOrder::Selected,
            player: ctx.controller,
            host: me,
            indices,
            below_top: false,
        }],
        // The executor reports the cards it actually placed if its host or indices become unavailable.
        |ctx, applied| delete_if_four_placed(ctx, applied.count(0)),
    ))
}

fn delete_if_four_placed(ctx: &Ctx, placed: usize) -> RunResult {
    if placed < 4 {
        return Ok(Outcome::Nothing);
    }
    let cands = opponent_digimon_or_tamer(ctx);
    let Some(iid) = ctx
        .pick_from_iids_prompt(cands, 1, 1, &DELETE_PICK_4PLUS)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Delete { iid }]))
}

/// `[When Attacking]`: by returning 7 distinct-named [SGDL] digivolution cards to the deck bottom,
/// delete up to 7 opponent Digimon/Tamers; then trash `7 − deleted` from the top of their security.
static WHEN_ATTACKING_RETURN_SEVEN_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| matches!(ctx.event.clone(), Event::Attacking { iid, .. } if ctx.self_iid.clone() == Some(iid.clone())),
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&RETURN_GATE),
        payment: CostPlan::One(CostPart::ReturnDigivolutionToDeck {
            host: CostPlacementHost::This,
            accept: is_sgdl,
            count: CostCardCount::Exact(7),
            distinct_names: true,
            auto_all: true,
            prompt: &UNDER_RETURN_PICK,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            let opp = 1 - ctx.controller;
            // "delete 7 of your opponent's Digimon or Tamers" — the player chooses which (≤7 available
            // → take all), read on the post-cost board.
            let cands = opponent_digimon_or_tamer(ctx);
            let want = cands.len().min(7) as u8;
            let targets: Vec<Iid> = if cands.is_empty() {
                Vec::new()
            } else {
                ctx.pick_from_iids_prompt(cands, want, want, &DELETE_PICK_SEVEN)?
            };
            // "Then, trash the top 7 cards of their security stack. For each card this effect deleted,
            // reduce the number of security cards trashed by 1." — the count is what this effect
            // ACTUALLY deleted (Q3827), read from the delete step's report.
            let security_trash = move |deleted: usize| -> Outcome {
                let to_trash = 7u8.saturating_sub(deleted.min(7) as u8);
                if to_trash == 0 {
                    Outcome::Nothing
                } else {
                    Outcome::Sequence(vec![Op::TrashSecurityTop {
                        player: opp,
                        n: to_trash,
                    }])
                }
            };
            if targets.is_empty() {
                return Ok(security_trash(0));
            }
            let deletes: Vec<Op> = Simultaneous::Delete { targets }.into_ops();
            Ok(Outcome::then_sequence(deletes, move |_ctx, applied| {
                Ok(security_trash(applied.deleted_count()))
            }))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "EX6-073",
    name: "オグドモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(7),
    dp: CardNumber::new(16000),
    play_cost: CardNumber::new(16),
    digivolve: &[
        // Printed Purple Lv.6: Cost 7.
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(6),
            cost: 7,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.5 or higher w/[SGDL]: Cost 6 — "or higher" expanded to
        // Lv.5/6/7 (the engine matches `level` exactly), no colour requirement.
        DigivolveReq {
            level: Some(5),
            cost: 6,
            traits: &["七大魔王"],
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(6),
            cost: 6,
            traits: &["七大魔王"],
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(7),
            cost: 6,
            traits: &["七大魔王"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::AVATAR],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving] [When Attacking]",
                "【進化時】【アタック時】",
                "【進化時】【攻擊時】",
                "【进化时】【攻击时】",
            )),
            text: PromptText::new(
                "[When Digivolving] [When Attacking] You may place up to 7 [Seven Great Demon Lords] trait cards with different names from your trash as this Digimon's bottom digivolution cards. If 4 or more were placed, delete 1 of your opponent's Digimon or Tamers.",
                "【進化時】【アタック時】自分のトラッシュから、特徴に「七大魔王」を持ち名称の異なるカード7枚までをこのデジモンの進化元の下に置ける。4枚以上置いたなら、相手のデジモン/テイマー1体を消滅させる。",
                "【進化時】【攻擊時】從我方廢卡區中，可將至多7張擁有「七大魔王」特徵名稱不同的卡片放置在此數碼寶貝的進化元下面。若放置4張以上，消滅對方1隻數碼寶貝/馴獸師。",
                "【进化时】【攻击时】可以从我方的废弃区中，将最多7张拥有“七大魔王”特征且名称不同的卡牌置于此数码宝贝的进化源最下方。若放置了4张或更多，则消灭对方的1只数码宝贝/驯兽师。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] By returning 7 [Seven Great Demon Lords] trait cards with different names from this Digimon's digivolution cards to the bottom of the deck, delete 7 of your opponent's Digimon or Tamers. Then, trash the top 7 cards of their security stack. For each card this effect deleted, reduce the number of security cards trashed by 1.",
                "【アタック時】このデジモンの進化元から、特徴に「七大魔王」を持ち名称の異なるカード7枚をデッキの下に戻すことで、相手のデジモン/テイマー7体を消滅させる。その後、相手のセキュリティを上から7枚破棄する。この効果で消滅した1体ごとに、破棄するセキュリティ枚数-1。",
                "【攻擊時】從此數碼寶貝的進化元中，將7張擁有「七大魔王」特徵名稱不同的卡片放回卡組下面，並消滅對方7隻數碼寶貝/馴獸師。之後，從對方安全區最上面廢除7張卡片。以此效果每消滅1隻，廢除的安全區卡片張數-1。",
                "【攻击时】可从此数码宝贝的进化源中，将7张拥有“七大魔王”特征且名称不同的卡牌放回到卡组最下方，并消灭对方的7只数码宝贝/驯兽师。此后，丢弃对方安防区最上方的7张卡牌。通过此效果每消灭1只，丢弃的安防卡牌张数-1。",
            ),
        },
    ],
    effects: &[
        // [When Digivolving][When Attacking] place up to 7 distinct [SGDL] from trash; if 4+, delete 1.
        Effect::new(
            When::WhenDigivolvingOrAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| place_up_to_seven(ctx),
            },
        ),
        // [When Attacking] return-7-cost mass delete + security-offset.
        Effect::staged(
            When::WhenAttacking,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &WHEN_ATTACKING_RETURN_SEVEN_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // Distinctly-named [SGDL] Digimon (for the trash-place / return-cost pools).
    macro_rules! sgdl {
        ($id:ident, $num:literal, $name:literal) => {
            static $id: CardDef = CardDef {
                number: $num,
                name: $name,
                card_type: CardType::Digimon,
                colors: &[Color::Purple],
                level: CardNumber::new(6),
                dp: CardNumber::new(12000),
                play_cost: CardNumber::new(12),
                traits: &[
                    crate::TypeTrait::DEMON_LORD,
                    crate::TypeTrait::SEVEN_GREAT_DEMON_LORDS,
                ],
                ..CardDef::EMPTY
            };
        };
    }
    sgdl!(S_A, "S-A", "リヴァイアモン");
    sgdl!(S_B, "S-B", "リリスモン");
    sgdl!(S_C, "S-C", "ベルゼブモン");
    sgdl!(S_D, "S-D", "ベルフェモン");
    sgdl!(S_E, "S-E", "バルバモン");
    sgdl!(S_F, "S-F", "Daemon");
    sgdl!(S_G, "S-G", "ルーチェモン");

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
    static OPP_TAMER: CardDef = CardDef {
        number: "T-TAM",
        name: "Tamermon",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        ..CardDef::EMPTY
    };
    // A Lv.5 [SGDL] source for the special digivolve condition test.
    static SRC5: CardDef = CardDef {
        number: "T-SRC5",
        name: "デスモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        traits: &[
            crate::TypeTrait::DEMON_LORD,
            crate::TypeTrait::SEVEN_GREAT_DEMON_LORDS,
        ],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    fn reg() -> Registry {
        Registry::new(vec![
            &CARD, &S_A, &S_B, &S_C, &S_D, &S_E, &S_F, &S_G, &OPP, &OPP_TAMER, &SRC5,
        ])
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 9;
        g.memory = 10;
        g.next_iid = 30;
        g
    }

    // Special digivolve condition: a Lv.5 [SGDL] source digivolves into Ogudomon for cost 6.
    #[test]
    fn special_digivolve_lv5_sgdl_cost_6() {
        let reg = reg();
        let mut g = base();
        g.memory = 6;
        g.players[0].battle.push(inst(1, &["T-SRC5"], false)); // Lv.5 [SGDL] source
        g.players[0].hand = vec!["EX6-073".into()];
        g.players[0].deck = vec!["T-OPP".into(); 3]; // §8-1-3 digivolve draw
        let mut e = Engine::new(g, &reg);
        // The [When Digivolving] box finds no [SGDL] in the trash → it asks nothing at all.
        act_scripted_with_placement_order(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[],
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("EX6-073")),
            "Ogudomon entered via the Lv.5 [SGDL] special digivolve"
        );
        assert_eq!(crate::memory_from(c, 0), 0, "cost 6 paid (6 − 6 = 0)");
    }

    /// Digivolve Ogudomon onto the Lv.5 [SGDL] (iid 1) with `trash` in the trash and one opponent
    /// Digimon (iid 10) out, running `script` through the `[When Digivolving]` box.
    fn digivolve_with_trash(trash: &[&str], script: &[Answer]) -> Game {
        let reg = reg();
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-SRC5"], false));
        g.players[0].hand = vec!["EX6-073".into()];
        g.players[0].deck = vec!["T-OPP".into(); 3];
        g.players[0].trash = trash
            .iter()
            .map(|c| c.to_string())
            .map(Into::into)
            .collect();
        g.players[1].battle.push(inst(10, &["T-OPP"], false));
        let mut e = Engine::new(g, &reg);
        act_scripted_with_placement_order(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            script,
        );
        e.committed().clone()
    }

    // effect[0] [When Digivolving]: placing 4 distinct [SGDL] from the trash arms the "if 4 or more
    // were placed" delete.
    #[test]
    fn place_four_triggers_delete() {
        let c = digivolve_with_trash(
            &["S-A", "S-B", "S-C", "S-D"],
            &[Answer::Indices(vec![0, 1, 2, 3]), Answer::Iids(vec![10])],
        );
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("オグドモン");
        assert_eq!(me.stack().len(), 6, "4 placed under the source + Ogudomon");
        assert_eq!(
            &me.stack()[4..],
            &["T-SRC5".to_string(), "EX6-073".to_string()],
            "they went in as BOTTOM digivolution cards"
        );
        assert!(c.players[0].trash.is_empty());
        assert!(
            c.players[1].battle.is_empty(),
            "the 4+ clause deleted the opponent Digimon"
        );
    }

    #[test]
    fn delete_prompt_opens_after_the_cards_are_placed() {
        let reg = reg();
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-SRC5"], false));
        g.players[0].hand = vec!["EX6-073".into()];
        g.players[0].deck = vec!["T-OPP".into(); 3];
        g.players[0].trash = vec!["S-A".into(), "S-B".into(), "S-C".into(), "S-D".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = crate::cards::common::act_with_placement_order(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
        );
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("decision");
            let label = d.prompt.label.clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } if label.as_ref() == Some(&PLACE_PICK) => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices(vec![0, 1, 2, 3]),
                    )
                }
                DecisionKind::ChooseDigimon { .. }
                    if label.as_ref() == Some(&DELETE_PICK_4PLUS) =>
                {
                    let me = e.game().players[0]
                        .battle
                        .iter()
                        .find(|i| i.iid == 1)
                        .expect("Ogudomon is still in battle");
                    assert_eq!(
                        me.stack().len(),
                        6,
                        "all four cards are already under Ogudomon"
                    );
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Iids(vec![10]),
                    )
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(false))
                }
                other => panic!("unexpected decision {other:?}"),
            };
        }
        assert!(guard < 20, "decision loop completed");
        assert_eq!(r, StepResult::Idle);
        assert!(e.committed().players[1].battle.is_empty());
    }

    // Placing only 3 leaves the "4 or more" clause unarmed — nothing is deleted and nothing asked.
    #[test]
    fn place_three_no_delete() {
        let c = digivolve_with_trash(
            &["S-A", "S-B", "S-C", "S-D"],
            &[Answer::Indices(vec![0, 1, 2])],
        );
        assert_eq!(
            c.players[1].battle.len(),
            1,
            "3 placed → no delete (Q3825 counts a single activation)"
        );
        assert_eq!(c.players[0].trash.len(), 1, "one candidate was left behind");
    }

    // "with different names": four copies of one name collapse to a single candidate, so the pick
    // cannot be used to place the same name twice.
    #[test]
    fn same_name_trash_dedups_to_one_candidate() {
        let reg = reg();
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-SRC5"], false));
        g.players[0].hand = vec!["EX6-073".into()];
        g.players[0].deck = vec!["T-OPP".into(); 3];
        g.players[0].trash = vec!["S-A".into(), "S-A".into(), "S-A".into(), "S-B".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"], false));
        let mut e = Engine::new(g, &reg);
        let mut offered: Vec<CardId> = Vec::new();
        act_scripted_with(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Indices(vec![0, 1])],
            |d| {
                if let DecisionKind::ChooseCards { options, .. } = &d.kind {
                    offered = options.clone();
                }
            },
        );
        assert_eq!(
            offered,
            vec!["S-A".to_string(), "S-B".to_string()],
            "one representative per distinct name"
        );
    }

    // Q3824: 「ベルゼブモンACE」 and 「ベルゼブモン」 are the SAME name — §2-3-1-4 takes the ACE
    // off. The Japanese face prints it flush, so a strip of " ACE" with a space never fired and the
    // two counted as two names. Put the space back in `crate::base_name` → both are offered → red.
    #[test]
    fn an_ace_copy_and_its_base_are_one_name() {
        let reg = Registry::new(vec![
            &CARD,
            &SRC5,
            &OPP,
            &crate::cards::card_ex10_074::CARD,
            &crate::cards::card_bt19_071::CARD,
        ]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-SRC5"], false));
        g.players[0].hand = vec!["EX6-073".into()];
        g.players[0].deck = vec!["T-OPP".into(); 3];
        g.players[0].trash = vec!["EX10-074".into(), "BT19-071".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"], false));
        let mut e = Engine::new(g, &reg);
        let mut offered: Vec<CardId> = Vec::new();
        act_scripted_with(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Indices(vec![0])],
            |d| {
                if let DecisionKind::ChooseCards { options, .. } = &d.kind {
                    offered = options.clone();
                }
            },
        );
        assert_eq!(
            offered,
            vec!["EX10-074".to_string()],
            "one representative for 「ベルゼブモン」, ACE or not"
        );
    }

    /// Ogudomon (iid 1) with `under` as its digivolution cards attacks p1's suspended iid 20, with
    /// `extra_foes` more opponent Digimon out and 6 security cards behind them.
    fn attack_with_under(under: &[&str], extra_foes: usize, script: &[Answer]) -> Game {
        let reg = reg();
        let mut g = base();
        let mut stack: Vec<&str> = under.to_vec();
        stack.push("EX6-073");
        g.players[0].battle.push(inst(1, &stack, false));
        g.players[1].battle.push(inst(20, &["T-OPP"], true)); // the attack target
        for k in 0..extra_foes {
            g.players[1]
                .battle
                .push(inst(21 + k as crate::Iid, &["T-TAM"], false));
        }
        g.players[1].security = vec!["T-OPP".into(); 6];
        let mut e = Engine::new(g, &reg);
        act_scripted_with_placement_order(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(20),
            },
            script,
        );
        e.committed().clone()
    }

    // effect[1] [When Attacking]: returning 7 distinct-named [SGDL] digivolution cards wipes the
    // opponent's field, and each deletion knocks one card off the 7 security cards trashed.
    #[test]
    fn return_seven_deletes_and_offsets_security() {
        // 7 under-cards, 2 opponent Digimon + 1 Tamer = 3 deleted → 7 − 3 = 4 security trashed.
        let c = attack_with_under(
            &["S-A", "S-B", "S-C", "S-D", "S-E", "S-F", "S-G"],
            2,
            &[
                Answer::Number(2),
                Answer::Indices(vec![0, 1, 2, 3, 4, 5, 6]),
                Answer::Iids(vec![20, 21, 22]),
            ],
        );
        assert!(
            c.players[1].battle.is_empty(),
            "all three Digimon/Tamers were deleted"
        );
        assert_eq!(c.players[1].security.len(), 6 - 4);
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("オグドモン");
        assert_eq!(
            me.stack(),
            vec!["EX6-073".to_string()],
            "all 7 digivolution cards paid the cost"
        );
        assert_eq!(
            c.players[0].deck.len(),
            7,
            "they went to the bottom of their OWNER's deck"
        );
    }

    // With only one opponent target the offset is smaller, so more security is trashed.
    #[test]
    fn return_seven_partial_targets_offsets_security() {
        let c = attack_with_under(
            &["S-A", "S-B", "S-C", "S-D", "S-E", "S-F", "S-G"],
            0,
            &[
                Answer::Number(2),
                Answer::Indices(vec![0, 1, 2, 3, 4, 5, 6]),
                Answer::Iids(vec![20]),
            ],
        );
        assert!(c.players[1].battle.is_empty());
        assert_eq!(
            c.players[1].security.len(),
            0,
            "7 − 1 = 6 security trashed, and only 6 were there"
        );
    }

    // Q3827: one of the two chosen targets can't be deleted by effects — "for each card
    // this effect deleted" counts the RESOLVED deletion only, so the security trash is 7 − 1 = 6
    // (all 6 cards), not 7 − 2 = 5.
    #[test]
    fn a_prevented_deletion_does_not_reduce_the_security_trash() {
        static IMMUNE: CardDef = CardDef {
            number: "T-IMM",
            name: "Immunemon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            persistent: &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::This,
                turn: TurnScope::Always,
                apply: PersistentApply::DpAndKeyword(|_| {
                    vec![Modifier::Immune(Immunity::DeletionByEffects)]
                }),
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![
            &CARD, &S_A, &S_B, &S_C, &S_D, &S_E, &S_F, &S_G, &OPP, &IMMUNE,
        ]);
        let mut g = base();
        g.players[0].battle.push(inst(
            1,
            &["S-A", "S-B", "S-C", "S-D", "S-E", "S-F", "S-G", "EX6-073"],
            false,
        ));
        g.players[1].battle.push(inst(20, &["T-OPP"], true)); // the attack target, deletable
        g.players[1].battle.push(inst(21, &["T-IMM"], false)); // chosen, survives
        g.players[1].security = vec!["T-OPP".into(); 6];
        let mut e = Engine::new(g, &reg);
        act_scripted_with_placement_order(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(20),
            },
            &[
                Answer::Number(2),
                Answer::Indices(vec![0, 1, 2, 3, 4, 5, 6]),
                Answer::Iids(vec![20, 21]),
            ],
        );
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 21),
            "the immune target was chosen but not deleted"
        );
        assert!(!c.players[1].battle.iter().any(|i| i.iid == 20));
        assert_eq!(
            c.players[1].security.len(),
            0,
            "7 − 1 actual deletion = 6 security trashed (Q3827), not 7 − 2 = 5"
        );
    }

    // Q3826 all-or-nothing: 6 distinct-named [SGDL] cannot pay a "return 7" cost, so the box never
    // offers itself and the attack is an ordinary battle.
    #[test]
    fn no_return_below_seven_distinct() {
        let c = attack_with_under(
            &["S-A", "S-B", "S-C", "S-D", "S-E", "S-F"],
            0,
            &[Answer::Number(2)],
        );
        assert_eq!(c.players[1].security.len(), 6, "no security was trashed");
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("オグドモン");
        assert_eq!(me.stack().len(), 7, "nothing was returned");
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 20),
            "iid 20 lost the ordinary battle (16000 vs 4000)"
        );
    }
}
