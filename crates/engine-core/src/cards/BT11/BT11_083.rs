//! BT11-083 LadyDevimon（レディーデビモン） — Purple Digimon, Lv.5, DP 6000, play cost 7, Ultimate, [Fallen Angel],
//! Virus.
//! Digivolve: Purple/Yellow Lv.4: Cost 3.
//! Effect: [When Digivolving] You may trash 1 card in your hand. If you do, you may return 1 [Mirei
//!         Mikagura] or 1 card with [Angel], [Archangel], or [Fallen Angel] in its traits from your
//!         trash to your hand.
//!         [Your Turn][Once Per Turn] When you play [Angewomon] or [Mirei Mikagura], gain 1 memory.
//! Inherited: [Opponent's Turn] While you have a yellow Digimon in play, all of your Digimon with
//!            [Angel], [Archangel], or [Fallen Angel] in their traits gain ＜Retaliation＞.
//! Security: (none)
//!
//! Q&A references: Q2107.

use crate::card_query::catalog::bt11_083 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt11_083::RETURN_PICK;
use crate::decision::prompt::catalog::bt11_083::TRASH_GATE;
use crate::decision::prompt::catalog::bt11_083::TRASH_PICK;

fn angel_kin(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::bt11_083::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::bt11_083::TRAIT_EXACT_2.matches(&d)
        || crate::card_query::catalog::bt11_083::TRAIT_EXACT_3.matches(&d)
}

/// A trash return candidate: [Mirei Mikagura] (any card type) OR a card with an Angel-family trait.
fn return_candidate(d: LiveCard<'_>) -> bool {
    query::PRINTED_1.matches(&d) || angel_kin(&d)
}

fn when_digivolving(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    // "You may trash 1 card in your hand." — labeled gate, then the hand pick.
    let hand = ctx.game.own_hand();
    if hand.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&TRASH_GATE, |ctx| {
        let Some(&trash_pos) = ctx
            .pick_from_cards_prompt(hand.to_vec(), 1, 1, &TRASH_PICK)?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        // "If you do": use the actual trash result, without turning this into a By cost.
        Ok(Outcome::then_sequence(
            vec![Op::TrashFromHand {
                player: p,
                indices: vec![trash_pos],
            }],
            |ctx, applied| {
                if applied.count(0) == 0 {
                    return Ok(Outcome::Nothing);
                }
                return_from_trash(ctx)
            },
        ))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// "…you may return 1 [Mirei Mikagura] or 1 [Angel]/[Archangel]/[Fallen Angel]-trait card from
/// your trash to your hand" — the trash is read as it stands after the first trash (Q2107: the
/// just-trashed card is a candidate). Labeled gate, then a mandatory labeled pick.
fn return_from_trash(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(return_candidate))
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
    let Some((index, _)) = ctx
        .pick_from_cards_prompt(opts, 0, 1, &RETURN_PICK)?
        .first()
        .and_then(|&pos| cands.get(pos))
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::MoveToHand {
        player: p,
        zone: CardZone::Trash,
        indices: vec![index],
    }]))
}

/// `[Your Turn][Once Per Turn]` when you play [Angewomon] (a Digimon) → gain 1 memory.
fn on_angewomon_played_trigger(ctx: &Ctx) -> bool {
    ctx.event.digimon_plays().any(|play| {
        if ctx.game.turn() != ctx.controller {
            return false; // [Your Turn]
        }
        let &CardPlayFacts {
            ref iid, player, ..
        } = play.receipt();
        if player != ctx.controller {
            return false;
        }
        if !top_card_def(ctx.game, ctx.registry, iid)
            .is_some_and(|d| d.matches_name(&query::NAME_EXACT_ANGEWOMON))
        {
            return false;
        }
        true
    })
}

