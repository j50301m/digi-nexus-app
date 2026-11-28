//! EX7-044 Gigadramon（ギガドラモン） — Black Digimon, Lv.5, DP 7000, play cost 7, Ultimate, Virus, [Cyborg].
//! Digivolve: Black Lv.4: Cost 3.
//!   PLUS [Special Digivolution Condition] [Digivolve] Lv.4 w/[Three Musketeers] in text: Cost 3.
//! [Effect]
//!   [On Play] [When Digivolving] Reveal the top 4 cards of your deck. Place 1 Option card with the
//!     [Three Musketeers] trait among them as this Digimon's bottom digivolution card. Return the rest
//!     to the top or bottom of the deck. If this effect placed, delete 1 of your opponent's Digimon or
//!     Tamers with a play cost of 3 or less.
//! [Inherited] ＜Collision＞ (During this Digimon's attack, give all of your opponent's Digimon
//!   ＜Blocker＞, and the opponent blocks if able.)
//! [Security] (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex7_044::DELETE_PICK;
use crate::decision::prompt::catalog::ex7_044::PLACE_PICK;

/// A [Three Musketeers] trait Option card (the placeable-among-revealed predicate).
fn musketeer_option(d: &impl CardTraits) -> bool {
    d.is_option_card() && crate::card_query::catalog::ex7_044::TRAIT_EXACT_1.matches(&d)
}

/// `[On Play]`/`[When Digivolving]`: reveal 4, place 1 [3M] Option under self (bottom), rest to deck
/// top/bottom; if placed, delete 1 opponent Digimon-or-Tamer with play cost ≤3.
fn reveal_place_delete(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::then_sequence(
        vec![Op::BeginReveal {
            player: ctx.controller,
            n: 4,
        }],
        move |ctx, applied| match applied.reveal_batch(0) {
            Some(batch) => route_reveal(ctx, batch, me),
            None => Ok(Outcome::Nothing),
        },
    ))
}

fn route_reveal(ctx: &Ctx, batch: RevealBatch, me: Iid) -> RunResult {
    let reveal = ctx.revealed(&batch.clone());
    // Placement is mandatory when a candidate exists.
    let chosen_off: Option<DeckOffset> =
        pick_cards_from_revealed_where(ctx, &reveal, musketeer_option, 1, 1, &PLACE_PICK)?
            .first()
            .copied();
    let Some(off) = chosen_off else {
        return return_reveal_then_delete(ctx, batch, false);
    };
    Ok(Outcome::then_sequence(
        vec![Op::PlaceRevealedUnder {
            batch: batch.clone(),
            offsets: vec![off],
            host: me,
            below_top: false,
        }],
        move |ctx, applied| return_reveal_then_delete(ctx, batch, applied.count(0) > 0),
    ))
}

fn return_reveal_then_delete(ctx: &Ctx, batch: RevealBatch, placed: bool) -> RunResult {
    let route = return_owned_revealed_top_or_bottom_op(ctx, batch)?;
    Ok(Outcome::then_sequence(vec![route], move |ctx, _| {
        delete_after_return(ctx, placed)
    }))
}

