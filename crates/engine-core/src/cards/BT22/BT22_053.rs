//! BT22-053 Keramon（ケラモン） — Digimon / Black / Lv.3 / DP 1000 / play 3 / Rookie / Unknown / [Unidentified][CS].
//! Digivolve: Black Lv.2: Cost 0. [Special Digivolution Condition] [Digivolve] Lv.2 w/[CS] trait:
//!   Cost 0.
//! [Effect]
//!   [On Play] Reveal the top 3 cards of your deck. Add 1 [Arata Sanada] and 1 card with the
//!     [Unidentified] or [CS] trait among them to the hand. Return the rest to the bottom of the deck.
//! [Inherited]
//!   [All Turns] [Once Per Turn] When this Digimon with [Diaboromon] in its text would leave the battle
//!     area, by deleting 1 of your other [Diaboromon], it doesn't leave.
//! [Security] (none)
//! Q&A: Q4906 — "a card with [X] in its text" = a card whose name, traits, effects, inherited effects,
//!   (Rule), digivolution / DNA / DigiXros / burst / App Fusion / Link / Assembly requirements contain
//!   [X] (e.g. [DarkKnightmon] counts for "[Knightmon] in its text").
//!
//! - effect[0] `[On Play]` (BT21-094 two-group reveal idiom): reveal top 3, add 1 [Arata Sanada]-name
//!   card (group A) AND 1 [Unidentified]/[CS]-trait card (group B) — two DISTINCT offsets — then return
//!   the rest to the deck BOTTOM (the owned reveal batch, default rest-routing). do-what-you-can: a missing
//!   group is skipped.

use crate::card_query::catalog::bt22_053 as query;
use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt22_053::GROUP_ARATA;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt22_053::GROUP_UNID_CS;

use crate::decision::prompt::catalog::bt22_053::REVEAL_ARATA;
use crate::decision::prompt::catalog::bt22_053::REVEAL_TRAIT;
use crate::decision::prompt::catalog::bt22_053::SURVIVE_GATE;
use crate::decision::prompt::catalog::bt22_053::SURVIVE_PICK;

/// "1 [Arata Sanada]" — any card whose name contains "Arata Sanada" (§A7 alias-aware).
fn arata_named(d: &impl CardFacts) -> bool {
    d.matches_name(&query::NAME_EXACT_ARATA_SANADA)
}
/// "a card with the [Unidentified] or [CS] trait".
fn unidentified_or_cs(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::bt22_053::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::bt22_053::TRAIT_EXACT_2.matches(&d)
}

fn on_play(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        3,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            // Revealed in display order (offset 0 = top of deck = `Vec` tail).
            let offsets_where = |pred: fn(&RevealedCard) -> bool| -> Vec<DeckOffset> {
                revealed_offsets_where(&reveal, pred)
            };
            // ONE window: group A an [Arata Sanada], group B an [Unidentified]/[CS]-trait card —
            // each mandatory when a candidate exists; "two DISTINCT cards" is the window's unconditional
            // cross-role exclusion.
            let arata_offsets = offsets_where(arata_named);
            let trait_offsets = offsets_where(unidentified_or_cs);
            let sets = ctx.pick_roles_from_revealed_prompt(
                &reveal,
                vec![
                    RevealRoleSpec {
                        label: REVEAL_ARATA.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_ARATA.clone()),
                            eligible: joint_first_role_cands(&arata_offsets, &trait_offsets),
                            min: 1,
                            max: 1,
                        }],
                    },
                    RevealRoleSpec {
                        label: REVEAL_TRAIT.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_UNID_CS.clone()),
                            eligible: trait_offsets,
                            min: 1,
                            max: 1,
                        }],
                    },
                ],
                &REVEAL_ROLES_WINDOW,
            )?;
            let mut to_hand_offsets: Vec<DeckOffset> = sets.first().cloned().unwrap_or_default();
            to_hand_offsets.extend(sets.get(1).cloned().unwrap_or_default());
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(to_hand_offsets)],
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
}

