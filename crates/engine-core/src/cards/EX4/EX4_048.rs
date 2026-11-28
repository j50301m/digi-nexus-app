//! EX4-048 Gaiomon（ガイオウモン） — Black/Red Digimon, Lv.6, DP 12000, play cost 12, Mega, [Dragonkin]/[X Antibody],
//! Virus.
//! Digivolve: Black/Red Lv.5: Cost 4 (§4-24 dual-colour = two single-colour OR lines).
//! Effect: This card/Digimon is also treated as having [Greymon] in its name.
//!         [When Digivolving] Delete 1 of your opponent's Digimon with a play cost of 13 or more. If
//!         no Digimon was deleted by this effect, trash the top card of your opponent's security stack.
//!         [End of Your Turn] If you have a Tamer in play, this Digimon may digivolve into 1 card with
//!         [Gaiomon] in its name and a play cost of 13 or more in your hand, ignoring its digivolution
//!         requirements and without paying the cost.
//! Inherited: (none)
//! Security: (none)
//! Q&A: Q3492 — the "also treated as having [Greymon]" is a (Rule) name: it matches text specifying
//!      "[Greymon] in its name" (a CONTAINS reference), but NOT text specifying the bare name
//!      "[Greymon]" (an EXACT reference).
//!
//! References: Q1814, §2-3-4-4.

use crate::card_query::catalog::ex4_048 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex4_048::DELETE_PICK;
use crate::decision::prompt::catalog::ex4_048::DIGIVOLVE_GATE;
use crate::decision::prompt::catalog::ex4_048::DIGIVOLVE_TARGET;

fn is_tamer(d: &FieldCard<'_>) -> bool {
    d.is_tamer()
}

fn gaiomon_cost_ge13(d: &impl CardFacts) -> bool {
    d.is_digimon_card() && d.matches_name(&query::NAME_CONTAINS_1) && d.is_play_cost_at_least(13)
}

/// `[When Digivolving]`: delete 1 opponent Digimon with play cost ≥13; if this effect did not
/// ACTUALLY delete (no candidate, or the chosen one survived), trash the opponent's security top.
fn when_digivolving(ctx: &Ctx) -> RunResult {
    let opp = 1 - ctx.controller;
    let cands = ctx.all_digimons(Filter::opponent_digimon().min_play_cost(13));
    let target = if cands.is_empty() {
        None
    } else {
        ctx.pick_from_iids_prompt(cands, 1, 1, &DELETE_PICK)?
            .first()
            .cloned()
    };
    delete_or_else(ctx, target, move |_ctx| {
        // "If no Digimon was deleted by this effect, trash the top card of your opponent's
        // security stack."
        Ok(Outcome::Sequence(vec![Op::TrashSecurityTop {
            player: opp,
            n: 1,
        }]))
    })
}

