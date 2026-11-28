//! BT16-049 Armadillomon（アルマジモン） — Digimon / Black,Yellow / Lv.3 / DP 2000 / play 3 / Rookie / Free /
//!   [Mammal]. Digivolve: Yellow/Blue Lv.2: Cost 1 (an OR — a Yellow OR a Blue Lv.2 source).
//! Effect: [Special Digivolution Condition] [Digivolve] [Upamon]: Cost 0
//!         [Your Turn][Once Per Turn] When one of your other Digimon is played or digivolves, if it
//!           has the [Free] trait or is yellow, gain 1 memory.
//! Inherited: [All Turns] This Digimon gets +1000 DP.
//! Security: (none)
//! Q&A: Q2641 — this card's effect references the Digimon AFTER it digivolves. ⇒ read the triggering
//!   instance's CURRENT top card.

use crate::cards::prelude::*;

/// "[Free] trait or is yellow" on the triggering instance's CURRENT top (Q2641). [Free] is an
/// ATTRIBUTE (SCOPE §4); "is yellow" reads the instance's EFFECTIVE colours (an effect read).
fn free_or_yellow(ctx: &Ctx, iid: Iid) -> bool {
    let is_free = top_card_def(ctx.game, ctx.registry, &iid)
        .is_some_and(|d| crate::card_query::catalog::bt16_049::TRAIT_EXACT_1.matches(&d));
    is_free
        || ctx
            .game
            .effective_colors(ctx.registry, &iid)
            .contains(&Color::Yellow)
}

fn your_turn_played_or_digivolved_trigger(ctx: &Ctx) -> bool {
    if ctx.game.turn() != ctx.controller {
        return false; // [Your Turn]
    }
    let Some(me) = ctx.self_iid.clone() else {
        return false;
    };
    let subjects: Vec<Iid> = match &ctx.event {
        Event::CardsPlayed { .. } => ctx
            .event
            .digimon_plays()
            .map(|play| play.iid.clone())
            .collect(),
        Event::Digivolved { iid, .. } => vec![iid.clone()],
        _ => Vec::new(),
    };
    subjects.into_iter().any(|subject| {
        // "one of your OTHER Digimon": yours, and not this carrier.
        if subject == me
            || crate::find_instance(ctx.game, subject)
                .is_none_or(|(owner, _)| owner != ctx.controller)
        {
            return false;
        }
        true
    })
}

fn your_turn_played_or_digivolved(ctx: &Ctx) -> RunResult {
    let qualifies = |iid: Iid| {
        Some(iid.clone()) != ctx.self_iid.clone()
            && crate::find_instance(ctx.game, &iid)
                .is_some_and(|(owner, _)| owner == ctx.controller)
            && free_or_yellow(ctx, iid)
    };
    let matches = match ctx.event.clone() {
        Event::CardsPlayed { .. } => ctx
            .event
            .digimon_plays()
            .any(|play| qualifies(play.iid.clone())),
        Event::Digivolved { iid, .. } => qualifies(iid),
        _ => false,
    };
    if !matches {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT16-049",
    name: "アルマジモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Yellow],
    attribute: Attribute::Free,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        // Printed Yellow/Blue Lv.2 cost 1 = two single-colour OR lines (§8-1-2-1).
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve][Upamon]: Cost 0.
        DigivolveReq {
            cost: 0,
            name_exact: Some("ウパモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::MAMMAL],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[Your Turn][Once Per Turn]",
            "【自分のターン】[ターンに1回]",
            "【我方回合】［每回合1次］",
            "【我方的回合】[每回合1次]",
        )),
        text: PromptText::new(
            "[Your Turn][Once Per Turn] When one of your other Digimon is played or digivolves, if it has the [Free] trait or is yellow, gain 1 memory.",
            "【自分のターン】[ターンに1回]他の自分のデジモンが登場/進化したとき、そのデジモンが特徴に「フリー」を持つか黄なら、メモリー+1。",
            "【我方回合】［每回合1次］我方其他數碼寶貝登場/進化時，若該數碼寶貝擁有「自由種」特徵或為黃色，記憶體+1。",
            "【我方的回合】[每回合1次]当我方的其它数码宝贝登场/进化时，若该数码宝贝拥有“自由”特征或颜色为黄色，则内存值+1。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenPlayedOrYouDigivolve,
        EffectBox {
            turn: TurnScope::YourTurn,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: Some(EffectCondition::AtTrigger(
                your_turn_played_or_digivolved_trigger,
            )),
            run: |ctx| your_turn_played_or_digivolved(ctx),
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Dp(1000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A yellow Digimon (no [Free]) — the colour half satisfies the gain.
    static YELLOW_D: CardDef = CardDef {
        number: "T-YEL",
        name: "Yellowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };
    // A [Free]-attribute red Digimon (not yellow) — the [Free] half satisfies the gain.
    static FREE_RED: CardDef = CardDef {
        number: "T-FRE",
        name: "Freemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        attribute: Attribute::Free,
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };
    // A plain red Vaccine Digimon (neither [Free] nor yellow) — no gain.
    static PLAIN_RED: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        attribute: Attribute::Vaccine,
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };
    // A 5000-DP host carrying Armadillomon (for the inherited DP test).
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // Playing another yellow Digimon on your turn → +1 memory.
    #[test]
    fn other_yellow_played_gains_memory() {
        let reg = Registry::new(vec![&CARD, &YELLOW_D]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(stack_of(1, &["BT16-049"], false));
        g.players[0].hand = vec!["T-YEL".into()];
        let before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert!(
            crate::memory_from(e.committed(), 0) > before,
            "another yellow played → +1 memory"
        );
    }

    // Playing a [Free]-attribute (non-yellow) Digimon → +1 memory.
    #[test]
    fn other_free_played_gains_memory() {
        let reg = Registry::new(vec![&CARD, &FREE_RED]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(stack_of(1, &["BT16-049"], false));
        g.players[0].hand = vec!["T-FRE".into()];
        let before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert!(
            crate::memory_from(e.committed(), 0) > before,
            "a [Free] Digimon played → +1 memory"
        );
    }

    // Playing a plain red Vaccine Digimon (neither [Free] nor yellow) → no gain.
    #[test]
    fn other_plain_played_no_memory() {
        let reg = Registry::new(vec![&CARD, &PLAIN_RED]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(stack_of(1, &["BT16-049"], false));
        g.players[0].hand = vec!["T-PLN".into()];
        let before = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(
            crate::memory_from(e.committed(), 0),
            before,
            "neither [Free] nor yellow → no gain"
        );
    }

    // Inherited [All Turns] +1000 DP: the carrier gets +1000 on either turn.
    #[test]
    fn inherited_plus_1000_all_turns() {
        let reg = Registry::new(vec![&CARD, &HOST]);
        let mut g = Game::new();
        g.next_iid = 30;
        g.players[0]
            .battle
            .push(stack_of(1, &["BT16-049", "T-HOST"], false)); // Armadillomon under host
        g.turn = 0; // your turn
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 6000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            6000,
            "your turn → 5000 + 1000"
        );
        g.turn = 1; // opponent's turn — [All Turns] still applies
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 6000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            6000,
            "opp turn → still +1000 ([All Turns])"
        );
    }
}
