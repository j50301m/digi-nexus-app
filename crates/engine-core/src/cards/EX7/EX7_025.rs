//! EX7-025 ShoeShoemon（シューシューモン） — Yellow Digimon, Lv.4, DP 4000, play cost 4, Champion, Virus,
//!   [Puppet][LIBERATOR].
//! Digivolve: Yellow Lv.3: Cost 2.
//! [Effect]
//!   [When Digivolving] If you have 1 or fewer Tamers, you may play 1 [Arisa Kinosaki] from your hand
//!     without paying the cost.
//! [Inherited] [Your Turn] All of your opponent's Security Digimon get -3000 DP.
//! [Security] (none)
//!
//! - effect[0] `[When Digivolving]`: a §7 count gate — "if you have 1 or fewer Tamers" (count YOUR
//!   field Tamers) — then the standard optional "you may play 1 [Arisa Kinosaki] from hand for free"
//!   (`play_one_card_from_zones_gated` filtered to the exact-name [Arisa Kinosaki] Tamer). The gate is
//!   a snapshot BEFORE the play (the played Arisa would raise the count, but the condition is checked
//!   at activation). Empty candidates ⇒ the whole clause is skipped.
//! - inherited W4: a `SecuritySide::Opponents` `SecurityMod` (the ST19-08 idiom, §13-1-7 / §15-1-8) —
//!   on YOUR turn each of the opponent's Security Digimon gets -3000 DP. `TurnScope::YourTurn`,
//!   `ActiveAt::Inherited`.

use crate::card_query::catalog::ex7_025 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex7_025::PLAY_ARISA_GATE;

/// A hand card that IS [Arisa Kinosaki] (the §2-3-1-2 exact-name Tamer, alias-aware).
fn is_arisa(def: LiveCard<'_>) -> bool {
    query::NAME_EXACT_1.matches(&def)
}

/// `[When Digivolving]`: if you have ≤1 Tamer, you may play 1 [Arisa Kinosaki] from hand for free.
fn when_digivolving(ctx: &ActivationCtx) -> RunResult {
    // "If you have 1 or fewer Tamers" — count YOUR field Tamers (snapshot before the play).
    let tamers = ctx
        .game
        .battle(ctx.controller)
        .filter(|i| top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| d.is_tamer()))
        .count();
    if tamers > 1 {
        return Ok(Outcome::Nothing);
    }
    play_one_card_from_zones_gated(ctx, &[Zone::Hand], is_arisa, &PLAY_ARISA_GATE)
}

