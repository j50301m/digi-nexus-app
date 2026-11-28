//! BT14-068 Brigadramon（ブリガードラモン） — Digimon / Black / Lv.6 / DP 12000 / play 12 / digivolve Black 4 from Lv.5
//! Traits: Cyborg / D-Brigade / DigiPolice · Form Mega · Attribute Virus
//! [Effect]
//!   [When Digivolving] Delete up to 7 play cost's total worth of your opponent's Digimon.
//!   [Opponent's Turn] All of your Digimon with the [D-Brigade] trait gain ＜Blocker＞.
//!   [End of Your Turn][Once Per Turn] Reveal the top 3 cards of your deck. You may play up to 7 play
//!     cost's total worth of cards with the [D-Brigade] or [DigiPolice] trait among them without paying
//!     the costs. Trash the rest.
//! [Inherited] (none)
//! [Security] (none)
//! Q&A: Q2441 — a revealed Tamer with the [D-Brigade]/[DigiPolice] trait CAN be played (the play
//!   accepts any card type with the trait, incl. Tamers).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt14_068::DELETE_PICK;
use crate::decision::prompt::catalog::bt14_068::PLAY_PICK;

const PLAY_COST_CAP: i32 = 7;

/// `[When Digivolving]`: delete up to 7 play-cost worth of opponent Digimon.
fn when_digivolving(ctx: &Ctx) -> RunResult {
    let picked = ctx.pick_sum_capped_play_cost_prompt(
        Filter::opponent_digimon(),
        PLAY_COST_CAP,
        &DELETE_PICK,
    )?;
    if picked.is_empty() {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(
        Simultaneous::Delete { targets: picked }.into_ops(),
    ))
}

/// "a [D-Brigade]-trait field Digimon" (the recipient predicate for the ＜Blocker＞ grant).
fn d_brigade_field_digimon(d: &FieldCard<'_>) -> bool {
    d.is_digimon() && crate::card_query::catalog::bt14_068::TRAIT_EXACT_1.matches(&d)
}

/// "a card with the [D-Brigade] or [DigiPolice] trait" (any card type, Q2441).
fn d_brigade_or_digipolice(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::bt14_068::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::bt14_068::TRAIT_EXACT_2.matches(&d)
}

/// `[End of Your Turn][Once Per Turn]`: reveal 3, may play a play-cost-≤7 subset of
/// [D-Brigade]/[DigiPolice] cards free, the rest → trash.
fn end_of_turn_play(ctx: &Ctx) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        3,
        RevealRemainder::Trash,
        play_revealed,
    ))
}

fn play_revealed(ctx: &Ctx, batch: RevealBatch) -> RunResult {
    let reveal = ctx.revealed(&batch.clone());
    let look = reveal.len();
    // "you may play up to 7 play-cost worth" — a top-level optional (gate first), then a 0..=N subset
    // whose PRINTED play-cost sum ≤ 7 is re-validated (the pick primitive enforces only COUNT, so an
    // over-cap answer re-raises the same pick under the replay model — BT8-106 idiom).
    let chosen_offsets: Vec<DeckOffset> = if !reveal.iter().any(d_brigade_or_digipolice) {
        Vec::new()
    } else {
        loop {
            let picked = ctx.for_play(
                ctx.controller,
                CardZone::Deck,
                pick_cards_from_revealed_where(
                    ctx,
                    &reveal,
                    // Ruling 57 (1): a card with NO play cost cannot be an ADDEND of a play-cost
                    // total (Q856 / the isomorphic Q2807 level sum) — not a candidate at all.
                    |r| d_brigade_or_digipolice(r) && r.play_cost().exists(),
                    0,
                    look as u8,
                    &PLAY_PICK,
                ),
            )?;
            // `Option`-summed: a cost-less member invalidates the subset instead of costing 0.
            let sum: CardNumber<i32> = picked
                .iter()
                .filter_map(|&o| revealed_at(&reveal, o))
                .map(|r| r.play_cost())
                .sum();
            if sum.matches(|s| s <= PLAY_COST_CAP) {
                break picked;
            }
            // sum > 7 → re-ask (the rejected answer was consumed by the `?` above).
        }
    };
    let mut ops: Vec<Op> = Simultaneous::PlayWithoutPaying {
        sources: chosen_offsets
            .into_iter()
            .map(|offset| PlaySource::Revealed {
                batch: batch.clone(),
                offset,
            })
            .collect(),
        trigger_on_play: true,
        enters_suspended: false,
        then_grant: None,
    }
    .into_ops();
    ops.push(Op::TrashRevealed { batch });
    Ok(Outcome::Sequence(ops))
}

