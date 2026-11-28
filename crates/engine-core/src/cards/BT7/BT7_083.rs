//! BT7-083 Sistermon Ciel (Awakened)（シスタモン ノワール（覚醒）） — White Digimon, Lv.4, DP 6000, play cost 6, Champion, [Puppet],
//! Virus.
//! Digivolve: White Lv.4: Cost 2.
//! Effect: [On Play] You may place 1 [Sistermon Ciel] from your hand or trash at the bottom of this
//!         Digimon's digivolution cards to delete 1 of your opponent's Digimon with a play cost of 5
//!         or less.
//!         [On Deletion] Return 1 card with [Jesmon], [Huckmon], or [Sistermon] in its name other
//!         than [Sistermon Ciel (Awakened)] from your trash to your hand.
//!         ※此卡也视为卡牌名称拥有“修女兽天蓝（觉醒）”的卡牌
//!         ※此卡也视为拥有“数据种”特征的卡牌 (only the zh-Hans face prints the two lines; the
//!         JA and EN faces print no Rule line.)
//! Inherited: (none)
//! Security: (none)
//!
//! - effect[0] `[On Play]`: a you-may §15-7 cost "place 1 [Sistermon Ciel] from hand OR trash at the
//!   BOTTOM of THIS Digimon's digivolution cards" → then delete 1 opponent Digimon with play cost ≤5.
//!   Q1648: the placeable card is EXACTLY [Sistermon Ciel] — NOT [Sistermon Ciel (Awakened)]
//!   (name-exact via `name_is`). A labeled gate FIRST (§15-7-5: offered whenever ≥1 such card exists
//!   in hand+trash — a deletable target is not part of that), then the source pick + the delete pick. The delete is
//!   mandatory once the placement cost was paid (§15-7-2).
//! - effect[1] `[On Deletion]`: a MANDATORY return of 1 [Jesmon]/[Huckmon]/[Sistermon]-name card
//!   OTHER THAN [Sistermon Ciel (Awakened)] from the trash to the hand (Q1649: BaoHuckmon /
//!   SaviorHuckmon / Sistermon Blanc (Awakened) all qualify).
//! - `rule_traits`/`also_named`: a §2-3-4-3 `(Rule) Name` alias, ALWAYS on and in every area. This
//!   face ships without the box on the JA and EN prints; Q1650 (Aug. 1 2024) states it applies.
//!   Mirrors BT6-084's non-Awakened (Rule).
//! - Which half is PRINTED: the zh-Hans box grants 「数据种」, so the attribute on the face is the
//!   other one — ウィルス種, the model ST12-13 / BT23-077 print in full. The dump's attribute cell
//!   is the English site's (Data) and `ATTRIBUTE_OVERRIDES` carries this card against it.
//!   Evidence A− : the JA face is silent, the zh-Hans box is the verbatim source.
//!   The EN and JA faces SWAP this pair. The JA card is
//!   「シスタモン ノワール」 and its rule names 「シスタモン シエル」; the official EN card is
//!   "Sistermon Ciel" and its rule names [Sistermon Noir]. Reading only one language makes the alias
//!   look fabricated (and a separate [Sistermon Ciel] line — BT10-085 / BT20-084, JA シエル — really
//!   does print no rule at all). `CardDef.name` is the printed JA name, so the alias here is 「シスタモン シエル（覚醒）」.
//!   ⚠ The EN localisation gives THIS card and BT20-084 (JA シエル（覚醒）) the same printed name,
//!   "Sistermon Ciel (Awakened)", which the JA faces keep apart. Any exact-name read that mentions
//!   this card by name therefore reaches both — a card-data question (which name is authoritative),
//!   not a criterion one, and out of scope here.

use crate::card_query::catalog::bt7_083 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt7_083::DELETE_PICK;
use crate::decision::prompt::catalog::bt7_083::PLACE_GATE;
use crate::decision::prompt::catalog::bt7_083::PLACE_PICK;
use crate::decision::prompt::catalog::bt7_083::RETURN_PICK;

/// EXACTLY [Sistermon Ciel] (Q1648 — NOT [Sistermon Ciel (Awakened)]; name-exact via `name_is`).
fn sistermon_ciel_exact(d: LiveCard<'_>) -> bool {
    query::PRINTED_1.matches(&d)
}

/// A card with [Jesmon]/[Huckmon]/[Sistermon] in its name OTHER THAN [Sistermon Ciel (Awakened)].
fn jhs_name_not_self(d: LiveCard<'_>) -> bool {
    (query::NAME_CONTAINS_JESMON.matches(&d)
        || query::NAME_CONTAINS_HUCKMON.matches(&d)
        || query::PRINTED_2.matches(&d))
        && !query::NAME_EXACT_3.matches(&d)
}

