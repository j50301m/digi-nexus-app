//! BT8-104 Eiseiryūoujin（永世竜王刃） — Black Option, play cost 4.
//! Effect: [Main] ＜De-Digivolve 1＞ 1 of your opponent's Digimon. (Trash 1 card from the top of one of
//!         your opponent's Digimon. If it has no digivolution cards, or becomes a level 3 Digimon, you
//!         can't trash any more cards.) Then, you may place 1 card with [X-Antibody] in its traits from
//!         your hand as the bottom digivolution card of 1 of your black Digimon with [X-Antibody] in
//!         its traits to delete 1 of your opponent's Digimon with a play cost of 4 or less.
//! Inherited: (none)
//! Security: [Security] ＜De-Digivolve 1＞ 1 of your opponent's Digimon. Then, delete 1 of your
//!           opponent's Digimon with a play cost of 4 or less.
//!
//! Whole-card ownership. Boxes:
//! - effect[0] `[Main]` (`ActiveAt::Hand`):
//!   1. "＜De-Digivolve 1＞ 1 of your opponent's Digimon" — a single labeled pick → `Op::DeDigivolve {
//!      max: 1 }`.
//!   2. "you may PLACE 1 [X-Antibody] card from your hand as the BOTTOM digivolution card of 1 of your
//!      BLACK [X-Antibody] Digimon TO delete 1 of your opponent's Digimon with play cost ≤ 4" — a
//!      conditional combo gated on a yes/no: it needs BOTH a host (your black [X-Antibody] Digimon)
//!      AND an [X-Antibody] hand card. On opt-in: pick host, pick the hand card, emit
//!      `Op::PlaceHandCardUnderAsDigivolution { host, hand_index, bottom: true }`; the "to delete" is a
//!      RESULT of placing (so the delete is gated on the placement happening), a single labeled pick
//!      over `opponent_digimon().max_play_cost(4)` → `Op::Delete`. If either prerequisite is missing,
//!      the whole clause is skipped (no gate).
//! - effect[1] `[Security]`: "＜De-Digivolve 1＞ 1 opp. Then, delete 1 opp with play cost ≤ 4" — the
//!   De-Digivolve pick + a single labeled delete over `opponent_digimon().max_play_cost(4)`. NO
//!   hand-placement (the security text deletes UNCONDITIONALLY, not gated on a placement).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt8_104::DEDIGI_PICK;
use crate::decision::prompt::catalog::bt8_104::DELETE_PICK;
use crate::decision::prompt::catalog::bt8_104::HAND_CARD_PICK;
use crate::decision::prompt::catalog::bt8_104::HOST_PICK;
use crate::decision::prompt::catalog::bt8_104::PLACE_GATE;

/// "a card with [X-Antibody] in its traits" — the §A7 rule-trait view.
fn x_antibody(d: LiveCard<'_>) -> bool {
    crate::card_query::catalog::bt8_104::TRAIT_EXACT_1.matches(&d)
}

static MAIN_EISEIRYUOUJIN_STAGES: EffectStage = EffectStage::Then {
    run: |ctx, _| {
        let mut first = Vec::new();
        // 1. "＜De-Digivolve 1＞ 1 of your opponent's Digimon." — independent of the cost below.
        if let Some(target) =
            ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEDIGI_PICK)?
        {
            first.push(Op::DeDigivolve {
                iid: target,
                max: 1,
            });
        }

        Ok(first)
    },
    next: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PLACE_GATE),
        payment: CostPlan::One(CostPart::PlaceOwnCardsUnder {
            distinct_numbers: false,
            sources: CostPlacementSources::Zones(CostCardSources::Hand),
            accept: x_antibody,
            count: CostCardCount::Exact(1),
            pick: CostMixedCardPick::Together(&HAND_CARD_PICK),
            host: CostPlacementHost::Field {
                candidates: |ctx| {
                    ctx.all_digimons(
                        Filter::your_digimon()
                            .color(Color::Black)
                            .with_trait(&crate::card_query::catalog::bt8_104::TRAIT_EXACT_1),
                    )
                },
                prompt: &HOST_PICK,
                auto_single: false,
            },
            position: CostPlacementPosition::Bottom,
        }),
        benefit: &EffectStage::Process(|ctx, _| delete_low_cost(ctx)),
    }),
};

fn delete_low_cost(ctx: &Ctx) -> RunResult {
    let Some(iid) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().max_play_cost(4),
        false,
        &DELETE_PICK,
    )?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Delete { iid }]))
}

