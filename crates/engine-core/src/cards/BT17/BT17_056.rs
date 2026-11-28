//! BT17-056 Locomon（ロコモン） — Digimon / Black / Lv.5 / DP 7000 / play 7 / Ultimate / Data / [Machine].
//! Digivolve: Black Lv.4: Cost 3.
//! [Effect] [All Turns] [Once Per Turn] When an attack target is switched, reveal the top 3 cards of
//!     your deck. Place 1 [Parasitemon] or 1 level 5 or lower black Digimon card among them as this
//!     Digimon's bottom digivolution card. Trash the rest.
//!   [All Turns] When one of your Digimon's effects adds to this Digimon's digivolution cards, this
//!     Digimon may digivolve into [GroundLocomon] in the hand without paying the cost.
//! [Inherited] [Your Turn] While this Digimon has the [Machine] trait, it gains ＜Collision＞.
//! [Security] (none)

use crate::card_query::catalog::bt17_056 as query;
use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt17_056::GROUP_PARASITE_OR_BLACK_LE5;

use crate::decision::prompt::catalog::bt17_056::DIGIVOLVE_GATE;
use crate::decision::prompt::catalog::bt17_056::DIGIVOLVE_PICK;
use crate::decision::prompt::catalog::bt17_056::PLACE_PICK;

/// A [Parasitemon] card OR a Lv≤5 black Digimon card (the reveal-place predicate).
fn parasitemon_or_black_le5(d: &impl CardFacts) -> bool {
    if !d.is_digimon_card() {
        return false;
    }
    d.matches_name(&query::NAME_EXACT_1)
        || (d.printed_colors().contains(&Color::Black) && d.is_level_at_most(5))
}

fn on_target_switched(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::reveal(
        ctx.controller,
        3,
        RevealRemainder::Trash,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            let eligible = revealed_offsets_where(&reveal, parasitemon_or_black_le5);
            let chosen = if eligible.is_empty() {
                Vec::new()
            } else {
                ctx.pick_grouped_from_revealed_prompt(
                    &reveal,
                    vec![RevealGroup {
                        label: GroupLabel::Text(GROUP_PARASITE_OR_BLACK_LE5.clone()),
                        eligible,
                        min: 1,
                        max: 1,
                    }],
                    &PLACE_PICK,
                )?
            };
            let mut ops = Vec::new();
            if !chosen.is_empty() {
                ops.push(Op::PlaceRevealedUnder {
                    batch: batch.clone(),
                    offsets: chosen,
                    host: me,
                    below_top: false,
                });
            }
            ops.push(Op::TrashRevealed { batch });
            Ok(Outcome::Sequence(ops))
        },
    ))
}

