//! EX5-015 Gabumon (X Antibody)（ガブモンX抗体） — Digimon / Blue·Purple / Lv.3 / DP 2000 / play 3 / Rookie / Data /
//!   [Beast]·[X-Antibody].
//! Digivolve: Blue·Purple Lv.2: Cost 1 (§4-24 dump row `["blue","purple"]` = TWO single-colour OR
//!   lines). [Special Digivolution Condition] [Digivolve] [Tsunomon]/[Gabumon]: Cost 0.
//! [Effect]
//!   [On Play] [When Digivolving] Reveal the top 4 cards of your deck. Add 2 cards with [Garurumon]
//!     or [X Antibody] in their names among them to the hand. Place the rest at the bottom of the
//!     deck. If you added cards, trash 1 card in your hand.
//! [Inherited]
//!   [All Turns] [Once Per Turn] When this Digimon with [Garurumon] or [Omnimon] in its name would be
//!     deleted in battle, by returning 2 non-Digi-Egg cards from your trash to the bottom of the
//!     deck, prevent that deletion.
//! [Security] (none)
//! (no official Q&A rows for this card)
//!
//! - the printed "Blue·Purple Lv.2 cost 1" = §4-24 OR → two single-colour lines.
//!
//! References: §15-7, §2-3-1-2.

use crate::card_query::catalog::ex5_015 as query;
use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::ex5_015::GROUP_GARURUMON_XAB;

use crate::decision::prompt::catalog::ex5_015::ADD_PROMPT;
use crate::decision::prompt::catalog::ex5_015::PREVENT_GATE;
use crate::decision::prompt::catalog::ex5_015::RETURN_PICK;
use crate::decision::prompt::catalog::ex5_015::TRASH_PICK;

/// "[Garurumon] or [X Antibody] in its NAME" (the X-Antibody cards print "(X Antibody)" in-name).
fn garurumon_or_xab_name(d: &impl CardFacts) -> bool {
    d.matches_name(&query::PRINTED_1) || d.matches_name(&query::NAME_CONTAINS_X_ANTIBODY)
}

/// `[On Play]`/`[When Digivolving]`: reveal top 4, add up to 2 [Garurumon]/[X Antibody]-named cards,
/// rest to the deck bottom; if any were added, trash 1 card from the post-reveal hand.
fn reveal_add_two_then_trash(ctx: &Ctx) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        4,
        RevealRemainder::DeckBottom,
        route_reveal,
    ))
}

fn route_reveal(ctx: &Ctx, batch: RevealBatch) -> RunResult {
    let reveal = ctx.revealed(&batch.clone());
    let eligible: Vec<DeckOffset> = revealed_offsets_where(&reveal, garurumon_or_xab_name);
    // "add 2 … among them" → add as many as possible up to 2 (forced): min == max.
    let n = eligible.len().min(2) as u8;
    let mut to_hand_offsets = if n == 0 {
        Vec::new()
    } else {
        ctx.pick_grouped_from_revealed_prompt(
            &reveal,
            vec![RevealGroup {
                label: GroupLabel::Text(GROUP_GARURUMON_XAB.clone()),
                eligible,
                min: n,
                max: n,
            }],
            &ADD_PROMPT,
        )?
    };
    to_hand_offsets.sort_unstable();
    if to_hand_offsets.is_empty() {
        return Ok(Outcome::Sequence(vec![Op::ReturnRevealed {
            batch,
            to_top_offsets: vec![],
        }]));
    }
    let ops = vec![
        Op::AddRevealedToHand {
            batch: batch.clone(),
            offsets: to_hand_offsets,
        },
        Op::ReturnRevealed {
            batch,
            to_top_offsets: vec![],
        },
    ];
    Ok(Outcome::then_sequence(ops, |ctx, applied| {
        if applied.count(0) == 0 {
            return Ok(Outcome::Nothing);
        }
        let picked = ctx.pick_from_cards_prompt(ctx.game.own_hand().to_vec(), 1, 1, &TRASH_PICK)?;
        Ok(picked.first().map_or(Outcome::Nothing, |&idx| {
            Outcome::Sequence(vec![Op::TrashFromHand {
                player: ctx.controller,
                indices: vec![idx],
            }])
        }))
    }))
}

