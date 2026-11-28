//! EX9-074 Kimeramon.
//! digimon; white; play cost 10; level 5; DP 10000.
//! Traits: Composite, DM, Ver.3.
//! Form: Ultimate. Attribute: Data.
//! Digivolve:
//! any color Lv.4: Cost 5.
//! Effect:
//! ＜Rush＞ ＜Security A. +1＞[On Play] [When Digivolving] You may place 1 level 4 or lower [DM] trait Digimon card from your trash as this Digimon's top digivolution card. Then, delete 1 of your opponent's Digimon with the same color as any of this Digimon's digivolution cards. If this Digimon has 6 or more colors in its digivolution cards, instead delete 1 of each of your opponent's Digimon with different colors.[All Turns] This Digimon gets +1000 DP for each color in its digivolution cards.
//! [Special Play Condition] Assembly -7: 7 level 4 [DM] trait Digimon cards w/different namesWhen this would be played, by placing the specified cards from the trash under it, reduce the play cost.
//! Inherited:
//! None.
//! Security:
//! None.

use crate::cards::prelude::*;

const ALL_COLORS: [Color; 7] = [
    Color::Red,
    Color::Blue,
    Color::Yellow,
    Color::Green,
    Color::Black,
    Color::Purple,
    Color::White,
];

/// A level-4-or-lower [DM] trait Digimon card (the trash placement candidate).
fn placeable_dm(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_level().matches(|l| l <= 4)
        && crate::card_query::catalog::ex9_074::TRAIT_EXACT_1.matches(&d)
}

/// The non-level criteria of the Assembly material slot.
fn assembly_lv4_dm(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && crate::card_query::catalog::ex9_074::TRAIT_EXACT_1.matches(&d)
}
use crate::decision::prompt::catalog::ex9_074::DELETE_ONE;
use crate::decision::prompt::catalog::ex9_074::DELETE_PER_COLOR;
use crate::decision::prompt::catalog::ex9_074::PLACE_PICK;

fn on_play_when_dig(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "You may place 1 ≤Lv4 [DM] trash Digimon as this Digimon's TOP digivolution card."
    {
        let trash_cands: Vec<(usize, CardId)> = ctx
            .game
            .trash(ctx.controller)
            .iter()
            .enumerate()
            .filter(|(_, c)| ctx.registry.get(c).is_some_and(placeable_dm))
            .map(|(i, c)| (i, c.clone()))
            .collect();
        if !trash_cands.is_empty() {
            let opts: Vec<CardId> = trash_cands.iter().map(|(_, c)| c.clone()).collect();
            if let Some(&pick) = ctx.pick_from_cards_prompt(opts, 0, 1, &PLACE_PICK)?.first()
                && let Some((idx, _card)) = trash_cands.get(pick).cloned()
            {
                return Ok(Outcome::then_sequence(
                    vec![Op::PlaceTrashCardsUnder {
                        order: PlacementOrder::Choose,
                        player: ctx.controller,
                        host: me.clone(),
                        indices: vec![idx],
                        below_top: true, // "as this Digimon's TOP digivolution card"
                    }],
                    move |ctx, _| delete_by_under_colors(ctx, me),
                ));
            }
        }
    }
    delete_by_under_colors(ctx, me)
}

fn delete_by_under_colors(ctx: &Ctx, me: Iid) -> RunResult {
    let mut ops: Vec<Op> = Vec::new();
    let dvc_colors = colors_under(ctx.game, ctx.registry, me);
    let opp = ctx.all_digimons(Filter::opponent_digimon());
    if dvc_colors.len() >= 6 {
        // ≥6 colours: delete 1 opponent Digimon of EACH colour, distinct instances, whenever possible.
        let mut chosen: Vec<Iid> = Vec::new();
        let mut batch_targets = Vec::new();
        for color in ALL_COLORS {
            let cands: Vec<Iid> = opp
                .iter()
                .filter(|&iid| !chosen.contains(iid))
                .filter(|&iid| {
                    ctx.game
                        .effective_colors(ctx.registry, iid)
                        .contains(&color)
                })
                .cloned()
                .collect();
            if cands.is_empty() {
                continue;
            }
            if let Some(target) = ctx
                .pick_from_iids_prompt(cands, 1, 1, &DELETE_PER_COLOR)?
                .into_iter()
                .next()
            {
                chosen.push(target.clone());
                batch_targets.push(target);
            }
        }
        ops.extend(
            Simultaneous::Delete {
                targets: batch_targets,
            }
            .into_ops(),
        );
    } else if !dvc_colors.is_empty() {
        // <6 colours: delete 1 opponent Digimon sharing ANY of the digivolution-card colours.
        let cands: Vec<Iid> = opp
            .iter()
            .filter(|&iid| {
                ctx.game
                    .effective_colors(ctx.registry, iid)
                    .iter()
                    .any(|c| dvc_colors.contains(c))
            })
            .cloned()
            .collect();
        if !cands.is_empty()
            && let Some(target) = ctx
                .pick_from_iids_prompt(cands, 1, 1, &DELETE_ONE)?
                .into_iter()
                .next()
        {
            ops.push(Op::Delete { iid: target });
        }
    }
    if ops.is_empty() {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(ops))
}

