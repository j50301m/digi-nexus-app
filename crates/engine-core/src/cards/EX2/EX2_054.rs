//! EX2-054 ADR-09 Gatekeeper（ADR-09=ゲートキーパー） — Digimon / White / Level none / DP 10000 / play 11.
//! Traits: [D-Reaper] / [Base Defense Agent].
//! [Effect]
//!   [Security] Play this card without battling and without paying its memory cost.
//!   [On Play] If you have a [Mother D-Reaper] in play, ＜Recovery +1 (Deck)＞.
//!   [Opponent's Turn] While you have a [Mother D-Reaper] with 6 or more digivolution cards in play,
//!     all of your opponent's Digimon gain ＜Security Attack -1＞.
//! [Inherited] (none)
//!
//! Q&A references: Q3345, Q3346.

use crate::card_query::catalog::ex2_054 as query;
use crate::cards::prelude::*;

fn on_play_recovery(ctx: &Ctx) -> RunResult {
    if !controls_field_card(ctx.game, ctx.registry, ctx.controller, |d| {
        d.matches_name(&query::NAME_EXACT_1)
    }) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::ToSecurityFromDeck {
        player: ctx.controller,
        n: 1,
    }]))
}

/// Whether the source controller has a battle-area [Mother D-Reaper] with ≥6 digivolution cards.
fn mother_with_6_under(pctx: &PersistentCtx) -> bool {
    pctx.game.battle(pctx.controller).any(|i| {
        let is_mother = top_card_def(pctx.game, pctx.registry, i.iid())
            .is_some_and(|d| d.matches_name(&query::NAME_EXACT_1));
        is_mother && digivolution_card_count(pctx.game, i.iid()) >= 6
    })
}

/// The [Opponent's Turn] aura lands on EVERY opponent Digimon (the source-side condition is checked
/// in the `apply` closure, not the recipient predicate).
fn any_opponent_digimon(_d: &FieldCard<'_>, _i: CardInstanceRead<'_>) -> bool {
    true
}

fn opponent_security_attack_minus1_condition(pctx: &PersistentCtx) -> bool {
    mother_with_6_under(pctx)
}

