//! BT8-068 BanchoMamemon（バンチョーマメモン） — Black Digimon, Lv.6, DP 11000, play cost 11, Mega, [Mutant/Boss], Data.
//! Digivolve: Lv.5: Cost 3.
//! Effect: [When Digivolving] You may reveal the top 3 cards of your deck. For each of your opponent's
//!         Digimon, you may play 1 Digimon card with [Mamemon] in its name and a memory cost of 10 or
//!         less among the revealed cards without paying its memory cost. Trash the remaining cards.
//!         [All Turns] While you have another Digimon with [Mamemon] in its name in play, this Digimon
//!         gains ＜Security Attack +1＞. (This Digimon checks 1 additional security card.)
//! Inherited: (none)
//! Security: (none)
//!
//! Q&A references: Q1749, Q1750.

use crate::card_query::catalog::bt8_068 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt8_068::PLAY_PICK;
use crate::decision::prompt::catalog::bt8_068::REVEAL_GATE;

/// A revealed card qualifies for the free play: a Digimon with [Mamemon] in its name (alias-aware)
/// and a PRINTED play cost of 10 or less (Q1750: "memory cost" = play cost).
fn playable_mamemon(d: &impl CardFacts) -> bool {
    d.is_digimon_card()
        && d.matches_name(&query::NAME_CONTAINS_MAMEMON)
        && d.is_play_cost_at_most(10)
}

