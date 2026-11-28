//! EX4-014 Gaossmon（ガオスモン） — Digimon / Blue / Lv.3 / DP 1000 / play 3 / Rookie / Virus / [Reptile]/[Blue Flare].
//! Digivolve: Blue Lv.2: Cost 0.
//! [Effect]
//!   [Your Turn][Once Per Turn] When a card with the [Blue Flare] trait is played, ＜Draw 1＞. (Draw 1
//!     card from your deck.) When a card with the [Twilight] trait is played, return 1 Digimon card
//!     with DigiXros requirements from your trash to your hand.
//! [Inherited] (none)
//! [Security] (none)
//! Q&A:
//!   Q3453 — also fires when an OPPONENT's Digimon with [Blue Flare]/[Twilight] is played during your
//!     turn (the trait is read off the played card, not gated by whose it is).
//!   Q3454 — the two clauses share ONE [Once Per Turn] key: a Blue Flare play draws AND spends the
//!     key, so a later separate Twilight play doesn't re-activate. Modelled as ONE
//!     `When::WhenAnyCardPlayed` [Once Per Turn] box branching on the played card's traits.
//!   Q3455 — Gaossmon's own [Blue Flare] play triggers its own effect (self-play draws).
//!   Q3456 — a single card with BOTH traits performs BOTH clauses in one activation.
//!
//! - effect[0] `[Your Turn][Once Per Turn]` (`When::WhenAnyCardPlayed`, the dual-event union of
//!   `WhenPlayed` (Digimon) + `WhenTamerPlayed`): reads the played card's effective traits —
//!   [Blue Flare] → ＜Draw 1＞, [Twilight] → return 1 DigiXros-requirement Digimon from the trash.
//!   Neither trait → `Outcome::Nothing` (does not spend the OPT key). A [Blue Flare]/[Twilight] TAMER
//!   (e.g. EX4-062 Kiriha & Nene) now correctly triggers it. (An Option play is not covered, but no
//!   EX4 Option carries a [Blue Flare]/[Twilight] trait — those traits live only on Digimon/Tamers.)

use crate::card_query::catalog::ex4_014 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex4_014::RETURN_PICK;

fn played_traits(ctx: &Ctx) -> Option<(bool, bool)> {
    let facts: Vec<_> = ctx
        .event
        .plays()
        .iter()
        .filter_map(|play| play.facts.as_ref())
        .collect();
    if facts.is_empty() {
        return None;
    }
    Some((
        facts
            .iter()
            .any(|facts| facts.matches_trait(&query::TRAIT_EXACT_BLUE_FLARE)),
        facts
            .iter()
            .any(|facts| facts.matches_trait(&query::TRAIT_EXACT_TWILIGHT)),
    ))
}

fn on_played_trigger(ctx: &Ctx) -> bool {
    ctx.game.turn() == ctx.controller
        && played_traits(ctx).is_some_and(|(blue_flare, twilight)| blue_flare || twilight)
}

fn on_played(ctx: &Ctx) -> RunResult {
    // Q3454/Q3456: both branches belong to the same play and share one allowance.
    let Some((has_bf, has_tw)) = played_traits(ctx) else {
        return Ok(Outcome::Nothing);
    };
    if has_bf {
        return Ok(Outcome::then_sequence(
            vec![Op::Draw {
                player: ctx.controller,
                n: 1,
            }],
            move |ctx, _| return_twilight(ctx, has_tw),
        ));
    }
    return_twilight(ctx, has_tw)
}

fn return_twilight(ctx: &Ctx, has_tw: bool) -> RunResult {
    let me = ctx.controller;
    let mut ops = Vec::new();
    if has_tw {
        // "return 1 Digimon card with DigiXros requirements from your trash" — mandatory when any.
        let cands: Vec<(usize, CardId)> = ctx
            .game
            .trash(me)
            .iter()
            .enumerate()
            .filter(|(_, c)| {
                ctx.registry.get(c).is_some_and(|d| {
                    d.printed_card_type() == CardType::Digimon && !d.digixros().is_empty()
                })
            })
            .map(|(i, c)| (i, c.clone()))
            .collect();
        if !cands.is_empty() {
            let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
            if let Some(&pos) = ctx
                .pick_from_cards_prompt(opts, 1, 1, &RETURN_PICK)?
                .first()
                && let Some((idx, _)) = cands.get(pos)
            {
                ops.push(Op::MoveToHand {
                    player: me,
                    zone: CardZone::Trash,
                    indices: vec![*idx],
                });
            }
        }
    }
    Ok(Outcome::Sequence(ops))
}