pub static CARD: CardDef = CardDef {
    number: "EX2-054",
    name: "ADR-09=ゲートキーパー",
    card_type: CardType::Digimon,
    form: Form::DReaper,
    colors: &[Color::White],
    level: CardNumber::ABSENT,
    dp: CardNumber::new(10000),
    play_cost: CardNumber::new(11),
    traits: &[crate::TypeTrait::BASE_DEFENSE_AGENT],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] If you have a [Mother D-Reaper] in play, ＜Recovery +1 (Deck)＞. (Place the top card of your deck on top of your security stack.)",
                "【登場時】自分の「マザー デ・リーパー」がいるとき、≪リカバリー+1《デッキ》≫（自分のデッキの上からカードを1枚セキュリティの上に置く）。",
                "【登場時】場上存在我方的「母型數碼死神」時，《復活+1《卡組》》（從我方卡組最上面取1張卡片放在安全區上）。",
                "【登场时】当我方的场上存在“母型数码死神”时，《恢复+1〈卡组〉》（将我方卡组最上方的1张卡牌置于安防区最上方）。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-box",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Play this card without battling and without paying its memory cost.",
                "【セキュリティ】バトルを行わずに、このカードをコストを支払わずに登場させる。",
                "【安全區】不進行戰鬥，此卡不需耗費消耗值即可登場。",
                "【安防】不进行战斗，不支付费用登场此卡牌。",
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
                run: |ctx| on_play_recovery(ctx),
            },
        ),
        // [Security] Play this card without battling and without paying its memory cost.
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::PlayThisSecurityCard])),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::OpponentInstanceMatching(any_opponent_digimon),
        turn: TurnScope::OpponentTurn,
        apply: PersistentApply::Conditional {
            condition: opponent_security_attack_minus1_condition,
            grants: &[Modifier::Keyword(Property::SecurityAttack(-1))],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static MOTHER: CardDef = CardDef {
        number: "EX2-007",
        name: "マザー デ・リーパー",
        card_type: CardType::DigiEgg,
        colors: &[Color::White],
        dp: CardNumber::new(15000),
        traits: &[],
        form: Form::DReaper,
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
    static UNDER: CardDef = CardDef {
        number: "U",
        name: "Undermon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        dp: CardNumber::new(1000),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Opponent's Turn] aura: opponent Digimon get ＜Security Attack -1＞ while a Mother with ≥6
    // under-cards is in play.
    #[test]
    fn opponent_security_attack_minus1_with_mother_6() {
        let reg = Registry::new(vec![&CARD, &MOTHER, &OPP, &UNDER]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.turn = 1; // opponent's turn (p0 is the source controller, p1 attacks)
        g.players[0].battle.push(inst(1, &["EX2-054"]));
        // Mother with 6 under-cards (top + 6 = stack len 7).
        g.players[0]
            .battle
            .push(inst(2, &["U", "U", "U", "U", "U", "U", "EX2-007"]));
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            10,
            Property::SecurityAttack(-1),
            true,
        );
        assert!(
            crate::has_keyword(&g, &reg, 10, Property::SecurityAttack(-1)),
            "opponent Digimon has Security Attack -1"
        );
        // Remove an under-card → only 5 → aura off.
        g.players[0].battle[1].stack_mut().remove(0);
        assert!(
            !crate::has_keyword(&g, &reg, 10, Property::SecurityAttack(-1)),
            "aura off with only 5 digivolution cards"
        );
    }

    // [On Play] with a [Mother D-Reaper] in play → ＜Recovery +1 (Deck)＞: the deck top becomes
    // the new top security card.
    #[test]
    fn on_play_recovery_with_mother_in_play() {
        let reg = Registry::new(vec![&CARD, &MOTHER, &OPP, &UNDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 15; // above the 11 play cost, so paying it does not hand the turn over
        g.next_iid = 30;
        g.players[0].hand = vec!["EX2-054".into()];
        g.players[0].battle.push(inst(2, &["EX2-007"]));
        g.players[0].deck = vec!["U".into(), "T-OPP".into()]; // tail = deck top
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::PlayFromHand { player: 0, idx: 0 }, &[]);
        let c = e.committed();
        assert_eq!(
            c.players[0].security.len(),
            1,
            "one card recovered into security"
        );
        assert_eq!(
            c.players[0].security.last().map(|s| s.card.as_str()),
            Some("T-OPP"),
            "the deck TOP went to security"
        );
        assert_eq!(c.players[0].deck, vec!["U".to_string()]);
    }

    // Without a [Mother D-Reaper] the same play recovers nothing.
    #[test]
    fn on_play_recovery_needs_the_mother() {
        let reg = Registry::new(vec![&CARD, &MOTHER, &OPP, &UNDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 15;
        g.next_iid = 30;
        g.players[0].hand = vec!["EX2-054".into()];
        g.players[0].deck = vec!["U".into(), "T-OPP".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::PlayFromHand { player: 0, idx: 0 }, &[]);
        let c = e.committed();
        assert!(c.players[0].security.is_empty(), "no Mother → no recovery");
        assert_eq!(c.players[0].deck.len(), 2);
    }

    // [Security]: the checked Gatekeeper is played to p0's field for free, without battling —
    // it never trashes and the attacker survives (Q3345: it enters as a normal Digimon).
    #[test]
    fn security_plays_itself_free_without_battling() {
        let reg = Registry::new(vec![&CARD, &MOTHER, &OPP, &UNDER]);
        let mut g = Game::new();
        g.turn = 1; // p1 attacks, so p0's security is checked
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        g.players[1].battle.push(inst(1, &["T-OPP"])); // 4000 attacker
        g.players[0].security = vec!["EX2-054".into()];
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
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["EX2-054".to_string()]),
            "Gatekeeper entered p0's field from the security check"
        );
        assert!(c.players[0].security.is_empty());
        assert!(!c.players[0].trash.iter().any(|x| x == "EX2-054"));
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 1),
            "no battle: the 4000 attacker survives the 10000 Gatekeeper"
        );
    }
}
