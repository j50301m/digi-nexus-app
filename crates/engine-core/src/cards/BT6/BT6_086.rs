//! BT6-086 Eosmon（エオスモン） — White Digimon, Lv.6, DP 13000, play cost 13, Mega, [Unknown] type, Unknown.
//! Digivolve: White/Green Lv.5: Cost 5.
//! Effect: [When Digivolving] For each Tamer in play, you may place 1 level 5 or lower [Eosmon] from
//!         your trash at the top of this Digimon's digivolution cards in any order. If you place 2 or
//!         more cards with this effect, delete 1 of your opponent's Digimon.
//!         [Your Turn] For every 3 digivolution cards this Digimon has, it gains ＜Security Attack
//!         +1＞. (This Digimon checks 1 additional security card.)
//! Inherited: (none)
//! Security: (none)

use crate::card_query::catalog::bt6_086 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt6_086::DELETE_PICK;
use crate::decision::prompt::catalog::bt6_086::PLACE_PICK;

/// "a level 5 or lower [Eosmon]" — the trash-placement filter.
fn eosmon_le5(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && query::NAME_EXACT_EOSMON.matches(&d)
        && d.is_level_at_most(5)
}

/// Count every Tamer in play (both sides — "each Tamer in play", §4-3-1 a Tamer is its top card).
fn tamers_in_play(ctx: &Ctx) -> usize {
    let mut n = 0;
    for __seat in 0..2usize {
        for inst in ctx.game.battle(__seat) {
            if top_card_def(ctx.game, ctx.registry, inst.iid()).is_some_and(|d| d.is_tamer()) {
                n += 1;
            }
        }
    }
    n
}

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let tamers = tamers_in_play(ctx);
    if tamers == 0 {
        return Ok(Outcome::Nothing);
    }
    // The level-≤5 [Eosmon] in the trash, as (trash index, card). "you may place 1 … for each Tamer"
    // → up to min(tamers, available) of them; a labeled mass pick (min 0, "up to N").
    let candidates: Vec<(usize, CardId)> = ctx
        .game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(eosmon_le5))
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if candidates.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let max = tamers.min(candidates.len()).min(u8::MAX as usize) as u8;
    let opts: Vec<CardId> = candidates.iter().map(|(_, c)| c.clone()).collect();
    // "up to N" mass pick: labeled, NOT gated (decision-UX rule). Maps the chosen option positions
    // back to the live trash indices.
    let chosen =
        ctx.for_ordered_placement(ctx.pick_from_cards_prompt(opts, 0, max, &PLACE_PICK), &[])?;
    let trash_indices: Vec<usize> = chosen
        .iter()
        .filter_map(|&j| candidates.get(j).map(|(i, _)| *i))
        .collect();
    if trash_indices.is_empty() {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::then_sequence(
        vec![Op::PlaceTrashCardsUnder {
            order: PlacementOrder::Selected,
            player: p,
            host: me,
            indices: trash_indices,
            below_top: true,
        }],
        |ctx, applied| {
            let mut ops = Vec::new();
            if applied.count(0) >= 2
                && let Some(victim) =
                    ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DELETE_PICK)?
            {
                ops.push(Op::Delete { iid: victim });
            }
            Ok(Outcome::Sequence(ops))
        },
    ))
}
pub static CARD: CardDef = CardDef {
    number: "BT6-086",
    name: "エオスモン",
    card_type: CardType::Digimon,
    traits: &[crate::TypeTrait::UNKNOWN],
    attribute: Attribute::Unknown,
    colors: &[Color::White],
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(13000),
    play_cost: CardNumber::new(13),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::White],
            level: Some(5),
            cost: 5,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(5),
            cost: 5,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Counted {
            count: |pctx| {
                pctx.digivolution_count(pctx.self_iid.as_ref()?)
                    .triples()
                    .nonzero()
            },
            grants: &[CountedModifier::SecurityAttack(1)],
        },
    }],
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
            "[When Digivolving] For each Tamer in play, you may place 1 level 5 or lower [Eosmon] from your trash at the top of this Digimon's digivolution cards in any order. If you place 2 or more cards with this effect, delete 1 of your opponent's Digimon.",
            "【進化時】自分と相手のテイマー1体ごとに、自分のトラッシュから、Lv.5以下の「エオスモン」1枚をこのデジモンの進化元の上に好きな順番で置ける。この効果で2枚以上置いたとき、相手のデジモン1体を消滅させる。",
            "【進化時】我方和對方每有1隻馴獸師，從我方廢卡區中，1張Lv.5以下的「厄俄斯獸」依任意順序放置在此數碼寶貝的進化元上面。以此效果放置2張卡片以上時，消滅對方1隻數碼寶貝。",
            "【进化时】我方和对方的场上每有1张驯兽师，可以从我方的废弃区中，将1张等级不高于Lv.5的“厄俄斯兽”自选顺序置于此数码宝贝进化源的最上方。当通过此效果放置了2张或更多的卡牌时，消灭对方的1只数码宝贝。",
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
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.5 [Eosmon] (the trash-placement target + the digivolve source). BT6-086's printed
    // digivolution line is white OR green Lv.5 (Q2965,); this source carries both colours,
    // which trivially satisfies either branch.
    static EOS5: CardDef = CardDef {
        number: "T-EOS5",
        name: "エオスモン",
        card_type: CardType::Digimon,
        colors: &[Color::White, Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        digivolve: &[DigivolveReq {
            colors: &[Color::White],
            level: Some(4),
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
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-TAM",
        name: "Tamermon",
        card_type: CardType::Tamer,
        colors: &[Color::White],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn main_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 6;
        g.next_iid = 30;
        g
    }

    // M3: [When Digivolving] with 2 Tamers in play → place 2 trash [Eosmon] at the TOP of the
    // digivolution cards (directly below the active top) → 2 placed → delete 1 opponent. Drive via a
    // real digivolve onto a Lv.5 Eosmon source.
    #[test]
    fn when_digivolving_places_at_top_and_deletes() {
        let reg = Registry::new(vec![&CARD, &EOS5, &TAMER, &OPP, &FILLER]);
        let mut g = main_game();
        // A Lv.5 Eosmon on the field (the digivolve source for BT6-086, a White/Green Lv.5 line).
        g.players[0].battle.push(inst(1, &["T-EOS5"]));
        g.players[0].battle.push(inst(2, &["T-TAM"])); // Tamer #1
        g.players[1].battle.push(inst(3, &["T-TAM"])); // Tamer #2 (the other side counts too)
        g.players[1].battle.push(inst(4, &["T-OPP"])); // the deletion victim
        g.players[0].hand = vec!["BT6-086".into()]; // the Lv.6 to digivolve into
        g.players[0].deck = vec!["T-FILL".into(); 3]; // §8-1-3 draw
        g.players[0].trash = vec!["T-EOS5".into(), "T-EOS5".into()]; // 2 trash [Eosmon] (≤5)
        let mut e = Engine::new(g, &reg);
        let mut r = crate::cards::common::act_with_placement_order(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
        );
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                // the trash-placement mass pick (pick both)
                DecisionKind::ChooseCards { options, .. } if options.len() == 2 => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices(vec![0, 1]),
                    )
                }
                // the delete pick (the sole opponent Digimon)
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&4) => {
                    assert!(
                        e.game().players[0].trash.is_empty(),
                        "actual sources placed first"
                    );
                    assert_eq!(
                        e.game().players[0]
                            .battle
                            .iter()
                            .find(|i| i.iid == 1)
                            .unwrap()
                            .stack()
                            .len(),
                        4
                    );
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Iids(vec![4]))
                }
                DecisionKind::ChooseMode { .. } => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Number(0))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Number(options.len() as i32),
                    )
                }
                _ => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Iids(vec![]))
                }
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host alive");
        // Stack: [T-EOS5 (original under), placed1, placed2, BT6-086 (active top)] — the two placed
        // cards sit directly BELOW the active top (M3 below_top), so the top is still BT6-086.
        assert_eq!(
            host.stack_top().map(String::as_str),
            Some("BT6-086"),
            "top is Eosmon Lv.6"
        );
        assert_eq!(
            host.stack().iter().filter(|x| *x == "T-EOS5").count(),
            3,
            "2 placed [Eosmon] + the 1 original source under-card"
        );
        // The 2 placed cards are at positions just below the top (indices len-3, len-2).
        let n = host.stack().len();
        assert_eq!(
            host.stack().get(n - 2).map(String::as_str),
            Some("T-EOS5"),
            "placed directly below top"
        );
        assert!(
            c.players[0].trash.is_empty(),
            "both trash [Eosmon] left the trash"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 4),
            "opponent Digimon deleted (2 placed)"
        );
    }

    // Only 1 placed (1 Tamer) → NO deletion (needs ≥2 placed).
    #[test]
    fn one_placed_does_not_delete() {
        let reg = Registry::new(vec![&CARD, &EOS5, &TAMER, &OPP, &FILLER]);
        let mut g = main_game();
        g.players[0].battle.push(inst(1, &["T-EOS5"]));
        g.players[0].battle.push(inst(2, &["T-TAM"])); // only 1 Tamer
        g.players[1].battle.push(inst(4, &["T-OPP"]));
        g.players[0].hand = vec!["BT6-086".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[0].trash = vec!["T-EOS5".into(), "T-EOS5".into()];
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
                // max is 1 (1 Tamer) → options listed but only 1 may be chosen.
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            e.committed().players[1].battle.iter().any(|i| i.iid == 4),
            "only 1 placed → no deletion"
        );
    }

    // [Your Turn] scaling: 6 digivolution cards → +2 ＜Security Attack＞ (6 / 3); 3 → +1; 2 → none.
    #[test]
    fn security_attack_scales_per_three_digivolution_cards() {
        let reg = Registry::new(vec![&CARD, &EOS5, &FILLER]);
        let mut g = main_game();
        // 6 under-cards + the top = 7-card stack → 6 / 3 = +2.
        g.players[0].battle.push(inst(
            1,
            &[
                "T-FILL", "T-FILL", "T-FILL", "T-FILL", "T-FILL", "T-FILL", "BT6-086",
            ],
        ));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::SecurityAttack(2)),
            "6 under-cards → +2"
        );
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::SecurityAttack(3)),
            "exactly +2, not +3"
        );

        // 2 under-cards → 2 / 3 = 0 → no bonus.
        let mut g2 = main_game();
        g2.players[0]
            .battle
            .push(inst(1, &["T-FILL", "T-FILL", "BT6-086"]));
        assert!(
            !crate::has_keyword(&g2, &reg, 1, Property::SecurityAttack(1)),
            "2 under-cards → below the every-3 threshold → no bonus"
        );
    }

    // On the OPPONENT's turn the [Your Turn] scaling is off.
    #[test]
    fn security_attack_off_on_opponent_turn() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = main_game();
        g.turn = 1; // opponent's turn
        g.players[0]
            .battle
            .push(inst(1, &["T-FILL", "T-FILL", "T-FILL", "BT6-086"]));
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::SecurityAttack(1)),
            "no bonus on the opponent's turn"
        );
    }
}
