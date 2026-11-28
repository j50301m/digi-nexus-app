//! BT10-061 SkullKnightmon: Mighty Axe Mode（スカルナイトモン：ビッグアックスモード） — Black Digimon, Lv.4, DP 5000, play cost 4, Champion,
//! [Enhancement]/[Twilight], Virus.
//! Digivolve: Black Lv.3: Cost 3.
//! (Rule) Name: also treated as [SkullKnightmon] and [DeadlyAxemon].
//! Effect: [On Play] Reveal the top 3 cards of your deck. Add 1 card with [Knightmon] in its name, 1
//!           [DeadlyAxemon], or 1 [Nene Amano] among them to your hand. Trash the rest. Then, if
//!           DigiXrosing with 2 cards, delete 1 of your opponent's Digimon with a play cost of 4 or
//!           less.
//! Special Play Condition: DigiXros -1: [SkullKnightmon] × [DeadlyAxemon].
//! Inherited: (none)
//! Security: (none)
//!
//! - digixros (W5): DigiXros -1 over two name slots [SkullKnightmon] × [DeadlyAxemon].
//!
//! - effect[0] `[On Play]`: reveal top 3, add 1 ([Knightmon] in name / [DeadlyAxemon] / [Nene Amano])
//!   then TRASH the owned remainder. THEN, if the play receipt records 2 actual DigiXros materials,
//!   delete 1 opponent Digimon with play cost ≤4. Q1987: the independent delete clause still runs
//!   if NO name match was revealed; later changes to the stack do not change the play receipt.
//!
//! References: Q1988.

use crate::card_query::catalog::bt10_061 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt10_061::ADD_PICK;
use crate::decision::prompt::catalog::bt10_061::DELETE_PICK;

/// "[Knightmon] in its name OR [DeadlyAxemon] OR [Nene Amano]" (alias-aware; [DeadlyAxemon] exact
/// name, [Nene Amano] a Tamer name).
fn add_target(r: &RevealedCard) -> bool {
    r.matches_name(&query::NAME_CONTAINS_KNIGHTMON)
        || r.matches_name(&query::NAME_EXACT_DEADLYAXEMON)
        || r.matches_name(&query::NAME_EXACT_NENE_AMANO)
}