pub static CARD: CardDef = CardDef {
    number: "EX9-074",
    name: "キメラモン",
    card_type: CardType::Digimon,
    form: Form::Ultimate,
    colors: &[Color::White],
    attribute: Attribute::Data,
    level: CardNumber::new(5),
    dp: CardNumber::new(10000),
    play_cost: CardNumber::new(10),
    // "Multicolor 5 from Lv.4" — a Lv.4 of any colour, cost 5.
    digivolve: &[DigivolveReq {
        level: Some(4),
        cost: 5,
        ..DigivolveReq::EMPTY
    }],
    traits: &[
        crate::TypeTrait::COMPOSITE,
        crate::TypeTrait::DM,
        crate::TypeTrait::VER_3,
    ],
    properties: &[Property::Rush, Property::SecurityAttack(1)],
    assembly: Some(AssemblyReq {
        discount: 7,
        materials: AssemblyMaterials::Slots(&[AssemblySlot {
            level: Some(4),
            is: assembly_lv4_dm,
            count: 7,
        }]),
        distinct_names: true,
    }),
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0, 1],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play] [When Digivolving]",
            "【登場時】【進化時】",
            "【登場時】【進化時】",
            "【登场时】【进化时】",
        )),
        text: PromptText::new(
            "[On Play] [When Digivolving] You may place 1 level 4 or lower [DM] trait Digimon card from your trash as this Digimon's top digivolution card. Then, delete 1 of your opponent's Digimon with the same color as any of this Digimon's digivolution cards. If this Digimon has 6 or more colors in its digivolution cards, instead delete 1 of each of your opponent's Digimon with different colors.",
            "【登場時】【進化時】自分のトラッシュから、特徴に「DM」を持つLv.4以下のデジモンカード1枚をこのデジモンの進化元の上に置ける。その後、このデジモンの進化元と同じ色の相手のデジモン1体を消滅させる。このデジモンの進化元が6色以上なら、代わりに色の異なる相手のデジモン1体ずつを消滅させる。",
            "【登場時】【進化時】從我方廢卡區中，可將1張擁有「DM」特徵Lv.4以下的數碼寶貝卡放置在此數碼寶貝的進化元上面。之後，消滅對方1隻與此數碼寶貝的進化元顏色相同的數碼寶貝。若此數碼寶貝的進化元有6色以上，則替換成消滅對方顏色不同的數碼寶貝各1隻。",
            "【登场时】【进化时】可以从我方的废弃区中，将1张拥有“DM”特征且等级不高于Lv.4的数码宝贝卡牌置于此数码宝贝的进化源最上方。此后，消灭对方1只与此数码宝贝进化源颜色相同的数码宝贝。若此数码宝贝进化源的颜色为6种或更多，则改为消灭对方颜色不同的数码宝贝各1只。",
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
                run: |ctx| on_play_when_dig(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_when_dig(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Counted {
            count: |pctx| {
                Some(pctx.count_colors(&colors_under(
                    pctx.game,
                    pctx.registry,
                    pctx.self_iid.as_ref()?,
                )))
            },
            grants: &[CountedModifier::Dp(1000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static RED: CardDef = CardDef {
        number: "T-R",
        name: "Redmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static BLUE: CardDef = CardDef {
        number: "T-B",
        name: "Bluemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A [DM] Digimon in the trash to place (red).
    static TRASH_DM: CardDef = CardDef {
        number: "T-DMR",
        name: "TrashDm",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::DM],
        ..CardDef::EMPTY
    };

    fn inst_with_under(iid: crate::Iid, top: &str, under: &[&str]) -> Instance {
        let mut stack: Vec<CardId> = under.iter().map(|c| c.to_string()).collect();
        stack.push(top.to_string());
        Instance::new(iid, stack)
    }

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: a bare play has NO pre-existing digivolution cards, so the delete step folds in the
    // OPTIONALLY-placed trash [DM] card's colour (§4-4-2 "TOP digivolution card") — placing the red
    // T-DMR makes dvc colours = {Red}, so the red opponent is a candidate and the blue one is not.
    #[test]
    fn on_play_places_dm_then_deletes_color_match() {
        let reg = Registry::new(vec![&CARD, &RED, &BLUE, &TRASH_DM]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10; // exactly the play cost
        g.next_iid = 30;
        g.players[0].hand = vec!["EX9-074".into()];
        g.players[0].trash = vec!["T-DMR".into()]; // the sole placeable candidate
        g.players[1].battle.push(inst(10, &["T-R"]));
        g.players[1].battle.push(inst(11, &["T-B"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        let mut saw_place = false;
        let mut decision_steps = 0;
        while r == StepResult::AwaitDecision {
            decision_steps += 1;
            assert!(decision_steps <= 32, "decision loop did not advance");
            guard += 1;
            assert!(guard < 30, "pause loop did not converge");
            let d = e.decision().expect("decision").clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => {
                    saw_place = true;
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChooseDigimon { .. } => {
                    assert!(saw_place);
                    assert!(
                        e.game().players[0]
                            .battle
                            .iter()
                            .find(|i| i.stack_top().map(String::as_str) == Some("EX9-074"))
                            .is_some_and(|i| i.stack().iter().any(|c| c == "T-DMR")),
                        "the delete pool is read after the trash card is actually under Kimeramon"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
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
            .find(|i| i.stack_top().map(String::as_str) == Some("EX9-074"))
            .expect("Kimeramon is on the field");
        assert_eq!(
            me.stack(),
            vec!["T-DMR".to_string(), "EX9-074".to_string()],
            "the trash [DM] became the TOP digivolution card"
        );
        assert!(c.players[0].trash.is_empty());
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "deletes the colour-matching (red) opponent"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the blue opponent does not share a digivolution-card colour"
        );
    }

    // [When Digivolving]: same body, driven through a real digivolve — no trash candidate this time,
    // so the place step is skipped, and the delete reads the pre-existing red under-card colour.
    #[test]
    fn when_digivolving_deletes_color_match_from_existing_under_card() {
        static ANY4: CardDef = CardDef {
            number: "T-ANY4",
            name: "Any4mon",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &RED, &BLUE, &ANY4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10; // above the digivolve cost of 5
        g.next_iid = 30;
        // The Lv.4 target already carries a red under-card, so post-digivolve dvc colours = {Red}.
        g.players[0]
            .battle
            .push(inst_with_under(1, "T-ANY4", &["T-R"]));
        g.players[0].hand = vec!["EX9-074".into()];
        g.players[0].deck = vec!["T-R".into()]; // §8-1-3 bonus draw
        g.players[1].battle.push(inst(10, &["T-R"]));
        g.players[1].battle.push(inst(11, &["T-B"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Iids(vec![10])], // no trash candidate ⇒ the place gate is never asked
        );
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "deletes the colour-matching (red) opponent"
        );
        assert!(c.players[1].battle.iter().any(|i| i.iid == 11));
    }

    // +DP per colour in digivolution cards (2 distinct-colour under-cards → +2000).
    #[test]
    fn dp_per_color() {
        let reg = Registry::new(vec![&CARD, &RED, &BLUE]);
        let mut g = Game::new();
        g.players[0]
            .battle
            .push(inst_with_under(1, "EX9-074", &["T-R", "T-B"]));
        assert_eq!(crate::effective_dp(&g, &reg, 1), 10000 + 2000);
    }

    // Assembly -7 with distinct_names + the EX9-062 treat-as-Lv4 slot predicate.
    #[test]
    fn assembly_declares_distinct_names() {
        let req = CARD.assembly.as_ref().expect("assembly");
        assert!(req.distinct_names, "7 cards w/different names");
        assert_eq!(req.discount, 7);
        // EX9-062 (printed Lv.5) is accepted as a Lv.4 [DM] assembly material.
        static SKULL: CardDef = CardDef {
            number: "EX9-062",
            name: "スカルグレイモン",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(5),
            dp: CardNumber::new(7000),
            play_cost: CardNumber::new(7),
            traits: &[crate::TypeTrait::DM],
            ..CardDef::EMPTY
        };
        assert!(
            assembly_lv4_dm(LiveCard::loose(&SKULL)),
            "EX9-062 treated as Lv.4 [DM]"
        );
    }
}
