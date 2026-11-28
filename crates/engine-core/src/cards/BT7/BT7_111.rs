//! BT7-111 Lucemon: Chaos Mode（ルーチェモン：フォールダウンモード） — Purple Digimon, Lv.5, DP 12000, play cost 14, Ultimate,
//! [Demon Lord]/[Seven Great Demon Lords], Virus.
//! Digivolve: (none printed)
//! Effect: Your [Lucemon] can digivolve into this card in your hand for a memory cost of 7, ignoring
//!         this card's digivolution requirements.
//!         For every 10 cards in your trash, reduce the memory cost when playing this card from your
//!         hand by 3.
//!         [On Play][When Digivolving] Delete 1 of your opponent's Tamers or level 6 or lower Digimon.
//! Inherited: (none)
//! Security: (none)
//!
//! - effect[0]/effect[1] `[On Play]` + `[When Digivolving]` (Q1678): ONE body on TWO self-triggers
//!   (ST23-03 idiom) — delete 1 opponent Tamer OR Digimon level ≤6. The "Tamer or Digimon" union has
//!   no single `Filter`, so the candidate set is built directly (opp Tamers ∪ opp Digimon ≤Lv6). No
//!   candidate ⇒ no-op.
//!
//! References: Q1679.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt7_111::DELETE_PICK;

/// A: "for every 10 cards in your trash, reduce the play-from-hand cost by 3" (−3 per full 10).
fn trash_play_cost_reduction(c: &PersistentCtx) -> i32 {
    let trash = c.game.trash_len(c.controller);
    3 * (trash / 10) as i32
}

/// The union "opponent's Tamers OR opponent's Digimon level ≤6" — no single `Filter` covers it.
fn delete_targets(ctx: &Ctx) -> Vec<Iid> {
    let opp = 1 - ctx.controller;
    {
        ctx.game
            .battle(opp)
            .filter(|inst| {
                top_card_def(ctx.game, ctx.registry, inst.iid())
                    .is_some_and(|d| d.is_tamer() || (d.is_digimon() && d.is_level_at_most(6)))
            })
            .map(|inst| inst.iid())
            .collect()
    }
}

fn delete_tamer_or_digimon_le6(ctx: &Ctx) -> RunResult {
    let cands = delete_targets(ctx);
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(victim) = ctx
        .pick_from_iids_prompt(cands, 1, 1, &DELETE_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Delete { iid: victim }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT7-111",
    name: "ルーチェモン：フォールダウンモード",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(14),
    traits: &[
        crate::TypeTrait::DEMON_LORD,
        crate::TypeTrait::SEVEN_GREAT_DEMON_LORDS,
    ],
    conditional_digivolve_from: &[ConditionalDigivolveFrom {
        kind: DigivolveLineKind::EffectBox,
        from_name: Some("ルーチェモン"), // bare "[Lucemon]" — name-exact (alias-aware)
        from_name_contains: None,
        from_pred: None,
        cost: 7,
        condition: |_| true, // unconditional
    }],
    play_cost_mods: &[PlayCostMod {
        reduction: trash_play_cost_reduction,
    }],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0, 1],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play][When Digivolving]",
            "【登場時】【進化時】",
            "【登場時】【進化時】",
            "【登场时】【进化时】",
        )),
        text: PromptText::new(
            "[On Play][When Digivolving] Delete 1 of your opponent's Tamers or level 6 or lower Digimon.",
            "【登場時】【進化時】Lv.6以下の相手のデジモン1体か相手のテイマー1体を消滅させる。",
            "【登場時】【進化時】消滅對方1隻Lv.6以下的數碼寶貝或對方1隻馴獸師。",
            "【登场时】【进化时】消灭对方1只等级不高于Lv.6的数码宝贝或1张驯兽师。",
        ),
    }],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| delete_tamer_or_digimon_le6(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| delete_tamer_or_digimon_le6(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A name-exact "Lucemon" (Lv.4) — the conditional digivolve SOURCE (its printed line can't reach
    // this card; the only path is the N6 conditional line).
    static LUCEMON4: CardDef = CardDef {
        number: "T-LUC4",
        name: "ルーチェモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP_TAMER: CardDef = CardDef {
        number: "T-OTM",
        name: "Opptamermon",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP6: CardDef = CardDef {
        number: "T-O6",
        name: "Oppsixmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static OPP7: CardDef = CardDef {
        number: "T-O7",
        name: "Oppsevenmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(7),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(15),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // N6: a [Lucemon] digivolves into Chaos Mode for cost 7 (ignoring the missing printed line);
    // [When Digivolving] deletes an opponent Tamer (a member of the "Tamer or Digimon ≤6" union).
    #[test]
    fn lucemon_digivolves_for_seven_then_deletes() {
        let reg = Registry::new(vec![&CARD, &LUCEMON4, &OPP_TAMER, &OPP7, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-LUC4"])); // the Lucemon source
        g.players[0].hand = vec!["BT7-111".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2]; // §8-1-3 draw
        g.players[0].trash = vec![]; // empty trash → no play-cost reduction relevance to digivolve
        g.players[1].battle.push(inst(10, &["T-OTM"])); // an opponent Tamer (deletable)
        g.players[1].battle.push(inst(11, &["T-O7"])); // a Lv.7 Digimon (NOT a target)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&10) && !options.contains(&11),
                        "Tamer targetable, Lv.7 not"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 10 - 7, "the conditional cost-7 line was paid");
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .map(|i| i.stack_top().map(String::as_str)),
            Some(Some("BT7-111")),
            "Lucemon digivolved into Chaos Mode"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "[When Digivolving] deleted the Tamer"
        );
    }

    // play_cost_mods: −3 per 10 trash. With 20 cards in trash, hard-playing from hand costs 14 − 6 = 8.
    #[test]
    fn play_from_hand_reduced_by_three_per_ten_trash() {
        let reg = Registry::new(vec![&CARD, &OPP6, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 14; // enough to pay the reduced cost
        g.next_iid = 20;
        g.players[0].hand = vec!["BT7-111".into()];
        g.players[0].trash = vec!["T-FILL".into(); 20]; // 20 → reduction 6
        g.players[0].deck = vec!["T-FILL".into(); 2];
        g.players[1].battle.push(inst(10, &["T-O6"])); // a ≤6 target for the [On Play] delete
        let start = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            start - crate::memory_from(c, 0),
            14 - 6,
            "play cost reduced by 3 per 10 trash (−6)"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "[On Play] deleted the ≤6 Digimon"
        );
    }

    // [On Play] (Q1678 both timings): a hard play with a small trash (no reduction) still fires the
    // delete; it can hit an opponent Digimon level ≤6.
    #[test]
    fn on_play_deletes_digimon_le6() {
        let reg = Registry::new(vec![&CARD, &OPP6, &OPP7, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 14;
        g.next_iid = 20;
        g.players[0].hand = vec!["BT7-111".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        g.players[1].battle.push(inst(10, &["T-O6"])); // Lv.6 — deletable
        g.players[1].battle.push(inst(11, &["T-O7"])); // Lv.7 — not
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(options.contains(&10) && !options.contains(&11));
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "Lv.6 deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "Lv.7 survives"
        );
    }
}
