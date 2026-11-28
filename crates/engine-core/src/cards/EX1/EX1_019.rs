//! EX1-019 Paildramon（パイルドラモン） — Blue Digimon, Lv.5, DP 7000, play cost 8, Ultimate, [Dragonkin], Free.
//! Digivolve: Blue OR Green Lv.4: Cost 3 (a single two-colour line → two OR alternatives).
//! Effect: [When Digivolving] If a Digimon card with [Free] in its traits is in this Digimon's
//!         digivolution cards, unsuspend this Digimon.
//! Inherited: [Your Turn] While this Digimon has [Imperialdramon] in its name, it can't be blocked.
//! Security: (none)
//!
//! Q&A references: Q3204, Q3206.

use crate::card_query::catalog::ex1_019 as query;
use crate::cards::prelude::*;

/// Whether instance `iid` has a Digimon card with the `Free` attribute among its digivolution cards
/// (every stack card below the top). Static, no-panic read.
fn has_free_digivolution_card(ctx: &Ctx, iid: Iid) -> bool {
    let Some(inst) = ctx.game.instance(&iid) else {
        return false;
    };
    inst.under_cards(ctx.registry).any(|(_, d)| {
        d.is_digimon_card() && crate::card_query::catalog::ex1_019::TRAIT_EXACT_1.matches(&d)
    })
}

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !has_free_digivolution_card(ctx, me.clone()) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: me }]))
}

/// `[Your Turn]` while the HOST's active top name contains "Imperialdramon" → it can't be blocked.
fn unblockable_while_imperialdramon_condition(pctx: &PersistentCtx) -> bool {
    pctx.this_card()
        .is_some_and(|d| d.matches_name(&query::PRINTED_1))
}

pub static CARD: CardDef = CardDef {
    number: "EX1-019",
    name: "パイルドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Free,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(8),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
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
        },
        DigivolveReq {
            colors: &[Color::Green],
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
        },
    ],
    traits: &[crate::TypeTrait::DRAGONKIN],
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
            "[When Digivolving] If a Digimon card with [Free] in its traits is in this Digimon's digivolution cards, unsuspend this Digimon.",
            "【進化時】このデジモンの進化元に、特徴に「フリー」を持つデジモンカードがあるとき、このデジモンをアクティブにする。",
            "【進化時】此數碼寶貝的進化元中，有擁有「自由種」特徵的數碼寶貝卡時，此數碼寶貝置為活動狀態。",
            "【进化时】当此数码宝贝进化源中存在拥有“自由”特征的数码宝贝卡牌时，将此数码宝贝转换为活跃状态。",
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
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: unblockable_while_imperialdramon_condition,
            grants: &[Modifier::Restrict(Restriction::Unblockable)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.4 Free-attribute Blue source (becomes the digivolution card carrying the Free attribute).
    static FREE_L4: CardDef = CardDef {
        number: "T-FREE4",
        name: "Free4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        attribute: Attribute::Free,
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A Lv.4 Data source (NO Free attribute → the [When Digivolving] does not fire).
    static DATA_L4: CardDef = CardDef {
        number: "T-DATA4",
        name: "Data4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        attribute: Attribute::Data,
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // An Imperialdramon top so the inherited unblockable persistent can key on the host name.
    static IMPERIALDRAMON: CardDef = CardDef {
        number: "T-IMP",
        name: "インペリアルドラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static BLOCKER: CardDef = CardDef {
        number: "T-BLK",
        name: "Blockmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        properties: &[Property::Blocker],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [When Digivolving]: digivolve onto a SUSPENDED Free-attribute Lv.4 source → Paildramon inherits
    // the suspended state (§8-1) and then unsuspends itself (a Free card is in its digivolution cards).
    #[test]
    fn when_digivolving_unsuspends_with_free_under() {
        let reg = Registry::new(vec![&CARD, &FREE_L4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-FREE4"], true)); // suspended Free Lv.4 source
        g.players[0].hand = vec!["EX1-019".into()];
        g.players[0].deck = vec!["T-FREE4".into()]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        let me = c.players[0].battle.iter().find(|i| i.iid == 1);
        assert!(
            me.is_some_and(
                |i| !i.suspended && i.stack_top().map(String::as_str) == Some("EX1-019")
            ),
            "Paildramon unsuspended itself (Free card in digivolution cards)"
        );
    }

    // Negative: digivolve onto a Data (non-Free) source → the condition fails, self stays suspended.
    #[test]
    fn when_digivolving_no_free_under_stays_suspended() {
        let reg = Registry::new(vec![&CARD, &DATA_L4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["T-DATA4"], true)); // suspended, but NOT Free
        g.players[0].hand = vec!["EX1-019".into()];
        g.players[0].deck = vec!["T-DATA4".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "no Free card in digivolution cards ⇒ still suspended"
        );
    }

    // Inherited [Your Turn]: with Paildramon as a digivolution card under an Imperialdramon host, the
    // host can't be blocked (Modifier::Restrict(Unblockable)) on the controller's own turn.
    #[test]
    fn inherited_unblockable_while_imperialdramon() {
        let reg = Registry::new(vec![&CARD, &IMPERIALDRAMON, &BLOCKER]);
        let mut g = Game::new();
        g.turn = 0; // [Your Turn]
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.next_iid = 20;
        // Host: Imperialdramon top over an EX1-019 digivolution card (carries the inherited box).
        g.players[0]
            .battle
            .push(inst(1, &["EX1-019", "T-IMP"], false));
        g.players[1].battle.push(inst(10, &["T-BLK"], false));
        crate::persistent_test_support::assert_block_prevented(&g, &reg, 1, true);
        assert!(
            crate::collect_modifiers(&g, &reg, 1)
                .contains(&Modifier::Restrict(Restriction::Unblockable)),
            "Imperialdramon host can't be blocked (inherited [Your Turn])"
        );
        // Opponent's turn ⇒ the [Your Turn] persistent is off.
        let mut g2 = g.clone();
        g2.turn = 1;
        assert!(
            !crate::collect_modifiers(&g2, &reg, 1)
                .contains(&Modifier::Restrict(Restriction::Unblockable)),
            "[Your Turn] gate: off on the opponent's turn"
        );
    }

    // Inherited negative: a non-Imperialdramon host does NOT get the unblockable modifier.
    #[test]
    fn inherited_no_unblockable_without_imperialdramon_name() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.next_iid = 20;
        // EX1-019 as the active top (its own name is not "Imperialdramon").
        g.players[0].battle.push(inst(1, &["EX1-019"], false));
        assert!(
            !crate::collect_modifiers(&g, &reg, 1)
                .contains(&Modifier::Restrict(Restriction::Unblockable)),
            "no [Imperialdramon] in the host name ⇒ no unblockable"
        );
    }
}