fn when_digivolving(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    // "You may reveal the top 3 cards of your deck." (Q1749: a top-level optional, independent of the
    // opponent's board.) Skip if the deck is empty (nothing to reveal).
    if ctx.game.deck_len(p) == 0 {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&REVEAL_GATE, |_ctx| {
        Ok(Outcome::reveal(
            p,
            3,
            RevealRemainder::Trash,
            move |ctx, batch| {
                let reveal = ctx.revealed(&batch);
                // offset 0 = the very top = the last `Vec` element; `o < look <= len` so the index is safe.
                let cand_offsets = revealed_offsets_where(&reveal, playable_mamemon);
                // "for EACH of your opponent's Digimon, you may play 1 …" — the cap N = opponent's Digimon count.
                let opp = 1 - p;
                let opp_digimon = ctx
                    .game
                    .battle(opp)
                    .filter(|inst| {
                        top_card_def(ctx.game, ctx.registry, inst.iid())
                            .is_some_and(|d| d.is_digimon())
                    })
                    .count();
                let cap = cand_offsets.len().min(opp_digimon);

                let play_offsets: Vec<DeckOffset> = if cap == 0 {
                    Vec::new() // 0 opponent Digimon, or no playable candidate → reveal 3, play none, trash rest
                } else {
                    // "up to N" mass pick (Q1749 "you may" — the empty set is legal): labeled, NOT gated.
                    ctx.for_play(
                        ctx.controller,
                        CardZone::Deck,
                        pick_cards_from_revealed_where(
                            ctx,
                            &reveal,
                            playable_mamemon,
                            0,
                            cap as u8,
                            &PLAY_PICK,
                        ),
                    )?
                };
                // Trash the remaining (unplayed) revealed cards (`rest_to_trash`).
                Ok(Outcome::Sequence(vec![
                    Op::Simultaneous(Simultaneous::PlayWithoutPaying {
                        sources: play_offsets
                            .into_iter()
                            .map(|offset| PlaySource::Revealed {
                                batch: batch.clone(),
                                offset,
                            })
                            .collect(),
                        trigger_on_play: true,
                        enters_suspended: false,
                        then_grant: None,
                    }),
                    Op::RouteRevealed {
                        batch,
                        routes: vec![],
                        rest: RevealRemainder::Trash,
                    },
                ]))
            },
        ))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// box2: "[All Turns] While you have ANOTHER Digimon with [Mamemon] in its name in play, this Digimon
/// gains ＜Security Attack +1＞." A `Scope::This` self-grant — reads the controller's board for any
/// field Digimon OTHER than this carrier whose name (alias-aware) contains "Mamemon".
fn security_attack_while_other_mamemon_condition(pctx: &PersistentCtx) -> bool {
    pctx.game.battle(pctx.controller).any(|inst| {
        Some(inst.iid()) != pctx.self_iid.clone()
            && top_card_def(pctx.game, pctx.registry, inst.iid())
                .is_some_and(|d| d.is_digimon() && d.matches_name(&query::NAME_CONTAINS_MAMEMON))
    })
}

pub static CARD: CardDef = CardDef {
    number: "BT8-068",
    name: "バンチョーマメモン",
    card_type: CardType::Digimon,
    form: Form::Mega,
    colors: &[Color::Black],
    attribute: Attribute::Data,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(5),
        cost: 3,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::MUTANT, crate::TypeTrait::BOSS],
    effect_texts: &[EffectText {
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
            "[When Digivolving] You may reveal the top 3 cards of your deck. For each of your opponent's Digimon, you may play 1 Digimon card with [Mamemon] in its name and a memory cost of 10 or less among the revealed cards without paying its memory cost. Trash the remaining cards.",
            "【進化時】デッキの上から3枚オープンできる。相手のデジモン1体ごとに、その中の名称に「マメモン」を含むコスト10以下のデジモンカード1枚をコストを支払わずに登場できる。残ったカードは破棄する。",
            "【進化時】可以從我方卡組最上面翻開3張卡片。對方每有1隻數碼寶貝，其中1張名稱包含「豆豆獸」消耗值10以下的數碼寶貝卡不需耗費消耗值即可登場。廢除其餘卡片。",
            "【进化时】可以翻开我方卡组最上方的3张卡牌。对方的场上每存在1只数码宝贝，可以不支付费用登场其中1张名称中包含“豆豆兽”且费用不高于10 的数码宝贝卡牌。丢弃剩余的卡牌。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_digivolving(ctx),
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: security_attack_while_other_mamemon_condition,
            grants: &[Modifier::Keyword(Property::SecurityAttack(1))],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BASE: CardDef = CardDef {
        number: "T-BASE",
        name: "Basemon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A [Mamemon]-name Lv.3 Digimon (play cost 3 ≤ 10) — a playable revealed candidate.
    static MAMEMON: CardDef = CardDef {
        number: "T-MAME",
        name: "T-マメモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A NON-Mamemon Digimon — never a candidate, always trashed.
    static OTHER: CardDef = CardDef {
        number: "T-OTH",
        name: "Othermon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A black Digimon for the opponent's board (the "for each opponent Digimon" cap source).
    static OPP_DGM: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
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
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 50;
        g
    }

    // box1: digivolve into BanchoMamemon with 1 opponent Digimon → reveal 3, play 1 [Mamemon] for
    // free, trash the other 2 revealed.
    #[test]
    fn reveal_three_play_one_mamemon_trash_rest() {
        let reg = Registry::new(vec![&CARD, &BASE, &MAMEMON, &OTHER, &OPP_DGM]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-BASE"])); // digivolve source
        g.players[0].hand = vec!["BT8-068".into()];
        // Deck (tail = top): the §8-1-3 digivolve draw pops the very top FIRST. Put a filler on top
        // for that draw, then the 3 revealed below it: [MAME(off0), OTHER(off1), OTHER(off2)].
        // deck order (index 0 = bottom): [OTHER, OTHER, MAME, FILLER_for_draw]
        g.players[0].deck = vec![
            "T-OTH".into(),
            "T-OTH".into(),
            "T-MAME".into(),
            "T-OTH".into(),
        ];
        g.players[1].battle.push(inst(10, &["T-OPP"])); // 1 opponent Digimon → cap 1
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
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // reveal yes
                DecisionKind::ChooseCards { options, .. } => {
                    // Only the single [Mamemon] is offered (the OTHERs aren't candidates).
                    assert_eq!(options, vec!["T-MAME".to_string()]);
                    e.answer_choice(Answer::Indices(vec![0])) // play it
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // The [Mamemon] entered play (the actor + 1 played = 2 of p0's Digimon).
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top() == Some(&"T-MAME".to_string())),
            "the revealed [Mamemon] was played"
        );
        // The 2 non-played revealed cards were trashed.
        assert_eq!(
            c.players[0].trash.iter().filter(|x| *x == "T-OTH").count(),
            2,
            "the 2 unplayed revealed cards were trashed"
        );
    }

    // box1 Q1749: with 0 opponent Digimon, you may still reveal 3 and trash all (play none).
    #[test]
    fn no_opponent_digimon_reveals_three_trashes_all() {
        let reg = Registry::new(vec![&CARD, &BASE, &MAMEMON]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-BASE"]));
        g.players[0].hand = vec!["BT8-068".into()];
        g.players[0].deck = vec![
            "T-MAME".into(),
            "T-MAME".into(),
            "T-MAME".into(),
            "T-MAME".into(),
        ];
        // p1 has NO Digimon → cap 0.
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
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // reveal yes
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // No [Mamemon] was played (cap 0); the actor is p0's only battle Digimon.
        assert_eq!(
            c.players[0].battle.len(),
            1,
            "nothing played (0 opponent Digimon)"
        );
        // All 3 revealed were trashed (the 4th deck card was the §8-1-3 draw).
        assert_eq!(
            c.players[0].trash.iter().filter(|x| *x == "T-MAME").count(),
            3,
            "all 3 revealed [Mamemon] were trashed when none could be played"
        );
    }

    // box2: with ANOTHER [Mamemon] in play, BanchoMamemon has ＜Security Attack +1＞; without, it does not.
    #[test]
    fn security_attack_only_with_another_mamemon() {
        let reg = Registry::new(vec![&CARD, &MAMEMON, &OTHER]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["BT8-068"])); // the carrier
        // No other [Mamemon] yet → no ＜Security Attack +1＞.
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::SecurityAttack(1)),
            "no other [Mamemon] → no ＜Security Attack +1＞"
        );
        // Add a non-Mamemon Digimon → still no grant.
        g.players[0].battle.push(inst(2, &["T-OTH"]));
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::SecurityAttack(1)),
            "a non-[Mamemon] does not enable the grant"
        );
        // Add another [Mamemon] → now the grant is live.
        g.players[0].battle.push(inst(3, &["T-MAME"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::SecurityAttack(1)),
            "another [Mamemon] in play grants ＜Security Attack +1＞"
        );
    }

    // box2 self-exclusion: a lone BanchoMamemon does NOT count itself as "another [Mamemon]".
    #[test]
    fn lone_banchomamemon_does_not_self_grant() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["BT8-068"]));
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::SecurityAttack(1)),
            "BanchoMamemon is not 'ANOTHER [Mamemon]' for itself"
        );
    }
}