/// inherited `[All Turns][OPT]` `When::WouldLeave` self-prevent: when the [Diaboromon]-text carrier
/// would leave, by deleting 1 of your other [Diaboromon], it doesn't leave.
static DIABOROMON_SURVIVE_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Event::WouldLeave { iid, .. } = ctx.event.clone() else {
            return false;
        };
        let Some(host) = ctx.self_iid.clone() else {
            return false;
        };
        if iid != host {
            return false; // self-replacement only
        }
        // "this Digimon with [Diaboromon] in its text" — the carrier's ACTIVE top. `LiveCard` is
        // instance-aware, so the primitive's own name half sees a renamed carrier (Q2080).
        if !top_card_def(ctx.game, ctx.registry, host)
            .is_some_and(|d| crate::card_query::catalog::bt22_053::TEXT_DIABOROMON.matches(&d))
        {
            return false;
        }
        // "by deleting 1 of your other [Diaboromon]" — cost candidates: your OTHER Digimon named [Diaboromon].
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&SURVIVE_GATE),
        payment: CostPlan::One(CostPart::DeleteField {
            may_decline: false,
            candidates: |ctx| {
                let Some(host) = ctx.self_iid.clone() else {
                    return vec![];
                };
                ctx.all_digimons(Filter::your_digimon().exclude(Some(host)))
                    .into_iter()
                    .filter(|i| ctx.matches_name(i, &query::NAME_EXACT_DIABOROMON))
                    .collect()
            },
            read: None,
            prompt: &SURVIVE_PICK,
        }),
        benefit: &EffectStage::Replace(|_, _| Replace::PreventLeave),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT22-053",
    name: "ケラモン",
    card_type: CardType::Digimon,
    attribute: Attribute::Unknown,
    colors: &[Color::Black],
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.2 w/[CS] trait: Cost 0.
        DigivolveReq {
            level: Some(2),
            cost: 0,
            traits: &["CS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::UNIDENTIFIED, crate::TypeTrait::CS],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] Reveal the top 3 cards of your deck. Add 1 [Arata Sanada] and 1 card with the [Unidentified] or [CS] trait among them to the hand. Return the rest to the bottom of the deck.",
                "【登場時】自分のデッキの上から3枚オープンする。その中の「真田アラタ」1枚と特徴に「種族不明」/「CS」を持つカード1枚を手札に加える。残りはデッキの下に戻す。",
                "【登場時】從我方卡組最上面翻開3張卡片。將其中1張「真田新」和1張擁有「種族不明」/「CS」特徵的卡片加入手牌。其餘卡片放回卡組下面。",
                "【登场时】翻开我方卡组最上方的3张卡牌。将其中1张“真田新”和1张拥有“种族不明”/“CS”特征的卡牌加入手牌。剩余的卡牌放回到卡组最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When this Digimon with [Diaboromon] in its text would leave the battle area, by deleting 1 of your other [Diaboromon], it doesn't leave.",
                "【お互いのターン】[ターンに1回]「ディアボロモン」の記述があるこのデジモンがバトルエリアを離れるとき、他の自分の「ディアボロモン」1体を消滅させることで、離れない。",
                "【雙方回合】［每回合1次］有記載「超惡魔獸」的此數碼寶貝即將離開戰鬥區時，消滅我方1隻其他的「超惡魔獸」，即不會離開。",
                "【双方的回合】[每回合1次]当记述有“超恶魔兽”的此数码宝贝将要离开战斗区时，可消灭我方的另1只“超恶魔兽”，并使此数码宝贝不会离开。",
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
                run: |ctx| on_play(ctx),
            },
        ),
        Effect::staged(
            When::WouldLeave,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                stages: &DIABOROMON_SURVIVE_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static ARATA: CardDef = CardDef {
        number: "T-ARATA",
        name: "真田アラタ",
        card_type: CardType::Tamer,
        colors: &[Color::Black],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static CSCARD: CardDef = CardDef {
        number: "T-CS",
        name: "Csmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::CS],
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A [Diaboromon]-named carrier top + an ally [Diaboromon] to sacrifice.
    static DIABORO: CardDef = CardDef {
        number: "T-DIA",
        name: "ディアボロモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: reveal 3 → add the Arata + the [CS] card, return the filler to the deck bottom.
    #[test]
    fn on_play_adds_arata_and_trait_card() {
        let reg = Registry::new(vec![&CARD, &ARATA, &CSCARD, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].hand = vec!["BT22-053".into()];
        // tail = top: revealed top 3 = ARATA(o0), CSCARD(o1), FILL(o2).
        g.players[0].deck = vec!["T-FILL".into(), "T-CS".into(), "T-ARATA".into()];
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
                DecisionKind::ChooseRevealedRoles { roles, .. } => {
                    e.answer_choice(greedy_role_answer(&roles))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Indices(vec![0])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-ARATA".to_string()),
            "Arata added"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-CS".to_string()),
            "the [CS] card added"
        );
        assert_eq!(
            c.players[0].deck.first().map(|card| card.as_str()),
            Some("T-FILL"),
            "rest to deck bottom"
        );
    }

    // Inherited [All Turns] survive: a Diaboromon carrier (Keramon buried) would be deleted, but by
    // deleting another Diaboromon it doesn't leave.
    #[test]
    fn diaboromon_survives_by_deleting_another() {
        // A Main-phase deleter that targets the Diaboromon carrier at iid 1.
        static DEL: CardDef = CardDef {
            number: "T-DEL",
            name: "Delmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            play_cost: CardNumber::new(0),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                            iid: ctx.game.test_reference(1),
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &DIABORO, &DEL]);
        let mut g = Game::new();
        g.turn = 1; // opponent acts (p1 deletes p0's Diaboromon)
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 40;
        // p0's Diaboromon (top) over Keramon (the inherited survive box).
        g.players[0].battle.push(inst(1, &["BT22-053", "T-DIA"]));
        // p0's OTHER Diaboromon (the sacrifice).
        g.players[0].battle.push(inst(2, &["T-DIA"]));
        g.players[1].battle.push(inst(9, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 9 });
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
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "the Diaboromon carrier survived"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the other Diaboromon was deleted as cost"
        );
    }

    // Joint satisfiability (§1-3-2 "as many as possible"): the overlap card (in BOTH roles'
    // candidate sets) is revealed ON TOP of a first-role-only card while the second role has no
    // other candidate. LOAD-BEARING ordering: without the pre-filter the greedy answer takes the
    // overlap card for role 1 and starves role 2 — with it, both adds happen.
    #[test]
    fn overlap_prefilter_keeps_second_role_fillable() {
        static OVERLAP: CardDef = CardDef {
            number: "T-OVL",
            name: "真田アラタ",
            card_type: CardType::Tamer,
            colors: &[Color::Black],
            play_cost: CardNumber::new(2),
            traits: &[crate::TypeTrait::CS],
            ..CardDef::EMPTY
        };
        static AONLY: CardDef = CardDef {
            number: "T-AON",
            name: "真田アラタ",
            card_type: CardType::Tamer,
            colors: &[Color::Black],
            play_cost: CardNumber::new(2),
            ..CardDef::EMPTY
        };
        static FILLX: CardDef = CardDef {
            number: "T-FLX",
            name: "Fillx Testmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &OVERLAP, &AONLY, &FILLX]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 60;
        g.players[0].hand = vec!["BT22-053".into()];
        // tail = top: OVERLAP(o0), AONLY(o1), then filler.
        g.players[0].deck = vec!["T-FLX".into(), "T-AON".into(), "T-OVL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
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
                DecisionKind::ChooseRevealedRoles { roles, .. } => {
                    e.answer_choice(greedy_role_answer(&roles))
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
            c.players[0].hand.iter().any(|x| x == "T-AON"),
            "the first-role-only card fills role 1"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-OVL"),
            "the overlap card is kept for (and added by) role 2"
        );
    }

    // §15-7-2 (Q5599): the other [Diaboromon] can't be deleted by effects, so the survive
    // cost goes unpaid and the carrier is deleted after all.
    #[test]
    fn an_undeletable_diaboromon_lets_the_carrier_be_deleted() {
        static DEL2: CardDef = CardDef {
            number: "T-DEL",
            name: "Delmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            play_cost: CardNumber::new(0),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                            iid: ctx.game.test_reference(1),
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &DIABORO, &DEL2]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT22-053", "T-DIA"]));
        let mut sac = inst(2, &["T-DIA"]);
        sac.buffs_mut().push(Buff::rule(
            BuffKind::Immune(Immunity::DeletionByEffects),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(sac);
        g.players[1].battle.push(inst(9, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 9 });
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
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(guard < 20, "the decision loop terminated");
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 2),
            "the immune [Diaboromon] survived — the cost went unpaid"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "§15-7-2: an unpaid cost buys no prevention — the carrier was deleted"
        );
    }
}