/// Inherited `[All Turns][OPT]` `When::WouldBeDeleted`: a [Garurumon]/[Omnimon]-named carrier
/// prevents a BATTLE deletion by returning 2 non-Digi-Egg trash cards to the deck bottom.
static INHERITED_BATTLE_DEATH_PREVENT_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Event::WouldBeDeleted { iid, cause } = ctx.event.clone() else {
            return false;
        };
        if cause != Cause::Battle {
            return false; // "would be deleted IN BATTLE"
        }
        let Some(host) = ctx.self_iid.clone() else {
            return false;
        };
        if iid != host {
            return false; // subject-keyed guard
        }
        let name_ok = top_card_def(ctx.game, ctx.registry, host).is_some_and(|d| {
            d.matches_name(&query::PRINTED_1) || d.matches_name(&query::NAME_CONTAINS_OMNIMON)
        });
        if !name_ok {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PREVENT_GATE),
        payment: CostPlan::One(CostPart::ReturnTrashToDeck {
            opponent: false,
            accept: |d| d.printed_card_type() != CardType::DigiEgg,
            count: CostCardCount::Exact(2),
            position: CostPlacementPosition::Bottom,
            prompt: &RETURN_PICK,
            auto_all: false,
        }),
        benefit: &EffectStage::Replace(|_, _| Replace::PreventLeave),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "EX5-015",
    name: "ガブモンX抗体",
    card_type: CardType::Digimon,
    colors: &[Color::Blue, Color::Purple],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        // Printed "Blue·Purple Lv.2 cost 1" = §4-24 OR → two single-colour lines.
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Tsunomon]/[Gabumon]: Cost 0 (bare-bracket names).
        DigivolveReq {
            cost: 0,
            name_exact: Some("ツノモン"),
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            cost: 0,
            name_exact: Some("ガブモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::BEAST, crate::TypeTrait::X_ANTIBODY],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play][When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play][When Digivolving] Reveal the top 4 cards of your deck. Add 2 cards with [Garurumon] or [X Antibody] in their names among them to the hand. Place the rest at the bottom of the deck. If you added cards, trash 1 card in your hand.",
                "【登場時】【進化時】自分のデッキの上から4枚オープンする。その中の名称に「ガルルモン」/「X抗体」を含むカード2枚を手札に加える。残りはデッキの下に戻す。加えたなら、自分の手札を1枚破棄する。",
                "【登場時】【進化時】從我方卡組最上面翻開4張卡片。將其中2張名稱包含「加魯魯獸」/「X抗體」的卡片加入手牌。其餘卡片放回卡組下面。若有加入手牌，廢除我方手牌1張。",
                "【登场时】【进化时】翻开我方卡组最上方的4张卡牌。将其中2张名称中包含“加鲁鲁兽”/“X抗体”的卡牌加入手牌。剩余的卡牌放回到卡组最下方。若加入了手牌，则丢弃我方的1张手牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns][Once Per Turn]",
                "【お互いのターン】［ターンに1回］",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns][Once Per Turn] When this Digimon with [Garurumon] or [Omnimon] in its name would be deleted in battle, by returning 2 non-Digi-Egg cards from your trash to the bottom of the deck, prevent that deletion.",
                "【お互いのターン】［ターンに1回］名称に「ガルルモン」/「オメガモン」を含むこのデジモンがバトルで消滅するとき、自分のトラッシュのデジタマカード以外のカード2枚をデッキの下に戻すことで、消滅しない。",
                "【雙方回合】［每回合1次］名稱包含「加魯魯獸」/「奧米加獸」的此數碼寶貝在對戰中即將消滅時，將我方廢卡區中2張數碼蛋卡以外的卡片放回卡組下面，即不會消滅。",
                "【双方的回合】[每回合1次]当名称中包含“加鲁鲁兽”/“奥米加兽”的此数码宝贝在战斗中将要被消灭时，可将我方废弃区中除数码蛋卡牌以外的2张卡牌放回到卡组最下方，并使此数码宝贝不会被消灭。",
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
                run: |ctx| reveal_add_two_then_trash(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| reveal_add_two_then_trash(ctx),
            },
        ),
        Effect::staged(
            When::WouldBeDeleted,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                stages: &INHERITED_BATTLE_DEATH_PREVENT_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static GARURU: CardDef = CardDef {
        number: "T-GARU",
        name: "ガルルモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::BEAST],
        ..CardDef::EMPTY
    };
    static XAB: CardDef = CardDef {
        number: "T-XAB",
        name: "ワーガルルモンX抗体",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        traits: &[crate::TypeTrait::BEASTKIN, crate::TypeTrait::X_ANTIBODY],
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A carrier NAMED Garurumon-something (inherited name gate passes).
    static GARURU_TOP: CardDef = CardDef {
        number: "T-GTOP",
        name: "メタルガルルモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static BIG: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(7),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(15),
        ..CardDef::EMPTY
    };
    static EGG: CardDef = CardDef {
        number: "T-EGG",
        name: "Eggmon",
        card_type: CardType::DigiEgg,
        colors: &[Color::Blue],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    #[test]
    fn digivolve_lines() {
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "no dual-colour AND line"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("ツノモン") && r.cost == 0)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("ガブモン") && r.cost == 0)
        );
        assert!(
            CARD.traits
                .iter()
                .copied()
                .map(crate::TypeTrait::as_str)
                .collect::<Vec<_>>()
                .contains(&"X抗体")
        );
    }

    // A Lv.3 Digimon named [Gabumon] — the cost-0 special digivolve source (level 3 so it matches
    // ONLY the name_exact line, not the Blue/Purple Lv.2 lines).
    static GABU3: CardDef = CardDef {
        number: "T-GABU",
        name: "ガブモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    // [When Digivolving] (effect index 1): the same reveal-4 add-then-trash body off a real
    // [Gabumon] cost-0 digivolution.
    #[test]
    fn when_digivolving_adds_two_named_then_trashes_one() {
        let reg = Registry::new(vec![&CARD, &GARURU, &XAB, &FILL, &GABU3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 3;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-GABU"], false));
        g.players[0].hand = vec!["EX5-015".into()];
        // tail = top: the §8-1-3 digivolve draw takes the last filler, then the reveal sees
        // GARURU(o0), XAB(o1), FILL(o2), FILL(o3).
        g.players[0].deck = vec![
            "T-FILL".into(),
            "T-FILL".into(),
            "T-XAB".into(),
            "T-GARU".into(),
            "T-FILL".into(),
        ];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[
                Answer::Indices(vec![0, 1]), // add both named cards
                Answer::Indices(vec![0, 1]), // return the rest in top-first order
                Answer::Indices(vec![0]),    // trash from the resulting hand
            ],
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|x| x == "T-GARU" || x == "T-XAB"),
            "at least one named card is still in hand after the trash"
        );
        assert_eq!(
            c.players[0].trash.len(),
            1,
            "trashed exactly 1 card from the post-reveal hand"
        );
        assert_eq!(c.memory, 3, "the [Gabumon] special line cost 0");
    }

    #[test]
    fn no_named_reveal_returns_cards_without_trashing_hand() {
        let reg = Registry::new(vec![&CARD, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].hand = vec![CARD.number.into(), FILL.number.into()];
        g.players[0].deck = vec![FILL.number.into(); 4];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            act_with_reveal_order(&mut e, Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        assert_eq!(e.committed().players[0].hand, vec![FILL.number.to_string()]);
        assert!(e.committed().players[0].trash.is_empty());
        assert_eq!(e.committed().players[0].deck.len(), 4);
    }

    // [On Play]: reveal 4, add the 2 named cards, then trash 1 from the post-reveal hand.
    #[test]
    fn on_play_adds_two_named_then_trashes_one() {
        let reg = Registry::new(vec![&CARD, &GARURU, &XAB, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].hand = vec!["EX5-015".into()];
        // tail = top: revealed top 4 = GARURU(o0), XAB(o1), FILL(o2), FILL(o3).
        g.players[0].deck = vec![
            "T-FILL".into(),
            "T-FILL".into(),
            "T-XAB".into(),
            "T-GARU".into(),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseGrouped { groups, .. } => {
                    // add both eligible offsets (Garurumon + XAB).
                    let elig: Vec<usize> = groups
                        .first()
                        .map(|g| g.eligible.clone())
                        .unwrap_or_default();
                    e.answer_choice(Answer::Indices(elig))
                }
                // the mandatory "trash 1 card in your hand" — trash the first candidate.
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        // Both named cards were added; one card was then trashed (net +1 in hand).
        let added = c.players[0]
            .hand
            .iter()
            .filter(|x| *x == "T-GARU" || *x == "T-XAB")
            .count();
        assert!(
            added >= 1,
            "at least one named card is still in hand after the trash"
        );
        assert_eq!(
            c.players[0].trash.len(),
            1,
            "trashed exactly 1 card from the post-reveal hand"
        );
    }

    // No named card in the reveal → nothing added → NO trash (the "if you added cards" clause).
    #[test]
    fn no_named_reveal_adds_nothing_and_no_trash() {
        let reg = Registry::new(vec![&CARD, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].hand = vec!["EX5-015".into()];
        g.players[0].deck = vec!["T-FILL".into(); 4];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Indices(vec![]));
        }
        let c = e.committed();
        assert!(c.players[0].trash.is_empty(), "nothing added ⇒ no trash");
    }

    // Inherited [All Turns][OPT]: a [Garurumon]-named carrier prevents a battle deletion by returning
    // 2 non-Digi-Egg trash cards to the deck bottom. A Digi-Egg in the trash is NOT a valid cost card.
    #[test]
    fn inherited_prevents_battle_deletion_returning_two_non_eggs() {
        let reg = Registry::new(vec![&CARD, &GARURU_TOP, &BIG, &FILL, &EGG]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn — p1 attacks p0's MetalGarurumon
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = -3;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["EX5-015", "T-GTOP"], true)); // Gabumon(X) buried under Garurumon-named top
        // trash: 2 non-eggs + 1 egg — only the 2 non-eggs can pay.
        g.players[0].trash = vec!["T-FILL".into(), "T-FILL".into(), "T-EGG".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        g.players[1].battle.push(inst(10, &["T-BIG"], false)); // 15000 attacker
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Digimon(1),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { options, .. } => {
                    assert_eq!(
                        options.len(),
                        2,
                        "only the 2 non-Digi-Egg trash cards are candidates"
                    );
                    e.answer_choice(Answer::Indices(vec![0, 1]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "MetalGarurumon survived (prevent paid)"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-EGG"),
            "the Digi-Egg stayed in the trash"
        );
        assert_eq!(
            c.players[0].deck.iter().filter(|x| *x == "T-FILL").count(),
            3,
            "the 2 non-eggs were returned to the deck (bottom)"
        );
    }
}
