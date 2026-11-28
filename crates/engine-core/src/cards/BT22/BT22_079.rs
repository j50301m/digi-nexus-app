//! BT22-079 Eater (Species Form)（イーター（原種形態）） — Digimon / White / DP 1000 / play 3 / Eater / [CS]/[Eater].
//! Digivolve: (none printed).
//! [Effect]
//!   ＜Blocker＞
//!   [On Play] ＜Draw 1＞
//!   (Rule) You can include up to 50 copies of cards with this card's card number in your deck.
//! [Inherited]
//!   {Breeding} [Your Turn] [Once Per Turn] When any of your Digimon cards with the [Eater] trait
//!     would be played, you may reduce the play costs by 1.
//! [Security] (none)
//! Q&A: Q4943 — with 2 copies of this card in a breeding Digimon's digivolution cards, you MAY
//!   activate the inherited reducer on just 1 copy for −1. Q4944 — a {Breeding} effect works only
//!   while its card sits in the breeding area.
//!

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt22_079::REDUCE_GATE;

fn on_play_draw(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

/// inherited {Breeding}[Your Turn][OPT]: when an [Eater]-trait Digimon card you play would be played,
/// you may reduce its play cost by 1.
fn eater_play_reduce(ctx: &ActivationCtx) -> RunResult {
    if ctx.game.turn() != ctx.controller
        || !own_play_matches(ctx, None, |d| {
            d.is_digimon_card() && crate::card_query::catalog::bt22_079::TRAIT_EXACT_1.matches(&d)
        })
    {
        return Ok(Outcome::Nothing);
    }
    if !ctx.activation_gate(&REDUCE_GATE)? {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::replace(Replace::ReducePlayCost(1)))
}

pub static CARD: CardDef = CardDef {
    number: "BT22-079",
    name: "イーター（原種形態）",
    card_type: CardType::Digimon,
    form: Form::Eater,
    colors: &[Color::White],
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    traits: &[crate::TypeTrait::CS],
    properties: &[Property::Blocker],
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
                "[On Play] ＜Draw 1＞",
                "【登場時】≪1ドロー≫",
                "【登場時】《1抽》",
                "【登场时】《抽1张卡》",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "{Breeding} [Your Turn] [Once Per Turn]",
                "{育成}【自分のターン】[ターンに1回]",
                "｛育成｝【我方回合】［每回合1次］",
                "{养成}【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "{Breeding} [Your Turn] [Once Per Turn] When any of your Digimon cards with the [Eater] trait would be played, you may reduce the play costs by 1.",
                "{育成}【自分のターン】[ターンに1回]特徴に「イーター」を持つデジモンカードが登場するとき、支払う登場コスト-1できる。",
                "｛育成｝【我方回合】［每回合1次］擁有「侵蝕者」特徵的數碼寶貝卡登場時，可以耗費登場消耗值-1。",
                "{养成}【我方的回合】[每回合1次]当拥有“侵食者”特征的数码宝贝卡牌将要登场时，可以使需支付的登场费用-1。",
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
                run: |ctx| on_play_draw(ctx),
            },
        ),
        Effect::new(
            When::WouldBePlayed,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Breeding,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| eater_play_reduce(ctx),
            },
        ),
    ],
    // (Rule) "up to 50 copies of cards with this card's card number in your deck" — §2-3-4-6
    // (the deck-building copy limit BECOMES 50), escaping the §1-4-1-2 default of 4.
    deck_copy_limit: Some(50),
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    /// The Lv.3 hatched over this card. §4-3-3: the reducer is an `[Inherited]` box, live only
    /// while its card is a DIGIVOLUTION card, so every reducer test buries the copy (or copies).
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    /// A cheap [Eater]-trait Digimon (printed cost 2), for the tests that play several in one
    /// turn: §4-9 caps memory at 10 either way, and a play that drives it below 0 hands the turn
    /// over — which resets the §15-14-1 counts and would make the test measure nothing.
    static EATER_CHEAP: CardDef = CardDef {
        number: "T-EAT1",
        name: "Eater1mon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(2),
        traits: &[],
        form: Form::Eater,
        ..CardDef::EMPTY
    };

    /// The [Eater]-trait Digimon whose play the reducer discounts (printed cost 5).
    static EATER2: CardDef = CardDef {
        number: "T-EAT2",
        name: "Eater2mon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(5),
        traits: &[],
        form: Form::Eater,
        ..CardDef::EMPTY
    };

    // ＜Blocker＞ is a printed keyword.
    #[test]
    fn has_blocker_keyword() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, &["BT22-079"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Blocker));
    }

    // [On Play] ＜Draw 1＞: playing this card draws 1.
    #[test]
    fn on_play_draws_one() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 3;
        g.next_iid = 40;
        g.players[0].hand = vec!["BT22-079".into()];
        g.players[0].deck = vec!["BT22-079".into(); 5];
        let hand_before = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        // hand: −1 (played) + 1 (＜Draw 1＞) then the +5 deck stays; net back to the same count.
        assert_eq!(
            c.players[0].hand.len(),
            hand_before,
            "played the card (−1) and drew 1 (+1)"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["BT22-079".to_string()]),
            "Eater (Species Form) entered the battle area"
        );
    }

    // Inherited {Breeding}[Your Turn][OPT] `WouldBePlayed` (effect index 1): while this card sits
    // in the breeding area, playing another [Eater]-trait Digimon may cost 1 less.
    #[test]
    fn breeding_reduces_eater_play_cost_by_one() {
        let reg = Registry::new(vec![&CARD, &HOST, &EATER2]);
        let mut g = eater_board();
        g.players[0].breeding.push(inst(1, &["BT22-079", "T-HOST"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Bool(true)],
        );
        let c = e.committed();
        assert_eq!(c.memory, 5 - 4, "play cost 5 - 1 = paid 4");
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-EAT2".to_string()]),
            "the [Eater] Digimon entered the battle area"
        );
    }

    /// A board with 5 memory and one [Eater] Digimon (printed cost 5) in hand; the caller fills
    /// the breeding area.
    fn eater_board() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].hand = vec!["T-EAT2".into()];
        g
    }

    // Q4943: with TWO copies among one breeding Digimon's digivolution cards you may activate the
    // reducer on just one of them — so they are two separate effects, each with its own §15-14-1
    // quota ("counted per copy"), and one [Eater] play can be reduced by 0, 1 or 2.
    // REVERT-PROOF: cap the shared counter at the printed 1 (drop the copy multiplier in
    // `Sim::at_cap`) and the second gate is never offered — the second answer goes unspent and
    // `act_scripted` fails.
    #[test]
    fn two_copies_each_carry_their_own_once_per_turn() {
        let reg = Registry::new(vec![&CARD, &HOST, &EATER2]);
        // Both gates declined, one taken, both taken: 0, −1, −2 are all reachable.
        for (answers, paid, why) in [
            (vec![Answer::Number(2)], 5, "declined both copies"),
            (
                vec![Answer::Number(0), Answer::Bool(false)],
                4,
                "Q4943: just one of the two copies",
            ),
            (
                vec![Answer::Number(0), Answer::Bool(true)],
                3,
                "both copies stack (§16-10)",
            ),
        ] {
            let mut g = eater_board();
            g.players[0]
                .breeding
                .push(inst(1, &["BT22-079", "BT22-079", "T-HOST"]));
            let mut e = Engine::new(g, &reg);
            act_scripted(&mut e, Action::PlayFromHand { player: 0, idx: 0 }, &answers);
            assert_eq!(e.committed().memory, 5 - paid, "{why}");
        }
    }

    // One copy is one quota: a second [Eater] play in the same turn gets nothing.
    #[test]
    fn one_copy_reduces_only_the_first_play_of_the_turn() {
        let reg = Registry::new(vec![&CARD, &HOST, &EATER_CHEAP]);
        let mut g = eater_board();
        g.memory = 10;
        g.players[0].hand = vec!["T-EAT1".into(), "T-EAT1".into()];
        g.players[0].breeding.push(inst(1, &["BT22-079", "T-HOST"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Bool(true)],
        );
        assert_eq!(e.committed().memory, 10 - 1, "first play reduced to 1");
        // Second play: the one quota is spent, so no gate at all and the full 2 is paid.
        act_scripted(&mut e, Action::PlayFromHand { player: 0, idx: 0 }, &[]);
        assert_eq!(e.committed().memory, 10 - 1 - 2, "second play at full cost");
    }

    // The quota is per copy ACROSS the turn, not per play: spend one copy on the first [Eater],
    // and the SECOND [Eater] of the same turn still has the other copy's quota — but only that
    // one, so a third play gets nothing.
    // REVERT-PROOF: cap the shared counter at the printed 1 and the second play is offered no
    // gate at all (its `Answer::Bool` goes unspent).
    #[test]
    fn a_spent_copy_stays_spent_while_the_other_is_still_available() {
        let reg = Registry::new(vec![&CARD, &HOST, &EATER_CHEAP]);
        let mut g = eater_board();
        g.memory = 10;
        g.players[0].hand = vec!["T-EAT1".into(), "T-EAT1".into(), "T-EAT1".into()];
        g.players[0]
            .breeding
            .push(inst(1, &["BT22-079", "BT22-079", "T-HOST"]));
        let mut e = Engine::new(g, &reg);
        // Play 1: take one copy's reduction, decline the other.
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Number(0), Answer::Bool(false)],
        );
        assert_eq!(e.committed().memory, 10 - 1, "first play reduced to 1");
        // Play 2: one quota is spent, so exactly ONE gate is offered — the other copy's.
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Bool(true)],
        );
        assert_eq!(
            e.committed().memory,
            10 - 1 - 1,
            "the unspent copy still reduces the second play"
        );
        // Play 3: both quotas are spent — no gate, full price.
        act_scripted(&mut e, Action::PlayFromHand { player: 0, idx: 0 }, &[]);
        assert_eq!(
            e.committed().memory,
            10 - 1 - 1 - 2,
            "both copies spent → full cost"
        );
    }

    // §4-3-3 / glossary "Inherited Effect: active only as a digivolution card": an un-hatched
    // Eater sitting alone in the breeding area supplies no inherited box, so nothing is offered
    // and the play costs full price.
    // REVERT-PROOF: read `ActiveAt::Breeding` as live from any breeding position and the gate is
    // offered here — an unscripted pause on an empty script.
    #[test]
    fn the_reducer_is_off_while_its_card_is_the_breeding_top() {
        let reg = Registry::new(vec![&CARD, &HOST, &EATER2]);
        let mut g = eater_board();
        g.players[0].breeding.push(inst(1, &["BT22-079"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::PlayFromHand { player: 0, idx: 0 }, &[]);
        assert_eq!(e.committed().memory, 5 - 5, "full printed cost 5");
    }
}