pub static CARD: CardDef = CardDef {
    number: "EX7-025",
    name: "シューシューモン",
    card_type: CardType::Digimon,
    form: Form::Champion,
    colors: &[Color::Yellow],
    attribute: Attribute::Virus,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::PUPPET, crate::TypeTrait::LIBERATOR],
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
            "[When Digivolving] If you have 1 or fewer Tamers, you may play 1 [Arisa Kinosaki] from your hand without paying the cost.",
            "【進化時】自分のテイマーが1体以下なら、自分の手札から、「城之崎有紗」1枚をコストを支払わずに登場できる。",
            "【進化時】若我方馴獸師在1隻以下，從我方手牌中，1張「城之崎有紗」不需耗費消耗值即可登場。",
            "【进化时】若我方场上存在的驯兽师不多于1张，则可以从我方的手牌中，不支付费用登场1张“城之崎有纱”。",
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
    // [Inherited] [Your Turn] the opponent's Security Digimon get -3000 DP.
    security_mods: &[SecurityMod {
        active_at: ActiveAt::Inherited,
        turn: TurnScope::YourTurn,
        side: SecuritySide::Opponents,
        apply: |_| -3000,
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // [Arisa Kinosaki] — the exact-name Tamer the effect plays for free.
    static ARISA: CardDef = CardDef {
        number: "T-ARISA",
        name: "城之崎有紗",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A generic Tamer (to push the Tamer count above the ≤1 gate).
    static OTHER_TAMER: CardDef = CardDef {
        number: "T-OT",
        name: "Othermentor",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A Lv.3 yellow base to digivolve ShoeShoemon from.
    static Y3: CardDef = CardDef {
        number: "T-Y3",
        name: "Yellow3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // The carrier ShoeShoemon is buried under, for the inherited security_mods box (3000 DP attacker).
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A 4000 DP opponent Security Digimon: survives a bare 3000 attacker, dies once -3000'd to 1000.
    static SEC_TARGET: CardDef = CardDef {
        number: "T-SECT",
        name: "Secmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn arisa_predicate_matches_name_only() {
        assert!(is_arisa(LiveCard::loose(&ARISA)));
        assert!(!is_arisa(LiveCard::loose(&OTHER_TAMER)));
    }

    // [When Digivolving] with 0 Tamers on the field → the gate offers, accept → Arisa is played free.
    // Reverting the ≤1 gate would not change THIS case, but the negative test below covers the gate.
    #[test]
    fn digivolving_plays_arisa_free_when_no_tamers() {
        let reg = Registry::new(vec![&CARD, &ARISA, &Y3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5; // above the digivolve cost of 2
        g.next_iid = 10;
        g.players[0].battle.push(inst(1, &["T-Y3"]));
        g.players[0].hand = vec!["EX7-025".into(), "T-ARISA".into()];
        // Deck deliberately left EMPTY: the §8-1-3 bonus draw then no-ops, so it can't leave a
        // drawn filler card sitting in hand and falsify the hand-is-empty assertion below.
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Optional(Some(Box::new(Answer::Indices(vec![0]))))],
        );
        let c = e.committed();
        assert!(c.players[0].hand.is_empty(), "Arisa was played from hand");
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-ARISA")),
            "[Arisa Kinosaki] was played free"
        );
    }

    // Gate negative: with 2 Tamers already on the field (> 1) the clause is skipped entirely — no
    // gate, no play. Reverting the `tamers > 1` guard makes this offer the play (fail).
    #[test]
    fn digivolving_no_play_when_more_than_one_tamer() {
        let reg = Registry::new(vec![&CARD, &ARISA, &OTHER_TAMER, &Y3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 10;
        g.players[0].battle = vec![inst(1, &["T-Y3"]), inst(2, &["T-OT"]), inst(3, &["T-OT"])];
        g.players[0].hand = vec!["EX7-025".into(), "T-ARISA".into()];
        g.players[0].deck = vec!["T-Y3".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[],
        );
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|h| h == "T-ARISA"),
            "with 2 Tamers (> 1) the [Arisa Kinosaki] play is not offered"
        );
    }

    // Inherited [Your Turn] security_mods: while ShoeShoemon sits buried under a host, the opponent's
    // Security Digimon get -3000 DP during a security check on YOUR turn. A bare 3000 DP attacker loses
    // to a 4000 DP Security Digimon; with the -3000 debuff it reads 1000 and the attacker wins.
    #[test]
    fn inherited_security_mod_lowers_opponent_security_dp_on_your_turn() {
        let reg = Registry::new(vec![&CARD, &HOST, &SEC_TARGET]);
        let mut g = Game::new();
        g.turn = 0; // [Your Turn] — the debuff window
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 0;
        g.next_iid = 10;
        g.players[0].battle.push(inst(1, &["EX7-025", "T-HOST"])); // ShoeShoemon buried, Hostmon (3000 DP) on top
        g.players[1].security = vec![SecCard::down("T-SECT".into())]; // 4000 DP
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[],
        );
        let c = e.committed();
        // §13-1-6: the checked security card is ALWAYS removed by the check itself, win or lose —
        // the DP comparison only decides whether the ATTACKER also dies, so the attacker's survival
        // (not the security card's fate) is the signal that the -3000 debuff actually landed.
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "the -3000 debuff dropped the Security Digimon (4000→1000) below the 3000 attacker, \
             so the attacker survives the check"
        );
    }

    // Control: WITHOUT the buried ShoeShoemon, the same attacker loses to the un-debuffed 4000 DP
    // Security Digimon (proves the -3000 comes from the inherited grant, not elsewhere).
    #[test]
    fn no_security_debuff_without_shoeshoemon_buried() {
        let reg = Registry::new(vec![&CARD, &HOST, &SEC_TARGET]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 0;
        g.next_iid = 10;
        g.players[0].battle.push(inst(1, &["T-HOST"])); // Hostmon alone — no ShoeShoemon underneath
        g.players[1].security = vec![SecCard::down("T-SECT".into())];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[],
        );
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "no debuff → the attacker (3000) loses to the 4000 DP Security Digimon and dies"
        );
    }
}