fn end_of_your_turn(ctx: &ActivationCtx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [End of YOUR Turn]
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !controls_field_card(ctx.game, ctx.registry, ctx.controller, is_tamer) {
        return Ok(Outcome::Nothing); // "If you have a Tamer in play"
    }
    let hand_cands: Vec<usize> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry
                .get(c)
                .is_some_and(|card| (gaiomon_cost_ge13)(&card))
        })
        .map(|(i, _)| i)
        .collect();
    if hand_cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&DIGIVOLVE_GATE, |ctx| {
        let opts: Vec<CardId> = hand_cands
            .iter()
            .filter_map(|&i| ctx.game.own_hand().get(i).cloned())
            .collect();
        let Some(&pos) = ctx
            .pick_from_cards_prompt(opts, 1, 1, &DIGIVOLVE_TARGET)?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some(&hand_index) = hand_cands.get(pos) else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
            controller: ctx.controller,
            target: me,
            hand_index,
            payment: Payment::WithoutPaying,
            requirements: crate::effect_evolution::catalog::ex4_048::IGNORE_ALL.mode(),
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "EX4-048",
    name: "ガイオウモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Red],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::DRAGONKIN, crate::TypeTrait::X_ANTIBODY],
    also_having: &["グレイモン"],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] Delete 1 of your opponent's Digimon with a play cost of 13 or more. If no Digimon was deleted by this effect, trash the top card of your opponent's security stack.",
                "【進化時】登場コスト13以上の相手のデジモン1体を消滅させる。この効果で消滅しなかったなら、相手のセキュリティを上から1枚破棄する。",
                "【進化時】消滅對方1隻登場消耗值13以上的數碼寶貝。若以此效果沒有消滅數碼寶貝，從對方安全區最上面廢除1張卡片。",
                "【进化时】消灭对方1只登场费用为13或更高的数码宝贝。若通过此效果没有消灭对方的数码宝贝，则丢弃对方安防区最上方的1张卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Your Turn]",
                "【自分のターン終了時】",
                "【我方回合結束時】",
                "【我方的回合结束时】",
            )),
            text: PromptText::new(
                "[End of Your Turn] If you have a Tamer in play, this Digimon may digivolve into 1 card with [Gaiomon] in its name and a play cost of 13 or more in your hand, ignoring its digivolution requirements and without paying the cost.",
                "【自分のターン終了時】自分のテイマーがいるなら、このデジモンを手札の名称に「ガイオウモン」を含む登場コスト13以上のカード1枚に進化条件を無視してコストを支払わずに進化できる。",
                "【我方回合結束時】若場上存在我方馴獸師，此數碼寶貝可無視進化條件，不需耗費消耗值即可進化成手牌中1張名稱包含「凱王獸」登場消耗值13以上的卡片。",
                "【我方的回合结束时】若我方的场上存在驯兽师，则可以无视进化条件且不支付费用，将此数码宝贝进化成手牌中1张名称中包含“凯王兽”且登场费用为13或更高的数码宝贝。",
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
                run: |ctx| when_digivolving(ctx),
            },
        ),
        Effect::new(
            When::EndOfTurn,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| end_of_your_turn(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC5: CardDef = CardDef {
        number: "T-SRC5",
        name: "Src5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // A big opponent Digimon (play cost 13).
    static BIGOPP: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(7),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(13),
        ..CardDef::EMPTY
    };
    static SMALLOPP: CardDef = CardDef {
        number: "T-SML",
        name: "Smallmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-TAM",
        name: "Tamermon",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A [Gaiomon]-name cost-13 hand target with a line accepting Gaiomon (irrelevant: reqs ignored).
    static GAIO13: CardDef = CardDef {
        number: "T-GAIO13",
        name: "ガイオウモンX",
        card_type: CardType::Digimon,
        colors: &[Color::Black, Color::Red],
        level: CardNumber::new(7),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(13),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // The (Rule) name: Gaiomon is treated as having [Greymon] in its name.
    #[test]
    fn treated_as_greymon_name() {
        let reg = Registry::new(vec![&CARD, &SRC5]);
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, &["T-SRC5", "EX4-048"]));
        assert!(
            ctx_name_contains(&g, &reg, 1, "グレイモン"),
            "matches [Greymon] in name"
        );
        // §2-3-4-4 / Q3492: contains-only — never a card WITH THE NAME [Greymon].
        assert!(
            CARD.also_having.contains(&"グレイモン") && !crate::test_name_is(&CARD, "グレイモン")
        );
        assert!(
            ctx_name_contains(&g, &reg, 1, "ガイオウモン"),
            "still matches its own name"
        );
    }

    fn ctx_name_contains(g: &Game, reg: &Registry, iid: crate::Iid, needle: &str) -> bool {
        crate::name_matches_contains(g, reg, iid, needle)
    }

    // [When Digivolving]: delete the opponent's cost-13 Digimon.
    #[test]
    fn digivolving_deletes_cost13_opponent() {
        let reg = Registry::new(vec![&CARD, &SRC5, &BIGOPP, &SMALLOPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-SRC5"]));
        g.players[0].hand = vec!["EX4-048".into()];
        g.players[0].deck = vec!["T-SRC5".into()]; // §8-1-3 draw
        g.players[1].battle.push(inst(10, &["T-BIG"])); // cost 13 → deletable
        g.players[1].battle.push(inst(11, &["T-SML"])); // cost 4 → not eligible
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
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
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "cost-13 Digimon deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "cost-4 Digimon survives"
        );
    }

    // [When Digivolving] with no cost-13 target: trash the opponent's security top.
    #[test]
    fn digivolving_no_target_trashes_security() {
        let reg = Registry::new(vec![&CARD, &SRC5, &SMALLOPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-SRC5"]));
        g.players[0].hand = vec!["EX4-048".into()];
        g.players[0].deck = vec!["T-SRC5".into()];
        g.players[1].battle.push(inst(11, &["T-SML"])); // only a cost-4 Digimon
        g.players[1].security = vec![SecCard::down(("T-SML".to_string()).into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            e.committed().players[1].security.len(),
            0,
            "security top trashed (no delete target)"
        );
    }

    // (Q1814's family): the only cost-13 opponent Digimon can't be deleted by effects —
    // the pick is still mandatory, the deletion is prevented, and "no Digimon was deleted by this
    // effect" is read from the applied report ⇒ the security top is trashed.
    #[test]
    fn digivolving_trashes_security_when_the_only_target_is_deletion_immune() {
        static IMMUNE_BIG: CardDef = CardDef {
            number: "T-IMMBIG",
            name: "Immunebigmon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(7),
            dp: CardNumber::new(15000),
            play_cost: CardNumber::new(13),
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
        let reg = Registry::new(vec![&CARD, &SRC5, &IMMUNE_BIG, &SMALLOPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-SRC5"]));
        g.players[0].hand = vec!["EX4-048".into()];
        g.players[0].deck = vec!["T-SRC5".into()]; // §8-1-3 draw
        g.players[1].battle.push(inst(10, &["T-IMMBIG"])); // cost 13 → eligible, but immune
        g.players[1].battle.push(inst(11, &["T-SML"])); // cost 4 → never a target
        g.players[1].security = vec![SecCard::down(("T-SML".to_string()).into())];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Iids(vec![10])], // the mandatory delete pick — the immune cost-13
        );
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "the immune target survives"
        );
        assert_eq!(
            c.players[1].security.len(),
            0,
            "chosen but not deleted ⇒ the security top was trashed"
        );
    }

    // [End of Your Turn]: with a Tamer in play + a [Gaiomon] cost-13 in hand, digivolve into it free.
    #[test]
    fn end_of_turn_digivolves_into_gaiomon_free() {
        let reg = Registry::new(vec![&CARD, &SRC5, &TAMER, &GAIO13]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 3;
        g.next_iid = 40;
        // Gaiomon on the field (over a Lv.5 source), a Tamer in play, a Gaiomon cost-13 in hand.
        g.players[0].battle.push(inst(1, &["T-SRC5", "EX4-048"]));
        g.players[0].battle.push(inst(2, &["T-TAM"]));
        g.players[0].hand = vec!["T-GAIO13".into()];
        g.players[0].deck = vec!["T-SRC5".into()]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.iid == 1 && i.stack_top().map(String::as_str) == Some("T-GAIO13")),
            "Gaiomon digivolved into the cost-13 [Gaiomon] for free"
        );
    }
}