pub static CARD: CardDef = CardDef {
    number: "EX4-014",
    name: "ガオスモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::REPTILE, crate::TypeTrait::BLUE_FLARE],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[Your Turn][Once Per Turn]",
            "【自分のターン】[ターンに1回]",
            "【我方回合】［每回合1次］",
            "【我方的回合】［每回合1次］",
        )),
        text: PromptText::new(
            "[Your Turn][Once Per Turn] When a card with the [Blue Flare] trait is played, ＜Draw 1＞. (Draw 1 card from your deck.) When a card with the [Twilight] trait is played, return 1 Digimon card with DigiXros requirements from your trash to your hand.",
            "【自分のターン】[ターンに1回]特徴に「ブルーフレア」を持つカードが登場したとき、≪1ドロー≫（自分のデッキからカードを1枚引く）。特徴に「トワイライト」を持つカードが登場したとき、自分のトラッシュから、デジクロス条件を持つデジモンカード1枚を手札に戻す。",
            "【我方回合】［每回合1次］擁有「Blue Flare」特徵的卡片登場時，《1抽》（從我方的卡組中抽取1張卡片）。擁有「Twilight」特徵的卡片登場時，從我方廢卡區中，將1張持有數碼合體條件的數碼寶貝卡放回手牌。",
            "【我方的回合】［每回合1次］当拥有“蓝色闪耀”特征的卡牌登场时，《抽1张卡》（从我方的卡组上方抽取1张卡牌）。当拥有“黑军”特征的卡牌登场时，从我方的废弃区中，将1张拥有数码合体条件的数码宝贝卡牌放回到手牌中。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAnyCardPlayed,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: Some(EffectCondition::AtTrigger(on_played_trigger)),
            run: |ctx| on_played(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Blue Flare Digimon the controller plays (fires the draw clause).
    static BLUE_FLARE: CardDef = CardDef {
        number: "T-BF",
        name: "Blueフレアモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(0),
        traits: &[crate::TypeTrait::BLUE_FLARE],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLAIN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };
    static DECKCARD: CardDef = CardDef {
        number: "T-DECK",
        name: "Deckmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn draws_when_blue_flare_played() {
        let reg = Registry::new(vec![&CARD, &BLUE_FLARE, &PLAIN, &DECKCARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 50;
        g.memory = 3;
        g.players[0].battle.push(inst(1, &["EX4-014"]));
        g.players[0].hand = vec!["T-BF".into()];
        g.players[0].deck = vec!["T-DECK".into(), "T-DECK".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        // hand: -1 (played BlueFlaremon) +1 (Gaossmon draw) = net 0.
        assert_eq!(c.players[0].hand.len(), 1, "drew 1 for the Blue Flare play");
    }

    // A Blue Flare TAMER — T3: playing it must also fire Gaossmon's draw (Tamer plays ride
    // `Event::TamerPlayed`, which the dual-event `When::WhenAnyCardPlayed` box now sees).
    static BLUE_FLARE_TAMER: CardDef = CardDef {
        number: "T-BFT",
        name: "BlueFlareTamer",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(0),
        traits: &[crate::TypeTrait::BLUE_FLARE],
        ..CardDef::EMPTY
    };

    #[test]
    fn draws_when_blue_flare_tamer_played() {
        let reg = Registry::new(vec![&CARD, &BLUE_FLARE_TAMER, &DECKCARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 50;
        g.memory = 3;
        g.players[0].battle.push(inst(1, &["EX4-014"]));
        g.players[0].hand = vec!["T-BFT".into()];
        g.players[0].deck = vec!["T-DECK".into(), "T-DECK".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        // hand: -1 (played the Tamer) +1 (Gaossmon draw) = 1. Without T3 (Digimon-only WhenPlayed) the
        // Tamer play would not fire → hand 0.
        assert_eq!(
            c.players[0].hand.len(),
            1,
            "drew 1 for the Blue Flare Tamer play (T3)"
        );
        assert_eq!(c.players[0].deck.len(), 1, "one card drawn from deck");
    }

    // Test 2 (pass-2 review): Q3454 cross-event ONE-Per-Turn. The Digimon-play draw AND the
    // Tamer-play draw share the SINGLE [Once Per Turn] key of the ONE `When::WhenAnyCardPlayed` box —
    // so a Blue Flare Digimon play (draw + spend the key) blocks a LATER Blue Flare Tamer play the
    // same turn from drawing again. Splitting the box into two OPT effects (one `When::WhenPlayed`,
    // one `When::WhenTamerPlayed`) would give each its OWN key → a second draw (deck shrinks twice).
    #[test]
    fn opt_blocks_second_activation_same_turn() {
        let reg = Registry::new(vec![&CARD, &BLUE_FLARE, &BLUE_FLARE_TAMER, &DECKCARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 50;
        g.memory = 3; // both plays cost 0 → memory stays ≥ 0, the turn does not pass
        g.players[0].battle.push(inst(1, &["EX4-014"]));
        g.players[0].hand = vec!["T-BF".into(), "T-BFT".into()];
        g.players[0].deck = vec!["T-DECK".into(), "T-DECK".into(), "T-DECK".into()];
        let mut e = Engine::new(g, &reg);

        // Play the Blue Flare DIGIMON → Gaossmon draws once (spends the OPT key).
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            e.committed().players[0].deck.len(),
            2,
            "one draw for the Blue Flare Digimon play"
        );

        // Play the Blue Flare TAMER the SAME turn — the shared OPT key is already spent → NO draw.
        let tamer_idx = e.committed().players[0]
            .hand
            .iter()
            .position(|c| c == "T-BFT")
            .expect("the Blue Flare Tamer is still in hand");
        let mut r = e.act(Action::PlayFromHand {
            player: 0,
            idx: tamer_idx,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(
            e.committed().players[0].deck.len(),
            2,
            "no second draw — the single [Once Per Turn] key is shared across the Digimon-play and Tamer-play events (Q3454)"
        );
    }

    #[test]
    fn no_draw_when_plain_digimon_played() {
        let reg = Registry::new(vec![&CARD, &BLUE_FLARE, &PLAIN, &DECKCARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 50;
        g.memory = 3;
        g.players[0].battle.push(inst(1, &["EX4-014"]));
        g.players[0].hand = vec!["T-PLAIN".into()];
        g.players[0].deck = vec!["T-DECK".into(), "T-DECK".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert_eq!(
            c.players[0].hand.len(),
            0,
            "no draw — the played Digimon has neither trait"
        );
    }
    #[test]
    fn both_traits_draw_before_the_trash_return_question() {
        static BOTH: CardDef = CardDef {
            number: "T-BOTH",
            name: "Both",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(0),
            traits: &[crate::TypeTrait::BLUE_FLARE, crate::TypeTrait::TWILIGHT],
            ..CardDef::EMPTY
        };
        static XROS: CardDef = CardDef {
            number: "T-XROS",
            name: "Xros",
            card_type: CardType::Digimon,
            digixros: &[XrosReq {
                materials: &[],
                cost_reduction: 0,
                distinct_numbers: false,
                distinct_names: false,
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &BOTH, &XROS, &DECKCARD]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 10;
        g.players[0].battle.push(inst(1, &["EX4-014"]));
        g.players[0].hand = vec!["T-BOTH".into()];
        g.players[0].deck = vec!["T-DECK".into(); 2];
        g.players[0].trash = vec!["T-XROS".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert!(matches!(
            e.decision().unwrap().kind,
            DecisionKind::ChooseCards { .. }
        ));
        assert_eq!(e.game().players[0].hand, ["T-DECK"]);
        assert_eq!(e.game().players[0].deck.len(), 1);
        assert_eq!(e.answer_choice(Answer::Indices(vec![0])), StepResult::Idle);
        assert_eq!(e.committed().players[0].hand, ["T-DECK", "T-XROS"]);
    }
}