fn on_angewomon_played(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

/// `[Your Turn][Once Per Turn]` when you play [Mirei Mikagura] (a Tamer) → gain 1 memory.
fn on_mirei_played_trigger(ctx: &Ctx) -> bool {
    ctx.event.tamer_plays().any(|play| {
        if ctx.game.turn() != ctx.controller {
            return false; // [Your Turn]
        }
        let &CardPlayFacts {
            player, ref iid, ..
        } = play.receipt();
        if player != ctx.controller {
            return false;
        }
        if !top_card_def(ctx.game, ctx.registry, iid)
            .is_some_and(|d| d.matches_name(&query::PRINTED_1))
        {
            return false;
        }
        true
    })
}

/// "All of your [Angel]/[Archangel]/[Fallen Angel] Digimon" — recipient is a field Digimon with an
/// Angel-family trait.
fn angel_field_digimon(d: &FieldCard<'_>) -> bool {
    d.is_digimon() && angel_kin(d)
}

static REACTION: EffectBox = EffectBox {
    turn: TurnScope::YourTurn,
    active_at: EffectLocation::Top,
    uses_per_turn: 1,
    condition: Some(EffectCondition::AtTrigger(|ctx| {
        on_angewomon_played_trigger(ctx) || on_mirei_played_trigger(ctx)
    })),
    run: |ctx| on_angewomon_played(ctx),
};

pub static CARD: CardDef = CardDef {
    number: "BT11-083",
    name: "レディーデビモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::FALLEN_ANGEL],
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
                "[When Digivolving] You may trash 1 card in your hand. If you do, you may return 1 [Mirei Mikagura] or 1 card with [Angel], [Archangel], or [Fallen Angel] in its traits from your trash to your hand.",
                "【進化時】自分の手札1枚を破棄できる。そうしたとき、自分のトラッシュから、「御神楽ミレイ」か特徴に「天使型」か「大天使型」か「堕天使型」を持つカード1枚を手札に戻せる。",
                "【進化時】可以廢除我方手牌1張。同時，從我方廢卡區中，可將1張「御神樂米蕾」或擁有「天使型」或「大天使型」或「墮天使型」特徵的卡片放回手牌。",
                "【进化时】可以丢弃我方的1张手牌。那样做时，可以从我方的废弃区中，将1张“御神乐美丽”或拥有“天使型”或“大天使型”或“堕天使型”特征的卡牌放回到手牌中。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn][Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn][Once Per Turn] When you play [Angewomon] or [Mirei Mikagura], gain 1 memory.",
                "【自分のターン】[ターンに1回]自分の「エンジェウーモン」か「御神楽ミレイ」が登場したとき、メモリー+1。",
                "【我方回合】［每回合1次］我方「天女獸」或「御神樂米蕾」登場時，記憶體+1。",
                "【我方的回合】[每回合1次]当我方的“天女兽”或“御神乐美丽”登场时，内存值+1。",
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
        REACTION.at(When::WhenPlayed),
        REACTION.at(When::WhenTamerPlayed),
    ],
    persistent: &[Persistent {
        // inherited [Opponent's Turn] mass ＜Retaliation＞ to your Angel-family Digimon, gated on a
        // friendly yellow Digimon in play.
        active_at: ActiveAt::Inherited,
        scope: Scope::YourMatching(angel_field_digimon),
        turn: TurnScope::OpponentTurn,
        apply: PersistentApply::Conditional {
            condition: |pctx| {
                pctx.game.battle(pctx.controller).any(|inst| {
                    top_card_def(pctx.game, pctx.registry, inst.iid())
                        .is_some_and(|d| d.is_digimon() && d.has_color(Color::Yellow))
                })
            },
            grants: &[Modifier::Keyword(Property::Retaliation)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC4: CardDef = CardDef {
        number: "T-SRC4",
        name: "Source4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::FALLEN_ANGEL],
        ..CardDef::EMPTY
    };
    static ANGEL_CARD: CardDef = CardDef {
        number: "T-ANG",
        name: "Angelmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::ANGEL],
        ..CardDef::EMPTY
    };
    static MIREI: CardDef = CardDef {
        number: "T-MIREI",
        name: "御神楽ミレイ",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static YELLOW_DIGI: CardDef = CardDef {
        number: "T-YD",
        name: "Yelmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::ANGEL],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving]: trash a hand card (the FILLER), then return the just-trashed Angel-trait
    // card from trash to hand (Q2107).
    #[test]
    fn digivolving_trash_then_return_just_trashed_angel() {
        let reg = Registry::new(vec![&CARD, &SRC4, &ANGEL_CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-SRC4"])); // the digivolve source (purple Lv.4)
        g.players[0].hand = vec!["BT11-083".into(), "T-ANG".into()]; // LadyDevimon + an Angel card
        g.players[0].deck = vec!["T-ANG".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { options, .. } => {
                    // trash pick = the Angel card (the only hand card after the digivolve play);
                    // return pick = the just-trashed Angel card (now in trash).
                    let i = options.iter().position(|c| c == "T-ANG").unwrap_or(0);
                    e.answer_choice(Answer::Indices(vec![i]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        // The Angel card was trashed then returned → it is back in the hand (net: in hand).
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-ANG".to_string()),
            "the Angel card returned to hand (Q2107)"
        );
    }

    // The return pick is a continuation over the trash as it stands after the first trash
    // — with a NON-candidate already in the trash, the just-trashed Angel card is the ONLY option
    // offered, and it comes back to the hand.
    #[test]
    fn continuation_offers_only_the_just_trashed_hand_card() {
        let reg = Registry::new(vec![&CARD, &SRC4, &ANGEL_CARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-SRC4"]));
        g.players[0].hand = vec!["BT11-083".into(), "T-ANG".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2]; // the §8-1-3 draw is a non-candidate
        g.players[0].trash = vec!["T-FILL".into()]; // a pre-existing NON-candidate
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut return_options = None;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                // The trash pick offers the hand (ANG + the drawn FILL); the later return pick is
                // over the trash — record whatever the second ChooseCards offers.
                DecisionKind::ChooseCards { options, .. }
                    if options.iter().any(|c| c == "T-FILL") && return_options.is_none() =>
                {
                    let i = options
                        .iter()
                        .position(|c| c == "T-ANG")
                        .expect("ANG in hand");
                    return_options = Some(Vec::new()); // marks "trash pick answered"
                    e.answer_choice(Answer::Indices(vec![i]))
                }
                DecisionKind::ChooseCards { options, .. } => {
                    return_options = Some(options.clone());
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            return_options,
            Some(vec!["T-ANG".to_string()]),
            "the return pick offered exactly the just-trashed Angel card"
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-ANG".to_string()),
            "the Angel card was trashed then returned (Q2107)"
        );
        assert_eq!(
            c.players[0].trash,
            vec!["T-FILL".to_string()],
            "the pre-existing FILL stays; the Angel card left the trash"
        );
    }

    static ANGEWOMON: CardDef = CardDef {
        number: "T-AGW",
        name: "エンジェウーモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    // effects[1] [Your Turn][OPT] `When::WhenPlayed`: playing [Angewomon] gains 1 memory.
    #[test]
    fn playing_angewomon_gains_memory() {
        let reg = Registry::new(vec![&CARD, &ANGEWOMON]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT11-083"]));
        g.players[0].hand = vec!["T-AGW".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        assert_eq!(
            e.committed().memory,
            10 - 7 + 1,
            "paid the 7 play cost, then gained 1 memory when [Angewomon] was played"
        );
    }

    // [Your Turn][OPT]: playing [Mirei Mikagura] (a Tamer) gains 1 memory.
    #[test]
    fn playing_mirei_gains_memory() {
        let reg = Registry::new(vec![&CARD, &MIREI, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT11-083"])); // LadyDevimon in play (its box live)
        g.players[0].hand = vec!["T-MIREI".into()];
        let before = crate::memory_from(&g, 0);
        let mire_cost = MIREI.play_cost.test_value(); // the §7-1 use cost is paid on play
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut decision_steps = 0;
        while r == StepResult::AwaitDecision {
            decision_steps += 1;
            assert!(decision_steps <= 32, "decision loop did not advance");
            r = e.answer_choice(Answer::Bool(true));
        }
        // Net memory = +1 (the [Your Turn][OPT] trigger) − the Tamer's own play cost.
        assert_eq!(
            crate::memory_from(e.committed(), 0) - before,
            1 - mire_cost,
            "playing [Mirei Mikagura] gained 1 memory (net of its play cost)"
        );
    }

    #[test]
    fn digimon_and_tamer_plays_share_the_printed_once_per_turn_in_either_order() {
        let registry = Registry::new(vec![&CARD, &ANGEWOMON, &MIREI, &FILLER]);
        for hand in [
            [ANGEWOMON.number, MIREI.number],
            [MIREI.number, ANGEWOMON.number],
        ] {
            let mut game = Game::new();
            game.turn = 0;
            game.phase = Phase::Main;
            game.turn_count = 5;
            game.memory = 10;
            game.next_iid = 30;
            game.players[0].battle.push(inst(1, &[CARD.number]));
            game.players[0].hand = hand.iter().map(|number| (*number).into()).collect();
            for player in &mut game.players {
                player.deck = vec![FILLER.number.into(); 10];
            }
            let mut engine = Engine::new(game, &registry);
            for _ in 0..2 {
                assert_eq!(
                    engine.act(Action::PlayFromHand { player: 0, idx: 0 }),
                    StepResult::Idle
                );
            }
            assert_eq!(
                crate::memory_from(engine.committed(), 0),
                10 - ANGEWOMON.play_cost.test_value() - MIREI.play_cost.test_value() + 1,
                "the printed box gains one memory across the two different plays"
            );
        }
    }

    // inherited [Opponent's Turn]: with a yellow Digimon in play, friendly Angel-trait Digimon gain
    // ＜Retaliation＞; without one, they don't; and never on your own turn.
    #[test]
    fn inherited_grants_retaliation_to_angels_with_yellow_digimon() {
        let reg = Registry::new(vec![&CARD, &ANGEL_CARD, &YELLOW_DIGI, &FILLER]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 30;
        // p0: LadyDevimon buried under a top (its inherited box live) + an Angel Digimon + a yellow
        // (Angel) Digimon + a plain non-Angel filler.
        g.players[0].battle.push(inst(1, &["BT11-083", "T-FILL"])); // carrier with LadyDevimon under
        g.players[0].battle.push(inst(2, &["T-ANG"])); // Angel Digimon (purple? yellow here) → recipient
        g.players[0].battle.push(inst(3, &["T-YD"])); // a yellow Digimon (the condition)
        g.players[0].battle.push(inst(4, &["T-FILL"])); // a non-Angel filler → no grant
        g.turn = 1; // [Opponent's Turn]
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            2,
            Property::Retaliation,
            true,
        );
        assert!(
            crate::has_keyword(&g, &reg, 2, Property::Retaliation),
            "Angel Digimon gains ＜Retaliation＞"
        );
        assert!(
            !crate::has_keyword(&g, &reg, 4, Property::Retaliation),
            "a non-Angel gets nothing"
        );
        g.turn = 0; // your turn → off
        assert!(
            !crate::has_keyword(&g, &reg, 2, Property::Retaliation),
            "[Opponent's Turn] only"
        );
    }

    // A PURPLE Angel isolates "no yellow Digimon in play": the Angel recipient is itself not yellow,
    // and there is no other yellow Digimon → the inherited ＜Retaliation＞ grant is OFF.
    #[test]
    fn no_retaliation_without_yellow_digimon() {
        static PURPLE_ANGEL: CardDef = CardDef {
            number: "T-PA",
            name: "PurpleAngel",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            traits: &[crate::TypeTrait::ANGEL],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &PURPLE_ANGEL, &FILLER]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT11-083", "T-FILL"]));
        g.players[0].battle.push(inst(2, &["T-PA"])); // a PURPLE Angel — no yellow Digimon in play
        g.turn = 1; // opponent's turn (the box's live window)
        assert!(
            !crate::has_keyword(&g, &reg, 2, Property::Retaliation),
            "no yellow Digimon ⇒ no ＜Retaliation＞ grant"
        );
    }

    // Regression: "a yellow Digimon in play" is the Digimon's CURRENT colour. A
    // printed-blue filler an effect made yellow (§2-2 gained colour, Q1728) IS yellow, so the
    // Angel gains ＜Retaliation＞. (The printed read answered "blue" and withheld it.)
    #[test]
    fn retaliation_with_a_digimon_that_is_yellow_only_by_effect() {
        static PURPLE_ANGEL: CardDef = CardDef {
            number: "T-PA",
            name: "PurpleAngel",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            traits: &[crate::TypeTrait::ANGEL],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &PURPLE_ANGEL, &FILLER]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT11-083", "T-FILL"]));
        g.players[0].battle.push(inst(2, &["T-PA"]));
        let mut ally = inst(3, &["T-FILL"]); // printed BLUE
        ally.buffs_mut().push(Buff::rule(
            BuffKind::AddColor(Color::Yellow),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(ally);
        g.turn = 1;
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            2,
            Property::Retaliation,
            true,
        );
        assert!(
            crate::has_keyword(&g, &reg, 2, Property::Retaliation),
            "the filler is yellow NOW ⇒ the Angel gains ＜Retaliation＞"
        );
    }
}