fn security_eiseiryuoujin(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    // "＜De-Digivolve 1＞ 1 of your opponent's Digimon."
    if let Some(target) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEDIGI_PICK)?
    {
        ops.push(Op::DeDigivolve {
            iid: target,
            max: 1,
        });
    }
    if ops.is_empty() {
        return delete_low_cost(ctx);
    }
    Ok(Outcome::then_sequence(ops, |ctx, _| delete_low_cost(ctx)))
}

pub static CARD: CardDef = CardDef {
    number: "BT8-104",
    name: "永世竜王刃",
    card_type: CardType::Option,
    colors: &[Color::Black],
    play_cost: CardNumber::new(4),
    effect_texts: &[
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
                "[Main] ＜De-Digivolve 1＞ 1 of your opponent's Digimon. (Trash 1 card from the top of one of your opponent's Digimon. If it has no digivolution cards, or becomes a level 3 Digimon, you can't trash any more cards.) Then, you may place 1 card with [X-Antibody] in its traits from your hand as the bottom digivolution card of 1 of your black Digimon with [X-Antibody] in its traits to delete 1 of your opponent's Digimon with a play cost of 4 or less.",
                "【メイン】相手のデジモン1体を≪退化1≫（相手のデジモンに重ねられたカードを、上から1枚破棄する。進化元がなくなるか、Lv.3のデジモンになったらそれ以上破棄できない）する。その後、自分の手札から、特徴に「X抗体」を持つカード1枚を、特徴に「X抗体」を持つ黒の自分のデジモン1体の進化元の1番下に置くことで、登場コスト4以下の相手のデジモン1体を消滅させる。",
                "【主要】將對方1隻數碼寶貝《退化1》（從最上面開始廢除1張對方疊在數碼寶貝上的卡片。若進化元消失，或成為Lv.3的數碼寶貝就無法再廢除）。之後，從我方手牌中，將1張擁有「X抗體」特徵的卡片，放置在我方1隻擁有「X抗體」特徵的黑色數碼寶貝的進化元的最下面，並消滅對方1隻登場消耗值4以下的數碼寶貝。",
                "【主要】将对方的1只数码宝贝《退化1》（丢弃重叠在对方数码宝贝最上方的1张卡牌。若已无任何进化源，或数码宝贝达到Lv.3则不再丢弃）。此后，可从我方的手牌中，将1张拥有“X抗体”特征的卡牌置于我方场上1只拥有“X抗体”特征的黑色数码宝贝的进化源最下方，并消灭对方1只登场费用不高于4的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-box",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] ＜De-Digivolve 1＞ 1 of your opponent's Digimon. Then, delete 1 of your opponent's Digimon with a play cost of 4 or less.",
                "【セキュリティ】相手のデジモン1体を≪退化1≫する。その後、登場コスト4以下の相手のデジモン1体を消滅させる。",
                "【安全區】將對方1隻數碼寶貝《退化1》。之後，消滅對方1隻登場消耗值4以下的數碼寶貝。",
                "【安防】将对方的1只数码宝贝《退化1》。此后，消灭对方1只登场费用不高于4的数码宝贝。",
            ),
        },
    ],
    effects: &[
        Effect::staged_option_use(StagedProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            stages: &MAIN_EISEIRYUOUJIN_STAGES,
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_eiseiryuoujin(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BLK: CardDef = CardDef {
        number: "T-BLK",
        name: "Blackmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A black [X-Antibody] Digimon — the host for the placement.
    static BLKX: CardDef = CardDef {
        number: "T-BLKX",
        name: "BlackXmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        traits: &[crate::TypeTrait::X_ANTIBODY],
        ..CardDef::EMPTY
    };
    // An [X-Antibody] hand card to place under the host.
    static XCARD: CardDef = CardDef {
        number: "T-XC",
        name: "Xmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::X_ANTIBODY],
        ..CardDef::EMPTY
    };
    // Opponent with an under-card (to observe ＜De-Digivolve＞), play cost 5.
    static OPP5: CardDef = CardDef {
        number: "T-O5",
        name: "Opp5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // The De-Digivolve target's under-card; play cost 5 (>4) so a De-Digivolved iid 10 is NOT itself
    // a delete target — keeps the play-cost-4 delete pool unambiguous in tests.
    static OPPEGG: CardDef = CardDef {
        number: "T-OE",
        name: "OppRookie",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // Opponent with play cost 4 (a delete target).
    static OPP4: CardDef = CardDef {
        number: "T-O4",
        name: "Opp4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Main]: De-Digivolve an opponent, then place an X-Antibody hand card under the black X host and
    // delete a play-cost-4 opponent.
    #[test]
    fn main_dedigivolve_then_place_and_delete() {
        let reg = Registry::new(vec![&CARD, &BLK, &BLKX, &XCARD, &OPP5, &OPPEGG, &OPP4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.players[0].battle.push(inst(1, &["T-BLKX"])); // host (black X-Antibody)
        g.players[0].hand = vec!["BT8-104".into(), "T-XC".into()]; // the X-Antibody hand card
        g.players[1].battle.push(inst(10, &["T-OE", "T-O5"])); // De-Digivolve target (OE under O5)
        g.players[1].battle.push(inst(11, &["T-O4"])); // play-cost-4 delete target
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        //  the ＜De-Digivolve＞ pick offers the sourceless iid 11 too (marked,
        // not hidden), so it is no longer identifiable by its option set. It comes first.
        let mut peeled = false;
        while r == StepResult::AwaitDecision {
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if !peeled && options.contains(&10) => {
                    peeled = true;
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    assert_eq!(
                        e.game().players[1]
                            .battle
                            .iter()
                            .find(|i| i.iid == 10)
                            .and_then(|i| i.stack_top().map(String::as_str)),
                        Some("T-OE"),
                        "De-Digivolve finishes before the placement cost question"
                    );
                    e.answer_choice(Answer::Bool(true))
                } // opt into the placement combo
                // host pick (only the black X-Antibody) → pick 1.
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::ChooseMaterials { .. } | DecisionKind::ChooseGrouped { .. } => {
                    assert!(peeled, "De-Digivolve settles before selecting placement");
                    let answer = crate::card_test_choices::first_complete_selection(&kind);
                    e.answer_choice(answer)
                }
                // hand-card pick (the X-Antibody card).
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                // delete pick: only the play-cost-4 opponent (iid 11) is eligible.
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
        // 10 was De-Digivolved (its top T-O5 trashed → now just T-OE).
        let d10 = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("on field");
        assert_eq!(
            d10.stack_top().map(String::as_str),
            Some("T-OE"),
            "De-Digivolved to the rookie"
        );
        // The X-Antibody card was placed under the host (bottom).
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host on field");
        assert_eq!(
            host.stack_bottom().map(String::as_str),
            Some("T-XC"),
            "X card placed at the bottom"
        );
        // The play-cost-4 opponent was deleted.
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "play-cost-4 opponent deleted"
        );
    }

    // [Main]: with no host (no black X-Antibody Digimon), the placement clause is skipped; only the
    // ＜De-Digivolve＞ happens.
    #[test]
    fn main_no_host_skips_placement() {
        let reg = Registry::new(vec![&CARD, &BLK, &XCARD, &OPP5, &OPPEGG, &OPP4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.players[0].battle.push(inst(1, &["T-BLK"])); // a black Digimon but NOT X-Antibody → no host
        g.players[0].hand = vec!["BT8-104".into(), "T-XC".into()];
        g.players[1].battle.push(inst(10, &["T-OE", "T-O5"]));
        g.players[1].battle.push(inst(11, &["T-O4"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        let d10 = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("on field");
        assert_eq!(
            d10.stack_top().map(String::as_str),
            Some("T-OE"),
            "still De-Digivolved"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "no host → play-cost-4 opponent survives"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-XC"),
            "the X card stayed in hand"
        );
    }

    // [Security]: ＜De-Digivolve＞ 1 opp, then delete 1 opp play-cost-4 — UNCONDITIONAL (no placement).
    #[test]
    fn security_dedigivolve_then_delete() {
        let reg = Registry::new(vec![&CARD, &BLK, &OPP5, &OPPEGG, &OPP4]);
        let mut g = Game::new();
        g.turn = 1; // p1 attacks p0's security
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.players[1].battle.push(inst(1, &["T-BLK"])); // p1 attacker
        g.players[0].security = vec!["BT8-104".into()];
        g.players[1].battle.push(inst(10, &["T-OE", "T-O5"])); // De-Digivolve target
        g.players[1].battle.push(inst(11, &["T-O4"])); // delete target
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        // The ＜De-Digivolve＞ pick comes first and offers the sourceless
        // iid 11 alongside iid 10 (marked, not hidden).
        let mut peeled = false;
        while r == StepResult::AwaitDecision {
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if !peeled && options.contains(&10) => {
                    peeled = true;
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&11) => {
                    e.answer_choice(Answer::Iids(vec![11])) // delete (play-cost-4 only)
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        let d10 = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("on field");
        assert_eq!(
            d10.stack_top().map(String::as_str),
            Some("T-OE"),
            "De-Digivolved"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "play-cost-4 opponent deleted"
        );
    }
}