fn on_stack_added(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "When one of YOUR Digimon's effects adds to THIS Digimon's digivolution cards" — self-scoped.
    match ctx.event.clone() {
        Event::UnderPlaced {
            host, ref origin, ..
        } if host == me && origin.by_digimon_effect(ctx.controller) => {}
        _ => return Ok(Outcome::Nothing),
    }
    // Free digivolution waives payment, not the normal requirements.
    let cands: Vec<usize> = ctx.effect_digivolve_candidates(
        &me,
        CardZone::Hand,
        &crate::effect_evolution::catalog::bt17_056::RESPECT.mode(),
        LineScope::PrintedRequirements,
        None,
        &|d| d.printed_card_type() == CardType::Digimon && query::NAME_EXACT_2.matches(&d),
    );
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&DIGIVOLVE_GATE, |ctx| {
        let opts: Vec<CardId> = cands
            .iter()
            .filter_map(|&i| ctx.game.own_hand().get(i).cloned())
            .collect();
        let Some(&pos) = ctx
            .pick_from_cards_prompt(opts, 1, 1, &DIGIVOLVE_PICK)?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some(&hand_index) = cands.get(pos) else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
            controller: ctx.controller,
            target: me,
            hand_index,
            payment: Payment::WithoutPaying,
            requirements: crate::effect_evolution::catalog::bt17_056::RESPECT.mode(),
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// Inherited `[Your Turn]` ＜Collision＞ grant: while the CARRIER's top has [Machine], grant ＜Collision＞.
fn inherited_collision_condition(pctx: &PersistentCtx) -> bool {
    pctx.this_card()
        .is_some_and(|d| crate::card_query::catalog::bt17_056::TRAIT_EXACT_1.matches(&d))
}

pub static CARD: CardDef = CardDef {
    number: "BT17-056",
    name: "ロコモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Data,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::MACHINE],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When an attack target is switched, reveal the top 3 cards of your deck. Place 1 [Parasitemon] or 1 level 5 or lower black Digimon card among them as this Digimon's bottom digivolution card. Trash the rest.",
                "【お互いのターン】[ターンに1回]アタックの対象が変更されたとき、自分のデッキの上から3枚オープンする。その中の「パラサイモン」か黒のLv.5以下のデジモンカード1枚をこのデジモンの進化元の下に置く。残りは破棄する。",
                "【雙方回合】［每回合1次］此數碼寶貝的攻擊對象變更時，從我方卡組最上面翻開3張卡片。將其中1張「寄生蟲獸」或黑色Lv.5以下的數碼寶貝卡放置在此數碼寶貝的進化元下面。廢除其餘卡片。",
                "【双方的回合】[每回合1次]当攻击对象被变更时，翻开我方卡组最上方的3张卡牌。将其中1张“寄生兽”或等级不高于Lv.5的黑色数码宝贝卡牌置于此数码宝贝的进化源最下方。剩余的卡牌丢弃。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When one of your Digimon's effects adds to this Digimon's digivolution cards, this Digimon may digivolve into [GroundLocomon] in the hand without paying the cost.",
                "【お互いのターン】自分のデジモンの効果でこのデジモンの進化元が増えたとき、このデジモンを手札の「グランドロコモン」にコストを支払わずに進化できる。",
                "【雙方回合】因我方數碼寶貝效果增加此數碼寶貝的進化元時，此數碼寶貝不需耗費消耗值即可進化成手牌中的「超級火車獸」。",
                "【双方的回合】当此数码宝贝的进化源因我方数码宝贝的效果而增加时，可以不支付费用将此数码宝贝进化成手牌中的“大火车头兽”。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::TargetSwitched,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_target_switched(ctx),
            },
        ),
        Effect::new(
            When::WhenUnderPlaced,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_stack_added(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: inherited_collision_condition,
            grants: &[Modifier::Keyword(Property::Collision)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static GROUNDLOCO: CardDef = CardDef {
        number: "T-GL",
        name: "グランドロコモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        digivolve: &[DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static BLACK5: CardDef = CardDef {
        number: "T-B5",
        name: "Black5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A synthetic actor whose [Main] places iid 2 (a field source) UNDER iid 1 (Locomon) — a
    // field-source `Op::PlaceUnderAsDigivolution` (the placement that emits `Event::UnderPlaced`,
    // firing Locomon's box[1]).
    static PLACER: CardDef = CardDef {
        number: "T-PLACER",
        name: "Placermon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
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
                run: |_ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::PlaceUnderAsDigivolution {
                            source: _ctx.game.test_reference(2),
                            host: _ctx.game.test_reference(1),
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // effect[0] `[All Turns][OPT]` `When::TargetSwitched` (A0 broadcast): ANY attack-target switch
    // reveals the top 3 of Locomon's controller's deck and offers ONLY the [Parasitemon]/Lv≤5-black
    // cards for a mandatory 1-pick, placed as the BOTTOM digivolution card; the rest is trashed.
    // Locomon is a BYSTANDER here (BT12-070 idiom) — a separate attacker draws the block, proving
    // the box fires on ANY switch, not just when Locomon itself is attacking. Driven through
    // `Engine` end to end (attack → block → the reveal's `ChooseGrouped` decision), NOT by calling
    // `on_target_switched` directly — a pure-handler call would never reach the decision/op-apply
    // path at all, which is exactly the gap this test closes.
    #[test]
    fn target_switch_reveals_and_places_eligible_card_at_bottom() {
        // A vanilla attacker/blocker pair, unrelated to Locomon's own predicate, so the switch is
        // clearly caused by someone else's battle.
        static ATTACKER: CardDef = CardDef {
            number: "T-ATK",
            name: "Attackmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(4),
            ..CardDef::EMPTY
        };
        static BLOCKER: CardDef = CardDef {
            number: "T-BLK",
            name: "Blockmon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(4),
            dp: CardNumber::new(1000),
            play_cost: CardNumber::new(4),
            properties: &[Property::Blocker],
            ..CardDef::EMPTY
        };

        let reg = Registry::new(vec![&CARD, &BLACK5, &FILL, &ATTACKER, &BLOCKER]);
        let mut g = Game::new();
        g.turn = 0; // p0 attacks; p1 blocks → the attack target switches
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 6;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT17-056"])); // Locomon: bystander, top of its own stack
        g.players[0].battle.push(inst(2, &["T-ATK"])); // the actual attacker
        g.players[1].battle.push(inst(10, &["T-BLK"])); // p1's <Blocker>

        // Array is deck-bottom-first (offset 0 = the `Vec` TAIL = the deck top): revealed
        // top→bottom is FILL(o0), T-B5(o1, eligible — Black Lv.5), FILL(o2).
        g.players[0].deck = vec!["T-FILL".into(), "T-B5".into(), "T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player,
        });
        assert_eq!(
            r,
            StepResult::AwaitDecision,
            "p1 may block with the ＜Blocker＞"
        );
        r = e.answer_choice(Answer::Iids(vec![10])); // p1 blocks with T-BLK → target switches
        let mut offered: Option<(Vec<CardId>, Vec<PickGroup>)> = None;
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
                DecisionKind::ChooseGrouped {
                    options, groups, ..
                } => {
                    assert!(
                        e.game().players[0].deck.is_empty(),
                        "the public cards are held before choosing"
                    );
                    assert!(e.game().players[0].trash.is_empty());
                    offered = Some((options.clone(), groups.clone()));
                    // Choose the only eligible entry — option index 1 (T-B5).
                    e.answer_choice(Answer::Indices(vec![1]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);

        // What the grouped pick OFFERED: all 3 revealed cards are on screen (as tiles), but the
        // eligible group names only the Black Lv.5 one — the two red Fillmon fillers are shown,
        // not selectable. This is the part a pure-handler test can never observe.
        let (options, groups) = offered.expect("the reveal's ChooseGrouped decision fired");
        assert_eq!(
            options,
            vec![
                "T-FILL".to_string(),
                "T-B5".to_string(),
                "T-FILL".to_string()
            ],
            "revealed top 3 in top-to-bottom order"
        );
        assert_eq!(
            groups.len(),
            1,
            "one count-constrained group (the place-1 requirement)"
        );
        assert_eq!(
            groups[0].label,
            GroupLabel::Text(GROUP_PARASITE_OR_BLACK_LE5.text().clone()),
            "the box's own group label"
        );
        assert_eq!(
            groups[0].eligible,
            vec![1],
            "only the Black Lv.5 card qualifies — neither Fillmon filler does"
        );
        assert_eq!(
            (groups[0].min, groups[0].max),
            (1, 1),
            "mandatory pick of exactly 1"
        );

        // Where the revealed cards actually ended up: the chosen card at the BOTTOM digivolution
        // slot, Locomon still on top, and the two unchosen fillers in the trash (not the placed one).
        assert_eq!(r, StepResult::Idle);
        assert!(
            !e.events().iter().any(|event| matches!(event,
                ClientEvent::Moved { to: Zone::Trash | Zone::Hand, cards, .. }
                    if cards.iter().flatten().any(|card| card == "T-B5")
            )),
            "the selected revealed card moves directly under the host"
        );
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("Locomon on field");
        assert_eq!(
            me.stack_bottom().map(String::as_str),
            Some("T-B5"),
            "the chosen card was placed as the bottom digivolution card"
        );
        assert_eq!(
            me.stack_top().map(String::as_str),
            Some("BT17-056"),
            "Locomon itself stays on top of its own stack"
        );
        assert_eq!(
            c.players[0]
                .trash
                .iter()
                .filter(|x| x.as_str() == "T-FILL")
                .count(),
            2,
            "the rest (both Fillmon fillers) were trashed"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "T-B5"),
            "the placed card never enters the trash"
        );
        assert_eq!(
            c.players[0].deck.len(),
            0,
            "the revealed top 3 were fully consumed (none returned to the deck)"
        );
    }

    // effect[1] direct drive: an effect adds a card under Locomon → it may digivolve into hand
    // GroundLocomon for free. Drive the UnderPlaced trigger via a place op on the sim.
    #[test]
    fn stack_add_offers_digivolve_into_groundlocomon() {
        let reg = Registry::new(vec![&CARD, &GROUNDLOCO, &BLACK5, &FILL, &PLACER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 50;
        // Locomon on the field with a field source to place under it, plus the PLACER actor.
        g.players[0].battle.push(inst(1, &["BT17-056"]));
        g.players[0].battle.push(inst(2, &["T-B5"])); // a field source to place under Locomon
        g.players[0].battle.push(inst(30, &["T-PLACER"]));
        g.players[0].hand = vec!["T-GL".into()];
        g.players[0].deck = vec!["T-FILL".into(); 5];
        let mut e = Engine::new(g, &reg);
        // Activate the PLACER's [Main] → it places iid 2 under Locomon (iid 1) by effect →
        // fires Locomon's WhenUnderPlaced box[1].
        let mut r = e.act(Action::ActivateMain { iid: 30 });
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
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("on field");
        assert_eq!(
            me.stack_top().map(String::as_str),
            Some("T-GL"),
            "Locomon digivolved into [GroundLocomon] from hand (free) after a stack-add"
        );
    }

    // Inherited [Your Turn] ＜Collision＞ granted while the carrier has the [Machine] trait.
    #[test]
    fn inherited_grants_collision_on_your_turn() {
        // A [Machine]-trait Lv.6 top to sit ABOVE the buried BT17-056 (the inherited box is only live
        // while BT17-056 is a digivolution UNDER-card; the grant reads the carrier TOP's traits).
        static MACHINE_TOP: CardDef = CardDef {
            number: "T-MT",
            name: "Machinemon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(6),
            dp: CardNumber::new(12000),
            play_cost: CardNumber::new(12),
            traits: &[crate::TypeTrait::MACHINE],
            ..CardDef::EMPTY
        };
        // A [Machine]-less top to prove the grant lapses when the carrier top lacks [Machine].
        static PLAIN_TOP: CardDef = CardDef {
            number: "T-PT",
            name: "Plainmon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(6),
            dp: CardNumber::new(12000),
            play_cost: CardNumber::new(12),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &MACHINE_TOP, &PLAIN_TOP]);
        let mut g = Game::new();
        g.turn = 0; // the controller's turn → [Your Turn] aura live
        g.phase = Phase::Main;
        g.next_iid = 50;
        // BT17-056 BURIED under a [Machine] top → its inherited box grants ＜Collision＞ to the carrier.
        g.players[0].battle.push(inst(1, &["BT17-056", "T-MT"]));
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::Collision,
            true,
        );
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Collision),
            "the carrier (Machine top) gains ＜Collision＞ from the buried Locomon's inherited box"
        );
        // On the OPPONENT's turn the [Your Turn] scope is off → no grant.
        g.turn = 1;
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::Collision),
            "[Your Turn] inherited grant is inactive on the opponent's turn"
        );
        // A [Machine]-less carrier top → the "while this Digimon has [Machine]" gate fails.
        g.turn = 0;
        g.players[0].battle[0] = inst(1, &["BT17-056", "T-PT"]);
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::Collision),
            "no ＜Collision＞ when the carrier top lacks the [Machine] trait"
        );
    }
}

#[cfg(test)]
mod source_type_regressions {
    use super::*;

    #[test]
    fn an_option_placing_itself_does_not_offer_groundlocomon() {
        let registry = Registry::new(crate::cards::all_cards());
        let mut game = Game::new();
        game.turn = 0;
        game.phase = Phase::Main;
        game.turn_count = 4;
        game.memory = 10;
        game.next_iid = 20;
        game.players[0]
            .battle
            .push(Instance::new(1, vec!["BT17-056".into()]));
        game.players[0].hand = vec!["BT9-109".into(), "BT17-058".into()];
        game.players[0].deck = vec!["ST1-03".into(); 10];
        let mut engine = Engine::new(game, &registry);
        assert_eq!(
            engine.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        let result = engine.answer_choice(Answer::Iids(vec![1]));
        assert_eq!(
            result,
            StepResult::Idle,
            "an Option effect must not offer the Digimon-only evolution"
        );
        assert_eq!(
            engine.committed().players[0].battle[0]
                .stack_top()
                .map(String::as_str),
            Some("BT17-056")
        );
        assert_eq!(
            engine.committed().players[0].hand,
            vec!["BT17-058".to_owned()]
        );
    }
}