pub static CARD: CardDef = CardDef {
    number: "BT14-068",
    name: "ブリガードラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    traits: &[
        crate::TypeTrait::CYBORG,
        crate::TypeTrait::D_BRIGADE,
        crate::TypeTrait::DIGIPOLICE,
    ],
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(5),
        cost: 4,
        ..DigivolveReq::EMPTY
    }],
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
                "[When Digivolving] Delete up to 7 play cost's total worth of your opponent's Digimon.",
                "【進化時】登場コスト合計7まで、相手のデジモンを消滅させる。",
                "【進化時】消滅對方合計在登場消耗值7以內的數碼寶貝。",
                "【进化时】消灭对方登场费用合计最多为7的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Your Turn][Once Per Turn]",
                "【自分のターン終了時】[ターンに1回]",
                "【我方回合結束時】［每回合1次］",
                "【我方的回合结束时】[每回合1次]",
            )),
            text: PromptText::new(
                "[End of Your Turn][Once Per Turn] Reveal the top 3 cards of your deck. You may play up to 7 play cost's total worth of cards with the [D-Brigade] or [DigiPolice] trait among them without paying the costs. Trash the rest.",
                "【自分のターン終了時】[ターンに1回]自分のデッキの上から3枚オープンする。その中の特徴に「D-ブリガード」/「デジ対」を持つカードを登場コスト合計7まで、コストを支払わずに登場できる。残りは破棄する。",
                "【我方回合結束時】［每回合1次］從我方卡組最上面翻開3張卡片。其中擁有「D-旅團」/「數對」特徵的卡片合計在登場消耗值7以內不需耗費消耗值即可登場。廢除其餘卡片。",
                "【我方的回合结束时】[每回合1次]翻开我方卡组最上方的3张卡牌。可以不支付费用登场其中登场费用合计最多为7的拥有“D-旅团”/“数码部队”特征的卡牌。剩余的卡牌丢弃。",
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
                uses_per_turn: 1,
                condition: None,
                run: |ctx| end_of_turn_play(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::YourMatching(d_brigade_field_digimon),
        turn: TurnScope::OpponentTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Blocker)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC5: CardDef = CardDef {
        number: "T-S5",
        name: "Src5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static OPP3: CardDef = CardDef {
        number: "T-O3",
        name: "Opp3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP4: CardDef = CardDef {
        number: "T-O4",
        name: "Opp4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP9: CardDef = CardDef {
        number: "T-O9",
        name: "Opp9mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    static DBRIG: CardDef = CardDef {
        number: "T-DB",
        name: "Brigademon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::D_BRIGADE],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PL",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static DPOL_TAMER: CardDef = CardDef {
        number: "T-DPT",
        name: "Policetamer",
        card_type: CardType::Tamer,
        colors: &[Color::Black],
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::DIGIPOLICE],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving]: delete up to 7 play-cost worth (3 + 4 = 7 ≤ cap; the 9-cost is excluded).
    #[test]
    fn when_digivolving_deletes_up_to_seven_playcost() {
        let reg = Registry::new(vec![&CARD, &SRC5, &OPP3, &OPP4, &OPP9]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-S5"]));
        g.players[0].hand = vec!["BT14-068".into()];
        g.players[0].deck = vec!["T-S5".into()]; // §8-1-3 draw
        g.players[1].battle.push(inst(10, &["T-O3"]));
        g.players[1].battle.push(inst(11, &["T-O4"]));
        g.players[1].battle.push(inst(12, &["T-O9"]));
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
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseDigimonSumCapped { .. } => {
                    e.answer_choice(Answer::Iids(vec![10, 11]))
                }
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
            "3-cost deleted"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "4-cost deleted (3+4=7)"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 12),
            "9-cost survives (over cap)"
        );
    }

    // [Opponent's Turn]: all your [D-Brigade] Digimon gain ＜Blocker＞ (and only them).
    #[test]
    fn opponent_turn_grants_blocker_to_d_brigade_only() {
        let reg = Registry::new(vec![&CARD, &DBRIG, &PLAIN]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn (Brigadramon's controller is p0)
        g.phase = Phase::Main;
        g.turn_count = 9;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT14-068"])); // the source (also [D-Brigade] → gets Blocker)
        g.players[0].battle.push(inst(2, &["T-DB"])); // a [D-Brigade] Digimon
        g.players[0].battle.push(inst(3, &["T-PL"])); // a non-[D-Brigade] Digimon
        assert!(
            crate::has_keyword(&g, &reg, 2, Property::Blocker),
            "[D-Brigade] gains ＜Blocker＞"
        );
        assert!(
            !crate::has_keyword(&g, &reg, 3, Property::Blocker),
            "non-[D-Brigade] does not"
        );
    }

    // [Opponent's Turn] gate: on YOUR turn the grant is inactive.
    #[test]
    fn no_blocker_on_your_turn() {
        let reg = Registry::new(vec![&CARD, &DBRIG]);
        let mut g = Game::new();
        g.turn = 0; // your turn
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT14-068"]));
        g.players[0].battle.push(inst(2, &["T-DB"]));
        assert!(
            !crate::has_keyword(&g, &reg, 2, Property::Blocker),
            "no ＜Blocker＞ on your own turn"
        );
    }

    // [End of Your Turn][OPT]: reveal 3, play a [DigiPolice] Tamer (Q2441) within the 7 cap, trash rest.
    #[test]
    fn end_of_turn_plays_digipolice_tamer_and_trashes_rest() {
        let reg = Registry::new(vec![&CARD, &DPOL_TAMER, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT14-068"]));
        // top 3 = DPOL_TAMER (offset0, cost 4), FILLER, FILLER.
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into(), "T-DPT".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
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
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-DPT")),
            "the [DigiPolice] Tamer was played free (Q2441)"
        );
        assert!(
            c.players[0].trash.iter().filter(|x| *x == "T-FILL").count() >= 2,
            "the rest was trashed"
        );
    }
}