fn delete_after_return(ctx: &Ctx, placed: bool) -> RunResult {
    if !placed {
        return Ok(Outcome::Nothing);
    }
    let opp = 1 - ctx.controller;
    let targets: Vec<Iid> = ctx
        .game
        .battle(opp)
        .filter_map(|inst| {
            top_card_def(ctx.game, ctx.registry, inst.iid())
                .is_some_and(|d| (d.is_digimon() || d.is_tamer()) && d.is_play_cost_at_most(3))
                .then_some(inst.iid())
        })
        .collect();
    if targets.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(target) = ctx
        .pick_from_iids_prompt(targets, 1, 1, &DELETE_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Delete { iid: target }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX7-044",
    name: "ギガドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.4 w/[Three Musketeers] in text: Cost 3 (`in_text`).
        DigivolveReq {
            level: Some(4),
            cost: 3,
            in_text: Some(TextToken::ThreeMusketeers),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::CYBORG],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0, 1],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play] [When Digivolving]",
            "【登場時】【進化時】",
            "【登場時】【進化時】",
            "【登场时】【进化时】",
        )),
        text: PromptText::new(
            "[On Play] [When Digivolving] Reveal the top 4 cards of your deck. Place 1 Option card with the [Three Musketeers] trait among them as this Digimon's bottom digivolution card. Return the rest to the top or bottom of the deck. If this effect placed, delete 1 of your opponent's Digimon or Tamers with a play cost of 3 or less.",
            "【登場時】【進化時】自分のデッキの上から4枚オープンする。その中の特徴に「三銃士」を持つオプションカード1枚をこのデジモンの進化元の下に置く。残りはデッキの上か下だけに戻す。この効果で置いたなら、登場コスト3以下の相手のデジモン/テイマー1体を消滅させる。",
            "【登場時】【進化時】從我方卡組最上面翻開4張卡片。將其中1張擁有「三槍手」特徵的行動卡放置在此數碼寶貝的進化元下面。其餘卡片只放回卡組上面或下面。若以此效果放置卡片，消滅對方1隻登場消耗值3以下的數碼寶貝/馴獸師。",
            "【登场时】【进化时】翻开我方卡组最上方的4张卡牌。将其中1张拥有“三枪手”特征的选项卡牌置于此数码宝贝的进化源最下方。剩余的卡牌仅放回到卡组最上方或最下方。若通过此效果放置了卡牌，则消灭对方1只登场费用不高于3的数码宝贝/驯兽师。",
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
                run: |ctx| reveal_place_delete(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| reveal_place_delete(ctx),
            },
        ),
    ],
    // [Inherited] ＜Collision＞ — role-scoped keyword grant (live only while buried under a host).
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Collision)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static M_OPT: CardDef = CardDef {
        number: "T-MOPT",
        name: "Musketeer Option",
        card_type: CardType::Option,
        colors: &[Color::Black],
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::THREE_MUSKETEERS],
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
    static REST_A: CardDef = CardDef {
        number: "T-REST-A",
        name: "Rest A",
        card_type: CardType::Digimon,
        ..CardDef::EMPTY
    };
    static REST_B: CardDef = CardDef {
        number: "T-REST-B",
        name: "Rest B",
        card_type: CardType::Digimon,
        ..CardDef::EMPTY
    };
    static REST_C: CardDef = CardDef {
        number: "T-REST-C",
        name: "Rest C",
        card_type: CardType::Digimon,
        ..CardDef::EMPTY
    };
    static SENTINEL: CardDef = CardDef {
        number: "T-SENTINEL",
        name: "Sentinel",
        card_type: CardType::Digimon,
        ..CardDef::EMPTY
    };
    static SMALL: CardDef = CardDef {
        number: "T-SMALL",
        name: "Smallmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static BIG: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // A plain black Lv.4 digivolve base: NOT [Three Musketeers]-in-text, so only the printed line
    // fits and the engine never has to ask which cost to pay.
    static BLACK4: CardDef = CardDef {
        number: "T-B4",
        name: "Blackfourmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn reg() -> Registry {
        Registry::new(vec![
            &CARD, &M_OPT, &FILL, &REST_A, &REST_B, &REST_C, &SENTINEL, &SMALL, &BIG, &BLACK4,
        ])
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 60;
        g
    }

    // Inherited ＜Collision＞: live only while Gigadramon sits as a digivolution card under a host.
    #[test]
    fn inherited_collision_when_buried() {
        static HOST: CardDef = CardDef {
            number: "T-HOST",
            name: "Hostmon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(6),
            dp: CardNumber::new(11000),
            play_cost: CardNumber::new(11),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &HOST]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX7-044", "T-HOST"]));
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::Collision,
            true,
        );
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Collision),
            "the buried Gigadramon grants ＜Collision＞ to its host"
        );
    }

    // [On Play]: reveal 4 (one [3M] Option + fillers), place the Option under this Digimon as its
    // BOTTOM digivolution card, return the rest, then delete the ≤3-cost opponent (the cost-12 one
    // is not a candidate).
    #[test]
    fn reveal_places_option_then_deletes_small_opponent() {
        let reg = reg();
        let mut g = base_game();
        g.memory = 9; // play cost 7
        // The deck's TAIL is its top, so these four are the reveal, Option included.
        g.players[0].deck = vec![
            "T-FILL".into(),
            "T-FILL".into(),
            "T-FILL".into(),
            "T-MOPT".into(),
        ];
        g.players[0].hand = vec!["EX7-044".into()];
        g.players[1].battle.push(inst(20, &["T-SMALL"])); // play cost 3
        g.players[1].battle.push(inst(21, &["T-BIG"])); // play cost 12
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[
                Answer::Indices(vec![0]), // the lone [3M] Option among the revealed
                Answer::RoleIndices(vec![vec![], vec![0, 1, 2]]),
                Answer::Iids(vec![20]),
            ],
        );
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().is_some_and(|t| t == "EX7-044"))
            .expect("Gigadramon is on the field");
        assert_eq!(
            me.stack(),
            ["T-MOPT", "EX7-044"],
            "the Option went under as the BOTTOM digivolution card"
        );
        assert!(
            c.players[1].battle.iter().all(|i| i.iid != 20),
            "the play-cost-3 opponent was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 21),
            "the play-cost-12 opponent was never a candidate"
        );
        assert_eq!(c.players[0].deck.len(), 3, "the rest went back to the deck");
        assert!(
            c.players[0].hand.is_empty(),
            "the reveal left nothing in hand"
        );
        assert_eq!(c.memory, 9 - 7);
    }

    // Each remaining owned slot chooses its own deck end; the unrevealed sentinel stays between them.
    #[test]
    fn return_rest_routes_each_revealed_card_independently() {
        let reg = reg();
        let mut g = base_game();
        g.memory = 9;
        g.players[0].deck = vec![
            "T-SENTINEL".into(),
            "T-REST-A".into(),
            "T-REST-B".into(),
            "T-REST-C".into(),
            "T-MOPT".into(),
        ];
        g.players[0].hand = vec!["EX7-044".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[
                Answer::Indices(vec![0]),
                Answer::RoleIndices(vec![vec![0, 2], vec![1]]),
            ],
        );
        assert_eq!(
            e.committed().players[0].deck,
            vec!["T-REST-B", "T-SENTINEL", "T-REST-A", "T-REST-C"],
            "the bottom choice, unrevealed deck, and top choices retain distinct destinations"
        );
    }

    #[test]
    fn placement_precedes_rest_and_rest_precedes_delete() {
        let reg = reg();
        let mut g = base_game();
        g.memory = 9;
        g.players[0].deck = vec![
            "T-FILL".into(),
            "T-FILL".into(),
            "T-FILL".into(),
            "T-MOPT".into(),
        ];
        g.players[0].hand = vec!["EX7-044".into()];
        g.players[1].battle.push(inst(20, &["T-SMALL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        assert_eq!(r, StepResult::AwaitDecision);
        r = e.answer_choice(Answer::Indices(vec![0]));
        assert_eq!(r, StepResult::AwaitDecision);
        assert!(matches!(
            &e.decision().expect("rest route").kind,
            DecisionKind::ChooseRevealedRoles { .. }
        ));
        assert_eq!(
            e.game().players[0].battle[0].stack(),
            ["T-MOPT".to_string(), "EX7-044".to_string()],
            "the Option is under Gigadramon before the first rest decision"
        );
        assert!(
            e.game().players[0].hand.is_empty(),
            "no hand waypoint is used"
        );
        assert_eq!(
            e.game().players[0].deck.len(),
            0,
            "the remaining revealed cards are still held, not yet returned"
        );
        r = e.answer_choice(Answer::RoleIndices(vec![vec![], vec![0, 1, 2]]));
        assert_eq!(r, StepResult::AwaitDecision);
        assert_eq!(
            e.game().players[0].deck.len(),
            3,
            "the rest returned before deletion"
        );
        assert!(
            e.game().players[1].battle.iter().any(|i| i.iid == 20),
            "the opponent target remains until its delete decision"
        );
        assert!(matches!(
            &e.decision().expect("delete pick").kind,
            DecisionKind::ChooseDigimon { .. }
        ));
        r = e.answer_choice(Answer::Iids(vec![20]));
        assert_eq!(r, StepResult::Idle);
    }

    // Regression: "play cost 3 or lower" is the target's CURRENT play cost (N2, Q2647 —
    // a `Modifier::PlayCost` on the instance folds in). The printed-12 foe under a −9 buff costs 3
    // NOW and is the sole candidate. (The printed read saw 12 and offered nothing.)
    #[test]
    fn delete_target_is_judged_by_its_current_play_cost() {
        let reg = reg();
        let mut g = base_game();
        g.memory = 9;
        g.players[0].deck = vec![
            "T-FILL".into(),
            "T-FILL".into(),
            "T-FILL".into(),
            "T-MOPT".into(),
        ];
        g.players[0].hand = vec!["EX7-044".into()];
        let mut big = inst(21, &["T-BIG"]); // printed 12
        big.buffs_mut().push(Buff::rule(
            BuffKind::PlayCost(-9),
            crate::DurationData::Permanent,
        ));
        g.players[1].battle.push(big);
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[
                Answer::Indices(vec![0]),
                Answer::RoleIndices(vec![vec![], vec![0, 1, 2]]),
                Answer::Iids(vec![21]),
            ],
        );
        assert!(
            e.committed().players[1].battle.iter().all(|i| i.iid != 21),
            "cost 12 − 9 = 3 NOW ⇒ deleted"
        );
    }

    // The same body on the [When Digivolving] side (the plain black Lv.4 line, cost 3).
    #[test]
    fn when_digivolving_places_option_then_deletes() {
        let reg = reg();
        let mut g = base_game();
        g.memory = 9;
        // The tail is drawn by §8-1-3 first, so the Option is one card deeper.
        g.players[0].deck = vec![
            "T-FILL".into(),
            "T-FILL".into(),
            "T-FILL".into(),
            "T-MOPT".into(),
            "T-FILL".into(),
        ];
        g.players[0].battle.push(inst(1, &["T-B4"]));
        g.players[0].hand = vec!["EX7-044".into()];
        g.players[1].battle.push(inst(20, &["T-SMALL"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[
                Answer::Indices(vec![0]),
                Answer::RoleIndices(vec![vec![], vec![0, 1, 2]]),
                Answer::Iids(vec![20]),
            ],
        );
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .map(|i| i.stack()),
            Some(vec![
                "T-MOPT".to_string(),
                "T-B4".to_string(),
                "EX7-044".to_string()
            ]),
            "the Option is the BOTTOM digivolution card, below the base"
        );
        assert!(c.players[1].battle.is_empty());
        assert_eq!(c.memory, 9 - 3, "the black Lv.4 line");
    }

    // No [3M] Option among the four: nothing is placed, so the "if this effect placed" delete never
    // happens — and no pick about it is raised. The rest still gets its top-or-bottom question.
    #[test]
    fn no_option_revealed_no_place_no_delete() {
        let reg = reg();
        let mut g = base_game();
        g.memory = 9;
        g.players[0].deck = vec!["T-FILL".into(); 4];
        g.players[0].hand = vec!["EX7-044".into()];
        g.players[1].battle.push(inst(20, &["T-SMALL"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::RoleIndices(vec![vec![], vec![0, 1, 2, 3]])],
        );
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().is_some_and(|t| t == "EX7-044"))
            .expect("Gigadramon is on the field");
        assert_eq!(me.stack().len(), 1, "nothing was placed underneath");
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 20),
            "no placement, no delete"
        );
        assert_eq!(c.players[0].deck.len(), 4);
    }
}