static ON_PLAY_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&PLACE_GATE),
    payment: CostPlan::One(CostPart::PlaceOwnCardsUnder {
        distinct_numbers: false,
        sources: CostPlacementSources::Zones(CostCardSources::HandOrTrash),
        accept: sistermon_ciel_exact,
        count: CostCardCount::Exact(1),
        pick: CostMixedCardPick::Together(&PLACE_PICK),
        host: CostPlacementHost::This,
        position: CostPlacementPosition::Bottom,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        {
            // The delete is mandatory once the cost is paid.
            let Some(victim) = ctx.pick_digimon_prompt(
                Filter::opponent_digimon().max_play_cost(5),
                false,
                &DELETE_PICK,
            )?
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::Delete { iid: victim }]))
        }
    }),
});

fn on_deletion(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let cands: Vec<usize> = ctx
        .game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(jhs_name_not_self))
        .map(|(i, _)| i)
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let opts: Vec<CardId> = cands
        .iter()
        .filter_map(|&i| ctx.game.trash(p).get(i).cloned())
        .collect();
    let Some(&j) = ctx
        .pick_from_cards_prompt(opts, 1, 1, &RETURN_PICK)?
        .first()
    else {
        return Ok(Outcome::Nothing);
    };
    let Some(&idx) = cands.get(j) else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::MoveToHand {
        player: p,
        zone: CardZone::Trash,
        indices: vec![idx],
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT7-083",
    name: "シスタモン ノワール（覚醒）",
    card_type: CardType::Digimon,
    colors: &[Color::White],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(6),
    digivolve: &[DigivolveReq {
        colors: &[Color::White],
        level: Some(4),
        cost: 2,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::PUPPET],
    // Q1650 (Rule): always also 「シスタモン シエル（覚醒）」, with the other attribute.
    rule_traits: &["データ種"],
    also_named: &["シスタモン シエル（覚醒）"],
    effect_texts: &[
        EffectText {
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
                "[On Play] You may place 1 [Sistermon Ciel] from your hand or trash at the bottom of this Digimon's digivolution cards to delete 1 of your opponent's Digimon with a play cost of 5 or less.",
                "【登場時】自分の手札かトラッシュから、「シスタモン ノワール」1枚をこのデジモンの進化元の1番下に置くことで、登場コスト5以下の相手のデジモン1体を消滅させる。",
                "【登場時】從我方的手牌或廢卡區中，將1張「修女獸 黑」放置在此數碼寶貝的進化元最下面，消滅對方1隻登場消耗值5以下的數碼寶貝。",
                "【登场时】可从我方的手牌或废弃区中，将1张“修女兽黑”或“修女兽天蓝”置于此数码宝贝的进化源最下方，并消灭对方1只登场费用不高于5的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] Return 1 card with [Jesmon], [Huckmon], or [Sistermon] in its name other than [Sistermon Ciel (Awakened)] from your trash to your hand.",
                "【消滅時】自分のトラッシュから、「シスタモン ノワール（覚醒）」以外の名称に「ジエスモン」か「ハックモン」か「シスタモン」を含むカード1枚を手札に戻す。",
                "【消滅時】從我方廢卡區中，將「修女獸 黑（覺醒）」以外的1張名稱包含「傑斯獸」或「哈克獸」或「修女獸」的卡片放回手牌。",
                "【消灭时】从我方的废弃区中，将1张“修女兽黑（觉醒）”/“修女兽天蓝（觉醒）”以外名称中包含“杰斯兽”或“哈克兽”或“修女兽”的卡牌放回到手牌中。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_PLAY_STAGES,
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static CIEL: CardDef = CardDef {
        number: "T-CIEL",
        name: "シスタモン ノワール",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::PUPPET],
        ..CardDef::EMPTY
    };
    static HUCK: CardDef = CardDef {
        number: "T-HUCK",
        name: "セイバーハックモン",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static FOE5: CardDef = CardDef {
        number: "T-F5",
        name: "Foefivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(5), // play cost 5 — deletable
        ..CardDef::EMPTY
    };
    static FOE6: CardDef = CardDef {
        number: "T-F6",
        name: "Foesixmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(6), // play cost 6 — out of range
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn main_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 6;
        g.next_iid = 50;
        g
    }

    // Q1650 (Rule): also 「シスタモン シエル（覚醒）」, and the other attribute on top of the printed one.
    #[test]
    fn treated_as_sistermon_ciel_awakened_and_both_attributes() {
        assert!(
            crate::test_name_is(&CARD, "シスタモン シエル（覚醒）"),
            "also named シスタモン シエル（覚醒）"
        );
        assert!(
            crate::test_name_is(&CARD, "シスタモン ノワール（覚醒）"),
            "keeps its printed name"
        );
        assert!(
            crate::test_base_traits(&CARD).any(|t| t == "ウィルス種"),
            "the printed attribute reads as a trait (§2-3-2)"
        );
        assert!(
            crate::test_base_traits(&CARD).any(|t| t == "データ種"),
            "the Rule grants the other attribute"
        );
        assert!(
            crate::test_base_traits(&CARD).any(|t| t == "パペット型"),
            "keeps [Puppet]"
        );
    }

    // [On Play]: place a [Sistermon Ciel] from hand under this Digimon → delete the cost-5 foe (the
    // cost-6 foe is out of range).
    #[test]
    fn on_play_places_ciel_and_deletes_le5() {
        let reg = Registry::new(vec![&CARD, &CIEL, &FOE5, &FOE6]);
        let mut g = main_game();
        g.players[0].hand = vec!["BT7-083".into(), "T-CIEL".into()];
        g.players[1].battle.push(on_field(10, &["T-F5"])); // cost 5 — deletable
        g.players[1].battle.push(on_field(11, &["T-F6"])); // cost 6 — out of range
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
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // opt into the placement
                DecisionKind::ChooseMaterials {
                    constraints, min, ..
                } => {
                    let answer = Answer::Indices(
                        constraints
                            .complete_selection(&[0], min.max(1))
                            .expect("pay with the first available material"),
                    );
                    e.answer_choice(answer)
                }
                kind @ DecisionKind::ChooseGrouped { .. } => {
                    let answer = crate::card_test_choices::first_complete_selection(&kind);
                    e.answer_choice(answer)
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // the Ciel
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        !options.contains(&11),
                        "the cost-6 foe is out of the ≤5 scope"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top() == Some(&"BT7-083".to_string()))
            .expect("host");
        assert_eq!(
            host.stack_bottom(),
            Some(&"T-CIEL".to_string()),
            "[Sistermon Ciel] placed at the bottom"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "cost-5 foe deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "cost-6 foe survives"
        );
    }

    // [On Deletion]: return a [Huckmon]-name card from the trash to the hand.
    #[test]
    fn on_deletion_returns_jhs_name_card() {
        let reg = Registry::new(vec![&CARD, &HUCK, &SELFDEL]);
        let mut g = main_game();
        g.players[0].battle.push(on_field(1, &["BT7-083"]));
        g.players[0].battle.push(on_field(2, &["T-SDEL"]));
        g.players[0].trash = vec!["T-HUCK".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) => {
                    e.answer_choice(Answer::Iids(vec![1])) // delete Sistermon Ciel (Awakened)
                }
                DecisionKind::ChooseMaterials {
                    constraints, min, ..
                } => {
                    let answer = Answer::Indices(
                        constraints
                            .complete_selection(&[0], min.max(1))
                            .expect("pay with the first available material"),
                    );
                    e.answer_choice(answer)
                }
                kind @ DecisionKind::ChooseGrouped { .. } => {
                    let answer = crate::card_test_choices::first_complete_selection(&kind);
                    e.answer_choice(answer)
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            e.committed().players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-HUCK".to_string()),
            "SaviorHuckmon returned to hand"
        );
    }

    static SELFDEL: CardDef = CardDef {
        number: "T-SDEL",
        name: "Selfdelmon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    let cands = ctx.all_digimons(crate::FilterData::your_digimon().matches_name(
                        const { &crate::NameRef::test_contains("シスタモン ノワール") },
                    ));
                    match cands.first() {
                        Some(iid) => {
                            Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                                iid: iid.clone(),
                            }]))
                        }
                        None => Ok(crate::OutcomeData::Nothing),
                    }
                },
            },
        )],
        ..CardDef::EMPTY
    };

    // §15-7-5 (ruling 99): with a [Sistermon Ciel] to place the gate is offered even when every
    // opponent Digimon is out of the ≤5 play-cost scope. Opting in really places the card, the
    // delete half finds nothing, and no §15-7-2 "not executed" line is emitted.
    #[test]
    fn the_place_gate_is_offered_with_only_out_of_range_targets() {
        let reg = Registry::new(vec![&CARD, &CIEL, &FOE6]);
        let mut g = main_game();
        g.players[0].hand = vec!["BT7-083".into(), "T-CIEL".into()];
        g.players[1].battle.push(on_field(11, &["T-F6"])); // only a cost-6 foe
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        assert_eq!(r, StepResult::AwaitDecision, "the gate is still offered");
        let d = e.decision().expect("decision").clone();
        assert!(
            matches!(d.kind, DecisionKind::YesNo | DecisionKind::Optional { .. })
                && d.prompt.intent == PickIntent::MayActivate,
            "it is the activation gate"
        );
        r = e.answer_choice(Answer::Indices(vec![0]));
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseMaterials {
                    constraints, min, ..
                } => {
                    let answer = Answer::Indices(
                        constraints
                            .complete_selection(&[0], min.max(1))
                            .expect("pay with the first available material"),
                    );
                    e.answer_choice(answer)
                }
                kind @ DecisionKind::ChooseGrouped { .. } => {
                    let answer = crate::card_test_choices::first_complete_selection(&kind);
                    e.answer_choice(answer)
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top() == Some(&"BT7-083".to_string()))
            .expect("host");
        assert_eq!(
            host.stack_bottom(),
            Some(&"T-CIEL".to_string()),
            "the cost really was paid — [Sistermon Ciel] is the bottom digivolution card"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the cost-6 foe is untouched"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was executed — no §15-7-2 line"
        );
    }
}