fn on_play(ctx: &Ctx) -> RunResult {
    Ok(Outcome::reveal(
        ctx.controller,
        3,
        RevealRemainder::Trash,
        |ctx, batch| {
            let reveal = ctx.revealed(&batch.clone());
            let chosen = pick_one_revealed_where(ctx, &reveal, add_target, &ADD_PICK)?;
            let mut ops = Vec::new();
            if let Some(offset) = chosen {
                ops.push(Op::AddRevealedToHand {
                    batch: batch.clone(),
                    offsets: vec![offset],
                });
            }
            ops.push(Op::TrashRevealed { batch });
            // Q1987: the independent clause does not depend on adding a card.
            Ok(Outcome::then_sequence(ops, |ctx, _| {
                if ctx.event.digixros_material_count() != Some(2) {
                    return Ok(Outcome::Nothing);
                }
                let Some(iid) = ctx.pick_digimon_prompt(
                    Filter::opponent_digimon().max_play_cost(4),
                    false,
                    &DELETE_PICK,
                )?
                else {
                    return Ok(Outcome::Nothing);
                };
                Ok(Outcome::Sequence(vec![Op::Delete { iid }]))
            }))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT10-061",
    name: "スカルナイトモン：ビッグアックスモード",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(4),
    also_named: &["スカルナイトモン", "デッドリーアックスモン"],
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(3),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::ENHANCEMENT, crate::TypeTrait::TWILIGHT],
    // DigiXros -1: [SkullKnightmon] × [DeadlyAxemon] (two name slots, each max 1).
    digixros: &[XrosReq {
        materials: &[
            XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["スカルナイトモン"]),
                ..XrosMaterialSpec::EMPTY
            },
            XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["デッドリーアックスモン"]),
                ..XrosMaterialSpec::EMPTY
            },
        ],
        cost_reduction: 1,
        distinct_numbers: false,
        distinct_names: false,
    }],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play]",
            "【登場時】",
            "【登場時】",
            "【登场时】",
        )),
        text: PromptText::new(
            "[On Play] Reveal the top 3 cards of your deck. Add 1 card with [Knightmon] in its name, 1 [DeadlyAxemon], or 1 [Nene Amano] among them to your hand. Trash the rest. Then, if DigiXrosing with 2 cards, delete 1 of your opponent's Digimon with a play cost of 4 or less.",
            "【登場時】自分のデッキの上から3枚オープンする。その中の名称に「ナイトモン」を含むカードか「デッドリーアックスモン」か「天野ネネ」1枚を手札に加える。残りは破棄する。その後、2枚デジクロスしていたとき、登場コスト4以下の相手のデジモン1体を消滅させる。",
            "【登場時】從我方卡組最上面翻開3張卡片。將其中1張名稱包含「騎士獸」的卡片或「致命巨斧獸」或「天野寧寧」加入手牌。廢除其餘卡片。之後，2張卡片進行數碼合體時，消滅對方1隻登場消耗值4以下的數碼寶貝。",
            "【登场时】翻开我方卡组最上方的3张卡牌。将其中1张名称中包含“骑士兽”的卡牌或“致命巨斧兽”或“天野音音”加入手牌。剩余的卡牌丢弃。此后，当进行了2张卡牌的数码合体时，消灭对方1只登场费用不高于4的数码宝贝。",
        ),
    }],
    effects: &[Effect::new(
        When::OnPlay,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| on_play(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SKULL: CardDef = CardDef {
        number: "T-SKL",
        name: "スカルナイトモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static AXE: CardDef = CardDef {
        number: "T-AXE",
        name: "デッドリーアックスモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static KNIGHT: CardDef = CardDef {
        number: "T-KNT",
        name: "ナイトモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static SMALL_FOE: CardDef = CardDef {
        number: "T-SFO",
        name: "Smallfoe",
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

    // DigiXros -1 over [SkullKnightmon] × [DeadlyAxemon]: 2 materials under it → On Play adds a
    // [Knightmon] then (DigiXrosing with 2) deletes a play-cost-≤4 opponent.
    #[test]
    fn digixros_then_on_play_adds_and_deletes() {
        let reg = Registry::new(vec![&CARD, &SKULL, &AXE, &KNIGHT, &SMALL_FOE, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        g.next_iid = 20;
        // SkullKnightmon (hand 0), the two materials on the field (iid 1, 2).
        g.players[0].hand = vec!["BT10-061".into()];
        g.players[0].battle = vec![inst(1, &["T-SKL"]), inst(2, &["T-AXE"])];
        // reveal source: a [Knightmon] on top.
        g.players[0].deck = vec!["T-FILL".into(), "T-FILL".into(), "T-KNT".into()];
        g.players[1].battle.push(inst(10, &["T-SFO"])); // a play-cost-4 opponent
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::DigiXros {
            player: 0,
            hand_idx: 0,
            materials: vec![
                crate::XrosMaterialData::Battle(1),
                crate::XrosMaterialData::Battle(2),
            ],
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| &d.kind)
            {
                let order = constraints
                    .complete_order(selected, selected)
                    .expect("valid default order");
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }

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
                DecisionKind::ChooseCards { .. } => {
                    assert!(
                        e.game().players[0].deck.is_empty(),
                        "reveal owns the cards before choosing"
                    );
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChooseDigimon { .. } => {
                    assert_eq!(e.game().players[0].hand, vec!["T-KNT"]);
                    assert_eq!(e.game().players[0].trash, vec!["T-FILL", "T-FILL"]);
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
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-KNT".to_string()),
            "Knightmon added"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the ≤4-cost opponent was deleted"
        );
    }

    #[test]
    fn rule_name_alias_and_digixros_shape() {
        assert!(
            test_name_is(&CARD, "スカルナイトモン"),
            "(Rule) also [SkullKnightmon]"
        );
        assert!(
            test_name_is(&CARD, "デッドリーアックスモン"),
            "(Rule) also [DeadlyAxemon]"
        );
        assert_eq!(CARD.digixros.len(), 1);
        assert_eq!(CARD.digixros[0].cost_reduction, 1);
        assert_eq!(CARD.digixros[0].materials.len(), 2);
    }
}
